//! Synthetic amounts, candidates and dates for testing only.
use super::*;

fn company(capacity: u16) -> CampaignState {
    let company = fixture()
        .company()
        .clone()
        .with_hiring(HiringPolicy {
            representative: character().id,
            capacity,
        })
        .unwrap();
    CampaignState::new(fixture().id(), company).unwrap()
}

fn proposal() -> HiringOffer {
    HiringOffer {
        id: OfferId::new(1).unwrap(),
        campaign: fixture().id(),
        candidate: second().id,
        profile: second().profile,
        role: RoleId::new(1).unwrap(),
        expires_minute: 15,
        first_wage: ObligationId::new(1).unwrap(),
        payday_minute: 15,
        guaranteed_pfennigs: 800,
    }
}

fn reply(s: &CampaignState, choice: Reply) -> HiringReply {
    HiringReply {
        campaign: s.id(),
        representative: character().id,
        offer: proposal().id,
        expected_revision: s.revision(),
        choice,
    }
}

fn reload(s: &CampaignState) -> CampaignState {
    let restored: CampaignState = serde_json::from_slice(&serde_json::to_vec(s).unwrap()).unwrap();
    restored.validate().unwrap();
    assert_eq!(&restored, s);
    restored
}

fn advance(s: &mut CampaignState) {
    s.begin_deployment(deployment()).unwrap();
    let mut result = outcome(s);
    result.cash_delta_pfennigs = 0;
    s.apply_outcome(result).unwrap();
}

#[test]
fn one_hire_one_accrual_one_payment_through_replay() {
    let mut s = company(2);
    let offer = proposal();
    s.receive_offer(offer).unwrap();
    let yes = reply(&s, Reply::Accept);
    let mut s = reload(&s);
    assert_eq!(s.answer_offer(yes), Ok(ApplyResult::Applied));
    assert_eq!(s.revision(), 2);
    assert_eq!(s.company().characters(), &[character(), second()]);
    assert_eq!(
        s.finances(),
        FinancialSummary {
            cash_pfennigs: 1000,
            outstanding_pfennigs: 800,
            due_pfennigs: 0,
            postings: 2,
        }
    );
    assert_eq!(
        s.journal().last(),
        Some(Posting {
            source: Source::Accrual(offer.first_wage),
            debit: Account::Wages,
            credit: Account::Payable,
            pfennigs: 800,
        })
    );
    assert_eq!(
        s.hiring_offer(offer.id),
        Some((&offer, HiringStatus::Hired))
    );
    assert_eq!(
        s.pay_due(s.id(), offer.first_wage),
        Err(DomainError::InvalidObligation)
    );
    let mut s = reload(&s);
    advance(&mut s);
    assert_eq!(s.finances().due_pfennigs, 800);
    s.pay_due(s.id(), offer.first_wage).unwrap();
    let mut s = reload(&s);
    assert_eq!(
        s.hiring_offer(offer.id).unwrap().1,
        HiringStatus::FirstWagePaid
    );
    let paid = s.clone();
    assert_eq!(s.receive_offer(offer), Ok(ApplyResult::AlreadyApplied));
    assert_eq!(s.answer_offer(yes), Ok(ApplyResult::AlreadyApplied));
    assert_eq!(
        s.pay_due(s.id(), offer.first_wage),
        Ok(ApplyResult::AlreadyApplied)
    );
    assert_eq!(s, paid);
    assert_eq!(
        s.finances(),
        FinancialSummary {
            cash_pfennigs: 200,
            outstanding_pfennigs: 0,
            due_pfennigs: 0,
            postings: 3,
        }
    );
    let mut job = deployment();
    job.id = DeploymentId::new(2).unwrap();
    job.members = vec![offer.candidate];
    s.begin_deployment(job).unwrap();
    reload(&s);
}

#[test]
fn silent_expiry_and_decline_are_distinct_and_final() {
    for decline in [false, true] {
        let mut s = company(2);
        s.receive_offer(proposal()).unwrap();
        if decline {
            s.answer_offer(reply(&s, Reply::Decline)).unwrap();
        }
        advance(&mut s);
        let mut s = reload(&s);
        let (status, error) = if decline {
            (HiringStatus::Declined, DomainError::StaleOffer)
        } else {
            (HiringStatus::Expired, DomainError::OfferExpired)
        };
        assert_eq!(s.hiring_offer(proposal().id).unwrap().1, status);
        let before = s.clone();
        assert_eq!(s.answer_offer(reply(&s, Reply::Accept)), Err(error));
        assert_eq!(s, before);
        assert_eq!(s.company(), company(2).company());
        assert_eq!(s.finances(), fixture().finances());
    }
}

#[test]
fn terms_and_both_identities_cannot_be_replaced_or_double_booked() {
    let mut s = company(3);
    let first = proposal();
    s.receive_offer(first).unwrap();
    let before = s.clone();
    let other = HiringOffer {
        id: OfferId::new(2).unwrap(),
        ..first
    };
    for collision in [
        HiringOffer {
            guaranteed_pfennigs: 1,
            ..first
        },
        HiringOffer {
            first_wage: ObligationId::new(2).unwrap(),
            ..other
        },
        HiringOffer {
            candidate: CharacterId::new(3).unwrap(),
            ..other
        },
    ] {
        assert_eq!(s.receive_offer(collision), Err(DomainError::DuplicateId));
    }
    assert_eq!(
        s.accrue(expense(1, Cost::Rent, 100)),
        Err(DomainError::DuplicateId)
    );
    assert_eq!(s, before);
}

#[test]
fn unavailable_or_unauthorized_signers_and_foreign_replies_are_rejected() {
    let mut s = company(2);
    assert!(fixture().receive_offer(proposal()).is_err());
    s.receive_offer(HiringOffer {
        expires_minute: 16,
        payday_minute: 16,
        ..proposal()
    })
    .unwrap();
    let yes = reply(&s, Reply::Accept);
    let before = s.clone();
    for invalid in [
        HiringReply {
            representative: second().id,
            ..yes
        },
        HiringReply {
            campaign: CampaignId::new(2).unwrap(),
            ..yes
        },
    ] {
        assert_eq!(s.answer_offer(invalid), Err(DomainError::Unauthorized));
    }
    assert_eq!(s, before);
    s.begin_deployment(deployment()).unwrap();
    assert_eq!(
        s.answer_offer(reply(&s, Reply::Accept)),
        Err(DomainError::DeploymentConflict)
    );
    let mut result = outcome(&s);
    result.members[0].availability = Availability::Unavailable;
    s.apply_outcome(result).unwrap();
    let before = s.clone();
    assert_eq!(
        s.answer_offer(reply(&s, Reply::Accept)),
        Err(DomainError::Unauthorized)
    );
    assert_eq!(s, before);
}

#[test]
fn recheck_capacity_revision_unpaid_bills_and_overflow_before_signing() {
    for (capacity, debt, expected) in [
        (1, 1, DomainError::RosterFull),
        (2, 201, DomainError::InsufficientFunds),
        (2, i64::MAX, DomainError::Overflow),
    ] {
        let mut s = company(capacity);
        s.receive_offer(proposal()).unwrap();
        let old = reply(&s, Reply::Accept);
        s.accrue(expense(2, Cost::Rent, debt)).unwrap();
        let before = s.clone();
        assert_eq!(s.answer_offer(old), Err(DomainError::StaleOffer));
        assert_eq!(s.answer_offer(reply(&s, Reply::Accept)), Err(expected));
        assert_eq!(s, before);
        s.answer_offer(reply(&s, Reply::Decline)).unwrap();
        reload(&s);
    }
}

#[test]
fn malformed_terms_duplicate_or_reordered_answers_fail_replay() {
    let mut s = company(2);
    for bad in [
        HiringOffer {
            guaranteed_pfennigs: 0,
            ..proposal()
        },
        HiringOffer {
            payday_minute: 14,
            ..proposal()
        },
        HiringOffer {
            expires_minute: 0,
            ..proposal()
        },
        HiringOffer {
            campaign: CampaignId::new(2).unwrap(),
            ..proposal()
        },
    ] {
        assert!(s.receive_offer(bad).is_err());
        assert_eq!(s.revision(), 0);
    }
    s.receive_offer(proposal()).unwrap();
    s.answer_offer(reply(&s, Reply::Accept)).unwrap();
    let mut invalid = s.history.clone();
    invalid.events.swap(0, 1);
    assert!(CampaignState::try_from(invalid).is_err());
    let mut duplicate = s.history.clone();
    duplicate.events.push(duplicate.events[1].clone());
    duplicate.revision += 1;
    assert_eq!(
        CampaignState::try_from(duplicate),
        Err(DomainError::InvalidHistory)
    );
}
