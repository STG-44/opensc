use super::*;

fn character() -> CharacterState {
    CharacterState {
        id: CharacterId::new(1).unwrap(),
        profile: CharacterProfileId::new(1).unwrap(),
        availability: Availability::Available,
    }
}

fn fixture() -> CampaignState {
    CampaignState::new(
        CampaignId::new(1).unwrap(),
        CompanyState::new(1000, vec![character()], vec![]),
    )
    .unwrap()
}

fn deployment() -> Deployment {
    Deployment {
        id: DeploymentId::new(1).unwrap(),
        mission: MissionId::new(1).unwrap(),
        members: vec![character().id],
        items: vec![],
    }
}

fn outcome(state: &CampaignState) -> MissionOutcome {
    MissionOutcome {
        id: OutcomeId::new(1).unwrap(),
        campaign: state.id(),
        deployment: deployment().id,
        mission: deployment().mission,
        expected_revision: state.revision(),
        elapsed_minutes: 15,
        cash_delta_pfennigs: 250,
        members: vec![MemberOutcome {
            id: character().id,
            availability: Availability::Available,
        }],
    }
}

#[test]
fn rejects_zero_ids_and_duplicate_people() {
    assert!(CharacterId::new(0).is_none());
    assert!(serde_json::from_str::<CharacterId>("0").is_err());
    assert_eq!(
        CampaignState::new(
            CampaignId::new(1).unwrap(),
            CompanyState::new(1000, vec![character(), character()], vec![])
        ),
        Err(DomainError::DuplicateId)
    );
}

#[test]
fn rejects_missing_item_owner() {
    let item = ItemState {
        id: ItemInstanceId::new(1).unwrap(),
        definition: ItemDefinitionId::new(1).unwrap(),
        owner: Owner::Character(CharacterId::new(2).unwrap()),
        wear_slot: None,
        location: ItemLocation::CompanyStorage,
    };
    assert_eq!(
        CampaignState::new(
            CampaignId::new(1).unwrap(),
            CompanyState::new(1000, vec![character()], vec![item])
        ),
        Err(DomainError::UnknownReference)
    );
}

#[test]
fn settlement_roundtrip_and_replay() {
    let mut state = fixture();
    state.begin_deployment(deployment()).unwrap();
    let result = outcome(&state);
    assert_eq!(
        state.apply_outcome(result.clone()),
        Ok(ApplyResult::Applied)
    );
    assert_eq!(state.company().cash_pfennigs(), 1250);
    assert_eq!(state.elapsed_minutes(), 15);
    let encoded = serde_json::to_string(&state).unwrap();
    let mut restored: CampaignState = serde_json::from_str(&encoded).unwrap();
    restored.validate().unwrap();
    assert_eq!(restored, state);
    assert_eq!(
        restored.apply_outcome(result.clone()),
        Ok(ApplyResult::AlreadyApplied)
    );
    assert_eq!(restored, state);
    let mut conflict = result;
    conflict.cash_delta_pfennigs = 251;
    assert_eq!(
        restored.apply_outcome(conflict),
        Err(DomainError::ConflictingOutcome)
    );
    assert_eq!(restored, state);
}

#[test]
fn stale_and_unaffordable_outcomes_are_atomic() {
    let mut state = fixture();
    state.begin_deployment(deployment()).unwrap();
    let before = state.clone();
    let mut bad = outcome(&state);
    bad.expected_revision = 0;
    assert_eq!(state.apply_outcome(bad), Err(DomainError::StaleOutcome));
    assert_eq!(state, before);
    let mut bad = outcome(&state);
    bad.cash_delta_pfennigs = -1001;
    assert_eq!(
        state.apply_outcome(bad),
        Err(DomainError::InsufficientFunds)
    );
    assert_eq!(state, before);
}

#[test]
fn active_deployment_roundtrip_and_version_guard() {
    let mut state = fixture();
    state.begin_deployment(deployment()).unwrap();
    let encoded = serde_json::to_value(&state).unwrap();
    let restored: CampaignState = serde_json::from_value(encoded.clone()).unwrap();
    restored.validate().unwrap();
    assert_eq!(restored, state);
    let mut wrong = encoded;
    wrong["schema_version"] = serde_json::json!(2);
    assert!(serde_json::from_value::<CampaignState>(wrong).is_err());
}

#[test]
fn rejects_duplicate_deployment_and_wrong_members() {
    let mut state = fixture();
    state.begin_deployment(deployment()).unwrap();
    let before = state.clone();
    assert_eq!(
        state.begin_deployment(deployment()),
        Err(DomainError::DeploymentConflict)
    );
    let mut bad = outcome(&state);
    bad.members[0].id = CharacterId::new(2).unwrap();
    assert_eq!(state.apply_outcome(bad), Err(DomainError::InvalidMembers));
    assert_eq!(state, before);
}

fn second() -> CharacterState {
    CharacterState {
        id: CharacterId::new(2).unwrap(),
        profile: CharacterProfileId::new(22).unwrap(),
        ..character()
    }
}

fn item() -> ItemState {
    ItemState {
        id: ItemInstanceId::new(71).unwrap(),
        definition: ItemDefinitionId::new(8).unwrap(),
        owner: Owner::Company,
        wear_slot: None,
        location: ItemLocation::Character(second().id),
    }
}

#[test]
fn reservation_respects_both_holder_and_owner() {
    let mut i = item();
    for (owner, location) in [
        (Owner::Company, ItemLocation::Character(second().id)),
        (Owner::Character(second().id), ItemLocation::CompanyStorage),
    ] {
        i.owner = owner;
        i.location = location;
        let mut c = CampaignState::new(
            fixture().id(),
            CompanyState::new(0, vec![character(), second()], vec![i.clone()]),
        )
        .unwrap();
        let before = c.clone();
        let mut d = deployment();
        d.items.push(i.id);
        assert_eq!(
            c.begin_deployment(d.clone()),
            Err(DomainError::InvalidReservation)
        );
        d.members.push(second().id);
        d.items.push(i.id);
        assert_eq!(c.begin_deployment(d.clone()), Err(DomainError::DuplicateId));
        assert_eq!(before, c);
        d.items.pop();
        c.begin_deployment(d).unwrap();
        let mut o = outcome(&c);
        o.members.push(o.members[0].clone());
        let active = c.clone();
        assert_eq!(c.apply_outcome(o), Err(DomainError::InvalidMembers));
        assert_eq!(active, c);
    }
}

#[test]
fn rejects_duplicate_instances_and_unknown_holder() {
    for (items, err) in [
        (vec![item()], DomainError::UnknownReference),
        (vec![item(), item()], DomainError::DuplicateId),
    ] {
        assert_eq!(
            CampaignState::new(
                fixture().id(),
                CompanyState::new(0, vec![character()], items)
            ),
            Err(err)
        );
    }
}

#[test]
fn replay_checks_historical_member_identity_and_availability() {
    let mut state = CampaignState::new(
        fixture().id(),
        CompanyState::new(0, vec![character(), second()], vec![]),
    )
    .unwrap();
    state.begin_deployment(deployment()).unwrap();
    let o = outcome(&state);
    state.apply_outcome(o.clone()).unwrap();
    let mut d = deployment();
    d.id = DeploymentId::new(2).unwrap();
    state.begin_deployment(d.clone()).unwrap();
    let original = state.clone();
    assert_eq!(
        state.apply_outcome(o.clone()),
        Ok(ApplyResult::AlreadyApplied)
    );
    assert_eq!(state, original);
    let mut next = outcome(&state);
    next.deployment = d.id;
    next.id = OutcomeId::new(2).unwrap();
    state.apply_outcome(next).unwrap();
    assert_eq!(
        state.begin_deployment(d),
        Err(DomainError::DeploymentConflict)
    );
    let raw = serde_json::to_value(&state).unwrap();
    for (path, value) in [
        ("/events/1/settle/members/0/id", serde_json::json!(2)),
        (
            "/events/1/settle/members/0/availability",
            serde_json::json!("unavailable"),
        ),
        ("/events/0/deploy/items", serde_json::json!([71])),
        ("/events/3/settle/expected_revision", serde_json::json!(1)),
        ("/events/2/deploy/id", serde_json::json!(1)),
        ("/revision", serde_json::json!(3)),
    ] {
        let mut bad = raw.clone();
        *bad.pointer_mut(path).unwrap() = value;
        assert!(
            serde_json::from_value::<CampaignState>(bad).is_err(),
            "{path}"
        );
    }
}

#[test]
fn cash_time_and_foreign_report_errors_are_atomic() {
    let mut state = fixture();
    state.begin_deployment(deployment()).unwrap();
    let before = state.clone();
    let mut o = outcome(&state);
    for field in ["deployment", "campaign", "mission"] {
        let mut bad = serde_json::to_value(&o).unwrap();
        bad[field] = serde_json::json!(17);
        assert_eq!(
            state.apply_outcome(serde_json::from_value(bad).unwrap()),
            Err(DomainError::StaleOutcome)
        );
    }
    o.cash_delta_pfennigs = i64::MAX;
    assert_eq!(state.apply_outcome(o.clone()), Err(DomainError::Overflow));
    assert_eq!(state, before);
    o.cash_delta_pfennigs = -1000;
    o.elapsed_minutes = u64::MAX;
    state.apply_outcome(o).unwrap();
    let mut d = deployment();
    d.id = DeploymentId::new(2).unwrap();
    state.begin_deployment(d.clone()).unwrap();
    let before = state.clone();
    let mut o = outcome(&state);
    o.deployment = d.id;
    o.id = OutcomeId::new(2).unwrap();
    assert_eq!(state.apply_outcome(o), Err(DomainError::Overflow));
    assert_eq!(state, before);
}
fn vehicle(n: u64) -> VehicleState {
    VehicleState {
        id: VehicleId::new(n).unwrap(),
        condition_per_mille: 839,
        tank_ml: 48000,
        fuel_ml: 7200,
        seats: vec![None, None],
        cargo_slots: 1,
    }
}

fn stores() -> CampaignState {
    let items = (1..=2)
        .map(|id| ItemState {
            id: ItemInstanceId::new(id).unwrap(),
            definition: ItemDefinitionId::new(id).unwrap(),
            owner: Owner::Company,
            wear_slot: None,
            location: ItemLocation::CompanyStorage,
        })
        .collect();
    let company = CompanyState::new(0, vec![character(), second()], items)
        .with_vehicles(vec![vehicle(1), vehicle(2)])
        .unwrap();
    CampaignState::new(fixture().id(), company).unwrap()
}

#[test]
fn one_assignment_per_person_and_seat_survives_replay() {
    let mut state = stores();
    let change = SeatChange {
        campaign: state.id(),
        expected_revision: 0,
        vehicle: vehicle(1).id,
        seat: 0,
        person: character().id,
        boarding: true,
    };
    state.change_seat(change).unwrap();
    let before = state.clone();
    for invalid in [
        change,
        SeatChange {
            person: second().id,
            expected_revision: 1,
            ..change
        },
        SeatChange {
            vehicle: vehicle(2).id,
            expected_revision: 1,
            ..change
        },
        SeatChange {
            seat: 1,
            boarding: false,
            expected_revision: 1,
            ..change
        },
    ] {
        assert!(state.change_seat(invalid).is_err());
        assert_eq!(state, before);
    }
    assert!(state.begin_deployment(deployment()).is_err());
    let mut restored: CampaignState =
        serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    assert_eq!(restored, state);
    restored
        .change_seat(SeatChange {
            expected_revision: 1,
            boarding: false,
            ..change
        })
        .unwrap();
    restored.begin_deployment(deployment()).unwrap();
    assert!(
        restored
            .change_seat(SeatChange {
                expected_revision: 3,
                ..change
            })
            .is_err()
    );
}

#[test]
fn cargo_capacity_and_owner_are_independent_of_location() {
    let mut state = stores();
    let load = Transfer {
        campaign: state.id(),
        expected_revision: 0,
        item: ItemInstanceId::new(1).unwrap(),
        from: ItemLocation::CompanyStorage,
        to: ItemLocation::Vehicle(vehicle(1).id),
    };
    state.transfer(load).unwrap();
    let before = state.clone();
    assert!(state.transfer(load).is_err());
    assert!(
        state
            .transfer(Transfer {
                expected_revision: 1,
                item: ItemInstanceId::new(2).unwrap(),
                ..load
            })
            .is_err()
    );
    assert_eq!(state, before);
    assert!(
        state
            .begin_deployment(Deployment {
                items: vec![load.item],
                ..deployment()
            })
            .is_err()
    );
    state
        .transfer(Transfer {
            expected_revision: 1,
            from: load.to,
            to: ItemLocation::Character(character().id),
            ..load
        })
        .unwrap();
    assert_eq!(state.company().items()[0].owner, Owner::Company);
    assert_eq!(
        state.company().items()[0].location,
        ItemLocation::Character(character().id)
    );
    let restored: CampaignState =
        serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    assert_eq!(restored, state);
    assert_eq!(restored.company().vehicles()[0].fuel_ml, 7200);
    assert_eq!(restored.company().vehicles()[0].condition_per_mille, 839);
    restored.validate().unwrap();
}

#[test]
fn invalid_fuel_damage_or_occupants_are_rejected_before_loading() {
    for v in [
        VehicleState {
            fuel_ml: 48001,
            ..vehicle(1)
        },
        VehicleState {
            condition_per_mille: 1001,
            ..vehicle(1)
        },
        VehicleState {
            seats: vec![Some(character().id); 2],
            ..vehicle(1)
        },
        VehicleState {
            seats: vec![Some(CharacterId::new(50).unwrap())],
            ..vehicle(1)
        },
    ] {
        assert!(stores().company().clone().with_vehicles(vec![v]).is_err());
    }
}
fn expense(id: u64, reason: Cost, pfennigs: i64) -> Obligation {
    Obligation {
        id: ObligationId::new(id).unwrap(),
        campaign: fixture().id(),
        reason,
        due_minute: 15,
        pfennigs,
    }
}

#[test]
fn accrual_and_payment_are_separate_and_cannot_repeat_on_reload() {
    let mut state = fixture();
    let wages = expense(1, Cost::Wages(character().id), 325);
    let rent = expense(2, Cost::Rent, 400);
    state.accrue(wages).unwrap();
    state.accrue(rent).unwrap();
    let opening = state.clone();
    assert!(state.pay_due(state.id(), wages.id).is_err());
    assert_eq!(state, opening);
    assert_eq!(state.finances().due_pfennigs, 0);
    assert_eq!(state.finances().outstanding_pfennigs, 725);
    assert_eq!(state.finances().cash_pfennigs, 1000);
    state.begin_deployment(deployment()).unwrap();
    let mission = outcome(&state);
    state.apply_outcome(mission.clone()).unwrap();
    assert_eq!(state.finances().due_pfennigs, 725);
    state.pay_due(state.id(), wages.id).unwrap();
    state.pay_due(state.id(), rent.id).unwrap();
    let mut restored: CampaignState =
        serde_json::from_slice(&serde_json::to_vec(&state).unwrap()).unwrap();
    assert_eq!(restored.accrue(rent), Ok(ApplyResult::AlreadyApplied));
    assert_eq!(
        restored.pay_due(restored.id(), rent.id),
        Ok(ApplyResult::AlreadyApplied)
    );
    assert_eq!(
        restored.apply_outcome(mission),
        Ok(ApplyResult::AlreadyApplied)
    );
    assert_eq!(restored, state);
    assert_eq!(state.finances().outstanding_pfennigs, 0);
    assert_eq!(state.finances().cash_pfennigs, 525);
    assert_eq!(state.finances().postings, 6);
    let balance = |account| {
        state
            .journal()
            .map(|e| {
                assert_ne!(e.debit, e.credit);
                assert!(e.pfennigs > 0);
                (i64::from(e.debit == account) - i64::from(e.credit == account)) * e.pfennigs
            })
            .sum::<i64>()
    };
    assert_eq!(balance(Account::Cash), state.company().cash_pfennigs());
    assert_eq!(balance(Account::Payable), 0);
    assert_eq!(balance(Account::Rent), 400);
    assert_eq!(balance(Account::Wages), 325);
    assert_eq!(balance(Account::MissionIncome), -250);
}

#[test]
fn invalid_debt_and_unfunded_payments_leave_the_journal_unchanged() {
    let mut state = fixture();
    let bill = Obligation {
        due_minute: 0,
        ..expense(1, Cost::Rent, i64::MAX)
    };
    state.accrue(bill).unwrap();
    let before = state.clone();
    assert_eq!(
        state.accrue(expense(2, Cost::Rent, 1)),
        Err(DomainError::Overflow)
    );
    assert!(state.accrue(expense(1, Cost::Rent, 200)).is_err());
    assert!(
        state
            .accrue(expense(3, Cost::Wages(second().id), 1))
            .is_err()
    );
    assert!(state.accrue(expense(4, Cost::Rent, 0)).is_err());
    assert_eq!(
        state.pay_due(state.id(), bill.id),
        Err(DomainError::InsufficientFunds)
    );
    assert_eq!(state, before);
}

#[test]
fn zero_change_posts_nothing_and_costs_reduce_cash_once() {
    for delta in [0, -50] {
        let mut state = fixture();
        state.begin_deployment(deployment()).unwrap();
        let report = MissionOutcome {
            cash_delta_pfennigs: delta,
            ..outcome(&state)
        };
        state.apply_outcome(report.clone()).unwrap();
        state.apply_outcome(report).unwrap();
        assert_eq!(state.finances().postings, if delta == 0 { 1 } else { 2 });
        assert_eq!(state.finances().cash_pfennigs, 1000 + delta);
    }
}

mod hiring;

#[test]
fn one_worn_item_per_person_and_slot_is_checked_on_load_and_transfer() {
    let jacket = ItemState {
        wear_slot: Some(WearSlot::Outerwear),
        ..item()
    };
    let second_jacket = ItemState {
        id: ItemInstanceId::new(72).unwrap(),
        ..jacket.clone()
    };
    let kit = ItemState {
        id: ItemInstanceId::new(73).unwrap(),
        definition: ItemDefinitionId::new(9).unwrap(),
        ..item()
    };
    let mut company = CompanyState::new(
        0,
        vec![character(), second()],
        vec![jacket.clone(), second_jacket.clone(), kit.clone()],
    );
    let mut state = CampaignState::new(fixture().id(), company.clone()).unwrap();
    let wear = |state: &CampaignState, id, who| Transfer {
        campaign: state.id(),
        expected_revision: state.revision(),
        item: id,
        from: ItemLocation::Character(second().id),
        to: ItemLocation::Worn(who),
    };
    state
        .transfer(wear(&state, jacket.id, second().id))
        .unwrap();
    let before = state.clone();
    for invalid in [
        wear(&state, second_jacket.id, second().id),
        wear(&state, second_jacket.id, character().id),
        wear(&state, kit.id, second().id),
    ] {
        assert_eq!(
            state.transfer(invalid),
            Err(DomainError::InvalidReservation)
        );
    }
    let mut job = deployment();
    job.items.push(jacket.id);
    assert_eq!(
        state.begin_deployment(job),
        Err(DomainError::InvalidReservation)
    );
    assert_eq!(state, before);
    state.validate().unwrap();
    company.items[0].location = ItemLocation::Worn(second().id);
    company.items[1].location = ItemLocation::Worn(second().id);
    assert_eq!(
        CampaignState::new(fixture().id(), company),
        Err(DomainError::InvalidReservation)
    );
}
