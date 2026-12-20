//! Optional CH01 conversation. Only a reply made at the roadside commits
//! the promise. The transient view holds scene indices, never save data.
use super::{Blockout, Squad, View, interaction::Action};
use crate::{
    localization::Language,
    training::{DIAGNOSTIC_PANEL_WIDTH, MapCamera, Preview},
    ui_controls::{ButtonVisualState, UiButton},
};
use bevy::{prelude::*, text::FontSize};
use serde::{Deserialize, Serialize};
use shadow_model_viewer::campaign::CharacterId;
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Component)]
#[serde(rename_all = "snake_case")]
pub(super) enum Reply {
    Accept,
    Later,
    Decline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Exchange {
    // Only older saves lack a speaker.
    pub speaker: Option<CharacterId>,
    pub reply: Reply,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Line {
    ru: String,
    en: String,
}
impl Line {
    fn get(&self, ru: bool) -> &str {
        if ru { &self.ru } else { &self.en }
    }

    fn valid(&self) -> bool {
        !self.ru.trim().is_empty() && !self.en.trim().is_empty()
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Choice {
    id: Reply,
    text: Line,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Scene {
    speaker: Line,
    request: Line,
    replies: [Choice; 3],
    hint: Line,
}

impl Scene {
    fn valid(&self) -> bool {
        self.speaker.valid()
            && self.request.valid()
            && self.hint.valid()
            && self.replies.iter().all(|r| r.text.valid())
            && [Reply::Accept, Reply::Later, Reply::Decline]
                .iter()
                .all(|id| self.replies.iter().any(|r| r.id == *id))
    }
}

fn scene() -> &'static Scene {
    static DATA: OnceLock<Scene> = OnceLock::new();
    DATA.get_or_init(|| {
        let data: Scene = serde_json::from_str(include_str!("../../../../../assets/m01/otto.json"))
            .expect("bundled Otto conversation");
        assert!(data.valid(), "invalid Otto conversation");
        data
    })
}

pub(super) fn respond(squad: &mut Squad, site: &Blockout, reply: Reply) {
    let View::Dialogue { member, object } = squad.view else {
        return;
    };
    squad.view = View::Field;
    squad.feedback = None;
    let (Some(member), Some(target), Some(session)) = (
        squad.members.get(member),
        site.objects.get(object),
        squad.campaign.as_mut(),
    ) else {
        return;
    };
    let Some(speaker) = member.character else {
        return;
    };
    if target.action != Action::Otto || !target.can_use(member.actor.position) {
        return;
    }
    if let Some(feedback) = session.district.reply(&mut squad.mission, speaker, reply) {
        squad.feedback = Some((object, feedback));
    }
}

fn selected(keys: &ButtonInput<KeyCode>, click: Option<Reply>) -> Option<Reply> {
    if keys.just_pressed(KeyCode::Escape) {
        return Some(Reply::Later);
    }
    [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .position(|key| keys.just_pressed(key))
        .map(|index| scene().replies[index].id)
        .or(click)
}

pub(super) fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    preview: Res<Preview>,
    buttons: Query<(&Reply, &ButtonVisualState)>,
    site: Res<Blockout>,
    mut squad: ResMut<Squad>,
) {
    if !matches!(squad.view, View::Dialogue { .. })
        || !window.focused
        || preview.screenshot.is_some()
        || keys.any_just_pressed([KeyCode::F5, KeyCode::F9, KeyCode::KeyV])
    {
        return;
    }
    let click = buttons.iter().find_map(|(reply, state)| {
        (mouse.just_pressed(MouseButton::Left) && *state == ButtonVisualState::Pressed)
            .then_some(*reply)
    });
    if let Some(reply) = selected(&keys, click) {
        respond(&mut squad, &site, reply);
    }
}

#[derive(Component)]
pub(super) struct Panel;
#[derive(Component)]
pub(super) struct Participants;

pub(super) fn spawn(
    mut commands: Commands,
    camera: Single<Entity, With<MapCamera>>,
    mut fonts: ResMut<Assets<Font>>,
    language: Res<Language>,
) {
    let ru = *language == Language::Russian;
    let lines = scene();
    let font = fonts.add(Font::from_bytes(
        include_bytes!("../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf").to_vec(),
    ));
    let style = |size| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let panel = commands
        .spawn((
            Panel,
            UiTargetCamera(*camera),
            GlobalZIndex(45),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                left: px(DIAGNOSTIC_PANEL_WIDTH + 18.),
                right: px(18.),
                bottom: px(20.),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .id();
    let paper = commands
        .spawn((
            ChildOf(panel),
            Node {
                width: percent(100),
                max_width: px(780),
                padding: UiRect::axes(px(24), px(18)),
                row_gap: px(12),
                border: UiRect::left(px(4)),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            BackgroundColor(Color::srgba(0.042, 0.079, 0.071, 0.97)),
            BorderColor::all(Color::srgb(0.95, 0.7, 0.32)),
        ))
        .id();
    let pale = TextColor(Color::srgb(0.93, 0.95, 0.87));
    commands.spawn((
        ChildOf(paper),
        Participants,
        Text::default(),
        style(20.),
        TextColor(Color::srgb(1., 0.79, 0.48)),
    ));
    commands.spawn((
        ChildOf(paper),
        Text::new(lines.request.get(ru)),
        style(18.),
        pale,
    ));
    let row = commands
        .spawn((
            ChildOf(paper),
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(8),
                row_gap: px(8),
                ..default()
            },
        ))
        .id();
    for (i, choice) in lines.replies.iter().enumerate() {
        let button = commands
            .spawn((
                ChildOf(row),
                choice.id,
                UiButton,
                Node {
                    min_height: px(44),
                    padding: UiRect::axes(px(10), px(6)),
                    flex_grow: 1.,
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::BLACK),
            ))
            .id();
        commands.spawn((
            ChildOf(button),
            Text::new(format!("{}   {}", i + 1, choice.text.get(ru))),
            style(17.),
            pale,
        ));
    }
    commands.spawn((
        ChildOf(paper),
        Text::new(lines.hint.get(ru)),
        style(14.),
        TextColor(Color::srgb(0.7, 0.8, 0.75)),
    ));
}

pub(super) fn refresh(
    squad: Res<Squad>,
    language: Res<Language>,
    mut panel: Single<&mut Node, With<Panel>>,
    mut participants: Single<&mut Text, With<Participants>>,
    mut buttons: Query<(&ButtonVisualState, &mut BackgroundColor), With<Reply>>,
) {
    let View::Dialogue { member, .. } = squad.view else {
        if panel.display != Display::None {
            panel.display = Display::None;
        }
        return;
    };
    if panel.display != Display::Flex {
        panel.display = Display::Flex;
    }
    let ru = *language == Language::Russian;
    participants.set_if_neq(Text::new(format!(
        "{}    /    {}",
        scene().speaker.get(ru),
        squad.members[member].actor.display_name
    )));
    for (state, mut color) in &mut buttons {
        color.set_if_neq(BackgroundColor(if *state == ButtonVisualState::Hovered {
            Color::srgb(0.25, 0.4, 0.31)
        } else {
            Color::srgb(0.13, 0.24, 0.21)
        }));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        BUNDLED_LAYOUT, BUNDLED_TERRAIN,
        campaign::{Session, arrival_party},
        decode,
        district::Activity,
        interaction::Feedback,
    };
    use super::*;
    use crate::player::tests::player;

    #[test]
    fn authored_choices_have_both_languages_and_one_effect_per_key() {
        let mut data: Scene =
            serde_json::from_str(include_str!("../../../../../assets/m01/otto.json")).unwrap();
        assert!(data.valid());
        data.replies[2].id = data.replies[0].id;
        assert!(!data.valid());
        data.replies[2].id = Reply::Decline;
        data.request.ru.clear();
        assert!(!data.valid());
        for (key, reply) in [
            (KeyCode::Digit1, Reply::Accept),
            (KeyCode::Digit2, Reply::Later),
            (KeyCode::Digit3, Reply::Decline),
            (KeyCode::Escape, Reply::Later),
        ] {
            let mut keys = ButtonInput::default();
            keys.press(key);
            assert_eq!(selected(&keys, None), Some(reply));
            assert_eq!(selected(&ButtonInput::default(), Some(reply)), Some(reply));
        }
    }

    #[test]
    fn pause_and_cancel_preserve_the_real_speaker_and_do_not_grant_consent() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let object = site
            .objects
            .iter()
            .position(|o| o.action == Action::Otto)
            .unwrap();
        let mut group = Squad::new([player(), player()]);
        group
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        group.members[1].actor.position = site.objects[object].approach;
        let prompt = View::Dialogue { member: 1, object };
        group.view = prompt;
        assert!(group.frozen());
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::Digit1);
        assert_eq!(prompt.navigate(&keys, Some(View::Inventory)), prompt);
        respond(&mut group, &site, Reply::Later);
        assert_eq!(group.view, View::Field);
        assert!(!group.mission.lamp_requested());
        assert_eq!(
            group.campaign.as_ref().unwrap().district.exchange,
            Some(Exchange {
                speaker: Some(arrival_party()[1]),
                reply: Reply::Later
            })
        );
        group.view = prompt;
        group.campaign.as_mut().unwrap().district.activity = Activity::Sheltering;
        respond(&mut group, &site, Reply::Accept);
        assert!(!group.mission.lamp_requested());
        group.campaign.as_mut().unwrap().district.activity = Activity::Roadside;
        group.view = prompt;
        respond(&mut group, &site, Reply::Decline);
        assert_eq!(group.feedback, Some((object, Feedback::OttoDeclined)));
        group.view = prompt;
        respond(&mut group, &site, Reply::Accept);
        let district = &group.campaign.as_ref().unwrap().district;
        assert_eq!(district.answer(), Some(Reply::Decline));
        assert!(district.valid(&group.mission));
        assert!(!group.mission.lamp_requested());
    }
}
