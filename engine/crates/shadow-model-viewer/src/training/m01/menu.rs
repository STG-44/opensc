//! Native entry point for the bundled first chapter. No archive-backed UI.
use super::{Squad, TacticalInput, View, save::Slot};
use crate::{
    localization::Language,
    training::{MapCamera, Preview},
    ui_controls::{ButtonVisualState, UiButton},
};
use bevy::{prelude::*, text::FontSize};

#[derive(Component)]
pub(super) struct Menu;

#[derive(Component)]
pub(super) struct PortraitLight;

#[derive(Component)]
pub(super) struct Notice;

#[derive(Component, Copy, Clone, PartialEq, Eq)]
pub(super) enum Action {
    New,
    Continue,
    Exit,
}

pub(super) fn spawn(
    mut commands: Commands,
    camera: Single<Entity, With<MapCamera>>,
    mut fonts: ResMut<Assets<Font>>,
    language: Res<Language>,
    squad: Res<Squad>,
) {
    // Keep the clock and the scene's dawn light untouched. These two local
    // portrait lights exist only while the title screen is visible.
    let focus = squad.members[0]
        .actor
        .camera_target()
        .lerp(squad.members[1].actor.camera_target(), 0.5);
    for (offset, color, intensity) in [
        (
            Vec3::new(-2.3, 2.25, -1.1),
            Color::srgb(1., 0.83, 0.62),
            24_000.,
        ),
        (
            Vec3::new(1., 1.8, 1.7),
            Color::srgb(0.65, 0.83, 1.),
            13_000.,
        ),
    ] {
        commands.spawn((
            PortraitLight,
            PointLight {
                color,
                intensity,
                range: 7.,
                ..default()
            },
            Transform::from_translation(focus + offset),
        ));
    }
    let ru = *language == Language::Russian;
    let font = fonts.add(Font::from_bytes(
        include_bytes!("../../../../shadow-viewer/assets/fonts/DejaVuSans.ttf").to_vec(),
    ));
    let style = |size| TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(size),
        ..default()
    };
    let gold = Color::srgb(0.94, 0.72, 0.39);
    let white = Color::srgb(0.94, 0.95, 0.89);
    let root = commands
        .spawn((
            Menu,
            UiTargetCamera(*camera),
            GlobalZIndex(90),
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                bottom: px(0),
                width: px(508),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px(54)),
                row_gap: px(16),
                ..default()
            },
            BackgroundColor(Color::srgb(0.044, 0.081, 0.077)),
        ))
        .id();
    commands.spawn((
        ChildOf(root),
        Text::new("ZAIKIN   /   INTERACTIVE"),
        style(15.),
        TextColor(gold),
    ));
    commands.spawn((
        ChildOf(root),
        Text::new("ZERO\nMANDATE"),
        style(68.),
        TextColor(white),
    ));
    commands.spawn((
        ChildOf(root),
        Text::new(if ru {
            "01    /    ТИХАЯ ВОДА"
        } else {
            "01    /    STILL WATER"
        }),
        style(19.),
        TextColor(gold),
    ));
    commands.spawn((
        ChildOf(root),
        Node {
            width: px(64),
            height: px(3),
            margin: UiRect::vertical(px(14)),
            ..default()
        },
        BackgroundColor(gold),
    ));
    for (action, label) in [
        (
            Action::New,
            if ru {
                "N      Новая кампания"
            } else {
                "N      New campaign"
            },
        ),
        (
            Action::Continue,
            if ru {
                "F9    Продолжить"
            } else {
                "F9    Continue"
            },
        ),
        (Action::Exit, if ru { "Esc   Выйти" } else { "Esc   Quit" }),
    ] {
        let button = commands
            .spawn((
                ChildOf(root),
                UiButton,
                action,
                Node {
                    height: px(50),
                    align_items: AlignItems::Center,
                    padding: UiRect::left(px(20)),
                    ..default()
                },
                BackgroundColor(Color::BLACK),
            ))
            .id();
        commands.spawn((
            ChildOf(button),
            Text::new(label),
            style(19.),
            TextColor(white),
        ));
    }
    commands.spawn((
        ChildOf(root),
        Notice,
        Text::default(),
        style(15.),
        TextColor(gold),
        Node {
            height: px(42),
            ..default()
        },
    ));
}

#[allow(clippy::too_many_arguments)]
pub(super) fn handle(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    window: Single<&Window>,
    preview: Res<Preview>,
    mut squad: ResMut<Squad>,
    mut buttons: Query<(&Action, &ButtonVisualState, &mut BackgroundColor)>,
    mut input: ResMut<TacticalInput>,
    mut exit: MessageWriter<AppExit>,
    mut slot: ResMut<Slot>,
) {
    if squad.view != View::Menu {
        return;
    }
    let mut choice = None;
    for (action, state, mut color) in &mut buttons {
        let shade = match state {
            ButtonVisualState::Hovered | ButtonVisualState::Pressed => {
                Color::srgb(0.27, 0.38, 0.31)
            }
            _ if *action == Action::New => Color::srgb(0.18, 0.34, 0.27),
            _ => Color::srgb(0.10, 0.16, 0.15),
        };
        color.set_if_neq(BackgroundColor(shade));
        if *state == ButtonVisualState::Pressed && mouse.just_pressed(MouseButton::Left) {
            choice = Some(*action);
        }
    }
    if !window.focused || preview.screenshot.is_some() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyN) {
        choice = Some(Action::New);
    }
    if keys.just_pressed(KeyCode::Escape) {
        choice = Some(Action::Exit);
    }
    match choice {
        Some(Action::New) => {
            squad.view = View::Field;
            slot.notice = None;
        }
        Some(Action::Continue) => input.load_requested = true,
        Some(Action::Exit) => {
            exit.write(AppExit::Success);
        }
        None => {}
    }
}

pub(super) fn refresh(
    mut commands: Commands,
    lights: Query<Entity, With<PortraitLight>>,
    squad: Res<Squad>,
    slot: Res<Slot>,
    language: Res<Language>,
    mut root: Single<&mut Node, With<Menu>>,
    mut message: Single<&mut Text, With<Notice>>,
) {
    if squad.view != View::Menu {
        if root.display != Display::None {
            root.display = Display::None;
            for light in &lights {
                commands.entity(light).despawn();
            }
        }
        return;
    }
    let ru = *language == Language::Russian;
    let notice = slot.notice.map(|notice| notice.text(ru)).unwrap_or(if ru {
        "Новая кампания заменит старую только при сохранении."
    } else {
        "A new campaign replaces your previous one only when saved."
    });
    message.set_if_neq(Text::new(notice));
}
#[cfg(test)]
mod tests {
    use super::super::{campaign, save::Notice as ResultNotice};
    use super::*;
    use crate::player::tests::player;

    #[test]
    fn startup_waits_for_a_successful_load_or_explicit_new_game() {
        let mut squad = Squad::new([player(), player()]);
        squad
            .bind(
                campaign::Session::new(2).unwrap(),
                &campaign::arrival_party(),
            )
            .unwrap();
        squad.view = View::Menu;
        let mut app = App::new();
        app.init_resource::<TacticalInput>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .insert_resource(squad)
            .insert_resource(Preview {
                scene: None,
                screenshot: None,
                focus: Vec3::ZERO,
                span: 30.,
                grid: None,
                playable: true,
                first_area: true,
            })
            .insert_resource(Slot {
                path: default(),
                notice: Some(ResultNotice::Missing),
            })
            .add_systems(Update, handle);
        app.world_mut().spawn(Window {
            focused: true,
            ..default()
        });
        app.world_mut().spawn((
            Action::Continue,
            ButtonVisualState::Pressed,
            BackgroundColor::default(),
        ));
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(app.world().resource::<TacticalInput>().load_requested);
        assert_eq!(app.world().resource::<Squad>().view, View::Menu);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .reset_all();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyN);
        app.update();
        assert_eq!(app.world().resource::<Squad>().view, View::Field);
        assert!(app.world().resource::<Slot>().notice.is_none());
    }
}
