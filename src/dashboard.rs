//! The launcher shell only presents state. The existing updater owns all
//! verification, channel selection, offline launch and process handoff.
use super::*;
use egui::{Align2, FontId, Rect, Sense, Stroke, vec2};

const IVORY: Color32 = Color32::from_rgb(248, 242, 222);
const INK: Color32 = Color32::from_rgb(14, 21, 22);

const OK: Color32 = Color32::from_rgb(116, 210, 161);

#[derive(Default)]
pub(super) struct Desk {
    paused: Arc<AtomicBool>,
    pause_started: Option<Instant>,
    details: bool,
    history: bool,
}

impl Desk {
    pub(super) fn reset_transfer(&mut self) -> Arc<AtomicBool> {
        self.pause_started = None;
        self.paused.store(false, Ordering::Relaxed);
        self.paused.clone()
    }

    fn toggle_pause(&mut self, start: &mut Option<Instant>, now: Instant) {
        if let Some(at) = self.pause_started.take() {
            if let Some(begin) = start {
                *begin += now.saturating_duration_since(at);
            }
        } else {
            self.pause_started = Some(now);
        }
        self.paused
            .store(self.pause_started.is_some(), Ordering::Relaxed);
    }
}

fn display(size: f32) -> FontId {
    FontId::new(size, egui::FontFamily::Name("display".into()))
}

fn platform(id: &str) -> &str {
    match id {
        "windows-x86_64" => "Windows x64",
        "macos-x86_64" => "macOS Intel",
        "macos-aarch64" => "macOS Apple Silicon",
        "linux-x86_64" => "Linux x64",
        "linux-aarch64" => "Linux ARM64",
        other => other,
    }
}

fn tab(ui: &mut egui::Ui, label: &str, active: bool, enabled: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(
        vec2(88., 64.),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let color = if active {
        ACCENT
    } else if enabled && response.hovered() {
        IVORY
    } else {
        MUTED
    };
    if active || enabled && response.hovered() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, 0, Color32::from_white_alpha(9));
        ui.painter().rect_filled(
            Rect::from_min_size(rect.left_bottom() - vec2(0., 3.), vec2(rect.width(), 3.)),
            0,
            color,
        );
    }
    ui.painter().text(
        rect.center(),
        Align2::CENTER_CENTER,
        label,
        display(15.),
        color,
    );
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, enabled, active, label)
    });
    enabled
        && response
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .clicked()
}

fn brand(ui: &mut egui::Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(175., 64.), Sense::hover());
    let p = ui.painter();
    let start = r.left_center() + vec2(1., -14.);
    // A pair of cut corners makes the Z readable at small sizes.
    for points in [
        [(2., 0.), (33., 0.), (27., 6.), (0., 6.)],
        [(26., 0.), (33., 0.), (7., 28.), (0., 28.)],
        [(6., 22.), (33., 22.), (31., 28.), (0., 28.)],
    ] {
        p.add(egui::Shape::convex_polygon(
            points.map(|(x, y)| start + vec2(x, y)).to_vec(),
            ACCENT,
            Stroke::NONE,
        ));
    }
    p.text(
        r.left_center() + vec2(44., -6.),
        Align2::LEFT_CENTER,
        "ZAIKIN",
        display(20.),
        IVORY,
    );
    p.text(
        r.left_center() + vec2(45., 11.),
        Align2::LEFT_CENTER,
        "INTERACTIVE",
        FontId::monospace(10.8),
        MUTED,
    );
}

impl Launcher {
    pub(super) fn dashboard(&mut self, ctx: &egui::Context) {
        egui::TopBottomPanel::top("header")
            .exact_height(64.)
            .frame(
                egui::Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(28, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(64.);
                    ui.spacing_mut().item_spacing.x = 0.;
                    brand(ui);
                    let enabled = !self.busy() && self.child.is_none() && !self.pending_play;
                    for channel in UpdateChannel::ALL {
                        if tab(ui, channel.label(), channel == self.config.channel, enabled) {
                            self.select_channel(channel);
                        }
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.;
                        ui.spacing_mut().button_padding = vec2(11., 9.);
                        if ui
                            .button(RichText::new(tr("НАСТРОЙКИ")).size(12.))
                            .clicked()
                        {
                            self.settings = !self.settings;
                        }
                        if ui
                            .add(
                                egui::Button::new(
                                    RichText::new(tr("СООБЩИТЬ ОБ ОШИБКЕ"))
                                        .size(12.)
                                        .color(MUTED),
                                )
                                .frame(false),
                            )
                            .clicked()
                        {
                            self.reports.open = true;
                        }
                    });
                });
            });
        egui::TopBottomPanel::bottom("version")
            .exact_height(36.)
            .frame(
                egui::Frame::new()
                    .fill(BACKGROUND)
                    .inner_margin(egui::Margin::symmetric(32, 6)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.set_height(22.);
                    ui.label(
                        RichText::new(tr(&self.launcher_status))
                            .size(11.)
                            .color(MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            RichText::new(platform(&opensc_launcher::platform()))
                                .monospace()
                                .size(11.)
                                .color(MUTED),
                        );
                        ui.separator();
                        if ui.link(RichText::new(tr("Журнал")).size(12.)).clicked() {
                            self.desk.history = true;
                        }
                    });
                });
            });
        egui::TopBottomPanel::bottom("download")
            .min_height(126.)
            .frame(
                egui::Frame::new()
                    .fill(INK)
                    .inner_margin(egui::Margin::symmetric(32, 18)),
            )
            .show(ctx, |ui| {
                self.delivery(ui, ctx);
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BACKGROUND))
            .show(ctx, |ui| {
                self.background(ui);
                self.cover(ui);
            });
        self.draw_details(ctx);
    }

    fn cover(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        let legacy = self.config.channel == UpdateChannel::Legacy;
        let prod = self.config.channel == UpdateChannel::Prod;
        let scale = (rect.height() / 535.)
            .min(rect.width() / 1160.)
            .clamp(0.69, 1.45);
        let start = rect.left_center() + vec2(rect.width() * 0.045, -151. * scale);
        let p = ui.painter();
        let at = |x, y| start + vec2(x, y) * scale;
        p.line_segment([at(0., 0.), at(34., 0.)], Stroke::new(2.0_f32, ACCENT));
        let tag = tr(if legacy {
            "OPENSC   /   LEGACY"
        } else if prod {
            "ZERO MANDATE   /   PROD"
        } else {
            "ГЛАВА  01     /     ВАЛЬДБРЮК"
        });
        p.text(
            at(46., 0.),
            Align2::LEFT_CENTER,
            tag,
            FontId::monospace(14. * scale),
            ACCENT,
        );
        for (i, line) in (if legacy {
            ["OPENSC", "LEGACY"]
        } else {
            ["ZERO", "MANDATE"]
        })
        .into_iter()
        .enumerate()
        {
            p.text(
                at(-3., 63. + 76. * i as f32),
                Align2::LEFT_CENTER,
                line,
                display(85. * scale),
                IVORY,
            );
        }
        let subtitle = if legacy {
            tr("Новый движок. Знакомые операции.")
        } else if prod {
            tr("В выбранном канале пока нет сборки")
        } else {
            tr("Тихая вода")
        };
        p.text(
            at(1., 211.),
            Align2::LEFT_CENTER,
            subtitle,
            FontId::proportional(if legacy || prod { 18. } else { 26. } * scale),
            IVORY,
        );
        let action = Rect::from_min_size(at(0., 261.), vec2(210., 42.) * scale.max(0.9));
        if ui
            .put(
                action,
                egui::Button::new(
                    RichText::new(tr("Об игре и выпуске"))
                        .size(14.)
                        .color(IVORY),
                )
                .fill(Color32::from_black_alpha(119))
                .stroke(Stroke::new(1.0_f32, Color32::from_white_alpha(102)))
                .corner_radius(3),
            )
            .clicked()
        {
            self.desk.details = true;
        }
    }

    fn draw_details(&mut self, ctx: &egui::Context) {
        egui::Window::new(tr("Об игре и выпуске"))
            .id("game-details".into())
            .open(&mut self.desk.details)
            .default_width(530.)
            .vscroll(true)
            .show(ctx, |ui| {
                match self.config.channel {
                    UpdateChannel::Legacy => {
                        ui.heading("OpenSC Legacy");
                        ui.label(tr("Выберите папку игры или образ MDF/MDS в настройках. Лаунчер сам скопирует игровые данные и будет обновлять движок."));
                    }
                    UpdateChannel::Prod => {
                        ui.heading("Zero Mandate · Prod");
                    }
                    UpdateChannel::Test => {
                        ui.heading(format!("Zero Mandate · {}", tr("Тихая вода")));
                        ui.label(tr("Примите штаб у водохранилища и сверьте документы с архивом. Все ресурсы входят в игру."));
                    }
                }
                ui.separator();
                let release = self.available.as_ref().map(|a| &a.release)
                    .or_else(|| self.installed.as_ref().map(|i| &i.release));
                let Some(release) = release else {
                    ui.label(tr(&self.status));
                    return;
                };
                ui.label(RichText::new(&release.version).monospace().color(ACCENT));
                ui.label(&release.notes);
                ui.separator();
                ui.strong(tr("Платформы этого выпуска"));
                let local = opensc_launcher::platform();
                for id in release.entrypoints.keys() {
                    let size = release.files_for(id).map(|f| f.size).sum();
                    let color = if id == &local { OK } else { MUTED };
                    ui.colored_label(color, format!("{}   /   {}", platform(id), tr(&bytes(size))));
                }
            });
        egui::Window::new(tr("Журнал"))
            .id("launcher-activity".into())
            .open(&mut self.desk.history)
            .default_width(580.)
            .vscroll(true)
            .show(ctx, |ui| {
                ui.label(tr(&self.launcher_status));
                for line in self.activity.iter().rev().take(20) {
                    ui.separator();
                    ui.label(tr(line));
                }
            });
    }

    pub(super) fn primary_action(&self) -> (String, bool) {
        let unavailable = (self.config.channel == UpdateChannel::Prod && self.available.is_none())
            || self
                .available
                .as_ref()
                .is_some_and(|a| !updater::supported(a));
        let prompt = if unavailable {
            "НЕТ СБОРКИ"
        } else if self.child.is_some() {
            "ИГРА ЗАПУЩЕНА"
        } else if self.busy() || self.pending_play || self.engine_check_pending {
            if self.importing {
                "ИМПОРТ…"
            } else if self.desk.pause_started.is_some() {
                "ПАУЗА"
            } else if self.progress.is_some() {
                "ЗАГРУЗКА…"
            } else {
                "ПРОВЕРКА…"
            }
        } else if self
            .available
            .as_ref()
            .is_some_and(|a| self.needs_update(a))
        {
            if self.blocked_update.is_some() && self.error.is_some() {
                "ПОВТОРИТЬ"
            } else if self.installed.is_none() {
                "СКАЧАТЬ ИГРУ"
            } else {
                "ОБНОВИТЬ"
            }
        } else if !self.data_ready() {
            "ВЫБРАТЬ ФАЙЛЫ"
        } else if self.installed.is_none() {
            "Проверить обновления"
        } else {
            "ИГРАТЬ"
        };
        (tr(prompt), !unavailable && self.idle())
    }

    fn refresh_releases(&mut self, ctx: &egui::Context) {
        self.engine_check_pending = true;
        self.background_receiver = None;
        self.launcher_check_quiet = false;
        self.check_launcher(ctx);
    }

    // A transfer or a channel probe must never queue a game launch.
    pub(super) fn activate_primary(&mut self, ctx: &egui::Context) {
        if !self.primary_action().1 {
            return;
        }
        if self
            .available
            .as_ref()
            .is_some_and(|a| self.needs_update(a))
        {
            self.blocked_update = None;
            self.install(ctx);
        } else if self.installed.is_none() && self.data_ready() {
            self.refresh_releases(ctx);
        } else {
            self.request_play(ctx);
        }
    }

    fn idle(&self) -> bool {
        !self.busy()
            && !self.engine_check_pending
            && !self.pending_play
            && (self.launcher_receiver.is_none() || self.launcher_check_quiet)
            && self.child.is_none()
            && self.launcher_handoff.is_none()
            && self.launcher_ready.is_none()
    }

    fn delivery(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        let width = ui.available_width();
        let button_width = (width * 0.218).clamp(220., 315.);
        ui.horizontal_top(|ui| {
            let left = width - button_width - 22.;
            ui.allocate_ui_with_layout(
                vec2(left, 83.),
                egui::Layout::top_down(egui::Align::Min),
                |ui| {
                    ui.set_width(left);
                    ui.spacing_mut().item_spacing = vec2(10., 6.);
                    if self.progress.is_some() {
                        self.transfer(ui);
                    } else {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(if self.config.channel == UpdateChannel::Legacy {
                                    "OpenSC"
                                } else {
                                    "Zero Mandate"
                                })
                                .font(display(17.))
                                .color(IVORY),
                            );
                            ui.label(
                                RichText::new(self.config.channel.label().to_uppercase())
                                    .monospace()
                                    .color(ACCENT),
                            );
                            if let Some(installed) = &self.installed {
                                ui.add(
                                    egui::Label::new(
                                        RichText::new(&installed.release.version)
                                            .size(12.)
                                            .color(MUTED),
                                    )
                                    .truncate(),
                                );
                            }
                        });
                        ui.horizontal(|ui| {
                            if self.busy() {
                                ui.spinner();
                            } else {
                                let color = if self.error.is_some() {
                                    Color32::LIGHT_RED
                                } else if self.installed.is_some()
                                    && self.available.as_ref().is_some_and(|a| {
                                        updater::supported(a) && !self.needs_update(a)
                                    })
                                {
                                    OK
                                } else {
                                    ACCENT
                                };
                                let (dot, _) =
                                    ui.allocate_exact_size(vec2(8., 14.), Sense::hover());
                                ui.painter().circle_filled(dot.center(), 3.6, color);
                            }
                            let message = if let Some(error) = &self.error {
                                tr(error)
                            } else if let Some(release) = self.available.as_ref().filter(|a| {
                                !self.config.auto_download
                                    && self.needs_update(a)
                                    && self.blocked_update.is_none()
                                    && !self.busy()
                                    && self.child.is_none()
                            }) {
                                tr(&format!("Доступна версия {}", release.release.version))
                            } else {
                                tr(&self.status)
                            };
                            ui.add(
                                egui::Label::new(RichText::new(&message).size(14.).color(
                                    if self.error.is_some() {
                                        Color32::LIGHT_RED
                                    } else {
                                        IVORY
                                    },
                                ))
                                .truncate(),
                            )
                            .on_hover_text(&message);
                        });
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().button_padding = vec2(9., 5.);
                            ui.add_enabled_ui(self.idle(), |ui| {
                                if ui.button(tr("Проверить обновления")).clicked()
                                {
                                    self.refresh_releases(ctx);
                                }
                                if ui
                                    .add_enabled(
                                        self.installed.is_some(),
                                        egui::Button::new(tr("Проверить и восстановить")),
                                    )
                                    .clicked()
                                {
                                    self.verify(ctx);
                                }
                            });
                            if self
                                .available
                                .as_ref()
                                .is_some_and(|a| !updater::supported(a))
                                && self.config.channel != UpdateChannel::Legacy
                                && ui.link("OpenSC Legacy").clicked()
                            {
                                self.select_channel(UpdateChannel::Legacy);
                            }
                        });
                    }
                },
            );
            ui.add_space(10.);
            ui.vertical_centered(|ui| {
                ui.set_width(button_width);
                let (text, enabled) = self.primary_action();
                let label_width = ui
                    .painter()
                    .layout_no_wrap(text.clone(), display(20.), BACKGROUND)
                    .size()
                    .x;
                let size = (20. * (button_width - 20.) / label_width.max(1.)).clamp(13., 20.);
                ui.spacing_mut().button_padding = vec2(5., 6.);
                let button =
                    egui::Button::new(RichText::new(&text).font(display(size)).color(BACKGROUND))
                        .fill(ACCENT)
                        .corner_radius(3)
                        .min_size(vec2(button_width, 64.));
                let response = ui
                    .add_enabled(enabled, button)
                    .on_hover_cursor(egui::CursorIcon::PointingHand);
                if response.clicked() {
                    self.activate_primary(ctx);
                }
                if enabled && text == tr("ИГРАТЬ") && label_width < button_width - 96. {
                    let c = response.rect.left_center() + vec2(33., 0.);
                    ui.painter().add(egui::Shape::convex_polygon(
                        vec![c - vec2(5., 8.), c + vec2(8., 0.), c + vec2(-5., 8.)],
                        BACKGROUND,
                        Stroke::NONE,
                    ));
                }
                ui.add(
                    egui::Label::new(
                        RichText::new(tr("Проверка каждые 5 минут и перед игрой"))
                            .size(10.)
                            .color(MUTED),
                    )
                    .truncate(),
                );
            });
        });
    }

    fn transfer(&mut self, ui: &mut egui::Ui) {
        let Some(progress) = self.progress.as_ref() else {
            return;
        };
        let fraction = (progress.downloaded as f64 / progress.total.max(1) as f64).min(1.);
        let now = Instant::now();
        let moving = self.desk.pause_started.unwrap_or(now);
        let elapsed = self.download_started.map_or(0., |start| {
            moving.saturating_duration_since(start).as_secs_f64()
        });
        let mut detail = tr(&format!(
            "{} / {}",
            bytes(progress.downloaded),
            bytes(progress.total)
        ));
        if elapsed >= 0.5 && progress.downloaded > 0 && self.desk.pause_started.is_none() {
            let rate = progress.downloaded as f64 / elapsed;
            let seconds =
                (progress.total.saturating_sub(progress.downloaded) as f64 / rate).ceil() as u64;
            let speed = tr(&bytes(rate as u64));
            let unit = UI_LANGUAGE.with(|l| {
                if matches!(l.get(), Locale::Russian | Locale::Ukrainian) {
                    "с"
                } else {
                    "s"
                }
            });
            detail.push_str(&format!(
                "   ·   {speed}/{unit}   ·   ~{}:{:02}",
                seconds / 60,
                seconds % 60
            ));
        }
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("{:.1}%", fraction * 100.))
                    .font(display(15.))
                    .color(ACCENT),
            );
            ui.add(
                egui::Label::new(
                    RichText::new(format!("{}   ·   {}", tr(&self.status), progress.file))
                        .size(13.),
                )
                .truncate(),
            )
            .on_hover_text(&progress.file);
        });
        ui.add(
            egui::ProgressBar::new(fraction as f32)
                .desired_height(6.)
                .fill(ACCENT),
        );
        ui.horizontal(|ui| {
            ui.spacing_mut().button_padding = vec2(9., 6.);
            ui.label(RichText::new(detail).size(12.).color(MUTED));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let stop = if self.importing {
                    "Отменить импорт"
                } else {
                    "Остановить загрузку"
                };
                if ui.button(tr(stop)).clicked() {
                    self.cancel.store(true, Ordering::Relaxed);
                    self.desk.reset_transfer();
                    self.pending_play = false;
                    if !self.importing {
                        self.blocked_update = self
                            .available
                            .as_ref()
                            .and_then(|a| a.release.fingerprint().ok());
                    }
                }
                if !self.importing && !self.cancel.load(Ordering::Relaxed) {
                    let label = if self.desk.pause_started.is_some() {
                        tr("Продолжить")
                    } else {
                        tr("Пауза")
                    };
                    if ui.button(label).clicked() {
                        self.desk.toggle_pause(&mut self.download_started, now);
                    }
                }
            });
        });
    }
}
