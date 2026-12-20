//! Minimal company journal derived from accepted campaign commands.
//! Cash, expenses and outstanding debts are separate. Amounts are pfennigs.
use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cost {
    Wages(CharacterId),
    Rent,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Obligation {
    pub id: ObligationId,
    pub campaign: CampaignId,
    pub reason: Cost,
    pub due_minute: u64,
    pub pfennigs: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Account {
    Cash,
    Capital,
    MissionIncome,
    MissionExpense,
    Wages,
    Rent,
    Payable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Opening,
    Mission(OutcomeId),
    Accrual(ObligationId),
    Payment(ObligationId),
}

/// Each accepted transfer debits and credits exactly the same amount.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Posting {
    pub source: Source,
    pub debit: Account,
    pub credit: Account,
    pub pfennigs: i64,
}

impl Posting {
    fn accrual(bill: &Obligation) -> Self {
        Self {
            source: Source::Accrual(bill.id),
            debit: match bill.reason {
                Cost::Wages(_) => Account::Wages,
                Cost::Rent => Account::Rent,
            },
            credit: Account::Payable,
            pfennigs: bill.pfennigs,
        }
    }

    fn mission(o: &MissionOutcome) -> Option<Self> {
        use Account::*;
        let (debit, credit) = match o.cash_delta_pfennigs.cmp(&0) {
            std::cmp::Ordering::Greater => (Cash, MissionIncome),
            std::cmp::Ordering::Less => (MissionExpense, Cash),
            std::cmp::Ordering::Equal => return None,
        };
        Some(Self {
            source: Source::Mission(o.id),
            debit,
            credit,
            pfennigs: o.cash_delta_pfennigs.checked_abs()?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct FinancialSummary {
    pub cash_pfennigs: i64,
    pub outstanding_pfennigs: i64,
    pub due_pfennigs: i64,
    pub postings: usize,
}

impl CampaignState {
    pub fn journal(&self) -> impl Iterator<Item = Posting> + '_ {
        let opening = self.history.initial_company.cash_pfennigs();
        let initial = (opening > 0).then_some(Posting {
            source: Source::Opening,
            debit: Account::Cash,
            credit: Account::Capital,
            pfennigs: opening,
        });
        initial
            .into_iter()
            .chain(self.history.events.iter().filter_map(|event| match event {
                Event::Settle(o) => Posting::mission(o),
                Event::Accrue(b) => Some(Posting::accrual(b)),
                Event::Answer(reply) if reply.choice == Reply::Accept => {
                    let offer = &self.offers[&reply.offer].0;
                    Some(Posting::accrual(&self.obligations[&offer.first_wage].0))
                }
                Event::Pay(id) => self.obligations.get(id).map(|(b, _)| Posting {
                    source: Source::Payment(*id),
                    debit: Account::Payable,
                    credit: Account::Cash,
                    pfennigs: b.pfennigs,
                }),
                _ => None,
            }))
    }

    pub fn finances(&self) -> FinancialSummary {
        let mut summary = FinancialSummary {
            cash_pfennigs: self.company.cash_pfennigs(),
            outstanding_pfennigs: 0,
            due_pfennigs: 0,
            postings: self.journal().count(),
        };
        // Outstanding sums are checked on accrual, and can only decrease
        // until the next accrual.
        for (bill, paid) in self.obligations.values() {
            if !paid {
                summary.outstanding_pfennigs += bill.pfennigs;
                if bill.due_minute <= self.elapsed_minutes() {
                    summary.due_pfennigs += bill.pfennigs;
                }
            }
        }
        summary
    }

    pub fn accrue(&mut self, bill: Obligation) -> Result<ApplyResult, DomainError> {
        if bill.campaign != self.id() || bill.pfennigs <= 0 {
            return Err(DomainError::InvalidObligation);
        }
        if let Some((old, _)) = self.obligations.get(&bill.id) {
            return if *old == bill {
                Ok(ApplyResult::AlreadyApplied)
            } else {
                Err(DomainError::DuplicateId)
            };
        }
        if self.offers.values().any(|(o, _)| o.first_wage == bill.id) {
            return Err(DomainError::DuplicateId);
        }
        if let Cost::Wages(person) = bill.reason
            && !self.company.characters.iter().any(|p| p.id == person)
        {
            return Err(DomainError::UnknownReference);
        }
        self.finances()
            .outstanding_pfennigs
            .checked_add(bill.pfennigs)
            .ok_or(DomainError::Overflow)?;
        self.obligations.insert(bill.id, (bill, false));
        self.record(Event::Accrue(bill));
        Ok(ApplyResult::Applied)
    }

    /// A scheduled rent or wage payment is keyed by its original obligation.
    pub fn pay_due(
        &mut self,
        campaign: CampaignId,
        id: ObligationId,
    ) -> Result<ApplyResult, DomainError> {
        if campaign != self.id() {
            return Err(DomainError::UnknownReference);
        }
        let (bill, paid) = self
            .obligations
            .get_mut(&id)
            .ok_or(DomainError::UnknownReference)?;
        if *paid {
            return Ok(ApplyResult::AlreadyApplied);
        }
        if bill.due_minute > self.elapsed_minutes {
            return Err(DomainError::InvalidObligation);
        }
        let next = self
            .company
            .cash_pfennigs
            .checked_sub(bill.pfennigs)
            .ok_or(DomainError::Overflow)?;
        if next < 0 {
            return Err(DomainError::InsufficientFunds);
        }
        self.company.cash_pfennigs = next;
        *paid = true;
        self.record(Event::Pay(id));
        Ok(ApplyResult::Applied)
    }
}
