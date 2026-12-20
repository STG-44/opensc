//! Drape the lane and shoulders on the same triangles as foot placement.
use super::*;

fn clip(input: &[Vec2], normal: Vec2, limit: f32) -> Vec<Vec2> {
    let Some(mut last) = input.last().copied() else {
        return Vec::new();
    };
    let mut prev = normal.dot(last) - limit;
    let mut output = Vec::with_capacity(input.len() + 1);
    for &next in input {
        let value = normal.dot(next) - limit;
        if (prev < 0. && value > 0.) || (prev > 0. && value < 0.) {
            output.push(last.lerp(next, prev / (prev - value)));
        }
        if value >= 0. {
            output.push(next);
        }
        last = next;
        prev = value;
    }
    output
}

pub(super) fn project(
    batch: &mut Batch,
    grid: &TerrainGrid,
    corners: [Vec2; 4],
    color: Vec3,
    lift: f32,
) {
    let low = (corners.into_iter().fold(Vec2::splat(SIZE), Vec2::min) / 4.).as_uvec2();
    let high = (corners.into_iter().fold(Vec2::ZERO, Vec2::max) / 4.).as_uvec2();
    for y in low.y..=high.y {
        for x in low.x..=high.x {
            let origin = Vec2::new(x as f32, y as f32) * 4.;
            let local = corners.map(|p| p - origin);
            let row = clip(&clip(&local, Vec2::X, 0.), -Vec2::X, -4.);
            let cell = clip(&clip(&row, Vec2::Y, 0.), -Vec2::Y, -4.);
            for normal in [Vec2::new(1., -1.), Vec2::new(-1., 1.)] {
                let polygon = clip(&cell, normal, 0.);
                for i in 2..polygon.len() {
                    let points = [polygon[0], polygon[i - 1], polygon[i]];
                    if (points[1] - points[0])
                        .perp_dot(points[2] - points[0])
                        .abs()
                        < 1e-6
                    {
                        continue;
                    }
                    batch.face(
                        points.map(|p| ground(grid, origin + p) + Vec3::Y * lift),
                        color,
                    );
                }
            }
        }
    }
}

pub(super) fn build(world: &Landscape, grid: &TerrainGrid, posts: &mut Batch) -> Batch {
    let mut strip = Batch::default();
    visit(world, Some((grid, posts)), |_, corners, color, lift| {
        project(&mut strip, grid, corners, color, lift);
    });
    strip
}

// Both the player surface lookup and the draped road mesh use these
// clipped lane and shoulder outlines, including joins on curved roads.
pub(super) fn visit(
    world: &Landscape,
    mut markers: Option<(&TerrainGrid, &mut Batch)>,
    mut patch: impl FnMut(Ground, [Vec2; 4], Vec3, f32),
) {
    for (index, road) in world.roads.iter().enumerate() {
        let (color, layer) = match road.surface {
            Surface::Asphalt => (0x494b49, 0.046),
            Surface::Gravel => (0x87765d, 0.03),
            Surface::Trail => (0x826b4b, 0.015),
        };
        let lift = layer + index as f32 * 0.001;
        let half = road.surface.width() * 0.5;
        let normal = |i: usize| {
            (road.points[(i + 1).min(road.points.len() - 1)] - road.points[i.saturating_sub(1)])
                .normalize()
                .perp()
        };
        let mut prev: Option<[Vec2; 4]> = None;
        for (i, pair) in road.points.windows(2).enumerate() {
            let count = (pair[0].distance(pair[1]) / 4.).ceil() as usize;
            for j in usize::from(i > 0)..=count {
                let t = j as f32 / count as f32;
                let p = pair[0].lerp(pair[1], t);
                let side = normal(i).lerp(normal(i + 1), t).normalize_or_zero();
                let row = [-half - 0.27, -half, half, half + 0.27]
                    .map(|offset| (p + side * offset).clamp(Vec2::ZERO, Vec2::splat(SIZE)));
                if let Some(last) = prev {
                    for k in 0..3 {
                        let ground = match (k, road.surface) {
                            (1, Surface::Asphalt) => Ground::Asphalt,
                            (1, Surface::Trail) => Ground::Trail,
                            _ => Ground::Gravel,
                        };
                        patch(
                            ground,
                            [last[k], row[k], row[k + 1], last[k + 1]],
                            if k == 1 { rgb(color) } else { rgb(0x918062) },
                            lift,
                        );
                    }
                }
                if let Some((grid, posts)) = &mut markers
                    && matches!(road.surface, Surface::Asphalt)
                    && j % 8 == 3
                    && !(2050. ..2240.).contains(&p.x)
                    && world.yards.iter().all(|yard| yard.path[2].distance(p) > 5.)
                    && world.parking.iter().all(|bay| bay.centre.distance(p) > 7.)
                {
                    for location in [ground(grid, row[0]), ground(grid, row[3])] {
                        posts.solid(
                            location + Vec3::Y * 0.42,
                            Vec3::new(0.13, 0.98, 0.13),
                            rgb(0xeee8d3),
                        );
                        posts.solid(
                            location + Vec3::Y * 0.72,
                            Vec3::new(0.14, 0.21, 0.14),
                            rgb(0x312e29),
                        );
                    }
                }
                prev = Some(row);
            }
        }
    }
}
