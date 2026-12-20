//! M01 squad state and its shared player rigs.
use super::{
    Blockout,
    interaction::{Action, Feedback},
    mission::Progress,
    prepare_order,
};
use crate::{
    player::{self, Player},
    selection,
    training::{MapCamera, Orbit, Preview, player_view},
};
use bevy::prelude::*;
use shadow_formats::TerrainGrid;
use shadow_model_viewer::campaign::CharacterId;
use std::collections::VecDeque;

pub(super) struct Member {
    pub actor: Player,
    pub(super) stride: super::footsteps::Stride,
    pub character: Option<CharacterId>,
    pub queued: VecDeque<Vec3>,
    pub render: Option<MemberRig>,
    pub(super) in_formation: bool,
    pub(super) follow_target: Option<Vec3>,
    pub(super) interaction: Option<usize>,
}

pub(super) struct MemberRig {
    root: Entity,
    bones: Vec<Entity>,
    selection_ring: Entity,
    target_ring: Entity,
    commander_ring: Entity,
}

#[derive(Resource)]
pub(crate) struct Squad {
    pub(super) members: Vec<Member>,
    pub(super) commander: usize,
    pub(super) trail: VecDeque<Vec3>,
    pub(super) following: Option<usize>,
    pub(crate) paused: bool,
    pub(super) view: super::View,
    pub(super) mission: Progress,
    pub(super) premises: super::premises::Premises,
    pub(super) campaign: Option<super::campaign::Session>,
    pub(super) feedback: Option<(usize, Feedback)>,
}

impl Squad {
    pub(super) fn new(actors: impl IntoIterator<Item = Player>) -> Self {
        Self {
            members: actors
                .into_iter()
                .enumerate()
                .map(|(index, actor)| Member {
                    actor,
                    character: None,
                    stride: super::footsteps::Stride::new(index),
                    queued: VecDeque::new(),
                    render: None,
                    in_formation: index != 0,
                    follow_target: None,
                    interaction: None,
                })
                .collect(),
            commander: 0,
            trail: VecDeque::new(),
            following: None,
            paused: false,
            view: super::View::Field,
            mission: Progress::default(),
            premises: Default::default(),
            campaign: None,
            feedback: None,
        }
    }

    pub(super) fn bind(
        &mut self,
        session: super::campaign::Session,
        ids: &[CharacterId],
    ) -> Result<(), &'static str> {
        let people = session.state.company().characters();
        if ids.len() != self.members.len()
            || ids.len() != people.len()
            || ids
                .iter()
                .enumerate()
                .any(|(i, id)| ids[..i].contains(id) || !people.iter().any(|p| p.id == *id))
        {
            return Err("Invalid CH01 character assignment");
        }
        for (member, id) in self.members.iter_mut().zip(ids) {
            member.character = Some(*id);
        }
        self.campaign = Some(session);
        Ok(())
    }

    // Only the original scene checkpoint uses an eight-bit selection.
    pub(super) fn mask(&self) -> u8 {
        self.members
            .iter()
            .take(8)
            .enumerate()
            .fold(0, |mask, (index, member)| {
                mask | (u8::from(member.actor.selected) << index)
            })
    }

    pub(super) fn select(&mut self, mask: u8) {
        self.select_where(|index, _| index < 8 && mask & (1 << index) != 0);
    }

    pub(super) fn select_where(&mut self, pick: impl Fn(usize, &Player) -> bool) {
        for (index, member) in self.members.iter_mut().enumerate() {
            member.actor.selected = pick(index, &member.actor);
        }
        if self
            .following
            .is_some_and(|index| !self.members[index].actor.selected)
        {
            self.following = None;
        }
    }

    pub(super) fn command_actor(&self) -> Option<usize> {
        self.members[self.commander]
            .actor
            .selected
            .then_some(self.commander)
            .or_else(|| self.members.iter().position(|member| member.actor.selected))
    }

    pub(super) fn promote(&mut self) {
        if self.actors().filter(|a| a.selected).take(2).count() == 1
            && let Some(index) = self.command_actor()
        {
            self.commander = index;
            let member = &mut self.members[index];
            if member.in_formation {
                member.clear_orders();
                member.in_formation = false;
            }
            self.regroup();
        }
    }

    pub(super) fn regroup(&mut self) {
        self.trail.clear();
        self.trail
            .push_back(self.members[self.commander].actor.position);
        for (index, member) in self.members.iter_mut().enumerate() {
            if index != self.commander {
                member.clear_orders();
                member.in_formation = true;
            }
        }
    }

    pub(super) fn halt(&mut self, direct: Option<usize>) {
        let selected =
            |index, member: &Member| direct.map_or(member.actor.selected, |i| i == index);
        let commander_stops = selected(self.commander, &self.members[self.commander]);
        if commander_stops {
            self.trail.clear();
        }
        for (index, member) in self.members.iter_mut().enumerate() {
            if selected(index, member) || (commander_stops && member.in_formation) {
                member.clear_orders();
                if !commander_stops {
                    member.in_formation = false;
                }
            }
        }
    }

    pub(super) fn begin_revisit(
        &mut self,
        site: &Blockout,
        orbit: &mut Orbit,
    ) -> Result<crate::environment::MissionClimate, &'static str> {
        let visit = site.revisit.ok_or("this M01 layout has no return visit")?;
        if !self.mission.begin_revisit() {
            return Err("M01 requires a completed arrival checkpoint for a return visit");
        }
        self.paused = false;
        self.view = super::View::Field;
        self.return_to_approach(orbit);
        Ok(visit.climate)
    }

    fn return_to_approach(&mut self, orbit: &mut Orbit) {
        for member in &mut self.members {
            member.clear_orders();
            member.stride.clear();
            member.actor.return_to_spawn();
            member.actor.running = false;
        }
        self.trail.clear();
        self.feedback = None;
        self.following = None;
        *orbit = super::arrival_view(self.members[self.commander].actor.camera_target());
    }

    pub(super) fn reset(&mut self, orbit: &mut Orbit) {
        if self.mission.revisiting() || self.campaign.is_some() {
            self.return_to_approach(orbit);
            return;
        }
        for (index, member) in self.members.iter_mut().enumerate() {
            member.actor.reset_spawn();
            member.queued.clear();
            member.follow_target = None;
            member.interaction = None;
            member.in_formation = index != 0;
        }
        self.trail.clear();
        self.mission = Progress::default();
        self.feedback = None;
        self.following = None;
        self.commander = 0;
        self.select_where(|_, _| true);
        *orbit = player_view(self.members[self.commander].actor.camera_target());
    }

    pub(super) fn order(&mut self, grid: &TerrainGrid, anchor: Vec3, run: bool, append: bool) {
        if player::surface(grid, anchor).is_none() {
            return;
        }
        self.feedback = None;
        let group = self.actors().filter(|a| a.selected).nth(1).is_some()
            && self.members[self.commander].actor.selected;
        if group
            && self
                .members
                .iter()
                .enumerate()
                .any(|(index, member)| index != self.commander && !member.in_formation)
        {
            self.regroup();
        }
        for (index, member) in self.members.iter_mut().enumerate() {
            if !member.actor.selected || (group && index != self.commander) {
                continue;
            }
            if index != self.commander {
                member.in_formation = false;
                member.follow_target = None;
            }
            if append && (member.actor.destination.is_some() || member.interaction.is_some()) {
                if member.queued.len() < 16 {
                    member.queued.push_back(anchor);
                }
            } else if member.actor.order(grid, anchor, run) {
                member.queued.clear();
                member.interaction = None;
            }
        }
    }

    pub(super) fn use_object(&mut self, index: usize, grid: &TerrainGrid, site: &Blockout) {
        if let (Some(actor), Some(object)) = (self.command_actor(), site.objects.get(index)) {
            self.order(grid, object.approach, false, false);
            self.members[actor].interaction = Some(index);
        }
    }

    pub(crate) fn frozen(&self) -> bool {
        self.paused || self.view.open()
    }

    pub(super) fn step(
        &mut self,
        grid: &TerrainGrid,
        site: Option<&Blockout>,
        direct: Option<usize>,
        dt: f32,
    ) {
        if self.frozen() {
            for member in &mut self.members {
                member.stride.contact = None;
            }
            return;
        }

        let commander = &mut self.members[self.commander];
        let previous = commander.actor.position;
        commander.step(grid, site, direct == Some(self.commander), dt);
        let position = commander.actor.position;
        let running = commander.actor.running && commander.actor.destination.is_some();
        let stalled = commander.actor.route.failed;
        if stalled {
            self.trail.clear();
        } else if previous.xz().distance_squared(position.xz()) > 1e-8 {
            if self.trail.is_empty() {
                self.trail.push_back(previous);
            }
            if self
                .trail
                .back()
                .is_some_and(|last| last.xz().distance(position.xz()) >= 0.45)
            {
                self.trail.push_back(position);
                if self.trail.len() > 96 {
                    self.trail.pop_front();
                }
            }
        }

        let mut rank = 0;
        for (index, member) in self.members.iter_mut().enumerate() {
            if index == self.commander {
                continue;
            }
            let manual = direct == Some(index);
            if member.in_formation && !manual {
                rank += 1;
                if stalled || member.actor.position.xz().distance(position.xz()) < 1.1 {
                    member.clear_orders();
                } else if let Some(target) =
                    follow_goal(&self.trail, position, member, rank, grid, site)
                    && member
                        .follow_target
                        .is_none_or(|p| p.xz().distance(target.xz()) >= 0.7)
                {
                    let catch_up = member.actor.position.xz().distance(position.xz()) > 4.5;
                    member.actor.order(grid, target, running || catch_up);
                    // Wait for the trail to move before retrying an unreachable point.
                    member.follow_target = Some(target);
                }
            }
            member.step(grid, site, manual, dt);
        }
        if let Some(site) = site {
            for (actor, member) in self.members.iter_mut().enumerate() {
                if let Some(index) = member.interaction
                    && let Some(feedback) = member.finish_interaction(
                        site,
                        grid,
                        &mut self.mission,
                        self.campaign.as_mut(),
                    )
                {
                    if self.campaign.is_some()
                        && site.objects[index].action == Action::Inventory
                        && matches!(
                            feedback,
                            Feedback::Read(Action::Inventory) | Feedback::AlreadyRead
                        )
                    {
                        self.premises.cabinet_open = true;
                    }
                    if feedback == Feedback::OttoQuestion {
                        self.view = super::View::Dialogue {
                            member: actor,
                            object: index,
                        };
                        self.feedback = None;
                        break;
                    }
                    self.feedback = Some((index, feedback));
                }
            }
        }
    }

    pub(crate) fn actors(&self) -> impl Iterator<Item = &Player> {
        self.members.iter().map(|member| &member.actor)
    }
}

impl Member {
    pub(super) fn clear_orders(&mut self) {
        self.actor.destination = None;
        self.actor.route.clear();
        self.queued.clear();
        self.follow_target = None;
        self.interaction = None;
    }

    fn finish_interaction(
        &mut self,
        site: &Blockout,
        grid: &TerrainGrid,
        mission: &mut Progress,
        campaign: Option<&mut super::campaign::Session>,
    ) -> Option<Feedback> {
        let object = &site.objects[self.interaction?];
        let actor = &mut self.actor;
        if actor.destination.is_some() {
            return None;
        }
        if actor.route.failed
            || !object.can_use(actor.position)
            || site.blocks_step(actor.position, object.approach, actor.body_height(), grid)
        {
            self.interaction = None;
            return Some(if site.separated(actor.position, object.approach) {
                Feedback::DoorClosed
            } else {
                Feedback::Unreachable
            });
        }
        let feedback = if object.action == Action::Cover {
            if actor.changing_posture()
                || (actor.posture != crate::stance::Posture::Crouch
                    && actor.begin_posture(crate::stance::Posture::Crouch))
            {
                return None;
            }
            if actor.posture == crate::stance::Posture::Crouch {
                Feedback::InCover
            } else {
                Feedback::Unreachable
            }
        } else {
            super::campaign::interact(
                mission,
                campaign,
                self.character,
                object.action,
                site.revisit,
            )
        };
        self.interaction = None;
        Some(feedback)
    }

    fn step(&mut self, grid: &TerrainGrid, site: Option<&Blockout>, direct: bool, dt: f32) {
        let actor = &mut self.actor;
        if !direct {
            if actor.route.failed {
                self.queued.clear();
            } else if actor.destination.is_none()
                && self.interaction.is_none()
                && let Some(next) = self.queued.pop_front()
            {
                actor.order(grid, next, false);
            }
            if let Some(site) = site {
                prepare_order(actor, grid, site);
            }
        }
        let previous = actor.position;
        actor.step(&ButtonInput::default(), dt, grid);
        if let Some(site) = site {
            site.guard(actor, previous, grid);
        }
        if self.character.is_some() {
            self.stride.advance(actor, previous);
        }
    }
}

fn follow_goal(
    trail: &VecDeque<Vec3>,
    leader: Vec3,
    member: &Member,
    rank: usize,
    grid: &TerrainGrid,
    site: Option<&Blockout>,
) -> Option<Vec3> {
    const GAP: f32 = 1.8;
    let oldest = *trail.front()?;
    let clearance = member.actor.body_height() * [1.0, 0.65, 0.25][member.actor.posture.index()];
    let clear_ground = |point| {
        let height = player::surface(grid, point)?;
        let point = point.with_y(height);
        site.is_none_or(|site| site.free(point, clearance))
            .then_some(point)
    };
    // A regroup issued while stationary uses a clear slot near the commander.
    if oldest.xz().distance_squared(leader.xz()) < 1e-4 && trail.len() == 1 {
        let toward_member = if rank == 1 {
            (member.actor.position - leader)
                .with_y(0.)
                .try_normalize()
                .unwrap_or(Vec3::X)
                * GAP
        } else {
            // Spread additional followers around the regroup point.
            let angle = rank as f32 * 2.399_963_1;
            Vec3::new(angle.cos(), 0., angle.sin()) * GAP * (rank as f32).sqrt()
        };
        let side = toward_member.cross(Vec3::Y);
        return [toward_member, side, -side, -toward_member]
            .into_iter()
            .filter_map(|offset| clear_ground(leader + offset))
            .find(|&point| {
                site.is_none_or(|site| {
                    crate::navigation::World::blockout(grid, site, clearance).clear(leader, point)
                })
            });
    }
    let mut remaining = GAP * rank as f32;
    let mut current = leader;
    for &previous in trail.iter().rev() {
        let length = current.xz().distance(previous.xz());
        if length >= remaining {
            let target = current.lerp(previous, remaining / length);
            // A shortcut between sampled frames can graze a jamb. The recorded
            // position is safe when the interpolated point lacks clearance.
            return clear_ground(target).or_else(|| clear_ground(previous));
        }
        remaining -= length;
        current = previous;
    }
    // Wait for enough trail instead of converging on the first follower.
    if rank > 1 { None } else { clear_ground(oldest) }
}

pub(super) fn spawn(
    mut commands: Commands,
    mut squad: ResMut<Squad>,
    camera: Single<Entity, With<MapCamera>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
    mut fonts: ResMut<Assets<Font>>,
) {
    let selected = meshes.add(Torus::new(0.48, 0.52));
    let target = meshes.add(Torus::new(0.27, 0.30));
    let commander_circle = meshes.add(Torus::new(0.62, 0.66));
    let gold = materials.add(StandardMaterial {
        base_color: Color::srgb(1., 0.78, 0.2),
        unlit: true,
        ..default()
    });
    for (index, member) in squad.members.iter_mut().enumerate() {
        let color = [Color::srgb(0.32, 1., 0.43), Color::srgb(0.44, 0.78, 1.)][index % 2];
        let marker = materials.add(StandardMaterial {
            base_color: color,
            unlit: true,
            ..default()
        });
        let (root, bones) = player::spawn_rig(
            &mut commands,
            &mut member.actor,
            &mut meshes,
            &mut materials,
            &mut images,
            None,
        );
        let mut ring = |handle| {
            commands
                .spawn((
                    player::SceneEntity,
                    Mesh3d(handle),
                    MeshMaterial3d(marker.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id()
        };
        member.render = Some(MemberRig {
            root,
            bones,
            selection_ring: ring(selected.clone()),
            target_ring: ring(target.clone()),
            commander_ring: commands
                .spawn((
                    player::SceneEntity,
                    Mesh3d(commander_circle.clone()),
                    MeshMaterial3d(gold.clone()),
                    Transform::default(),
                    Visibility::Hidden,
                ))
                .id(),
        });
    }
    player::spawn_status(&mut commands, &mut fonts, *camera);
}

#[derive(Component)]
pub(super) struct Outerwear {
    person: CharacterId,
    original: Handle<Mesh>,
    jacket: Handle<Mesh>,
}

pub(super) fn prepare_outerwear(
    mut commands: Commands,
    squad: Res<Squad>,
    children: Query<&Children>,
    parts: Query<(&Name, &Mesh3d)>,
    mut meshes: ResMut<Assets<Mesh>>,
) {
    for member in &squad.members {
        let (Some(person), Some(render)) = (member.character, member.render.as_ref()) else {
            continue;
        };
        for replacement in player::native::jacket_parts(&member.actor.name) {
            let Ok(entities) = children.get(render.bones[replacement.bone]) else {
                continue;
            };
            for entity in entities.iter() {
                if let Ok((name, mesh)) = parts.get(entity)
                    && name.as_str() == replacement.name
                {
                    commands.entity(entity).insert(Outerwear {
                        person,
                        original: mesh.0.clone(),
                        jacket: meshes.add(replacement.mesh),
                    });
                    break;
                }
            }
        }
    }
}

pub(super) fn display_outerwear(squad: Res<Squad>, mut parts: Query<(&Outerwear, &mut Mesh3d)>) {
    use shadow_model_viewer::campaign::ItemLocation;
    let location = squad
        .campaign
        .as_ref()
        .and_then(|s| s.location(super::campaign::Supply::Jacket));
    for (part, mut mesh) in &mut parts {
        let target = if location == Some(ItemLocation::Worn(part.person)) {
            &part.jacket
        } else {
            &part.original
        };
        if mesh.0 != *target {
            mesh.0.clone_from(target);
        }
    }
}

pub(super) fn tick(
    time: Res<Time>,
    weather: Option<Res<crate::environment::Weather>>,
    preview: Res<Preview>,
    site: Option<Res<Blockout>>,
    input: Res<super::TacticalInput>,
    mut squad: ResMut<Squad>,
    mut orbit: ResMut<Orbit>,
) {
    let Some(grid) = &preview.grid else { return };
    if let (Some(session), Some(w)) = (&mut squad.campaign, weather.as_ref()) {
        session.mission_minutes = w.mission_minutes();
        let before = session.district.activity;
        session.district.sync(w);
        if before != session.district.activity
            && squad.feedback.is_some_and(|(index, _)| {
                site.as_ref()
                    .is_some_and(|s| s.objects[index].action == Action::Otto)
            })
        {
            squad.feedback = None;
        }
    }
    let reported = squad.mission.reported();
    let followed = squad
        .following
        .map(|i| (i, squad.members[i].actor.position));
    squad.step(
        grid,
        site.as_deref(),
        input.direct_actor(),
        time.delta_secs(),
    );
    if squad.campaign.is_some() && !reported && squad.mission.reported() {
        squad.view = super::View::Headquarters;
    }
    if let Some((index, previous)) = followed {
        orbit.target += squad.members[index].actor.position - previous;
    }
}

pub(super) fn visuals(
    preview: Res<Preview>,
    squad: Res<Squad>,
    input: Res<super::TacticalInput>,
    mut transforms: Query<&mut Transform>,
    mut markers: Query<&mut Visibility>,
    mut overlay: Query<&mut Node, With<selection::Overlay>>,
) {
    for (index, member) in squad.members.iter().enumerate() {
        let Some(rig) = &member.render else { continue };
        let actor = &member.actor;
        if let Ok(mut root) = transforms.get_mut(rig.root) {
            *root = actor.transform();
        }
        for (&entity, &pose) in rig.bones.iter().zip(&actor.playback.pose.bones) {
            if let Ok(mut bone) = transforms.get_mut(entity) {
                *bone = pose;
            }
        }
        let selected = input.direct_actor().map_or(actor.selected, |i| i == index);
        for (entity, point) in [
            (rig.selection_ring, selected.then_some(actor.position)),
            (
                rig.commander_ring,
                (index == squad.commander).then_some(actor.position),
            ),
            (
                rig.target_ring,
                actor
                    .selected
                    .then_some(actor.destination)
                    .flatten()
                    .filter(|_| Some(index) != input.direct_actor() && !member.in_formation),
            ),
        ] {
            if let Ok(mut show) = markers.get_mut(entity) {
                show.set_if_neq(if point.is_some() && squad.view != super::View::Menu {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                });
            }
            if let Some(point) = point
                && let Ok(mut transform) = transforms.get_mut(entity)
            {
                transform.translation = point + Vec3::Y * 0.035;
                if squad.campaign.is_some()
                    && let Some(grid) = &preview.grid
                {
                    let slope = |axis| {
                        let sample = |p| player::surface(grid, p).unwrap_or(point.y);
                        sample(point - axis * 0.5) - sample(point + axis * 0.5)
                    };
                    let normal = Vec3::new(slope(Vec3::X), 1., slope(Vec3::Z)).normalize();
                    transform.rotation = Quat::from_rotation_arc(Vec3::Y, normal);
                }
            }
        }
    }
    for mut node in &mut overlay {
        selection::show_rectangle(&mut node, input.gesture());
    }
}

#[cfg(test)]
mod formation_tests {
    use super::*;

    #[test]
    fn promotion_and_selection_follow_identity_beyond_the_original_pair() {
        use super::super::campaign::Session;
        for count in [2, 8, 12, 70] {
            let mut squad = Squad::new((0..count).map(|_| crate::player::tests::player()));
            let ids: Vec<_> = (1..=count as u64)
                .rev()
                .map(|n| CharacterId::new(n).unwrap())
                .collect();
            assert!(
                squad
                    .bind(Session::new(count).unwrap(), &vec![ids[0]; count])
                    .is_err()
            );
            assert!(squad.members.iter().all(|m| m.character.is_none()));
            squad.bind(Session::new(count).unwrap(), &ids).unwrap();
            squad.select_where(|i, _| i == count - 1);
            squad.promote();
            assert_eq!(
                squad.members[squad.commander].character,
                CharacterId::new(1)
            );
            assert!(
                squad
                    .members
                    .iter()
                    .enumerate()
                    .all(|(i, m)| m.in_formation == (i != squad.commander))
            );
            squad.select_where(|i, actor| i == 0 || actor.selected);
            squad.promote();
            assert_eq!(squad.command_actor(), Some(count - 1));
            squad.select_where(|_, _| true);
            assert_eq!(squad.actors().filter(|a| a.selected).count(), count);
            squad.following = Some(count - 1);
            squad.select_where(|i, _| i == 0);
            assert_eq!(squad.following, None);
            squad.promote();
            assert_eq!(squad.members[squad.commander].character, Some(ids[0]));
        }
    }

    #[test]
    fn formation_follows_the_commander_including_after_promotion() {
        let mut grid = crate::player::tests::grid();
        grid.config.edge = 1000.;
        grid.heights.fill(0.);
        let mut first = crate::player::tests::player();
        first.position = Vec3::new(8., 0., -10.);
        let mut second = crate::player::tests::player();
        second.position = Vec3::new(5., 0., -10.);
        let mut squad = Squad::new([first, second]);
        squad.select(1);
        squad.order(&grid, Vec3::new(14., 0., -10.), false, false);
        for _ in 0..800 {
            squad.step(&grid, None, None, 0.025);
        }
        assert!((squad.members[0].actor.position.x - 14.).abs() < 0.03);
        assert!((11.3..12.5).contains(&squad.members[1].actor.position.x));

        squad.select(2);
        squad.promote();
        squad.order(&grid, Vec3::new(11., 0., -17.), false, false);
        for _ in 0..800 {
            squad.step(&grid, None, None, 0.025);
        }
        let commander = squad.members[1].actor.position;
        let follower = squad.members[0].actor.position;
        assert!(commander.distance(Vec3::new(11., 0., -17.)) < 0.03);
        assert!(follower.z < -14.);
        assert!((1.1..2.6).contains(&follower.distance(commander)));
    }
}
