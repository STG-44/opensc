//! A candidate offers fixed terms. A company representative may accept or
//! decline those exact terms at HQ. The first guaranteed wage is earned at
//! signing and payable on the agreed campaign minute. No recurring payroll.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiringPolicy {
    pub representative: CharacterId,
    pub capacity: u16,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiringOffer {
    pub id: OfferId,
    pub campaign: CampaignId,
    pub candidate: CharacterId,
    pub profile: CharacterProfileId,
    pub role: RoleId,
    pub expires_minute: u64,
    pub first_wage: ObligationId,
    pub payday_minute: u64,
    pub guaranteed_pfennigs: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Reply {
    Accept,
    Decline,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HiringReply {
    pub campaign: CampaignId,
    pub offer: OfferId,
    pub representative: CharacterId,
    pub expected_revision: u64,
    pub choice: Reply,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HiringStatus {
    Offered,
    Declined,
    Expired,
    Hired,
    FirstWagePaid,
}

impl CompanyState {
    pub fn with_hiring(mut self, policy: HiringPolicy) -> Result<Self, DomainError> {
        self.hiring = Some(policy);
        self.validate()?;
        Ok(self)
    }

    pub(super) fn validate_hiring(&self) -> Result<(), DomainError> {
        if let Some(policy) = self.hiring {
            if !self
                .characters
                .iter()
                .any(|p| p.id == policy.representative)
            {
                return Err(DomainError::UnknownReference);
            }
            if self.characters.len() > usize::from(policy.capacity) {
                return Err(DomainError::RosterFull);
            }
        }
        Ok(())
    }
}

impl CampaignState {
    pub fn hiring_offer(&self, id: OfferId) -> Option<(&HiringOffer, HiringStatus)> {
        let (terms, answer) = self.offers.get(&id)?;
        let status = match answer.map(|r| r.choice) {
            Some(Reply::Decline) => HiringStatus::Declined,
            Some(Reply::Accept) if self.obligations[&terms.first_wage].1 => {
                HiringStatus::FirstWagePaid
            }
            Some(Reply::Accept) => HiringStatus::Hired,
            None if self.elapsed_minutes >= terms.expires_minute => HiringStatus::Expired,
            None => HiringStatus::Offered,
        };
        Some((terms, status))
    }

    /// Only authored candidate proposals enter this journal. A reply
    /// references the immutable proposal and cannot substitute new terms.
    pub fn receive_offer(&mut self, offer: HiringOffer) -> Result<ApplyResult, DomainError> {
        if self.company.hiring.is_none() || offer.campaign != self.id() {
            return Err(DomainError::InvalidOffer);
        }
        if let Some((previous, _)) = self.offers.get(&offer.id) {
            return if previous == &offer {
                Ok(ApplyResult::AlreadyApplied)
            } else {
                Err(DomainError::DuplicateId)
            };
        }
        if offer.guaranteed_pfennigs <= 0 || offer.payday_minute < offer.expires_minute {
            return Err(DomainError::InvalidOffer);
        }
        if offer.expires_minute <= self.elapsed_minutes {
            return Err(DomainError::OfferExpired);
        }
        if self.obligations.contains_key(&offer.first_wage)
            || self
                .company
                .characters
                .iter()
                .any(|p| p.id == offer.candidate)
            || self.offers.values().any(|(old, reply)| {
                old.first_wage == offer.first_wage
                    || (old.candidate == offer.candidate
                        && (old.profile != offer.profile
                            || (reply.is_none() && old.expires_minute > self.elapsed_minutes)))
            })
        {
            return Err(DomainError::DuplicateId);
        }
        self.offers.insert(offer.id, (offer, None));
        self.record(Event::Offer(offer));
        Ok(ApplyResult::Applied)
    }

    pub fn answer_offer(&mut self, reply: HiringReply) -> Result<ApplyResult, DomainError> {
        let policy = self.company.hiring.ok_or(DomainError::Unauthorized)?;
        if reply.campaign != self.id() || reply.representative != policy.representative {
            return Err(DomainError::Unauthorized);
        }
        let &(offer, previous) = self
            .offers
            .get(&reply.offer)
            .ok_or(DomainError::UnknownReference)?;
        if let Some(previous) = previous {
            return if previous == reply {
                Ok(ApplyResult::AlreadyApplied)
            } else {
                Err(DomainError::StaleOffer)
            };
        }
        if self.elapsed_minutes >= offer.expires_minute {
            return Err(DomainError::OfferExpired);
        }
        if self.active.is_some() {
            return Err(DomainError::DeploymentConflict);
        }
        if self.revision() != reply.expected_revision {
            return Err(DomainError::StaleOffer);
        }
        if !self
            .company
            .characters
            .iter()
            .any(|p| p.id == policy.representative && p.availability == Availability::Available)
        {
            return Err(DomainError::Unauthorized);
        }
        if reply.choice == Reply::Accept {
            if self.company.characters.len() >= usize::from(policy.capacity) {
                return Err(DomainError::RosterFull);
            }
            let report = self.finances();
            let committed = report
                .outstanding_pfennigs
                .checked_add(offer.guaranteed_pfennigs)
                .ok_or(DomainError::Overflow)?;
            if committed > report.cash_pfennigs {
                return Err(DomainError::InsufficientFunds);
            }
            // Receipt reserved both IDs. No fallible operations or separate
            // accrual command between roster insertion and wage recognition.
            let bill = Obligation {
                id: offer.first_wage,
                campaign: offer.campaign,
                reason: Cost::Wages(offer.candidate),
                due_minute: offer.payday_minute,
                pfennigs: offer.guaranteed_pfennigs,
            };
            self.company.characters.push(CharacterState {
                id: offer.candidate,
                profile: offer.profile,
                availability: Availability::Available,
            });
            self.obligations.insert(bill.id, (bill, false));
        }
        self.offers.get_mut(&offer.id).unwrap().1 = Some(reply);
        self.record(Event::Answer(reply));
        Ok(ApplyResult::Applied)
    }
}
