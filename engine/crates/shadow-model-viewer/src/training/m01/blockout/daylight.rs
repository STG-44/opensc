//! The camera lowers walls to expose the room. Sunlight still travels through
//! the physical openings, regardless of the side the player is looking from.
use super::super::{Squad, landscape::Batch, premises};
use super::*;
use bevy::light::NotShadowCaster;

pub(in crate::training::m01) fn install(app: &mut App) {
    app.add_systems(PostStartup, setup)
        .add_systems(Update, sync_door.after(premises::display));
}

// Use the same wall segments as collision, including the lintel over the
// entrance. Split only the sunlight geometry so orders still hit solid walls.
fn sections(site: &Blockout) -> Vec<Wall> {
    let mut parts = Vec::new();
    for wall in &site.walls {
        let (along, normal, windows): (_, _, &[(f32, f32)]) = match wall.side(site.centre) {
            Facade::East | Facade::West => (Vec3::Z, Vec3::X, &END_WINDOWS),
            Facade::North | Facade::South => (Vec3::X, Vec3::Z, &LONG_WINDOWS),
        };
        let origin = site.centre + normal * (wall.centre - site.centre).dot(normal);
        let low = wall.centre - site.centre - wall.size * 0.5;
        let high = low + wall.size;
        let mut left = low.dot(along);
        let right = high.dot(along);
        // Meet the underside of the sloped roof behind the eaves.
        let top = high.y + 0.25;
        let mut add = |a: f32, b: f32, bottom: f32, upper: f32, depth: f32| {
            if b > a && upper > bottom {
                parts.push(Wall {
                    centre: origin + along * ((a + b) * 0.5) + Vec3::Y * ((bottom + upper) * 0.5),
                    size: along * (b - a) + Vec3::Y * (upper - bottom) + normal * depth,
                });
            }
        };
        for &(x, y) in windows {
            // Free area inside the sash. Keep the mullion and transom thin
            // so grazing light is clipped by the reveal, not a solid grille.
            let (a, b) = (x - 0.57, x + 0.57);
            let (sill, head) = (y - 0.61, y + 0.61);
            if a < left || b > right || sill < low.y || head > high.y {
                continue;
            }
            add(left, a, low.y, top, WALL_DEPTH);
            add(a, b, low.y, sill, WALL_DEPTH);
            add(a, b, head, top, WALL_DEPTH);
            add(x - 0.032, x + 0.032, sill, head, 0.055);
            add(a, b, y + 0.16, y + 0.22, 0.055);
            left = b;
        }
        add(left, right, low.y, top, WALL_DEPTH);
    }
    parts
}

#[derive(Component)]
struct ClosedEntrance;

fn setup(
    mut commands: Commands,
    site: Res<Blockout>,
    faces: Query<Entity, With<Facade>>,
    fixtures: Query<(Entity, &premises::Fixture)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // The visible plaster, backing boards and panorama panes are opaque.
    // Leaving any of them in the sun pass would seal the window again.
    for entity in &faces {
        commands.entity(entity).insert(NotShadowCaster);
    }
    for (entity, part) in &fixtures {
        if matches!(part, premises::Fixture::Door { .. }) {
            commands.entity(entity).insert(NotShadowCaster);
        }
    }
    let mut shell = Batch::default();
    for part in sections(&site) {
        shell.solid(part.centre, part.size, Vec3::ONE);
    }
    let material = materials.add(StandardMaterial::default());
    commands.spawn((
        Name::new("HQ wall and sash shadows"),
        RenderLayers::layer(HQ_SHADOW_LAYER),
        Mesh3d(meshes.add(shell.finish())),
        MeshMaterial3d(material.clone()),
    ));
    // Both sliding leaves retract behind solid masonry when open.
    let (centre, size) = site.door_bounds();
    commands.spawn((
        Name::new("HQ closed entrance shadow"),
        ClosedEntrance,
        RenderLayers::layer(HQ_SHADOW_LAYER),
        Mesh3d(meshes.add(Cuboid::from_size(size))),
        MeshMaterial3d(material),
        Transform::from_translation(centre),
        Visibility::Hidden,
    ));
}

fn sync_door(squad: Res<Squad>, mut door: Single<&mut Visibility, With<ClosedEntrance>>) {
    door.set_if_neq(if squad.premises.door_closed {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::tests::player;

    fn blocks(parts: &[Wall], point: Vec3) -> bool {
        parts
            .iter()
            .any(|p| (point - p.centre).abs().cmple(p.size * 0.5).all())
    }

    #[test]
    fn ten_openings_cast_the_sash_shadow_and_keep_masonry_solid() {
        let (mut site, _) = super::super::tests::site();
        let parts = sections(&site);
        assert!(parts.iter().all(|p| p.size.cmpgt(Vec3::ZERO).all()));
        let mut panes = 0;
        for sign in [-1., 1.] {
            for (normal, along, half, windows) in [
                (Vec3::X, Vec3::Z, site.size.x * 0.5, END_WINDOWS.as_slice()),
                (Vec3::Z, Vec3::X, site.size.y * 0.5, LONG_WINDOWS.as_slice()),
            ] {
                let base = site.centre + normal * (half * sign);
                for &(x, y) in windows {
                    let centre = base + along * x + Vec3::Y * y;
                    for column in [-0.28, 0.28] {
                        for row in [-0.24, 0.41] {
                            let pane = centre + along * column + Vec3::Y * row;
                            assert!(!blocks(&parts, pane));
                            assert!(blocks(&site.walls, pane));
                            panes += 1;
                        }
                    }
                    assert!(blocks(&parts, centre));
                    assert!(blocks(&parts, centre + along * 0.3 + Vec3::Y * 0.19));
                    for dir in [-1., 1.] {
                        assert!(blocks(&parts, centre + along * (dir * 0.72)));
                        assert!(blocks(&parts, centre + Vec3::Y * (dir * 0.78)));
                    }
                }
            }
        }
        assert_eq!(panes, 40);
        let door = site.door_bounds().0;
        assert!(!blocks(&parts, door));
        assert!(blocks(
            &parts,
            door.with_y(site.centre.y + DOOR_HEIGHT + 0.1)
        ));
        site.facing_camera = [Some(Facade::West), Some(Facade::North)];
        let bounds = |site: &Blockout| {
            sections(site)
                .iter()
                .map(|p| (p.centre, p.size))
                .collect::<Vec<_>>()
        };
        let first = bounds(&site);
        site.facing_camera = [Some(Facade::East), Some(Facade::South)];
        assert_eq!(first, bounds(&site));
    }

    #[test]
    fn only_the_full_height_door_casts_when_closed_even_with_the_wall_lowered() {
        let (mut site, _) = super::super::tests::site();
        site.facing_camera = [Some(Facade::East), None];
        let (centre, _) = site.door_bounds();
        assert_eq!(site.visible_door().1.y, SILL);
        let mut app = App::new();
        app.insert_resource(site)
            .insert_resource(Squad::new([player(), player()]))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>();
        let face = app.world_mut().spawn(Facade::West).id();
        let leaf = app
            .world_mut()
            .spawn(premises::Fixture::Door {
                closed: centre,
                slide: 0.9,
            })
            .id();
        let lamp = app
            .world_mut()
            .spawn(premises::Fixture::Lamp { start: centre })
            .id();
        install(&mut app);
        for closed in [true, false, true] {
            app.world_mut().resource_mut::<Squad>().premises.door_closed = closed;
            app.update();
            let world = app.world_mut();
            assert!(world.get::<NotShadowCaster>(face).is_some());
            assert!(world.get::<NotShadowCaster>(leaf).is_some());
            assert!(world.get::<NotShadowCaster>(lamp).is_none());
            let (v, t, layers) = world
                .query_filtered::<(&Visibility, &Transform, &RenderLayers), With<ClosedEntrance>>()
                .single(world)
                .unwrap();
            assert_eq!(*v != Visibility::Hidden, closed);
            assert_eq!(t.translation, centre);
            assert_eq!(t.scale, Vec3::ONE);
            assert_eq!(*layers, RenderLayers::layer(HQ_SHADOW_LAYER));
        }
    }
}
