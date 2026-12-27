//! Keep a lightweight continuous horizon. Build the survey mesh near the
//! camera from the same immutable samples used by orders and locomotion.
use super::*;
use std::sync::OnceLock;

#[derive(Component)]
pub(crate) struct TerrainSector {
    index: usize,
    horizon: Handle<Mesh>,
}

impl TerrainSector {
    pub(crate) fn new(index: usize, horizon: Handle<Mesh>) -> Self {
        Self { index, horizon }
    }

    fn near(&self, eye: Vec2, detailed: bool) -> bool {
        let centre = Vec2::new(
            (self.index % ACROSS) as f32 + 0.5,
            -((self.index / ACROSS) as f32 + 0.5),
        ) * SECTOR;
        let delta = ((eye - centre).abs() - Vec2::splat(SECTOR * 0.5)).max(Vec2::ZERO);
        // The extra ring prevents repeatedly rebuilding at sector boundaries.
        let radius = if detailed { 600.0_f32 } else { 510. };
        delta.length_squared() < radius * radius
    }
}

#[derive(Resource)]
pub(crate) struct TerrainTint(pub(crate) Vec<u8>);

struct Layout {
    vertices: Vec<(usize, usize)>,
    indices: Vec<u32>,
}

fn layout(detail: bool) -> &'static Layout {
    static NEAR: OnceLock<Layout> = OnceLock::new();
    static FAR: OnceLock<Layout> = OnceLock::new();
    let cache = if detail { &NEAR } else { &FAR };
    cache.get_or_init(|| {
        let mut vertices = Vec::new();
        let mut indices = Vec::new();
        let stride = if detail { 1 } else { 5 };
        let mut lookup = vec![u32::MAX; (CELLS + 1).pow(2)];
        let mut vertex = |x: usize, y: usize| {
            let i = &mut lookup[y * (CELLS + 1) + x];
            if *i == u32::MAX {
                *i = vertices.len() as u32;
                vertices.push((x, y));
            }
            *i
        };
        // Keep row-major order for the full survey.
        if detail {
            for y in 0..=CELLS {
                for x in 0..=CELLS {
                    vertex(x, y);
                }
            }
        }
        for y in (0..CELLS).step_by(stride) {
            for x in (0..CELLS).step_by(stride) {
                let right = x + stride;
                let bottom = y + stride;
                if detail || (x > 0 && y > 0 && right < CELLS && bottom < CELLS) {
                    let [a, b, c, d] = [
                        vertex(x, y),
                        vertex(right, y),
                        vertex(right, bottom),
                        vertex(x, bottom),
                    ];
                    indices.extend([a, b, c, a, c, d]);
                    continue;
                }
                // Split the outside edges at every 4 m survey sample. Both
                // mesh resolutions meet exactly even at the four corners.
                let centre = vertex(x + stride / 2, y + stride / 2);
                let mut prev = vertex(x, y);
                let mut edge = |split: bool, point: &dyn Fn(usize) -> (usize, usize)| {
                    let step = if split { 1 } else { stride };
                    for t in (step..=stride).step_by(step) {
                        let (col, row) = point(t);
                        let next = vertex(col, row);
                        indices.extend([centre, prev, next]);
                        prev = next;
                    }
                };
                edge(y == 0, &|i| (x + i, y));
                edge(right == CELLS, &|i| (right, y + i));
                edge(bottom == CELLS, &|i| (right - i, bottom));
                edge(x == 0, &|i| (x, bottom - i));
            }
        }
        Layout { vertices, indices }
    })
}

fn tile(grid: &TerrainGrid, tint: &[u8], index: usize, detail: bool) -> Mesh {
    let edge = grid.config.edge;
    let template = layout(detail);
    let count = template.vertices.len();
    let mut positions = Vec::with_capacity(count);
    let mut normals = Vec::with_capacity(count);
    let mut uv = Vec::with_capacity(count);
    let mut colors = Vec::with_capacity(count);
    for &(col, row) in &template.vertices {
        let x = index % ACROSS * CELLS + col;
        let y = index / ACROSS * CELLS + row;
        positions.push([x as f32 * edge, grid.sample(x, y), -(y as f32) * edge]);
        normals.push(ground_normal(grid, x, y).to_array());
        let p = Vec2::new(x as f32, y as f32) * edge * WORLD_SCALE;
        let offset = Vec2::new((p.y * 0.21).sin(), (p.x * 0.26).cos()) * 0.38;
        uv.push(((p + offset) / 4.7).to_array());
        let i =
            (y.min(grid.config.height - 1) * grid.config.width + x.min(grid.config.width - 1)) * 4;
        let color = Vec3::new(tint[i] as f32, tint[i + 1] as f32, tint[i + 2] as f32)
            / Vec3::new(119., 110., 79.);
        colors.push((color * color).extend(1.).to_array());
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
    .with_inserted_indices(Indices::U32(template.indices.clone()))
}

pub(in crate::training::m01) fn tiles(grid: &TerrainGrid, tint: &[u8], detail: bool) -> Vec<Mesh> {
    (0..ACROSS * ACROSS)
        .map(|index| tile(grid, tint, index, detail))
        .collect()
}

pub(in crate::training::m01) fn stream(
    camera: Single<&Transform, With<crate::training::MapCamera>>,
    preview: Res<Preview>,
    tint: Res<TerrainTint>,
    mut sectors: Query<(Entity, &TerrainSector, &mut Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut last: Local<Option<Vec2>>,
) {
    let Some(grid) = preview.grid.as_ref() else {
        return;
    };
    let eye = camera.translation.xz();
    if last.is_some_and(|p| p.distance_squared(eye) < 16.) {
        return;
    }
    *last = Some(eye);
    let fresh = bevy::tasks::ComputeTaskPool::get().scope(|pool| {
        for (entity, sector, mut mesh) in &mut sectors {
            let detailed = mesh.0 != sector.horizon;
            if sector.near(eye, detailed) == detailed {
                continue;
            }
            if detailed {
                mesh.0 = sector.horizon.clone();
            } else {
                let index = sector.index;
                let data = &tint.0;
                pool.spawn(async move { (entity, tile(grid, data, index, true)) });
            }
        }
    });
    for (entity, mesh) in fresh {
        if let Ok((_, _, mut current)) = sectors.get_mut(entity) {
            current.0 = meshes.add(mesh);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn horizon_has_every_survey_edge_and_no_inverted_or_missing_faces() {
        let far = layout(false);
        assert!(far.indices.len() * 10 < layout(true).indices.len());
        let mut twice_area = 0;
        let (faces, remainder) = far.indices.as_chunks::<3>();
        assert!(remainder.is_empty());
        for face in faces {
            let point = |i: u32| {
                let (x, y) = far.vertices[i as usize];
                IVec2::new(x as i32, y as i32)
            };
            let a = point(face[0]);
            let area = (point(face[1]) - a).perp_dot(point(face[2]) - a);
            assert!(area > 0);
            twice_area += area;
        }
        assert_eq!(twice_area, 2 * (CELLS * CELLS) as i32);
        for i in 0..=CELLS {
            for v in [(0, i), (CELLS, i), (i, 0), (i, CELLS)] {
                assert!(far.vertices.contains(&v));
            }
        }
    }
    #[test]
    fn survey_mesh_count_stays_local_and_switches_with_hysteresis() {
        let hq = Vec2::new(1764., -2380.);
        let count = |detailed| {
            (0..ACROSS * ACROSS)
                .filter(|&i| TerrainSector::new(i, default()).near(hq, detailed))
                .count()
        };
        assert_eq!(count(false), 32);
        assert_eq!(count(true), 40);
        assert_eq!(layout(false).indices.len() / 3, 432);
        assert_eq!(layout(true).indices.len() / 3, 5000);
        let sector = TerrainSector::new(0, default());
        assert!(sector.near(Vec2::new(750., -50.), true));
        assert!(!sector.near(Vec2::new(750., -50.), false));
    }
}
