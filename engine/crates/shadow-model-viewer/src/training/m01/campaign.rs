//! Adapter between the authored CH01 interactions and the campaign library.
use super::{
    blockout::Revisit,
    interaction::{Action, Feedback},
    mission::Progress,
};
use shadow_model_viewer::campaign::*;
use std::hash::{BuildHasher, RandomState};

// CH01.item.05 contains two physical objects. Their owner is independent
// of the person currently carrying them.
#[derive(Clone, Copy, Debug)]
pub(super) enum Supply {
    Jacket,
    FirstAid,
}

impl Supply {
    pub fn id(self) -> ItemInstanceId {
        ItemInstanceId::new(match self {
            Self::Jacket => 1,
            Self::FirstAid => 2,
        })
        .unwrap()
    }
    fn stored(self) -> ItemState {
        ItemState {
            id: self.id(),
            definition: ItemDefinitionId::new(match self {
                Self::Jacket => 1,
                Self::FirstAid => 2,
            })
            .unwrap(),
            owner: Owner::Company,
            location: ItemLocation::CompanyStorage,
            wear_slot: matches!(self, Self::Jacket).then_some(WearSlot::Outerwear),
        }
    }
    pub fn label(self, ru: bool) -> &'static str {
        match (self, ru) {
            (Self::Jacket, true) => "Рабочая куртка",
            (Self::Jacket, false) => "Work jacket",
            (Self::FirstAid, true) => "Аптечка",
            (Self::FirstAid, false) => "First aid kit",
        }
    }
}
pub(super) const SUPPLIES: [Supply; 2] = [Supply::Jacket, Supply::FirstAid];

#[derive(Clone, Copy)]
enum Cabinet {
    Empty,
    BeforeWardrobe,
    Current,
}

pub(super) struct Session {
    pub state: CampaignState,
    pub mission_minutes: u64,
    pub district: super::district::District,
    pub archive: super::archive::Archive,
}

/// Authored roles in the same order as the two CH01 spawn points.
pub(super) fn arrival_party() -> [CharacterId; 2] {
    [1, 2].map(|id| CharacterId::new(id).unwrap())
}

fn arrival() -> MissionId {
    MissionId::new(1).unwrap()
}

fn deployment_id() -> DeploymentId {
    DeploymentId::new(1).unwrap()
}

impl Session {
    pub fn new(count: usize) -> Result<Self, DomainError> {
        // Local identity only. The clock and the starting balance do not
        // depend on the host date or a number from an art reference.
        let id = CampaignId::new(RandomState::new().hash_one("zero-mandate").max(1)).unwrap();
        Self::start(id, count, Cabinet::Current)
    }

    fn start(id: CampaignId, count: usize, cabinet: Cabinet) -> Result<Self, DomainError> {
        let people: Vec<_> = (1..=count as u64)
            .map(|n| CharacterState {
                id: CharacterId::new(n).unwrap(),
                profile: CharacterProfileId::new(n).unwrap(),
                availability: Availability::Available,
            })
            .collect();
        let deployment = Deployment {
            id: deployment_id(),
            mission: arrival(),
            members: people.iter().map(|person| person.id).collect(),
            items: vec![],
        };
        // No booked cash entries yet. CH01's advance has no approved amount.
        let stock = match cabinet {
            Cabinet::Empty => vec![],
            Cabinet::BeforeWardrobe => SUPPLIES
                .map(|s| ItemState {
                    wear_slot: None,
                    ..s.stored()
                })
                .to_vec(),
            Cabinet::Current => SUPPLIES.map(Supply::stored).to_vec(),
        };
        let mut state = CampaignState::new(id, CompanyState::new(0, people, stock))?;
        state.begin_deployment(deployment)?;
        Ok(Self {
            state,
            mission_minutes: 0,
            district: Default::default(),
            archive: Default::default(),
        })
    }

    // Check the original baseline first, then replay the same settlement
    // and transfers against the current catalog. Carrying never implies wearing.
    pub fn upgrade_stock(
        state: CampaignState,
        progress: &Progress,
        count: usize,
        version: u32,
    ) -> Result<CampaignState, DomainError> {
        let old = if version < 3 {
            Cabinet::Empty
        } else {
            Cabinet::BeforeWardrobe
        };
        if Self::replay(&state, progress, count, old)?.state != state {
            return Err(DomainError::InvalidHistory);
        }
        Ok(Self::replay(&state, progress, count, Cabinet::Current)?.state)
    }

    pub fn restore(
        state: CampaignState,
        progress: &Progress,
        count: usize,
    ) -> Result<Self, DomainError> {
        let session = Self::replay(&state, progress, count, Cabinet::Current)?;
        if session.state != state {
            return Err(DomainError::InvalidHistory);
        }
        Ok(session)
    }

    // Only the original deployment, its peaceful settlement and validated
    // subsequent HQ transfers are legal for this chapter.
    fn replay(
        state: &CampaignState,
        progress: &Progress,
        count: usize,
        cabinet: Cabinet,
    ) -> Result<Self, DomainError> {
        let mut expected = Self::start(state.id(), count, cabinet)?;
        if progress.reported() {
            expected.mission_minutes = state.elapsed_minutes();
            expected.submit()?;
        }
        for change in state.transfers() {
            expected.state.transfer(change)?;
        }
        Ok(expected)
    }

    pub fn location(&self, supply: Supply) -> Option<ItemLocation> {
        self.state
            .company()
            .items()
            .iter()
            .find(|i| i.id == supply.id())
            .map(|i| i.location)
    }

    pub fn issue_or_return(
        &mut self,
        supply: Supply,
        person: CharacterId,
    ) -> Result<(), DomainError> {
        let from = self.location(supply).ok_or(DomainError::UnknownReference)?;
        let to = if from.carrier() == Some(person) {
            ItemLocation::CompanyStorage
        } else {
            ItemLocation::Character(person)
        };
        self.move_item(supply, from, to)
    }

    pub fn toggle_jacket(&mut self, person: CharacterId) -> Result<(), DomainError> {
        let from = self
            .location(Supply::Jacket)
            .ok_or(DomainError::UnknownReference)?;
        let to = match from {
            ItemLocation::Character(id) if id == person => ItemLocation::Worn(person),
            ItemLocation::Worn(id) if id == person => ItemLocation::Character(person),
            _ => return Err(DomainError::InvalidReservation),
        };
        self.move_item(Supply::Jacket, from, to)
    }

    fn move_item(
        &mut self,
        supply: Supply,
        from: ItemLocation,
        to: ItemLocation,
    ) -> Result<(), DomainError> {
        self.state.transfer(Transfer {
            campaign: self.state.id(),
            expected_revision: self.state.revision(),
            item: supply.id(),
            from,
            to,
        })
    }

    fn submit(&mut self) -> Result<ApplyResult, DomainError> {
        let active = self.state.active().ok_or(DomainError::StaleOutcome)?;
        if active.id != deployment_id() || active.mission != arrival() {
            return Err(DomainError::StaleOutcome);
        }
        let outcome = MissionOutcome {
            id: OutcomeId::new(1).unwrap(),
            campaign: self.state.id(),
            deployment: active.id,
            mission: arrival(),
            expected_revision: self.state.revision(),
            elapsed_minutes: self.mission_minutes,
            cash_delta_pfennigs: 0,
            members: active
                .members
                .iter()
                .map(|&id| MemberOutcome {
                    id,
                    availability: Availability::Available,
                })
                .collect(),
        };
        self.state.apply_outcome(outcome)
    }

    pub fn report(&self, progress: &Progress) -> serde_json::Value {
        let result = self.state.outcomes().next();
        serde_json::json!({
            "id":self.state.id(),"revision":self.state.revision(),
            "deployment":self.state.active(),"outcome":result,
            "items":self.state.company().items(),
            "finances":self.state.finances(),
            "journal":self.state.journal().collect::<Vec<_>>(),
            "district":self.district.report(progress),
            "archive":self.archive.report(progress),
            "settlements":self.state.outcomes().count(),
            "elapsed_minutes":self.state.elapsed_minutes(),
            "headquarters":progress.base_lease().then_some("M01"),
            "archive_discrepancy":progress.manifest_mismatch(),
            "next_chapter":result.map(|_|"CH02"),
            "receipt":result.map(|_|progress.report())
        })
    }
}

pub(super) fn interact(
    progress: &mut Progress,
    session: Option<&mut Session>,
    person: Option<CharacterId>,
    action: Action,
    visit: Option<Revisit>,
) -> Feedback {
    let Some(session) = session else {
        return progress.use_action(action, visit);
    };
    let Some(person) = person.filter(|id| arrival_party().contains(id)) else {
        return Feedback::Unreachable;
    };
    if action == Action::Otto
        && let Some(message) = session.district.approach(progress.revisiting())
    {
        return message;
    }
    if action == Action::RepairLamp
        && !progress.revisiting()
        && session.district.answer() == Some(super::dialogue::Reply::Decline)
    {
        return Feedback::OttoDeclined;
    }
    if action == Action::Report {
        // Commit the scene report and its recipients only after settlement.
        let mut next = progress.clone();
        let feedback = next.use_action(action, visit);
        if feedback == Feedback::Reported {
            if let Err(err) = session.submit() {
                bevy::log::warn!("CH01 report rejected: {err}");
                return Feedback::ReportRejected;
            }
            session.archive.deliver(person, session.mission_minutes);
            *progress = next;
        }
        return feedback;
    }
    let result = progress.use_action(action, visit);
    if action.document_id().is_some() {
        session.archive.read(
            action,
            person,
            progress.revisiting(),
            session.mission_minutes,
        );
    }
    result
}

#[cfg(test)]
mod tests {
    use super::super::{BUNDLED_LAYOUT, mission::ARRIVAL_ACTIONS};
    use super::*;
    #[test]
    fn real_objectives_settle_once_and_revisit_is_not_a_second_job() {
        let layout: serde_json::Value = serde_json::from_str(BUNDLED_LAYOUT).unwrap();
        let visit = Some(serde_json::from_value(layout["revisit"].clone()).unwrap());
        for help in [false, true] {
            let mut s = Session::new(2).unwrap();
            let mut p = Progress::default();
            let start = s.state.clone();
            assert_eq!(
                interact(
                    &mut p,
                    Some(&mut s),
                    Some(arrival_party()[0]),
                    Action::Report,
                    visit
                ),
                Feedback::MissingObjectives
            );
            assert_eq!(s.state, start);
            if help {
                assert_eq!(
                    interact(
                        &mut p,
                        Some(&mut s),
                        Some(arrival_party()[0]),
                        Action::Otto,
                        visit
                    ),
                    Feedback::OttoQuestion
                );
                s.district
                    .reply(
                        &mut p,
                        arrival_party()[0],
                        super::super::dialogue::Reply::Accept,
                    )
                    .unwrap();
                interact(
                    &mut p,
                    Some(&mut s),
                    Some(arrival_party()[0]),
                    Action::RepairLamp,
                    visit,
                );
            }
            s.mission_minutes = 19;
            for action in ARRIVAL_ACTIONS {
                interact(
                    &mut p,
                    Some(&mut s),
                    Some(arrival_party()[0]),
                    action,
                    visit,
                );
            }
            let result = s.state.clone();
            assert_eq!(result.company().cash_pfennigs(), 0);
            assert_eq!(result.elapsed_minutes(), 19);
            assert!(p.base_lease() && p.manifest_mismatch());
            assert_eq!(
                s.report(&p)["receipt"]["objectives"][3]["id"],
                "CH01.main.04"
            );
            assert!(p.begin_revisit());
            assert_eq!(
                interact(
                    &mut p,
                    Some(&mut s),
                    Some(arrival_party()[0]),
                    Action::Report,
                    visit
                ),
                Feedback::AlreadyReported
            );
            interact(
                &mut p,
                Some(&mut s),
                Some(arrival_party()[0]),
                Action::Otto,
                visit,
            );
            assert_eq!(s.report(&p)["receipt"]["dry_room_offered"], help);
            assert_eq!(s.state, result);
            assert_eq!(s.state.outcomes().count(), 1);
        }
    }
    #[test]
    fn missing_reservation_does_not_commit_the_scene_report() {
        let mut s = Session::new(2).unwrap();
        s.state = CampaignState::new(s.state.id(), s.state.company().clone()).unwrap();
        let mut p = Progress::default();
        for a in &ARRIVAL_ACTIONS[..3] {
            p.use_action(*a, None);
        }
        assert_eq!(
            interact(
                &mut p,
                Some(&mut s),
                Some(arrival_party()[0]),
                Action::Report,
                None
            ),
            Feedback::ReportRejected
        );
        assert!(!p.begin_revisit());
        assert!(s.archive.speaker().is_none());
        assert_eq!(s.state.revision(), 0);
    }
}
#[cfg(test)]
mod inventory_tests {
    use super::super::mission::ARRIVAL_ACTIONS;
    use super::*;
    #[test]
    fn wearing_requires_the_holder_and_survives_revisit_until_reissued() {
        let mut s = Session::new(2).unwrap();
        let [a, b] = arrival_party();
        let mut p = Progress::default();
        for action in ARRIVAL_ACTIONS {
            interact(&mut p, Some(&mut s), Some(a), action, None);
        }
        assert!(s.toggle_jacket(a).is_err());
        s.issue_or_return(Supply::Jacket, a).unwrap();
        assert!(s.toggle_jacket(b).is_err());
        s.toggle_jacket(a).unwrap();
        assert!(p.begin_revisit());
        let mut restored = Session::restore(
            serde_json::from_slice(&serde_json::to_vec(&s.state).unwrap()).unwrap(),
            &p,
            2,
        )
        .unwrap();
        assert_eq!(
            restored.location(Supply::Jacket),
            Some(ItemLocation::Worn(a))
        );
        restored.issue_or_return(Supply::Jacket, b).unwrap();
        assert_eq!(
            restored.location(Supply::Jacket),
            Some(ItemLocation::Character(b))
        );
        restored.toggle_jacket(b).unwrap();
        restored.issue_or_return(Supply::Jacket, b).unwrap();
        assert_eq!(
            restored.location(Supply::Jacket),
            Some(ItemLocation::CompanyStorage)
        );
        assert_eq!(restored.state.company().items().len(), 2);
        assert_eq!(restored.state.outcomes().count(), 1);
    }
    #[test]
    fn stock_follows_people_across_reloads_without_replaying_the_debrief() {
        let mut s = Session::new(2).unwrap();
        let [first, second] = arrival_party();
        assert!(s.issue_or_return(Supply::Jacket, first).is_err());
        let mut p = Progress::default();
        for action in ARRIVAL_ACTIONS {
            interact(&mut p, Some(&mut s), Some(arrival_party()[0]), action, None);
        }
        let receipt = s.state.outcomes().next().unwrap().clone();
        s.issue_or_return(Supply::Jacket, first).unwrap();
        s.issue_or_return(Supply::FirstAid, second).unwrap();
        let json = serde_json::to_vec(&s.state).unwrap();
        let mut loaded = Session::restore(serde_json::from_slice(&json).unwrap(), &p, 2).unwrap();
        assert_eq!(
            loaded.location(Supply::Jacket),
            Some(ItemLocation::Character(first))
        );
        assert_eq!(
            loaded.location(Supply::FirstAid),
            Some(ItemLocation::Character(second))
        );
        loaded.issue_or_return(Supply::Jacket, second).unwrap();
        loaded.issue_or_return(Supply::Jacket, second).unwrap();
        assert_eq!(
            loaded.location(Supply::Jacket),
            Some(ItemLocation::CompanyStorage)
        );
        assert_eq!(loaded.state.company().items().len(), 2);
        assert_eq!(loaded.state.outcomes().next(), Some(&receipt));
        assert_eq!(loaded.state.outcomes().count(), 1);
    }
}
