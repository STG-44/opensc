//! Initial pure campaign domain. No Bevy runtime entities or asset dependencies.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeSet, num::NonZeroU64};

macro_rules! id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(NonZeroU64);
        impl $name {
            pub fn new(value: u64) -> Option<Self> {
                NonZeroU64::new(value).map(Self)
            }
        }
    };
}

id!(CampaignId);
id!(CharacterId);
id!(CharacterProfileId);
id!(ItemInstanceId);
id!(ItemDefinitionId);
id!(DeploymentId);
id!(MissionId);
id!(VehicleId);
id!(ObligationId);
id!(OfferId);
id!(RoleId);

mod hiring;
pub use hiring::{HiringOffer, HiringPolicy, HiringReply, HiringStatus, Reply};

mod ledger;
pub use ledger::{Account, Cost, FinancialSummary, Obligation, Posting, Source};

mod logistics;
pub use logistics::{SeatChange, Transfer, VehicleState};
id!(OutcomeId);

pub const SCHEMA_VERSION: u32 = 1;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    Unavailable,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CharacterState {
    pub id: CharacterId,
    pub profile: CharacterProfileId,
    pub availability: Availability,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Owner {
    Company,
    Character(CharacterId),
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemLocation {
    CompanyStorage,
    Vehicle(VehicleId),
    Character(CharacterId),
    Worn(CharacterId),
}

impl ItemLocation {
    pub fn carrier(self) -> Option<CharacterId> {
        match self {
            Self::Character(id) | Self::Worn(id) => Some(id),
            Self::CompanyStorage | Self::Vehicle(_) => None,
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Ord, PartialOrd, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WearSlot {
    Outerwear,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ItemState {
    pub id: ItemInstanceId,
    pub definition: ItemDefinitionId,
    pub owner: Owner,
    pub location: ItemLocation,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wear_slot: Option<WearSlot>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompanyState {
    cash_pfennigs: i64,
    characters: Vec<CharacterState>,
    items: Vec<ItemState>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    vehicles: Vec<VehicleState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    hiring: Option<HiringPolicy>,
}

impl CompanyState {
    pub fn new(cash_pfennigs: i64, characters: Vec<CharacterState>, items: Vec<ItemState>) -> Self {
        Self {
            cash_pfennigs,
            characters,
            items,
            vehicles: vec![],
            hiring: None,
        }
    }

    pub fn cash_pfennigs(&self) -> i64 {
        self.cash_pfennigs
    }
    pub fn characters(&self) -> &[CharacterState] {
        &self.characters
    }
    pub fn items(&self) -> &[ItemState] {
        &self.items
    }

    fn validate(&self) -> Result<(), DomainError> {
        if self.cash_pfennigs < 0 {
            return Err(DomainError::InsufficientFunds);
        }
        let people: BTreeSet<_> = self.characters.iter().map(|c| c.id).collect();
        if people.len() != self.characters.len() || !unique(self.items.iter().map(|i| i.id)) {
            return Err(DomainError::DuplicateId);
        }
        let mut occupied = BTreeSet::new();
        for item in &self.items {
            if matches!(item.owner, Owner::Character(id) if !people.contains(&id))
                || item
                    .location
                    .carrier()
                    .is_some_and(|id| !people.contains(&id))
            {
                return Err(DomainError::UnknownReference);
            }
            if let ItemLocation::Worn(person) = item.location {
                let slot = item.wear_slot.ok_or(DomainError::InvalidReservation)?;
                if !occupied.insert((person, slot)) {
                    return Err(DomainError::InvalidReservation);
                }
            }
        }
        self.validate_hiring()?;
        self.validate_vehicles()
    }
}

fn unique<T: Ord>(mut values: impl Iterator<Item = T>) -> bool {
    let mut seen = BTreeSet::new();
    values.all(|value| seen.insert(value))
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Deployment {
    pub id: DeploymentId,
    pub mission: MissionId,
    pub members: Vec<CharacterId>,
    pub items: Vec<ItemInstanceId>,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MemberOutcome {
    pub id: CharacterId,
    pub availability: Availability,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MissionOutcome {
    pub id: OutcomeId,
    pub campaign: CampaignId,
    pub deployment: DeploymentId,
    pub mission: MissionId,
    pub expected_revision: u64,
    pub elapsed_minutes: u64,
    pub cash_delta_pfennigs: i64,
    pub members: Vec<MemberOutcome>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApplyResult {
    Applied,
    AlreadyApplied,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DomainError {
    UnsupportedVersion,
    DuplicateId,
    UnknownReference,
    InsufficientFunds,
    Overflow,
    DeploymentConflict,
    InvalidMembers,
    InvalidReservation,
    InvalidObligation,
    InvalidOffer,
    OfferExpired,
    StaleOffer,
    Unauthorized,
    RosterFull,
    StaleOutcome,
    ConflictingOutcome,
    InvalidHistory,
}

impl std::fmt::Display for DomainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "campaign: {self:?}")
    }
}
impl std::error::Error for DomainError {}

// Retain the reservations as well as their results. A list of results alone
// cannot establish which people were available or which items were reserved.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Event {
    Transfer(Transfer),
    Accrue(Obligation),
    Offer(HiringOffer),
    Answer(HiringReply),
    Pay(ObligationId),
    Seat(SeatChange),
    Deploy(Deployment),
    Settle(MissionOutcome),
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct History {
    schema_version: u32,
    id: CampaignId,
    initial_company: CompanyState,
    revision: u64,
    events: Vec<Event>,
}

/// Authoritative outside the tactical scene. Only the initial state and
/// accepted commands are serialized. Reconstruct projections on every load.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "History")]
pub struct CampaignState {
    #[serde(flatten)]
    history: History,
    #[serde(skip)]
    company: CompanyState,
    #[serde(skip)]
    elapsed_minutes: u64,
    #[serde(skip)]
    active: Option<Deployment>,
    #[serde(skip)]
    obligations: std::collections::BTreeMap<ObligationId, (Obligation, bool)>,
    #[serde(skip)]
    offers: std::collections::BTreeMap<OfferId, (HiringOffer, Option<HiringReply>)>,
}

impl TryFrom<History> for CampaignState {
    type Error = DomainError;
    fn try_from(record: History) -> Result<Self, DomainError> {
        if record.schema_version != SCHEMA_VERSION {
            return Err(DomainError::UnsupportedVersion);
        }
        if record.revision != record.events.len() as u64 {
            return Err(DomainError::InvalidHistory);
        }
        let mut state = Self::new(record.id, record.initial_company)?;
        for event in record.events {
            let previous = state.revision();
            match event {
                Event::Offer(offer) => {
                    state.receive_offer(offer)?;
                }
                Event::Answer(reply) => {
                    state.answer_offer(reply)?;
                }
                Event::Accrue(bill) => {
                    state.accrue(bill)?;
                }
                Event::Pay(id) => {
                    state.pay_due(state.id(), id)?;
                }
                Event::Transfer(t) => state.transfer(t)?,
                Event::Seat(change) => state.change_seat(change)?,
                Event::Deploy(d) => state.begin_deployment(d)?,
                Event::Settle(o) => {
                    state.apply_outcome(o)?;
                }
            }
            // Repeated commands are safe at the API boundary but each saved
            // record must reconstruct exactly one accepted event.
            if state.revision() != previous + 1 {
                return Err(DomainError::InvalidHistory);
            }
        }
        Ok(state)
    }
}

impl CampaignState {
    pub fn new(id: CampaignId, company: CompanyState) -> Result<Self, DomainError> {
        company.validate()?;
        Ok(Self {
            history: History {
                schema_version: SCHEMA_VERSION,
                id,
                initial_company: company.clone(),
                revision: 0,
                events: Vec::new(),
            },
            company,
            elapsed_minutes: 0,
            active: None,
            obligations: Default::default(),
            offers: Default::default(),
        })
    }

    pub fn revision(&self) -> u64 {
        self.history.revision
    }
    pub fn id(&self) -> CampaignId {
        self.history.id
    }
    pub fn elapsed_minutes(&self) -> u64 {
        self.elapsed_minutes
    }
    pub fn company(&self) -> &CompanyState {
        &self.company
    }
    pub fn active(&self) -> Option<&Deployment> {
        self.active.as_ref()
    }
    pub fn outcomes(&self) -> impl DoubleEndedIterator<Item = &MissionOutcome> {
        self.history.events.iter().filter_map(|event| match event {
            Event::Settle(outcome) => Some(outcome),
            _ => None,
        })
    }

    /// For diagnostics and a final consistency check at persistence boundaries.
    pub fn validate(&self) -> Result<(), DomainError> {
        if &Self::try_from(self.history.clone())? != self {
            return Err(DomainError::InvalidHistory);
        }
        Ok(())
    }

    fn record(&mut self, event: Event) {
        self.history.events.push(event);
        self.history.revision = self.history.events.len() as u64;
    }

    pub fn begin_deployment(&mut self, deployment: Deployment) -> Result<(), DomainError> {
        if self.active.is_some() || self.outcomes().any(|o| o.deployment == deployment.id) {
            return Err(DomainError::DeploymentConflict);
        }
        if deployment.members.is_empty() || !unique(deployment.members.iter().copied()) {
            return Err(DomainError::InvalidMembers);
        }
        if !unique(deployment.items.iter().copied()) {
            return Err(DomainError::DuplicateId);
        }
        for id in &deployment.members {
            let member = self
                .company
                .characters
                .iter()
                .find(|c| c.id == *id)
                .ok_or(DomainError::UnknownReference)?;
            if member.availability != Availability::Available || self.company.seated(*id) {
                return Err(DomainError::InvalidMembers);
            }
        }
        for id in &deployment.items {
            let item = self
                .company
                .items
                .iter()
                .find(|i| i.id == *id)
                .ok_or(DomainError::UnknownReference)?;
            if matches!(item.location, ItemLocation::Vehicle(_))
                || matches!(item.owner, Owner::Character(c) if !deployment.members.contains(&c))
                || item
                    .location
                    .carrier()
                    .is_some_and(|c| !deployment.members.contains(&c))
            {
                return Err(DomainError::InvalidReservation);
            }
        }
        self.active = Some(deployment.clone());
        self.record(Event::Deploy(deployment));
        Ok(())
    }

    pub fn apply_outcome(&mut self, outcome: MissionOutcome) -> Result<ApplyResult, DomainError> {
        if let Some(previous) = self.outcomes().find(|o| o.id == outcome.id) {
            return if previous == &outcome {
                Ok(ApplyResult::AlreadyApplied)
            } else {
                Err(DomainError::ConflictingOutcome)
            };
        }
        let active = self.active.as_ref().ok_or(DomainError::StaleOutcome)?;
        if outcome.campaign != self.id()
            || outcome.deployment != active.id
            || outcome.mission != active.mission
            || outcome.expected_revision != self.revision()
        {
            return Err(DomainError::StaleOutcome);
        }
        if outcome.members.len() != active.members.len()
            || !unique(outcome.members.iter().map(|m| m.id))
            || outcome
                .members
                .iter()
                .any(|m| !active.members.contains(&m.id))
        {
            return Err(DomainError::InvalidMembers);
        }
        let cash = self
            .company
            .cash_pfennigs
            .checked_add(outcome.cash_delta_pfennigs)
            .ok_or(DomainError::Overflow)?;
        if cash < 0 {
            return Err(DomainError::InsufficientFunds);
        }
        let elapsed = self
            .elapsed_minutes
            .checked_add(outcome.elapsed_minutes)
            .ok_or(DomainError::Overflow)?;

        // All checks precede mutation. No clone of the accumulated campaign.
        for person in &mut self.company.characters {
            if let Some(m) = outcome.members.iter().find(|m| m.id == person.id) {
                person.availability = m.availability;
            }
        }
        self.company.cash_pfennigs = cash;
        self.elapsed_minutes = elapsed;
        self.active = None;
        self.record(Event::Settle(outcome));
        Ok(ApplyResult::Applied)
    }
}

#[cfg(test)]
mod tests;
