//! Contextual use of authored, stationary objects in the M01 playtest.
use super::Blockout;
use crate::{pickup::ray_triangle, player};
use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use shadow_formats::TerrainGrid;

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
pub(super) enum Action {
    #[serde(rename = "CH01.item.01")]
    Lease,
    #[serde(rename = "CH01.item.03")]
    Inventory,
    #[serde(rename = "CH01.item.04")]
    Manifest,
    #[serde(rename = "CH01.main.04")]
    Report,
    #[serde(rename = "cover")]
    Cover,
    #[serde(rename = "otto")]
    Otto,
    #[serde(rename = "CH01.side.01")]
    RepairLamp,
}

impl Action {
    pub(super) fn document_id(self) -> Option<&'static str> {
        match self {
            Self::Lease => Some("CH01.item.01"),
            Self::Inventory => Some("CH01.item.03"),
            Self::Manifest => Some("CH01.item.04"),
            Self::Cover | Self::Report | Self::Otto | Self::RepairLamp => None,
        }
    }

    pub(super) fn hint(self, russian: bool) -> &'static str {
        match (self, russian) {
            (Self::Lease, true) => "ЛКМ — прочитать договор аренды",
            (Self::Inventory, true) => "ЛКМ — прочитать опись имущества",
            (Self::Manifest, true) => "ЛКМ — прочитать архивную накладную",
            (Self::Report, true) => "ЛКМ — доложить команде",
            (Self::Cover, true) => "ЛКМ — занять укрытие",
            (Self::Otto, true) => "ЛКМ — поговорить с Отто",
            (Self::RepairLamp, true) => "ЛКМ — осмотреть лампу",
            (Self::Lease, false) => "Click to read the lease",
            (Self::Inventory, false) => "Click to read the inventory list",
            (Self::Manifest, false) => "Click to read the archive manifest",
            (Self::Report, false) => "Click to report to the team",
            (Self::Cover, false) => "Click to take cover",
            (Self::Otto, false) => "Click to speak to Otto",
            (Self::RepairLamp, false) => "Click to inspect the lamp",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Feedback {
    Read(Action),
    AlreadyRead,
    MissingObjectives,
    Reported,
    AlreadyReported,
    ReportRejected,
    InCover,
    OttoQuestion,
    OttoDeclined,
    OttoLater,
    OttoRequest,
    OttoAway,
    OttoSheltering,
    OttoThanks,
    OttoShelter,
    OttoGreeting,
    LampFixed,
    LampAlreadyFixed,
    LampDark,
    AskOtto,
    DoorClosed,
    Unreachable,
}

impl Feedback {
    pub(super) fn text(self, russian: bool) -> &'static str {
        match (self, russian) {
            (Self::Read(Action::Lease), true) => "Договор: помещение предоставлено под штаб.",
            (Self::Read(Action::Inventory), true) => {
                "В описи перечислено имущество базы и указана дата передачи архива."
            }
            (Self::Read(Action::Manifest), true) => "В накладной указана дата передачи архива.",
            (Self::Read(Action::Lease), false) => {
                "Lease: the premises are available for headquarters."
            }
            (Self::Read(Action::Inventory), false) => {
                "The inventory lists the property and gives the archive transfer date."
            }
            (Self::Read(Action::Manifest), false) => {
                "The manifest gives the archive transfer date."
            }
            (Self::AlreadyRead, true) => "Документ уже прочитан.",
            (Self::AlreadyRead, false) => "Document already read.",
            (Self::MissingObjectives, true) => "Сначала выполните задачи из журнала.",
            (Self::MissingObjectives, false) => {
                "Finish the objectives in the journal before reporting."
            }
            (Self::Reported, true) => "Доклад принят. Следующая зацепка — архивариус.",
            (Self::Reported, false) => "Report accepted. The next lead is the archivist.",
            (Self::ReportRejected, true) => "Не удалось записать доклад в кампанию.",
            (Self::ReportRejected, false) => "The campaign could not record this report.",
            (Self::AlreadyReported, true) => "Команда уже получила доклад.",
            (Self::AlreadyReported, false) => "The team already received the report.",
            (Self::InCover, true) => "Боец укрылся за ящиком.",
            (Self::InCover, false) => "The soldier took cover behind the crate.",
            (Self::OttoAway, ru) => super::district::notice(ru),
            (Self::OttoSheltering, true) => {
                "Отто укрылся от непогоды. Загляните, когда прояснится."
            }
            (Self::OttoSheltering, false) => {
                "Otto has taken shelter. Try again when the weather clears."
            }
            (Self::OttoQuestion, true) => "Отто ждёт ответа.",
            (Self::OttoQuestion, false) => "Otto is waiting for a reply.",
            (Self::OttoDeclined, true) => "Вы отказались от ремонта лампы.",
            (Self::OttoDeclined, false) => "You declined to repair the lamp.",
            (Self::OttoLater, true) => "Можно вернуться к разговору позже.",
            (Self::OttoLater, false) => "You can speak to Otto later.",
            (Self::OttoRequest, true) => "Отто просит починить лампу у дороги.",
            (Self::OttoRequest, false) => "Otto asks you to fix the roadside lamp.",
            (Self::OttoThanks, true) => "Отто благодарит за помощь с лампой.",
            (Self::OttoThanks, false) => "Otto thanks you for fixing his lamp.",
            (Self::OttoShelter, true) => {
                "Отто помнит вашу помощь и предлагает обсохнуть в подсобке."
            }
            (Self::OttoShelter, false) => "Otto remembers your help and offers a dry room.",
            (Self::OttoGreeting, true) => "Отто здоровается с отрядом.",
            (Self::OttoGreeting, false) => "Otto greets the squad.",
            (Self::LampFixed, true) => "Лампа Отто снова горит.",
            (Self::LampFixed, false) => "Otto's lamp is working again.",
            (Self::LampAlreadyFixed, true) => "Лампа уже работает.",
            (Self::LampAlreadyFixed, false) => "The lamp is already working.",
            (Self::LampDark, true) => "Лампа по-прежнему не горит.",
            (Self::LampDark, false) => "The lamp is still out.",
            (Self::AskOtto, true) => "Сначала поговорите с Отто.",
            (Self::AskOtto, false) => "Speak to Otto first.",
            (Self::Read(_), true) => "Действие выполнено.",
            (Self::Read(_), false) => "Action complete.",
            (Self::DoorClosed, true) => "Дверь штаба закрыта. Подойдите к входу и нажмите E.",
            (Self::DoorClosed, false) => "HQ door closed. Move to the entrance and press E.",
            (Self::Unreachable, true) => "Нет подхода к объекту.",
            (Self::Unreachable, false) => "No path to the object.",
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct ObjectData {
    pub id: String,
    pub position: [f32; 2],
    pub size: [f32; 3],
    pub approach: [f32; 2],
    pub action: Action,
}

pub(super) struct Object {
    pub id: String,
    pub centre: Vec3,
    pub size: Vec3,
    pub approach: Vec3,
    pub action: Action,
    pub triangles: [[Vec3; 3]; 12],
}

const MARKER_THICKNESS: f32 = 0.04;

impl Object {
    fn lamp_marker(&self) -> (Vec3, f32) {
        let centre = self.centre - Vec3::Y * (self.size.y * 0.38);
        (centre, self.size.x.max(self.size.z) * 0.75)
    }

    fn marker_hit(&self, ray: Ray3d) -> Option<f32> {
        if self.action != Action::RepairLamp || ray.direction.y >= -0.001 {
            return None;
        }
        let (centre, radius) = self.lamp_marker();
        let distance = (centre.y - ray.origin.y) / ray.direction.y;
        (distance > 0.
            && ray.get_point(distance).xz().distance(centre.xz()) <= radius + MARKER_THICKNESS)
            .then_some(distance)
    }

    pub(super) fn can_use(&self, position: Vec3) -> bool {
        position.xz().distance_squared(self.approach.xz()) <= 0.3 * 0.3
            && (position.y - self.approach.y).abs() <= 0.4
    }
}

pub(super) fn box_triangles(centre: Vec3, size: Vec3) -> [[Vec3; 3]; 12] {
    let min = centre - size / 2.;
    let max = centre + size / 2.;
    let mut points = [
        min,
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(min.x, min.y, max.z),
        min,
        Vec3::new(max.x, min.y, min.z),
        Vec3::new(max.x, min.y, max.z),
        Vec3::new(min.x, min.y, max.z),
    ];
    for point in &mut points[4..] {
        point.y = max.y;
    }
    let indices = [
        [0, 1, 5],
        [0, 5, 4],
        [1, 2, 6],
        [1, 6, 5],
        [2, 3, 7],
        [2, 7, 6],
        [3, 0, 4],
        [3, 4, 7],
        [4, 5, 6],
        [4, 6, 7],
        [0, 1, 2],
        [0, 2, 3],
    ];
    indices.map(|indices| indices.map(|index| points[index]))
}

impl Blockout {
    pub(super) fn pick_object(
        &self,
        grid: &TerrainGrid,
        ray: Ray3d,
        roof_visible: bool,
        lamp_requested: bool,
    ) -> Option<usize> {
        let direction = ray.direction.as_vec3();
        let (index, distance) = self
            .objects
            .iter()
            .enumerate()
            .filter_map(|(index, object)| {
                let closest = object
                    .triangles
                    .iter()
                    .copied()
                    .filter_map(|triangle| ray_triangle(ray.origin, direction, triangle))
                    .chain(if lamp_requested {
                        object.marker_hit(ray)
                    } else {
                        None
                    })
                    .min_by(f32::total_cmp)?;
                Some((index, closest))
            })
            .min_by(|(_, a), (_, b)| a.total_cmp(b))?;
        if self.occluded(ray, distance, roof_visible) {
            return None;
        }
        // Only sample the segment to an object hit. A full terrain pick on
        // every pointer update would traverse the whole map.
        let steps = (distance.min(12_000.) / 0.5).ceil().max(1.) as usize;
        for i in 1..steps {
            let point = ray.get_point(distance * i as f32 / steps as f32);
            if player::surface(grid, point).is_some_and(|height| height > point.y + 0.03) {
                return None;
            }
        }
        Some(index)
    }
}

pub(super) fn spawn_objects(
    commands: &mut Commands,
    objects: &[Object],
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    campaign: bool,
    finishes: Option<&super::Finishes>,
) {
    for object in objects {
        if object.action == Action::Cover
            && let Some(f) = finishes
        {
            super::landscape::freight::spawn(commands, object, meshes, materials, f);
            continue;
        }
        if campaign
            && matches!(
                object.action,
                Action::Inventory | Action::Lease | Action::Report | Action::Manifest
            )
        {
            continue;
        }
        let mut part = |name: String, centre, size, color| {
            commands.spawn((
                Name::new(name),
                Mesh3d(meshes.add(Cuboid::from_size(size))),
                MeshMaterial3d(materials.add(StandardMaterial {
                    base_color: color,
                    perceptual_roughness: 0.8,
                    ..default()
                })),
                Transform::from_translation(centre),
            ));
        };
        let base = match object.action {
            Action::Lease | Action::Report => Color::srgb(0.35, 0.23, 0.15),
            Action::Inventory => Color::srgb(0.26, 0.31, 0.33),
            Action::Cover | Action::Manifest => Color::srgb(0.43, 0.33, 0.21),
            Action::Otto => {
                spawn_otto(commands, object, meshes, materials, finishes);
                continue;
            }
            Action::RepairLamp => {
                spawn_lamp(commands, object, meshes, materials);
                continue;
            }
        };
        part(object.id.clone(), object.centre, object.size, base);
        let half = object.size / 2.;
        let (centre, size, color) = match object.action {
            Action::Lease | Action::Report => (
                object.centre + Vec3::new(0., half.y + 0.014, 0.),
                Vec3::new(0.34, 0.028, 0.27),
                Color::srgb(0.84, 0.78, 0.63),
            ),
            Action::Inventory => (
                object.centre + Vec3::new(half.x + 0.016, 0.02, half.z * 0.32),
                Vec3::new(0.032, 0.19, 0.044),
                Color::srgb(0.76, 0.72, 0.55),
            ),
            Action::Cover | Action::Manifest => (
                object.centre + Vec3::new(0., half.y + 0.012, 0.),
                Vec3::new(0.23, 0.024, object.size.z),
                Color::srgb(0.25, 0.22, 0.16),
            ),
            Action::Otto | Action::RepairLamp => unreachable!(),
        };
        part(format!("{} detail", object.id), centre, size, color);
    }
}

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Roadside {
    Innkeeper,
    Notice,
}

pub(super) fn roadside(squad: Res<super::Squad>, mut parts: Query<(&Roadside, &mut Visibility)>) {
    let active = if squad
        .campaign
        .as_ref()
        .is_none_or(|c| c.district.activity == super::district::Activity::Roadside)
    {
        Roadside::Innkeeper
    } else {
        Roadside::Notice
    };
    for (part, mut visibility) in &mut parts {
        visibility.set_if_neq(if *part == active {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

// A local stand-in for the innkeeper. Keep the model and its picking box
// aligned even when the approach is moved to another side of the path.
fn spawn_otto(
    commands: &mut Commands,
    object: &Object,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: Option<&super::Finishes>,
) {
    let foot = object.centre - Vec3::Y * object.size.y / 2.;
    let facing = (object.approach - foot).with_y(0.).normalize();
    let turn = Quat::from_rotation_y(facing.x.atan2(facing.z));
    let cloth = materials.add(Color::srgb(0.19, 0.22, 0.21));
    let coat = materials.add(Color::srgb(0.51, 0.34, 0.15));
    let leather = materials.add(Color::srgb(0.15, 0.10, 0.07));
    let skin = materials.add(Color::srgb(0.72, 0.53, 0.39));
    // Both representations share the same footprint, approach and picking box.
    let board = commands
        .spawn((
            Name::new("Roadside notice"),
            Roadside::Notice,
            Visibility::Hidden,
            Transform::from_translation(foot).with_rotation(turn),
        ))
        .id();
    if let Some(f) = finishes {
        super::landscape::freight::notice(commands, board, meshes, materials, f);
    } else {
        let paper = materials.add(Color::srgb(0.96, 0.9, 0.74));
        let cube = meshes.add(Cuboid::new(1., 1., 1.));
        for (position, size, material) in [
            ([0., 0.77, -0.06], [0.1, 1.54, 0.1], &leather),
            ([0., 1.32, 0.03], [0.54, 0.62, 0.08], &coat),
            ([0., 1.66, 0.02], [0.62, 0.06, 0.24], &leather),
            ([0., 1.32, 0.077], [0.35, 0.46, 0.012], &paper),
            ([0., 1.515, 0.09], [0.025, 0.025, 0.015], &leather),
            ([0., 1.41, 0.086], [0.21, 0.02, 0.006], &cloth),
            ([0., 1.34, 0.086], [0.25, 0.012, 0.006], &cloth),
            ([0., 1.28, 0.086], [0.25, 0.012, 0.006], &cloth),
            ([-0.05, 1.22, 0.086], [0.15, 0.012, 0.006], &cloth),
        ] {
            commands.spawn((
                ChildOf(board),
                Mesh3d(cube.clone()),
                MeshMaterial3d(material.clone()),
                Transform::from_translation(position.into()).with_scale(size.into()),
            ));
        }
    }
    let otto = commands
        .spawn((
            Roadside::Innkeeper,
            Transform::default(),
            Visibility::Inherited,
        ))
        .id();
    let rounded = meshes.add(Sphere::new(0.5).mesh().uv(12, 8));
    let limb = meshes.add(Capsule3d::new(0.5, 1.).mesh().latitudes(8).longitudes(12));
    let mut part =
        |mesh: &Handle<Mesh>, material: &Handle<StandardMaterial>, x, y, z, size: Vec3| {
            commands.spawn((
                Name::new("Otto"),
                ChildOf(otto),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                Transform {
                    translation: foot + turn * (Vec3::new(x, y, z) * object.size),
                    rotation: turn,
                    scale: size * object.size,
                },
            ));
        };
    for side in [-1., 1.] {
        part(
            &limb,
            &cloth,
            side * 0.14,
            0.27,
            0.,
            Vec3::new(0.25, 0.24, 0.32),
        );
        part(
            &rounded,
            &leather,
            side * 0.14,
            0.045,
            0.07,
            Vec3::new(0.26, 0.09, 0.5),
        );
        part(
            &limb,
            &coat,
            side * 0.36,
            0.63,
            0.,
            Vec3::new(0.22, 0.17, 0.25),
        );
        part(
            &rounded,
            &skin,
            side * 0.36,
            0.46,
            0.03,
            Vec3::new(0.17, 0.09, 0.2),
        );
    }
    part(&limb, &coat, 0., 0.61, 0., Vec3::new(0.68, 0.23, 0.55));
    part(
        &rounded,
        &skin,
        0.,
        0.89,
        0.015,
        Vec3::new(0.36, 0.17, 0.41),
    );
    part(
        &rounded,
        &cloth,
        0.,
        0.965,
        0.05,
        Vec3::new(0.44, 0.07, 0.56),
    );

    let hand = foot + turn * (Vec3::new(0.36, 0.46, 0.03) * object.size);
    let lantern = hand + turn * Vec3::new(0.03, -0.15, 0.06);
    commands.spawn((
        Name::new("Otto's hand lantern"),
        ChildOf(otto),
        Mesh3d(meshes.add(Cylinder::new(0.068, 0.16))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(0.95, 0.72, 0.35),
            emissive: LinearRgba::rgb(9., 4.5, 1.8),
            ..default()
        })),
        PointLight {
            color: Color::srgb(1., 0.81, 0.56),
            intensity: 3_200.,
            range: 5.,
            ..default()
        },
        Transform::from_translation(lantern),
    ));
    for dy in [-0.09, 0.09] {
        commands.spawn((
            Name::new("Lantern rim"),
            ChildOf(otto),
            Mesh3d(meshes.add(Cylinder::new(0.085, 0.03))),
            MeshMaterial3d(leather.clone()),
            Transform::from_translation(lantern + Vec3::Y * dy),
        ));
    }
}

#[derive(Component)]
pub(super) struct LampMarker;

#[derive(Component)]
pub(super) struct LampLight;

fn spawn_lamp(
    commands: &mut Commands,
    object: &Object,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    let foot = object.centre - Vec3::Y * object.size.y / 2.;
    let metal = materials.add(Color::srgb(0.17, 0.20, 0.16));
    let level = |y| Transform::from_translation(foot + Vec3::Y * (y * object.size.y));
    for (height, width, thickness) in [
        (0.06, 1., 0.12),
        (0.42, 0.23, 0.6),
        (0.72, 0.65, 0.06),
        (0.97, 0.8, 0.06),
    ] {
        commands.spawn((
            Name::new("Otto's path lamp"),
            Mesh3d(meshes.add(Cuboid::from_size(
                object.size * Vec3::new(width, thickness, width),
            ))),
            MeshMaterial3d(metal.clone()),
            level(height),
        ));
    }
    let (centre, radius) = object.lamp_marker();
    commands.spawn((
        Name::new("Requested repair"),
        LampMarker,
        Mesh3d(meshes.add(Torus::new(radius, radius + MARKER_THICKNESS))),
        MeshMaterial3d(materials.add(StandardMaterial {
            base_color: Color::srgb(1., 0.72, 0.32),
            unlit: true,
            ..default()
        })),
        Transform::from_translation(centre),
        Visibility::Hidden,
    ));
    commands.spawn((
        Name::new("Otto's lamp glass"),
        LampLight,
        PointLight {
            color: Color::srgb(1., 0.75, 0.44),
            intensity: 0.,
            range: 7.,
            ..default()
        },
        Mesh3d(meshes.add(Cuboid::from_size(object.size * Vec3::new(0.48, 0.19, 0.48)))),
        MeshMaterial3d(materials.add(Color::srgb(0.55, 0.49, 0.4))),
        level(0.845),
    ));
}

pub(super) fn lamp_light(
    squad: Res<super::Squad>,
    mut lamps: Query<(&mut PointLight, &MeshMaterial3d<StandardMaterial>), With<LampLight>>,
    mut markers: Query<&mut Visibility, With<LampMarker>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for mut marker in &mut markers {
        marker.set_if_neq(if squad.mission.lamp_requested() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        });
    }
    let repaired = squad.mission.otto_lamp_repaired();
    for (mut light, glass) in &mut lamps {
        if (light.intensity > 0.) != repaired {
            light.intensity = if repaired { 15_000. } else { 0. };
            if let Some(mut material) = materials.get_mut(&glass.0) {
                material.emissive = if repaired {
                    LinearRgba::rgb(14., 7., 3.)
                } else {
                    LinearRgba::BLACK
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{BUNDLED_LAYOUT, BUNDLED_TERRAIN, Squad, decode};
    use super::*;

    #[test]
    fn clicking_the_ring_only_selects_the_lamp_while_the_marker_is_visible() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let index = site
            .objects
            .iter()
            .position(|o| o.action == Action::RepairLamp)
            .unwrap();
        let (centre, radius) = site.objects[index].lamp_marker();
        let ray = Ray3d::new(
            centre + Vec3::Y * 5. + Vec3::X * (radius + MARKER_THICKNESS * 0.5),
            Dir3::NEG_Y,
        );
        assert_eq!(site.pick_object(&grid, ray, true, false), None);
        assert_eq!(site.pick_object(&grid, ray, true, true), Some(index));
    }

    #[test]
    fn notice_replaces_only_the_campaign_contact_when_unavailable() {
        use super::super::{campaign::Session, district::Activity};
        let mut app = App::new();
        app.insert_resource(Squad::new([
            player::tests::player(),
            player::tests::player(),
        ]))
        .add_systems(Update, roadside);
        for part in [Roadside::Innkeeper, Roadside::Notice] {
            app.world_mut().spawn((part, Visibility::Hidden));
        }
        let visible = |app: &mut App, expected| {
            app.update();
            let world = app.world_mut();
            let seen = world
                .query::<(&Roadside, &Visibility)>()
                .iter(world)
                .filter(|(_, v)| **v != Visibility::Hidden)
                .map(|(p, _)| *p)
                .collect::<Vec<_>>();
            assert_eq!(seen, [expected]);
        };
        visible(&mut app, Roadside::Innkeeper);
        app.world_mut().resource_mut::<Squad>().campaign = Some(Session::new(2).unwrap());
        for activity in [
            Activity::Home,
            Activity::Sheltering,
            Activity::IndoorWork,
            Activity::Roadside,
        ] {
            app.world_mut()
                .resource_mut::<Squad>()
                .campaign
                .as_mut()
                .unwrap()
                .district
                .activity = activity;
            visible(
                &mut app,
                if activity == Activity::Roadside {
                    Roadside::Innkeeper
                } else {
                    Roadside::Notice
                },
            );
        }
    }

    #[test]
    fn lamp_and_marker_follow_the_saved_repair_state() {
        let (mut grid, _) = decode(BUNDLED_TERRAIN).unwrap();
        let site = Blockout::parse(BUNDLED_LAYOUT.as_bytes(), &mut grid).unwrap();
        let visit = site.revisit;
        let mut app = App::new();
        app.insert_resource(site)
            .insert_resource(Squad::new([player::tests::player()]))
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(
                Startup,
                |mut commands: Commands,
                 site: Res<Blockout>,
                 mut meshes: ResMut<Assets<Mesh>>,
                 mut materials: ResMut<Assets<StandardMaterial>>| {
                    spawn_objects(
                        &mut commands,
                        &site.objects,
                        &mut meshes,
                        &mut materials,
                        false,
                        None,
                    );
                },
            )
            .add_systems(Update, lamp_light);
        let check = |app: &mut App, lit, marked| {
            app.update();
            let world = app.world_mut();
            let (light, glass) = world.query_filtered::<(&PointLight, &MeshMaterial3d<StandardMaterial>),With<LampLight>>().single(world).unwrap();
            assert_eq!(light.intensity > 0., lit);
            let material = world
                .resource::<Assets<StandardMaterial>>()
                .get(&glass.0)
                .unwrap();
            assert_eq!(material.emissive.red > 0., lit);
            let marker = world
                .query_filtered::<&Visibility, With<LampMarker>>()
                .single(world)
                .unwrap();
            assert_eq!(*marker == Visibility::Visible, marked);
        };
        check(&mut app, false, false);
        app.world_mut()
            .resource_mut::<Squad>()
            .mission
            .use_action(Action::Otto, visit);
        check(&mut app, false, true);
        let pending = app.world().resource::<Squad>().mission.clone();
        app.world_mut()
            .resource_mut::<Squad>()
            .mission
            .use_action(Action::RepairLamp, visit);
        check(&mut app, true, false);
        app.world_mut().resource_mut::<Squad>().mission = pending;
        check(&mut app, false, true);
    }
}
