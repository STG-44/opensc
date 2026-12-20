//! Transient foot contacts for the original CH01 locomotion clips.
//! A completed half-cycle only counts when collision resolution allowed travel.
use crate::{player::Player, stance::Posture};
use bevy::prelude::*;

#[derive(Clone, Copy, Debug)]
pub(super) struct Contact {
    pub position: Vec3,
    pub variant: usize,
    pub level: f32,
}

#[derive(Default)]
pub(super) struct Stride {
    pub contact: Option<Contact>,
    travelled: f32,
    sequence: usize,
    phase: Option<(usize, bool)>,
}

impl Stride {
    pub fn new(index: usize) -> Self {
        Self {
            sequence: index % 3,
            ..default()
        }
    }

    pub fn clear(&mut self) {
        self.contact = None;
        self.travelled = 0.;
        self.phase = None;
    }

    pub fn advance(&mut self, actor: &Player, from: Vec3) {
        self.contact = None;
        let distance = actor.position.xz().distance(from.xz());
        if !distance.is_finite()
            || distance < 0.0001
            || actor.playback.paused
            || actor.posture == Posture::Prone
            || actor.changing_posture()
        {
            self.clear();
            return;
        }
        let Some(gaits) = &actor.postures else {
            self.clear();
            return;
        };
        let index = actor.playback.selected;
        let stance = actor.posture.index();
        let running = index == gaits.run[stance];
        if !running && index != gaits.walk[stance] {
            self.clear();
            return;
        }
        let clip = &actor.clips[index];
        let spacing = (clip.cycle_displacement() * actor.transform().scale)
            .xz()
            .length()
            * 0.5;
        if spacing <= 0. || distance > spacing * 1.1 {
            self.clear();
            return;
        }
        self.travelled += distance;
        // The alternating planted feet in native::pose switch at phase 0 and 0.5.
        let right = actor.playback.seconds >= clip.duration() * 0.5;
        let previous = self.phase.replace((index, right));
        let planted = previous.map_or(
            right,
            |(last, side)| if last == index { side != right } else { right },
        );
        // Short consecutive orders can restart the clip before a plant.
        // Use distance in that case, with at most one contact per tick.
        if self.travelled < spacing * 0.3 || (!planted && self.travelled < spacing * 1.3) {
            return;
        }
        self.travelled = 0.;
        let posture = if actor.posture == Posture::Crouch {
            0.54
        } else {
            1.
        };
        let order = [0, 2, 1, 0, 1, 2];
        let variant = order[self.sequence];
        self.sequence = (self.sequence + 1) % order.len();
        self.contact = Some(Contact {
            position: crate::player::native::planted_boot(actor, right),
            variant,
            level: posture * if running { 0.53 } else { 0.36 },
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::native::{Profile, spawn};

    #[test]
    fn native_stride_follows_the_support_leg_and_gait_at_multiple_frame_rates() {
        let mut grid = crate::player::tests::grid();
        grid.config.edge = 1000.;
        grid.heights.fill(0.);
        for fps in [24, 60, 120] {
            let dt = 1. / fps as f32;
            let walk = |stance, running| {
                let mut actor = spawn(Profile::Keller, &grid, Vec2::splat(4.), 0., false).unwrap();
                if stance != Posture::Stand {
                    assert!(actor.request_posture(stance));
                    for _ in 0..fps {
                        actor.step(&default(), dt, &grid);
                    }
                }
                assert_eq!(actor.posture, stance);
                actor.order(&grid, actor.position + Vec3::X * 16., running);
                let mut stride = Stride::new(0);
                let mut steps = Vec::new();
                for _ in 0..4 * fps {
                    let from = actor.position;
                    actor.step(&default(), dt, &grid);
                    stride.advance(&actor, from);
                    if let Some(contact) = stride.contact {
                        assert!(contact.position.x > actor.position.x);
                        steps.push(contact);
                    }
                }
                assert!(actor.position.x > 5.);
                for pair in steps.windows(2) {
                    assert_ne!(pair[0].variant, pair[1].variant);
                    assert!((pair[0].position.z - pair[1].position.z).abs() > 0.18);
                }
                steps
            };
            let normal = walk(Posture::Stand, false);
            let run = walk(Posture::Stand, true);
            let low = walk(Posture::Crouch, false);
            assert_eq!(normal.len(), 9);
            assert_eq!(run.len(), 12);
            assert_eq!(low.len(), 9);
            assert!(low[0].level < normal[0].level && normal[0].level < run[0].level);
            assert!(walk(Posture::Prone, false).is_empty());
        }
    }

    #[test]
    fn blocked_animation_and_relocation_do_not_emit_or_bank_contacts() {
        let mut grid = crate::player::tests::grid();
        grid.config.edge = 1000.;
        grid.heights.fill(0.);
        let mut actor = spawn(Profile::Weber, &grid, Vec2::splat(4.), 0., false).unwrap();
        actor.order(&grid, actor.position + Vec3::X * 10., false);
        let mut stride = Stride::new(1);
        for _ in 0..90 {
            let from = actor.position;
            actor.step(&default(), 1. / 60., &grid);
            actor.position = from;
            stride.advance(&actor, from);
            assert!(stride.contact.is_none());
        }
        stride.advance(&actor, actor.position + Vec3::Z * 30.);
        assert!(stride.contact.is_none());
        let from = actor.position;
        actor.step(&default(), 1. / 60., &grid);
        stride.advance(&actor, from);
        assert!(stride.contact.is_none());
        assert!(stride.travelled < 0.05);
    }
}
