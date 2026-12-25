use super::{
    compute_invariant_checkpoint_receipt_hash, INVARIANT_STATUS_FAILED, INVARIANT_STATUS_PASSED,
};
use soroban_sdk::{contract, BytesN, Env, Symbol};

#[contract]
struct Dummy;

#[test]
fn same_inputs_give_same_hash() {
    let env = Env::default();
    let contract = env.register(Dummy, ());
    let wasm = BytesN::from_array(&env, &[1u8; 32]);
    let reason = Symbol::new(&env, "ok");

    let h1 = env.as_contract(&contract, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &wasm,
            1,
            2,
            3,
            4,
            100,
            1_700_000_000,
            INVARIANT_STATUS_PASSED,
            &reason,
        )
    });
    let h2 = env.as_contract(&contract, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &wasm,
            1,
            2,
            3,
            4,
            100,
            1_700_000_000,
            INVARIANT_STATUS_PASSED,
            &reason,
        )
    });
    assert_eq!(h1, h2);
}

#[test]
fn changing_each_input_one_at_a_time_changes_hash() {
    let env = Env::default();
    let contract = env.register(Dummy, ());
    let wasm = BytesN::from_array(&env, &[1u8; 32]);
    let reason = Symbol::new(&env, "ok");
    let base = env.as_contract(&contract, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &wasm,
            1,
            2,
            3,
            4,
            100,
            1_700_000_000,
            INVARIANT_STATUS_PASSED,
            &reason,
        )
    });

    let changed_wasm = BytesN::from_array(&env, &[2u8; 32]);
    let changed_reason = Symbol::new(&env, "bad");
    let cases = [
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &changed_wasm,
                1,
                2,
                3,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                9,
                2,
                3,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                9,
                3,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                9,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                3,
                9,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                3,
                4,
                999,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                3,
                4,
                100,
                1_800_000_000,
                INVARIANT_STATUS_PASSED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                3,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_FAILED,
                &reason,
            )
        }),
        env.as_contract(&contract, || {
            compute_invariant_checkpoint_receipt_hash(
                &env,
                &wasm,
                1,
                2,
                3,
                4,
                100,
                1_700_000_000,
                INVARIANT_STATUS_PASSED,
                &changed_reason,
            )
        }),
    ];

    for (i, h) in cases.iter().enumerate() {
        assert_ne!(h, &base, "case {i} should change hash");
    }
}

#[test]
fn different_contract_address_gives_different_hash() {
    let env = Env::default();
    let contract_a = env.register(Dummy, ());
    let contract_b = env.register(Dummy, ());
    let wasm = BytesN::from_array(&env, &[1u8; 32]);
    let reason = Symbol::new(&env, "ok");

    let ha = env.as_contract(&contract_a, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &wasm,
            1,
            2,
            3,
            4,
            100,
            1_700_000_000,
            INVARIANT_STATUS_PASSED,
            &reason,
        )
    });
    let hb = env.as_contract(&contract_b, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &wasm,
            1,
            2,
            3,
            4,
            100,
            1_700_000_000,
            INVARIANT_STATUS_PASSED,
            &reason,
        )
    });
    assert_ne!(ha, hb);
}

#[test]
fn boundary_values_zero_and_maximum_work() {
    let env = Env::default();
    let contract = env.register(Dummy, ());

    let min = env.as_contract(&contract, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &BytesN::from_array(&env, &[0u8; 32]),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            &Symbol::new(&env, "a"),
        )
    });
    let max = env.as_contract(&contract, || {
        compute_invariant_checkpoint_receipt_hash(
            &env,
            &BytesN::from_array(&env, &[0xffu8; 32]),
            u32::MAX,
            u32::MAX,
            u32::MAX,
            u32::MAX,
            u32::MAX,
            u64::MAX,
            u32::MAX,
            &Symbol::new(&env, "max"),
        )
    });
    assert_ne!(min, max);
    assert_eq!(min.len(), 32);
    assert_eq!(max.len(), 32);
}

#[test]
fn auth_expiration_safety_margin_boundary_values() {
    // #407 assumptions/defaults: default 720, min 1, max 7200.
    assert_eq!(super::DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS, 720);
    assert_eq!(super::MIN_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS, 1);
    assert_eq!(super::MAX_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS, 7_200);

    assert!(super::validate_auth_expiration_safety_margin(0).is_err());
    assert!(super::validate_auth_expiration_safety_margin(1).is_ok());
    assert!(super::validate_auth_expiration_safety_margin(720).is_ok());
    assert!(super::validate_auth_expiration_safety_margin(7_200).is_ok());
    assert!(super::validate_auth_expiration_safety_margin(7_201).is_err());

    // below margin -> reject
    assert!(super::ensure_deadline_outside_auth_expiration_margin(100, 819, 720).is_err());
    // at margin (deadline == current + margin) -> reject
    assert!(super::ensure_deadline_outside_auth_expiration_margin(100, 820, 720).is_err());
    // above margin -> accept
    assert!(super::ensure_deadline_outside_auth_expiration_margin(100, 821, 720).is_ok());
}
