use eframe::egui::{self, Color32, RichText, Vec2};
use opensc_launcher::{
    config::{Config, UpdateChannel},
    importer,
    resources::{self, Inventory},
    self_update,
    updater::{self, Available, Installed, Progress},
};
use opensc_localization::Locale;
use std::{
    path::{Path, PathBuf},
    process::Child,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver},
    },
    time::{Duration, Instant},
};

thread_local! { static UI_LANGUAGE: std::cell::Cell<Locale> = const { std::cell::Cell::new(Locale::Russian) }; }
pub(crate) fn tr(text: &str) -> String {
    UI_LANGUAGE.with(|locale| locale.get().translate(text))
}

#[path = "dashboard.rs"]
mod dashboard;

const ACCENT: Color32 = Color32::from_rgb(255, 189, 91);

const MUTED: Color32 = Color32::from_rgb(161, 173, 163);
const PANEL: Color32 = Color32::from_rgb(24, 31, 26);
const BACKGROUND: Color32 = Color32::from_rgb(12, 18, 20);
const UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(5 * 60);
const MAX_UPDATE_CHECK_INTERVAL: Duration = Duration::from_secs(30 * 60);

struct BackgroundCheck {
    source: String,
    result: Result<Option<Available>, String>,
}

enum Event {
    Checked(Result<Option<Available>, String>),
    Inspected(Result<Inventory, String>),
    Imported(Result<Inventory, String>),
    ImportProgress(String, Progress),
    Progress(Progress),
    Installed(Result<Installed, String>),
    Verified(Result<(), String>),
}

pub struct Launcher {
    root: PathBuf,
    config: Config,
    installed: Option<Installed>,
    available: Option<Available>,
    inventory: Option<Inventory>,
    receiver: Option<Receiver<Event>>,
    cancel: Arc<AtomicBool>,
    status: String,
    error: Option<String>,
    progress: Option<Progress>,
    activity: Vec<String>,
    desk: dashboard::Desk,
    settings: bool,
    child: Option<Child>,
    inspected_path: Option<String>,
    importing: bool,
    hero: Option<egui::TextureHandle>,
    still_water: Option<egui::TextureHandle>,
    pending_play: bool,
    engine_check_pending: bool,
    background_receiver: Option<Receiver<BackgroundCheck>>,
    next_update_check: Instant,
    update_check_interval: Duration,
    blocked_update: Option<String>,
    download_started: Option<Instant>,
    reports: crate::report_ui::Form,
    launcher_receiver: Option<Receiver<Result<Option<self_update::Prepared>, String>>>,
    launcher_check_quiet: bool,
    launcher_ready: Option<self_update::Prepared>,
    launcher_handoff: Option<self_update::Handoff>,
    launcher_status: String,
}

impl Launcher {
    pub fn new(cc: &eframe::CreationContext<'_>, root: PathBuf, data: Option<String>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BACKGROUND;
        visuals.window_fill = PANEL;
        visuals.extreme_bg_color = Color32::from_rgb(12, 18, 15);
        visuals.selection.bg_fill = Color32::from_rgb(82, 79, 44);
        visuals.widgets.inactive.bg_fill = Color32::from_rgb(40, 50, 44);
        visuals.widgets.hovered.bg_fill = Color32::from_rgb(57, 68, 54);
        visuals.override_text_color = Some(Color32::from_rgb(237, 237, 222));
        visuals.hyperlink_color = ACCENT;
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(4);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(4);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(4);
        cc.egui_ctx.set_visuals(visuals);
        let mut style = (*cc.egui_ctx.style()).clone();
        style.spacing.item_spacing = Vec2::new(12.0, 10.0);
        style.spacing.button_padding = Vec2::new(16.0, 11.0);
        cc.egui_ctx.set_style(style);
        let hero =
            image::load_from_memory(include_bytes!("../deploy/site/assets/operation-map.jpg"))
                .ok()
                .map(|image| {
                    let image = image.into_rgba8();
                    let size = [image.width() as usize, image.height() as usize];
                    cc.egui_ctx.load_texture(
                        "operation-map",
                        egui::ColorImage::from_rgba_unmultiplied(size, image.as_raw()),
                        egui::TextureOptions::LINEAR,
                    )
                });
        let still_water =
            image::load_from_memory(include_bytes!("../assets/still-water-launcher.png"))
                .ok()
                .map(|shot| {
                    let image = shot.into_rgba8();
                    cc.egui_ctx.load_texture(
                        "still-water",
                        egui::ColorImage::from_rgba_unmultiplied(
                            [image.width() as usize, image.height() as usize],
                            image.as_raw(),
                        ),
                        egui::TextureOptions::LINEAR,
                    )
                });
        let loaded = Config::load(&root);
        let mut error = loaded.as_ref().err().map(|e| format!("{e:#}"));
        let mut config = loaded.unwrap_or_default();
        install_fonts(&cc.egui_ctx, config.language);
        if let Some(path) = data {
            config.set_channel(UpdateChannel::Legacy);
            config.data_path = path;
            if let Err(save_error) = config.save(&root) {
                error = Some(format!("{save_error:#}"));
            }
        }
        let installed = Installed::load(&config.channel.install_root(&root));
        let error = error.or_else(|| installed.as_ref().err().map(|e| format!("{e:#}")));
        let reports = crate::report_ui::Form::load(&root);
        let mut launcher = Self {
            root,
            config,
            installed: installed.unwrap_or_default(),
            available: None,
            inventory: None,
            receiver: None,
            cancel: Arc::new(AtomicBool::new(false)),
            status: "Проверка обновлений…".into(),
            error,
            progress: None,
            activity: Vec::new(),
            desk: dashboard::Desk::default(),
            settings: false,
            child: None,
            inspected_path: None,
            importing: false,
            hero,
            still_water,
            pending_play: false,
            engine_check_pending: true,
            background_receiver: None,
            next_update_check: Instant::now() + UPDATE_CHECK_INTERVAL,
            update_check_interval: UPDATE_CHECK_INTERVAL,
            blocked_update: None,
            download_started: None,
            reports,
            launcher_receiver: None,
            launcher_check_quiet: false,
            launcher_ready: None,
            launcher_handoff: None,
            launcher_status: String::new(),
        };
        launcher.check_launcher(&cc.egui_ctx);
        if let Err(error) = self_update::signal_ready(&launcher.root) {
            launcher
                .activity
                .push(format!("Подтверждение запуска: {error:#}"));
        }
        launcher
    }

    fn check_launcher(&mut self, ctx: &egui::Context) {
        self.start_launcher_check(ctx, false);
    }

    fn start_launcher_check(&mut self, ctx: &egui::Context, quiet: bool) {
        if self.launcher_receiver.is_some()
            || self.launcher_handoff.is_some()
            || self.child.is_some()
        {
            return;
        }
        self.launcher_check_quiet = quiet;
        if !quiet {
            self.launcher_status = "Проверка обновления лаунчера…".into();
        }
        let (tx, rx) = mpsc::channel();
        self.launcher_receiver = Some(rx);
        let (root, source, ctx) = (
            self.root.clone(),
            self.config.manifest_url.clone(),
            ctx.clone(),
        );
        std::thread::spawn(move || {
            let result = self_update::prepare(&root, &source).map_err(|e| format!("{e:#}"));
            let _ = tx.send(result);
            ctx.request_repaint();
        });
    }

    fn poll_launcher(&mut self, ctx: &egui::Context) {
        if let Some(result) = self
            .launcher_receiver
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.launcher_receiver = None;
            match result {
                Ok(Some(prepared)) => {
                    self.launcher_status = format!("Лаунчер {} готов к запуску", prepared.version);
                    self.launcher_ready = Some(prepared);
                }
                Ok(None) => {
                    if !self.launcher_check_quiet {
                        self.launcher_status =
                            format!("Лаунчер {} · проверка завершена", env!("CARGO_PKG_VERSION"));
                    }
                }
                Err(error) => {
                    if !self.launcher_check_quiet {
                        self.launcher_status =
                            "Обновление лаунчера отложено; текущая версия работает".into();
                    }
                    self.activity.push(error);
                }
            }
        }
        self.advance_play();
        if let Some(handoff) = &mut self.launcher_handoff {
            match handoff.poll() {
                Ok(true) => {
                    self.launcher_handoff = None;
                    self.engine_check_pending = false;
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Ok(false) => {}
                Err(error) => {
                    handoff.cancel();
                    self.launcher_handoff = None;
                    self.launcher_status = format!("{error:#}");
                }
            }
        } else if !self.busy()
            && self.child.is_none()
            && !self.settings
            && self.reports.can_restart()
            && let Some(prepared) = self.launcher_ready.take()
        {
            match prepared.start(&self.root) {
                Ok(handoff) => {
                    self.launcher_status = "Открывается новая версия лаунчера…".into();
                    self.launcher_handoff = Some(handoff);
                }
                Err(error) => self.launcher_status = format!("{error:#}"),
            }
        }
        if self.engine_check_pending
            && self.launcher_receiver.is_none()
            && self.launcher_ready.is_none()
            && self.launcher_handoff.is_none()
        {
            self.engine_check_pending = false;
            self.check(ctx);
        }
    }

    fn busy(&self) -> bool {
        self.receiver.is_some()
    }

    fn background_updates(&mut self, ctx: &egui::Context) {
        if let Some(check) = self
            .background_receiver
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.background_receiver = None;
            if check.source == self.config.manifest_url {
                match check.result {
                    Ok(available) => {
                        self.update_check_interval = UPDATE_CHECK_INTERVAL;
                        self.available = available;
                    }
                    Err(error) => {
                        self.update_check_interval =
                            (self.update_check_interval * 2).min(MAX_UPDATE_CHECK_INTERVAL);
                        if self.activity.last() != Some(&error) {
                            self.activity.push(error);
                            if self.activity.len() > 20 {
                                self.activity.remove(0);
                            }
                        }
                    }
                }
                self.next_update_check = Instant::now() + self.update_check_interval;
            }
        }
        if Instant::now() < self.next_update_check
            || self.background_receiver.is_some()
            || self.busy()
            || self.engine_check_pending
            || self.pending_play
            || self.launcher_handoff.is_some()
            || self.launcher_ready.is_some()
        {
            return;
        }
        self.next_update_check = Instant::now() + self.update_check_interval;
        let (tx, rx) = mpsc::channel();
        self.background_receiver = Some(rx);
        let source = self.config.manifest_url.clone();
        let ctx = ctx.clone();
        self.start_launcher_check(&ctx, true);
        std::thread::spawn(move || {
            let result = updater::check(&source).map_err(|e| format!("{e:#}"));
            let _ = tx.send(BackgroundCheck { source, result });
            ctx.request_repaint();
        });
    }

    fn save(&mut self) {
        if let Err(e) = self.config.save(&self.root) {
            self.error = Some(format!("{e:#}"));
        }
    }

    fn check(&mut self, ctx: &egui::Context) {
        if self.busy() {
            return;
        }
        self.background_receiver = None;
        self.next_update_check = Instant::now() + UPDATE_CHECK_INTERVAL;
        self.available = None;
        self.error = None;
        self.status = "Проверка обновлений…".into();
        let source = self.config.manifest_url.clone();
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = updater::check(&source).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Checked(result));
            ctx.request_repaint();
        });
    }

    fn inspect(&mut self, ctx: &egui::Context) {
        if self.busy() || self.config.data_path.trim().is_empty() {
            return;
        }
        if !importer::is_managed(&self.root, Path::new(&self.config.data_path)) {
            let source = PathBuf::from(&self.config.data_path);
            self.import_data(source, ctx);
            return;
        }
        self.config.data_path = resources::resolve_data(Path::new(&self.config.data_path))
            .to_string_lossy()
            .into_owned();
        self.save();
        self.inventory = None;
        self.error = None;
        self.status = "Проверка папки ресурсов…".into();
        let path = self.config.data_path.clone();
        self.inspected_path = Some(path.clone());
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result = resources::inspect(Path::new(&path)).map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Inspected(result));
            ctx.request_repaint();
        });
    }

    fn import_data(&mut self, source: PathBuf, ctx: &egui::Context) {
        if self.busy() || self.child.is_some() {
            return;
        }
        self.importing = true;
        self.inspected_path = Some(self.config.data_path.clone());
        self.error = None;
        self.cancel.store(false, Ordering::Relaxed);
        self.status = "Подготовка игровых файлов…".into();
        self.progress = Some(Progress {
            file: "Проверка источника".into(),
            downloaded: 0,
            total: 0,
        });
        self.download_started = Some(Instant::now());
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let (root, cancel, ctx) = (self.root.clone(), self.cancel.clone(), ctx.clone());
        std::thread::spawn(move || {
            let result = importer::import(&root, &source, &cancel, |phase, p| {
                let _ = tx.send(Event::ImportProgress(phase.into(), p));
                ctx.request_repaint();
            })
            .map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Imported(result));
            ctx.request_repaint();
        });
    }

    fn install(&mut self, ctx: &egui::Context) {
        let Some(available) = self.available.clone() else {
            return;
        };
        self.error = None;
        self.cancel.store(false, Ordering::Relaxed);
        let cancel = self.cancel.clone();
        let paused = self.desk.reset_transfer();
        let root = self.config.channel.install_root(&self.root);
        self.status = "Загрузка и проверка файлов…".into();
        self.download_started = Some(Instant::now());
        self.progress = Some(Progress {
            file: "Подключение к серверу…".into(),
            downloaded: 0,
            total: available
                .release
                .files_for(&opensc_launcher::platform())
                .map(|f| f.size)
                .sum(),
        });
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let result =
                updater::install_controlled(&available, &root, &cancel, &paused, |progress| {
                    let _ = tx.send(Event::Progress(progress));
                    ctx.request_repaint();
                })
                .map_err(|e| format!("{e:#}"));
            let _ = tx.send(Event::Installed(result));
            ctx.request_repaint();
        });
    }

    fn verify(&mut self, ctx: &egui::Context) {
        let Some(installed) = self.installed.clone() else {
            return;
        };
        self.error = None;
        self.cancel.store(false, Ordering::Relaxed);
        let cancel = self.cancel.clone();
        let paused = self.desk.reset_transfer();
        self.status = "Проверка установленных файлов…".into();
        let root = self.config.channel.install_root(&self.root);
        let (tx, rx) = mpsc::channel();
        self.receiver = Some(rx);
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            if installed.verify(&root).is_ok() {
                let _ = tx.send(Event::Verified(Ok(())));
            } else {
                let available = Available {
                    source: installed.source,
                    release: installed.release,
                };
                let result =
                    updater::install_controlled(&available, &root, &cancel, &paused, |progress| {
                        let _ = tx.send(Event::Progress(progress));
                        ctx.request_repaint();
                    })
                    .map_err(|e| format!("{e:#}"));
                let _ = tx.send(Event::Installed(result));
            }
            ctx.request_repaint();
        });
    }

    fn receive(&mut self, ctx: &egui::Context) {
        let events: Vec<_> = self
            .receiver
            .as_ref()
            .map(|rx| rx.try_iter().collect())
            .unwrap_or_default();
        for event in events {
            if let Event::ImportProgress(phase, progress) = event {
                if self.status != phase {
                    self.download_started = Some(Instant::now());
                }
                self.status = phase;
                self.progress = Some(progress);
                continue;
            }
            if let Event::Progress(progress) = event {
                self.download_started.get_or_insert_with(Instant::now);
                self.progress = Some(progress);
                continue;
            }
            self.receiver = None;
            self.progress = None;
            self.desk.reset_transfer();
            self.download_started = None;
            match event {
                Event::Checked(Ok(Some(available))) => {
                    self.status = if !updater::supported(&available) {
                        "Для этой системы сборка ещё не опубликована".into()
                    } else if self.needs_update(&available) {
                        format!("Доступна версия {}", available.release.version)
                    } else {
                        "Установлена последняя версия. Можно играть".into()
                    };
                    if !updater::supported(&available) {
                        self.pending_play = false;
                    }
                    if updater::supported(&available)
                        && let Ok(fingerprint) = available.release.fingerprint()
                        && self
                            .config
                            .confirmed_releases
                            .get(&self.config.manifest_url)
                            != Some(&fingerprint)
                    {
                        self.config
                            .confirmed_releases
                            .insert(self.config.manifest_url.clone(), fingerprint);
                        self.save();
                    }
                    self.available = Some(available);
                }
                Event::Checked(Ok(None)) => {
                    self.available = None;
                    self.pending_play = false;
                    self.status = "В выбранном канале пока нет сборки".into()
                }
                Event::Inspected(Ok(inventory)) => {
                    self.status = "Файлы оригинала готовы".into();
                    self.inventory = Some(inventory);
                }
                Event::Imported(result) => {
                    self.importing = false;
                    match result {
                        Ok(inventory) => {
                            self.config.data_path = inventory.root.to_string_lossy().into_owned();
                            self.inspected_path = Some(self.config.data_path.clone());
                            self.inventory = Some(inventory);
                            self.status =
                                "Игровые файлы скопированы и проверены. Можно играть".into();
                            self.save();
                        }
                        Err(error) => {
                            self.status = if self.cancel.load(Ordering::Relaxed) {
                                "Импорт остановлен; прежние игровые файлы сохранены"
                            } else {
                                "Не удалось импортировать игру; прежние файлы сохранены"
                            }
                            .into();
                            self.error = (!self.cancel.load(Ordering::Relaxed)).then_some(error);
                        }
                    }
                }
                Event::Installed(Ok(installed)) => {
                    self.status = format!("Версия {} установлена", installed.release.version);
                    self.installed = Some(installed);
                }
                Event::Verified(Ok(())) => self.status = "Все файлы прошли проверку SHA-256".into(),
                Event::Checked(Err(error)) => {
                    if self.pending_play && self.cached_channel_matches() {
                        let installed = self.installed.as_ref().unwrap();
                        self.available = Some(Available {
                            source: installed.source.clone(),
                            release: installed.release.clone(),
                        });
                        self.status = "Можно играть офлайн".into();
                        self.activity.push(error);
                        self.error = None;
                    } else {
                        self.pending_play = false;
                        self.status = "Не удалось завершить операцию. Попробуйте ещё раз".into();
                        self.error = Some(error);
                    }
                }
                Event::Inspected(Err(error)) | Event::Verified(Err(error)) => {
                    self.pending_play = false;
                    self.status = "Не удалось завершить операцию. Попробуйте ещё раз".into();
                    self.error = Some(error);
                }
                Event::Installed(Err(error)) => {
                    self.pending_play = false;
                    self.blocked_update = self
                        .available
                        .as_ref()
                        .and_then(|a| a.release.fingerprint().ok());
                    if self.cancel.load(Ordering::Relaxed) {
                        self.status = "Загрузка остановлена. Можно начать её заново".into();
                    } else {
                        self.status = "Загрузка прервана. Нажми «Повторить»".into();
                        self.error = Some(error);
                    }
                }
                Event::Progress(_) | Event::ImportProgress(_, _) => unreachable!(),
            }
            self.activity
                .push(self.error.as_ref().unwrap_or(&self.status).clone());
            if self.activity.len() > 20 {
                self.activity.remove(0);
            }
        }
        if let Some(child) = self.child.as_mut() {
            match child.try_wait() {
                Ok(Some(status)) => {
                    self.activity.push(format!("Движок завершился: {status}"));
                    if !status.success() {
                        self.reports
                            .crash(&self.root, &self.config, self.installed.as_ref());
                    }
                    self.status = if status.success() {
                        "Установлена последняя версия. Можно играть"
                    } else {
                        "Игра неожиданно завершилась"
                    }
                    .into();
                    self.child = None;
                }
                Err(e) => {
                    self.error = Some(e.to_string());
                    self.child = None;
                }
                _ => {}
            }
        }
        self.background_updates(ctx);
        self.auto_install(ctx);
        if self.config.channel == UpdateChannel::Legacy
            && self.inventory.is_none()
            && !self.engine_check_pending
            && self.launcher_receiver.is_none()
            && self.launcher_ready.is_none()
            && self.launcher_handoff.is_none()
            && !self.busy()
            && self.inspected_path.as_deref() != Some(self.config.data_path.as_str())
            && !self.config.data_path.trim().is_empty()
        {
            self.inspect(ctx);
        }
    }

    fn needs_update(&self, available: &Available) -> bool {
        updater::supported(available)
            && self.installed.as_ref().is_none_or(|installed| {
                installed.release.fingerprint().ok() != available.release.fingerprint().ok()
            })
    }

    fn auto_install(&mut self, ctx: &egui::Context) {
        if (self.config.auto_download || self.pending_play)
            && !self.busy()
            && !self.engine_check_pending
            && self.launcher_receiver.is_none()
            && self.launcher_ready.is_none()
            && self.launcher_handoff.is_none()
            && self.child.is_none()
            && self.available.as_ref().is_some_and(|available| {
                self.needs_update(available)
                    && self.blocked_update != available.release.fingerprint().ok()
            })
        {
            self.install(ctx);
        }
    }

    fn tick(&mut self, ctx: &egui::Context) {
        self.receive(ctx);
        self.advance_play();
    }

    fn resource_card(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        ui.heading(tr("Файлы оригинальной игры"));
        ui.label(tr("Выберите установленную игру или образ MDF/MDS либо ISO. Лаунчер скопирует файлы в свою библиотеку."));
        ui.add_enabled_ui(!self.busy() && self.child.is_none(), |ui| {
            ui.horizontal_wrapped(|ui| {
                if ui.button(tr("Выбрать папку")).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title(tr("Оригинальная игра или диск"))
                        .pick_folder()
                {
                    self.import_data(path, ctx);
                }
                if ui.button(tr("Выбрать образ диска")).clicked()
                    && let Some(path) = rfd::FileDialog::new()
                        .set_title(tr("Оригинальный образ Shadow Company"))
                        .add_filter(
                            tr("Образ игры"),
                            &["mds", "mdf", "iso", "MDS", "MDF", "ISO"],
                        )
                        .pick_file()
                {
                    self.import_data(path, ctx);
                }
            });
        });
        if self.inventory.is_some() || self.bundled_data().is_some() {
            ui.colored_label(ACCENT, tr("Файлы оригинала готовы"));
        } else if !self.config.data_path.is_empty() {
            ui.label(
                RichText::new(tr("Файлы оригинала проверяются при открытии лаунчера."))
                    .small()
                    .color(MUTED),
            );
        }
    }

    fn channels(&mut self, ui: &mut egui::Ui) {
        let mut channel = self.config.channel;
        ui.add_enabled_ui(!self.busy() && self.child.is_none(), |ui| {
            ui.horizontal(|ui| {
                for choice in UpdateChannel::ALL {
                    ui.selectable_value(&mut channel, choice, choice.label());
                }
            });
        });
        self.select_channel(channel);
    }

    fn select_channel(&mut self, channel: UpdateChannel) {
        if self.config.channel == channel || self.busy() || self.child.is_some() {
            return;
        }
        self.config.set_channel(channel);
        let active = Installed::load(&channel.install_root(&self.root));
        self.installed = active.as_ref().ok().cloned().flatten();
        self.background_receiver = None;
        self.next_update_check = Instant::now() + UPDATE_CHECK_INTERVAL;
        self.update_check_interval = UPDATE_CHECK_INTERVAL;
        self.available = None;
        self.blocked_update = None;
        self.pending_play = false;
        self.error = active.err().map(|e| format!("{e:#}"));
        self.status = match channel {
            UpdateChannel::Prod => "В выбранном канале пока нет сборки".into(),
            _ => format!(
                "Канал: {}. Обновление проверится перед запуском игры",
                channel.label()
            ),
        };
        self.save();
    }

    fn cached_channel_matches(&self) -> bool {
        let Some(installed) = &self.installed else {
            return false;
        };
        if installed.standalone() != (self.config.channel != UpdateChannel::Legacy) {
            return false;
        }
        let source = installed.source.as_str();
        source == self.config.manifest_url
            || (self.config.channel == UpdateChannel::Legacy
                && self.config.manifest_url == opensc_launcher::LEGACY_MANIFEST
                && matches!(
                    source,
                    opensc_launcher::OLD_MANIFEST | opensc_launcher::OLD_STABLE_MANIFEST
                ))
            || installed
                .release
                .fingerprint()
                .ok()
                .is_some_and(|fingerprint| {
                    self.config
                        .confirmed_releases
                        .get(&self.config.manifest_url)
                        == Some(&fingerprint)
                })
    }

    fn request_play(&mut self, ctx: &egui::Context) {
        if self.busy()
            || self.engine_check_pending
            || (self.launcher_receiver.is_some() && !self.launcher_check_quiet)
            || self.pending_play
            || self.child.is_some()
            || self.launcher_handoff.is_some()
        {
            return;
        }
        if !self.data_ready() {
            self.settings = true;
            return;
        }
        self.pending_play = true;
        self.blocked_update = None;
        self.engine_check_pending = true;
        self.background_receiver = None;
        self.launcher_check_quiet = false;
        self.check_launcher(ctx);
    }

    fn advance_play(&mut self) {
        if self.pending_play
            && !self.engine_check_pending
            && self.launcher_ready.is_none()
            && !self.busy()
            && self.launcher_receiver.is_none()
            && self.launcher_handoff.is_none()
            && self.error.is_none()
            && self.data_ready()
            && self
                .available
                .as_ref()
                .is_some_and(|a| updater::supported(a) && !self.needs_update(a))
        {
            self.pending_play = false;
            self.launch();
        }
    }

    fn background(&self, ui: &egui::Ui) {
        let rect = ui.max_rect();
        let painter = ui.painter();
        painter.rect_filled(rect, 0, BACKGROUND);
        let hero = if self.config.channel == UpdateChannel::Legacy {
            &self.hero
        } else {
            &self.still_water
        };
        if let Some(texture) = hero {
            let source = texture.size_vec2().x / texture.size_vec2().y;
            let aspect = rect.aspect_ratio();
            let (w, h) = if aspect > source {
                (1.0, source / aspect)
            } else {
                (aspect / source, 1.0)
            };
            let uv = egui::Rect::from_center_size(egui::pos2(0.5, 0.5), Vec2::new(w, h));
            painter.image(texture.id(), rect, uv, Color32::WHITE);
        }
        let mut fade = egui::Mesh::default();
        fade.colored_vertex(rect.left_top(), Color32::from_black_alpha(65));
        fade.colored_vertex(rect.right_top(), Color32::from_black_alpha(0));
        fade.colored_vertex(rect.left_bottom(), Color32::from_black_alpha(151));
        fade.colored_vertex(rect.right_bottom(), Color32::from_black_alpha(34));
        fade.indices.extend_from_slice(&[0, 1, 2, 1, 3, 2]);
        painter.add(egui::Shape::mesh(fade));
    }

    fn data_ready(&self) -> bool {
        self.config.channel != UpdateChannel::Legacy || self.data_path().is_some()
    }

    fn launch(&mut self) {
        self.save();
        if let Some(installed) = &self.installed {
            let result = if self.config.channel == UpdateChannel::Legacy {
                let Some(data) = self.data_path() else {
                    self.settings = true;
                    return;
                };
                installed.launch(&self.root, &data)
            } else {
                installed.launch_campaign(
                    &self.config.channel.install_root(&self.root),
                    self.config.language,
                )
            };
            match result {
                Ok(child) => {
                    self.child = Some(child);
                    self.status = "Игра запущена".into();
                }
                Err(error) => self.error = Some(format!("{error:#}")),
            }
        }
    }

    fn bundled_data(&self) -> Option<PathBuf> {
        let installed = self.installed.as_ref()?;
        let data = installed.release.data_directory.as_ref()?;
        let path = installed.directory(&self.root).ok()?.join(data);
        path.is_dir().then_some(path)
    }

    fn data_path(&self) -> Option<PathBuf> {
        if self.config.data_path.is_empty() {
            self.bundled_data()
        } else {
            self.inventory.as_ref().map(|i| i.root.clone())
        }
    }
}

impl eframe::App for Launcher {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        UI_LANGUAGE.with(|value| value.set(self.config.language));
        self.tick(ctx);
        self.poll_launcher(ctx);
        ctx.request_repaint_after(Duration::from_millis(if self.busy() { 100 } else { 500 }));
        self.dashboard(ctx);
        self.reports
            .show(ctx, &self.root, &self.config, self.installed.as_ref());
        if self.settings {
            let mut open = true;
            egui::Window::new(tr("Настройки лаунчера"))
                .id(egui::Id::new("launcher-settings"))
                .open(&mut open)
                .default_width(700.0)
                .vscroll(true)
                .show(ctx, |ui| {
                    ui.heading(tr("Язык интерфейса"));
                    let mut language = self.config.language;
                    ui.add_enabled_ui(!self.busy() && self.child.is_none(), |ui| { egui::ComboBox::from_id_salt("language")
                        .selected_text(language.native_name()).width(230.0)
                        .show_ui(ui, |ui| { for candidate in Locale::ALL { ui.selectable_value(&mut language, candidate, candidate.native_name()); } }); });
                    if language != self.config.language {
                        self.config.language = language;
                        install_fonts(ctx, language);
                        UI_LANGUAGE.with(|value| value.set(language));
                        self.save();
                    }
                    ui.label(RichText::new(tr("Выбор языка применяется в лаунчере и игре.")).small().color(MUTED));
                    ui.separator();
                    ui.heading(tr("Канал обновлений"));
                    self.channels(ui);
                    let automatic = tr("Загружать обновления игры автоматически");
                    if ui.checkbox(&mut self.config.auto_download, automatic).changed() {
                        self.save();
                    }
                    ui.label(RichText::new(tr("Выбор сохраняется автоматически. Обновления проверяются при открытии, каждые 5 минут и перед игрой. Фоновая проверка проходит незаметно.")).small().color(MUTED));
                    ui.separator();
                    if self.config.channel==UpdateChannel::Legacy {self.resource_card(ui, ctx);}
                    ui.separator();
                    if ui.add_enabled(!self.busy() && self.child.is_none() && self.installed.is_some(), egui::Button::new(tr("Проверить файлы движка"))).clicked() {
                        self.verify(ctx);
                    }
                    ui.label(RichText::new(tr(&format!("Лаунчер {}", env!("CARGO_PKG_VERSION")))).small().color(MUTED));
                });
            self.settings = open;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        if let Some(handoff) = &mut self.launcher_handoff {
            handoff.cancel();
        }
        self.cancel.store(true, Ordering::Relaxed);
    }
}

fn bytes(value: u64) -> String {
    if value >= 1024 * 1024 * 1024 {
        format!("{:.2} ГБ", value as f64 / (1024.0 * 1024.0 * 1024.0))
    } else if value >= 1024 * 1024 {
        format!("{:.1} МБ", value as f64 / (1024.0 * 1024.0))
    } else {
        format!("{:.1} КБ", value as f64 / 1024.0)
    }
}

fn install_fonts(ctx: &egui::Context, language: Locale) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        "opensc-latin".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../engine/crates/shadow-viewer/assets/fonts/DejaVuSans.ttf"
        ))),
    );
    for family in fonts.families.values_mut() {
        family.insert(0, "opensc-latin".into());
    }
    for locale in std::iter::once(language)
        .chain(Locale::ALL.into_iter().filter(|locale| *locale != language))
    {
        if let Some(bytes) = locale.cjk_font() {
            fonts.font_data.insert(
                locale.code().into(),
                std::sync::Arc::new(egui::FontData::from_static(bytes)),
            );
            for family in fonts.families.values_mut() {
                family.push(locale.code().into());
            }
        }
    }
    fonts.font_data.insert(
        "russo".into(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../engine/crates/shadow-viewer/assets/fonts/RussoOne-Regular.ttf"
        ))),
    );
    let mut display = fonts.families[&egui::FontFamily::Proportional].clone();
    display.insert(0, "russo".into());
    fonts
        .families
        .insert(egui::FontFamily::Name("display".into()), display);
    ctx.set_fonts(fonts);
}

#[cfg(test)]
#[path = "ui_tests.rs"]
mod tests;
