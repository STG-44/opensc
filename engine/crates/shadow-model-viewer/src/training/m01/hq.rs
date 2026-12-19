//! Live CH01 dossier. The simulation owns every fact shown on these pages.
use super::Squad;
use crate::{
    localization::Language,
    training::{DIAGNOSTIC_PANEL_WIDTH, MapCamera},
    ui_controls::{ButtonVisualState, UiButton},
};
use bevy::{prelude::*, text::FontSize};
use shadow_model_viewer::campaign::Availability;

#[derive(Component, Clone, Copy, Default, PartialEq, Eq, Debug)]
pub(crate) enum View {
    #[default]
    Field,
    Menu,
    Headquarters,
    Personnel,
}

impl View {
    pub fn open(self) -> bool {
        self != Self::Field
    }

    pub fn navigate(self, keys: &ButtonInput<KeyCode>, click: Option<Self>) -> Self {
        if self == Self::Menu {
            return self;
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
        (View::Headquarters, if ru { "1    Штаб" } else { "1    HQ" }),
        (
            View::Personnel,
            if ru {
                "2    Личный состав"
            } else {
                "2    Personnel"
            },
        ),
        (
            View::Field,
            if ru {
                "Esc    К карте"
            } else {
                "Esc    Map"
            },
        ),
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
            style(17.),
            TextColor(pale),
        ));
    }
    for (label, size, color) in [
        (Label::Heading, 31., pale),
        (Label::Main, 18., pale),
        (Label::Detail, 17., gold),
        (Label::Hint, 15., Color::srgb(0.7, 0.8, 0.75)),
    ] {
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
    let display = if matches!(squad.view, View::Headquarters | View::Personnel) {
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
            campaign::interact(&mut squad.mission, squad.campaign.as_mut(), action, None);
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
        squad.view = View::Personnel;
        assert!(pages(&squad, false)[1].contains("B     /     Commander     ·     Available"));
        assert_eq!(pages(&squad, true)[1].matches("Доступен").count(), 2);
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
