//! Issue #408: unknown enum discriminants must fail before auth/storage/cross-contract/event effects.
//!
//! Uses raw `Env::invoke_contract` so malformed enum discriminants reach contract
//! argument decoding (typed clients cannot construct unknown variants).

extern crate std;

use earnproof_shared::{
    ContractError, DisputeFilingAnchor, DisputeFilingPolicy, PauseScope,
    DISPUTE_FILING_POLICY_VERSION,
};
use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
use soroban_sdk::testutils::{Address as _, Events as _};
use soroban_sdk::{contracttype, Address, BytesN, Env, IntoVal, Symbol};

fn bytes(env: &Env, seed: u8) -> BytesN<32> {
    BytesN::from_array(env, &[seed; 32])
}

fn assert_no_contract_events(env: &Env, contract_id: &Address) {
    let events = env.events().all();
    let mut count = 0u32;
    for i in 0..events.len() {
        let (id, _, _) = events.get(i).unwrap();
        if &id == contract_id {
            count += 1;
        }
    }
    assert_eq!(count, 0, "expected no contract events, got {count}");
}

#[contracttype]
#[derive(Clone)]
enum BadPauseScope {
    Global,
    Registration,
    Revocation,
    Verification,
    Disputes,
    Unknown99,
}

#[test]
fn protocol_config_rejects_unknown_pause_scope_before_auth_and_state() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);

    env.set_auths(&[]); // no auth provided; invalid discriminant must fail before auth/state mutation
    let args = soroban_sdk::vec![
        &env,
        BadPauseScope::Unknown99.into_val(&env),
        true.into_val(&env)
    ];
    let res: Result<Result<(), ContractError>, _> =
        env.try_invoke_contract(&contract_id, &Symbol::new(&env, "set_scoped_pause"), args);
    assert!(res.is_err(), "unknown enum discriminant must be rejected");
    assert!(!client.is_scope_paused(&PauseScope::Registration));
    assert_no_contract_events(&env, &contract_id);
}

#[contracttype]
#[derive(Clone)]
enum BadCompatibility {
    Breaking,
    BackwardCompatible,
    ForwardOnly,
    Bogus,
}

#[test]
fn protocol_config_rejects_unknown_schema_compatibility_before_state_mutation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    client.approve_schema_version(&1);
    client.approve_schema_version(&2);

    env.set_auths(&[]);
    let args = soroban_sdk::vec![
        &env,
        1u32.into_val(&env),
        2u32.into_val(&env),
        BadCompatibility::Bogus.into_val(&env),
    ];
    let res: Result<Result<(), ContractError>, _> = env.try_invoke_contract(
        &contract_id,
        &Symbol::new(&env, "set_schema_replacement"),
        args,
    );
    assert!(res.is_err(), "unknown enum discriminant must be rejected");
    assert!(client.get_schema_replacement(&1u32).is_none());
    assert_no_contract_events(&env, &contract_id);
}

#[contracttype]
#[derive(Clone)]
enum BadCriticalAction {
    SchemaApproval(u32),
    Unexpected(u32),
}

#[test]
fn protocol_config_rejects_unknown_critical_action_variant_before_state_mutation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);

    env.set_auths(&[]);
    let args = soroban_sdk::vec![&env, BadCriticalAction::Unexpected(1).into_val(&env)];
    let res: Result<Result<BytesN<32>, ContractError>, _> = env.try_invoke_contract(
        &contract_id,
        &Symbol::new(&env, "propose_critical_action"),
        args,
    );
    assert!(res.is_err(), "unknown enum discriminant must be rejected");
    assert_eq!(client.get_critical_action_proposal_count(), 0);
    assert_no_contract_events(&env, &contract_id);
}

#[contracttype]
#[derive(Clone)]
enum BadEmergencyAction {
    Pause(PauseScope),
    Unpause(PauseScope),
    Mystery(PauseScope),
}

#[test]
fn protocol_config_rejects_unknown_emergency_action_before_state_mutation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);
    client.set_emergency_fast_track_policy(&earnproof_shared::EmergencyFastTrackPolicy {
        enabled: true,
        proposer: admin.clone(),
        signers: soroban_sdk::vec![&env, admin.clone()],
        threshold: 1,
        max_lifetime_ledgers: 100,
    });

    env.set_auths(&[]);
    let args = soroban_sdk::vec![
        &env,
        BadEmergencyAction::Mystery(PauseScope::Registration).into_val(&env),
        bytes(&env, 9).into_val(&env),
        50u32.into_val(&env),
    ];
    let res: Result<Result<BytesN<32>, ContractError>, _> = env.try_invoke_contract(
        &contract_id,
        &Symbol::new(&env, "propose_emergency_action"),
        args,
    );
    assert!(res.is_err(), "unknown enum discriminant must be rejected");
    assert_eq!(client.get_emergency_action_proposal_count(), 0);
    assert!(!client.is_scope_paused(&PauseScope::Registration));
    assert_no_contract_events(&env, &contract_id);
}

#[contracttype]
#[derive(Clone)]
enum BadDisputeFilingAnchor {
    RegisteredAt,
    CreatedLedger,
    Future,
}

#[contracttype]
#[derive(Clone)]
struct BadPolicy {
    policy_version: u32,
    anchor: BadDisputeFilingAnchor,
    window_seconds: u64,
}

#[test]
fn protocol_config_rejects_unknown_dispute_anchor_before_state_mutation() {
    let env = Env::default();
    env.mock_all_auths();
    let contract_id = env.register(ProtocolConfigContract, ());
    let client = ProtocolConfigContractClient::new(&env, &contract_id);
    let admin = Address::generate(&env);
    client.initialize(&admin);

    env.set_auths(&[]);
    let bad_raw = BadPolicy {
        policy_version: DISPUTE_FILING_POLICY_VERSION,
        anchor: BadDisputeFilingAnchor::Future,
        window_seconds: 100,
    };
    let args = soroban_sdk::vec![&env, bad_raw.into_val(&env)];
    let res: Result<Result<(), ContractError>, _> = env.try_invoke_contract(
        &contract_id,
        &Symbol::new(&env, "set_dispute_filing_policy"),
        args,
    );
    assert!(res.is_err(), "unknown enum discriminant must be rejected");
    let got = client.get_dispute_filing_policy();
    assert_eq!(got.anchor, DisputeFilingAnchor::RegisteredAt);
    assert_no_contract_events(&env, &contract_id);
}
