//! Authored waterfront and headquarters for the M01 playtest.
use super::interaction::{self, Object, ObjectData};
use super::mission::{ARRIVAL_ACTIONS, Chapter};
use crate::{environment, obstacles, player, training::Preview};
use bevy::camera::visibility::RenderLayers;
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use serde::Deserialize;
use shadow_formats::TerrainGrid;
use std::{error::Error, fs::File, io::Read, path::Path};

use crate::map_scene::WORLD_SCALE;

pub(super) mod daylight;

// Shared by both faces of the joinery and the full-height sunlight mask.
// Coordinates are measured along each wall from the centre of the room.
pub(super) const LONG_WINDOWS: [(f32, f32); 3] = [(-3.65, 1.58), (0., 1.58), (3.65, 1.58)];
pub(super) const END_WINDOWS: [(f32, f32); 2] = [(-2.48, 1.54), (2.48, 1.54)];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Layout {
    version: u8,
    chapter: Option<Chapter>,
    climate: Option<environment::MissionClimate>,
    revisit: Option<Revisit>,
    arrival: [f32; 2],
    water_height: f32,
    road_width: f32,
    road: Vec<[f32; 2]>,
    headquarters: Headquarters,
    #[serde(default)]
    objects: Vec<ObjectData>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Headquarters {
    centre: [f32; 2],
    size: [f32; 2],
    wall_height: f32,
    door_width: f32,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Revisit {
    pub climate: environment::MissionClimate,
    pub dry_room_available: bool,
}

#[derive(Resource)]
pub(crate) struct Blockout {
    pub arrival: Vec2,
    pub(super) landscape: Option<super::landscape::Landscape>,
    pub(super) previous_ground: Option<TerrainGrid>,
    chapter: Option<Chapter>,
    pub(crate) climate: Option<environment::MissionClimate>,
    pub(super) revisit: Option<Revisit>,
    pub(super) objects: Vec<Object>,
    pub(super) centre: Vec3,
    pub(super) size: Vec2,
    pub(super) wall_height: f32,
    door_width: f32,
    water: f32,
    road_width: f32,
    road: Vec<Vec2>,
    walls: Vec<Wall>,
    // Presentation only. The collision mesh and saved world never change with the view.
    facing_camera: [Option<Facade>; 2],
    triangles: Vec<[Vec3; 3]>,
    pub(super) door_closed: bool,
    door_faces: [[Vec3; 3]; 12],
}

pub(super) const WALL_DEPTH: f32 = 0.28;
const DOOR_HEIGHT: f32 = 2.3;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Facade {
    East,
    West,
    North,
    South,
}

const SILL: f32 = 0.26;

#[derive(Component, Clone, Copy)]
pub(super) struct Wall {
    centre: Vec3,
    size: Vec3,
}
impl Wall {
    fn side(&self, origin: Vec3) -> Facade {
        if self.size.x <= WALL_DEPTH {
            if self.centre.x > origin.x {
                Facade::East
            } else {
                Facade::West
            }
        } else if self.centre.z > origin.z {
            Facade::South
        } else {
            Facade::North
        }
    }

    fn below(self, top: f32) -> Option<Self> {
        let bottom = self.centre.y - self.size.y * 0.5;
        let height = (top - bottom).min(self.size.y);
        (height > 0.).then(|| Self {
            centre: self.centre.with_y(bottom + height * 0.5),
            size: self.size.with_y(height),
        })
    }

    fn vertical_faces(&self) -> [[Vec3; 3]; 8] {
        let low = self.centre - self.size * 0.5;
        let high = self.centre + self.size * 0.5;
        let corners = [
            Vec3::new(low.x, low.y, low.z),
            Vec3::new(high.x, low.y, low.z),
            Vec3::new(high.x, low.y, high.z),
            Vec3::new(low.x, low.y, high.z),
        ];
        std::array::from_fn(|index| {
            let a = corners[index / 2];
            let b = corners[(index / 2 + 1) % 4];
            let up = Vec3::Y * self.size.y;
            if index % 2 == 0 {
                [a, b, b + up]
            } else {
                [a, b + up, a + up]
            }
        })
    }
}

fn ground(grid: &TerrainGrid, point: Vec2) -> Option<Vec3> {
    let position = Vec3::new(point.x, 0., -point.y);
    player::surface(grid, position).map(|height| position.with_y(height))
}

impl Blockout {
    pub fn load(path: &Path, grid: &mut TerrainGrid) -> Result<Self, Box<dyn Error>> {
        let mut bytes = Vec::new();
        File::open(path)?.take(16_385).read_to_end(&mut bytes)?;
        if bytes.len() > 16_384 {
            return Err("M01 layout exceeds 16 KiB".into());
        }
        Self::parse(&bytes, grid)
    }

    pub(super) fn parse(data: &[u8], grid: &mut TerrainGrid) -> Result<Self, Box<dyn Error>> {
        Self::prepare(serde_json::from_slice(data)?, grid)
    }

    pub(super) fn world(grid: &mut TerrainGrid) -> Result<Self, Box<dyn Error>> {
        let mut layout: Layout = serde_json::from_str(super::BUNDLED_LAYOUT)?;
        let shift = |point: &mut [f32; 2]| {
            for value in point {
                *value += super::landscape::OFFSET;
            }
        };
        shift(&mut layout.arrival);
        shift(&mut layout.headquarters.centre);
        for p in &mut layout.road {
            shift(p);
        }
        for object in &mut layout.objects {
            shift(&mut object.position);
            shift(&mut object.approach);
        }
        let mut site = Self::prepare(layout, grid)?;
        let mut world = super::landscape::Landscape::prepare(grid, site.water, &site.road)?;
        site.previous_ground = Some(grid.clone());
        super::landscape::relief::round_slopes(grid, &site, &mut world);
        site.landscape = Some(world);
        Ok(site)
    }

    fn prepare(layout: Layout, grid: &mut TerrainGrid) -> Result<Self, Box<dyn Error>> {
        let climate = layout
            .climate
            .map(environment::MissionClimate::validate)
            .transpose()?;
        if let Some(revisit) = layout.revisit {
            revisit.climate.validate()?;
        }
        let Headquarters {
            centre,
            size,
            wall_height,
            door_width,
        } = layout.headquarters;
        let centre = Vec2::from_array(centre);
        let size = Vec2::from_array(size);
        let arrival = Vec2::from_array(layout.arrival);
        let extent = Vec2::from_array(grid.extent()) * WORLD_SCALE;
        let road = layout
            .road
            .into_iter()
            .map(Vec2::from_array)
            .collect::<Vec<_>>();
        let within = |point: Vec2, margin: Vec2| {
            point.cmpge(margin).all() && point.cmple(extent - margin).all()
        };
        if layout.version != 1
            || !(-10_000.0..=10_000.0).contains(&layout.water_height)
            || !(1.0..=8.0).contains(&layout.road_width)
            || !(2..=32).contains(&road.len())
            || !road
                .iter()
                .all(|&p| within(p, Vec2::splat(layout.road_width)))
            || road.windows(2).any(|p| p[0].distance(p[1]) < 1.0)
            || !within(arrival, Vec2::ZERO)
            || !(8.0..=24.0).contains(&size.x)
            || !(6.0..=16.0).contains(&size.y)
            || !(2.6..=5.0).contains(&wall_height)
            || !(1.2..=size.y - 1.0).contains(&door_width)
            || !within(centre, size * 0.5 + Vec2::splat(9.))
            || (arrival - centre)
                .abs()
                .cmple(size * 0.5 + Vec2::splat(0.3))
                .all()
        {
            return Err("invalid M01 layout dimensions, positions or version".into());
        }
        let floor = ground(grid, centre).ok_or("headquarters lies outside terrain")?;
        if floor.y < layout.water_height + 0.45 {
            return Err("M01 headquarters must be above the waterline".into());
        }
        if road.windows(2).map(|p| p[0].distance(p[1])).sum::<f32>() > 2_000.0 {
            return Err("M01 approach exceeds the blockout road budget".into());
        }
        // The pad changes the same samples used by rendering, picks and walking.
        let step = grid.config.edge * WORLD_SCALE;
        let pad = size * 0.5 + Vec2::splat(step * 1.5);
        for (index, value) in grid.heights.iter_mut().enumerate() {
            let position = Vec2::new(
                (index % grid.config.width) as f32,
                (index / grid.config.width) as f32,
            ) * step;
            let distance = ((position - centre).abs() - pad).max(Vec2::ZERO).length();
            let weight = 1.0 - environment::smooth(0., 8., distance);
            *value = value.lerp(floor.y / WORLD_SCALE, weight);
        }
        if ground(grid, arrival).is_none_or(|p| p.y <= layout.water_height)
            || road
                .iter()
                .any(|&p| ground(grid, p).is_none_or(|p| p.y <= layout.water_height))
        {
            return Err("M01 arrival and road points must be on land".into());
        }
        let hx = size.x / 2.;
        let hz = size.y / 2.;
        let wall = |x, z, width, depth, bottom, height| Wall {
            centre: floor + Vec3::new(x, bottom + height / 2., z),
            size: Vec3::new(width, height, depth),
        };
        let wall_base = -0.22;
        let full_height = wall_height - wall_base;
        let door_side = (size.y - door_width) / 2.;
        let walls = vec![
            wall(-hx, 0., WALL_DEPTH, size.y, wall_base, full_height),
            wall(
                0.,
                -hz,
                size.x + WALL_DEPTH,
                WALL_DEPTH,
                wall_base,
                full_height,
            ),
            wall(
                0.,
                hz,
                size.x + WALL_DEPTH,
                WALL_DEPTH,
                wall_base,
                full_height,
            ),
            wall(
                hx,
                -(hz + door_width / 2.) / 2.,
                WALL_DEPTH,
                door_side,
                wall_base,
                full_height,
            ),
            wall(
                hx,
                (hz + door_width / 2.) / 2.,
                WALL_DEPTH,
                door_side,
                wall_base,
                full_height,
            ),
            wall(
                hx,
                0.,
                WALL_DEPTH,
                door_width,
                DOOR_HEIGHT,
                wall_height - DOOR_HEIGHT,
            ),
        ];
        let triangles = walls.iter().flat_map(Wall::vertical_faces).collect();
        let mut site = Self {
            arrival,
            landscape: None,
            previous_ground: None,
            chapter: layout.chapter,
            climate,
            revisit: layout.revisit,
            objects: Vec::new(),
            centre: floor,
            size,
            wall_height,
            door_width,
            water: layout.water_height,
            road_width: layout.road_width,
            road,
            walls,
            facing_camera: [None; 2],
            triangles,
            door_closed: false,
            door_faces: interaction::box_triangles(
                floor + Vec3::new(hx, DOOR_HEIGHT * 0.5, 0.),
                Vec3::new(0.07, DOOR_HEIGHT, door_width),
            ),
        };
        if layout.objects.len() > 16 {
            return Err("too many M01 contextual objects".into());
        }
        for data in layout.objects {
            let size = Vec3::from_array(data.size);
            if data.id.is_empty()
                || data.id.len() > 64
                || !data
                    .id
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || c == b'-')
                || site.objects.iter().any(|object| object.id == data.id)
                || !size.cmpge(Vec3::splat(0.25)).all()
                || !size.cmple(Vec3::splat(3.)).all()
            {
                return Err(format!("invalid M01 object: {}", data.id).into());
            }
            let origin =
                ground(grid, Vec2::from_array(data.position)).ok_or("object outside terrain")?;
            let approach =
                ground(grid, Vec2::from_array(data.approach)).ok_or("approach outside terrain")?;
            let gap = ((approach - origin).xz().abs() - size.xz() / 2.)
                .max(Vec2::ZERO)
                .length();
            if origin.y <= site.water || !(0.3..=1.5).contains(&gap) {
                return Err(format!("invalid approach distance: {}", data.id).into());
            }
            let centre = origin + Vec3::Y * size.y * 0.5;
            let triangles = interaction::box_triangles(centre, size);
            site.triangles.extend(triangles);
            site.objects.push(Object {
                id: data.id,
                centre,
                size,
                approach,
                action: data.action,
                triangles,
            });
        }
        for (index, object) in site.objects.iter().enumerate() {
            let eye = object.approach + Vec3::Y * 1.45;
            let direction = Dir3::new(object.centre - eye)?;
            if !site.free(object.approach, 1.8)
                || site.pick_object(grid, Ray3d::new(eye, direction), false, false) != Some(index)
            {
                return Err(format!("blocked M01 object approach: {}", object.id).into());
            }
        }
        if site.has_chapter()
            && ARRIVAL_ACTIONS.iter().any(|&action| {
                site.objects
                    .iter()
                    .filter(|object| object.action == action)
                    .count()
                    != 1
            })
        {
            return Err(
                "CH01 requires exactly one lease, inventory, manifest and report point".into(),
            );
        }
        if site.revisit.is_some()
            && (!site.has_chapter()
                || [interaction::Action::Otto, interaction::Action::RepairLamp]
                    .iter()
                    .any(|&action| {
                        site.objects
                            .iter()
                            .filter(|object| object.action == action)
                            .count()
                            != 1
                    }))
        {
            return Err("M01 revisit requires the chapter, Otto and his lamp".into());
        }
        Ok(site)
    }

    pub(super) fn climate_for(&self, revisiting: bool) -> Option<environment::MissionClimate> {
        if revisiting {
            self.revisit.map(|visit| visit.climate)
        } else {
            self.climate
        }
    }

    pub(crate) fn has_chapter(&self) -> bool {
        self.chapter.is_some()
    }

    // The playtest HQ has one entrance. Avoid a map-wide search across
    // a sealed doorway, including when a follower is on the other side.
    pub(super) fn separated(&self, a: Vec3, b: Vec3) -> bool {
        let indoors = |p: Vec3| (p - self.centre).xz().abs().cmplt(self.size * 0.5).all();
        self.door_closed && indoors(a) != indoors(b)
    }

    pub(super) fn door_bounds(&self) -> (Vec3, Vec3) {
        (
            self.centre + Vec3::new(self.size.x * 0.5, DOOR_HEIGHT * 0.5, 0.),
            Vec3::new(0.07, DOOR_HEIGHT, self.door_width),
        )
    }

    fn geometry(&self, closed: bool) -> impl Iterator<Item = [Vec3; 3]> {
        self.triangles
            .iter()
            .chain(self.door_faces.iter().take(if closed { 12 } else { 0 }))
            .copied()
    }

    fn foreground(&self, eye: Vec3, target: Vec3, roof_open: bool) -> [Option<Facade>; 2] {
        let half = self.size * 0.5;
        if !roof_open
            || (target - self.centre)
                .xz()
                .abs()
                .cmpgt(half + Vec2::splat(1.))
                .any()
        {
            return [None; 2];
        }
        let offset = (eye - self.centre).xz();
        [
            (offset.x.abs() > half.x - WALL_DEPTH * 0.5).then_some(if offset.x > 0. {
                Facade::East
            } else {
                Facade::West
            }),
            (offset.y.abs() > half.y - WALL_DEPTH * 0.5).then_some(if offset.y > 0. {
                Facade::South
            } else {
                Facade::North
            }),
        ]
    }

    fn visible_wall(&self, wall: Wall) -> Option<Wall> {
        if self.facing_camera.contains(&Some(wall.side(self.centre))) {
            wall.below(self.centre.y + SILL)
        } else {
            Some(wall)
        }
    }

    pub(super) fn visible_door(&self) -> (Vec3, Vec3) {
        let (centre, size) = self.door_bounds();
        if self.facing_camera.contains(&Some(Facade::East)) {
            (centre.with_y(self.centre.y + SILL * 0.5), size.with_y(SILL))
        } else {
            (centre, size)
        }
    }

    pub(super) fn occluded(&self, ray: Ray3d, distance: f32, roof_visible: bool) -> bool {
        if self.facing_camera != [None; 2] && !roof_visible {
            // The camera sees the lowered panels. Movement, shelter and route
            // tests still use the full walls and physical state of the door.
            return self
                .walls
                .iter()
                .filter_map(|&wall| self.visible_wall(wall))
                .flat_map(|wall| interaction::box_triangles(wall.centre, wall.size))
                .chain(self.objects.iter().flat_map(|o| o.triangles))
                .chain(
                    self.door_closed
                        .then(|| {
                            let (centre, size) = self.visible_door();
                            interaction::box_triangles(centre, size)
                        })
                        .into_iter()
                        .flatten(),
                )
                .any(|triangle| {
                    crate::pickup::ray_triangle(ray.origin, ray.direction.as_vec3(), triangle)
                        .is_some_and(|hit| hit + 0.01 < distance)
                });
        }
        self.geometry(self.door_closed)
            .chain(
                roof_visible
                    .then(|| self.roof_triangles())
                    .into_iter()
                    .flatten(),
            )
            .any(|triangle| {
                crate::pickup::ray_triangle(ray.origin, ray.direction.as_vec3(), triangle)
                    .is_some_and(|hit| hit + 0.01 < distance)
            })
    }

    pub fn report(&self) -> serde_json::Value {
        serde_json::json!({
            "arrival_east_north_metres": self.arrival.to_array(),
            "road_east_north_metres": self.road.iter().map(|p| p.to_array()).collect::<Vec<_>>(),
            "water_height_metres": self.water,
            "objects": self.objects.iter().map(|o| serde_json::json!({
                "id": o.id, "approach_metres": o.approach.to_array(),
                "document_id": o.action.document_id(),
            })).collect::<Vec<_>>(),
            "headquarters": {
                "centre_metres": self.centre.to_array(),
                "size_metres": self.size.to_array(),
                "door_east_metres": self.centre.x + self.size.x / 2.,
                "door_width_metres": self.door_width,
            }
        })
    }

    pub(crate) fn free(&self, point: Vec3, height: f32) -> bool {
        self.free_with_door(point, height, self.door_closed)
    }

    pub(super) fn free_with_door(&self, point: Vec3, height: f32, closed: bool) -> bool {
        point.y > self.water
            && self
                .landscape
                .as_ref()
                .is_none_or(|world| !world.blocked(point, point))
            && !obstacles::occupied(point, height, self.geometry(closed))
    }

    pub(crate) fn blocks_step(
        &self,
        from: Vec3,
        to: Vec3,
        height: f32,
        grid: &TerrainGrid,
    ) -> bool {
        self.landscape
            .as_ref()
            .is_some_and(|world| world.blocked(from, to))
            || obstacles::sweep(from, to, height, self.geometry(self.door_closed)).is_some()
            || self.last_dry(from, to, grid).is_some()
    }

    pub fn guard(&self, actor: &mut player::Player, previous: Vec3, grid: &TerrainGrid) {
        if previous == actor.position {
            return;
        }
        obstacles::guard(actor, previous, grid, self.geometry(self.door_closed));
        let stopped = if self
            .landscape
            .as_ref()
            .is_some_and(|world| world.blocked(previous, actor.position))
        {
            Some(previous)
        } else {
            self.last_dry(previous, actor.position, grid)
        };
        if let Some(dry) = stopped {
            actor.position = dry;
            actor.destination = None;
            actor.route.clear();
            actor.playback.select(&actor.clips, actor.idle_clip());
        }
    }

    fn last_dry(&self, from: Vec3, to: Vec3, grid: &TerrainGrid) -> Option<Vec3> {
        let steps = (from.xz().distance(to.xz()) / 0.24).ceil() as usize;
        let mut dry = from;
        for i in 1..=steps {
            let point = from.lerp(to, i as f32 / steps as f32);
            let Some(height) = player::surface(grid, point) else {
                break;
            };
            if height <= self.water {
                return Some(dry);
            }
            dry = point.with_y(height);
        }
        None
    }

    pub fn has_landscape(&self) -> bool {
        self.landscape.is_some()
    }

    pub fn shelter_triangles(&self) -> Vec<[Vec3; 3]> {
        let mut triangles = self.roof_triangles().to_vec();
        if let Some(world) = &self.landscape {
            world.add_roofs(&mut triangles);
        }
        triangles
    }

    pub fn roof_triangles(&self) -> [[Vec3; 3]; 6] {
        let x = self.size.x / 2. + 0.38;
        let z = self.size.y / 2. + 0.38;
        let y = self.wall_height + 0.05;
        let a = self.centre + Vec3::new(-x, y, -z);
        let b = self.centre + Vec3::new(x, y, -z);
        let c = self.centre + Vec3::new(x, y, z);
        let d = self.centre + Vec3::new(-x, y, z);
        let e = self.centre + Vec3::new(-x, y + 1.55, 0.);
        let f = self.centre + Vec3::new(x, y + 1.55, 0.);
        [
            [a, e, f],
            [a, f, b],
            [e, d, c],
            [e, c, f],
            [a, d, e],
            [b, f, c],
        ]
    }

    fn road_mesh(&self, grid: &TerrainGrid) -> Mesh {
        let mut points = Vec::new();
        let mut indices = Vec::new();
        for (segment, pair) in self.road.windows(2).enumerate() {
            let steps = (pair[0].distance(pair[1]) / 0.6).ceil() as usize;
            let across = |i: usize| {
                let before = self.road[i.saturating_sub(1)];
                let after = self.road[(i + 1).min(self.road.len() - 1)];
                (after - before).perp().normalize_or_zero()
            };
            for i in 0..steps {
                let t = i as f32 / steps as f32;
                let p = pair[0].lerp(pair[1], t);
                let normal = across(segment).lerp(across(segment + 1), t);
                append_road_row(grid, &mut points, p, normal * self.road_width / 2.);
            }
        }
        let end = self.road.len() - 1;
        let normal = (self.road[end] - self.road[end - 1]).perp().normalize();
        append_road_row(
            grid,
            &mut points,
            self.road[end],
            normal * self.road_width / 2.,
        );
        for row in 0..points.len() / 5 - 1 {
            for col in 0..4 {
                let i = (row * 5 + col) as u32;
                indices.extend([i, i + 6, i + 1, i, i + 5, i + 6]);
            }
        }
        make_mesh(points, indices)
    }
}

fn append_road_row(grid: &TerrainGrid, points: &mut Vec<[f32; 3]>, centre: Vec2, across: Vec2) {
    for column in -2..=2 {
        let sample = centre + across * (column as f32 * 0.5);
        let pos = ground(grid, sample).expect("validated road stays inside the playable area");
        points.push((pos + Vec3::Y * 0.085).to_array());
    }
}

fn make_mesh(points: Vec<[f32; 3]>, indices: Vec<u32>) -> Mesh {
    let normals = crate::normals::reconstructed_normals(&points, &indices);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(indices))
}

#[derive(Component)]
pub(super) struct Roof;

// The tactical cut only changes the player's view. The six triangles
// covering the room remain in the sun's existing cascade pass.
const HQ_SHADOW_LAYER: usize = 8;

fn keep_roof_shadow(
    commands: &mut Commands,
    sun: Entity,
    visible: Entity,
    mesh: Mesh3d,
    material: MeshMaterial3d<StandardMaterial>,
) {
    commands
        .entity(sun)
        .insert(RenderLayers::default().with(HQ_SHADOW_LAYER));
    commands
        .entity(visible)
        .insert(bevy::light::NotShadowCaster);
    // Keep this independent of the hidden roof hierarchy. Both paths
    // share the same mesh, so hiding the roof never reveals a gap.
    commands.spawn((
        Name::new("HQ roof shadow"),
        RenderLayers::layer(HQ_SHADOW_LAYER),
        mesh,
        material,
    ));
}

#[derive(Component)]
pub(super) struct HeadquartersLights;

const HEADQUARTERS_LIGHT_INTENSITY: f32 = 18_000.;

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn(
    mut commands: Commands,
    site: Res<Blockout>,
    squad: Res<super::Squad>,
    sun: Single<Entity, With<crate::vehicle::weather::MissionSun>>,
    preview: Res<Preview>,
    finishes: Option<Res<super::Finishes>>,
    lakes: Option<ResMut<Assets<super::landscape::water::Water>>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let grid = preview
        .grid
        .as_ref()
        .expect("terrain startup precedes blockout");
    if site.has_landscape() {
        let mut lakes = lakes.expect("bundled M01 reservoir material");
        let (sheet, gravel) = super::landscape::water::sheet(grid, site.water);
        let bank = &finishes.as_ref().expect("bundled M01 finishes").gravel;
        let shingle = materials
            .get(bank)
            .expect("M01 gravel")
            .base_color_texture
            .as_ref()
            .expect("M01 gravel albedo")
            .clone();
        commands.spawn((
            Name::new("Reservoir high-water mark"),
            Mesh3d(meshes.add(gravel.textured(super::landscape::finishes::Finish::Track))),
            MeshMaterial3d(bank.clone()),
            environment::ExposedSurface::Draining,
        ));
        commands.spawn((
            Name::new("M01 reservoir"),
            Mesh3d(meshes.add(sheet)),
            MeshMaterial3d(lakes.add(super::landscape::water::material(&mut images, shingle))),
        ));
    } else {
        let [x, z] = grid.extent().map(|n| n * WORLD_SCALE);
        commands.spawn((
            Name::new("M01 reservoir"),
            Mesh3d(meshes.add(Plane3d::default().mesh().size(x, z))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.052, 0.18, 0.22),
                perceptual_roughness: 0.32,
                reflectance: 0.26,
                ..default()
            })),
            Transform::from_xyz(x / 2., site.water, -z / 2.),
        ));
    }
    let mut material = |color| {
        materials.add(StandardMaterial {
            base_color: color,
            perceptual_roughness: 0.91,
            cull_mode: None,
            ..default()
        })
    };
    if !site.has_landscape() {
        commands.spawn((
            Name::new("Waldbrück approach"),
            environment::ExposedSurface::Puddles,
            Mesh3d(meshes.add(site.road_mesh(grid))),
            MeshMaterial3d(material(Color::srgb(0.29, 0.26, 0.208))),
        ));
    }
    let plaster = finishes.as_ref().map_or_else(
        || material(Color::srgb(0.71, 0.63, 0.47)),
        |f| f.plaster.clone(),
    );
    for wall in &site.walls {
        let mesh = if finishes.is_some() {
            let mut batch = super::landscape::Batch::default();
            batch.solid(Vec3::ZERO, wall.size, super::landscape::rgb(0xb8ab8f));
            batch.textured(super::landscape::finishes::Finish::Lime)
        } else {
            Mesh::from(Cuboid::from_size(wall.size))
        };
        commands.spawn((
            Name::new("Headquarters wall"),
            wall.side(site.centre),
            *wall,
            environment::ExposedSurface::Draining,
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(plaster.clone()),
            Transform::from_translation(wall.centre),
        ));
    }
    let floor = material(Color::srgb(0.33, 0.21, 0.13));
    commands.spawn((
        Name::new("Headquarters floor"),
        Mesh3d(meshes.add(Cuboid::new(site.size.x, 0.07, site.size.y))),
        MeshMaterial3d(floor),
        Transform::from_translation(site.centre - Vec3::Y * 0.024),
    ));
    let roof = site
        .roof_triangles()
        .iter()
        .flatten()
        .map(|p| p.to_array())
        .collect::<Vec<_>>();
    let indices = (0..roof.len() as u32).collect();
    let cover = Mesh3d(meshes.add(make_mesh(roof, indices)));
    let tile = MeshMaterial3d(material(Color::srgb(0.41, 0.16, 0.105)));
    let visible = commands
        .spawn((
            Name::new("Headquarters roof"),
            Roof,
            environment::ExposedSurface::Draining,
            cover.clone(),
            tile.clone(),
        ))
        .id();
    if site.has_landscape() && squad.campaign.is_some() {
        keep_roof_shadow(&mut commands, *sun, visible, cover, tile);
    }
    let tint = material(Color::srgb(0.12, 0.21, 0.23));
    for x in [-3.6, 0., 3.6] {
        commands.spawn((
            Name::new("Headquarters south window"),
            Facade::South,
            Mesh3d(meshes.add(Cuboid::new(1.15, 0.92, 0.035))),
            MeshMaterial3d(tint.clone()),
            Transform::from_translation(
                site.centre + Vec3::new(x, 1.55, (site.size.y + WALL_DEPTH) / 2.),
            ),
        ));
    }
    interaction::spawn_objects(
        &mut commands,
        &site.objects,
        &mut meshes,
        &mut materials,
        squad.campaign.is_some(),
        finishes.as_deref(),
    );
    if site.has_chapter() {
        let door = site.centre + Vec3::new(site.size.x / 2. + 0.32, 2.45, 0.);
        let approach = ground(grid, site.arrival).expect("validated arrival point");
        let post = approach + Vec3::new(-2.5, 0., 2.1);
        let post = post.with_y(player::surface(grid, post).unwrap_or(approach.y));
        let path_lamp = post + Vec3::Y * 3.1;
        let metal = materials.add(StandardMaterial::from(Color::srgb(0.2, 0.21, 0.19)));
        commands.spawn((
            Name::new("Approach lamp post"),
            Mesh3d(meshes.add(Cuboid::new(0.12, 3.1, 0.12))),
            MeshMaterial3d(metal.clone()),
            Transform::from_translation(post + Vec3::Y * 1.55),
        ));
        commands.spawn((
            Name::new("Entrance lamp bracket"),
            Facade::East,
            Mesh3d(meshes.add(Cuboid::new(0.23, 0.08, 0.08))),
            MeshMaterial3d(metal),
            Transform::from_translation(door - Vec3::X * 0.13),
        ));
        let glow = StandardMaterial {
            base_color: Color::srgb(0.98, 0.73, 0.43),
            emissive: LinearRgba::rgb(14., 7., 3.),
            ..default()
        };
        let exterior = materials.add(glow.clone());
        for (name, position, intensity, range) in [
            ("Entrance lamp", door, 32_000., 12.),
            ("Approach lamp", path_lamp, 27_000., 10.),
        ] {
            commands.spawn((
                Name::new(name),
                super::landscape::OutdoorLamp(intensity),
                PointLight {
                    color: Color::srgb(1., 0.78, 0.52),
                    intensity: 0.,
                    range,
                    ..default()
                },
                Transform::from_translation(position),
            ));
            // Hide the foreground housing without switching off its light.
            let mut housing = commands.spawn((
                Mesh3d(meshes.add(Cuboid::new(0.17, 0.22, 0.17))),
                MeshMaterial3d(exterior.clone()),
                super::landscape::Glazing::Lamp,
                Transform::from_translation(position),
            ));
            if position == door {
                housing.insert(Facade::East);
            }
        }
        if squad.campaign.is_none()
            && let Some(lease) = site
                .objects
                .iter()
                .find(|object| object.action == interaction::Action::Lease)
        {
            commands.spawn((
                Name::new("Lease desk lamp"),
                PointLight {
                    color: Color::srgb(1., 0.79, 0.54),
                    intensity: 6_000.,
                    range: 4.5,
                    ..default()
                },
                Mesh3d(meshes.add(Cuboid::new(0.12, 0.09, 0.12))),
                MeshMaterial3d(materials.add(glow)),
                Transform::from_translation(
                    lease.centre + Vec3::new(0.22, lease.size.y / 2. + 0.32, 0.),
                ),
            ));
        }
        for x in [-site.size.x * 0.24, site.size.x * 0.24] {
            commands.spawn((
                Name::new("Headquarters ceiling light"),
                HeadquartersLights,
                PointLight {
                    color: Color::srgb(1., 0.82, 0.62),
                    intensity: 0.,
                    range: 6.5,
                    ..default()
                },
                Transform::from_translation(
                    site.centre + Vec3::new(x, site.wall_height - 0.27, 0.),
                ),
            ));
        }
    }
}

pub(super) fn headquarters_lights(
    squad: Res<super::Squad>,
    mut lamps: Query<&mut PointLight, With<HeadquartersLights>>,
) {
    let leased = squad
        .mission
        .documents
        .contains(&interaction::Action::Lease);
    let intensity = if leased && !squad.premises.lights_off {
        HEADQUARTERS_LIGHT_INTENSITY
    } else {
        0.
    };
    for mut lamp in &mut lamps {
        if lamp.intensity != intensity {
            lamp.intensity = intensity;
        }
    }
}

pub(super) fn interior_view(
    mut site: ResMut<Blockout>,
    orbit: Res<crate::training::Orbit>,
    roof: Single<&Visibility, With<Roof>>,
    mut parts: Query<(&Facade, Option<&Wall>, &mut Visibility, &mut Transform), Without<Roof>>,
) {
    let sides = site.foreground(
        crate::training::camera_pose(&orbit).translation,
        orbit.target,
        **roof == Visibility::Hidden,
    );
    if sides == site.facing_camera {
        return;
    }
    site.facing_camera = sides;
    for (face, wall, mut visibility, mut pose) in &mut parts {
        let hidden = if let Some(&wall) = wall {
            if let Some(visible) = site.visible_wall(wall) {
                pose.translation = visible.centre;
                pose.scale.y = visible.size.y / wall.size.y;
                false
            } else {
                true
            }
        } else {
            sides.contains(&Some(*face))
        };
        visibility.set_if_neq(if hidden {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
}

pub(super) fn cutaway(
    keys: Res<ButtonInput<KeyCode>>,
    squad: Res<super::Squad>,
    site: Res<Blockout>,
    mut manual: Local<bool>,
    mut roof: Single<&mut Visibility, With<Roof>>,
) {
    if keys.just_pressed(KeyCode::KeyR) {
        *manual = !*manual;
    }
    let inside = squad.actors().any(|actor| {
        (actor.position - site.centre)
            .xz()
            .abs()
            .cmplt(site.size / 2.)
            .all()
    });
    roof.set_if_neq(if inside || *manual {
        Visibility::Hidden
    } else {
        Visibility::Visible
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use shadow_formats::TerrainConfig;

    pub(super) fn site() -> (Blockout, TerrainGrid) {
        let mut grid = TerrainGrid {
            config: TerrainConfig {
                name: "test".into(),
                width: 500,
                height: 500,
                edge: 200.,
                height_step: 1.,
                water_index: 0,
            },
            heights: vec![700.; 500 * 500],
        };
        let layout =
            serde_json::from_str(include_str!("../../../../../assets/m01/blockout.json")).unwrap();
        let site = Blockout::prepare(layout, &mut grid).unwrap();
        (site, grid)
    }

    #[test]
    fn visible_furniture_can_be_picked_but_the_roof_and_wall_hide_it() {
        let (site, grid) = site();
        let desk = &site.objects[0];
        let overhead = Ray3d::new(desk.centre + Vec3::Y * 10., Dir3::NEG_Y);
        assert_eq!(site.pick_object(&grid, overhead, false, false), Some(0));
        assert!(site.pick_object(&grid, overhead, true, false).is_none());
        let cabinet = &site.objects[1];
        let through_wall = Ray3d::new(cabinet.centre + Vec3::X * 20., Dir3::NEG_X);
        assert!(
            site.pick_object(&grid, through_wall, false, false)
                .is_none()
        );
    }

    #[test]
    fn foreground_tracks_the_camera_and_leaves_the_far_side_intact() {
        let (mut hq, _) = site();
        let origin = hq.centre;
        for (x, z, near) in [
            (10., 0., [Some(Facade::East), None]),
            (-10., 0., [Some(Facade::West), None]),
            (0., -10., [None, Some(Facade::North)]),
            (0., 10., [None, Some(Facade::South)]),
            (10., 10., [Some(Facade::East), Some(Facade::South)]),
            (0., 0., [None, None]),
        ] {
            let eye = origin + Vec3::new(x, 3., z);
            assert_eq!(hq.foreground(eye, origin, false), [None; 2]);
            assert_eq!(hq.foreground(eye, origin + Vec3::Z * 20., true), [None; 2]);
            hq.facing_camera = hq.foreground(eye, origin, true);
            assert_eq!(hq.facing_camera, near);
            for &wall in &hq.walls {
                let face = wall.side(origin);
                if near.contains(&Some(face)) {
                    if let Some(segment) = hq.visible_wall(wall) {
                        assert!(
                            (segment.centre.y + segment.size.y * 0.5 - origin.y - SILL).abs()
                                < 1e-4
                        );
                    } else {
                        assert!(wall.centre.y > origin.y + DOOR_HEIGHT);
                    }
                } else {
                    assert_eq!(hq.visible_wall(wall).unwrap().size, wall.size);
                }
            }
        }
    }

    #[test]
    fn tactical_cut_preserves_a_sun_only_roof_outside_the_hidden_hierarchy() {
        let mut world = World::new();
        let sun = world.spawn_empty().id();
        let cover = Mesh3d::default();
        let roof = world.spawn((Roof, Visibility::Hidden, cover.clone())).id();
        keep_roof_shadow(
            &mut world.commands(),
            sun,
            roof,
            cover.clone(),
            MeshMaterial3d::default(),
        );
        world.flush();
        let (shadow, layers, mesh) = world
            .query_filtered::<(Entity, &RenderLayers, &Mesh3d), Without<Roof>>()
            .single(&world)
            .unwrap();
        assert_eq!(mesh.0, cover.0);
        assert!(world.get::<ChildOf>(shadow).is_none());
        assert!(world.get::<bevy::light::NotShadowCaster>(roof).is_some());
        let daylight = world.get::<RenderLayers>(sun).unwrap();
        assert!(daylight.intersects(&RenderLayers::default()));
        assert!(daylight.intersects(layers));
        for layer in [0, 7, 10] {
            assert!(!layers.intersects(&RenderLayers::layer(layer)));
        }
    }

    #[test]
    fn cutaway_only_changes_camera_picking_and_restores_full_occlusion() {
        let (mut hq, grid) = site();
        let centre = hq.centre;
        let cabinet = hq.objects[1].centre;
        let eye = cabinet + Vec3::X * 20.;
        let ray = Ray3d::new(eye, Dir3::NEG_X);
        assert_eq!(hq.pick_object(&grid, ray, false, false), None);
        let full = hq.geometry(true).collect::<Vec<_>>();
        hq.facing_camera = hq.foreground(eye, centre, true);
        assert_eq!(hq.pick_object(&grid, ray, false, false), Some(1));
        assert_eq!(hq.pick_object(&grid, ray, true, false), None);
        let door = hq.door_bounds().0;
        hq.door_closed = true;
        assert_eq!(hq.visible_door().1.y, SILL);
        assert!(!hq.free(door.with_y(centre.y), 1.65));
        assert!(hq.separated(door - Vec3::X, door + Vec3::X));
        assert_eq!(hq.geometry(true).collect::<Vec<_>>(), full);
        let low = Ray3d::new(door.with_y(centre.y + 0.1) + Vec3::X, Dir3::NEG_X);
        assert!(hq.occluded(low, 2., false));
        let high = Ray3d::new(door + Vec3::X, Dir3::NEG_X);
        assert!(!hq.occluded(high, 2., false));
        hq.facing_camera = [None; 2];
        assert!(hq.occluded(high, 2., false));
        assert_eq!(hq.pick_object(&grid, ray, false, false), None);
    }

    #[test]
    fn reading_waits_for_arrival_and_records_the_fact_once() {
        use super::super::{
            Squad,
            interaction::{Action, Feedback},
        };
        let (site, grid) = site();
        let mut actor = player::tests::player();
        actor.position = ground(&grid, site.arrival).unwrap();
        let mut squad = Squad::new([actor]);
        squad.use_object(0, &grid, &site);
        squad.step(&grid, Some(&site), None, 0.025);
        assert!(squad.mission.documents.is_empty());
        squad.halt(None);
        assert!(squad.members[0].interaction.is_none());

        squad.use_object(0, &grid, &site);
        for _ in 0..1_400 {
            squad.step(&grid, Some(&site), None, 0.025);
        }
        assert!(site.objects[0].can_use(squad.members[0].actor.position));
        assert!(matches!(
            squad.feedback,
            Some((0, Feedback::Read(Action::Lease)))
        ));
        squad.use_object(0, &grid, &site);
        squad.step(&grid, Some(&site), None, 0.025);
        assert_eq!(squad.mission.documents.len(), 1);
        assert!(matches!(squad.feedback, Some((0, Feedback::AlreadyRead))));
    }

    #[test]
    fn ch01_can_report_only_after_collecting_both_archive_sources_and_accepting_the_lease() {
        use super::super::{Squad, interaction::Feedback};
        let (site, grid) = site();
        let mut actor = player::tests::player();
        actor.position = ground(&grid, site.arrival).unwrap();
        let mut squad = Squad::new([actor]);
        let interact = |squad: &mut Squad, id| {
            let index = site
                .objects
                .iter()
                .position(|object| object.id == id)
                .unwrap();
            squad.use_object(index, &grid, &site);
            for _ in 0..1_400 {
                squad.step(&grid, Some(&site), None, 0.025);
                if let Some((_, feedback)) = squad.feedback {
                    return feedback;
                }
            }
            panic!("interaction did not finish: {id}");
        };

        assert!(matches!(
            interact(&mut squad, "briefing-table"),
            Feedback::MissingObjectives
        ));
        interact(&mut squad, "archive-box");
        interact(&mut squad, "inventory-cabinet");
        let progress = squad.mission.report();
        assert_eq!(progress["status"], "active");
        assert_eq!(progress["manifest_mismatch"], false);
        assert!(matches!(
            interact(&mut squad, "briefing-table"),
            Feedback::MissingObjectives
        ));
        interact(&mut squad, "lease-desk");
        assert_eq!(squad.mission.report()["manifest_mismatch"], true);
        assert!(matches!(
            interact(&mut squad, "briefing-table"),
            Feedback::Reported
        ));
        assert_eq!(squad.mission.report()["status"], "completed");
        assert!(matches!(
            interact(&mut squad, "briefing-table"),
            Feedback::AlreadyReported
        ));
        squad.reset(&mut crate::training::player_view(Vec3::ZERO));
        assert_eq!(squad.mission.report()["objectives"][0]["status"], "active");
        assert!(squad.mission.documents.is_empty());
    }

    #[test]
    fn authored_door_is_passable_and_adjacent_wall_stops_a_long_step() {
        let (site, _) = site();
        let traverse = |z| {
            obstacles::sweep(
                site.centre + Vec3::new(12., 0., z),
                site.centre + Vec3::new(0., 0., z),
                1.75,
                site.triangles.iter().copied(),
            )
        };
        assert!(traverse(0.).is_none());
        assert!(traverse(2.).is_some_and(|t| (0.4..0.55).contains(&t)));
    }

    #[test]
    fn headquarters_lights_follow_lease_acceptance_and_restart() {
        use super::super::{Squad, interaction::Action};
        let mut app = App::new();
        app.insert_resource(Squad::new([player::tests::player()]))
            .add_systems(Update, headquarters_lights);
        let light = app
            .world_mut()
            .spawn((HeadquartersLights, PointLight::default()))
            .id();
        let intensity = |app: &App| app.world().get::<PointLight>(light).unwrap().intensity;
        app.update();
        assert_eq!(intensity(&app), 0.);
        app.world_mut()
            .resource_mut::<Squad>()
            .mission
            .use_action(Action::Lease, None);
        app.update();
        assert_eq!(intensity(&app), HEADQUARTERS_LIGHT_INTENSITY);
        app.world_mut()
            .resource_mut::<Squad>()
            .reset(&mut crate::training::player_view(Vec3::ZERO));
        app.update();
        assert_eq!(intensity(&app), 0.);
    }

    #[test]
    fn a_revisit_needs_its_chapter_actors_and_a_valid_climate() {
        use super::super::BUNDLED_LAYOUT;
        let (_, mut grid) = site();
        for remove in ["otto", "otto-lamp"] {
            let mut layout: Layout = serde_json::from_str(BUNDLED_LAYOUT).unwrap();
            layout.objects.retain(|object| object.id != remove);
            assert!(Blockout::prepare(layout, &mut grid).is_err());
        }
        let mut layout: Layout = serde_json::from_str(BUNDLED_LAYOUT).unwrap();
        layout.revisit.as_mut().unwrap().climate.start_hour = 24.;
        assert!(Blockout::prepare(layout, &mut grid).is_err());
        let mut layout: Layout = serde_json::from_str(BUNDLED_LAYOUT).unwrap();
        layout.revisit = None;
        layout.objects.truncate(5);
        assert!(Blockout::prepare(layout, &mut grid).is_ok());
    }

    #[test]
    fn shore_stops_a_step_before_the_sunken_surface() {
        let (site, mut grid) = site();
        for row in grid.heights.as_chunks_mut::<500>().0.iter_mut().skip(11) {
            row.fill(200.);
        }
        let from = Vec3::new(20., 7., -19.);
        let to = Vec3::new(20., 2., -24.);
        let dry = site.last_dry(from, to, &grid).unwrap();
        assert!(dry.z > -22.);
        assert!(player::surface(&grid, dry).unwrap() > site.water);
    }
}
