//! Round the playable survey after all cut and fill operations. Work on
//! the entire lattice before splitting tiles, so a seam is never a boundary.
use super::*;

fn anchors(grid: &TerrainGrid, site: &Blockout, world: &Landscape) -> Vec<bool> {
    let w = grid.config.width;
    let mut fixed = vec![false; grid.heights.len()];
    // Every triangle which meets the lake must retain all its original
    // samples. Include the other triangle of the cell for shore gravel.
    for (i, &z) in grid.heights.iter().enumerate() {
        if z * WORLD_SCALE <= world.water {
            let (x, y) = (i % w, i / w);
            for row in y.saturating_sub(1)..=(y + 1).min(grid.config.height - 1) {
                fixed[row * w + x.saturating_sub(1)..=row * w + (x + 1).min(w - 1)].fill(true);
            }
        }
    }
    // Protect only the cells supporting the actual footprints. Leave
    // the artificial terrace shoulders free to meet the surrounding grade.
    let mut pin = |at: Vec2, half: Vec2| {
        let a = ((at - half) / 4.).floor().as_uvec2();
        let b = ((at + half) / 4.).ceil().as_uvec2();
        for row in a.y..=b.y {
            fixed[row as usize * w + a.x as usize..=row as usize * w + b.x as usize].fill(true);
        }
    };
    let plan = |p: Vec3| Vec2::new(p.x, -p.z);
    pin(plan(site.centre), site.size * 0.5);
    // Arrival is sampled on demand. Pinning its old height held the
    // outside corner of the access road several metres above the yard.
    for object in &site.objects {
        pin(plan(object.centre), object.size.xz() * 0.5);
        pin(plan(object.approach), Vec2::ZERO);
    }
    for house in &world.buildings {
        pin(plan(house.base), house.size.xz() * 0.5);
        if house.kind == Kind::FillingStation {
            pin(forecourt::island(house), forecourt::HALF);
        }
    }
    for bay in &world.parking {
        pin(
            bay.centre,
            bay.heading.abs() * 2.6 + bay.heading.perp().abs() * 1.1,
        );
    }
    // Support the axles without locking the whole hillside beyond the bumpers.
    pin(scenery::VAN, Vec2::new(1.4, 0.96));
    pin(Vec2::new(1760., 2388.), Vec2::new(1.3, 0.5));
    fixed
}

pub(in crate::training::m01) fn round_slopes(
    grid: &mut TerrainGrid,
    site: &Blockout,
    world: &mut Landscape,
) {
    let fixed = anchors(grid, site, world);
    let w = grid.config.width;
    let h = grid.config.height;
    // Five symmetric binomial passes give a 6.3 m standard deviation at
    // 4 m spacing. No overshoot. Reapply constraints after every pass,
    // not just at the end, to soften the approaches to each fixed patch.
    let mut next = vec![0.; w * h];
    for _ in 0..5 {
        let src = &grid.heights;
        for y in 0..h {
            let above = y.saturating_sub(1) * w;
            let row = y * w;
            let below = (y + 1).min(h - 1) * w;
            let vertical = |x| src[above + x] + 2. * src[row + x] + src[below + x];
            let mut mid = vertical(0);
            let mut left = mid;
            for x in 0..w {
                let right = vertical((x + 1).min(w - 1));
                let i = row + x;
                next[i] = if fixed[i] {
                    src[i]
                } else {
                    (left + 2. * mid + right) * 0.0625
                };
                left = mid;
                mid = right;
            }
        }
        std::mem::swap(&mut grid.heights, &mut next);
    }
    // Grade the uphill cut around the motor court over a long run. A
    // short transition was forcing the whole rise into one 4 m face just
    // behind the van. The nearest lake triangles are still immutable.
    let centre = Vec2::new(site.centre.x, -site.centre.z);
    let apron = scenery::VAN + Vec2::new(2.5, -4.4);
    let low = ((centre - Vec2::splat(48.)) / 4.).as_uvec2();
    let high = ((apron + Vec2::splat(48.)) / 4.).as_uvec2();
    let level = site.centre.y / WORLD_SCALE;
    for y in low.y..high.y {
        for x in low.x..high.x {
            let i = y as usize * w + x as usize;
            if fixed[i] || grid.heights[i] < level {
                continue;
            }
            let point = Vec2::new(x as f32, y as f32) * 4.;
            let gap = (point
                - point.clamp(
                    Vec2::new(centre.x - site.size.x * 0.5, apron.y),
                    Vec2::new(apron.x, centre.y),
                ))
            .length();
            let t = (gap / 44.).min(1.);
            let weight = (1. - t) * (1. - t);
            grid.heights[i] = grid.heights[i].lerp(level, weight);
        }
    }
    // A mean filter alone leaves a crease where a slope meets a fixed pad.
    // Relax the squared Laplacian locally, extending the tangent of each
    // pad into its shoulders. Keep the shoreline and all pinned vertices.
    let mut edge = vec![false; w * h];
    for y in 2..h - 2 {
        for x in 2..w - 2 {
            let i = y * w + x;
            if fixed[i] && [i - 1, i + 1, i - w, i + w].iter().any(|&j| !fixed[j]) {
                for r in y.saturating_sub(7).max(2)..=(y + 7).min(h - 3) {
                    edge[r * w + x.saturating_sub(7).max(2)..=r * w + (x + 7).min(w - 3)]
                        .fill(true);
                }
            }
        }
    }
    let free: Vec<_> = edge
        .iter()
        .enumerate()
        .filter_map(|(i, &near)| (near && !fixed[i]).then_some(i))
        .collect();
    let dry = (world.water + 0.01) / WORLD_SCALE;
    for _ in 0..64 {
        let z = &grid.heights;
        for &i in &free {
            let pair = |d| z[i - d] + z[i + d];
            let adj = pair(1) + pair(w);
            let diag = pair(w - 1) + pair(w + 1);
            let far = pair(2) + pair(2 * w);
            // 0.025 is below the explicit stability limit 2/64.
            next[i] = (z[i] + (8. * adj - 2. * diag - far - 20. * z[i]) * 0.025).max(dry);
        }
        for &i in &free {
            grid.heights[i] = next[i];
        }
    }
    // Determine obstacles on the original survey to preserve old routes.
    // Only their elevation changes, including the distant silhouettes.
    for tree in world.woods.iter_mut().flatten() {
        tree.foot.y = player::surface(grid, tree.foot).expect("tree inside survey");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::training::m01::{WORLD_TERRAIN, decode};

    // Count sharp slope changes over adjacent four-metre segments.
    fn folds(grid: &TerrainGrid, min: UVec2, max: UVec2) -> usize {
        let w = grid.config.width;
        let z = &grid.heights;
        let mut count = 0;
        for y in min.y..max.y {
            for x in min.x..max.x {
                let i = y as usize * w + x as usize;
                let kink = |s: usize| (z[i - s] + z[i + s] - 2. * z[i]).abs() * WORLD_SCALE;
                if kink(1).max(kink(w)) > 1. {
                    count += 1;
                }
            }
        }
        count
    }

    #[test]
    fn rounds_all_quadrants_and_the_approach_without_moving_water_or_contacts() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let old = site.previous_ground.as_ref().unwrap();
        let full = |g| folds(g, UVec2::ONE, UVec2::splat(999));
        let (before, after) = (full(old), full(&grid));
        println!("M01 full map folds above 1 m: {before} -> {after}");
        // Includes the steep submerged banks and fixed foundations.
        assert!(after * 5 < before);
        for (lo, hi) in [
            ((1, 1), (500, 500)),
            ((1, 500), (500, 999)),
            ((500, 1), (999, 500)),
            ((500, 500), (999, 999)),
            ((433, 582), (450, 596)),
        ] {
            let n = |g| folds(g, UVec2::from(lo), UVec2::from(hi));
            let (before, after) = (n(old), n(&grid));
            println!("M01 {lo:?} {hi:?} folds above 1 m: {before} -> {after}");
            assert!(after * 2 < before);
        }
        // No large kinks on the playable slope above the arrival road.
        // The adjacent shoreline at x=433 is fixed to the original survey.
        assert_eq!(folds(&grid, UVec2::new(434, 582), UVec2::new(450, 596)), 0);
        for (i, &z) in old.heights.iter().enumerate() {
            assert_eq!(
                z * WORLD_SCALE <= world.water,
                grid.heights[i] * WORLD_SCALE <= world.water
            );
            if z * WORLD_SCALE <= world.water {
                let w = grid.config.width;
                let (x, y) = (i % w, i / w);
                for row in y.saturating_sub(1)..=y + 1 {
                    for col in x.saturating_sub(1)..=x + 1 {
                        assert_eq!(old.sample(col, row), grid.sample(col, row));
                    }
                }
            }
        }
        for p in site
            .objects
            .iter()
            .flat_map(|o| [o.centre, o.approach])
            .chain(world.buildings.iter().map(|b| b.base))
        {
            assert_eq!(player::surface(&grid, p), player::surface(old, p));
        }
        for t in world.woods.iter().flatten() {
            assert_eq!(Some(t.foot.y), player::surface(&grid, t.foot));
        }
    }
}
