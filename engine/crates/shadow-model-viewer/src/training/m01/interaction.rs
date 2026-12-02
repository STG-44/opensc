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
}

impl Action {
    pub(super) fn document_id(self) -> Option<&'static str> {
        match self {
            Self::Lease => Some("CH01.item.01"),
            Self::Inventory => Some("CH01.item.03"),
            Self::Manifest => Some("CH01.item.04"),
            Self::Cover | Self::Report => None,
        }
    }

    pub(super) fn hint(self, russian: bool) -> &'static str {
        match (self, russian) {
            (Self::Lease, true) => "ЛКМ — прочитать договор аренды",
            (Self::Inventory, true) => "ЛКМ — прочитать опись имущества",
            (Self::Manifest, true) => "ЛКМ — прочитать архивную накладную",
            (Self::Report, true) => "ЛКМ — доложить команде",
            (Self::Cover, true) => "ЛКМ — занять укрытие",
            (Self::Lease, false) => "Click to read the lease",
            (Self::Inventory, false) => "Click to read the inventory list",
            (Self::Manifest, false) => "Click to read the archive manifest",
            (Self::Report, false) => "Click to report to the team",
            (Self::Cover, false) => "Click to take cover",
        }
    }
}

#[derive(Clone, Copy)]
pub(super) enum Feedback {
    Read(Action),
    AlreadyRead,
    MissingObjectives,
    Reported,
    AlreadyReported,
    InCover,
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
            (Self::AlreadyReported, true) => "Команда уже получила доклад.",
            (Self::AlreadyReported, false) => "The team already received the report.",
            (Self::InCover, true) => "Боец укрылся за ящиком.",
            (Self::InCover, false) => "The soldier took cover behind the crate.",
            (Self::Read(Action::Cover | Action::Report), true) => "Действие выполнено.",
            (Self::Read(Action::Cover | Action::Report), false) => "Action complete.",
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

impl Object {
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
) {
    for object in objects {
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
        };
        part(format!("{} detail", object.id), centre, size, color);
    }
}
