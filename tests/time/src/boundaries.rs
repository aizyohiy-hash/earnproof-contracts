//! Before, exact and after checks for every deadline family. Ledger state is
//! always set explicitly, so no test depends on host time.

use earnproof_shared::{
    AdminTransferState, AssuranceDowngradeState, ContractError, DisputeFilingAnchor,
    DisputeFilingPolicy, DisputeFilingStatus, EmergencyAction, EmergencyFastTrackPolicy,
    GovernanceRole, GovernanceRoleState, PauseScope, ProofError, ProofRegistrationInput,
    ProofValidity, SuccessorState, DISPUTE_FILING_POLICY_VERSION,
    ISSUER_ASSURANCE_COMMITMENT_VERSION,
};
use issuer_registry::{IssuerRegistryContract, IssuerRegistryContractClient};
use proof_registry::{ProofRegistryContract, ProofRegistryContractClient};
use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
use soroban_sdk::testutils::{Address as _, Ledger as _};
use soroban_sdk::{vec, Address, BytesN, Env};

const NOW: u64 = 1_000;

struct Deployment {
    env: Env,
    config: ProtocolConfigContractClient<'static>,
    issuers: IssuerRegistryContractClient<'static>,
    proofs: ProofRegistryContractClient<'static>,
    admin: Address,
    issuer: Address,
}

fn bytes(env: &Env, value: u8) -> BytesN<32> {
    BytesN::from_array(env, &[value; 32])
}

fn deploy() -> Deployment {
    let env = Env::default();
    env.mock_all_auths();
    env.ledger().set_timestamp(NOW);
    env.ledger().set_sequence_number(100);
    let admin = Address::generate(&env);
    let issuer = Address::generate(&env);

    let config_id = env.register(ProtocolConfigContract, ());
    let config = ProtocolConfigContractClient::new(&env, &config_id);
    config.initialize(&admin);
    config.approve_schema_version(&1);
    config.approve_proof_type(&bytes(&env, 1));

    let issuers_id = env.register(IssuerRegistryContract, ());
    let issuers = IssuerRegistryContractClient::new(&env, &issuers_id);
    issuers.initialize(&admin);
    issuers.register_issuer(&bytes(&env, 1), &issuer, &bytes(&env, 2), &bytes(&env, 99));

    let proofs_id = env.register(ProofRegistryContract, ());
    let proofs = ProofRegistryContractClient::new(&env, &proofs_id);
    proofs.initialize(&admin, &issuers_id, &config_id);
    Deployment {
        env,
        config,
        issuers,
        proofs,
        admin,
        issuer,
    }
}

impl Deployment {
    fn register(&self, id: u8, expires_at: u64) -> BytesN<32> {
        let proof_id = bytes(&self.env, id);
        self.proofs.register_proof_typed(
            &proof_id,
            &bytes(&self.env, id.wrapping_add(1)),
            &self.issuer,
            &1,
            &expires_at,
            &bytes(&self.env, 1),
        );
        proof_id
    }

    fn batch_entry(&self, id: u8, expires_at: u64) -> ProofRegistrationInput {
        ProofRegistrationInput {
            proof_id_hash: bytes(&self.env, id),
            commitment_hash: bytes(&self.env, id.wrapping_add(1)),
            schema_version: 1,
            expires_at,
            proof_type: bytes(&self.env, 1),
        }
    }

    /// Raises the registry's observed timestamp, then moves the ledger back.
    fn regress_timestamp(&self, observed: u64, reported: u64) {
        let probe = self.register(0xF0, u64::MAX);
        self.env.ledger().set_timestamp(observed);
        assert!(self.proofs.is_valid_proof(&probe));
        self.env.ledger().set_timestamp(reported);
    }
}

#[test]
fn every_proof_validity_query_agrees_at_the_expiry_boundary() {
    let d = deploy();
    let proof_id = d.register(10, NOW + 10);
    for (now, expected) in [
        (NOW + 9, ProofValidity::Active),
        (NOW + 10, ProofValidity::Active),
        (NOW + 11, ProofValidity::Expired),
    ] {
        d.env.ledger().set_timestamp(now);
        let valid = expected == ProofValidity::Active;
        assert_eq!(d.proofs.get_proof_validity(&proof_id), expected);
        assert_eq!(d.proofs.is_valid_proof(&proof_id), valid);
        assert_eq!(
            d.proofs.get_proof_validity_details(&proof_id).is_valid,
            valid
        );
    }
}

#[test]
fn archival_opens_exactly_when_validity_ends() {
    let d = deploy();
    let proof_id = d.register(11, NOW + 10);
    for now in [NOW + 9, NOW + 10] {
        d.env.ledger().set_timestamp(now);
        assert!(d.proofs.try_archive_proof(&proof_id).is_err());
    }
    d.env.ledger().set_timestamp(NOW + 11);
    d.proofs.archive_proof(&proof_id);
    assert!(d.proofs.is_archived(&proof_id));
}

#[test]
fn delayed_proof_activates_at_the_exact_timestamp() {
    let d = deploy();
    let proof_id = bytes(&d.env, 12);
    d.proofs.register_proof_with_activation(
        &proof_id,
        &bytes(&d.env, 13),
        &d.issuer,
        &1,
        &(NOW + 20),
        &(NOW + 10),
    );
    for (now, expected) in [
        (NOW + 9, ProofValidity::Pending(NOW + 10)),
        (NOW + 10, ProofValidity::Active),
        (NOW + 20, ProofValidity::Active),
        (NOW + 21, ProofValidity::Expired),
    ] {
        d.env.ledger().set_timestamp(now);
        assert_eq!(d.proofs.get_proof_validity(&proof_id), expected);
    }
}

#[test]
fn every_registration_path_uses_the_same_observed_timestamp() {
    let d = deploy();
    d.regress_timestamp(NOW + 50, NOW);

    // Each expiry is ahead of the reported time but not of the observed time.
    for expires_at in [NOW + 49, NOW + 50] {
        assert_eq!(
            d.proofs
                .try_register_proofs_batch(&vec![&d.env, d.batch_entry(20, expires_at)], &d.issuer),
            Err(Ok(ProofError::ProofExpired))
        );
        assert_eq!(
            d.proofs.try_register_proof_with_activation(
                &bytes(&d.env, 21),
                &bytes(&d.env, 22),
                &d.issuer,
                &1,
                &expires_at,
                &0,
            ),
            Err(Ok(ProofError::ProofExpired))
        );
    }
    d.proofs
        .register_proofs_batch(&vec![&d.env, d.batch_entry(20, NOW + 51)], &d.issuer);
    d.proofs.register_proof_with_activation(
        &bytes(&d.env, 21),
        &bytes(&d.env, 22),
        &d.issuer,
        &1,
        &(NOW + 51),
        &0,
    );
}

#[test]
fn batch_revocation_time_does_not_move_backward() {
    let d = deploy();
    let proof_id = d.register(23, NOW + 500);
    d.regress_timestamp(NOW + 50, NOW + 10);
    d.proofs
        .revoke_proofs_batch(&vec![&d.env, proof_id.clone()]);
    assert_eq!(d.proofs.get_proof(&proof_id).revoked_at, NOW + 50);
}

#[test]
fn dispute_window_is_half_open_and_cannot_reopen() {
    let d = deploy();
    let proof_id = d.register(30, NOW + 500);
    d.config.set_dispute_filing_policy(&DisputeFilingPolicy {
        version: DISPUTE_FILING_POLICY_VERSION,
        anchor: DisputeFilingAnchor::Created,
        opens_after_seconds: 5,
        closes_after_seconds: 10,
    });
    for (now, expected) in [
        (NOW + 4, DisputeFilingStatus::NotYetOpen),
        (NOW + 5, DisputeFilingStatus::Eligible),
        (NOW + 9, DisputeFilingStatus::Eligible),
        (NOW + 10, DisputeFilingStatus::Closed),
        (NOW + 11, DisputeFilingStatus::Closed),
        // The ledger reports an earlier time after the window closed.
        (NOW + 9, DisputeFilingStatus::Closed),
    ] {
        d.env.ledger().set_timestamp(now);
        assert_eq!(
            d.proofs.get_dispute_filing_eligibility(&proof_id).status,
            expected,
            "timestamp {now}"
        );
    }
    assert_eq!(
        d.proofs
            .try_open_dispute(&proof_id, &d.issuer, &bytes(&d.env, 31)),
        Err(Ok(ProofError::DisputeFilingWindowClosed))
    );
}

#[test]
fn emergency_proposal_is_live_before_and_dead_at_its_expiry_ledger() {
    let d = deploy();
    let guardian = Address::generate(&d.env);
    d.config.set_emergency_policy(&EmergencyFastTrackPolicy {
        enabled: true,
        threshold: 1,
        guardians: vec![&d.env, guardian.clone()],
        max_lifetime_ledgers: 20,
    });
    let propose = |reason: u8| {
        d.config.propose_emergency_action(
            &EmergencyAction::ScopedPause(PauseScope::Disputes),
            &bytes(&d.env, reason),
            &120,
            &guardian,
        )
    };
    let (first, second) = (propose(1), propose(2));

    d.env.ledger().set_sequence_number(119);
    assert_eq!(
        d.config.try_expire_emergency_authorization(&first),
        Err(Ok(ContractError::ApprovalProposalExpired))
    );
    d.config.approve_emergency_action(&first, &guardian);

    // At the boundary approval and execution stop, and cleanup starts.
    d.env.ledger().set_sequence_number(120);
    assert_eq!(
        d.config.try_approve_emergency_action(&second, &guardian),
        Err(Ok(ContractError::ApprovalProposalExpired))
    );
    assert_eq!(
        d.config.try_execute_emergency_action(&first),
        Err(Ok(ContractError::ApprovalProposalExpired))
    );
    d.config.expire_emergency_authorization(&first);
    d.env.ledger().set_sequence_number(121);
    d.config.expire_emergency_authorization(&second);
}

#[test]
fn delegated_role_is_active_from_activation_until_expiration() {
    let d = deploy();
    let delegate = Address::generate(&d.env);
    let role = GovernanceRole::IssuerManagement;
    d.issuers
        .grant_governance_role(&bytes(&d.env, 40), &role, &delegate, &110, &Some(120));
    for (ledger, expected) in [
        (109, GovernanceRoleState::Pending),
        (110, GovernanceRoleState::Active),
        (119, GovernanceRoleState::Active),
        (120, GovernanceRoleState::Expired),
        (121, GovernanceRoleState::Expired),
    ] {
        d.env.ledger().set_sequence_number(ledger);
        assert_eq!(
            d.issuers.governance_role_state(&role, &delegate),
            expected,
            "ledger {ledger}"
        );
    }
}

#[test]
fn admin_recovery_nomination_expires_at_the_exact_ledger_on_every_contract() {
    let d = deploy();
    let next = Address::generate(&d.env);
    macro_rules! check {
        ($client:expr) => {{
            d.env.ledger().set_sequence_number(100);
            $client.nominate_admin(&next);
            let deadline = $client.get_admin_transfer_status().expires_at_ledger;
            for (ledger, expected) in [
                (deadline - 1, AdminTransferState::Pending),
                (deadline, AdminTransferState::Expired),
                (deadline + 1, AdminTransferState::Expired),
            ] {
                d.env.ledger().set_sequence_number(ledger);
                assert_eq!($client.get_admin_transfer_status().state, expected);
            }
            assert!($client.try_accept_admin().is_err());
            assert_eq!($client.get_admin(), d.admin);
        }};
    }
    check!(d.config);
    check!(d.issuers);
    check!(d.proofs);
}

#[test]
fn successor_timelock_elapses_at_the_exact_ledger_on_every_contract() {
    let d = deploy();
    let successor = Address::generate(&d.env);
    macro_rules! check {
        ($client:expr $(, $proposal:expr)?) => {{
            d.env.ledger().set_sequence_number(100);
            $client.nominate_successor($(&bytes(&d.env, $proposal),)? &successor);
            let ready_at = $client.get_successor_status().earliest_activation_ledger;
            d.env.ledger().set_sequence_number(ready_at - 1);
            assert_eq!($client.get_successor_status().state, SuccessorState::Pending);
            assert!($client.try_activate_successor($(&bytes(&d.env, $proposal + 1))?).is_err());
            d.env.ledger().set_sequence_number(ready_at);
            assert_eq!($client.get_successor_status().state, SuccessorState::Ready);
            $client.activate_successor($(&bytes(&d.env, $proposal + 1))?);
        }};
    }
    check!(d.proofs);
    check!(d.issuers, 50);
    check!(d.config);
}

#[test]
fn address_rotation_can_be_accepted_only_before_its_expiry_ledger() {
    for (offset, accepted) in [(-1i64, true), (0, false), (1, false)] {
        let d = deploy();
        let issuer_id = bytes(&d.env, 1);
        d.issuers
            .rotate_issuer_address(&issuer_id, &Address::generate(&d.env));
        let deadline = d
            .issuers
            .get_pending_issuer_rotation(&issuer_id)
            .unwrap()
            .expires_at_ledger;
        d.env
            .ledger()
            .set_sequence_number((i64::from(deadline) + offset) as u32);
        assert_eq!(
            d.issuers
                .try_accept_issuer_address_rotation(&issuer_id)
                .is_ok(),
            accepted,
            "offset {offset}"
        );
    }
}

#[test]
fn assurance_downgrade_cooldown_is_pending_before_and_ready_at_effective_ledger() {
    let d = deploy();
    let issuer_id = bytes(&d.env, 1);
    d.issuers
        .set_issuer_assurance_level(&issuer_id, &ISSUER_ASSURANCE_COMMITMENT_VERSION, &5);
    d.issuers.set_assurance_downgrade_cooldown(&15);
    d.issuers.schedule_issuer_assurance_downgrade(
        &issuer_id,
        &ISSUER_ASSURANCE_COMMITMENT_VERSION,
        &2,
        &115,
    );

    d.env.ledger().set_sequence_number(114);
    assert_eq!(
        d.issuers.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Pending
    );
    assert!(d
        .issuers
        .try_apply_issuer_assurance_downgrade(&issuer_id)
        .is_err());

    d.env.ledger().set_sequence_number(115);
    assert_eq!(
        d.issuers.get_issuer_assurance_downgrade_state(&issuer_id),
        AssuranceDowngradeState::Ready
    );
    let committed = d.issuers.apply_issuer_assurance_downgrade(&issuer_id);
    assert_eq!(committed.assurance_level, 2);
    assert_eq!(committed.effective_ledger, 115);
}
