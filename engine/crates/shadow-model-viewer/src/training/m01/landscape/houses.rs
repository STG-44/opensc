//! Original exterior modules for the residential plots of Waldbrück.
use super::*;

#[derive(Clone, Copy, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Facade {
    Fieldstone,
    StoneAndTimber,
    Brick,
    Limewash,
    Fachwerk,
}

const OAK: u32 = 0x513325;
const SILL: u32 = 0xcfc1a0;

/// An upright wall in its own horizontal coordinates, outward normal first.
struct Wall {
    origin: Vec3,
    normal: Vec3,
    across: Vec3,
    half: f32,
}

impl Wall {
    fn point(&self, x: f32, y: f32, depth: f32) -> Vec3 {
        self.origin + self.across * x + Vec3::Y * y + self.normal * depth
    }

    fn panel(&self, batch: &mut Batch, xy: (f32, f32), wh: (f32, f32), depth: f32, color: Vec3) {
        batch.solid(
            self.point(xy.0, xy.1, depth),
            self.across.abs() * wh.0 + Vec3::Y * wh.1 + self.normal.abs() * 0.055,
            color,
        );
    }

    fn masonry(&self, batch: &mut Batch, height: f32, seed: u32, brick: bool) {
        // A single polygon per block. The backing wall shows through the joints.
        let courses = (height / if brick { 0.15 } else { 0.32 }).round() as u32;
        let palette = if brick {
            [0x944a35, 0x994e3e, 0x874133, 0xa3563c, 0x914534]
        } else {
            [0x786f60, 0x968d7e, 0x867d6a, 0x766f67, 0xa49d8f]
        };
        for row in 0..courses {
            let bottom = height * row as f32 / courses as f32 + 0.011;
            let top = height * (row + 1) as f32 / courses as f32 - 0.011;
            let mut x = -self.half;
            let mut id = hash(seed ^ (row * 937));
            while x < self.half {
                id = hash(id.wrapping_add(1));
                let width = if brick {
                    if x == -self.half && row % 2 == 1 {
                        0.17
                    } else {
                        0.34
                    }
                } else {
                    0.38 + unit(id) * 0.64
                };
                let end = if self.half - x - width < 0.135 {
                    self.half
                } else {
                    x + width
                };
                let bevel = if brick {
                    0.
                } else {
                    0.015 + unit(id ^ 77) * 0.043
                };
                let a = x + 0.011;
                let b = end - 0.011;
                let pt = |x, y| self.point(x, y, 0.013);
                let tint = rgb(palette[id as usize % palette.len()]);
                if brick {
                    batch.face([pt(a, bottom), pt(b, bottom), pt(b, top), pt(a, top)], tint);
                } else {
                    batch.face(
                        [
                            pt(a, bottom + bevel),
                            pt(a + bevel, bottom),
                            pt(b, bottom + bevel * 0.3),
                            pt(b, top - bevel),
                            pt(b - bevel, top),
                            pt(a, top - bevel * 0.3),
                        ],
                        tint,
                    );
                }
                x = end;
            }
        }
    }

    fn timber(&self, batch: &mut Batch, lower: f32, upper: f32, color: Vec3) {
        let height = upper - lower;
        for y in [lower, upper - 0.11] {
            self.panel(batch, (0., y), (self.half * 2., 0.19), 0.05, color);
        }
        for sign in [-1., 1.] {
            let inner = if self.half > 4. { 1.64 } else { 1.3 };
            for x in [inner, self.half - 0.11] {
                self.panel(
                    batch,
                    (sign * x, lower + height * 0.5),
                    (0.17, height),
                    0.048,
                    color,
                );
            }
            let a = self.point(sign * (self.half - 0.11), lower, 0.079);
            let b = self.point(sign * (self.half - 1.12), upper - 0.1, 0.079);
            let w = self.across * 0.092;
            batch.face([a - w, a + w, b + w, b - w], color);
        }
    }

    fn window(
        &self,
        batch: &mut Batch,
        glass: &mut Batch,
        xy: (f32, f32),
        style: Facade,
        lit: bool,
    ) {
        let (x, y) = xy;
        let brick = style == Facade::Brick;
        let timber = matches!(style, Facade::Fachwerk | Facade::StoneAndTimber);
        let w = if brick {
            1.02
        } else if timber {
            1.24
        } else {
            1.35
        };
        let h = if brick { 1.54 } else { 1.30 };
        let frame = rgb(if timber { OAK } else { 0xe4d7b9 });
        let edge = if brick { rgb(0x6e3226) } else { rgb(SILL) };
        self.panel(batch, xy, (w + 0.22, h + 0.21), 0.052, frame);
        self.panel(
            if lit { glass } else { batch },
            xy,
            (w, h),
            0.086,
            if lit { Vec3::ONE } else { rgb(0x304449) },
        );
        self.panel(batch, xy, (0.065, h), 0.122, frame);
        self.panel(batch, (x, y + 0.17), (w, 0.065), 0.122, frame);
        for sign in [-1., 1.] {
            self.panel(
                batch,
                (x, y + (h * 0.5 + 0.11) * sign),
                (w + 0.42, 0.13),
                0.104,
                edge,
            );
            if matches!(style, Facade::Fachwerk | Facade::Limewash) {
                self.panel(
                    batch,
                    (x + sign * (w * 0.5 + 0.34), y),
                    (0.43, h + 0.12),
                    0.054,
                    rgb(if timber { 0x35544a } else { 0x43536a }),
                );
            }
        }
    }

    fn door(&self, batch: &mut Batch, color: Vec3) {
        self.panel(batch, (0., 1.18), (1.67, 2.36), 0.052, rgb(SILL));
        self.panel(batch, (0., 1.10), (1.34, 2.20), 0.093, color);
        self.panel(batch, (0., 1.91), (1.09, 0.32), 0.123, rgb(0x384249));
        for x in [-0.29, 0.29] {
            self.panel(batch, (x, 1.), (0.46, 1.18), 0.125, color * 0.72);
        }
        self.panel(batch, (0.48, 1.02), (0.17, 0.058), 0.159, rgb(0xd5ab5e));
        batch.solid(
            self.point(0., 0.14, 0.31),
            Vec3::new(2., 0.28, 0.77),
            rgb(0x8e897d),
        );
    }
}

impl Facade {
    pub(super) fn height(self) -> f32 {
        match self {
            Self::Fieldstone => 3.34,
            Self::StoneAndTimber => 5.38,
            Self::Brick => 5.92,
            Self::Limewash => 3.68,
            Self::Fachwerk => 5.06,
        }
    }

    pub(super) fn draw(
        self,
        b: &Building,
        index: u32,
        batch: &mut Batch,
        glass: &mut Batch,
        ridge: Vec3,
    ) -> (Vec3, Vec3) {
        let s = b.size;
        let plaster = rgb([0xe6d2b2, 0xf0e6d0, 0xd7c195, 0xc9c4ac][index as usize % 4]);
        let (wall, tile, joinery) = match self {
            Self::Fieldstone => (rgb(0x524e44), 0x404d56, 0x526047),
            Self::StoneAndTimber => (plaster, 0x8c3c29, 0x57342a),
            Self::Brick => (rgb(0xb79178), 0x4e4848, 0x28443f),
            Self::Limewash => (plaster, 0x784137, 0x465868),
            Self::Fachwerk => (plaster, 0xad5434, 0x50352a),
        };
        batch.solid(b.base + Vec3::Y * s.y * 0.5, s, wall);
        batch.solid(
            b.base - Vec3::Y * 0.32,
            Vec3::new(s.x + 0.25, 1.15, s.z + 0.25),
            rgb(0x726b60),
        );
        for (i, normal) in [Vec3::Z, -Vec3::Z, Vec3::X, -Vec3::X]
            .into_iter()
            .enumerate()
        {
            let across = Vec3::Y.cross(normal);
            let w = Wall {
                origin: b.base + normal * normal.abs().dot(s) * 0.5,
                normal,
                across,
                half: s.dot(across.abs()) * 0.5,
            };
            let seed = index * 113 + i as u32 * 137;
            let front = i < 2;
            match self {
                Self::Fieldstone => w.masonry(batch, s.y, seed, false),
                Self::StoneAndTimber => {
                    w.masonry(batch, 2.68, seed, false);
                    w.timber(batch, 2.68, s.y, rgb(joinery));
                }
                Self::Brick => {
                    w.masonry(batch, s.y, seed, true);
                    for y in [2.88, 5.69] {
                        w.panel(batch, (0., y), (w.half * 2., 0.17), 0.052, rgb(SILL));
                    }
                }
                Self::Fachwerk => {
                    w.timber(batch, 0.21, 2.63, rgb(joinery));
                    w.timber(batch, 2.63, s.y, rgb(joinery));
                }
                Self::Limewash => {
                    w.panel(
                        batch,
                        (0., s.y - 0.17),
                        (w.half * 2., 0.23),
                        0.052,
                        rgb(SILL),
                    );
                }
            }
            if front {
                w.door(batch, rgb(joinery));
            }
            for level in 0..if s.y > 4.5 { 2 } else { 1 } {
                let y = 1.54 + level as f32 * (s.y * 0.5);
                let xs: &[f32] = if front {
                    if level > 0 && self != Self::Fachwerk {
                        &[-3., 0., 3.]
                    } else {
                        &[-3., 3.]
                    }
                } else if matches!(self, Self::StoneAndTimber | Self::Fachwerk) {
                    &[0.]
                } else {
                    &[-1.63, 1.63]
                };
                for (j, x) in xs.iter().enumerate() {
                    w.window(
                        batch,
                        glass,
                        (*x, y),
                        self,
                        hash(seed + level * 47 + j as u32) % 3 == 1,
                    );
                }
            }
            let end = match self {
                Self::StoneAndTimber => front,
                Self::Fieldstone | Self::Fachwerk => !front,
                _ => false,
            };
            if end {
                w.panel(batch, (0., s.y), (w.half * 2., 0.16), 0.06, rgb(OAK));
                if self != Self::Fieldstone {
                    for x in [-1.38_f32, 1.38] {
                        let h = (ridge.y - b.base.y - s.y) * (1. - x.abs() / (w.half + 0.52));
                        w.panel(batch, (x, s.y + h * 0.5), (0.14, h), 0.052, rgb(joinery));
                    }
                }
                w.window(batch, glass, (0., s.y + 1.25), self, false);
            }
        }
        let offset = match self {
            Self::StoneAndTimber => Vec3::new(0.57, 0., -1.72),
            Self::Limewash => Vec3::new(1., 0., 0.53),
            _ => Vec3::new(if index.is_multiple_of(2) { 2.21 } else { -2.21 }, 0., 0.69),
        };
        let chimney = ridge + offset;
        batch.solid(chimney, Vec3::new(0.75, 2.15, 0.72), rgb(0x784937));
        batch.solid(
            chimney + Vec3::Y,
            Vec3::new(0.93, 0.19, 0.91),
            rgb(0x554e45),
        );
        (
            if self == Self::Fieldstone {
                rgb(0x745239)
            } else {
                plaster
            },
            rgb(tile),
        )
    }
}
