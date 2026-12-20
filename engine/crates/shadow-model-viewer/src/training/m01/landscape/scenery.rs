//! Original modular buildings, road strips and waterfront dressing.
use super::*;

const WOOD: u32 = 0x59392b;
const OAK: u32 = 0x966944;
const STONE: u32 = 0x787468;

// Rendering and rain shelter use the same eaves, ridge and hipped ends.
struct Roof {
    eaves: Vec3,
    ridge: Vec3,
    run: Vec3,
    span: Vec3,
    top: Vec3,
}
impl Roof {
    fn new(b: &Building) -> Self {
        use houses::Facade::*;
        let (axis, pitch, hip) = match b.facade {
            Some(StoneAndTimber) => (Vec3::Z, 0.46, 0.),
            Some(Fieldstone) => (Vec3::X, 0.52, 0.),
            Some(Brick) => (Vec3::X, 0.41, 2.55),
            Some(Limewash) => (Vec3::X, 0.34, 3.7),
            _ => (Vec3::X, 0.39, 0.),
        };
        let across = axis.cross(Vec3::Y);
        let length = axis.dot(b.size) * 0.5 + 0.48;
        let width = across.abs().dot(b.size);
        let rise = match b.kind {
            Kind::Stop => 0.55,
            Kind::Garage | Kind::Workshop | Kind::Boathouse => 1.2,
            _ => width * pitch,
        };
        let eaves = b.base + Vec3::Y * b.size.y;
        Self {
            eaves,
            ridge: eaves + Vec3::Y * rise,
            run: axis * length,
            span: across * (width * 0.5 + 0.52),
            top: axis * (length - hip),
        }
    }

    fn edges(&self, sign: f32) -> [Vec3; 4] {
        let low = self.eaves + self.span * sign;
        [
            low - self.run * sign,
            low + self.run * sign,
            self.ridge + self.top * sign,
            self.ridge - self.top * sign,
        ]
    }

    fn end(&self, sign: f32) -> [Vec3; 3] {
        let foot = self.eaves + self.run * sign;
        [
            foot + self.span * sign,
            foot - self.span * sign,
            self.ridge + self.top * sign,
        ]
    }

    fn draw(&self, batch: &mut Batch, gable: Vec3, tile: Vec3) {
        let axis = self.run.normalize();
        let rows = (self.span.length() * 3.).ceil() as u32;
        for sign in [-1., 1.] {
            let [a, b, c, d] = self.edges(sign);
            let mut last = (a, b);
            for i in 1..=rows {
                let t = i as f32 / rows as f32;
                let next = (a.lerp(d, t), b.lerp(c, t));
                batch.face(
                    [last.0, last.1, next.1, next.0],
                    tile * (0.87 + unit(i + 26) * 0.23),
                );
                last = next;
            }
            let trim = Vec3::new(0.13, 0.18, 0.13);
            batch.solid((a + b) * 0.5, self.run.abs() * 2. + trim, rgb(WOOD));
            let end = self.end(sign);
            if self.run == self.top {
                batch.face(end.map(|p| p - axis * sign * 0.48), gable);
            } else {
                batch.face(end, tile * 0.95);
                batch.solid(
                    (end[0] + end[1]) * 0.5,
                    self.span.abs() * 2. + trim,
                    rgb(WOOD),
                );
            }
        }
        batch.solid(
            self.ridge,
            self.top.abs() * 2. + Vec3::new(0.21, 0.19, 0.21),
            tile * 1.13,
        );
    }
}

impl Batch {
    fn window(&mut self, glass: &mut Self, centre: Vec3, across: Vec3, outward: Vec3, lit: bool) {
        let panel = |batch: &mut Self, x: f32, y: f32, depth: f32, w: f32, h: f32, colour: Vec3| {
            batch.solid(
                centre + across * x + Vec3::Y * y + outward * depth,
                across.abs() * w + Vec3::Y * h + outward.abs() * 0.055,
                colour,
            );
        };
        panel(self, 0., 0., 0.04, 1.48, 1.55, rgb(WOOD));
        panel(
            if lit { glass } else { self },
            0.,
            0.,
            0.08,
            1.21,
            1.3,
            if lit { Vec3::ONE } else { rgb(0x34444a) },
        );
        panel(self, 0., 0., 0.13, 0.07, 1.35, rgb(WOOD));
        panel(self, 0., 0.19, 0.13, 1.22, 0.07, rgb(WOOD));
        panel(self, 0., -0.76, 0.13, 1.62, 0.09, rgb(0xc2b996));
        for sign in [-1., 1.] {
            panel(self, sign * 0.96, 0., 0.045, 0.38, 1.45, rgb(0x385348));
        }
    }

    fn building(&mut self, b: &Building, index: u32, glass: &mut Self) {
        let Building {
            kind,
            base: p,
            size: s,
            facade,
        } = *b;
        let cap = Roof::new(b);
        if let Some(style) = facade {
            let (gable, tile) = style.draw(b, index, self, glass, cap.ridge);
            cap.draw(self, gable, tile);
            return;
        }
        let utility = matches!(kind, Kind::Garage | Kind::Workshop | Kind::Boathouse);
        let timber = matches!(kind, Kind::Shed | Kind::Boathouse | Kind::Stop);
        let paint = rgb(if timber {
            OAK
        } else if utility {
            0x9f9e94
        } else {
            [0xe2c997, 0xeee2c7, 0xbd8b67, 0xe1d7bc, 0xcdc5ad][index as usize % 5]
        });
        let roof = rgb(if utility || kind == Kind::Church {
            0x42494d
        } else {
            [0x9f482f, 0x744839, 0xb55b3e, 0x7c3a2c][index as usize % 4]
        });
        let wall = p + Vec3::Y * (s.y / 2.);
        self.solid(
            p - Vec3::Y * 0.32,
            Vec3::new(s.x + 0.35, 1.2, s.z + 0.35),
            rgb(STONE),
        );
        if kind == Kind::Stop {
            self.solid(wall + Vec3::Z * 0.68, Vec3::new(s.x, s.y, 0.13), paint);
            for end in [-1., 1.] {
                self.solid(
                    wall + Vec3::X * end * 1.67,
                    Vec3::new(0.14, s.y, s.z),
                    paint,
                );
                self.solid(
                    p + Vec3::new(end, 0.25, 0.29),
                    Vec3::new(0.19, 0.50, 0.38),
                    rgb(WOOD),
                );
            }
            self.solid(
                p + Vec3::new(0., 0.53, 0.29),
                Vec3::new(2.58, 0.13, 0.51),
                rgb(WOOD),
            );
            self.solid(
                p + Vec3::new(0.91, 1.53, 0.59),
                Vec3::new(0.61, 0.81, 0.08),
                rgb(0xe8ddba),
            );
            cap.draw(self, paint, roof);
            return;
        }
        self.solid(wall, s, paint);
        cap.draw(self, paint, roof);
        for sign in [-1., 1.] {
            for end in [-1., 1.] {
                self.solid(
                    wall + Vec3::new(sign * s.x * 0.5, 0., end * s.z * 0.5),
                    Vec3::new(0.18, s.y, 0.18),
                    rgb(WOOD),
                );
            }
            let front = p + Vec3::Z * sign * s.z * 0.5;
            if timber || utility {
                let boards = (s.x / 0.44) as usize;
                for i in 1..boards {
                    self.solid(
                        front + Vec3::new(s.x * (i as f32 / boards as f32 - 0.5), s.y * 0.5, 0.),
                        Vec3::new(0.034, s.y, 0.065),
                        paint * 0.62,
                    );
                }
                let width = if utility { s.x * 0.58 } else { s.x * 0.38 };
                self.solid(
                    front + Vec3::new(0., s.y * 0.4, sign * 0.07),
                    Vec3::new(width, s.y * 0.80, 0.1),
                    rgb(0x36453f),
                );
                self.solid(
                    front + Vec3::new(0., s.y * 0.4, sign * 0.15),
                    Vec3::new(0.09, s.y * 0.8, 0.06),
                    rgb(WOOD),
                );
                continue;
            }
            self.solid(
                front + Vec3::new(0., 1.14, sign * 0.045),
                Vec3::new(1.4, 2.28, 0.12),
                rgb(WOOD),
            );
            self.solid(
                front + Vec3::new(0., 0.16, sign * 0.3),
                Vec3::new(2., 0.32, 0.75),
                rgb(STONE),
            );
            for level in 0..if s.y > 4.5 { 2 } else { 1 } {
                let y = 1.5 + level as f32 * 2.36;
                for side in [-1., 1.] {
                    let centre = front + Vec3::new(side * s.x * 0.30, y, 0.);
                    self.window(
                        glass,
                        centre,
                        Vec3::X,
                        Vec3::Z * sign,
                        kind == Kind::LakeHouse
                            || hash(index + level + u32::from(side > 0.)) % 3 == 1,
                    );
                }
                self.window(
                    glass,
                    p + Vec3::new(sign * s.x * 0.5, y, 0.),
                    Vec3::Z,
                    Vec3::X * sign,
                    kind == Kind::LakeHouse || index % 4 == 1,
                );
            }
            if s.y > 4.5 {
                self.solid(
                    front + Vec3::Y * 2.64,
                    Vec3::new(s.x, 0.22, 0.20),
                    rgb(WOOD),
                );
                for side in [-1., 1.] {
                    self.solid(
                        front + Vec3::new(side * 1.45, s.y * 0.5, 0.),
                        Vec3::new(0.15, s.y, 0.16),
                        rgb(WOOD),
                    );
                }
            }
        }
        if !utility && !timber {
            let chimney = cap.ridge + Vec3::new(s.x * 0.28, 0., 0.76);
            self.solid(chimney, Vec3::new(0.83, 2.15, 0.76), rgb(0x895037));
            self.solid(chimney + Vec3::Y, Vec3::new(1., 0.2, 0.9), rgb(STONE));
        }
        if kind == Kind::Church {
            let tower = p + Vec3::X * 4.;
            self.solid(tower + Vec3::Y * 6.5, Vec3::new(5., 13., 5.), paint);
            for dir in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
                let at = tower + Vec3::Y * 13. + dir * 2.85;
                let across = dir.cross(Vec3::Y) * 2.85;
                self.face([at - across, at + across, tower + Vec3::Y * 22.], roof);
            }
        }
    }
}

pub(super) fn plank(grid: &TerrainGrid, water: f32, i: u32) -> Vec3 {
    let bank = Vec2::new(1760., 2388.);
    let deck = ground(grid, bank) + Vec3::Y * 0.20;
    let grade = ((i as f32 - 12.) / 30.).clamp(0., 1.);
    deck - Vec3::Z * (0.245 * i as f32) - Vec3::Y * (deck.y - water - 0.54) * grade
}

fn waterfront(batch: &mut Batch, grid: &TerrainGrid, water: f32) {
    for i in 0..55 {
        let p = plank(grid, water, i);
        batch.solid(
            p,
            Vec3::new(2.4, 0.12, 0.23),
            rgb(OAK) * (0.76 + 0.4 * unit(i)),
        );
        if i % 12 == 0 || i == 54 {
            for side in [-1., 1.] {
                batch.solid(
                    p + Vec3::new(1.1 * side, -0.78, 0.),
                    Vec3::new(0.19, 2.6, 0.19),
                    rgb(WOOD),
                );
            }
        }
    }
    let skiff = Vec3::new(1762.3, water + 0.07, -2399.);
    let lengths = [(-2.2, 0.08), (-1.2, 0.72), (1.1, 0.7), (1.95, 0.48)];
    for pair in lengths.windows(2) {
        let [(a, w), (b, v)] = [pair[0], pair[1]];
        let rim = |z: f32, x: f32| skiff + Vec3::new(x, 0.35, z);
        batch.face([rim(a, -w), rim(a, w), rim(b, v), rim(b, -v)], rgb(WOOD));
        for sign in [-1., 1.] {
            batch.face(
                [
                    rim(a, w * sign),
                    rim(b, v * sign),
                    rim(b, v * sign * 0.6) - Vec3::Y * 0.5,
                    rim(a, w * sign * 0.6) - Vec3::Y * 0.5,
                ],
                rgb(0x335956),
            );
        }
    }
    for z in [-1., 0., 1.] {
        batch.solid(
            skiff + Vec3::new(0., 0.39, z),
            Vec3::new(1.33, 0.07, 0.22),
            rgb(0xc29463),
        );
    }
    // Survey the low bank for irregular reed beds and boulders.
    for id in 0..8000 {
        let p = Vec2::new(1680. + unit(id) * 205., 2320. + unit(id ^ 0x4567) * 130.);
        let foot = ground(grid, p);
        if (p.x - 1760.).abs() < 4. || foot.y < water - 0.23 || foot.y > water + 0.25 {
            continue;
        }
        if id % 5 == 0 {
            let r = 0.24 + unit(id ^ 52) * 0.52;
            batch.crown(
                foot - Vec3::Y * r * 0.35,
                r,
                r * 0.89,
                rgb(0x827a68),
                6,
                true,
            );
        } else {
            for i in 0..7 {
                let a = foot + Vec3::new(unit(i * 37 + id) - 0.5, -0.16, unit(i * 91 + id) - 0.5);
                let b = a + Vec3::new(0.12, 0.6 + unit(id ^ i) * 0.67, 0.09);
                batch.face(
                    [a - Vec3::X * 0.06, a + Vec3::X * 0.06, b],
                    rgb(0xa3984c) * (0.62 + unit(i) * 0.45),
                );
            }
        }
    }
}

pub(super) fn spawn(
    world: &Landscape,
    grid: &TerrainGrid,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    matte: &Handle<StandardMaterial>,
) {
    let mut village = Batch::default();
    let mut glass = Batch::default();
    for (index, b) in world.buildings.iter().enumerate() {
        village.building(b, index as u32, &mut glass);
        if matches!(
            b.kind,
            Kind::LakeHouse | Kind::Inn | Kind::Shop | Kind::Workshop
        ) {
            commands.spawn((
                Name::new("Porch lantern"),
                PointLight {
                    color: Color::srgb(1., 0.74, 0.43),
                    intensity: 18_000.,
                    range: 11.,
                    ..default()
                },
                Transform::from_translation(b.base + Vec3::new(0., 2.72, -b.size.z * 0.5 - 0.74)),
            ));
        }
    }
    waterfront(&mut village, grid, world.water);
    yard(&mut village, &mut glass, grid, world.water, commands);
    let mut roads = super::roads::build(world, grid, &mut village);
    super::yards::draw(world, grid, &mut village, &mut roads, &mut glass, commands);
    let warm = materials.add(warm_glass());
    commands.spawn((
        Name::new("Waldbrück windows"),
        Mesh3d(meshes.add(glass.finish())),
        MeshMaterial3d(warm),
    ));
    commands.spawn((
        Name::new("Waldbrück buildings and landing"),
        Mesh3d(meshes.add(village.finish())),
        MeshMaterial3d(matte.clone()),
        ExposedSurface::Draining,
    ));
    commands.spawn((
        Name::new("Village roads and forest paths"),
        Mesh3d(meshes.add(roads.finish())),
        MeshMaterial3d(matte.clone()),
        ExposedSurface::Puddles,
    ));
}

fn warm_glass() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.99, 0.82, 0.48),
        emissive: LinearRgba::rgb(1.45, 0.64, 0.18),
        ..default()
    }
}

impl Landscape {
    pub(in crate::training::m01) fn add_roofs(&self, triangles: &mut Vec<[Vec3; 3]>) {
        for b in &self.buildings {
            let roof = Roof::new(b);
            for sign in [-1., 1.] {
                let [a, b, c, d] = roof.edges(sign);
                triangles.extend([[a, b, c], [a, c, d]]);
                if roof.top != roof.run {
                    triangles.push(roof.end(sign));
                }
            }
            if b.kind == Kind::Church {
                let tower = b.base + Vec3::X * 4.;
                for dir in [Vec3::X, Vec3::Z, -Vec3::X, -Vec3::Z] {
                    let at = tower + Vec3::Y * 13. + dir * 2.85;
                    let across = dir.cross(Vec3::Y) * 2.85;
                    triangles.push([at - across, at + across, tower + Vec3::Y * 22.]);
                }
            }
        }
    }
}

pub(super) fn headquarters(
    site: &Blockout,
    roof: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    matte: &Handle<StandardMaterial>,
) {
    use super::super::blockout::Facade;
    let glazing = materials.add(warm_glass());
    // Keep the four sides independent so that exterior beams, windows
    // and shutters follow the same camera cut as their supporting wall.
    let mut facade = |side, trim: Batch, glass: Batch| {
        commands.spawn((
            Name::new("Headquarters joinery"),
            side,
            Mesh3d(meshes.add(trim.finish())),
            MeshMaterial3d(matte.clone()),
            ExposedSurface::Draining,
        ));
        commands.spawn((
            Name::new("Headquarters glazing"),
            side,
            Mesh3d(meshes.add(glass.finish())),
            MeshMaterial3d(glazing.clone()),
        ));
    };
    let mut tiles = Batch::default();
    let centre = site.centre;
    let h = site.wall_height;
    let half = (site.size + Vec2::splat(super::super::blockout::WALL_DEPTH)) * 0.5;
    let eaves = centre + Vec3::Y * (h + 0.075);
    let ridge = eaves + Vec3::Y * 1.55;
    let width = site.size.x + 0.76;
    for sign in [-1., 1.] {
        let mut trim = Batch::default();
        let mut glass = Batch::default();
        let wall = centre + Vec3::Z * half.y * sign;
        for x in [-3.65, 0., 3.65] {
            trim.window(
                &mut glass,
                wall + Vec3::new(x, 1.58, 0.),
                Vec3::X,
                Vec3::Z * sign,
                x != 0. || sign < 0.,
            );
        }
        for x in [-half.x, -1.81, 1.81, half.x] {
            trim.solid(
                wall + Vec3::new(x, h * 0.5, 0.),
                Vec3::new(0.17, h, 0.19),
                rgb(WOOD),
            );
        }
        for (y, height, color) in [(0.12, 0.35, STONE), (2.69, 0.17, WOOD), (3., 0.17, WOOD)] {
            trim.solid(
                wall + Vec3::Y * y,
                Vec3::new(width - 0.38, height, 0.21),
                rgb(color),
            );
        }
        facade(
            if sign > 0. {
                Facade::South
            } else {
                Facade::North
            },
            trim,
            glass,
        );
        let mut trim = Batch::default();
        let mut glass = Batch::default();
        let end = centre + Vec3::X * sign * half.x;
        for z in [-2.48, 2.48] {
            trim.window(
                &mut glass,
                end + Vec3::new(0., 1.54, z),
                Vec3::Z,
                Vec3::X * sign,
                z < 0.,
            );
        }
        trim.solid(
            end + Vec3::Y * 2.72,
            Vec3::new(0.20, 0.18, site.size.y + 0.32),
            rgb(WOOD),
        );
        let edge = eaves + Vec3::Z * sign * (site.size.y / 2. + 0.38);
        tiles.solid(edge, Vec3::new(width, 0.18, 0.15), rgb(0x4a4036));
        for j in 0..16 {
            let row = edge.lerp(ridge, j as f32 / 16.);
            let upper = edge.lerp(ridge, (j + 1) as f32 / 16.);
            let x = Vec3::X * sign * (width * 0.5);
            tiles.face(
                [row - x, row + x, upper + x, upper - x],
                rgb(0x893825) * (0.74 + unit(j + 19) * 0.4),
            );
            tiles.solid(row, Vec3::new(width, 0.062, 0.075), rgb(0x713220));
        }
        tiles.solid(
            eaves + Vec3::X * sign * width * 0.5,
            Vec3::new(0.09, 0.24, site.size.y + 0.76),
            rgb(WOOD),
        );
        for z in [-2.0_f32, 0., 2.] {
            let height = 1.54 * (1. - z.abs() / (site.size.y * 0.5 + 0.38));
            tiles.solid(
                eaves + Vec3::new(sign * width * 0.5, height * 0.5, z),
                Vec3::new(0.1, height, 0.13),
                rgb(WOOD),
            );
        }
        if sign > 0. {
            for jamb in [-1., 1.] {
                trim.solid(
                    centre + Vec3::new(half.x, 1.17, jamb),
                    Vec3::new(0.18, 2.34, 0.17),
                    rgb(WOOD),
                );
            }
        }
        facade(
            if sign > 0. {
                Facade::East
            } else {
                Facade::West
            },
            trim,
            glass,
        );
    }
    let chimney = ridge + Vec3::new(-3.5, 0., 0.79);
    tiles.solid(ridge, Vec3::new(width + 0.12, 0.17, 0.23), rgb(0x9f4832));
    tiles.solid(chimney, Vec3::new(0.78, 2.42, 0.65), rgb(0x87492f));
    tiles.solid(
        chimney + Vec3::Y * 1.18,
        Vec3::new(0.96, 0.22, 0.86),
        rgb(STONE),
    );
    commands.spawn((
        Name::new("Headquarters roof fittings"),
        Mesh3d(meshes.add(tiles.finish())),
        MeshMaterial3d(matte.clone()),
        ExposedSurface::Draining,
        ChildOf(roof),
    ));
}

const BENCH: Vec2 = Vec2::new(1774., 2387.);
const RAIL: Vec2 = Vec2::new(1767.5, 2387.);
const VAN: Vec2 = Vec2::new(1782.5, 2376.4);

pub(super) fn reserve_yard(world: &mut Landscape) {
    world.add_bounds(BENCH, Vec2::new(1.21, 0.33));
    world.add_bounds(RAIL, Vec2::new(3.05, 0.06));
    world.add_bounds(VAN, Vec2::new(2.25, 0.96));
}

fn yard(
    batch: &mut Batch,
    glass: &mut Batch,
    grid: &TerrainGrid,
    water: f32,
    commands: &mut Commands,
) {
    let bench = ground(grid, BENCH);
    let fence = ground(grid, RAIL);
    for x in [-0.85, 0.85] {
        batch.solid(
            bench + Vec3::new(x, 0.2, 0.),
            Vec3::new(0.16, 0.47, 0.56),
            rgb(STONE),
        );
        batch.solid(
            bench + Vec3::new(x, 0.66, 0.23),
            Vec3::new(0.1, 0.76, 0.1),
            rgb(WOOD),
        );
    }
    for i in 0..3 {
        batch.solid(
            bench + Vec3::new(0., 0.47, 0.17 * i as f32 - 0.2),
            Vec3::new(2.42, 0.09, 0.15),
            rgb(OAK),
        );
        batch.solid(
            bench + Vec3::new(0., 0.68 + 0.14 * i as f32, 0.19),
            Vec3::new(2.42, 0.12, 0.06),
            rgb(OAK),
        );
    }
    for i in -2..=2 {
        batch.solid(
            fence + Vec3::new(i as f32 * 1.5, 0.44, 0.),
            Vec3::new(0.13, 1.14, 0.13),
            rgb(WOOD),
        );
    }
    for y in [0.42, 0.83] {
        batch.solid(
            fence + Vec3::new(0., y, 0.075),
            Vec3::new(6., 0.14, 0.09),
            rgb(OAK),
        );
    }
    let pier = plank(grid, water, 48) + Vec3::X * (-1.1);
    batch.solid(pier + Vec3::Y * 0.98, Vec3::new(0.11, 2., 0.11), rgb(WOOD));
    batch.solid(
        pier + Vec3::Y * 2.36,
        Vec3::new(0.38, 0.1, 0.38),
        rgb(0x294338),
    );
    glass.solid(
        pier + Vec3::Y * 2.13,
        Vec3::new(0.24, 0.39, 0.24),
        Vec3::ONE,
    );
    commands.spawn((
        Name::new("Landing light"),
        PointLight {
            intensity: 22_000.,
            range: 10.,
            color: Color::srgb(1., 0.77, 0.45),
            ..default()
        },
        Transform::from_translation(pier + Vec3::Y * 2.13),
    ));

    for j in 0..6500 {
        let p = Vec2::new(1718. + unit(j) * 110., 2350. + unit(j ^ 0x7044) * 50.);
        let at = ground(grid, p);
        if at.y < water + 0.08 || at.y > water + 12. || (p.x - 1760.).abs() < 1.65 {
            continue;
        }
        let edge = (p.y - 2380.).abs();
        let meadow = at.y > water + 5. && p.y < 2366.;
        let shoreline = at.y < water + 0.48 && p.y > 2384.;
        let near_house = (p.x - 1772.).abs() < 6.1 && (4.6..5.5).contains(&edge);
        if !(meadow || shoreline || near_house) {
            continue;
        }
        let color = rgb([0x768739, 0x736932, 0x827338, 0x586636][j as usize % 4]);
        if j % 13 == 0 && !shoreline {
            for sub in 0..4 {
                let a = at + Vec3::new(unit(j ^ sub) - 0.5, -0.22, unit(j ^ sub ^ 12) - 0.5);
                batch.crown(
                    a,
                    0.38 + unit(j) * 0.27,
                    0.68 + unit(j ^ 7) * 0.69,
                    color * 0.67,
                    6,
                    true,
                );
            }
        }
        for k in 0..11 {
            let a = at + Vec3::new(unit(j ^ k) - 0.5, -0.07, unit(j ^ k ^ 40) - 0.5) * 0.69;
            let tip = a + Vec3::new(0.11, 0.15 + unit(j * 17 + k) * 0.34, 0.045);
            let width = if k % 2 == 1 { Vec3::Z } else { Vec3::X } * 0.048;
            batch.face(
                [a - width, a + width, tip],
                color * (0.7 + unit(j + k) * 0.66),
            );
        }
    }
    service_van(batch, ground(grid, VAN));
}

// Original non-interactive service vehicle, intentionally free of logos.
fn service_van(batch: &mut Batch, p: Vec3) {
    let paint = rgb(0x527677);
    let trim = rgb(0x282b29);
    let pane = rgb(0x233442);
    let cream = rgb(0xe1d6b8);
    batch.solid(p + Vec3::Y * 0.8, Vec3::new(4.34, 0.82, 1.83), paint);
    batch.solid(
        p + Vec3::new(-0.56, 1.49, 0.),
        Vec3::new(3.17, 1.02, 1.82),
        cream,
    );
    batch.solid(
        p + Vec3::new(1.43, 1.46, 0.),
        Vec3::new(0.94, 0.76, 1.76),
        pane,
    );
    batch.solid(
        p + Vec3::new(-0.1, 1.93, 0.),
        Vec3::new(4.12, 0.17, 1.86),
        cream,
    );
    for side in [-1., 1.] {
        batch.solid(
            p + Vec3::new(0., 1.1, side * 0.92),
            Vec3::new(4.35, 0.1, 0.05),
            cream,
        );
        batch.solid(
            p + Vec3::new(1.37, 1.51, side * 0.89),
            Vec3::new(0.86, 0.6, 0.04),
            pane,
        );
        batch.solid(
            p + Vec3::new(1.89, 1.51, side * 0.87),
            Vec3::new(0.10, 0.69, 0.08),
            cream,
        );
        batch.solid(
            p + Vec3::new(2.18, 0.81, side * 0.66),
            Vec3::new(0.09, 0.22, 0.37),
            cream,
        );
        batch.solid(
            p + Vec3::new(2.17 * side, 0.48, 0.),
            Vec3::new(0.16, 0.19, 1.92),
            trim,
        );
        for x in [-1.41, 1.4] {
            let hub = p + Vec3::new(x, 0.36, side * 0.94);
            for j in 0..12 {
                let point = |k: u32| {
                    let (s, c) = (k as f32 * std::f32::consts::TAU / 12.).sin_cos();
                    hub + Vec3::new(s, c, 0.) * 0.365
                };
                let a = point(j);
                let b = point(j + 1);
                let inset = Vec3::Z * side * 0.23;
                batch.face([a, b, b - inset, a - inset], trim);
                batch.face([a, b, hub], trim);
            }
            batch.solid(hub, Vec3::new(0.26, 0.26, 0.07), rgb(STONE));
        }
    }
    batch.solid(
        p + Vec3::new(2.19, 0.81, 0.),
        Vec3::new(0.07, 0.29, 0.83),
        trim,
    );
}

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;
    use houses::Facade::*;

    #[test]
    fn cottage_roofs_shelter_both_gables_and_hips() {
        let (mut grid, _) = decode(WORLD_TERRAIN).unwrap();
        let site = Blockout::world(&mut grid).unwrap();
        let world = site.landscape.as_ref().unwrap();
        let mut shelter = Vec::new();
        world.add_roofs(&mut shelter);
        for (style, count) in [
            (Fieldstone, 6),
            (StoneAndTimber, 6),
            (Brick, 4),
            (Limewash, 4),
            (Fachwerk, 5),
        ] {
            let homes: Vec<_> = world
                .buildings
                .iter()
                .filter(|b| b.facade == Some(style))
                .collect();
            assert_eq!(homes.len(), count);
            for home in homes {
                let roof = Roof::new(home);
                assert_eq!(roof.top != roof.run, matches!(style, Brick | Limewash));
                let mut mesh = Batch::default();
                roof.draw(&mut mesh, Vec3::ONE, Vec3::ONE);
                let covered = shelter
                    .iter()
                    .filter(|tri| {
                        tri.iter().all(|p| {
                            let d = (*p - roof.eaves).xz().abs();
                            d.x < 6. && d.y < 5.
                        })
                    })
                    .map(|tri| {
                        let [a, b, c] = *tri;
                        let area = (b - a).cross(c - a).y * 0.5;
                        assert!(area > 0.);
                        for p in tri {
                            assert!(mesh.positions.contains(&p.to_array()));
                        }
                        area
                    })
                    .sum::<f32>();
                assert!((covered - 4. * roof.run.length() * roof.span.length()).abs() < 0.02);
            }
        }
    }
}
