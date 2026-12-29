//! Original modular buildings, road strips and waterfront dressing.
use super::*;

mod inside;
mod roofline;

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
            Kind::FillingStation => 0.38,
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

    fn draw(&self, batch: &mut Batch, roofs: &mut Batch, gable: Vec3, tile: Vec3) {
        let axis = self.run.normalize();
        let rows = (self.span.length() * 3.).ceil() as u32;
        for sign in [-1., 1.] {
            let [a, b, c, d] = self.edges(sign);
            let mut last = (a, b);
            for i in 1..=rows {
                let t = i as f32 / rows as f32;
                let next = (a.lerp(d, t), b.lerp(c, t));
                roofs.face(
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
                roofs.face(end, tile * 0.95);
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
    // Vertex alpha records room occupancy. All exterior panes stay opaque.
    pub(super) fn pane(
        &mut self,
        centre: Vec3,
        across: Vec3,
        outward: Vec3,
        w: f32,
        h: f32,
        lit: bool,
    ) {
        let a = across * w * 0.5;
        let b = Vec3::Y * h * 0.5;
        let mut corners = [
            centre - a - b,
            centre + a - b,
            centre + a + b,
            centre - a + b,
        ];
        if a.cross(b).dot(outward) < 0. {
            corners.swap(0, 1);
            corners.swap(2, 3);
        }
        let first = self.colors.len();
        self.face(corners, Vec3::ONE);
        for (color, p) in self.colors[first..].iter_mut().zip(corners) {
            let tint = if p.y > centre.y {
                Vec3::new(1.04, 1.15, 1.19)
            } else {
                Vec3::new(0.47, 0.48, 0.41)
            };
            // The blue channel selects the curtain style in glass.wesl.
            let style = unit(
                centre.x.to_bits()
                    ^ centre.y.to_bits().rotate_left(7)
                    ^ centre.z.to_bits().rotate_left(13),
            );
            *color = tint.with_z(style).extend(f32::from(lit)).to_array();
        }
    }

    // Office and village glazing share an atlas convention. Small
    // lantern housings in this batch do not receive room interiors.
    fn windows(self) -> Mesh {
        let (quads, extra) = self.positions.as_chunks::<4>();
        assert!(extra.is_empty());
        let uv = quads
            .iter()
            .flat_map(|q| {
                if q[2][1] - q[0][1] > 1. {
                    [[0f32, 0.], [1., 0.], [1., 1.], [0., 1.]]
                } else {
                    [[-1., -1.]; 4]
                }
            })
            .collect::<Vec<_>>();
        self.finish()
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    }

    fn window(&mut self, glass: &mut Self, centre: Vec3, across: Vec3, outward: Vec3, lit: bool) {
        let panel = |batch: &mut Self, x: f32, y: f32, depth: f32, w: f32, h: f32, colour: Vec3| {
            batch.solid(
                centre + across * x + Vec3::Y * y + outward * depth,
                across.abs() * w + Vec3::Y * h + outward.abs() * 0.055,
                colour,
            );
        };
        panel(self, 0., 0., 0.04, 1.48, 1.55, rgb(WOOD));
        glass.pane(centre + outward * 0.108, across, outward, 1.21, 1.3, lit);
        panel(self, 0., 0., 0.13, 0.07, 1.35, rgb(WOOD));
        panel(self, 0., 0.19, 0.13, 1.22, 0.07, rgb(WOOD));
        panel(self, 0., -0.76, 0.13, 1.62, 0.09, rgb(0xc2b996));
        for sign in [-1., 1.] {
            let x = sign * 0.96;
            panel(self, x, 0., 0.045, 0.42, 1.45, rgb(0x20332c));
            for j in 0..4 {
                panel(
                    self,
                    x + (j as f32 - 1.5) * 0.099,
                    0.,
                    0.08,
                    0.093,
                    1.42,
                    rgb(0x466456) * (0.86 + 0.28 * unit(j + 23)),
                );
            }
            for y in [-0.49, 0.49] {
                panel(self, x, y, 0.11, 0.42, 0.084, rgb(0x3c5445));
                panel(self, x - sign * 0.097, y, 0.14, 0.23, 0.036, rgb(0x2a2923));
                panel(self, x - sign * 0.205, y, 0.15, 0.036, 0.101, rgb(0x35342b));
            }
        }
    }

    fn building(&mut self, b: &Building, index: u32, glass: &mut Self, roofs: &mut Self) {
        let Building {
            kind,
            base: p,
            size: s,
            facade,
        } = *b;
        let cap = Roof::new(b);
        if let Some(style) = facade {
            let (gable, tile) = style.draw(b, index, self, glass, cap.ridge);
            cap.draw(self, roofs, gable, tile);
            cap.details(b, self, roofs, glass, tile);
            return;
        }
        if matches!(kind, Kind::Shop | Kind::Bakery | Kind::FillingStation) {
            let (paint, tile) = storefronts::building(b, self, glass);
            cap.draw(self, roofs, paint, tile);
            cap.details(b, self, roofs, glass, tile);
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
            cap.draw(self, roofs, paint, roof);
            return;
        }
        self.solid(wall, s, paint);
        cap.draw(self, roofs, paint, roof);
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

pub(super) fn silhouette(batch: &mut Batch, b: &Building) {
    let wall = rgb(if matches!(b.kind, Kind::Boathouse | Kind::Shed) {
        0x704932
    } else {
        0xc7ad82
    });
    batch.solid(b.base + Vec3::Y * b.size.y * 0.5, b.size, wall);
    let roof = Roof::new(b);
    for side in [-1., 1.] {
        batch.face(roof.edges(side), rgb(0x8a3f2a));
        batch.face(roof.end(side), wall);
    }
}

pub(super) fn plank(grid: &TerrainGrid, water: f32, i: u32) -> Vec3 {
    let bank = Vec2::new(1760., 2388.);
    let deck = ground(grid, bank) + Vec3::Y * 0.20;
    let grade = ((i as f32 - 12.) / 30.).clamp(0., 1.);
    deck - Vec3::Z * (0.245 * i as f32) - Vec3::Y * (deck.y - water - 0.54) * grade
}

pub(super) fn spawn(
    world: &Landscape,
    grid: &TerrainGrid,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    let mut village = Batch::default();
    let mut roofs = Batch::default();
    let mut glass = Batch::default();
    for (index, b) in world.buildings.iter().enumerate() {
        village.building(b, index as u32, &mut glass, &mut roofs);
        if matches!(
            b.kind,
            Kind::LakeHouse | Kind::Inn | Kind::Shop | Kind::Bakery | Kind::Workshop
        ) {
            commands.spawn((
                Name::new("Porch lantern"),
                OutdoorLamp(18_000.),
                PointLight {
                    color: Color::srgb(1., 0.74, 0.43),
                    intensity: 0.,
                    range: 11.,
                    ..default()
                },
                Transform::from_translation(
                    b.base
                        + Vec3::new(
                            0.,
                            2.36,
                            if matches!(b.kind, Kind::Shop | Kind::Bakery) {
                                b.size.z * 0.5 + 0.74
                            } else {
                                -b.size.z * 0.5 - 0.74
                            },
                        ),
                ),
            ));
        }
    }
    storefronts::signs(world, &mut village, commands, meshes, finishes);
    forecourt::draw(world, &mut village, commands, meshes, materials);
    super::landing::spawn(grid, world.water, commands, meshes, materials, finishes);
    super::shore::spawn(grid, world, commands, meshes, materials, finishes);
    let shrubs = yard(&mut village, &mut glass, grid, world.water, commands);
    commands.spawn((
        Name::new("Lakeside shrubs"),
        Mesh3d(meshes.add(shrubs.finish())),
        MeshMaterial3d(finishes.leaves.clone()),
        crate::environment::vegetation::Plant,
    ));
    let mut roads = roads::build(world, grid, &mut village);
    yards::draw(world, grid, &mut village, &mut roads, &mut glass, commands);
    let roads::Roads {
        track,
        mut verge,
        asphalt,
        setts,
        slabs,
    } = roads;
    for (name, surface, finish) in [
        ("Bound asphalt", asphalt, &finishes.asphalt),
        ("Waldbrück stone setts", setts, &finishes.setts),
        ("Waldbrück flagstones", slabs, &finishes.slabs),
    ] {
        for mesh in sectors::split(surface.finish()) {
            commands.spawn((
                Name::new(name),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(finish.clone()),
                ExposedSurface::Puddles,
            ));
        }
    }
    super::roads::approach(&mut verge, grid, VAN);
    let mut gravel = materials.get(&finishes.gravel).expect("M01 gravel").clone();
    gravel.alpha_mode = AlphaMode::Blend;
    let verge_material = materials.add(gravel);
    for mesh in sectors::split(verge.textured(Finish::Track)) {
        commands.spawn((
            Name::new("Road verges and trampled ground"),
            Mesh3d(meshes.add(mesh)),
            MeshMaterial3d(verge_material.clone()),
            ExposedSurface::Draining,
            bevy::light::NotShadowCaster,
        ));
    }
    let mut body = Batch::default();
    let mut panes = Batch::default();
    super::parking::draw(world, grid, &mut body, &mut panes);
    super::van::draw(&mut body, &mut panes, ground(grid, VAN));
    let vehicle = |perceptual_roughness| StandardMaterial {
        perceptual_roughness,
        double_sided: true,
        cull_mode: None,
        ..default()
    };
    let paint = materials.add(vehicle(0.49));
    for (name, source, material, exposure) in [
        (
            "Parked vehicle bodies",
            body.finish(),
            &paint,
            ExposedSurface::Draining,
        ),
        (
            "Waldbrück buildings",
            village.textured(Finish::Lime),
            &finishes.plaster,
            ExposedSurface::Draining,
        ),
        (
            "Waldbrück pitched roofs",
            roofs.textured(Finish::Roof),
            &finishes.tile,
            ExposedSurface::Draining,
        ),
        (
            "Village roads and forest paths",
            track.textured(Finish::Track),
            &finishes.gravel,
            ExposedSurface::Puddles,
        ),
    ] {
        for mesh in sectors::split(source) {
            commands.spawn((
                Name::new(name),
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
                exposure,
            ));
        }
    }
    for (name, source, material, kind) in [
        (
            "Parked vehicle windows",
            panes.finish(),
            materials.add(vehicle(0.19)),
            Glazing::Vehicle,
        ),
        (
            "Waldbrück windows",
            glass.windows(),
            materials.add(warm_glass()),
            Glazing::Village,
        ),
    ] {
        for mesh in sectors::split(source) {
            commands.spawn((
                Name::new(name),
                kind,
                Mesh3d(meshes.add(mesh)),
                MeshMaterial3d(material.clone()),
            ));
        }
    }
}

#[derive(Component, Clone, Copy)]
pub(in crate::training::m01) enum Glazing {
    Village,
    Office,
    Vehicle,
    Lamp,
}

#[derive(Component)]
pub(in crate::training::m01) struct OutdoorLamp(pub(in crate::training::m01) f32);

impl Glazing {
    pub(super) fn emission(self, dusk: f32, office: bool) -> LinearRgba {
        match self {
            Self::Vehicle => LinearRgba::BLACK,
            Self::Lamp => LinearRgba::rgb(14. * dusk, 7. * dusk, 3. * dusk),
            Self::Office if !office => LinearRgba::BLACK,
            _ => LinearRgba::rgb(1.27 * dusk, 0.62 * dusk, 0.23 * dusk),
        }
    }
}

fn warm_glass() -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(0.28, 0.35, 0.39),
        perceptual_roughness: 0.27,
        ..default()
    }
}

pub(super) fn office_powered(squad: &super::super::Squad) -> bool {
    squad
        .mission
        .documents
        .contains(&super::super::interaction::Action::Lease)
        && !squad.premises.lights_off
}

pub(in crate::training::m01) fn window_lights(
    weather: Res<crate::environment::Weather>,
    squad: Res<super::super::Squad>,
    windows: Query<(&Glazing, &MeshMaterial3d<StandardMaterial>)>,
    mut lamps: Query<(&OutdoorLamp, &mut PointLight)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let dusk = 1. - weather.sample().daylight();
    let office = office_powered(&squad);
    for (lamp, mut light) in &mut lamps {
        let intensity = lamp.0 * dusk;
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
    for (kind, handle) in &windows {
        let emitted = kind.emission(dusk, office);
        if materials.get(handle).is_some_and(|m| m.emissive != emitted)
            && let Some(mut m) = materials.get_mut(handle)
        {
            m.emissive = emitted;
        }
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
            roof.dormer_cover(b, triangles);
            if b.kind == Kind::FillingStation {
                let [a, b, c, d] = forecourt::canopy(b);
                triangles.extend([[a, b, c], [a, c, d]]);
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

// Made to the same ridge and eaves as the rain and cutaway geometry.
// Every board ends at the rake. Narrow dark gaps reveal the backing.
fn gable(batch: &mut Batch, foot: Vec3, span: f32, sign: f32) {
    let out = Vec3::X * sign;
    let p = |across: f32, y: f32, depth: f32| foot + Vec3::Z * across + Vec3::Y * y + out * depth;
    let rise = |z: f32| 1.55 * (1. - z.abs() / span);
    let mut panel = |a: f32, b: f32, depth: f32, tint: Vec3| {
        let mut face = [
            p(a, 0., depth),
            p(a, rise(a), depth),
            p(b, rise(b), depth),
            p(b, 0., depth),
        ];
        if sign < 0. {
            face.reverse();
        }
        batch.face(face, tint);
    };
    let count = (span / 0.16).round() as u32;
    for i in 0..2 * count {
        let x = span * (i as f32 / count as f32 - 1.);
        panel(
            x + 0.004,
            x + span / count as f32 - 0.004,
            0.017,
            rgb(0x815338) * (0.64 + 0.45 * unit(313 + i)),
        );
    }
    batch.solid(foot, Vec3::new(0.12, 0.18, span * 2.), rgb(WOOD));
    for side in [-1., 1.] {
        let a = p(side * (span + 0.05), -0.08, 0.064);
        let b = p(0., 1.47, 0.064);
        let edge = Vec3::Y * 0.15;
        batch.face([a, b, b + edge, a + edge], rgb(0x432f26));
        batch.face(
            [
                a + edge,
                b + edge,
                b + edge - out * 0.1,
                a + edge - out * 0.1,
            ],
            rgb(0x604636),
        );
    }
    let vent = p(0., 0.63, 0.046);
    batch.solid(vent, Vec3::new(0.05, 0.63, 1.04), rgb(0x271e16));
    for side in [-1., 1.] {
        batch.solid(
            vent + Vec3::Z * side * 0.53,
            Vec3::new(0.12, 0.71, 0.084),
            rgb(0x513a28),
        );
        batch.solid(
            vent + Vec3::Y * side * 0.32,
            Vec3::new(0.12, 0.076, 1.14),
            rgb(0x513a28),
        );
    }
    for i in 0..6 {
        let a = vent + out * 0.031 + Vec3::Y * (i as f32 * 0.09 - 0.195);
        let b = a + out * 0.052 - Vec3::Y * 0.064;
        let z = Vec3::Z * 0.49;
        batch.face([a - z, a + z, b + z, b - z], rgb(0xa47d55));
    }
}

fn ridge_caps(batch: &mut Batch, ridge: Vec3, width: f32) {
    let count = (width / 0.38).round() as u32;
    let step = width / count as f32;
    for i in 0..count {
        let at = ridge + Vec3::X * (i as f32 * step - width * 0.5);
        let edge = |j: u32| {
            let (s, c) = (j as f32 * std::f32::consts::PI / 8.).sin_cos();
            Vec3::new(0., s - 0.09, c)
        };
        for j in 0..8 {
            let next = at + Vec3::X * (step + 0.018);
            let (a, b) = (edge(j), edge(j + 1));
            let color = rgb(0xa95536) * (0.76 + unit(217 + i) * 0.33);
            batch.face(
                [
                    at + a * 0.154,
                    next + a * 0.126,
                    next + b * 0.126,
                    at + b * 0.154,
                ],
                color,
            );
            if i == 0 || i == count - 1 {
                let (base, r) = if i == 0 { (at, 0.154) } else { (next, 0.126) };
                batch.face([base, base + a * r, base + b * r], color * 0.55);
            }
        }
    }
}

pub(super) fn chimney_stack(batch: &mut Batch, chimney: Vec3) {
    batch.solid(chimney, Vec3::new(0.75, 2.42, 0.63), rgb(0x76645a));
    for course in 0..18 {
        for (axis, depth, half) in [(Vec3::X, 0.38, 0.32), (Vec3::Z, 0.32, 0.38)] {
            for side in [-1., 1.] {
                let start =
                    chimney + Vec3::Y * (course as f32 * 0.083 - 0.32) + axis * side * depth;
                let along = Vec3::Y.cross(axis) * side;
                let mut x: f32 = -half;
                let mut j = 0;
                while x < half - 0.005 {
                    let end = (x + if j == 0 && course % 2 == 1 {
                        0.126
                    } else {
                        0.252
                    })
                    .min(half);
                    let a = start + along * (x + 0.004);
                    let b = start + along * (end - 0.004);
                    let up = Vec3::Y * 0.073;
                    batch.face(
                        [a, b, b + up, a + up],
                        rgb(0x98523a) * (0.62 + unit(course * 9 + j) * 0.44),
                    );
                    x = end;
                    j += 1;
                }
            }
        }
    }
    batch.solid(
        chimney + Vec3::Y * 1.22,
        Vec3::new(0.95, 0.13, 0.84),
        rgb(STONE),
    );
    batch.solid(
        chimney + Vec3::Y * 1.292,
        Vec3::new(0.45, 0.014, 0.32),
        rgb(0x211e19),
    );
}

pub(super) fn headquarters(
    site: &Blockout,
    roof: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    finishes: &Finishes,
) {
    use super::super::blockout::{END_WINDOWS, Facade, LONG_WINDOWS};
    let glazing = materials.add(warm_glass());
    // Keep the four sides independent so that exterior beams, windows
    // and shutters follow the same camera cut as their supporting wall.
    let mut facade = |side, trim: Batch, glass: Batch, room: Batch| {
        commands.spawn((
            Name::new("Headquarters interior woodwork"),
            side,
            Mesh3d(meshes.add(room.textured(Finish::Wood))),
            MeshMaterial3d(finishes.oak.clone()),
        ));
        commands.spawn((
            Name::new("Headquarters joinery"),
            side,
            Mesh3d(meshes.add(trim.textured(Finish::Wood))),
            MeshMaterial3d(finishes.oak.clone()),
            ExposedSurface::Draining,
        ));
        commands.spawn((
            Name::new("Headquarters glazing"),
            Glazing::Office,
            side,
            Mesh3d(meshes.add(glass.windows())),
            MeshMaterial3d(glazing.clone()),
        ));
    };
    let mut tiles = Batch::default();
    let mut joinery = Batch::default();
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
        let mut room = Batch::default();
        let outward = Vec3::Z * sign;
        inside::skirting(&mut room, wall, Vec3::X, outward, site.size.x, 0.);
        for (x, y) in LONG_WINDOWS {
            let outer = wall + Vec3::new(x, y, 0.);
            trim.window(&mut glass, outer, Vec3::X, outward, true);
            inside::window(&mut room, &mut glass, outer, Vec3::X, outward);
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
            room,
        );
        let mut trim = Batch::default();
        let mut glass = Batch::default();
        let end = centre + Vec3::X * sign * half.x;
        let mut room = Batch::default();
        let outward = Vec3::X * sign;
        inside::skirting(
            &mut room,
            end,
            Vec3::Z,
            outward,
            site.size.y,
            if sign > 0. {
                site.door_bounds().1.z
            } else {
                0.
            },
        );
        for (z, y) in END_WINDOWS {
            let outer = end + Vec3::new(0., y, z);
            trim.window(&mut glass, outer, Vec3::Z, outward, true);
            inside::window(&mut room, &mut glass, outer, Vec3::Z, outward);
        }
        trim.solid(
            end + Vec3::Y * 2.72,
            Vec3::new(0.20, 0.18, site.size.y + 0.32),
            rgb(WOOD),
        );
        let edge = eaves + Vec3::Z * sign * (site.size.y / 2. + 0.38);
        let x = Vec3::X * sign * (width * 0.5);
        tiles.face([edge - x, edge + x, ridge + x, ridge - x], rgb(0x90412c));
        joinery.solid(edge, Vec3::new(width, 0.135, 0.12), rgb(0x493a32));
        gable(&mut joinery, eaves + x, site.size.y * 0.5 + 0.38, sign);
        for corner in [-1., 1.] {
            let at = end + Vec3::Z * corner * (half.y - 0.03);
            trim.solid(at + Vec3::Y * h * 0.5, Vec3::new(0.21, h, 0.18), rgb(WOOD));
            let base = end + Vec3::Z * corner * (half.y + 1.04) * 0.5;
            trim.solid(
                base + Vec3::Y * 0.13,
                Vec3::new(0.25, 0.29, half.y - 1.04),
                rgb(STONE),
            );
        }
        if sign > 0. {
            let lamp = centre + Vec3::new(site.size.x / 2. + 0.32, 2.45, 0.);
            for d in [-1., 1.] {
                trim.solid(
                    lamp + Vec3::Y * d * 0.117,
                    Vec3::new(0.254, 0.025, 0.254),
                    rgb(0x2d342f),
                );
                for z in [-0.089, 0.089] {
                    trim.solid(
                        lamp + Vec3::new(d * 0.089, 0., z),
                        Vec3::new(0.015, 0.22, 0.015),
                        rgb(0x2d342f),
                    );
                }
            }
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
            room,
        );
    }
    let chimney = ridge + Vec3::new(-3.5, 0., 0.79);
    let mut masonry = Batch::default();
    ridge_caps(&mut masonry, ridge, width);
    chimney_stack(&mut masonry, chimney);
    commands.spawn((
        Name::new("Headquarters fired clay ridge and chimney"),
        Mesh3d(meshes.add(masonry.textured(Finish::Lime))),
        MeshMaterial3d(finishes.plaster.clone()),
        ExposedSurface::Draining,
        ChildOf(roof),
    ));
    commands.spawn((
        Name::new("Headquarters timber gables"),
        Mesh3d(meshes.add(joinery.textured(Finish::Wood))),
        MeshMaterial3d(finishes.oak.clone()),
        ExposedSurface::Draining,
        ChildOf(roof),
    ));
    commands.spawn((
        Name::new("Headquarters roof fittings"),
        Mesh3d(meshes.add(tiles.textured(Finish::Roof))),
        MeshMaterial3d(finishes.tile.clone()),
        ExposedSurface::Draining,
        ChildOf(roof),
    ));
}

const BENCH: Vec2 = Vec2::new(1774., 2387.);
const RAIL: Vec2 = Vec2::new(1767.5, 2387.);
pub(super) const VAN: Vec2 = Vec2::new(1782.5, 2376.4);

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
) -> canopy::Surface {
    let mut shrubs = canopy::Surface::default();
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
    let pier = super::landing::lamp_post(grid, water);
    glass.solid(
        pier + Vec3::Y * 2.13,
        Vec3::new(0.24, 0.39, 0.24),
        Vec3::ONE,
    );
    commands.spawn((
        Name::new("Landing light"),
        OutdoorLamp(22_000.),
        PointLight {
            intensity: 0.,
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
            shrubs.shrub(at - Vec3::Y * 0.08, j);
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
    shrubs
}

#[cfg(test)]
mod tests {
    use super::super::super::{WORLD_TERRAIN, decode};
    use super::*;
    use houses::Facade::*;

    #[test]
    fn both_sides_of_hq_keep_outward_normals_and_independent_room_lights() {
        let mut windows = Batch::default();
        for (axis, normal, lit) in [
            (Vec3::Z, Vec3::X, true),
            (Vec3::Z, -Vec3::X, false),
            (Vec3::X, Vec3::Z, false),
            (Vec3::X, -Vec3::Z, true),
        ] {
            windows.pane(Vec3::Y * 1.5, axis, normal, 1.28, 1.4, lit);
            let last = windows.positions.len() - 4;
            assert!(Vec3::from_array(windows.normals[last]).dot(normal) > 0.999);
            assert!(
                windows.colors[last..]
                    .iter()
                    .all(|v| v[3] == f32::from(lit))
            );
            assert!(windows.positions[last][1] < windows.positions[last + 2][1]);
        }
        assert_eq!(windows.windows().count_vertices(), 16);
        assert_eq!(Glazing::Vehicle.emission(1., true), LinearRgba::BLACK);
    }

    #[test]
    fn exterior_lighting_follows_twilight_and_office_power() {
        for pane in [Glazing::Village, Glazing::Office, Glazing::Lamp] {
            assert_eq!(pane.emission(0., true), LinearRgba::BLACK);
            let dusk = pane.emission(0.5, true);
            assert!(dusk.red > 0. && dusk.red < pane.emission(1., true).red);
            assert!(dusk.red > dusk.green && dusk.green > dusk.blue);
        }
        assert_eq!(Glazing::Office.emission(1., false), LinearRgba::BLACK);
        assert_ne!(Glazing::Village.emission(1., false), LinearRgba::BLACK);
    }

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
                roof.draw(&mut Batch::default(), &mut mesh, Vec3::ONE, Vec3::ONE);
                let mut dormers = Vec::new();
                roof.dormer_cover(home, &mut dormers);
                let mut lids = Batch::default();
                roof.details(
                    home,
                    &mut Batch::default(),
                    &mut lids,
                    &mut Batch::default(),
                    Vec3::ONE,
                );
                assert_eq!(lids.indices.len(), dormers.len() * 3);
                for tri in &dormers {
                    assert!(shelter.contains(tri));
                    let [a, b, c] = *tri;
                    assert!((b - a).cross(c - a).y > 0.);
                    for p in tri {
                        assert!(lids.positions.contains(&p.to_array()));
                    }
                }
                let covered = shelter
                    .iter()
                    .filter(|tri| !dormers.contains(tri))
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
