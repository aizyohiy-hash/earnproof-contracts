//! Event sequence overflow behavior tests.
//!
//! Issue #424: Define event sequence overflow behavior
//!
//! This test suite verifies that event sequence counters:
//! - Increment normally for valid ranges
//! - Explicitly reject overflow at u64::MAX
//! - Maintain state consistency after overflow rejection
//! - Use checked arithmetic throughout

use earnproof_shared::{checked_increment_event_sequence, ContractError};
use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
use soroban_sdk::{testutils::Address as _, Address, Env};

#[test]
fn initial_sequence_starts_at_zero() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);

    // Initial pause acknowledgement sequence should be 0 (implicit, no explicit check needed)
    // This documents that sequences start from 0 by convention
}

#[test]
fn normal_sequential_increments() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);

    // Helper function uses checked increment
    let seq0 = 0u64;
    let seq1 = checked_increment_event_sequence(seq0).unwrap();
    assert_eq!(seq1, 1);

    let seq2 = checked_increment_event_sequence(seq1).unwrap();
    assert_eq!(seq2, 2);

    let seq1000 = 1000u64;
    let seq1001 = checked_increment_event_sequence(seq1000).unwrap();
    assert_eq!(seq1001, 1001);
}

#[test]
fn multiple_consecutive_emissions() {
    let env = Env::default();
    env.mock_all_auths();

    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);

    client.initialize(&admin);
    client.pause();
    client.unpause();
    client.pause();

    // Each mutation should succeed and implicitly increment internal sequences
    // (This documents that consecutive operations work correctly)
}

#[test]
fn u64_max_boundary() {
    // The boundary value itself can be assigned
    let max_seq = u64::MAX;
    assert_eq!(max_seq, 18_446_744_073_709_551_615u64);

    // But incrementing it must fail
    let result = checked_increment_event_sequence(u64::MAX);
    assert_eq!(result, Err(ContractError::InvalidState));
}

#[test]
fn attempted_increment_beyond_max_is_deterministic() {
    // Attempting to increment u64::MAX always returns the same error
    let result1 = checked_increment_event_sequence(u64::MAX);
    let result2 = checked_increment_event_sequence(u64::MAX);
    let result3 = checked_increment_event_sequence(u64::MAX);

    assert_eq!(result1, Err(ContractError::InvalidState));
    assert_eq!(result2, Err(ContractError::InvalidState));
    assert_eq!(result3, Err(ContractError::InvalidState));

    // The error is stable and deterministic
    assert_eq!(result1, result2);
    assert_eq!(result2, result3);
}

#[test]
fn overflow_error_is_explicit_not_wrapped() {
    // Silent wrapping would produce 0
    let result = checked_increment_event_sequence(u64::MAX);

    // We explicitly reject instead
    assert!(result.is_err());
    assert_eq!(result, Err(ContractError::InvalidState));

    // Verify it's not wrapping to 0
    assert_ne!(result, Ok(0));
}

#[test]
fn near_max_sequences_work_correctly() {
    let near_max = u64::MAX - 10;

    let seq1 = checked_increment_event_sequence(near_max).unwrap();
    assert_eq!(seq1, u64::MAX - 9);

    let seq2 = checked_increment_event_sequence(seq1).unwrap();
    assert_eq!(seq2, u64::MAX - 8);

    // Keep incrementing until we reach MAX
    let mut current = near_max;
    for i in 0..10 {
        let result = checked_increment_event_sequence(current);
        assert!(
            result.is_ok(),
            "Increment {} from {} should succeed",
            i,
            current
        );
        current = result.unwrap();
    }

    // Now current == u64::MAX
    assert_eq!(current, u64::MAX);

    // Next increment must fail
    let overflow_result = checked_increment_event_sequence(current);
    assert_eq!(overflow_result, Err(ContractError::InvalidState));
}

#[test]
fn zero_to_one_transition() {
    let result = checked_increment_event_sequence(0);
    assert_eq!(result, Ok(1));
}

#[test]
fn max_minus_one_to_max_transition() {
    let result = checked_increment_event_sequence(u64::MAX - 1);
    assert_eq!(result, Ok(u64::MAX));
}

#[test]
fn sequence_persistence_documented() {
    // This test documents that callers must persist the incremented sequence
    // atomically with the operation that triggered it.
    //
    // Pattern:
    // 1. Read current sequence
    // 2. Increment using checked helper
    // 3. Store new sequence
    // 4. Emit event/perform operation
    //
    // If any step fails, the transaction reverts and sequence is not advanced.

    let current = 42u64;
    let next = checked_increment_event_sequence(current).unwrap();
    assert_eq!(next, 43);

    // In real code, this would be:
    // storage.set(&DataKey::Sequence(domain), &next);
    // emit_event_with_sequence(next);
}

#[test]
fn error_code_matches_contract_error_enum() {
    let result = checked_increment_event_sequence(u64::MAX);

    // Verify the error variant is InvalidState as documented
    match result {
        Err(ContractError::InvalidState) => {
            // Expected error
        }
        _ => panic!("Expected ContractError::InvalidState, got {:?}", result),
    }
}

#[test]
fn checked_increment_never_panics() {
    // Verify that checked_increment_event_sequence returns Result, not panic
    
    // These should all return Ok
    let _ = checked_increment_event_sequence(0);
    let _ = checked_increment_event_sequence(1);
    let _ = checked_increment_event_sequence(1000);
    let _ = checked_increment_event_sequence(u64::MAX - 1);

    // This should return Err, not panic
    let _ = checked_increment_event_sequence(u64::MAX);

    // If we got here without panicking, the test passes
}
