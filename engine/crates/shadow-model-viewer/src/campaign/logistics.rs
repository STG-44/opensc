//! Company-side transfers. There is only one location per item.
//! Deployment reservations and field actions are handled separately.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VehicleState {
    pub id: VehicleId,
    pub condition_per_mille: u16,
    pub tank_ml: u32,
    pub fuel_ml: u32,
    pub seats: Vec<Option<CharacterId>>,
    pub cargo_slots: u16,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Transfer {
    pub campaign: CampaignId,
    pub expected_revision: u64,
    pub item: ItemInstanceId,
    pub from: ItemLocation,
    pub to: ItemLocation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SeatChange {
    pub campaign: CampaignId,
    pub expected_revision: u64,
    pub vehicle: VehicleId,
    pub seat: u16,
    pub person: CharacterId,
    pub boarding: bool,
}

impl CompanyState {
    pub fn with_vehicles(mut self, vehicles: Vec<VehicleState>) -> Result<Self, DomainError> {
        self.vehicles = vehicles;
        self.validate()?;
        Ok(self)
    }
    pub fn vehicles(&self) -> &[VehicleState] {
        &self.vehicles
    }

    fn cargo_count(&self, id: VehicleId) -> usize {
        self.items
            .iter()
            .filter(|i| i.location == ItemLocation::Vehicle(id))
            .count()
    }
    pub(super) fn seated(&self, person: CharacterId) -> bool {
        self.vehicles
            .iter()
            .any(|v| v.seats.contains(&Some(person)))
    }

    pub(super) fn validate_vehicles(&self) -> Result<(), DomainError> {
        let mut ids = BTreeSet::new();
        let mut occupants = BTreeSet::new();
        for vehicle in &self.vehicles {
            if !ids.insert(vehicle.id) {
                return Err(DomainError::DuplicateId);
            }
            if vehicle.condition_per_mille > 1000
                || vehicle.fuel_ml > vehicle.tank_ml
                || self.cargo_count(vehicle.id) > usize::from(vehicle.cargo_slots)
                || vehicle.seats.len() > usize::from(u16::MAX) + 1
            {
                return Err(DomainError::InvalidReservation);
            }
            for person in vehicle.seats.iter().flatten() {
                if !occupants.insert(*person) {
                    return Err(DomainError::DuplicateId);
                }
                if !self
                    .characters
                    .iter()
                    .any(|c| c.id == *person && c.availability == Availability::Available)
                {
                    return Err(DomainError::InvalidMembers);
                }
            }
        }
        if self
            .items
            .iter()
            .any(|i| matches!(i.location,ItemLocation::Vehicle(id) if !ids.contains(&id)))
        {
            return Err(DomainError::UnknownReference);
        }
        Ok(())
    }
}

impl CampaignState {
    fn check_company_order(&self, campaign: CampaignId, revision: u64) -> Result<(), DomainError> {
        if self.id() != campaign || self.revision() != revision {
            return Err(DomainError::StaleOutcome);
        }
        if self.active().is_some() {
            return Err(DomainError::DeploymentConflict);
        }
        Ok(())
    }

    pub fn change_seat(&mut self, change: SeatChange) -> Result<(), DomainError> {
        self.check_company_order(change.campaign, change.expected_revision)?;
        if change.boarding
            && (self.company.seated(change.person)
                || !self
                    .company
                    .characters
                    .iter()
                    .any(|p| p.id == change.person && p.availability == Availability::Available))
        {
            return Err(DomainError::InvalidMembers);
        }
        let seat = self
            .company
            .vehicles
            .iter_mut()
            .find(|v| v.id == change.vehicle)
            .and_then(|v| v.seats.get_mut(usize::from(change.seat)))
            .ok_or(DomainError::UnknownReference)?;
        if *seat != (!change.boarding).then_some(change.person) {
            return Err(DomainError::InvalidReservation);
        }
        *seat = change.boarding.then_some(change.person);
        self.record(Event::Seat(change));
        Ok(())
    }

    pub fn transfers(&self) -> impl Iterator<Item = Transfer> + '_ {
        self.history.events.iter().filter_map(|event| {
            if let Event::Transfer(t) = event {
                Some(*t)
            } else {
                None
            }
        })
    }

    pub fn transfer(&mut self, request: Transfer) -> Result<(), DomainError> {
        self.check_company_order(request.campaign, request.expected_revision)?;
        let index = self
            .company
            .items
            .iter()
            .position(|i| i.id == request.item)
            .ok_or(DomainError::UnknownReference)?;
        let item = &self.company.items[index];
        if item.location != request.from || request.from == request.to {
            return Err(DomainError::InvalidReservation);
        }
        if let ItemLocation::Worn(person) = request.to
            && (request.from != ItemLocation::Character(person)
                || item.wear_slot.is_none()
                || self
                    .company
                    .items
                    .iter()
                    .any(|other| other.location == request.to && other.wear_slot == item.wear_slot))
        {
            return Err(DomainError::InvalidReservation);
        }
        match request.to {
            ItemLocation::Character(id) | ItemLocation::Worn(id) => {
                if !self
                    .company
                    .characters
                    .iter()
                    .any(|c| c.id == id && c.availability == Availability::Available)
                {
                    return Err(DomainError::InvalidMembers);
                }
            }
            ItemLocation::Vehicle(id) => {
                let vehicle = self
                    .company
                    .vehicles
                    .iter()
                    .find(|v| v.id == id)
                    .ok_or(DomainError::UnknownReference)?;
                if self.company.cargo_count(id) >= usize::from(vehicle.cargo_slots) {
                    return Err(DomainError::InvalidReservation);
                }
            }
            ItemLocation::CompanyStorage => {}
        }
        self.company.items[index].location = request.to;
        self.record(Event::Transfer(request));
        Ok(())
    }
}
