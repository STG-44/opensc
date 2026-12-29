//! Tactical orders and direct movement share the player animation and collisions.
use super::{Blockout, Squad, blockout::Roof};
use crate::{
    localization::Language,
    map_scene::WORLD_SCALE,
    orders,
    player::Player,
    selection::Gesture,
    stance::Posture,
    training::{DIAGNOSTIC_PANEL_WIDTH, MapCamera, Orbit, Preview, actor_clicked},
};
use bevy::prelude::*;
use shadow_formats::TerrainGrid;

#[derive(Resource, Default)]
pub(crate) struct TacticalInput {
    pub(super) pages: super::roster::Pages,
    latched: bool,
    pub(crate) in_hq: bool,
    pub(super) load_requested: bool,
    direct: Option<usize>,
    previous_follow: Option<usize>,
    gesture: Option<Gesture>,
    hover: Option<usize>,
    clicks: orders::ClickHistory,
}

impl TacticalInput {
    pub fn direct(&self) -> bool {
        self.direct.is_some()
    }

    pub(super) fn direct_actor(&self) -> Option<usize> {
        self.direct
    }

    pub(crate) fn gesture(&self) -> Option<Gesture> {
        self.gesture
    }

    pub(super) fn set_direct(
        &mut self,
        target: Option<usize>,
        squad: &mut Squad,
        orbit: &mut Orbit,
    ) {
        if self.direct == target {
            return;
        }
        if let Some(index) = self.direct {
            stop(&mut squad.members[index].actor);
            squad.following = self.previous_follow.take();
        }
        self.gesture = None;
        self.clicks.0 = None;
        self.direct = target;
        if let Some(index) = target {
            let member = &mut squad.members[index];
            member.clear_orders();
            self.previous_follow = squad.following;
            squad.following = target;
            orbit.target = member.actor.camera_target();
        }
    }
}

fn stop(actor: &mut Player) {
    actor.destination = None;
    actor.route.clear();
}

fn pressed(keys: &ButtonInput<KeyCode>, a: KeyCode, b: KeyCode) -> f32 {
    f32::from(keys.pressed(a) || keys.pressed(b))
}

fn direction(keys: &ButtonInput<KeyCode>, yaw: f32) -> Vec3 {
    let x = pressed(keys, KeyCode::KeyD, KeyCode::ArrowRight)
        - pressed(keys, KeyCode::KeyA, KeyCode::ArrowLeft);
    let y = pressed(keys, KeyCode::KeyW, KeyCode::ArrowUp)
        - pressed(keys, KeyCode::KeyS, KeyCode::ArrowDown);
    let (sin, cos) = yaw.sin_cos();
    let right = Vec3::new(cos, 0., -sin);
    let forward = Vec3::new(-sin, 0., -cos);
    (right * x + forward * y).normalize_or_zero()
}

fn step_posture(keys: &ButtonInput<KeyCode>, current: Posture) -> Option<Posture> {
    if keys.just_pressed(KeyCode::Space) {
        return Some(if current == Posture::Prone {
            Posture::Stand
        } else {
            Posture::Prone
        });
    }
    let up = keys.just_pressed(KeyCode::PageUp);
    let down = keys.just_pressed(KeyCode::PageDown);
    match (current, up, down) {
        (Posture::Crouch, true, false) => Some(Posture::Stand),
        (Posture::Crouch, false, true) => Some(Posture::Prone),
        (Posture::Stand, false, true) | (Posture::Prone, true, false) => Some(Posture::Crouch),
        _ => None,
    }
}

fn direct_order(
    actor: &mut Player,
    grid: &TerrainGrid,
    keys: &ButtonInput<KeyCode>,
    yaw: f32,
    aim: Option<Ray3d>,
) {
    let direction = direction(keys, yaw);
    if direction == Vec3::ZERO {
        if actor.destination.is_some() {
            stop(actor);
        }
        if let Some(ray) = aim
            && ray.direction.y < -0.001
        {
            let distance = (actor.position.y - ray.origin.y) / ray.direction.y;
            let facing = (ray.get_point(distance) - actor.position).xz();
            if distance > 0. && facing.length_squared() > 0.04 {
                actor.heading = (-facing.x).atan2(-facing.y);
            }
        }
        return;
    }
    let running = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let [east, north] = grid.extent().map(|units| units * WORLD_SCALE);
    let point = actor.position + direction * 2.5;
    let point = Vec3::new(point.x.clamp(0., east), point.y, point.z.clamp(-north, 0.));
    actor.order(grid, point, running);
}

#[allow(clippy::too_many_arguments)]
pub(super) fn input(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    time: Res<Time>,
    window: Single<&Window>,
    camera: Single<(&Camera, &GlobalTransform), With<MapCamera>>,
    preview: Res<Preview>,
    site: Option<Res<Blockout>>,
    roof: Query<&Visibility, With<Roof>>,
    buttons: Query<(&super::View, &crate::ui_controls::ButtonVisualState)>,
    roster: Query<(
        &super::roster::Command,
        &crate::ui_controls::ButtonVisualState,
    )>,
    mut squad: ResMut<Squad>,
    mut state: ResMut<TacticalInput>,
    mut orbit: ResMut<Orbit>,
) {
    state.hover = None;
    let was_open = squad.view.open();
    if squad.campaign.is_some() && window.focused && preview.screenshot.is_none() {
        if matches!(squad.view, super::View::Field | super::View::Inventory)
            && !keys.any_just_pressed([
                KeyCode::F5,
                KeyCode::F9,
                KeyCode::Tab,
                KeyCode::KeyI,
                KeyCode::KeyV,
                KeyCode::Escape,
            ])
            && let Some(command) = roster.iter().find_map(|(command, visual)| {
                (*visual == crate::ui_controls::ButtonVisualState::Pressed
                    && mouse.just_pressed(MouseButton::Left))
                .then_some(*command)
            })
        {
            state.set_direct(None, &mut squad, &mut orbit);
            state.latched = false;
            state.clicks.0 = None;
            state.gesture = None;
            let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
            super::roster::apply(&mut squad, &mut state.pages, window.width(), command, shift);
            state.in_hq = squad.view.open();
            return;
        }
        let click = buttons.iter().find_map(|(view, state)| {
            (mouse.just_pressed(MouseButton::Left)
                && *state == crate::ui_controls::ButtonVisualState::Pressed)
                .then_some(*view)
        });
        squad.view = squad.view.navigate(&keys, click);
    }
    state.in_hq = squad.view.open();
    if was_open || state.in_hq {
        state.latched = false;
        state.set_direct(None, &mut squad, &mut orbit);
        state.clicks.0 = None;
        state.gesture = None;
        return;
    }
    if preview.screenshot.is_some() {
        return;
    }
    let Some(grid) = &preview.grid else { return };
    let ctrl = keys.any_pressed([KeyCode::ControlLeft, KeyCode::ControlRight]);
    let home = keys.just_pressed(KeyCode::Home);
    let pause = keys.just_pressed(KeyCode::Escape) || (ctrl && keys.just_pressed(KeyCode::KeyP));
    if home || pause || !window.focused {
        state.latched = false;
        state.set_direct(None, &mut squad, &mut orbit);
        state.gesture = None;
        state.clicks.0 = None;
        if home && window.focused {
            squad.reset(&mut orbit);
        }
        if pause && window.focused {
            squad.paused = !squad.paused;
        }
        return;
    }
    if squad.paused {
        return;
    }

    let command_actor = squad.command_actor();
    if command_actor.is_some() && keys.just_pressed(KeyCode::End) {
        state.latched = !state.latched;
    }
    let direct = command_actor.filter(|_| state.latched || ctrl);
    state.set_direct(direct, &mut squad, &mut orbit);
    if keys.just_pressed(KeyCode::KeyH) {
        squad.halt(direct);
        state.gesture = None;
        state.clicks.0 = None;
        return;
    }
    for (index, member) in squad.members.iter_mut().enumerate() {
        if direct.map_or(member.actor.selected, |target| target == index)
            && let Some(posture) = step_posture(&keys, member.actor.posture)
        {
            member.actor.request_posture(posture);
        }
    }

    let (camera, transform) = *camera;
    let in_world = |p: Vec2| {
        p.is_finite()
            && p.x >= DIAGNOSTIC_PANEL_WIDTH
            && p.x <= window.width()
            && p.y >= 0.
            && p.y <= window.height()
    };
    let cursor = window.cursor_position();
    if let Some(index) = direct {
        let aim = cursor
            .filter(|&p| in_world(p))
            .and_then(|p| camera.viewport_to_world(transform, p).ok());
        direct_order(&mut squad.members[index].actor, grid, &keys, orbit.yaw, aim);
        return;
    }

    for (key, mask) in [(KeyCode::Digit1, 1), (KeyCode::Digit2, 2)] {
        if keys.just_pressed(key) {
            squad.select(mask);
            state.clicks.0 = None;
        }
    }
    if keys.just_pressed(KeyCode::Digit3) {
        squad.select_where(|_, _| true);
        state.clicks.0 = None;
    }
    if keys.just_pressed(KeyCode::KeyK) {
        squad.promote();
    }
    if keys.just_pressed(KeyCode::KeyG) {
        squad.regroup();
    }
    if keys.just_pressed(KeyCode::KeyT)
        && let Some(index) = squad.command_actor()
    {
        squad.following = (squad.following != Some(index)).then_some(index);
        if squad.following.is_some() {
            orbit.target = squad.members[index].actor.camera_target();
        }
    }
    if mouse.just_pressed(MouseButton::Right) || cursor.is_none() {
        state.gesture = None;
        return;
    }
    let cursor = cursor.unwrap();
    let roof_visible = roof
        .single()
        .is_ok_and(|value| *value != Visibility::Hidden);
    if squad.command_actor().is_some()
        && in_world(cursor)
        && !state.gesture.is_some_and(|gesture| gesture.dragged)
        && !squad
            .actors()
            .any(|actor| actor_clicked(camera, transform, cursor, actor))
        && let (Some(site), Ok(ray)) =
            (site.as_deref(), camera.viewport_to_world(transform, cursor))
    {
        state.hover = site.pick_object(grid, ray, roof_visible, squad.mission.lamp_requested());
    }
    if state.gesture.is_none() && mouse.just_pressed(MouseButton::Left) && in_world(cursor) {
        let add = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        state.gesture = Some(Gesture::new(cursor, add, 0, false));
    }
    let Some(gesture) = &mut state.gesture else {
        return;
    };
    gesture.update(cursor);
    if mouse.pressed(MouseButton::Left) {
        return;
    }
    let gesture = state.gesture.take().unwrap();
    if gesture.dragged {
        squad.select_where(|_, actor| {
            (gesture.additive && actor.selected)
                || camera
                    .world_to_viewport(transform, actor.camera_target())
                    .is_ok_and(|point| in_world(point) && gesture.rect().contains(point))
        });
        state.clicks.0 = None;
        return;
    }
    if !in_world(cursor) {
        state.clicks.0 = None;
        return;
    }
    if let Some((index, _)) = squad
        .actors()
        .enumerate()
        .filter(|(_, actor)| actor_clicked(camera, transform, gesture.start, actor))
        .min_by(|(_, a), (_, b)| {
            transform
                .translation()
                .distance_squared(a.position)
                .total_cmp(&transform.translation().distance_squared(b.position))
        })
    {
        squad.select_where(|i, actor| (i == index) ^ (gesture.additive && actor.selected));
        state.clicks.0 = None;
    } else if squad.command_actor().is_some()
        && let Ok(ray) = camera.viewport_to_world(transform, gesture.start)
    {
        if let Some(site) = site.as_deref()
            && let Some(index) =
                site.pick_object(grid, ray, roof_visible, squad.mission.lamp_requested())
        {
            state.clicks.0 = None;
            squad.use_object(index, grid, site);
        } else if let Some(point) = orders::terrain_hit(grid, ray.origin, ray.direction.as_vec3()) {
            let running = if gesture.additive {
                state.clicks.0 = None;
                false
            } else {
                state
                    .clicks
                    .register(time.elapsed_secs_f64(), gesture.start)
            };
            squad.order(grid, point, running, gesture.additive);
        }
    }
}

pub(super) fn briefing(
    squad: Res<Squad>,
    language: Res<Language>,
    mut labels: Query<&mut Text, With<super::ChapterBrief>>,
) {
    for mut label in &mut labels {
        let ru = *language == Language::Russian;
        let mut text = squad.mission.briefing(ru, squad.campaign.is_some());
        if squad.campaign.is_some() {
            text.push_str(if ru {
                "\nTab — штаб · I — имущество"
            } else {
                "\nTab for HQ · I for supplies"
            });
        }
        label.set_if_neq(Text::new(text));
    }
}

pub(super) fn status(
    state: Res<TacticalInput>,
    squad: Res<Squad>,
    language: Res<Language>,
    site: Option<Res<Blockout>>,
    slot: Option<Res<super::save::Slot>>,
    mut labels: Query<&mut Text, With<crate::player::Status>>,
) {
    let russian = *language == Language::Russian;
    let mode = match (russian, squad.frozen(), state.direct()) {
        (true, true, _) => "Пауза",
        (false, true, _) => "Paused",
        (true, false, true) => "Прямое управление",
        (false, false, true) => "Direct control",
        (true, false, false) => "Тактические приказы",
        (false, false, false) => "Tactical orders",
    };
    let mut text = if squad.campaign.is_some() {
        let mut selected = 0;
        let mut blocked = 0;
        let mut queued = 0;
        for (i, member) in squad.members.iter().enumerate() {
            if state
                .direct_actor()
                .map_or(member.actor.selected, |j| i == j)
            {
                selected += 1;
                blocked += usize::from(member.actor.route.failed);
                queued += member.queued.len();
            }
        }
        let mut summary = if squad.view == super::View::Inventory {
            mode.to_owned()
        } else if let Some(i) = state.direct_actor() {
            format!("{mode}\n{}", squad.members[i].actor.display_name)
        } else {
            format!(
                "{mode} · {} {selected}/{}",
                if russian {
                    "выбрано"
                } else {
                    "selected"
                },
                squad.members.len()
            )
        };
        if queued > 0 {
            summary.push_str(&format!(
                "\n{} {queued}",
                if russian {
                    "В очереди"
                } else {
                    "Queued"
                }
            ));
        }
        if blocked > 0 {
            summary.push_str(&format!(
                "\n{} · {blocked}",
                if russian {
                    "Нет прохода"
                } else {
                    "No route"
                }
            ));
        }
        summary
    } else {
        let commander = if russian {
            "Командир"
        } else {
            "Commander"
        };
        let name = &squad.members[squad.commander].actor.display_name;
        let mut text = format!("{mode}\n{commander} · {name}");
        for (i, member) in squad.members.iter().enumerate() {
            if !state
                .direct_actor()
                .map_or(member.actor.selected, |index| index == i)
            {
                continue;
            }
            let actor = &member.actor;
            let posture = if russian {
                actor.posture.name()
            } else {
                ["Standing", "Crouched", "Prone"][actor.posture.index()]
            };
            let detail = if actor.route.failed {
                if russian {
                    "Нет прохода".into()
                } else {
                    "No route".into()
                }
            } else if member.in_formation && state.direct_actor() != Some(i) {
                if russian {
                    "Следует за командиром".into()
                } else {
                    "Following the commander".into()
                }
            } else {
                let queued = if russian {
                    "В очереди"
                } else {
                    "Queued"
                };
                format!("{queued} {}", member.queued.len())
            };
            text.push_str(&format!(
                "
{} · {}
{posture} · {detail}",
                i + 1,
                actor.display_name
            ));
        }
        text
    };
    let hint = state.hover.and_then(|index| {
        site.as_ref().map(|site| {
            super::district::hint(
                site.objects[index].action,
                squad
                    .campaign
                    .as_ref()
                    .map_or(Default::default(), |s| s.district.activity),
                russian,
            )
        })
    });
    let feedback = squad
        .feedback
        .filter(|(index, _)| state.hover.is_none_or(|hover| hover == *index));
    let approaching = squad
        .members
        .iter()
        .any(|member| member.actor.selected && member.interaction.is_some())
        .then_some(if russian {
            "Подходит к объекту…"
        } else {
            "Approaching the object…"
        });
    if let Some(message) = feedback
        .map(|(_, result)| result.text(russian))
        .or(hint)
        .or(approaching)
    {
        text.push('\n');
        text.push_str(message);
    }
    if let Some(site) = site.as_ref().filter(|site| site.has_chapter()) {
        text.push_str("\n\n");
        text.push_str(&squad.mission.journal(russian, site.revisit.is_some()));
        if !squad.frozen()
            && let Some(hint) = super::premises::hint(&squad, site, russian)
        {
            text.push('\n');
            text.push_str(hint);
        }
    }
    if let Some(notice) = slot.as_ref().and_then(|slot| slot.notice) {
        text.push('\n');
        text.push_str(notice.text(russian));
    }
    for mut label in &mut labels {
        label.set_if_neq(Text::new(text.clone()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_movement_is_camera_relative_and_diagonals_are_normalized() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        assert_eq!(direction(&keys, 0.), Vec3::NEG_Z);
        let rotated = direction(&keys, std::f32::consts::FRAC_PI_2);
        assert!(rotated.distance(Vec3::NEG_X) < 1e-6);
        keys.press(KeyCode::ArrowRight);
        assert!((direction(&keys, 0.).length() - 1.).abs() < 1e-6);
    }

    #[test]
    fn holding_direct_movement_against_the_hq_door_stops_footsteps_until_it_opens() {
        use crate::player::native::{Profile, spawn};
        use crate::training::m01::{BUNDLED_LAYOUT, BUNDLED_TERRAIN, campaign, decode};
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let mut site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let door = site.door_bounds().0;
        let start = Vec2::new(door.x + 1.6, -door.z);
        let mut squad = Squad::new([
            spawn(Profile::Keller, &grid, start, 0., false).unwrap(),
            spawn(Profile::Weber, &grid, start + Vec2::Y * 2., 0., false).unwrap(),
        ]);
        squad
            .bind(
                campaign::Session::new(2).unwrap(),
                &campaign::arrival_party(),
            )
            .unwrap();
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyA);
        let advance = |squad: &mut Squad, site: &Blockout| {
            direct_order(&mut squad.members[0].actor, &grid, &keys, 0., None);
            squad.step(&grid, Some(site), Some(0), 1. / 60.);
            squad.members[0].stride.contact.is_some()
        };
        site.door_closed = true;
        let approach = (0..120).filter(|_| advance(&mut squad, &site)).count();
        assert!(approach > 0);
        let stopped = squad.members[0].actor.position;
        assert!(stopped.x > door.x);
        for _ in 0..120 {
            assert!(!advance(&mut squad, &site));
        }
        assert_eq!(squad.members[0].actor.position, stopped);
        site.door_closed = false;
        assert!((0..60).any(|_| advance(&mut squad, &site)));
        assert!(squad.members[0].actor.position.x < door.x);
        squad.reset(&mut crate::training::player_view(Vec3::ZERO));
        assert!(squad.members.iter().all(|m| m.stride.contact.is_none()));
    }

    #[test]
    fn direct_control_preserves_the_other_members_active_order_and_queue() {
        let mut squad = Squad::new([
            crate::player::tests::player(),
            crate::player::tests::player(),
        ]);
        let grid = crate::player::tests::grid();
        squad.select(1);
        squad.order(&grid, Vec3::new(1.9, 0., -0.9), false, false);
        squad.select(2);
        squad.order(&grid, Vec3::new(1.9, 0., -0.9), false, false);
        squad.order(&grid, Vec3::new(1.8, 0., -1.6), false, true);
        squad.select(3);
        let other = squad.members[1].actor.destination.unwrap();
        let mut state = TacticalInput::default();
        let mut orbit = crate::training::player_view(Vec3::ZERO);
        state.set_direct(Some(0), &mut squad, &mut orbit);
        assert_eq!(squad.following, Some(0));
        assert!(squad.members[0].actor.destination.is_none());
        assert!(squad.members[0].queued.is_empty());
        assert_eq!(squad.members[1].actor.destination, Some(other));
        assert_eq!(squad.members[1].queued.len(), 1);
        let before = squad.members[1].actor.position;
        squad.step(&grid, None, state.direct_actor(), 0.2);
        assert_ne!(squad.members[1].actor.position, before);
        state.set_direct(None, &mut squad, &mut orbit);
        assert!(squad.following.is_none());
        assert_eq!(squad.members[1].actor.destination, Some(other));
    }

    #[test]
    fn selection_preserves_orders_and_does_not_reassign_the_commander() {
        let mut squad = Squad::new([
            crate::player::tests::player(),
            crate::player::tests::player(),
        ]);
        squad.select(1);
        squad.members[0].actor.destination = Some(Vec3::X);
        let mut rectangle = Gesture::new(Vec2::ZERO, true, squad.mask(), false);
        rectangle.update(Vec2::splat(10.));
        assert!(rectangle.dragged);
        squad.select(rectangle.result(2));
        assert_eq!(squad.mask(), 3);
        squad.select(2);
        assert_eq!(squad.command_actor(), Some(1));
        assert_eq!(squad.commander, 0);
        assert_eq!(squad.members[0].actor.destination, Some(Vec3::X));
        squad.promote();
        assert_eq!(squad.commander, 1);
        assert!(squad.members[0].in_formation);
        assert!(!squad.members[1].in_formation);
        assert!(squad.members[0].actor.destination.is_none());
    }

    #[test]
    fn mouse_box_and_ground_click_use_the_actual_squad_input_system() {
        check_pointer_orders(1., 1.);
        for scale in [1.25, 1.5, 2.] {
            // Auto presents a logical-size canvas. Medium renders at the
            // window's physical resolution and reports its own scale.
            check_pointer_orders(scale, 1.);
            check_pointer_orders(scale, scale);
        }
    }

    fn check_pointer_orders(window_scale: f32, camera_scale: f32) {
        use bevy::camera::{CameraProjection, RenderTargetInfo};
        let mut grid = crate::player::tests::grid();
        grid.config.edge = 1000.;
        grid.heights.fill(0.);
        let mut members = [
            crate::player::tests::player(),
            crate::player::tests::player(),
        ];
        members[0].position = Vec3::new(8., 0., -5.);
        members[1].position = Vec3::new(12., 0., -5.);
        let mut squad = Squad::new(members);
        squad.select(1);
        let mut camera = Camera::default();
        camera.computed.target_info = Some(RenderTargetInfo {
            physical_size: (Vec2::new(1280., 800.) * camera_scale).as_uvec2(),
            scale_factor: camera_scale,
        });
        camera.computed.clip_from_view = PerspectiveProjection {
            aspect_ratio: 1.6,
            ..default()
        }
        .get_clip_from_view();
        let view = GlobalTransform::from(
            Transform::from_xyz(10., 10., 5.).looking_at(Vec3::new(10., 0., -10.), Vec3::Y),
        );
        let positions = squad
            .actors()
            .map(|actor| {
                camera
                    .world_to_viewport(&view, actor.camera_target())
                    .unwrap()
            })
            .collect::<Vec<_>>();
        let intended = Vec3::new(10., 0., -13.);
        let ground = camera.world_to_viewport(&view, intended).unwrap();
        let from = positions[0].min(positions[1]) - Vec2::splat(20.);
        let to = positions[0].max(positions[1]) + Vec2::splat(20.);
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<TacticalInput>()
            .insert_resource(squad)
            .insert_resource(Preview {
                scene: None,
                screenshot: None,
                focus: Vec3::ZERO,
                span: 30.,
                grid: Some(grid),
                playable: true,
                first_area: true,
            })
            .insert_resource(crate::training::player_view(Vec3::ZERO))
            .add_systems(Update, input);
        let mut screen = Window {
            focused: true,
            ..default()
        };
        screen.resolution.set_scale_factor(window_scale);
        screen
            .resolution
            .set_physical_resolution((1280. * window_scale) as u32, (800. * window_scale) as u32);
        let window = app.world_mut().spawn(screen).id();
        app.world_mut().spawn((camera, view, MapCamera));

        let point = |app: &mut App, pos: Vec2| {
            app.world_mut()
                .get_mut::<Window>(window)
                .unwrap()
                .set_physical_cursor_position(Some((pos * window_scale).as_dvec2()));
        };
        point(&mut app, from);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .clear_just_pressed(MouseButton::Left);
        point(&mut app, to);
        app.update();
        assert!(
            app.world()
                .resource::<TacticalInput>()
                .gesture
                .unwrap()
                .dragged
        );
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        app.update();
        assert_eq!(app.world().resource::<Squad>().mask(), 3);
        assert!(
            app.world()
                .resource::<Squad>()
                .actors()
                .all(|actor| actor.destination.is_none())
        );

        point(&mut app, ground);
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .press(MouseButton::Left);
        app.update();
        assert!(
            app.world()
                .resource::<Squad>()
                .actors()
                .all(|actor| actor.destination.is_none())
        );
        app.world_mut()
            .resource_mut::<ButtonInput<MouseButton>>()
            .release(MouseButton::Left);
        app.update();
        let squad = app.world().resource::<Squad>();
        let ordered = squad.members[0].actor.destination.unwrap();
        assert!(
            ordered.xz().distance(intended.xz()) < 0.02,
            "{ordered:?} at {window_scale}x/{camera_scale}x"
        );
        assert!(squad.members[1].actor.destination.is_none());
        assert!(squad.members[1].in_formation);

        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Digit2);
        app.update();
        assert_eq!(app.world().resource::<Squad>().commander, 0);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.reset_all();
        keys.press(KeyCode::KeyK);
        app.update();
        assert_eq!(app.world().resource::<Squad>().commander, 1);
    }

    #[test]
    fn campaign_card_clicks_do_not_start_a_map_order_or_leak_into_dialogue() {
        use super::super::{
            View,
            campaign::{Session, arrival_party},
            roster::Command,
        };
        use crate::ui_controls::ButtonVisualState;
        let mut group = Squad::new([
            crate::player::tests::player(),
            crate::player::tests::player(),
        ]);
        group
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        group.select(1);
        group.members[0].actor.destination = Some(Vec3::X);
        let mut app = App::new();
        app.insert_resource(Time::<()>::default())
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<TacticalInput>()
            .insert_resource(group)
            .insert_resource(Preview {
                scene: None,
                screenshot: None,
                focus: Vec3::ZERO,
                span: 30.,
                grid: Some(crate::player::tests::grid()),
                playable: true,
                first_area: true,
            })
            .insert_resource(crate::training::player_view(Vec3::ZERO))
            .add_systems(Update, input);
        let mut window = Window {
            focused: true,
            resolution: (1280, 720).into(),
            ..default()
        };
        window.set_cursor_position(Some(Vec2::new(700., 682.)));
        app.world_mut().spawn(window);
        app.world_mut()
            .spawn((Camera::default(), GlobalTransform::default(), MapCamera));
        let button = app
            .world_mut()
            .spawn((Command::Person(1), ButtonVisualState::Pressed))
            .id();
        let mut mouse = ButtonInput::default();
        mouse.press(MouseButton::Left);
        app.insert_resource(mouse);
        app.update();
        let squad = app.world().resource::<Squad>();
        assert_eq!(squad.mask(), 2);
        assert_eq!(squad.members[0].actor.destination, Some(Vec3::X));
        assert!(app.world().resource::<TacticalInput>().gesture.is_none());
        app.world_mut().entity_mut(button).insert(Command::Supplies);
        app.update();
        assert_eq!(app.world().resource::<Squad>().view, View::Inventory);
        app.world_mut()
            .entity_mut(button)
            .insert(Command::Person(0));
        app.update();
        assert_eq!(app.world().resource::<Squad>().mask(), 1);
        let prompt = View::Dialogue {
            member: 0,
            object: 0,
        };
        app.world_mut().resource_mut::<Squad>().view = prompt;
        app.world_mut()
            .entity_mut(button)
            .insert(Command::Person(1));
        app.update();
        assert_eq!(app.world().resource::<Squad>().mask(), 1);
        assert_eq!(app.world().resource::<Squad>().view, prompt);
    }

    #[test]
    fn attached_member_follows_direct_movement_until_the_squad_halts() {
        let mut grid = crate::player::tests::grid();
        grid.config.edge = 1_000.;
        grid.heights.fill(0.);
        let mut leader = crate::player::tests::player();
        leader.position = Vec3::new(10., 0., -10.);
        let mut follower = crate::player::tests::player();
        follower.position = Vec3::new(10., 0., -7.);
        let mut squad = Squad::new([leader, follower]);
        let mut state = TacticalInput::default();
        let mut orbit = crate::training::player_view(Vec3::ZERO);
        state.set_direct(Some(0), &mut squad, &mut orbit);
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::KeyW);
        for _ in 0..240 {
            direct_order(&mut squad.members[0].actor, &grid, &keys, 0., None);
            squad.step(&grid, None, state.direct_actor(), 0.025);
        }
        assert!(squad.members[1].actor.position.z < -12.);
        assert!(squad.members[1].actor.position.z > squad.members[0].actor.position.z + 1.);
        squad.halt(state.direct_actor());
        let stopped = squad.members[1].actor.position;
        squad.step(&grid, None, state.direct_actor(), 0.025);
        assert_eq!(squad.members[1].actor.position, stopped);
    }

    #[test]
    fn posture_shortcuts_step_and_toggle() {
        let mut keys = ButtonInput::default();
        keys.press(KeyCode::PageDown);
        assert_eq!(step_posture(&keys, Posture::Stand), Some(Posture::Crouch));
        assert_eq!(step_posture(&keys, Posture::Crouch), Some(Posture::Prone));
        keys.reset_all();
        keys.press(KeyCode::Space);
        assert_eq!(step_posture(&keys, Posture::Prone), Some(Posture::Stand));
    }
}
