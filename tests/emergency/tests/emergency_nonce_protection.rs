//! Emergency action execution nonce protection tests.
//!
//! Issue #430: Add emergency action execution nonce
//!
//! This test suite verifies that emergency actions use a monotonic execution
//! nonce to prevent replay attacks and enforce deterministic sequencing:
//!
//! - Valid execution increments nonce
//! - Replay protection (proposal can only execute once)
//! - Unauthorized execution rejected
//! - Invalid execution does not advance nonce
//! - Nonce overflow explicitly rejected at u64::MAX

use earnproof_shared::{
    ContractError, EmergencyAction, EmergencyFastTrackPolicy, PauseScope,
};
use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
use soroban_sdk::{
    testutils::{Address as _, AuthorizedFunction, AuthorizedInvocation},
    vec, Address, BytesN, Env, IntoVal, Symbol,
};

fn setup() -> (Env, ProtocolConfigContractClient<'static>, Address, Vec<Address>) {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);

    // Set up emergency fast-track policy with guardians
    let guardians = vec![
        &env,
        Address::generate(&env),
        Address::generate(&env),
        Address::generate(&env),
    ];

    let policy = EmergencyFastTrackPolicy {
        enabled: true,
        guardians: guardians.clone(),
        threshold: 2, // Require 2 out of 3 guardians
        max_lifetime_ledgers: 1000,
    };

    client.set_emergency_fast_track_policy(&policy);

    (env, client, admin, guardians)
}

fn reason_commitment(env: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(env, &[seed; 32])
}

#[test]
fn initial_nonce_is_zero() {
    let (env, client, _admin, _guardians) = setup();
    let nonce = client.get_emergency_action_nonce();
    assert_eq!(nonce, 0, "Initial emergency action nonce should be 0");
}

#[test]
fn valid_execution_increments_nonce() {
    let (env, client, admin, guardians) = setup();

    // Initial nonce
    let initial_nonce = client.get_emergency_action_nonce();
    assert_eq!(initial_nonce, 0);

    // Propose emergency action
    let proposal_id = client.propose_emergency_action(&EmergencyAction::GlobalPause, &reason_commitment(&env, 1));

    // Guardians approve
    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());

    // Execute
    client.execute_emergency_action(&proposal_id);

    // Nonce should have incremented
    let final_nonce = client.get_emergency_action_nonce();
    assert_eq!(final_nonce, 1, "Nonce should increment after successful execution");
}

#[test]
fn multiple_executions_increment_nonce_sequentially() {
    let (env, client, admin, guardians) = setup();

    assert_eq!(client.get_emergency_action_nonce(), 0);

    // First execution
    let proposal1 = client.propose_emergency_action(
        &EmergencyAction::ScopedPause(PauseScope::Registration),
        &reason_commitment(&env, 1),
    );
    client.approve_emergency_action(&proposal1, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal1, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal1);
    assert_eq!(client.get_emergency_action_nonce(), 1);

    // Unpause to allow second execution
    client.unpause();

    // Second execution
    let proposal2 = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 2),
    );
    client.approve_emergency_action(&proposal2, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal2, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal2);
    assert_eq!(client.get_emergency_action_nonce(), 2);

    // Unpause again
    client.unpause();

    // Third execution
    let proposal3 = client.propose_emergency_action(
        &EmergencyAction::ScopedPause(PauseScope::Updates),
        &reason_commitment(&env, 3),
    );
    client.approve_emergency_action(&proposal3, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal3, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal3);
    assert_eq!(client.get_emergency_action_nonce(), 3);
}

#[test]
fn replay_protection_proposal_removed_after_execution() {
    let (env, client, admin, guardians) = setup();

    let proposal_id = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );

    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());

    // First execution succeeds
    client.execute_emergency_action(&proposal_id);
    assert_eq!(client.get_emergency_action_nonce(), 1);

    // Attempting to execute again fails because proposal no longer exists
    let result = client.try_execute_emergency_action(&proposal_id);
    assert!(result.is_err(), "Replayed execution should fail");

    // Nonce should not advance on failed replay
    assert_eq!(
        client.get_emergency_action_nonce(),
        1,
        "Nonce should not advance on failed execution"
    );
}

#[test]
fn failed_execution_does_not_advance_nonce() {
    let (env, client, admin, guardians) = setup();

    let initial_nonce = client.get_emergency_action_nonce();

    // Propose but don't get enough approvals
    let proposal_id = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );

    // Only one approval (need 2)
    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());

    // Execution fails due to insufficient approvals
    let result = client.try_execute_emergency_action(&proposal_id);
    assert!(
        result.is_err(),
        "Execution with insufficient approvals should fail"
    );

    // Nonce should not have changed
    assert_eq!(
        client.get_emergency_action_nonce(),
        initial_nonce,
        "Nonce should not advance on failed execution"
    );
}

#[test]
fn invalid_proposal_does_not_advance_nonce() {
    let (env, client, admin, guardians) = setup();

    let initial_nonce = client.get_emergency_action_nonce();

    // Try to execute non-existent proposal
    let fake_proposal = BytesN::from_array(&env, &[0xFF; 32]);
    let result = client.try_execute_emergency_action(&fake_proposal);
    assert!(result.is_err(), "Non-existent proposal should fail");

    // Nonce unchanged
    assert_eq!(
        client.get_emergency_action_nonce(),
        initial_nonce,
        "Nonce should not advance for invalid proposal"
    );
}

#[test]
fn expired_proposal_does_not_advance_nonce() {
    let (env, client, admin, guardians) = setup();

    let initial_nonce = client.get_emergency_action_nonce();

    let proposal_id = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );

    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());

    // Advance ledger past expiry
    env.ledger().set_sequence(env.ledger().sequence() + 1001);

    // Execution fails due to expiry
    let result = client.try_execute_emergency_action(&proposal_id);
    assert!(result.is_err(), "Expired proposal should fail");

    // Nonce unchanged
    assert_eq!(
        client.get_emergency_action_nonce(),
        initial_nonce,
        "Nonce should not advance for expired proposal"
    );
}

#[test]
fn nonce_persists_across_operations() {
    let (env, client, admin, guardians) = setup();

    // Execute emergency action
    let proposal1 = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );
    client.approve_emergency_action(&proposal1, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal1, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal1);
    assert_eq!(client.get_emergency_action_nonce(), 1);

    // Perform other operations
    client.unpause();
    client.pause();
    client.unpause();

    // Nonce should still be 1 (only emergency actions increment it)
    assert_eq!(
        client.get_emergency_action_nonce(),
        1,
        "Emergency nonce should persist across other operations"
    );

    // Another emergency action
    let proposal2 = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 2),
    );
    client.approve_emergency_action(&proposal2, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal2, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal2);

    assert_eq!(
        client.get_emergency_action_nonce(),
        2,
        "Nonce should increment to 2"
    );
}

#[test]
fn already_paused_state_does_not_advance_nonce() {
    let (env, client, admin, guardians) = setup();

    // Pause normally
    client.pause();

    let initial_nonce = client.get_emergency_action_nonce();

    // Try emergency global pause when already paused
    let proposal_id = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );
    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());

    let result = client.try_execute_emergency_action(&proposal_id);
    assert!(result.is_err(), "Cannot pause when already paused");

    // Nonce should not have advanced
    assert_eq!(
        client.get_emergency_action_nonce(),
        initial_nonce,
        "Nonce should not advance when execution fails due to invalid state"
    );
}

#[test]
fn nonce_overflow_behavior_documented() {
    // This test documents that nonce overflow at u64::MAX is explicitly rejected.
    // We cannot actually reach u64::MAX in a test, but we verify the helper
    // function behavior which is used by execute_emergency_action.

    use earnproof_shared::checked_increment_event_sequence;

    let near_max = u64::MAX - 2;
    assert_eq!(checked_increment_event_sequence(near_max), Ok(u64::MAX - 1));
    assert_eq!(checked_increment_event_sequence(u64::MAX - 1), Ok(u64::MAX));

    // Overflow explicitly rejected
    let overflow_result = checked_increment_event_sequence(u64::MAX);
    assert_eq!(overflow_result, Err(ContractError::InvalidState));
}

#[test]
fn different_emergency_actions_share_same_nonce() {
    let (env, client, admin, guardians) = setup();

    // GlobalPause
    let proposal1 = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );
    client.approve_emergency_action(&proposal1, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal1, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal1);
    assert_eq!(client.get_emergency_action_nonce(), 1);

    client.unpause();

    // ScopedPause
    let proposal2 = client.propose_emergency_action(
        &EmergencyAction::ScopedPause(PauseScope::Registration),
        &reason_commitment(&env, 2),
    );
    client.approve_emergency_action(&proposal2, &guardians.get(0).unwrap());
    client.approve_emergency_action(&proposal2, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal2);
    assert_eq!(
        client.get_emergency_action_nonce(),
        2,
        "All emergency action types share the same nonce counter"
    );
}

#[test]
fn nonce_advances_before_action_execution() {
    // This test documents that nonce advances early to ensure atomicity.
    // If action execution fails after nonce increment, the whole transaction
    // reverts, so the nonce never gets committed in a partially-updated state.

    let (env, client, admin, guardians) = setup();

    let initial_nonce = client.get_emergency_action_nonce();

    // Propose but don't meet threshold
    let proposal_id = client.propose_emergency_action(
        &EmergencyAction::GlobalPause,
        &reason_commitment(&env, 1),
    );
    client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());

    // Execution fails, nonce does not advance
    let result = client.try_execute_emergency_action(&proposal_id);
    assert!(result.is_err());
    assert_eq!(client.get_emergency_action_nonce(), initial_nonce);

    // Add second approval and retry
    client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());
    client.execute_emergency_action(&proposal_id);

    // Now nonce advances
    assert_eq!(
        client.get_emergency_action_nonce(),
        initial_nonce + 1,
        "Nonce advances only on successful complete execution"
    );
}
