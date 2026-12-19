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
