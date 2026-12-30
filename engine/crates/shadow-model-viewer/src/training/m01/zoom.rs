//! Standalone tactical zoom. Keep input in wheel notches until the shared
//! controller applies its logarithmic map distance and hard near/far limits.
use super::{Orbit, TacticalInput, roster};
use crate::{training::DIAGNOSTIC_PANEL_WIDTH, ui_controls::ButtonVisualState};
use bevy::{
    input::{
        gestures::PinchGesture,
        mouse::{MouseScrollUnit, MouseWheel},
        touch::TouchPhase,
    },
    prelude::*,
};

#[derive(Default, Resource)]
pub(crate) struct Zoom {
    pending: f32,
    pub(crate) lines: f32,
}

impl Zoom {
    fn push(&mut self, lines: f32) {
        if !lines.is_finite() || lines == 0. {
            return;
        }
        // Reversing a gesture must react on the first frame. A burst after
        // a stall must not leave seconds of momentum in the controller.
        if self.pending.signum() != lines.signum() {
            self.pending = 0.;
        }
        self.pending = (self.pending + lines).clamp(-5., 5.);
    }

    fn tick(&mut self, distance: f32, dt: f32) {
        if (distance <= 2.5 && self.pending > 0.) || (distance >= 180. && self.pending < 0.) {
            self.pending = 0.;
        }
        // Pay down 95% in ~100 ms, keeping the existing two-notch step cap.
        let fraction = -(-30. * dt).exp_m1();
        self.lines = (self.pending * fraction).clamp(-2., 2.);
        self.pending -= self.lines;
        if self.pending.abs() < 0.0001 && (self.lines + self.pending).abs() <= 2. {
            self.lines += self.pending;
            self.pending = 0.;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn update(
    mut zoom: ResMut<Zoom>,
    mut wheel: MessageReader<MouseWheel>,
    mut pinch: MessageReader<PinchGesture>,
    window: Single<(Entity, &Window)>,
    keys: Res<ButtonInput<KeyCode>>,
    input: Res<TacticalInput>,
    buttons: Query<&ButtonVisualState, With<roster::Command>>,
    orbit: Res<Orbit>,
    time: Res<Time<Real>>,
) {
    let (id, window) = *window;
    if !window.focused
        || input.direct()
        || input.in_hq
        || input.gesture().is_some()
        || input.load_requested
        || keys.any_just_pressed([KeyCode::Home, KeyCode::F9, KeyCode::KeyV])
        || keys.any_pressed([KeyCode::NumpadAdd, KeyCode::NumpadSubtract])
        || window
            .cursor_position()
            .is_none_or(|p| p.x < DIAGNOSTIC_PANEL_WIDTH)
        || buttons.iter().any(|b| *b != ButtonVisualState::None)
    {
        wheel.clear();
        pinch.clear();
        *zoom = Zoom::default();
        return;
    }

    // Read individual messages. The accumulated Bevy resource can contain
    // mixed line and pixel values tagged with the last event's unit.
    for event in wheel.read().filter(|event| event.window == id) {
        if event.phase == TouchPhase::Canceled {
            zoom.pending = 0.;
            continue;
        }
        zoom.push(match event.unit {
            MouseScrollUnit::Line => event.y,
            MouseScrollUnit::Pixel => event.y / window.scale_factor() / 48.,
        });
    }
    for event in pinch.read() {
        zoom.push(event.0 * 10.);
    }
    zoom.tick(orbit.distance, time.delta_secs());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::tactical_distance;
    use std::time::Duration;

    fn apply(zoom: &Zoom, distance: f32) -> f32 {
        tactical_distance(distance, MouseScrollUnit::Line, zoom.lines, 0.)
    }

    #[test]
    fn travel_survives_low_fps_and_a_coalesced_burst() {
        for hz in [15, 30, 60, 120] {
            for packets in [1, 4, 8] {
                let mut zoom = Zoom::default();
                let mut distance = 44.;
                for frame in 0..hz {
                    if frame < packets {
                        zoom.push(4. / packets as f32);
                    }
                    zoom.tick(distance, 1. / hz as f32);
                    assert!((0. ..=2.).contains(&zoom.lines));
                    distance = apply(&zoom, distance);
                }
                assert!((distance - 44. * (-0.4f32).exp()).abs() < 0.001);
                assert_eq!(zoom.pending, 0.);
            }
        }
    }

    #[test]
    fn reversals_and_camera_stops_drop_residual_input() {
        let mut zoom = Zoom::default();
        zoom.push(1e9);
        zoom.tick(44., 0.8);
        assert_eq!(zoom.lines, 2.);
        assert_eq!(zoom.pending, 3.);
        zoom.push(f32::NAN);
        zoom.push(-1.);
        zoom.tick(44., 1. / 120.);
        assert!(zoom.lines < 0.);
        zoom.tick(180., 0.1);
        assert_eq!((zoom.lines, zoom.pending), (0., 0.));
        zoom.push(1.);
        zoom.tick(2.5, 0.1);
        assert_eq!((zoom.lines, zoom.pending), (0., 0.));
    }

    fn fixture(scale: f32) -> (App, Entity) {
        let mut app = App::new();
        let mut time = Time::<Real>::default();
        time.advance_by(Duration::from_secs_f32(1. / 30.));
        app.insert_resource(time)
            .init_resource::<Zoom>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<TacticalInput>()
            .insert_resource(Orbit {
                target: Vec3::ZERO,
                yaw: 0.,
                pitch: 0.5,
                distance: 44.,
            })
            .add_message::<MouseWheel>()
            .add_message::<PinchGesture>()
            .add_systems(Update, update);
        let mut window = Window {
            focused: true,
            ..default()
        };
        window.resolution.set_scale_factor_override(Some(scale));
        window.set_cursor_position(Some(Vec2::new(450., 120.)));
        let id = app.world_mut().spawn(window).id();
        (app, id)
    }

    fn scroll(app: &mut App, window: Entity, unit: MouseScrollUnit, y: f32) {
        app.world_mut().write_message(MouseWheel {
            window,
            unit,
            x: 0.,
            y,
            phase: TouchPhase::Moved,
        });
    }

    #[test]
    fn wheel_pixels_and_pinch_are_normalized_before_combining() {
        for scale in [1., 1.5, 2.] {
            let (mut app, id) = fixture(scale);
            scroll(&mut app, id, MouseScrollUnit::Pixel, 48. * scale);
            scroll(&mut app, id, MouseScrollUnit::Line, 1.);
            scroll(&mut app, Entity::PLACEHOLDER, MouseScrollUnit::Line, -5.);
            app.world_mut().write_message(PinchGesture(0.1));
            app.update();
            let z = app.world().resource::<Zoom>();
            assert!((z.pending + z.lines - 3.).abs() < 0.0001);
            assert!(z.lines > 0. && z.pending > 0.);
        }
    }

    #[test]
    fn campaign_controls_apply_each_gesture_once_and_legacy_keeps_raw_input() {
        use crate::training::{Preview, controls};
        use bevy::{
            ecs::system::RunSystemOnce,
            input::mouse::{AccumulatedMouseMotion, AccumulatedMouseScroll},
        };
        let (mut app, id) = fixture(2.);
        app.init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<AccumulatedMouseMotion>()
            .init_resource::<Time>()
            .insert_resource(AccumulatedMouseScroll {
                unit: MouseScrollUnit::Pixel,
                delta: Vec2::new(0., 96.),
            })
            .insert_resource(Preview {
                scene: None,
                screenshot: None,
                focus: Vec3::ZERO,
                span: 1000.,
                grid: None,
                playable: true,
                first_area: true,
            })
            .add_systems(Update, controls.after(update));
        scroll(&mut app, id, MouseScrollUnit::Pixel, 96.);
        for _ in 0..20 {
            app.update();
        }
        let distance = app.world().resource::<Orbit>().distance;
        assert!((distance - 44. * (-0.1f32).exp()).abs() < 0.001);
        app.world_mut().remove_resource::<Zoom>();
        app.world_mut().run_system_once(controls).unwrap();
        assert_eq!(
            app.world().resource::<Orbit>().distance,
            tactical_distance(distance, MouseScrollUnit::Pixel, 96., 0.)
        );
    }

    #[test]
    fn blocked_gestures_do_not_replay_when_the_camera_is_released() {
        let (mut app, id) = fixture(1.);
        for block in 0..4 {
            scroll(&mut app, id, MouseScrollUnit::Line, 2.);
            app.update();
            assert!(app.world().resource::<Zoom>().pending > 0.);
            match block {
                0 => app.world_mut().get_mut::<Window>(id).unwrap().focused = false,
                1 => app.world_mut().resource_mut::<TacticalInput>().in_hq = true,
                2 => app
                    .world_mut()
                    .resource_mut::<ButtonInput<KeyCode>>()
                    .press(KeyCode::F9),
                _ => app
                    .world_mut()
                    .get_mut::<Window>(id)
                    .unwrap()
                    .set_cursor_position(Some(Vec2::ONE)),
            }
            scroll(&mut app, id, MouseScrollUnit::Pixel, 120.);
            app.world_mut().write_message(PinchGesture(0.2));
            app.update();
            let mut window = app.world_mut().get_mut::<Window>(id).unwrap();
            window.focused = true;
            window.set_cursor_position(Some(Vec2::new(450., 120.)));
            app.world_mut().resource_mut::<TacticalInput>().in_hq = false;
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
            app.update();
            let z = app.world().resource::<Zoom>();
            assert_eq!((z.pending, z.lines), (0., 0.));
        }
    }
}
