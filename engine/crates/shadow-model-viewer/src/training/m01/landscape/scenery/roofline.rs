//! Harz roof details. A dormer starts on its host pitch, so a change
//! of wall height also moves the cheeks, glazing and rain interception.
use super::*;
use houses::Facade;
use landing::beam;

struct Dormer {
    sill: Vec3,
    out: Vec3,
    run: Vec3,
    back: Vec3,
}

impl Dormer {
    fn lid(&self) -> [Vec3; 4] {
        let front = self.sill + self.out * 0.17 + Vec3::Y * 1.34;
        let x = self.run * 1.05;
        [front - x, front + x, self.back + x, self.back - x]
    }

    fn draw(&self, house: &mut Batch, roofs: &mut Batch, glass: &mut Batch, tile: Vec3) {
        let board = rgb(0x4b372d);
        let sash = rgb(0xe4ddc9);
        let [a, b, c, d] = self.lid();
        roofs.face([a, b, c, d], tile);
        beam(house, a, b, 0.086, 0.093, board);
        for side in [-1., 1.] {
            let dx = self.run * (side * 0.941);
            let base = self.sill + dx;
            let top = base + Vec3::Y * 1.38;
            let rear = self.back + dx;
            let mut cheek = [base, top, rear];
            if side > 0. {
                cheek.reverse();
            }
            house.face(cheek, board * 0.74);
            beam(house, top, rear, 0.107, 0.1, board);
        }
        let centre = self.sill + Vec3::Y * 0.67;
        let place = |x, y, z| centre + self.run * x + Vec3::Y * y + self.out * z;
        let mut panel = |x, y, z, width, height, color| {
            house.solid(
                place(x, y, z),
                self.run.abs() * width + Vec3::Y * height + self.out.abs() * 0.078,
                color,
            )
        };
        panel(0., 0., 0., 1.92, 1.37, board);
        panel(0., -0.03, 0.049, 1.41, 1.12, sash);
        glass.pane(
            place(0., -0.03, 0.095),
            self.run,
            self.out,
            1.27,
            1.01,
            false,
        );
        panel(0., -0.03, 0.10, 0.066, 1.06, sash);
        for y in [-0.19, 0.15] {
            panel(0., y, 0.10, 1.29, 0.038, sash);
        }
        panel(0., -0.585, 0.104, 1.55, 0.074, rgb(0x736a5d));
    }
}

impl Roof {
    fn dormers(&self, b: &Building) -> impl Iterator<Item = Dormer> + '_ {
        // Single shed lights on smaller houses. Let some roofs stay unbroken.
        let seed = hash(b.base.x as u32 ^ (b.base.z.abs() as u32).rotate_left(12));
        let offsets: &[f32] = match (b.kind, b.facade) {
            (Kind::Bakery, _) => &[-2.29, 2.29],
            (_, Some(Facade::Fachwerk)) if seed % 3 != 1 => &[-2.12, 2.12],
            (_, Some(Facade::StoneAndTimber | Facade::Fieldstone)) if !seed.is_multiple_of(3) => {
                &[0.]
            }
            (_, Some(Facade::Brick)) if seed.is_multiple_of(2) => &[0.],
            _ => &[],
        };
        let rise = self.ridge.y - self.eaves.y;
        [-1., 1.].into_iter().flat_map(move |side| {
            let out = self.span.normalize() * side;
            let run = Vec3::Y.cross(out);
            offsets.iter().map(move |x| {
                let sill =
                    self.eaves + self.span * (0.82 * side) + Vec3::Y * (0.18 * rise) + run * *x;
                let back = sill + Vec3::Y * 1.64 - self.span * (side * 1.64 / rise);
                Dormer {
                    sill,
                    out,
                    run,
                    back,
                }
            })
        })
    }

    pub(super) fn dormer_cover(&self, b: &Building, triangles: &mut Vec<[Vec3; 3]>) {
        for light in self.dormers(b) {
            let [a, b, c, d] = light.lid();
            triangles.extend([[a, b, c], [a, c, d]]);
        }
    }

    pub(super) fn details(
        &self,
        b: &Building,
        house: &mut Batch,
        roofs: &mut Batch,
        glass: &mut Batch,
        tile: Vec3,
    ) {
        for light in self.dormers(b) {
            light.draw(house, roofs, glass, tile);
        }
        // Small flashing-framed roof lights, as on R014 in Tanne.
        if b.kind == Kind::Shop {
            for (x, t) in [(-3.38, 0.41), (0.9, 0.65), (3.2, 0.39)] {
                let across = Vec3::X * 0.32;
                let slope = (self.ridge - self.eaves - self.span).normalize() * 0.39;
                let p = (self.eaves + self.span).lerp(self.ridge, t) + Vec3::X * x;
                for (dy, f, color) in [
                    (0.042, 1., 0x59483d),
                    (0.066, 0.84, 0xb2b0a2),
                    (0.083, 0.67, 0x4c6068),
                ] {
                    house.face(
                        [
                            p - across * f - slope * f,
                            p + across * f - slope * f,
                            p + across * f + slope * f,
                            p - across * f + slope * f,
                        ]
                        .map(|v| v + Vec3::Y * dy),
                        rgb(color),
                    );
                }
            }
        }
        let zinc = rgb(0x52544f);
        for side in [-1., 1.] {
            let [a, end, ..] = self.edges(side);
            let out = self.span.normalize() * side;
            let lip = out * 0.12 - Vec3::Y * 0.078;
            beam(house, a + lip, end + lip, 0.15, 0.125, zinc);
            let mouth = end + lip - self.run.normalize() * side * 0.94;
            let head = mouth - Vec3::Y * 0.48 - out * 0.456;
            let base = head.with_y(b.base.y + 0.215);
            beam(house, mouth, head, 0.122, 0.122, zinc);
            beam(house, head, base, 0.116, 0.116, zinc);
            beam(
                house,
                base,
                base + out * 0.24 - Vec3::Y * 0.078,
                0.136,
                0.136,
                zinc,
            );
            for t in [0.18, 0.84] {
                house.solid(
                    base.lerp(head, t),
                    Vec3::new(0.16, 0.084, 0.16),
                    zinc * 0.58,
                );
            }
        }
    }
}
