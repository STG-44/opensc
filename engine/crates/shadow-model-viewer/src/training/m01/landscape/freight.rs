//! The roadside case and notice share the existing interaction volumes.
//! Local metres keep the grain size independent of the map offset.
use super::super::interaction::Object;
use super::*;

const CASE: Vec3 = Vec3::new(1.65, 0.96, 1.1);
const STEEL: u32 = 0x41433f;
const PINE: u32 = 0xb08a5e;
const EDGE: u32 = 0x916e4a;

fn contents_label(batch: &mut Batch, at: Vec3, across: Vec3, out: Vec3) {
    let mut mark = |x: f32, y: f32, w: f32, h: f32, d: f32, t: u32| {
        batch.solid(
            at + across * x + Vec3::Y * y + out * d,
            across.abs() * w + Vec3::Y * h + out.abs() * 0.001,
            rgb(t),
        );
    };
    mark(0., 0., 0.23, 0.146, 0., 0xd0bf96);
    mark(-0.053, 0.051, 0.097, 0.016, 0.001, 0x80382d);
    for i in 0..5 {
        let width = 0.07 + unit(73 + i) * 0.113;
        mark(
            width * 0.5 - 0.101,
            0.025 - i as f32 * 0.017,
            width,
            0.005,
            0.001,
            0x635740,
        );
    }
    mark(0.068, 0.033, 0.055, 0.048, 0.002, 0x9c6c4a);
    mark(0.068, 0.033, 0.048, 0.04, 0.003, 0xceb28c);
}

fn case() -> (Batch, Batch) {
    let (mut boards, mut fittings) = (Batch::default(), Batch::default());
    let plain = rgb(PINE);
    let trim = rgb(EDGE);
    let iron = rgb(STEEL);
    // Dark backing in the board gaps, three skids and a slatted lid.
    boards.solid(
        Vec3::Y * 0.028,
        Vec3::new(1.46, 0.746, 0.927),
        rgb(0x372e23),
    );
    for x in [-0.59, 0., 0.59] {
        boards.solid(
            Vec3::new(x, -0.425, 0.),
            Vec3::new(0.138, 0.11, 1.024),
            trim * 0.63,
        );
    }
    boards.solid(
        Vec3::new(0., -0.35, 0.),
        Vec3::new(1.56, 0.051, 1.015),
        trim,
    );
    for i in 0..9 {
        let z = (i as f32 - 4.) * 0.112;
        boards.solid(
            Vec3::new(0., 0.409, z),
            Vec3::new(1.55, 0.048, 0.109),
            plain * (0.73 + unit(i ^ 314) * 0.37),
        );
    }
    for side in [-1., 1.] {
        for i in 0..6 {
            let y = -0.275 + i as f32 * 0.12;
            let tint = plain * (0.68 + unit(i ^ 46) * 0.36);
            boards.solid(
                Vec3::new(0., y, 0.481 * side),
                Vec3::new(1.55, 0.116, 0.04),
                tint,
            );
            boards.solid(
                Vec3::new(0.754 * side, y, 0.),
                Vec3::new(0.041, 0.116, 0.92),
                tint * 0.91,
            );
        }
        for y in [-0.305, 0.378] {
            boards.solid(
                Vec3::new(0., y, side * 0.521),
                Vec3::new(1.55, 0.096, 0.036),
                trim,
            );
            boards.solid(
                Vec3::new(0.795 * side, y, 0.),
                Vec3::new(0.04, 0.096, 1.076),
                trim,
            );
        }
        for x in [-0.71, 0.71] {
            boards.solid(
                Vec3::new(x, 0.037, side * 0.52),
                Vec3::new(0.123, 0.586, 0.037),
                trim,
            );
            for y in [-0.302, 0.378] {
                // Folded corner shoes and two rows of fasteners.
                fittings.solid(
                    Vec3::new(x.signum() * 0.738, y, side * 0.542),
                    Vec3::new(0.158, 0.071, 0.006),
                    iron,
                );
                for dx in [-0.021, 0.055] {
                    fittings.solid(
                        Vec3::new(x + dx * x.signum(), y, side * 0.547),
                        Vec3::new(0.014, 0.014, 0.005),
                        rgb(0xaba698),
                    );
                }
            }
        }
        for z in [-0.433, 0.433] {
            boards.solid(
                Vec3::new(side * 0.795, 0.037, z),
                Vec3::new(0.04, 0.586, 0.118),
                trim,
            );
        }
        // Strap rests on a continuous batten with a crimp on the lid.
        let x = side * 0.517;
        boards.solid(
            Vec3::new(x, 0.452, 0.),
            Vec3::new(0.118, 0.038, 1.076),
            trim,
        );
        fittings.solid(Vec3::new(x, 0.474, 0.), Vec3::new(0.048, 0.006, 1.09), iron);
        fittings.solid(
            Vec3::new(x, 0.477, 0.212),
            Vec3::new(0.059, 0.006, 0.091),
            rgb(0x928a73),
        );
        for s in [-1., 1.] {
            boards.solid(
                Vec3::new(x, 0.037, s * 0.521),
                Vec3::new(0.118, 0.586, 0.036),
                trim,
            );
            fittings.solid(
                Vec3::new(x, 0.052, s * 0.542),
                Vec3::new(0.048, 0.844, 0.006),
                iron,
            );
            // A folding handle sits against each end plate.
            fittings.solid(
                Vec3::new(side * 0.78, 0.072, s * 0.113),
                Vec3::new(0.011, 0.093, 0.065),
                iron,
            );
            fittings.solid(
                Vec3::new(side * 0.798, 0.064, s * 0.113),
                Vec3::new(0.039, 0.024, 0.062),
                rgb(0x716b60),
            );
            fittings.solid(
                Vec3::new(side * 0.807, 0.017, s * 0.113),
                Vec3::new(0.018, 0.10, 0.017),
                iron,
            );
        }
        fittings.solid(
            Vec3::new(side * 0.807, -0.033, 0.),
            Vec3::new(0.023, 0.023, 0.245),
            iron,
        );
        // Simple handling stencils on the long sides.
        let ink = rgb(0x312b21);
        for dx in [-0.037, 0.037] {
            let p = Vec3::new(-0.29 + dx, 0.035, 0.504 * side);
            fittings.solid(p, Vec3::new(0.016, 0.125, 0.002), ink);
            fittings.face(
                [
                    p + Vec3::new(-0.031, 0.052, 0.),
                    p + Vec3::new(0.031, 0.052, 0.),
                    p + Vec3::Y * 0.099,
                ],
                ink,
            );
        }
        fittings.solid(
            Vec3::new(-0.29, -0.048, side * 0.504),
            Vec3::new(0.158, 0.014, 0.002),
            ink,
        );
        contents_label(
            &mut fittings,
            Vec3::new(0.246, 0.1, side * 0.504),
            Vec3::X * side,
            Vec3::Z * side,
        );
    }
    (boards, fittings)
}

pub(in crate::training::m01) fn spawn(
    commands: &mut Commands,
    object: &Object,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    let (boards, hardware) = case();
    let pose = Transform::from_translation(object.centre).with_scale(object.size / CASE);
    commands.spawn((
        Name::new(object.id.clone()),
        Mesh3d(meshes.add(boards.textured(Finish::Wood))),
        MeshMaterial3d(finishes.oak.clone()),
        pose,
        ExposedSurface::Draining,
    ));
    commands.spawn((
        Name::new("Packing straps and marks"),
        Mesh3d(meshes.add(hardware.finish())),
        MeshMaterial3d(materials.add(StandardMaterial {
            perceptual_roughness: 0.54,
            double_sided: true,
            cull_mode: None,
            ..default()
        })),
        pose,
        ExposedSurface::Draining,
    ));
}

// Both batches inherit the hidden/shown state of Otto's existing notice.
pub(in crate::training::m01) fn notice(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    let mut wood = Batch::default();
    let mut display = Batch::default();
    wood.solid(
        Vec3::new(0., 0.795, -0.078),
        Vec3::new(0.112, 1.59, 0.104),
        rgb(0x775338),
    );
    for i in 0..6 {
        wood.solid(
            Vec3::new(0., 1.056 + i as f32 * 0.107, 0.002),
            Vec3::new(0.58, 0.104, 0.057),
            rgb(0x936d45) * (0.79 + 0.24 * unit(i + 49)),
        );
    }
    for side in [-1., 1.] {
        wood.solid(
            Vec3::new(side * 0.264, 1.33, 0.044),
            Vec3::new(0.056, 0.652, 0.038),
            rgb(0x5b402b),
        );
    }
    wood.solid(
        Vec3::new(0., 1.017, 0.052),
        Vec3::new(0.605, 0.052, 0.073),
        rgb(0x654e38),
    );
    wood.solid(
        Vec3::new(0., 1.665, 0.),
        Vec3::new(0.636, 0.068, 0.227),
        rgb(0x563e2b),
    );
    display.solid(
        Vec3::new(0., 1.706, 0.),
        Vec3::new(0.648, 0.014, 0.25),
        rgb(0x41534c),
    );
    display.solid(
        Vec3::new(0., 0.14, -0.078),
        Vec3::new(0.12, 0.28, 0.114),
        rgb(STEEL),
    );
    // A small posting and a larger pinned sheet. The readable notice
    // still comes from the localized interaction, never from this mesh.
    for (x, y, w, h, tint) in [
        (-0.063, 1.364, 0.295, 0.414, 0xe8dcbf),
        (0.147, 1.216, 0.149, 0.213, 0xbb995e),
    ] {
        let at = Vec3::new(x, y, if x < 0. { 0.034 } else { 0.044 });
        display.solid(at, Vec3::new(w, h, 0.004), rgb(tint));
        for i in 0..10 {
            let len = if i == 0 {
                0.58
            } else {
                0.49 + unit(i ^ 16) * 0.33
            };
            let offset = Vec3::new(w * (len * 0.5 - 0.41), h * (0.34 - i as f32 * 0.071), 0.003);
            display.solid(
                at + offset,
                Vec3::new(w * len, if i == 0 { 0.014 } else { 0.004 }, 0.001),
                rgb(if i == 0 { 0x883925 } else { 0x706655 }),
            );
        }
        for side in [-1., 1.] {
            display.solid(
                at + Vec3::new(side * w * 0.414, h * 0.446, 0.006),
                Vec3::new(0.013, 0.013, 0.009),
                rgb(0x9c442b),
            );
        }
    }
    commands.spawn((
        ChildOf(parent),
        Mesh3d(meshes.add(wood.textured(Finish::Wood))),
        MeshMaterial3d(finishes.oak.clone()),
        ExposedSurface::Draining,
    ));
    commands.spawn((
        ChildOf(parent),
        Mesh3d(meshes.add(display.finish())),
        MeshMaterial3d(materials.add(StandardMaterial::default())),
        ExposedSurface::Draining,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cargo_fits_the_interactive_case_and_keeps_each_board_uv_aligned() {
        let (wood, metal) = case();
        let mut extent = Vec3::ZERO;
        for batch in [&wood, &metal] {
            for p in &batch.positions {
                extent = extent.max(Vec3::from_array(*p).abs());
            }
        }
        assert!(extent.cmple(CASE * 0.5 + Vec3::splat(0.0001)).all());
        assert!(extent.cmpge(CASE * 0.49).all());
        let mesh = wood.textured(Finish::Wood);
        assert_eq!(mesh.count_vertices() % 4, 0);
        assert!(mesh.contains_attribute(Mesh::ATTRIBUTE_TANGENT));
    }
}
