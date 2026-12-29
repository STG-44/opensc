//! Room-side surfaces share the exterior window locations and facade cuts.
//! They stay dry and do not change the solid wall used by orders and AI.
use super::super::super::blockout::WALL_DEPTH;
use super::*;

pub(super) fn window(
    trim: &mut Batch,
    glass: &mut Batch,
    outer: Vec3,
    across: Vec3,
    outward: Vec3,
) {
    let inward = -outward;
    let centre = outer + inward * WALL_DEPTH;
    let mut plank = |x, y, z, width, height, depth, paint| {
        trim.solid(
            centre + across * x + Vec3::Y * y + inward * z,
            across.abs() * width + Vec3::Y * height + inward.abs() * depth,
            rgb(paint),
        );
    };
    // The pane is just in front of the plaster. In glass.wesl styles
    // 3..4 look out through the existing local landscape panorama.
    let first = glass.colors.len();
    glass.pane(centre + inward * 0.016, across, inward, 1.21, 1.3, true);
    for vertex in &mut glass.colors[first..] {
        vertex[2] += 3.;
    }
    for side in [-1., 1.] {
        plank(side * 0.67, 0., 0.033, 0.14, 1.52, 0.059, 0x533b2b);
        plank(0., side * 0.7, 0.033, 1.20, 0.12, 0.059, 0x704c31);
        plank(side * 0.593, 0., 0.044, 0.051, 1.31, 0.046, 0xc7b892);
        plank(0., side * 0.635, 0.044, 1.14, 0.05, 0.046, 0xccbf9f);
        for y in [-0.44, 0.43] {
            plank(side * 0.598, y, 0.072, 0.031, 0.087, 0.019, 0x554635);
        }
    }
    plank(0., 0., 0.049, 0.064, 1.22, 0.055, 0xc8b994);
    plank(0., 0.19, 0.054, 1.14, 0.061, 0.055, 0xcfc3a4);
    plank(0., -0.15, 0.088, 0.028, 0.14, 0.034, 0x916936);
    plank(0., -0.74, 0.096, 1.60, 0.071, 0.19, 0x936740);
}

// Stop both runs at the door frame. The moving leaves and the clearance
// used for pathfinding always have the full entrance available.
pub(super) fn skirting(
    trim: &mut Batch,
    outer: Vec3,
    across: Vec3,
    outward: Vec3,
    span: f32,
    doorway: f32,
) {
    let wall = outer - outward * WALL_DEPTH;
    let edge = (span - WALL_DEPTH) * 0.5;
    let gap = if doorway > 0. {
        doorway * 0.5 + 0.084
    } else {
        0.
    };
    for sign in [-1., 1.] {
        let middle = wall + across * (sign * (edge + gap) * 0.5);
        for (height, depth, y, paint) in [
            (0.14, 0.037, 0.089, 0x4b3223),
            (0.023, 0.046, 0.17, 0x785436),
        ] {
            trim.solid(
                middle + Vec3::Y * y - outward * (depth * 0.49),
                across.abs() * (edge - gap) + outward.abs() * depth + Vec3::Y * height,
                rgb(paint),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn room_panes_line_up_with_all_four_exterior_faces() {
        let centre = Vec3::new(1772., 6.8, -2380.);
        for normal in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            let across = normal.cross(Vec3::Y);
            let mut trim = Batch::default();
            let mut glass = Batch::default();
            trim.window(&mut glass, centre, across, normal, true);
            let mut room = Batch::default();
            window(&mut room, &mut glass, centre, across, normal);
            assert_eq!(glass.positions.len(), 8);
            for i in 4..8 {
                let p = Vec3::from_array(glass.positions[i]);
                assert!(((centre - p).dot(normal) - WALL_DEPTH - 0.016).abs() < 0.001);
                assert!(Vec3::from_array(glass.normals[i]).dot(normal) < -0.999);
                assert!((3.0..=4.0).contains(&glass.colors[i][2]));
                assert!(glass.positions[..4].iter().any(|v| {
                    let delta = Vec3::from_array(*v) - p;
                    delta.dot(across).abs() < 0.001 && delta.y.abs() < 0.001
                }));
            }
            assert!(glass.colors[..4].iter().all(|c| c[2] <= 1.));
            assert!(room.positions.iter().all(|p| {
                let d = (centre - Vec3::from_array(*p)).dot(normal) - WALL_DEPTH;
                (0.0..0.20).contains(&d)
            }));
        }
    }

    #[test]
    fn skirting_preserves_the_entrance() {
        let mut trim = Batch::default();
        skirting(&mut trim, Vec3::ZERO, Vec3::Z, Vec3::X, 8., 1.8);
        let (faces, tail) = trim.positions.as_chunks::<4>();
        assert!(!faces.is_empty() && tail.is_empty());
        for face in faces {
            assert!(face.iter().all(|p| p[2] < -0.98) || face.iter().all(|p| p[2] > 0.98));
        }
    }
}
