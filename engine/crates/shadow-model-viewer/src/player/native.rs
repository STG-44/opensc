//! Original, provisional CH01 actors. All distances are in metres, facing -Z.
use super::*;
use crate::{
    motion::Pose,
    rig::{BoneDefinition, Part, Rig},
    stance::Clips,
};
use std::f32::consts::{FRAC_PI_2, TAU};

#[derive(Clone, Copy)]
pub(crate) enum Profile {
    Keller,
    Weber,
}

struct Model {
    bones: Vec<BoneDefinition>,
    parts: Vec<Part>,
}

impl Model {
    fn joint(&mut self, name: &str, parent: Option<usize>, at: Vec3) -> usize {
        let id = self.bones.len();
        self.bones.push(BoneDefinition {
            id: id as u32 + 1,
            name: name.into(),
            parent,
            bind: Transform::from_translation(at),
        });
        id
    }

    // The separate pieces on a joint share one vertex-coloured mesh.
    fn piece(&mut self, joint: usize, mesh: Mesh, center: Vec3, size: Vec3, color: u32) {
        let mut mesh = mesh.transformed_by(Transform::from_translation(center).with_scale(size));
        let tint = Color::srgb_u8((color >> 16) as u8, (color >> 8) as u8, color as u8)
            .to_linear()
            .to_f32_array();
        mesh.insert_attribute(Mesh::ATTRIBUTE_COLOR, vec![tint; mesh.count_vertices()]);
        if let Some(part) = self.parts.iter_mut().find(|part| part.bone == joint) {
            part.mesh
                .merge(&mesh)
                .expect("matching primitive attributes");
        } else {
            self.parts.push(Part {
                bone: joint,
                name: self.bones[joint].name.clone(),
                mesh,
                texture: "cloth".into(),
            });
        }
    }
    fn oval(&mut self, j: usize, p: Vec3, size: Vec3, color: u32) {
        self.piece(j, Sphere::new(0.5).mesh().uv(10, 7), p, size, color);
    }
    fn block(&mut self, j: usize, p: Vec3, size: Vec3, color: u32) {
        self.piece(j, Mesh::from(Cuboid::default()), p, size, color);
    }
}

fn rig(profile: Profile, work_jacket: bool) -> Rig {
    use bevy::math::vec3 as v;
    let mut m = Model {
        bones: vec![],
        parts: vec![],
    };
    let weber = matches!(profile, Profile::Weber);
    let (coat, trim, cloth, hair, skin) = if weber {
        (0x486579, 0x283e51, 0x574e44, 0x744427, 0xdca585)
    } else {
        (0x78805a, 0x404934, 0x3c4240, 0x403225, 0xc9906c)
    };
    let (coat, trim) = if work_jacket {
        (0xb27841, 0x5d3924)
    } else {
        (coat, trim)
    };
    let boot = 0x352b26;
    let waist = m.joint("pelvis", None, v(0., 0.94, 0.));
    m.oval(waist, Vec3::ZERO, v(0.37, 0.24, 0.26), cloth);
    let torso = m.joint("spine", Some(waist), v(0., 0.05, 0.));
    m.oval(torso, v(0., 0.23, 0.), v(0.445, 0.64, 0.32), coat);
    m.oval(torso, v(0., 0.07, 0.), v(0.41, 0.22, 0.306), coat);
    m.oval(torso, v(0., 0.012, 0.), v(0.405, 0.095, 0.305), trim);
    m.oval(torso, v(0., 0.46, 0.), v(0.275, 0.132, 0.252), trim);
    m.block(torso, v(0., 0.208, -0.151), v(0.014, 0.33, 0.019), trim);
    for side in [-1., 1.] {
        m.block(
            torso,
            v(side * 0.104, 0.284, -0.128),
            v(0.112, 0.117, 0.04),
            coat,
        );
        m.block(
            torso,
            v(side * 0.104, 0.329, -0.15),
            v(0.116, 0.025, 0.012),
            trim,
        );
    }
    if work_jacket {
        // Canvas yoke, a heavier collar, snap fasteners and patch pockets.
        m.oval(torso, v(0., 0.39, 0.), v(0.454, 0.187, 0.305), 0x98603a);
        m.oval(torso, v(0., 0.475, 0.), v(0.32, 0.144, 0.293), trim);
        for y in [0.09, 0.16, 0.23, 0.30, 0.37] {
            m.oval(torso, v(0., y, -0.164), Vec3::splat(0.017), 0xac9362);
        }
        for side in [-1., 1.] {
            m.block(
                torso,
                v(side * 0.108, 0.107, -0.114),
                v(0.13, 0.12, 0.046),
                0x9d6233,
            );
            m.block(
                torso,
                v(side * 0.108, 0.169, -0.135),
                v(0.134, 0.018, 0.017),
                trim,
            );
        }
    }
    let head = m.joint("neck", Some(torso), v(0., 0.48, -0.018));
    m.oval(head, v(0., 0.044, 0.), v(0.126, 0.16, 0.13), skin);
    m.oval(head, v(0., 0.169, -0.016), v(0.19, 0.258, 0.208), skin);
    m.oval(head, v(0., 0.222, 0.005), v(0.206, 0.178, 0.22), hair);
    m.oval(head, v(0., 0.15, 0.058), v(0.183, 0.17, 0.126), hair);
    m.oval(head, v(0., 0.14, -0.112), v(0.034, 0.054, 0.04), skin);
    for side in [-1., 1.] {
        m.oval(head, v(side * 0.092, 0.15, 0.), v(0.034, 0.064, 0.04), skin);
        m.block(
            head,
            v(side * 0.036, 0.168, -0.112),
            v(0.022, 0.009, 0.009),
            0x362929,
        );
    }
    if weber {
        m.oval(head, v(0., 0.165, 0.119), v(0.118, 0.13, 0.116), hair);
        if !work_jacket {
            m.oval(torso, v(0., 0.464, -0.025), v(0.285, 0.107, 0.29), 0xa85d39);
        }
    } else {
        m.oval(head, v(0., 0.085, -0.068), v(0.147, 0.086, 0.093), 0x694836);
    }
    for (side, sign) in [("left", -1.), ("right", 1.)] {
        let thigh = m.joint(
            &format!("{side} thigh"),
            Some(waist),
            v(sign * 0.099, 0., 0.),
        );
        m.oval(thigh, v(0., -0.189, 0.), v(0.19, 0.55, 0.223), cloth);
        let shin = m.joint(&format!("{side} shin"), Some(thigh), v(0., -0.42, 0.));
        m.oval(shin, v(0., -0.168, 0.), v(0.159, 0.48, 0.176), cloth);
        m.oval(shin, v(0., -0.348, 0.), v(0.15, 0.21, 0.17), boot);
        let foot = m.joint(&format!("{side} boot"), Some(shin), v(0., -0.414, 0.));
        m.oval(foot, v(0., -0.024, -0.059), v(0.161, 0.147, 0.31), boot);
        m.block(foot, v(0., -0.086, -0.058), v(0.14, 0.038, 0.277), 0x251e1a);
        let arm = m.joint(
            &format!("{side} sleeve"),
            Some(torso),
            v(sign * 0.223, 0.394, 0.),
        );
        m.oval(arm, v(0., -0.125, 0.), v(0.164, 0.432, 0.181), coat);
        if work_jacket {
            m.oval(arm, v(0., -0.225, 0.054), v(0.132, 0.185, 0.073), trim);
        }
        let elbow = m.joint(&format!("{side} elbow"), Some(arm), v(0., -0.303, 0.));
        m.oval(elbow, v(0., -0.112, 0.), v(0.139, 0.339, 0.164), coat);
        m.oval(elbow, v(0., -0.238, 0.), v(0.119, 0.079, 0.136), trim);
        m.oval(elbow, v(0., -0.319, 0.), v(0.088, 0.17, 0.119), skin);
    }
    let vertices = m.parts.iter().map(|p| p.mesh.count_vertices()).sum();
    let triangles = m
        .parts
        .iter()
        .filter_map(|p| p.mesh.indices())
        .map(|i| i.len() / 3)
        .sum();
    let root = Transform::from_scale(Vec3::splat(if weber { 0.953 } else { 1. }));
    Rig {
        bones: m.bones,
        parts: m.parts,
        root,
        focus: Vec3::Y * 0.89 * root.scale.y,
        vertices,
        triangles,
        armed: false,
        weapon_first_part: None,
        pack_bone_id: None,
        images: [(
            "cloth".to_string(),
            crate::asset_mesh::Texture {
                image: Image::default(),
                alpha_mode: AlphaMode::Opaque,
            },
        )]
        .into(),
    }
}

// Garments reuse the same skeleton, skin tone and materials as the
// corresponding arrival model. Only the five replaced meshes are retained.
pub(crate) fn jacket_parts(actor: &str) -> Vec<Part> {
    let profile = match actor {
        "NPC_KELLER" => Profile::Keller,
        "NPC_WEBER" => Profile::Weber,
        _ => return vec![],
    };
    rig(profile, true)
        .parts
        .into_iter()
        .filter(|part| {
            part.name == "spine" || part.name.ends_with(" sleeve") || part.name.ends_with(" elbow")
        })
        .collect()
}

// Solve the knee in the sagittal plane for each planted or swinging ankle.
// Ground clearance and stride scale together with the generated rig.
fn pose(rig: &Rig, stance: usize, gait: usize, phase: f32, stride: f32) -> Pose {
    let mut bones: Vec<_> = rig.bones.iter().map(|b| b.bind).collect();
    let prone = stance == 2;
    let speed = [0., 1., 1.35][gait];
    let cycle = TAU * phase;
    let rise = cycle.sin().powi(2) * speed;
    let hips = [0.88 + rise * 0.034, 0.60 + rise * 0.025, 0.16][stance];
    bones[0].translation.y = hips;
    bones[0].rotation = Quat::from_rotation_x(if prone { -FRAC_PI_2 } else { 0. });
    bones[1].rotation = Quat::from_rotation_y(0.095 * speed * cycle.cos())
        * Quat::from_rotation_x([-0.045 - speed * 0.09, -0.54, 0.05][stance] + 0.013 * cycle.sin());
    bones[2].rotation = Quat::from_rotation_x([0.06, 0.45, 1.15][stance]);
    for (i, s) in [(3, phase), (8, (phase + 0.5).fract())] {
        let f = s.fract();
        let t = (f - 0.5) * 2.;
        let wave = (f * TAU).cos();
        if prone {
            bones[i].rotation = Quat::from_rotation_x(0.1 * wave * speed);
            bones[i + 1].rotation = Quat::from_rotation_x(-0.12 - 0.4 * speed * wave.max(0.));
            bones[i + 2].rotation = Quat::from_rotation_x(-1.2);
            bones[i + 3].rotation = Quat::from_rotation_x(1.45 - 0.3 * speed * wave);
            bones[i + 4].rotation = Quat::from_rotation_x(1.16 + 0.55 * speed * wave);
        } else {
            // Uniform reverse travel in the support phase cancels root motion.
            let forward = stride
                * 0.25
                * if f < 0.5 {
                    1. - 4. * f
                } else {
                    -(t * TAU * 0.5).cos()
                };
            let lift = if t > 0. {
                (t * TAU * 0.5).sin() * 0.125 * speed
            } else {
                0.
            };
            let drop = hips - 0.106 - lift;
            let bend = ((drop * drop + forward * forward - 0.42 * 0.42 - 0.414 * 0.414)
                / (2. * 0.42 * 0.414))
                .clamp(-1., 1.)
                .acos();
            let tilt = forward.atan2(drop) + (0.414 * bend.sin()).atan2(0.42 + 0.414 * bend.cos());
            bones[i].rotation = Quat::from_rotation_x(tilt);
            bones[i + 1].rotation = Quat::from_rotation_x(-bend);
            bones[i + 2].rotation = Quat::from_rotation_x(bend - tilt);
            bones[i + 3].rotation = Quat::from_rotation_x(-0.1 - 0.38 * wave * speed);
            bones[i + 4].rotation = Quat::from_rotation_x(0.25 + 0.32 * speed);
        }
    }
    Pose {
        bones,
        root: Vec3::NEG_Z * stride * phase,
    }
}

// Follow the animated support leg, including its forward reach and rig scale.
pub(crate) fn planted_boot(actor: &Player, right: bool) -> Vec3 {
    let bones = &actor.playback.pose.bones;
    let thigh = if right { 8 } else { 3 };
    let boot = actor.transform() * bones[0] * bones[thigh] * bones[thigh + 1] * bones[thigh + 2];
    boot.transform_point(Vec3::new(0., -0.105, -0.058))
}

fn motion(rig: &Rig) -> (Vec<Clip>, Clips) {
    let mut clips = Vec::new();
    for stance in 0..3 {
        for gait in 0..3 {
            let seconds = [2.8, 0.87, 0.62][gait];
            let stride = [[0., 1.26, 1.98], [0., 0.86, 1.05], [0., 0.38, 0.48]][stance][gait];
            let name = format!(
                "{}-{}",
                ["upright", "low", "prone"][stance],
                ["rest", "walk", "run"][gait]
            );
            clips.push(Clip {
                name,
                fps: 24. / seconds,
                frames: (0..=24)
                    .map(|i| pose(rig, stance, gait, i as f32 / 24., stride))
                    .collect(),
            });
        }
    }
    let mut transition = [[None; 3]; 3];
    for (from, row) in transition.iter_mut().enumerate() {
        for (to, slot) in row.iter_mut().enumerate() {
            if from == to {
                continue;
            }
            *slot = Some(clips.len());
            let mut frames = vec![pose(rig, from, 0, 0., 0.)];
            if from.abs_diff(to) == 2 {
                frames.push(pose(rig, 1, 0, 0., 0.));
            }
            frames.push(pose(rig, to, 0, 0., 0.));
            clips.push(Clip {
                name: format!("posture-{from}-{to}"),
                frames,
                fps: 2.5,
            });
        }
    }
    (
        clips,
        Clips {
            idle: [0, 3, 6],
            walk: [1, 4, 7],
            run: [2, 5, 8],
            transition,
            rifle_move: [1, 2],
            pistol: [(0, 0); 3],
            rifle: [(0, 0); 3],
            pickup: [(0, 0.); 3],
            source: serde_json::json!({"kind":"native-ch01"}),
        },
    )
}

pub(crate) fn spawn(
    profile: Profile,
    grid: &TerrainGrid,
    at: Vec2,
    heading: f32,
    ru: bool,
) -> Result<Player, &'static str> {
    let rig = rig(profile, false);
    let (clips, postures) = motion(&rig);
    let (id, full) = match profile {
        Profile::Keller => (
            "NPC_KELLER",
            if ru {
                "Марк Келлер"
            } else {
                "Mark Keller"
            },
        ),
        Profile::Weber => (
            "NPC_WEBER",
            if ru {
                "Анна Вебер"
            } else {
                "Anna Weber"
            },
        ),
    };
    let point = Vec3::new(at.x, 0., -at.y);
    let position = point.with_y(surface(grid, point).ok_or("CH01 arrival outside the map")?);
    Ok(Player {
        senses: crate::perception::Skills::default(),
        name: id.into(),
        display_name: full.into(),
        source: serde_json::json!({"profile":id,"model":"zm-ch01-fixture","original":true}),
        focus: rig.focus,
        basis: rig.root,
        rig: Some(rig),
        playback: Playback::new(&clips, 0, 0., false, true),
        clips,
        position,
        spawn: position,
        heading,
        spawn_heading: heading,
        follow_camera: false,
        selected: true,
        destination: None,
        route: default(),
        running: false,
        prepared_weapon: None,
        weapon: None,
        pickup_seconds: None,
        action: None,
        equipment_parts: Vec::new(),
        posture: default(),
        postures: Some(postures),
        posture_transition: None,
        rifle_equipped: false,
        carry_movement: None,
        gesture: false,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::stance::Posture;

    #[test]
    fn independent_profiles_walk_run_and_change_posture_on_the_shared_grid() {
        let mut grid = super::super::tests::grid();
        grid.config.edge = 1000.;
        grid.heights.fill(0.);
        for profile in [Profile::Keller, Profile::Weber] {
            let mut actor = spawn(profile, &grid, Vec2::splat(4.), 0., false).unwrap();
            let rig = actor.rig.as_ref().unwrap();
            let outerwear = jacket_parts(&actor.name);
            assert_eq!(outerwear.len(), 5);
            for part in outerwear {
                assert_eq!(rig.bones[part.bone].name, part.name);
                assert!(
                    rig.parts
                        .iter()
                        .any(|base| base.bone == part.bone && base.texture == part.texture)
                );
            }
            assert!(
                rig.parts
                    .iter()
                    .all(|p| rig.images.contains_key(&p.texture) && p.bone < rig.bones.len())
            );
            assert!(
                rig.bones
                    .iter()
                    .enumerate()
                    .all(|(i, b)| b.parent.is_none_or(|parent| parent < i))
            );
            assert!(actor.clips.iter().flat_map(|c| &c.frames).all(|frame| {
                frame.bones.len() == rig.bones.len()
                    && frame.bones.iter().all(|transform| {
                        transform.rotation.is_finite() && transform.translation.is_finite()
                    })
            }));
            for posture in [Posture::Crouch, Posture::Prone, Posture::Stand] {
                assert!(actor.request_posture(posture));
                for _ in 0..60 {
                    actor.step(&default(), 1. / 60., &grid);
                }
                assert_eq!(actor.posture, posture);
                let start = actor.position;
                actor.order(&grid, start + Vec3::X, posture == Posture::Stand);
                for _ in 0..240 {
                    actor.step(&default(), 1. / 60., &grid);
                }
                assert!(actor.position.distance(start + Vec3::X) < 0.04);
            }
        }
    }
}
