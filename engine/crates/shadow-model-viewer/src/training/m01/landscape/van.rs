//! Original two-tone tradesman's van, parked at the HQ. Local +X is forward.
use super::*;

fn wheel(body: &mut Batch, hub: Vec3, sign: f32) {
    let axle = Vec3::Z * sign;
    let rubber = rgb(0x232321);
    let steel = rgb(0xa39d8c);
    let ring = |i: u32| {
        let (s, c) = (i as f32 * std::f32::consts::TAU / 32.).sin_cos();
        Vec3::new(c, s * sign, 0.)
    };
    for i in 0..32 {
        let (a, b) = (ring(i), ring((i + 1) % 32));
        let mut last = (hub + a * 0.315 - axle * 0.19, hub + b * 0.315 - axle * 0.19);
        for (radius, offset, tint) in [
            (0.356, -0.16, rubber),
            (0.356, -0.026, rubber),
            (0.32, 0.005, rgb(0x302f2c)),
            (0.226, 0., rubber),
            (0.207, 0.008, steel),
            (0.182, -0.009, rgb(0x676354)),
            (0.133, 0.005, steel),
            (0.091, 0.02, steel),
            (0.08, 0.03, rgb(0x4e4a43)),
        ] {
            let next = (
                hub + a * radius + axle * offset,
                hub + b * radius + axle * offset,
            );
            body.face([last.0, last.1, next.1, next.0], tint);
            last = next;
        }
        body.face([last.0, last.1, hub + axle * 0.03], rgb(0x44443f));
        if i % 4 == 0 {
            body.solid(
                hub + a * 0.156 + axle * 0.007,
                Vec3::new(0.034, 0.034, 0.012),
                rubber,
            );
        }
    }
}

pub(super) fn draw(body: &mut Batch, panes: &mut Batch, p: Vec3) {
    let start = panes.positions.len();
    let paint = rgb(0x426965);
    let cream = rgb(0xd9cfb2);
    let trim = rgb(0x252725);
    let glass = rgb(0x314854);
    // Chamfered corners, rolled rain gutter, curved shoulders and raked cab.
    let ring = |y: f32, rear: f32, nose: f32, w: f32, bevel: f32| {
        [
            (nose, w - bevel),
            (nose - bevel, w),
            (rear + bevel, w),
            (rear, w - bevel),
            (rear, -w + bevel),
            (rear + bevel, -w),
            (nose - bevel, -w),
            (nose, -w + bevel),
        ]
        .map(|(x, z)| p + Vec3::new(x, y, z))
    };
    let mut last = ring(0.37, -2.09, 2.08, 0.84, 0.11);
    for (y, rear, nose, w, bevel, color) in [
        (0.46, -2.15, 2.15, 0.91, 0.09, paint * 0.76),
        (1.04, -2.15, 2.15, 0.91, 0.09, paint),
        (1.09, -2.16, 2.16, 0.92, 0.09, cream),
        (1.13, -2.14, 2.14, 0.91, 0.09, cream),
        (1.82, -2.12, 1.81, 0.845, 0.09, cream),
        (1.85, -2.14, 1.84, 0.88, 0.085, trim),
        (1.88, -2.14, 1.84, 0.88, 0.085, cream),
        (1.96, -2.10, 1.78, 0.83, 0.10, cream),
        (2.01, -2.04, 1.71, 0.76, 0.12, cream),
    ] {
        let next = ring(y, rear, nose, w, bevel);
        for i in 0..8 {
            let j = (i + 1) % 8;
            body.face([last[i], next[i], next[j], last[j]], color);
        }
        last = next;
    }
    for i in 0..8 {
        body.face(
            [last[i], p + Vec3::new(-0.15, 2.022, 0.), last[(i + 1) % 8]],
            cream,
        );
    }
    for i in -3..=3 {
        body.solid(
            p + Vec3::new(-0.22, 2.022, i as f32 * 0.197),
            Vec3::new(3.16, 0.022, 0.037),
            cream * 0.94,
        );
    }
    for sign in [-1., 1.] {
        let side = |x, y, z| p + Vec3::new(x, y, z * sign);
        let pane =
            |x: f32, y: f32, extra: f32| side(x, y, 0.91 - (y - 1.13) * 0.065 / 0.69 + extra);
        let cab = |a, b, c, margin| {
            [
                pane(a, b, margin),
                pane(2.03 - (b - 1.13) * 0.48, b, margin),
                pane(2.03 - (c - 1.13) * 0.48, c, margin),
                pane(a, c, margin),
            ]
        };
        body.face(cab(0.78, 1.155, 1.79, 0.005), trim);
        panes.face(cab(0.805, 1.18, 1.763, 0.012), glass);
        for x in [-1.85, -0.64, 0.65] {
            body.face(
                [
                    pane(x, 1.2, 0.006),
                    pane(x + 0.035, 1.23, 0.006),
                    pane(x + 0.035, 1.71, 0.006),
                    pane(x, 1.74, 0.006),
                ],
                cream * 0.73,
            );
        }
        for x in [-0.68, 0.71, 2.01] {
            body.solid(
                side(x, 0.76, 0.915),
                Vec3::new(0.012, 0.56, 0.015),
                paint * 0.31,
            );
        }
        for x in [-0.51, 0.89] {
            body.solid(side(x, 0.96, 0.931), Vec3::new(0.185, 0.038, 0.043), trim);
        }
        body.solid(side(0., 0.844, 0.921), Vec3::new(4.05, 0.055, 0.03), trim);
        body.solid(side(1.88, 1.21, 0.97), Vec3::new(0.037, 0.044, 0.20), trim);
        body.solid(
            side(1.88, 1.30, 1.048),
            Vec3::new(0.095, 0.246, 0.136),
            trim,
        );
        panes.solid(
            side(1.829, 1.30, 1.048),
            Vec3::new(0.01, 0.209, 0.115),
            glass * 1.8,
        );
        for x in [-1.39, 1.39] {
            let hub = side(x, 0.356, 0.958);
            let arch = |i: u32, r: f32| {
                let (s, c) = (i as f32 * std::f32::consts::PI / 16.).sin_cos();
                hub + Vec3::new(c * r, s * r, -sign * 0.036)
            };
            for i in 0..16 {
                body.face(
                    [
                        arch(i, 0.41),
                        arch(i + 1, 0.41),
                        arch(i + 1, 0.375),
                        arch(i, 0.375),
                    ],
                    paint * 1.15,
                );
                body.face(
                    [
                        arch(i, 0.375),
                        arch(i + 1, 0.375),
                        hub - Vec3::Z * sign * 0.036,
                    ],
                    trim,
                );
            }
            wheel(body, hub, sign);
        }
        body.solid(
            side(sign * 2.16, 0.469, 0.),
            Vec3::new(0.17, 0.179, 1.885),
            trim,
        );
        body.solid(
            side(2.17, 0.802, 0.654),
            Vec3::new(0.066, 0.232, 0.402),
            trim,
        );
        panes.solid(
            side(2.203, 0.802, 0.626),
            Vec3::new(0.015, 0.17, 0.266),
            rgb(0xe3dbb9),
        );
        panes.solid(
            side(2.203, 0.802, 0.807),
            Vec3::new(0.015, 0.17, 0.071),
            rgb(0xe48b22),
        );
        panes.solid(
            side(-2.162, 0.71, 0.715),
            Vec3::new(0.055, 0.25, 0.139),
            rgb(0x902719),
        );
        let windshield = |y: f32, d: f32| side(2.14 - (y - 1.13) * 0.33 / 0.69 + d, y, 0.77);
        let a = windshield(1.194, 0.02) - Vec3::Z * sign * 0.21;
        let b = windshield(1.324, 0.02) - Vec3::Z * sign * 0.61;
        body.face([a, b, b + Vec3::Y * 0.018, a + Vec3::Y * 0.018], trim);
    }
    body.solid(
        p + Vec3::new(2.157, 0.804, 0.),
        Vec3::new(0.045, 0.239, 0.91),
        trim,
    );
    for i in -2..=2 {
        body.solid(
            p + Vec3::new(2.184, 0.804 + 0.043 * i as f32, 0.),
            Vec3::new(0.019, 0.015, 0.89),
            rgb(0x535653),
        );
    }
    body.solid(
        p + Vec3::new(2.245, 0.489, 0.),
        Vec3::new(0.015, 0.11, 0.49),
        rgb(0xb6b39e),
    );
    let screen = |y: f32, z: f32, d: f32| p + Vec3::new(2.14 - (y - 1.13) * 0.33 / 0.69 + d, y, z);
    for (batch, y, top, w, d, c) in [
        (body, 1.147, 1.809, 0.80, 0.004, trim),
        (&mut *panes, 1.174, 1.781, 0.774, 0.01, glass),
    ] {
        batch.face(
            [
                screen(y, w, d),
                screen(y, -w, d),
                screen(top, -w + 0.052, d),
                screen(top, w - 0.052, d),
            ],
            c,
        );
    }

    for (point, paint) in panes.positions[start..]
        .iter()
        .zip(&mut panes.colors[start..])
    {
        let h = point[1] - p.y;
        if h > 1.12 {
            let v = ((h - 1.12) / 0.68).clamp(0., 1.);
            *paint = rgb(0x1d292a)
                .lerp(rgb(0x486275), v * v)
                .extend(1.)
                .to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn van_fits_the_reserved_parking_bay() {
        let (mut body, mut panes) = (Batch::default(), Batch::default());
        draw(&mut body, &mut panes, Vec3::ZERO);
        for batch in [body, panes] {
            assert!(!batch.positions.is_empty());
            for [x, y, z] in batch.positions {
                // Allow the mirrors and tyre sidewalls beyond the body.
                assert!(x.abs() <= 2.26 && z.abs() < 1.12 && (0.0..2.05).contains(&y));
            }
        }
    }
}
