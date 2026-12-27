//! Horizontal surface lookup for movement contacts. Built once per native
//! scene from the same outlines and layer heights used by the renderer.
use super::*;
use crate::training::m01::premises::RUG_SIZE;
use serde::Serialize;

#[derive(Debug, Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(in crate::training::m01) enum Ground {
    Boards,
    Rug,
    Asphalt,
    Stone,
    Gravel,
    Trail,
    Grass,
    Mud,
    Snow,
}

struct Patch {
    bounds: Rect,
    corners: [Vec2; 4],
    layer: f32,
    material: Ground,
}

impl Patch {
    fn contains(&self, p: Vec2) -> bool {
        if !self.bounds.contains(p) {
            return false;
        }
        let [a, b, c, d] = self.corners;
        let triangle = |a: Vec2, b: Vec2, c: Vec2| {
            let side = |s: Vec2, t: Vec2| (t - s).perp_dot(p - s);
            let signs = [side(a, b), side(b, c), side(c, a)];
            (signs.iter().all(|&s| s >= 0.) || signs.iter().all(|&s| s <= 0.))
                && (b - a).perp_dot(c - a).abs() > 1e-6
        };
        triangle(a, b, c) || triangle(a, c, d)
    }
}

const SIDE: usize = 64;

fn cell(point: Vec2) -> UVec2 {
    (point * (SIDE as f32 / SIZE))
        .as_uvec2()
        .min(UVec2::splat(SIDE as u32 - 1))
}

#[derive(Default)]
pub(in crate::training::m01) struct Footing {
    cells: Vec<Vec<Patch>>,
}

impl Footing {
    pub(in crate::training::m01) fn new(site: &Blockout) -> Self {
        let Some(world) = &site.landscape else {
            return Self::default();
        };
        let mut cells: Vec<Vec<Patch>> = (0..SIDE * SIDE).map(|_| vec![]).collect();
        let mut add = |material, corners: [Vec2; 4], _: Vec3, layer| {
            let bounds = Rect {
                min: corners.into_iter().fold(Vec2::splat(SIZE), Vec2::min),
                max: corners.into_iter().fold(Vec2::ZERO, Vec2::max),
            };
            let low = cell(bounds.min);
            let high = cell(bounds.max);
            for y in low.y..=high.y {
                for x in low.x..=high.x {
                    cells[y as usize * SIDE + x as usize].push(Patch {
                        bounds,
                        corners,
                        layer,
                        material,
                    });
                }
            }
        };
        let mut lay = |material, corners, color, layer, _| add(material, corners, color, layer);
        roads::visit(world, None, &mut lay);
        parking::paving(world, &mut lay);
        forecourt::paving(world, &mut lay);
        for yard in &world.yards {
            yards::surfaces(yard, &mut add);
        }
        for bucket in &mut cells {
            bucket.sort_unstable_by(|a, b| b.layer.total_cmp(&a.layer));
        }
        Self { cells }
    }

    pub(in crate::training::m01) fn at(
        &self,
        site: &Blockout,
        point: Vec3,
        wetness: f32,
        snow: f32,
    ) -> Ground {
        let local = (point - site.centre).xz().abs();
        if local.cmplt(site.size * 0.5).all() {
            return if local.cmplt(RUG_SIZE * 0.5).all() {
                Ground::Rug
            } else {
                Ground::Boards
            };
        }
        // Development mix thresholds use accumulated cover, not the preset.
        if snow >= 0.25 {
            return Ground::Snow;
        }
        let p = Vec2::new(point.x, -point.z);
        let bucket = cell(p);
        let material = self
            .cells
            .get(bucket.y as usize * SIDE + bucket.x as usize)
            .and_then(|patches| patches.iter().find(|patch| patch.contains(p)))
            .map_or(Ground::Grass, |patch| patch.material);
        match material {
            Ground::Grass | Ground::Trail if wetness >= 0.72 => Ground::Mud,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    #[test]
    fn actual_chapter_surfaces_follow_visible_layers_and_accumulated_weather() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let footing = Footing::new(&site);
        // Includes a trail crossing the asphalt, a kerb and a parking bay.
        for (east, north, expected) in [
            (1924., 2394., Ground::Asphalt),
            (2091., 2214., Ground::Stone),
            (2091., 2212., Ground::Stone),
            (2138., 2212., Ground::Asphalt),
            (2064., 2262., Ground::Gravel),
            (1728., 2369., Ground::Trail),
            (2138., 2216., Ground::Stone),
            (300., 300., Ground::Grass),
        ] {
            let p = Vec3::new(east, 0., -north);
            assert_eq!(footing.at(&site, p, 0., 0.), expected, "{p:?}");
            assert_eq!(footing.at(&site, p, 1., 0.25), Ground::Snow);
            let wet = match expected {
                Ground::Grass | Ground::Trail => Ground::Mud,
                _ => expected,
            };
            assert_eq!(footing.at(&site, p, 0.72, 0.), wet);
        }
        let bay = site.landscape.as_ref().unwrap().parking[0].centre;
        assert_eq!(
            footing.at(&site, Vec3::new(bay.x, 0., -bay.y), 1., 0.),
            Ground::Stone
        );
        for (x, ground) in [(1.89, Ground::Rug), (1.91, Ground::Boards)] {
            let boot = site.centre + Vec3::X * x;
            assert_eq!(footing.at(&site, boot, 1., 1.), ground);
        }
    }
}
