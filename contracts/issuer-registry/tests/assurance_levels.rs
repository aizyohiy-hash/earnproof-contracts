use earnproof_shared::{
    AssuranceDowngradeState, ContractError, IssuerError, IssuerStatus,
    ISSUER_ASSURANCE_COMMITMENT_VERSION, MAX_ASSURANCE_DOWNGRADE_COOLDOWN_LEDGERS,
    MAX_ISSUER_ASSURANCE_HISTORY_PAGE,
};
use issuer_registry::{IssuerRegistryContract, IssuerRegistryContractClient};
use soroban_sdk::{
    testutils::{Address as _, Ledger as _, MockAuth, MockAuthInvoke},
    Address, BytesN, Env, IntoVal,
};

fn hash(env: &Env, value: u8) -> BytesN<32> {
    BytesN::from_array(env, &[value; 32])
}

fn setup() -> (
    Env,
    IssuerRegistryContractClient<'static>,
    Address,
    BytesN<32>,
) {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().with_mut(|ledger| ledger.sequence_number = 100);
    let contract_id = env.register(IssuerRegistryContract, ());
    let client = IssuerRegistryContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    let issuer_id = hash(&env, 1);
    client.initialize(&admin);
    client.register_issuer(
        &issuer_id,
        &Address::generate(&env),
        &hash(&env, 2),
        &hash(&env, 3),
    );
    (env, client, admin, issuer_id)
}

#[test]
fn assurance_changes_are_versioned_ordered_and_immutable() {
    let (env, client, _admin, issuer_id) = setup();
    let first =
        client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &2);
    assert_eq!(first.effective_ledger, 100);
    assert_eq!(first.sequence, 1);

    env.ledger().with_mut(|ledger| ledger.sequence_number = 101);
    let second =
        client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &3);
    assert_eq!(second.effective_ledger, 101);
    assert_eq!(second.sequence, 2);
    assert_eq!(
        client
            .get_issuer_assurance_at_sequence(&issuer_id, &1)
            .unwrap(),
        first
    );
    assert_eq!(
        client.get_issuer_assurance_level(&issuer_id).unwrap(),
        second
    );
    let history = client.get_issuer_assurance_history(&issuer_id, &0, &2);
    assert_eq!(history.len(), 2);
    assert_eq!(history.get(0).unwrap().assurance_level, 2);
    assert_eq!(history.get(1).unwrap().assurance_level, 3);
}

#[test]
fn invalid_and_replayed_changes_do_not_advance_history() {
    let (_env, client, _admin, issuer_id) = setup();
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &1);
    assert_eq!(
        client
            .try_set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &1,),
        Err(Ok(IssuerError::InvalidTransition))
    );
    assert_eq!(
        client.try_set_issuer_assurance_level(&issuer_id, &2, &1),
        Err(Ok(IssuerError::InvalidAssuranceLevel))
    );
    assert_eq!(
        client
            .try_set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &0,),
        Err(Ok(IssuerError::InvalidAssuranceLevel))
    );
    assert_eq!(
        client
            .get_issuer_assurance_history(&issuer_id, &0, &MAX_ISSUER_ASSURANCE_HISTORY_PAGE,)
            .len(),
        1
    );
    assert_eq!(
        client.try_get_issuer_assurance_history(
            &issuer_id,
            &0,
            &(MAX_ISSUER_ASSURANCE_HISTORY_PAGE + 1),
        ),
        Err(Ok(IssuerError::BatchTooLarge))
    );
}

#[test]
fn assurance_history_rolls_over_without_reordering_retained_bindings() {
    let (_env, client, _admin, issuer_id) = setup();
    for sequence in 1..=18_u32 {
        client.set_issuer_assurance_level(
            &issuer_id,
            &ISSUER_ASSURANCE_COMMITMENT_VERSION,
            &sequence,
        );
    }

    assert!(client
        .get_issuer_assurance_at_sequence(&issuer_id, &2)
        .is_none());
    let history =
        client.get_issuer_assurance_history(&issuer_id, &0, &MAX_ISSUER_ASSURANCE_HISTORY_PAGE);
    assert_eq!(history.len(), MAX_ISSUER_ASSURANCE_HISTORY_PAGE);
    assert_eq!(history.get(0).unwrap().sequence, 3);
    assert_eq!(history.get(15).unwrap().sequence, 18);
}

#[test]
fn non_admin_cannot_change_assurance() {
    let (env, client, _admin, issuer_id) = setup();
    let outsider = Address::generate(&env);
    env.mock_auths(&[MockAuth {
        address: &outsider,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "set_issuer_assurance_level",
            args: (issuer_id.clone(), ISSUER_ASSURANCE_COMMITMENT_VERSION, 4u32).into_val(&env),
            sub_invokes: &[],
        },
    }]);
    assert!(client
        .try_set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &4,)
        .is_err());
    assert!(client.get_issuer_assurance_level(&issuer_id).is_none());
}

#[test]
fn downgrade_cooldown_enforces_notice_and_effective_ledger_metadata() {
    let (env, client, _admin, issuer_id) = setup();
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &5);
    client.set_assurance_downgrade_cooldown(&20);
    assert_eq!(client.get_assurance_downgrade_cooldown(), 20);

    // Immediate downgrade is rejected while cooldown > 0.
    assert_eq!(
        client
            .try_set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &3,),
        Err(Ok(IssuerError::AssuranceDowngradeCooldownActive))
    );

    // Scheduling before current_ledger + cooldown is rejected.
    assert_eq!(
        client.try_schedule_issuer_assurance_downgrade(
            &issuer_id,
            &ISSUER_ASSURANCE_COMMITMENT_VERSION,
            &3,
            &119,
        ),
        Err(Ok(IssuerError::AssuranceDowngradeCooldownActive))
    );

    // Scheduling at or after current_ledger + cooldown succeeds.
    let pending = client.schedule_issuer_assurance_downgrade(
        &issuer_id,
        &ISSUER_ASSURANCE_COMMITMENT_VERSION,
        &3,
        &120,
    );
    assert_eq!(pending.current_assurance_level, 5);
    assert_eq!(pending.target_assurance_level, 3);
    assert_eq!(pending.scheduled_at_ledger, 100);
    assert_eq!(pending.effective_ledger, 120);
    assert_eq!(pending.cooldown_ledgers, 20);
    assert_eq!(
        client.get_pending_issuer_assurance_downgrade(&issuer_id),
        Some(pending)
    );

    // Shortening policy later does not accelerate the pending downgrade.
    client.set_assurance_downgrade_cooldown(&0);
    env.ledger().with_mut(|ledger| ledger.sequence_number = 119);
    assert_eq!(
        client.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Pending
    );
    assert_eq!(
        client.try_apply_issuer_assurance_downgrade(&issuer_id),
        Err(Ok(IssuerError::AssuranceDowngradeCooldownActive))
    );

    // At the exact effective ledger, the downgrade becomes Ready and applies.
    env.ledger().with_mut(|ledger| ledger.sequence_number = 120);
    assert_eq!(
        client.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Ready
    );
    let committed = client.apply_issuer_assurance_downgrade(&issuer_id);
    assert_eq!(committed.assurance_level, 3);
    assert_eq!(committed.effective_ledger, 120);
    assert_eq!(committed.sequence, 2);
    assert!(client
        .get_pending_issuer_assurance_downgrade(&issuer_id)
        .is_none());
    assert_eq!(
        client.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Absent
    );
}

#[test]
fn pending_downgrade_cannot_authorize_higher_assurance_and_cancel_clears_it() {
    let (env, client, _admin, issuer_id) = setup();
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &4);
    client.set_assurance_downgrade_cooldown(&10);

    // Cannot schedule an upgrade or equal tier.
    assert_eq!(
        client.try_schedule_issuer_assurance_downgrade(
            &issuer_id,
            &ISSUER_ASSURANCE_COMMITMENT_VERSION,
            &5,
            &110,
        ),
        Err(Ok(IssuerError::InvalidTransition))
    );
    assert_eq!(
        client.try_schedule_issuer_assurance_downgrade(
            &issuer_id,
            &ISSUER_ASSURANCE_COMMITMENT_VERSION,
            &4,
            &110,
        ),
        Err(Ok(IssuerError::InvalidTransition))
    );

    // Schedule a valid downgrade, then cancel it.
    client.schedule_issuer_assurance_downgrade(
        &issuer_id,
        &ISSUER_ASSURANCE_COMMITMENT_VERSION,
        &2,
        &110,
    );
    client.cancel_issuer_assurance_downgrade(&issuer_id);
    assert_eq!(
        client.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Absent
    );
    assert_eq!(
        client.try_apply_issuer_assurance_downgrade(&issuer_id),
        Err(Ok(IssuerError::InvalidTransition))
    );

    // Upgrading while a downgrade is pending clears the pending downgrade.
    client.schedule_issuer_assurance_downgrade(
        &issuer_id,
        &ISSUER_ASSURANCE_COMMITMENT_VERSION,
        &2,
        &110,
    );
    let upgraded =
        client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &6);
    assert_eq!(upgraded.assurance_level, 6);
    assert!(client
        .get_pending_issuer_assurance_downgrade(&issuer_id)
        .is_none());

    // Cooldown bound is enforced.
    assert_eq!(
        client
            .try_set_assurance_downgrade_cooldown(&(MAX_ASSURANCE_DOWNGRADE_COOLDOWN_LEDGERS + 1)),
        Err(Ok(ContractError::InvalidTimingConfig))
    );
    env.ledger().with_mut(|ledger| ledger.sequence_number = 115);
    assert_eq!(
        client.try_apply_issuer_assurance_downgrade(&issuer_id),
        Err(Ok(IssuerError::InvalidTransition))
    );
}

#[test]
fn emergency_suspension_remains_immediate_during_downgrade_cooldown() {
    let (env, client, _admin, issuer_id) = setup();
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &5);
    client.set_assurance_downgrade_cooldown(&50);
    client.schedule_issuer_assurance_downgrade(
        &issuer_id,
        &ISSUER_ASSURANCE_COMMITMENT_VERSION,
        &2,
        &150,
    );

    // Emergency suspension succeeds immediately at ledger 100 without waiting for cooldown.
    client.suspend_issuer(&issuer_id, &hash(&env, 9));
    assert_eq!(
        client.get_issuer(&issuer_id).status,
        IssuerStatus::Suspended
    );
}

#[test]
fn default_zero_cooldown_preserves_immediate_downgrade_behavior() {
    let (_env, client, _admin, issuer_id) = setup();
    assert_eq!(client.get_assurance_downgrade_cooldown(), 0);
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &5);
    let downgraded =
        client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &2);
    assert_eq!(downgraded.assurance_level, 2);
}

#[test]
fn non_admin_cannot_manage_downgrade_cooldown_or_schedule() {
    let (env, client, _admin, issuer_id) = setup();
    client.set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &5);
    let outsider = Address::generate(&env);

    env.mock_auths(&[MockAuth {
        address: &outsider,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "set_assurance_downgrade_cooldown",
            args: (10u32,).into_val(&env),
            sub_invokes: &[],
        },
    }]);
    assert!(client.try_set_assurance_downgrade_cooldown(&10).is_err());

    env.mock_auths(&[MockAuth {
        address: &outsider,
        invoke: &MockAuthInvoke {
            contract: &client.address,
            fn_name: "schedule_issuer_assurance_downgrade",
            args: (
                issuer_id.clone(),
                ISSUER_ASSURANCE_COMMITMENT_VERSION,
                2u32,
                110u32,
            )
                .into_val(&env),
            sub_invokes: &[],
        },
    }]);
    assert!(client
        .try_schedule_issuer_assurance_downgrade(
            &issuer_id,
            &ISSUER_ASSURANCE_COMMITMENT_VERSION,
            &2,
            &110,
        )
        .is_err());
}
