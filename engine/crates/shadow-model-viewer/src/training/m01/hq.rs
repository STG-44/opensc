//! Live CH01 dossier. The simulation owns every fact shown on these pages.
use super::{
    Squad,
    campaign::{SUPPLIES, Supply},
};
use crate::{
    localization::Language,
    training::{DIAGNOSTIC_PANEL_WIDTH, MapCamera},
    ui_controls::{ButtonVisualState, UiButton},
};
use bevy::{prelude::*, text::FontSize};
use shadow_model_viewer::campaign::Availability;
use shadow_model_viewer::campaign::ItemLocation;

#[derive(Component, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum View {
    #[default]
    Field,
    Dialogue {
        member: usize,
        object: usize,
    },
    Menu,
    Headquarters,
    Personnel,
    Inventory,
    Finance,
    Archive,
}

impl View {
    pub fn open(self) -> bool {
        self != Self::Field
    }

    pub fn navigate(self, keys: &ButtonInput<KeyCode>, click: Option<Self>) -> Self {
        if matches!(self, Self::Menu | Self::Dialogue { .. }) {
            return self;
        }
        if keys.just_pressed(KeyCode::KeyI) {
            return if self == Self::Inventory {
                Self::Field
            } else {
                Self::Inventory
            };
        }
        if keys.just_pressed(KeyCode::Tab) {
            return if self.open() {
                Self::Field
            } else {
                Self::Headquarters
            };
        }
        if !self.open() {
            return self;
        }
        if keys.just_pressed(KeyCode::Escape) {
            Self::Field
        } else if keys.just_pressed(KeyCode::Digit1) {
            Self::Headquarters
        } else if keys.just_pressed(KeyCode::Digit2) {
            Self::Personnel
        } else if keys.just_pressed(KeyCode::Digit3) {
            Self::Inventory
        } else if keys.just_pressed(KeyCode::Digit4) {
            Self::Finance
        } else if keys.just_pressed(KeyCode::Digit5) {
            Self::Archive
        } else {
            click.unwrap_or(self)
        }
    }
}

#[derive(Component)]
pub(super) struct Panel;

#[derive(Component)]
pub(super) enum Label {
    Heading,
    Main,
    Detail,
    Hint,
}

fn money(pfennigs: i64, ru: bool) -> String {
    let amount = pfennigs.unsigned_abs();
    let sign = if pfennigs < 0 { "−" } else { "" };
    let separator = if ru { ',' } else { '.' };
    format!("{sign}{}{separator}{:02} DM", amount / 100, amount % 100)
}

fn pages(squad: &Squad, ru: bool) -> [String; 4] {
    let Some(session) = &squad.campaign else {
        return Default::default();
    };
    let state = &session.state;
    let mission = &squad.mission;
    let company = state.company();
    let t = |a: &'static str, b: &'static str| if ru { a } else { b };
    let hint = t(
        "F5  Сохранить       F9  Загрузить       Tab  К карте",
        "F5  Save       F9  Load       Tab  Return to map",
    );
    if squad.view == View::Archive {
        use super::{archive::Source, interaction::Action};
        let person = &squad.members[squad.command_actor().unwrap_or(squad.commander)];
        let mut rows = Vec::new();
        for document in &mission.documents {
            let title = match document {
                Action::Lease => t("Договор аренды · стол", "Lease · desk"),
                Action::Inventory => t("Опись имущества · шкаф", "Inventory · cabinet"),
                Action::Manifest => t("Копия накладной · ящик", "Manifest copy · archive box"),
                _ => continue,
            };
            let source = match person
                .character
                .map(|id| session.archive.source(*document, id))
            {
                Some(Source::Read) => t("Прочитано лично", "Read in person"),
                Some(Source::Briefing) => t("Из доклада", "Team briefing"),
                _ => t("Нет сведений о прочтении", "No reading recorded"),
            };
            rows.push(format!("{title}     /     {source}"));
        }
        if rows.is_empty() {
            rows.push(t("Документы ещё не найдены.", "No documents found yet.").into());
        }
        let report = if mission.reported() {
            let author = session
                .archive
                .speaker()
                .and_then(|id| squad.members.iter().find(|m| m.character == Some(id)))
                .map_or(
                    t("автор неизвестен", "speaker unknown"),
                    |m| m.actor.display_name.as_str(),
                );
            format!(
                "{}   ·   {author}   ·   +{} {}",
                t("Доклад команде", "Team briefing"),
                state.elapsed_minutes(),
                t("мин", "min")
            )
        } else {
            t(
                "Доклада ещё не было.",
                "The team has yet to receive a report.",
            )
            .to_owned()
        };
        return [
            format!(
                "{}   /   {}",
                t("Архив штаба", "HQ archive"),
                person.actor.display_name
            ),
            rows.join("\n\n"),
            format!("{report}\n{}", t("Q   Сменить бойца", "Q   Switch person")),
            hint.into(),
        ];
    }
    if squad.view == View::Finance {
        let report = state.finances();
        let lease = if mission.base_lease() {
            t(
                "Штаб арендован. Сумма аренды не указана.",
                "HQ leased. Rent has not been specified.",
            )
        } else {
            t(
                "Аренда ещё не зарегистрирована.",
                "Lease not yet registered.",
            )
        };
        let receipts = if report.postings == 0 {
            t(
                "Проводок пока нет. Сумма аванса не указана.",
                "No postings yet. The advance amount is unspecified.",
            )
            .to_string()
        } else {
            format!("{}   ·   {}", t("Проводок", "Postings"), report.postings)
        };
        return [
            t("Финансы компании", "Company finances").into(),
            format!(
                "{}    {}\n\n{}    {}      /      {}    {}",
                t("Учтено в кассе", "Recorded cash"),
                money(report.cash_pfennigs, ru),
                t("Обязательства", "Outstanding"),
                money(report.outstanding_pfennigs, ru),
                t("К оплате", "Due"),
                money(report.due_pfennigs, ru)
            ),
            format!("{lease}\n{receipts}"),
            hint.into(),
        ];
    }
    if squad.view == View::Inventory {
        let index = squad.command_actor().unwrap_or(squad.commander);
        let actor = &squad.members[index].actor;
        let carried = super::roster::supplies(squad, index, ru);
        let unlocked = mission.reported();
        return [
            format!("{}   /   {}", t("Имущество","Supplies"),actor.display_name),
            format!("{}   ·   {carried}",t("При себе","Carrying")),
            if unlocked {
                t("Выберите предмет для выдачи. Повторный выбор вернёт его в шкаф.\nВыдайте куртку бойцу, затем нажмите E, чтобы надеть или снять её.",
                  "Choose an item to issue it. Choose it again to return it to HQ.\nAfter issuing the jacket, press E to put it on or take it off.")
            } else {
                t("Выдача откроется после доклада команде.", "Finish the team report to issue supplies.")
            }.into(),
            t("Q  Сменить бойца      F5  Сохранить      F9  Загрузить      Tab  К карте",
              "Q  Switch person      F5  Save      F9  Load      Tab  Map").into(),
        ];
    }
    if squad.view == View::Personnel {
        let mut rows = Vec::new();
        for person in company.characters() {
            let Some(member) = squad
                .members
                .iter()
                .find(|m| m.character == Some(person.id))
            else {
                continue;
            };
            let name = &member.actor.display_name;
            let role = if squad.members[squad.commander].character == Some(person.id) {
                t("Командир", "Commander")
            } else {
                t("В отряде", "Squad member")
            };
            let status = if state
                .active()
                .is_some_and(|job| job.members.contains(&person.id))
            {
                t("На задании", "Deployed")
            } else if person.availability == Availability::Available {
                t("Доступен", "Available")
            } else {
                t("Недоступен", "Unavailable")
            };
            rows.push(format!("{name}     /     {role}     ·     {status}"));
        }
        return [
            format!("{}   /   {:02}",t("Личный состав","Personnel"),company.characters().len()),
            rows.join("\n\n"),
            t("На карте выберите одного бойца и нажмите K, чтобы назначить командира.\nG собирает отряд у командира.",
              "Select one person on the map and press K to appoint the commander.\nPress G to regroup.").into(),
            hint.into(),
        ];
    }

    let title = if mission.revisiting() {
        t("Возвращение в Вальдбрюк", "Return to Waldbrück")
    } else if mission.reported() {
        t("Итоги прибытия", "Arrival debrief")
    } else {
        t("Тихая вода", "Still Water")
    };
    let lease = if mission.base_lease() {
        t(
            "Штаб арендован. Имущество зарегистрировано.",
            "HQ leased. Property registered.",
        )
    } else {
        t(
            "Изучите договор аренды и зарегистрируйте имущество.",
            "Review the lease and register the property.",
        )
    };
    let archive = if state.outcomes().next().is_some() {
        t(
            "В описи архива есть расхождение. Следующая зацепка — архивариус.",
            "The archive manifest does not match. Next lead — the archivist.",
        )
    } else if mission.manifest_mismatch() {
        t(
            "Обнаружено расхождение в описи. Доложите команде.",
            "Discrepancy found in the manifest. Report to the team.",
        )
    } else {
        t(
            "Сопоставьте документы об архиве.",
            "Compare the archive documents.",
        )
    };
    let mut details = Vec::new();
    if let Some(result) = state.outcomes().next() {
        details.push(format!(
            "{}   ·   {} {}   ·   {} {}",
            t("Доклад принят", "Report accepted"),
            result.elapsed_minutes,
            t("мин", "min"),
            result.members.len(),
            t("чел.", "people")
        ));
    }
    if mission.dry_room_offered() {
        details.push(t("Отто предложил сухую подсобку.", "Otto offered a dry room.").into());
    } else if mission.otto_lamp_repaired() {
        details.push(t("Лампа Отто починена.", "Otto’s lamp repaired.").into());
    } else if mission.lamp_requested() {
        details.push(
            t(
                "Отто просит починить лампу.",
                "Otto asked for help with the lamp.",
            )
            .into(),
        );
    }
    if let Some(exchange) = session.district.exchange {
        let name = exchange
            .speaker
            .and_then(|id| squad.members.iter().find(|m| m.character == Some(id)))
            .map(|m| m.actor.display_name.as_str());
        let line = match exchange.reply {
            super::dialogue::Reply::Accept => {
                t("Договорились помочь Отто.", "Agreed to help Otto.")
            }
            super::dialogue::Reply::Later => t(
                "Отложили разговор с Отто.",
                "Postponed the conversation with Otto.",
            ),
            super::dialogue::Reply::Decline => t(
                "Отказались от ремонта лампы.",
                "Declined to repair the lamp.",
            ),
        };
        if !mission.lamp_requested() || exchange.reply != super::dialogue::Reply::Accept {
            details.push(name.map_or_else(|| line.to_owned(), |n| format!("{n} · {line}")));
        }
    }
    if mission.reported() && !mission.revisiting() {
        details.push(t("V  Вернуться утром", "V  Return in the morning").into());
    }
    [
        title.into(),
        format!("{lease}\n\n{archive}"),
        details.join("\n"),
        hint.into(),
    ]
}

pub(super) fn spawn(
    mut commands: Commands,
    camera: Single<Entity, With<MapCamera>>,
    mut fonts: ResMut<Assets<Font>>,
    language: Res<Language>,
) {
    let ru = *language == Language::Russian;
    let font = fonts.add(Font::from_bytes(
        include_bytes!("../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf").to_vec(),
    ));
    let style = |size| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let overlay = commands
        .spawn((
            Panel,
            UiTargetCamera(*camera),
            GlobalZIndex(40),
            Node {
                position_type: PositionType::Absolute,
                left: px(DIAGNOSTIC_PANEL_WIDTH),
                top: px(0),
                bottom: px(0),
                right: px(0),
                display: Display::None,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::srgba(0.012, 0.025, 0.018, 0.48)),
        ))
        .id();
    let paper = commands
        .spawn((
            ChildOf(overlay),
            Node {
                width: px(768),
                height: px(464),
                padding: UiRect::all(px(32)),
                border: UiRect::top(px(4)),
                row_gap: px(20),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgb(0.065, 0.103, 0.096)),
            BorderColor::all(Color::srgb(0.92, 0.69, 0.34)),
        ))
        .id();
    let gold = Color::srgb(0.96, 0.77, 0.47);
    let pale = Color::srgb(0.9, 0.93, 0.87);
    commands.spawn((
        ChildOf(paper),
        Text::new(if ru {
            "ZERO MANDATE     /     M01     /     ВАЛЬДБРЮК"
        } else {
            "ZERO MANDATE     /     M01     /     WALDBRÜCK"
        }),
        style(14.),
        TextColor(gold),
    ));
    let tabs = commands
        .spawn((
            ChildOf(paper),
            Node {
                column_gap: px(8),
                ..default()
            },
        ))
        .id();
    for (view, label) in [
        (View::Headquarters, if ru { "1  Штаб" } else { "1  HQ" }),
        (
            View::Personnel,
            if ru {
                "2  Состав"
            } else {
                "2  Personnel"
            },
        ),
        (
            View::Inventory,
            if ru {
                "3  Имущество"
            } else {
                "3  Supplies"
            },
        ),
        (
            View::Finance,
            if ru {
                "4  Финансы"
            } else {
                "4  Finance"
            },
        ),
        (View::Archive, if ru { "5  Архив" } else { "5  Archive" }),
        (View::Field, if ru { "Esc  Карта" } else { "Esc  Map" }),
    ] {
        let button = commands
            .spawn((
                ChildOf(tabs),
                UiButton,
                view,
                Node {
                    flex_grow: 1.,
                    height: px(44),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::BLACK),
            ))
            .id();
        commands.spawn((
            ChildOf(button),
            Text::new(label),
            style(16.),
            TextColor(pale),
        ));
    }
    for (label, size, color) in [
        (Label::Heading, 31., pale),
        (Label::Main, 18., pale),
        (Label::Detail, 17., gold),
        (Label::Hint, 15., Color::srgb(0.7, 0.8, 0.75)),
    ] {
        if matches!(label, Label::Detail) {
            let row = commands
                .spawn((
                    ChildOf(paper),
                    StockRow,
                    Node {
                        display: Display::None,
                        column_gap: px(8),
                        ..default()
                    },
                ))
                .id();
            for action in SUPPLIES
                .map(StockAction::Transfer)
                .into_iter()
                .chain([StockAction::Wear])
            {
                let button = commands
                    .spawn((
                        ChildOf(row),
                        UiButton,
                        StockButton(action),
                        Node {
                            flex_grow: 1.,
                            height: px(46),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::Center,
                            ..default()
                        },
                        BackgroundColor(Color::BLACK),
                    ))
                    .id();
                commands.spawn((
                    ChildOf(button),
                    StockLabel(action),
                    Text::default(),
                    style(16.),
                    TextColor(pale),
                ));
            }
        }
        let mut node = Node::default();
        if matches!(label, Label::Detail) {
            node.flex_grow = 1.;
        }
        commands.spawn((
            ChildOf(paper),
            label,
            Text::default(),
            style(size),
            TextColor(color),
            node,
        ));
    }
}

pub(super) fn refresh(
    squad: Res<Squad>,
    language: Res<Language>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut buttons: Query<(&View, &ButtonVisualState, &mut BackgroundColor)>,
    mut labels: Query<(&Label, &mut Text)>,
) {
    let display = if matches!(
        squad.view,
        View::Headquarters | View::Personnel | View::Inventory | View::Finance | View::Archive
    ) {
        Display::Flex
    } else {
        Display::None
    };
    if panel.display != display {
        panel.display = display;
    }
    if display == Display::None {
        return;
    }
    for (tab, state, mut color) in &mut buttons {
        let shade = if *tab == squad.view {
            Color::srgb(0.2, 0.37, 0.29)
        } else if *state == ButtonVisualState::Hovered {
            Color::srgb(0.23, 0.3, 0.28)
        } else {
            Color::srgb(0.12, 0.18, 0.16)
        };
        color.set_if_neq(BackgroundColor(shade));
    }
    let content = pages(&squad, *language == Language::Russian);
    for (label, mut text) in &mut labels {
        let index = match label {
            Label::Heading => 0,
            Label::Main => 1,
            Label::Detail => 2,
            Label::Hint => 3,
        };
        if text.0 != content[index] {
            text.0.clone_from(&content[index]);
        }
    }
}
#[derive(Component)]
pub(super) struct StockRow;
#[derive(Clone, Copy)]
enum StockAction {
    Transfer(Supply),
    Wear,
}
#[derive(Component)]
pub(super) struct StockButton(StockAction);
#[derive(Component)]
pub(super) struct StockLabel(StockAction);

pub(super) fn dossier_input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    preview: Res<crate::training::Preview>,
    buttons: Query<(&StockButton, &ButtonVisualState)>,
    mut squad: ResMut<Squad>,
) {
    if !matches!(squad.view, View::Inventory | View::Archive)
        || !window.focused
        || preview.screenshot.is_some()
        || keys.any_just_pressed([KeyCode::F5, KeyCode::F9, KeyCode::KeyV])
    {
        return;
    }
    let index = squad.command_actor().unwrap_or(squad.commander);
    if keys.just_pressed(KeyCode::KeyQ) {
        let next = (index + 1) % squad.members.len();
        squad.select_where(|i, _| i == next);
        return;
    }
    if squad.view != View::Inventory || !squad.mission.reported() {
        return;
    }
    let action = if keys.just_pressed(KeyCode::KeyJ) {
        Some(StockAction::Transfer(Supply::Jacket))
    } else if keys.just_pressed(KeyCode::KeyM) {
        Some(StockAction::Transfer(Supply::FirstAid))
    } else if keys.just_pressed(KeyCode::KeyE) {
        Some(StockAction::Wear)
    } else {
        buttons.iter().find_map(|(s, b)| {
            (*b == ButtonVisualState::Pressed && mouse.just_pressed(MouseButton::Left))
                .then_some(s.0)
        })
    };
    if let (Some(action), Some(person)) = (action, squad.members[index].character)
        && let Some(session) = &mut squad.campaign
    {
        let result = match action {
            StockAction::Transfer(supply) => session.issue_or_return(supply, person),
            StockAction::Wear
                if session
                    .location(Supply::Jacket)
                    .and_then(ItemLocation::carrier)
                    == Some(person) =>
            {
                session.toggle_jacket(person)
            }
            StockAction::Wear => return,
        };
        if let Err(err) = result {
            warn!("CH01 item transfer refused: {err}");
        }
    }
}

pub(super) fn stock_display(
    squad: Res<Squad>,
    language: Res<Language>,
    mut row: Single<&mut Node, With<StockRow>>,
    mut buttons: Query<(&StockButton, &ButtonVisualState, &mut BackgroundColor)>,
    mut labels: Query<(&StockLabel, &mut Text)>,
) {
    let show = squad.view == View::Inventory;
    let display = if show { Display::Flex } else { Display::None };
    if row.display != display {
        row.display = display;
    }
    if !show {
        return;
    }
    let Some(session) = &squad.campaign else {
        return;
    };
    let ru = *language == Language::Russian;
    let person = squad.members[squad.command_actor().unwrap_or(squad.commander)].character;
    let jacket = session.location(Supply::Jacket);
    let can_wear = person.is_some() && jacket.and_then(ItemLocation::carrier) == person;
    for (action, button, mut color) in &mut buttons {
        let shade =
            if !squad.mission.reported() || (matches!(action.0, StockAction::Wear) && !can_wear) {
                Color::srgb(0.14, 0.16, 0.15)
            } else if *button == ButtonVisualState::Hovered {
                Color::srgb(0.27, 0.4, 0.32)
            } else {
                Color::srgb(0.16, 0.27, 0.23)
            };
        color.set_if_neq(BackgroundColor(shade));
    }
    for (label, mut text) in &mut labels {
        let StockAction::Transfer(supply) = label.0 else {
            let wearing = can_wear && matches!(jacket, Some(ItemLocation::Worn(_)));
            let verb = match (ru, wearing) {
                (true, true) => "Снять",
                (true, false) => "Надеть",
                (false, true) => "Take off",
                (false, false) => "Put on",
            };
            text.set_if_neq(Text::new(format!("E   {verb}")));
            continue;
        };
        let holder = match session.location(supply) {
            Some(ItemLocation::CompanyStorage) => {
                if ru {
                    "Шкаф штаба"
                } else {
                    "HQ cabinet"
                }
            }
            Some(ItemLocation::Character(id) | ItemLocation::Worn(id)) => squad
                .members
                .iter()
                .find(|m| m.character == Some(id))
                .map(|m| m.actor.display_name.as_str())
                .unwrap_or("—"),
            _ => "—",
        };
        let key = match supply {
            Supply::Jacket => "J",
            Supply::FirstAid => "M",
        };
        text.set_if_neq(Text::new(format!(
            "{key}    {}   ·   {holder}",
            supply.label(ru)
        )));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{campaign, mission::ARRIVAL_ACTIONS};
    use super::*;
    use crate::player::tests::player;

    #[test]
    fn pages_follow_assignments_and_the_settled_journal_after_reload() {
        let mut squad = Squad::new([player(), player()]);
        squad.members[0].actor.display_name = "A".into();
        squad.members[1].actor.display_name = "B".into();
        squad
            .bind(
                campaign::Session::new(2).unwrap(),
                &campaign::arrival_party(),
            )
            .unwrap();
        squad.select(2);
        squad.promote();
        squad.view = View::Personnel;
        assert!(squad.frozen());
        assert_eq!(pages(&squad, false)[1].matches("Deployed").count(), 2);
        assert!(pages(&squad, true)[1].contains("Командир"));
        squad.view = View::Headquarters;
        assert!(!pages(&squad, false)[1].contains("archivist"));
        squad.campaign.as_mut().unwrap().mission_minutes = 37;
        for action in ARRIVAL_ACTIONS {
            campaign::interact(
                &mut squad.mission,
                squad.campaign.as_mut(),
                Some(campaign::arrival_party()[0]),
                action,
                None,
            );
        }
        let accepted = pages(&squad, false);
        assert!(accepted[1].contains("HQ leased") && accepted[1].contains("archivist"));
        assert!(accepted[2].contains("37 min"));
        let raw = serde_json::to_string(&squad.campaign.take().unwrap().state).unwrap();
        squad.campaign = Some(
            campaign::Session::restore(serde_json::from_str(&raw).unwrap(), &squad.mission, 2)
                .unwrap(),
        );
        assert_eq!(pages(&squad, false), accepted);
        squad.view = View::Finance;
        assert!(pages(&squad, true)[1].contains("0,00 DM"));
        assert!(pages(&squad, false)[2].contains("No postings yet"));
        assert_eq!(money(253, true), "2,53 DM");
        assert_eq!(money(-53, false), "−0.53 DM");
        squad.view = View::Personnel;
        assert!(pages(&squad, false)[1].contains("B     /     Commander     ·     Available"));
        assert_eq!(pages(&squad, true)[1].matches("Доступен").count(), 2);
    }

    #[test]
    fn archive_shows_only_discovered_records_and_distinguishes_the_readers() {
        let mut squad = Squad::new([player(), player()]);
        let [first, second] = campaign::arrival_party();
        squad
            .bind(campaign::Session::new(2).unwrap(), &[second, first])
            .unwrap();
        squad.members[1].actor.display_name = "Keller".into();
        squad.select(1);
        squad.view = View::Archive;
        assert!(pages(&squad, true)[1].contains("ещё не найдены"));
        for (i, action) in ARRIVAL_ACTIONS.into_iter().enumerate() {
            campaign::interact(
                &mut squad.mission,
                squad.campaign.as_mut(),
                Some(first),
                action,
                None,
            );
            let page = pages(&squad, false);
            if i == 0 {
                assert!(!page[1].contains("Manifest"));
                assert!(page[1].contains("No reading recorded"));
            }
        }
        let page = pages(&squad, false);
        assert_eq!(page[1].matches("Team briefing").count(), 3);
        assert!(page[2].contains("Keller"));
        squad.select(2);
        assert_eq!(pages(&squad, true)[1].matches("Прочитано лично").count(), 3);
    }

    #[test]
    fn desk_navigation_does_not_change_the_players_pause_setting() {
        let mut squad = Squad::new([player()]);
        for paused in [false, true] {
            squad.paused = paused;
            let mut keys = ButtonInput::default();
            keys.press(KeyCode::Tab);
            squad.view = squad.view.navigate(&keys, None);
            assert_eq!(squad.view, View::Headquarters);
            assert!(squad.frozen());
            keys.reset_all();
            squad.view = squad.view.navigate(&keys, Some(View::Personnel));
            assert_eq!(squad.view, View::Personnel);
            keys.press(KeyCode::Escape);
            squad.view = squad.view.navigate(&keys, None);
            assert_eq!(squad.view, View::Field);
            assert_eq!(squad.frozen(), paused);
        }
    }
}
#[cfg(test)]
mod stock_tests {
    use super::super::{campaign, mission::ARRIVAL_ACTIONS};
    use super::*;
    use crate::{player::tests::player, training::Preview};

    #[test]
    fn live_stock_input_issues_switches_and_returns_without_changing_command() {
        let mut squad = Squad::new([player(), player()]);
        squad
            .bind(
                campaign::Session::new(2).unwrap(),
                &campaign::arrival_party(),
            )
            .unwrap();
        squad.view = View::Inventory;
        let mut app = App::new();
        app.insert_resource(squad)
            .insert_resource(Preview {
                scene: None,
                screenshot: None,
                focus: Vec3::ZERO,
                span: 30.,
                grid: None,
                playable: true,
                first_area: true,
            })
            .init_resource::<ButtonInput<MouseButton>>()
            .add_systems(Update, dossier_input);
        app.world_mut().spawn(Window {
            focused: true,
            ..default()
        });
        let press = |app: &mut App, key| {
            let mut keys = ButtonInput::default();
            keys.press(key);
            app.insert_resource(keys);
            app.update();
        };
        let location = |app: &App, s| {
            app.world()
                .resource::<Squad>()
                .campaign
                .as_ref()
                .unwrap()
                .location(s)
        };
        press(&mut app, KeyCode::KeyJ);
        assert_eq!(
            location(&app, Supply::Jacket),
            Some(ItemLocation::CompanyStorage)
        );
        {
            let squad = &mut *app.world_mut().resource_mut::<Squad>();
            for action in ARRIVAL_ACTIONS {
                campaign::interact(
                    &mut squad.mission,
                    squad.campaign.as_mut(),
                    Some(campaign::arrival_party()[0]),
                    action,
                    None,
                );
            }
        }
        press(&mut app, KeyCode::KeyJ);
        press(&mut app, KeyCode::KeyE);
        let wearer = campaign::arrival_party()[0];
        assert_eq!(
            location(&app, Supply::Jacket),
            Some(ItemLocation::Worn(wearer))
        );
        for ru in [true, false] {
            let page = pages(app.world().resource::<Squad>(), ru);
            assert!(page[1].contains(if ru { "надета" } else { "worn" }));
        }
        press(&mut app, KeyCode::KeyQ);
        press(&mut app, KeyCode::KeyE);
        assert_eq!(
            location(&app, Supply::Jacket),
            Some(ItemLocation::Worn(wearer))
        );
        press(&mut app, KeyCode::KeyQ);
        press(&mut app, KeyCode::KeyE);
        press(&mut app, KeyCode::KeyQ);
        press(&mut app, KeyCode::KeyM);
        let [a, b] = campaign::arrival_party();
        assert_eq!(
            location(&app, Supply::Jacket),
            Some(ItemLocation::Character(a))
        );
        assert_eq!(
            location(&app, Supply::FirstAid),
            Some(ItemLocation::Character(b))
        );
        press(&mut app, KeyCode::KeyM);
        assert_eq!(
            location(&app, Supply::FirstAid),
            Some(ItemLocation::CompanyStorage)
        );
        assert_eq!(app.world().resource::<Squad>().commander, 0);
    }
}
