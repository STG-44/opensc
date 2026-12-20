//! Small, reversible interactions within the rented HQ. Only the entrance
//! changes navigable space. Cabinet panels and the lamp stay within furniture.
use super::{Blockout, Squad, interaction::Action, mission::Progress};
use crate::training::Preview;
use bevy::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Premises {
    pub door_closed: bool,
    pub lights_off: bool,
    pub cabinet_open: bool,
    lamp_moved: bool,
}

impl Premises {
    pub fn valid(self, mission: &Progress) -> bool {
        (!self.lights_off && !self.lamp_moved || mission.documents.contains(&Action::Lease))
            && (!self.cabinet_open || mission.documents.contains(&Action::Inventory))
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Entry,
    Cabinet,
    Desk,
}

fn nearby(squad: &Squad, site: &Blockout) -> Option<Place> {
    squad.campaign.as_ref()?;
    let actor = &squad.members[squad.command_actor()?].actor;
    let p = actor.position;
    if actor.destination.is_some() {
        return None;
    }
    let (door, _) = site.door_bounds();
    if p.xz().distance_squared(door.xz()) <= 1.55 * 1.55 {
        return Some(Place::Entry);
    }
    site.objects.iter().find_map(|o| {
        if !squad.mission.documents.contains(&o.action)
            || p.distance_squared(o.approach) > 1.1 * 1.1
        {
            return None;
        }
        match o.action {
            Action::Inventory => Some(Place::Cabinet),
            Action::Lease => Some(Place::Desk),
            _ => None,
        }
    })
}

fn occupied(squad: &Squad, site: &Blockout) -> bool {
    let (door, size) = site.door_bounds();
    let clearance = size.xz() * 0.5 + Vec2::splat(0.22);
    squad
        .actors()
        .any(|actor| (actor.position - door).xz().abs().cmplt(clearance).all())
}

pub(super) fn hint(squad: &Squad, site: &Blockout, ru: bool) -> Option<&'static str> {
    let t = |a, b| if ru { a } else { b };
    let state = squad.premises;
    Some(match nearby(squad, site)? {
        Place::Entry if state.door_closed => t("E — открыть дверь", "E   Open door"),
        Place::Entry if occupied(squad, site) => t("Освободите дверной проём", "Clear the doorway"),
        Place::Entry => t("E — закрыть дверь", "E   Close door"),
        Place::Cabinet if state.cabinet_open => t("E — закрыть шкаф", "E   Close cabinet"),
        Place::Cabinet => t("E — открыть шкаф", "E   Open cabinet"),
        Place::Desk if state.lights_off => t(
            "E — включить свет\nL — переставить лампу",
            "E   Turn on the lights\nL   Move desk lamp",
        ),
        Place::Desk => t(
            "E — выключить свет\nL — переставить лампу",
            "E   Turn off the lights\nL   Move desk lamp",
        ),
    })
}

fn operate(squad: &mut Squad, site: &Blockout, key: KeyCode) {
    if squad.frozen() {
        return;
    }
    match (nearby(squad, site), key) {
        (Some(Place::Entry), KeyCode::KeyE)
            if squad.premises.door_closed || !occupied(squad, site) =>
        {
            squad.premises.door_closed = !squad.premises.door_closed;
            for member in &mut squad.members {
                // Re-plan active routes against the new entrance on the next step.
                member.actor.route.clear();
                member.follow_target = None;
            }
        }
        (Some(Place::Desk), KeyCode::KeyE) => {
            squad.premises.lights_off = !squad.premises.lights_off
        }
        (Some(Place::Desk), KeyCode::KeyL) => {
            squad.premises.lamp_moved = !squad.premises.lamp_moved
        }
        (Some(Place::Cabinet), KeyCode::KeyE) => {
            squad.premises.cabinet_open = !squad.premises.cabinet_open
        }
        _ => return,
    }
    squad.feedback = None;
}

pub(super) fn input(
    keys: Res<ButtonInput<KeyCode>>,
    window: Single<&Window>,
    preview: Res<Preview>,
    mut site: ResMut<Blockout>,
    mut squad: ResMut<Squad>,
) {
    if window.focused
        && preview.screenshot.is_none()
        && !keys.any_just_pressed([
            KeyCode::F5,
            KeyCode::F9,
            KeyCode::KeyV,
            KeyCode::Tab,
            KeyCode::Escape,
            KeyCode::KeyI,
        ])
        && let Some(key) = [KeyCode::KeyE, KeyCode::KeyL]
            .into_iter()
            .find(|&k| keys.just_pressed(k))
    {
        operate(&mut squad, &site, key);
    }
    if site.door_closed != squad.premises.door_closed {
        site.door_closed = squad.premises.door_closed;
    }
}

#[derive(Component)]
pub(super) enum Fixture {
    Door { closed: Vec3, slide: f32 },
    Cabinet { closed: Vec3, slide: f32 },
    Lamp { start: Vec3 },
}

pub(super) fn display(
    squad: Res<Squad>,
    site: Res<Blockout>,
    mut parts: Query<(&Fixture, &mut Transform)>,
) {
    let state = squad.premises;
    for (part, mut pose) in &mut parts {
        let position = match *part {
            Fixture::Door { closed, slide } => {
                let (middle, size) = site.visible_door();
                let scale = size.y / site.door_bounds().1.y;
                if pose.scale.y != scale {
                    pose.scale.y = scale;
                }
                let closed = closed.with_y(middle.y);
                if state.door_closed {
                    closed
                } else {
                    closed + Vec3::Z * slide
                }
            }
            Fixture::Cabinet { closed, slide } => {
                if state.cabinet_open {
                    closed + Vec3::X * slide
                } else {
                    closed
                }
            }
            Fixture::Lamp { start } => {
                if state.lamp_moved {
                    start - Vec3::X * 0.74
                } else {
                    start
                }
            }
        };
        if pose.translation != position {
            pose.translation = position;
        }
    }
}

use super::landscape::{Batch, rgb, unit};

pub(super) const RUG_SIZE: Vec2 = Vec2::new(3.8, 2.2);

fn floor(site: &Blockout, batch: &mut Batch) {
    // Stagger board ends, using a single vertex-colour mesh for the room.
    let span = site.size;
    let rows = (span.y / 0.18).ceil() as u32;
    let width = span.y / rows as f32;
    for row in 0..rows {
        let mut x = 0.;
        let mut seed = row * 32;
        while x < span.x - 0.02 {
            let len = (if x == 0. {
                0.65 + unit(seed) * 2.1
            } else {
                2.3 + unit(seed) * 1.1
            })
            .min(span.x - x);
            let start =
                site.centre + Vec3::new(x - span.x * 0.5, 0.014, row as f32 * width - span.y * 0.5);
            let along = Vec3::X * (len - 0.01);
            let across = Vec3::Z * (width - 0.006);
            batch.face(
                [start, start + across, start + across + along, start + along],
                rgb(0x976a47) * (0.76 + unit(seed + 7) * 0.36),
            );
            x += len;
            seed += 1;
        }
    }
    for side in [-1., 1.] {
        batch.solid(
            site.centre + Vec3::new(0., 0.08, side * (span.y * 0.5 - 0.15)),
            Vec3::new(span.x - 0.28, 0.16, 0.04),
            rgb(0x583928),
        );
    }
    for (i, (w, d, color)) in [
        (RUG_SIZE.x, RUG_SIZE.y, 0x4b3327),
        (3.73, 2.13, 0x944937),
        (3.52, 1.92, 0xd0a368),
        (3.44, 1.84, 0x773d34),
        (3.36, 1.76, 0x864537),
    ]
    .into_iter()
    .enumerate()
    {
        batch.solid(
            site.centre + Vec3::new(0., 0.016 + i as f32 * 0.002, 0.),
            Vec3::new(w, 0.004, d),
            rgb(color),
        );
    }
}

fn furnishings(site: &Blockout, batch: &mut Batch) {
    for object in &site.objects {
        let at = object.centre;
        let size = object.size;
        let top = at + Vec3::Y * (size.y * 0.5);
        if object.action == Action::Manifest {
            batch.solid(at, size - Vec3::splat(0.025), rgb(0x735033));
            batch.solid(
                top - Vec3::Y * 0.045,
                Vec3::new(size.x, 0.09, size.z),
                rgb(0x9e7349),
            );
            batch.solid(
                at + Vec3::Z * (size.z * 0.5),
                Vec3::new(0.22, 0.09, 0.02),
                rgb(0xd2c49e),
            );
        } else if matches!(object.action, Action::Lease | Action::Report) {
            let timber = rgb(0x5a3927);
            batch.solid(
                top - Vec3::Y * 0.032,
                Vec3::new(size.x, 0.064, size.z),
                rgb(0x81543a),
            );
            batch.solid(
                top - Vec3::Y * 0.13,
                Vec3::new(size.x - 0.11, 0.14, size.z - 0.11),
                timber,
            );
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let leg =
                        at + Vec3::new(x * (size.x / 2. - 0.1), -0.03, z * (size.z / 2. - 0.1));
                    batch.solid(leg, Vec3::new(0.08, size.y - 0.06, 0.08), timber);
                }
                let drawer = top + Vec3::new(x * size.x * 0.23, -0.13, size.z * 0.5 - 0.045);
                batch.solid(
                    drawer,
                    Vec3::new(size.x * 0.44, 0.114, 0.025),
                    rgb(0x86573c),
                );
                batch.solid(
                    drawer + Vec3::Z * 0.026,
                    Vec3::new(0.135, 0.024, 0.032),
                    rgb(0xb98b51),
                );
            }
            if object.action == Action::Report {
                batch.solid(
                    top + Vec3::Y * 0.005,
                    Vec3::new(0.88, 0.01, 0.52),
                    rgb(0x31453e),
                );
            }
        } else {
            continue;
        }
        let paper = top + Vec3::Y * 0.032;
        batch.solid(
            paper - Vec3::Y * 0.012,
            Vec3::new(0.39, 0.018, 0.31),
            rgb(0xab7641),
        );
        batch.solid(paper, Vec3::new(0.32, 0.012, 0.27), rgb(0xeadfc1));
        for line in 0..6 {
            batch.solid(
                paper + Vec3::new(0., 0.008, line as f32 * 0.032 - 0.08),
                Vec3::new(if line == 0 { 0.13 } else { 0.23 }, 0.004, 0.008),
                rgb(0x73624c),
            );
        }
    }
}

pub(super) fn spawn(
    mut commands: Commands,
    site: Res<Blockout>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let matte = materials.add(StandardMaterial {
        perceptual_roughness: 0.84,
        ..default()
    });
    let wood = rgb(0x76492e);
    let frame = rgb(0x472e1f);
    let brass = rgb(0xbc9052);
    let enamel = rgb(0x4a6159);
    let metal = rgb(0x22312e);
    let paper = rgb(0xddcfa9);
    let mut fixed = Batch::default();
    floor(&site, &mut fixed);
    furnishings(&site, &mut fixed);
    let (middle, size) = site.door_bounds();
    let width = size.z * 0.5;
    let mut doorway = Batch::default();
    for side in [-1., 1.] {
        let closed = middle + Vec3::Z * side * width * 0.5;
        let mut leaf = Batch::default();
        leaf.solid(Vec3::ZERO, Vec3::new(0.07, size.y, width), wood);
        for face in [-1., 1.] {
            let front = Vec3::X * face * 0.04;
            for h in [-0.55, 0.51] {
                leaf.solid(
                    front + Vec3::Y * h,
                    Vec3::new(0.018, 0.84, width - 0.17),
                    frame,
                );
                leaf.solid(
                    front + Vec3::new(face * 0.012, h, 0.),
                    Vec3::new(0.012, 0.78, width - 0.23),
                    wood,
                );
            }
            leaf.solid(
                front + Vec3::new(face * 0.038, -0.08, -side * (width * 0.5 - 0.09)),
                Vec3::new(0.05, 0.24, 0.034),
                brass,
            );
        }
        commands.spawn((
            Name::new("HQ entrance"),
            Fixture::Door {
                closed,
                slide: side * (width + 0.025),
            },
            Mesh3d(meshes.add(leaf.finish())),
            MeshMaterial3d(matte.clone()),
            Transform::from_translation(closed),
        ));
        doorway.solid(
            middle + Vec3::Z * (side * (width + 0.04)),
            Vec3::new(0.34, size.y, 0.08),
            frame,
        );
    }
    doorway.solid(
        middle + Vec3::Y * (size.y * 0.5),
        Vec3::new(0.34, 0.12, size.z + 0.16),
        frame,
    );
    commands.spawn((
        Name::new("HQ door frame"),
        super::blockout::Facade::East,
        Mesh3d(meshes.add(doorway.finish())),
        MeshMaterial3d(matte.clone()),
    ));

    if let Some(c) = site.objects.iter().find(|o| o.action == Action::Inventory) {
        let at = |x, y, z| c.centre + c.size * Vec3::new(x, y, z);
        fixed.solid(at(0., 0., 0.47), c.size * Vec3::new(1., 1., 0.06), metal);
        for sign in [-1., 1.] {
            fixed.solid(
                at(sign * 0.475, 0., 0.),
                c.size * Vec3::new(0.05, 1., 1.),
                enamel,
            );
        }
        for y in [-0.48, -0.17, 0.14, 0.48] {
            fixed.solid(at(0., y, 0.), c.size * Vec3::new(1., 0.04, 1.), metal);
        }
        fixed.solid(
            at(-0.22, 0., -0.36),
            c.size * Vec3::new(0.45, 0.92, 0.06),
            enamel,
        );
        for (i, h) in [0.21, 0.23, 0.18, 0.22].into_iter().enumerate() {
            fixed.solid(
                at(0.09 + i as f32 * 0.085, 0.16 + h / 2., -0.05),
                c.size * Vec3::new(0.072, h, 0.5),
                if i % 2 == 0 { paper } else { wood },
            );
        }
        let mut door = Batch::default();
        door.solid(Vec3::ZERO, c.size * Vec3::new(0.45, 0.92, 0.054), enamel);
        door.solid(
            c.size * Vec3::new(-0.155, 0.02, -0.046),
            c.size * Vec3::new(0.02, 0.115, 0.04),
            brass,
        );
        door.solid(
            c.size * Vec3::new(0., 0.33, -0.036),
            c.size * Vec3::new(0.17, 0.04, 0.015),
            paper,
        );
        let closed = at(0.225, 0., -0.424);
        commands.spawn((
            Name::new("HQ cabinet"),
            Fixture::Cabinet {
                closed,
                slide: -c.size.x * 0.45,
            },
            Mesh3d(meshes.add(door.finish())),
            MeshMaterial3d(matte.clone()),
            Transform::from_translation(closed),
        ));
    }
    commands.spawn((
        Name::new("HQ interior"),
        Mesh3d(meshes.add(fixed.finish())),
        MeshMaterial3d(matte.clone()),
    ));
    if let Some(desk) = site.objects.iter().find(|o| o.action == Action::Lease) {
        let start = desk.centre + Vec3::new(0.43, desk.size.y * 0.5, 0.2);
        let mut lamp = Batch::default();
        lamp.solid(Vec3::Y * 0.016, Vec3::new(0.2, 0.032, 0.2), metal);
        lamp.solid(Vec3::Y * 0.17, Vec3::new(0.03, 0.32, 0.03), brass);
        lamp.solid(Vec3::Y * 0.37, Vec3::new(0.24, 0.07, 0.22), enamel);
        let base = commands
            .spawn((
                Name::new("Reading lamp"),
                Fixture::Lamp { start },
                Mesh3d(meshes.add(lamp.finish())),
                MeshMaterial3d(matte),
                Transform::from_translation(start),
            ))
            .id();
        commands.spawn((
            ChildOf(base),
            PointLight {
                color: Color::srgb(1., 0.79, 0.54),
                intensity: 6000.,
                range: 4.5,
                ..default()
            },
            Mesh3d(meshes.add(Cuboid::new(0.17, 0.05, 0.16))),
            MeshMaterial3d(materials.add(StandardMaterial {
                emissive: LinearRgba::rgb(8., 5., 2.),
                ..default()
            })),
            Transform::from_translation(Vec3::Y * 0.31),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        BUNDLED_LAYOUT, BUNDLED_TERRAIN,
        blockout::{HeadquartersLights, headquarters_lights},
        campaign::{Session, arrival_party},
        decode,
    };
    use super::*;
    use crate::{navigation::World, player::tests::player};

    #[test]
    fn the_sliding_door_shares_its_obstruction_with_picks_routes_and_movement() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let mut site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let mut squad = Squad::new([player(), player()]);
        squad
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        squad.select(1);
        let (door, _) = site.door_bounds();
        let threshold = door.with_y(site.centre.y);
        let outside = threshold + Vec3::X * 1.1;
        let inside = threshold - Vec3::X * 1.1;
        squad.members[0].actor.position = outside;
        squad.members[1].actor.position = threshold;
        operate(&mut squad, &site, KeyCode::KeyE);
        assert!(!squad.premises.door_closed);
        squad.members[1].actor.position = outside + Vec3::Z * 1.2;
        let ray = Ray3d::new(door + Vec3::X * 1.1, Dir3::NEG_X);
        for closed in [true, false] {
            operate(&mut squad, &site, KeyCode::KeyE);
            assert_eq!(squad.premises.door_closed, closed);
            site.door_closed = closed;
            assert_eq!(site.occluded(ray, 2.2, false), closed);
            assert_eq!(site.free(threshold, 1.8), !closed);
            assert_eq!(site.blocks_step(outside, inside, 1.8, &grid), closed);
            assert_eq!(
                World::blockout(&grid, &site, 1.8).clear(outside, inside),
                !closed
            );
        }
        squad.paused = true;
        operate(&mut squad, &site, KeyCode::KeyE);
        assert!(!squad.premises.door_closed);
    }

    #[test]
    fn desk_and_cabinet_interactions_survive_a_return_to_hq() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let mut squad = Squad::new([player(), player()]);
        squad
            .bind(Session::new(2).unwrap(), &arrival_party())
            .unwrap();
        squad.select(1);
        let point = |action| {
            site.objects
                .iter()
                .find(|o| o.action == action)
                .unwrap()
                .approach
        };
        squad.members[0].actor.position = point(Action::Lease);
        operate(&mut squad, &site, KeyCode::KeyE);
        assert_eq!(squad.premises, Premises::default());
        squad.mission.use_action(Action::Lease, None);
        operate(&mut squad, &site, KeyCode::KeyL);
        operate(&mut squad, &site, KeyCode::KeyE);
        squad.members[0].actor.position = point(Action::Inventory);
        squad.mission.use_action(Action::Inventory, None);
        operate(&mut squad, &site, KeyCode::KeyE);
        assert!(
            squad.premises.cabinet_open && squad.premises.lights_off && squad.premises.lamp_moved
        );
        assert!(!squad.premises.valid(&Progress::default()));
        let state = squad.premises;
        let mut camera = crate::training::player_view(site.centre);
        squad.mission.use_action(Action::Manifest, None);
        squad.mission.use_action(Action::Report, None);
        squad.begin_revisit(&site, &mut camera).unwrap();
        assert_eq!(squad.premises, state);
        let mut app = App::new();
        app.insert_resource(squad)
            .insert_resource(site)
            .add_systems(Update, (headquarters_lights, display));
        let light = app
            .world_mut()
            .spawn((HeadquartersLights, PointLight::default()))
            .id();
        let start = Vec3::new(4., 1., 1.);
        let lamp = app
            .world_mut()
            .spawn((Fixture::Lamp { start }, Transform::default()))
            .id();
        app.update();
        assert_eq!(app.world().get::<PointLight>(light).unwrap().intensity, 0.);
        assert_eq!(
            app.world().get::<Transform>(lamp).unwrap().translation,
            start - Vec3::X * 0.74
        );
        app.world_mut().resource_mut::<Squad>().premises = Premises::default();
        app.update();
        assert!(app.world().get::<PointLight>(light).unwrap().intensity > 0.);
        assert_eq!(
            app.world().get::<Transform>(lamp).unwrap().translation,
            start
        );
    }
}
