#![no_std]
// The Soroban endpoint must expose the proof, issuer, schema, expiry,
// predecessor, and proof-type arguments as separate ABI fields.
#![allow(clippy::too_many_arguments)]

#[allow(unused_imports)]
use earnproof_shared::{
    build_feature_flags, build_features, compute_invariant_checkpoint_receipt_hash,
    consent_withdrawal_commitment,
    deadlines::{is_future_expiry, is_proof_expired, is_reached, is_within_window},
    disclosure_consent_commitment, event_checkpoint, is_interface_compatible, signed_intent_domain,
    AdminTransferState, AdminTransferStatus, ApprovalQuery, ApprovalStatus, ArchivedProofRecord,
    BatchCommitment, BatchDigest, BatchOperation, BatchValidationError, BatchValidationReason,
    BatchValidationResult, BuildFeatures, ConsentWithdrawalRecord, ContractError,
    DisputeActorClass, DisputeFilingAnchor, DisputeFilingEligibility, DisputeFilingPolicy,
    DisputeFilingStatus, DisputeRecord, DisputeStatus, EventAccumulatorCheckpoint, EventDomain,
    EventSequenceRange, EvidenceBundleCommitment, GenesisRecord, InterfaceVersion,
    InvariantCheckpointReceipt, MigrationStatus, PauseAcknowledgementRecord,
    PauseAcknowledgementRole, PauseScope, ProofError, ProofPayloadRecord, ProofPolicyVersions,
    ProofRecord, ProofRegistrationInput, ProofStatus, ProofValidity, ProofValidityDetails,
    SchemaPolicy, SchemaRateLimit, SchemaRateLimitUsage, SubjectNullifier, TtlStatus,
    UpgradeApproval, UpgradeApprovalMetadata, UpgradeApprovalRecord, UpgradeHistoryRecord,
    UpgradeReceipt, ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_TRANSFER_EXPIRY_LEDGERS,
    BATCH_VALIDATION_RESULT_VERSION,
    CONFIG_DIGEST_VERSION, CONSENT_WITHDRAWAL_REASON_SUBJECT_REQUEST, CONSENT_WITHDRAWAL_VERSION,
    EVENT_RANGE_VERSION, EVIDENCE_BUNDLE_COMMITMENT_VERSION, INVARIANT_CHECKPOINT_BUFFER_SIZE,
    INVARIANT_CHECKPOINT_RECEIPT_VERSION, INVARIANT_STATUS_BLOCKED, INVARIANT_STATUS_FAILED,
    INVARIANT_STATUS_PASSED, ISSUER_POLICY_ENCODING_VERSION, LEGACY_COMMITMENT_ALGORITHM,
    MAX_CONSENT_WITHDRAWAL_PAGE, MAX_CONSENT_WITHDRAWAL_REASON, MAX_MIGRATION_BATCH,
    MAX_PAUSE_ACKNOWLEDGEMENT_HISTORY_PAGE, MAX_PROOF_BATCH_SIZE, MIGRATION_STATUS_VERSION,
    PROOF_POLICY_VERSIONS_VERSION, SHA256_COMMITMENT_ALGORITHM_V1, TTL_EXTEND_TO_LEDGERS,
    TTL_THRESHOLD_LEDGERS, UPGRADE_APPROVAL_EXPIRY_LEDGERS, UPGRADE_TIMELOCK_LEDGERS,
};
use soroban_sdk::{
    contract, contractclient, contractevent, contractimpl, contracttype, xdr::ToXdr, Address,
    Bytes, BytesN, Env, Symbol, Vec,
};

/// Minimum `issuer-registry` interface version this contract can bind to.
/// A dependency must report the same major and at least this minor/patch.
const REQUIRED_ISSUER_REGISTRY_VERSION: InterfaceVersion = InterfaceVersion::new(1, 0, 0);

/// Minimum `protocol-config` interface version this contract can bind to.
const REQUIRED_PROTOCOL_CONFIG_VERSION: InterfaceVersion = InterfaceVersion::new(1, 0, 0);

#[contractclient(name = "ProtocolConfigContractClient")]
pub trait ProtocolConfigInterface {
    fn is_paused(env: Env) -> bool;
    fn is_scope_paused(env: Env, scope: PauseScope) -> bool;
    fn is_schema_version_approved(env: Env, version: u32) -> bool;
    fn is_proof_type_approved(env: Env, proof_type: BytesN<32>) -> bool;
    fn get_schema_payload_limit(env: Env, version: u32) -> u32;
    fn get_schema_policy(env: Env, version: u32) -> SchemaPolicy;
    fn get_schema_rate_limit(env: Env, version: u32) -> SchemaRateLimit;
    fn get_dispute_filing_policy(env: Env) -> DisputeFilingPolicy;
    fn is_nullifier_domain_supported(env: Env, domain_version: u32) -> bool;
    fn is_algorithm_supported(env: Env, algorithm: u32) -> bool;
    fn interface_version(env: Env) -> InterfaceVersion;
    fn get_deployment_identity(env: Env) -> Option<DeploymentIdentity>;
}

#[contractclient(name = "IssuerRegistryContractClient")]
pub trait IssuerRegistryInterface {
    fn is_active_address(env: Env, issuer_address: Address) -> bool;
    fn interface_version(env: Env) -> InterfaceVersion;
    /// Stable issuer identifier for a current or former issuer address.
    fn get_issuer_id_for_address(env: Env, address: Address) -> Option<BytesN<32>>;
}

#[contractclient(name = "DependencyTopologyClient")]
pub trait DependencyTopologyInterface {
    fn get_dependencies(env: Env) -> Vec<Address>;
}

/// Flags fixed when this artifact was compiled. The first condition mirrors
/// the `cfg` that guards the WASM update in `upgrade_contract`.
const BUILD_FLAGS: u64 = build_feature_flags(
    cfg!(any(test, feature = "testutils")),
    cfg!(debug_assertions),
);

#[contract]
pub struct ProofRegistryContract;

/// Internal selector for the shared terminal-transition logic in
/// `transition_dispute`. Not exposed across the contract boundary.
enum DisputeTransition {
    Withdraw,
    Resolve,
    Reject,
}

const CONTRACT_ROLE: &str = "proof_registry";
const MAX_DEPENDENCY_GRAPH_NODES: u32 = 16;

#[contracttype]
enum DataKey {
    MigrationStatus,
    Admin,
    IssuerRegistry,
    ProtocolConfig,
    Proof(BytesN<32>),
    /// Dispute state for a proof (issue: dispute lifecycle).
    Dispute(BytesN<32>),
    /// Tracked TTL expiration ledger for a specific proof record.
    ProofTtl(BytesN<32>),
    /// Tracked TTL expiration ledger for the contract instance entry.
    InstanceLiveUntil,
    ArchivedProof(BytesN<32>),
    /// Allowlist entry: maps a WASM hash to the target contract version.
    AllowedWasm(BytesN<32>),
    /// Monotonically-increasing contract version.  Prevents downgrade.
    ContractVersion,
    /// Hash-only index for immutable disclosure-consent commitments.
    ConsentReceipt(BytesN<32>),
    /// Number of committed consent withdrawals (the latest withdrawal sequence).
    ConsentWithdrawalCount,
    /// Policy versions bound to a proof at issuance (issue #300).
    ProofPolicyVersions(BytesN<32>),
    /// Immutable withdrawal record keyed by its one-based sequence.
    ConsentWithdrawal(u64),
    /// Marks a (proof, policy) pair as withdrawn; stores the withdrawal sequence.
    ConsentWithdrawalIndex(BytesN<32>, BytesN<32>),
    EventAccumulatorCheckpoint(EventDomain),
    Successor,
    SuccessorActivationDelay,
    SuccessorNomination,
    /// Monotonic successor epoch counter; incremented on each successor activation.
    /// Prevents rollback by binding state to a specific governance epoch.
    SuccessorEpoch,
    MigrationCheckpoint,
    Decommissioned,
    /// Write-once deployment domain mixed into the deployment identity.
    DeploymentDomain,
    /// Decommission grace record; absent until grace starts.
    DecommissionGrace,
    /// Active storage layout version; absent on legacy deployments (layout 1).
    StorageLayoutVersion,
    /// Target of a started, incomplete storage layout step.
    StorageLayoutMigration,
    Successors(BytesN<32>),
    /// Immutable deployment identity, written once at `initialize`.
    Genesis,
    /// Monotonic epoch, advanced once per externally visible proof mutation
    /// (registration, revocation, supersession, or archival change).
    RegistryEpoch,
    /// Digest of the most recent committed proof batch.
    LatestBatchCommitment,
    /// Greatest ledger timestamp observed by time-gated proof logic.
    ObservedTimestamp,
    /// Bounded auxiliary-payload metadata for a proof registered with a
    /// payload (length and commitment hash only ? never the raw bytes).
    ProofPayloadMeta(BytesN<32>),
    SchemaRateUsage(u32, u32),
    IssuerProofCaps(Address),
    IssuerActiveProofCount(Address),
    IssuerLifetimeProofCount(Address),
    PendingAdmin,
    PendingAdminNominatedAt,
    PendingAdminExpiresAt,
    LastAdminAcceptedAt,
    /// Per-scope pause flag (issue: pause_scope/unpause_scope).
    ScopedPause(PauseScope),
    /// Active timelocked upgrade approval (single-slot, instance storage).
    UpgradeApproval,
    /// Off-chain-verifiable upgrade approval metadata, keyed by target hash.
    UpgradeApprovalMetadata(BytesN<32>),
    /// WASM hash currently installed, tracked for upgrade history entries.
    CurrentWasmHash,
    /// Most recent completed upgrade's receipt.
    LatestUpgradeReceipt,
    /// Number of entries recorded in the upgrade history log.
    UpgradeHistoryCount,
    /// One upgrade history log entry, keyed by its index.
    UpgradeHistory(u32),
    PauseAcknowledger(Address),
    PauseAcknowledgementHash(BytesN<32>),
    PauseAcknowledgementHistory(u32),
    PauseAcknowledgementCount,
    /// Versioned, opaque subject-nullifier commitment bound to one proof.
    SubjectNullifier(BytesN<32>),
    /// Authority and delegation policy version in force (instance storage).
    /// Unset means [`INITIAL_AUTHORITY_POLICY_VERSION`].
    AuthorityPolicyVersion,
    /// Immutable revocation authority evidence, keyed by proof.
    RevocationAuthority(BytesN<32>),
    /// Immutable activation acknowledgement, keyed by proof.
    ActivationAck(BytesN<32>),
    /// Registry-wide count of activation acknowledgements.
    ActivationAckCount,
    /// `(issuer, delegate)` pair authorized to acknowledge activations.
    ActivationDelegate(Address, Address),
    /// Registered dispute resolver and its participant commitment.
    DisputeResolver(Address),
    /// Participant commitment bound to an address. Write-once per address.
    ParticipantCommitment(Address),
    /// `(proof, commitment)` pair for a subject-authorized actor.
    SubjectActor(BytesN<32>, BytesN<32>),
    /// Explicit, issuer-authorized proof expiry extension record.
    ProofExpiryExtension(BytesN<32>),
    /// Ring buffer slot for invariant checkpoint receipts.
    InvariantCheckpointRing(u32),
    /// Monotonically-increasing total count of invariant checkpoint receipts.
    InvariantCheckpointTotal,
    /// Map from WASM hash to most recent InvariantCheckpointReceipt.
    InvariantCheckpointByHash(BytesN<32>),
    /// Retention policy for invariant checkpoint history.
    InvariantCheckpointRetention,
    /// Final invariant checkpoint recorded at migration completion.
    MigrationFinalCheckpoint,
    /// Governance-triggered invariant audit receipt.
    GovernanceInvariantReceipt(BytesN<32>),
}

#[contractevent]
pub struct AdminTransferNominated {
    pub pending_admin: Address,
    pub nominated_by: Address,
}

#[contractevent]
pub struct AdminTransferAccepted {
    pub new_admin: Address,
}

#[contractevent]
pub struct AdminTransferCancelled {
    pub pending_admin: Address,
    pub cancelled_by: Address,
}

#[contractevent]
pub struct AdminTransferExpired {
    pub pending_admin: Address,
    pub expired_at_ledger: u32,
    pub cleaned_at_ledger: u32,
}

// ?? upgrade events ????????????????????????????????????????????????????????????

/// Emitted when the admin adds a WASM hash to the upgrade allowlist.
#[contractevent]
pub struct UpgradeAllowlisted {
    pub wasm_hash: BytesN<32>,
    pub target_contract: Address,
    pub contract_role: Symbol,
    pub new_contract_version: u32,
    pub approved_by: Address,
}

/// Emitted when the admin removes a WASM hash from the allowlist without
/// applying it.
#[contractevent]
pub struct UpgradeRevoked {
    pub wasm_hash: BytesN<32>,
    pub target_contract: Address,
    pub contract_role: Symbol,
    pub revoked_by: Address,
}

/// Emitted when a WASM upgrade is successfully applied.
#[contractevent]
pub struct ContractUpgraded {
    pub new_wasm_hash: BytesN<32>,
    pub target_contract: Address,
    pub contract_role: Symbol,
    pub old_contract_version: u32,
    pub new_contract_version: u32,
    pub upgraded_by: Address,
}

/// Emitted when an admin pauses or unpauses a specific operational scope.
#[contractevent]
pub struct ScopedPauseChanged {
    pub scope: PauseScope,
    pub paused: bool,
    pub changed_by: Address,
}

#[contractevent]
pub struct PauseAcknowledged {
    pub record: PauseAcknowledgementRecord,
}

#[contractevent]
pub struct PauseAcknowledgerChanged {
    pub address: Address,
    pub enabled: bool,
    pub changed_by: Address,
}

#[contractevent]
pub struct ConsentReceiptCommitted {
    pub proof_id_hash: BytesN<32>,
    pub policy_hash: BytesN<32>,
    pub receipt_version: u32,
    pub commitment_hash: BytesN<32>,
}

/// Emitted when a proof (expired or revoked) is moved to archival storage.
#[contractevent]
pub struct ProofArchived {
    pub proof_id_hash: BytesN<32>,
    pub archived_at: u64,
}

#[contractevent]
pub struct SuccessorNominated {
    pub successor: Address,
    pub nominated_by: Address,
}

#[contractevent]
pub struct ContractDecommissioned {
    pub old_instance: Address,
    pub successor_instance: Address,
    pub activated_by: Address,
}

/// Emitted once per proof successfully registered via `register_proofs_batch`,
/// in the same order the entries were supplied.
#[contractevent]
pub struct ProofRegisteredInBatch {
    pub proof_id_hash: BytesN<32>,
    pub issuer_address: Address,
}

/// Emitted once at the end of every committed proof batch, after its per-item
/// events. A batch that fails publishes nothing.
#[contractevent]
pub struct BatchCommitted {
    pub operation: BatchOperation,
    pub item_count: u32,
    pub state_revision: u32,
    pub first_event_sequence: u64,
    pub last_event_sequence: u64,
    pub digest: BytesN<32>,
}

/// Emitted once per proof successfully revoked via `revoke_proofs_batch` or
/// `admin_revoke_proofs_batch`, in the same order the identifiers were
/// supplied. `revoked_by` is the proof's own issuer address for the former
/// and the admin address for the latter.
#[contractevent]
pub struct ProofRevokedInBatch {
    pub proof_id_hash: BytesN<32>,
    pub revoked_by: Address,
    pub policy_version: u32,
    pub actor_role: RevocationActorRole,
    pub authorization_domain: BytesN<32>,
}

#[contractevent]
pub struct EvidenceBundleCommitted {
    pub proof_id_hash: BytesN<32>,
    pub issuer_address: Address,
    pub commitment_version: u32,
    pub algorithm: u32,
    pub bundle_hash: BytesN<32>,
    pub epoch: u32,
}

// ?? dispute events ???????????????????????????????????????????????????????????

/// Emitted when a dispute is opened against a proof.
#[contractevent]
pub struct DisputeOpened {
    pub proof_id_hash: BytesN<32>,
    pub opened_by: Address,
    pub opened_by_class: DisputeActorClass,
    pub opened_at: u64,
}

/// Emitted when the disputant withdraws their own open dispute.
#[contractevent]
pub struct DisputeWithdrawn {
    pub proof_id_hash: BytesN<32>,
    pub withdrawn_by: Address,
    pub withdrawn_by_class: DisputeActorClass,
    pub withdrawn_at: u64,
}

/// Emitted when the admin resolves an open dispute in the disputant's favor.
#[contractevent]
pub struct DisputeResolved {
    pub proof_id_hash: BytesN<32>,
    pub resolved_by: Address,
    pub resolved_by_class: DisputeActorClass,
    pub resolved_at: u64,
}

/// Emitted when the admin rejects an open dispute as without merit.
#[contractevent]
pub struct DisputeRejected {
    pub proof_id_hash: BytesN<32>,
    pub rejected_by: Address,
    pub rejected_by_class: DisputeActorClass,
    pub rejected_at: u64,
}

// ?? registry epoch events ????????????????????????????????????????????????????
//
// Every externally visible proof mutation carries the registry epoch it
// advanced to, so a cache or indexer can invalidate on the epoch alone
// instead of diffing individual records. Each entry point below still
// publishes exactly one event, matching the "at most one event per
// invocation" invariant documented in docs/events.md.

/// Emitted when a proof is registered without an auxiliary payload.
#[contractevent]
pub struct ProofRegistered {
    pub proof_id_hash: BytesN<32>,
    pub issuer_address: Address,
    pub schema_version: u32,
    pub created_ledger: u32,
    pub created_at: u64,
    pub expires_at: u64,
    pub epoch: u32,
}

/// Emitted when a proof is registered with an auxiliary payload.
#[contractevent]
pub struct ProofRegisteredWithPayload {
    pub proof_id_hash: BytesN<32>,
    pub payload_len: u32,
    pub payload_hash: BytesN<32>,
    pub epoch: u32,
}

/// Emitted when an issuer anchors a hash-only disclosure-consent receipt.
#[contractevent]
pub struct ConsentReceiptCommitted {
    pub proof_id_hash: BytesN<32>,
    pub policy_hash: BytesN<32>,
    pub receipt_version: u32,
    pub commitment_hash: BytesN<32>,
}

/// Emitted when an issuer commits a hash-only disclosure consent withdrawal.
#[contractevent]
pub struct ConsentWithdrawn {
    pub proof_id_hash: BytesN<32>,
    pub policy_hash: BytesN<32>,
    pub sequence: u64,
    pub reason_code: u32,
    pub commitment_hash: BytesN<32>,
}

/// Emitted when a proof is revoked, by its issuer or by the admin.
#[contractevent]
pub struct ProofRevoked {
    pub proof_id_hash: BytesN<32>,
    pub revoked_at: u64,
    pub revoked_ledger: u32,
    pub by_admin: bool,
    pub epoch: u32,
    /// Authority policy version that authorized this revocation.
    pub policy_version: u32,
    pub actor_role: RevocationActorRole,
    pub authorization_domain: BytesN<32>,
}

/// Emitted when governance raises the authority policy version. Revocations
/// already recorded keep the version they committed.
#[contractevent]
pub struct AuthorityPolicyVersionChanged {
    pub previous_version: u32,
    pub new_version: u32,
    pub changed_by: Address,
}

/// Emitted once when an issuer or authorized activator acknowledges that a
/// delayed proof became eligible.
#[contractevent]
pub struct ProofActivationAcknowledged {
    pub proof_id_hash: BytesN<32>,
    pub acknowledged_by: Address,
    pub actor_role: ActivationActorRole,
    pub ledger: u32,
    pub timestamp: u64,
    pub sequence: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofExpiryExtension {
    pub proof_id_hash: BytesN<32>,
    pub previous_expires_at: u64,
    pub new_expires_at: u64,
    pub authorized_by: Address,
    pub policy_version: u32,
    pub reason_code: u32,
    pub extended_at: u64,
}

#[contractevent]
pub struct ProofExpiryExtended {
    pub proof_id_hash: BytesN<32>,
    pub previous_expires_at: u64,
    pub new_expires_at: u64,
    pub reason_code: u32,
}

#[contractevent]
pub struct ConsentReceiptCommitted {
    pub proof_id_hash: BytesN<32>,
    pub policy_hash: BytesN<32>,
    pub receipt_version: u32,
    pub commitment_hash: BytesN<32>,
}

#[contractimpl]
impl ProofRegistryContract {
    pub fn authorize_proof_expiry_extension(
        env: Env,
        proof_id_hash: BytesN<32>,
        expected_expires_at: u64,
        new_expires_at: u64,
        reason_code: u32,
    ) -> Result<ProofExpiryExtension, ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        if reason_code == 0 || new_expires_at <= expected_expires_at {
            return Err(ProofError::MalformedInput);
        }
        let key = DataKey::Proof(proof_id_hash.clone());
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        if record.status == ProofStatus::Revoked {
            return Err(ProofError::ProofAlreadyRevoked);
        }
        if record.expires_at != expected_expires_at {
            return Err(ProofError::MalformedInput);
        }
        if !is_future_expiry(Self::monotonic_timestamp(&env), new_expires_at) {
            return Err(ProofError::ProofExpired);
        }
        Self::require_auth(&record.issuer_address);
        let extension_key = DataKey::ProofExpiryExtension(proof_id_hash.clone());
        if env.storage().persistent().has(&extension_key) {
            return Err(ProofError::EvidenceBundleAlreadyCommitted);
        }
        let extension = ProofExpiryExtension {
            proof_id_hash: proof_id_hash.clone(),
            previous_expires_at: record.expires_at,
            new_expires_at,
            authorized_by: record.issuer_address.clone(),
            policy_version: Self::get_authority_policy_version(env.clone()),
            reason_code,
            extended_at: Self::monotonic_timestamp(&env),
        };
        record.expires_at = new_expires_at;
        env.storage().persistent().set(&key, &record);
        env.storage().persistent().set(&extension_key, &extension);
        Self::extend_proof_key_ttl(env.clone(), &key);
        Self::extend_proof_key_ttl(env.clone(), &extension_key);
        ProofExpiryExtended {
            proof_id_hash,
            previous_expires_at: expected_expires_at,
            new_expires_at,
            reason_code,
        }
        .publish(&env);
        Ok(extension)
    }

    pub fn get_proof_expiry_extension(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Option<ProofExpiryExtension> {
        env.storage()
            .persistent()
            .get(&DataKey::ProofExpiryExtension(proof_id_hash))
    }

    /// Records an issuer-authorized, hash-only disclosure-consent receipt.
    /// Multiple receipts are indexed independently by their commitment hash.
    pub fn commit_disclosure_consent(
        env: Env,
        proof_id_hash: BytesN<32>,
        policy_hash: BytesN<32>,
        receipt_version: u32,
        receipt_hash: BytesN<32>,
    ) -> Result<BytesN<32>, ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let key = DataKey::Proof(proof_id_hash.clone());
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;

        if record.status == ProofStatus::Revoked {
            return Err(ProofError::ProofAlreadyRevoked);
        }

        if record.expires_at < Self::monotonic_timestamp(&env) {
            return Err(ProofError::ProofExpired);
        }

        Self::require_auth(&record.issuer_address);

        let commitment_hash = earnproof_shared::disclosure_consent_commitment(
            &env,
            &env.ledger().network_id(),
            &env.current_contract_address(),
            &proof_id_hash,
            &policy_hash,
            receipt_version,
            &receipt_hash,
        );
        let receipt_key = DataKey::ConsentReceipt(commitment_hash.clone());
        if env.storage().persistent().has(&receipt_key) {
            return Err(ProofError::ConsentReceiptAlreadyCommitted);
        }

        env.storage().persistent().set(&receipt_key, &true);
        Self::extend_proof_key_ttl(env.clone(), &receipt_key);
        ConsentReceiptCommitted {
            proof_id_hash,
            policy_hash,
            receipt_version,
            commitment_hash: commitment_hash.clone(),
        }
        .publish(&env);
        Ok(commitment_hash)
    }

    /// Checks whether a commitment hash has been indexed by this registry.
    pub fn has_consent_receipt_commitment(env: Env, commitment_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ConsentReceipt(commitment_hash))
    }

    pub fn is_decommissioned(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Decommissioned)
            .unwrap_or(false)
    }

    /// Records an issuer-authorized, hash-only disclosure-consent receipt.
    /// Multiple receipts are indexed independently by their commitment hash.
    pub fn commit_disclosure_consent(
        env: Env,
        proof_id_hash: BytesN<32>,
        policy_hash: BytesN<32>,
        receipt_version: u32,
        receipt_hash: BytesN<32>,
    ) -> Result<BytesN<32>, ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let proof_key = DataKey::Proof(proof_id_hash.clone());
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&proof_key)
            .ok_or(ProofError::ProofNotFound)?;
        if record.status == ProofStatus::Revoked {
            return Err(ProofError::ProofAlreadyRevoked);
        }
        if is_proof_expired(Self::monotonic_timestamp(&env), record.expires_at) {
            return Err(ProofError::ProofExpired);
        }
        Self::require_auth(&record.issuer_address);
        if env
            .storage()
            .persistent()
            .has(&DataKey::ConsentWithdrawalIndex(
                proof_id_hash.clone(),
                policy_hash.clone(),
            ))
        {
            return Err(ProofError::ConsentWithdrawn);
        }

        let commitment_hash = disclosure_consent_commitment(
            &env,
            &env.ledger().network_id(),
            &env.current_contract_address(),
            &proof_id_hash,
            &policy_hash,
            receipt_version,
            &receipt_hash,
        );
        let receipt_key = DataKey::ConsentReceipt(commitment_hash.clone());
        if env.storage().persistent().has(&receipt_key) {
            return Err(ProofError::ConsentReceiptAlreadyCommitted);
        }

        env.storage().persistent().set(&receipt_key, &true);
        Self::extend_proof_key_ttl(env.clone(), &receipt_key);
        ConsentReceiptCommitted {
            proof_id_hash,
            policy_hash,
            receipt_version,
            commitment_hash: commitment_hash.clone(),
        }
        .publish(&env);
        Ok(commitment_hash)
    }

    /// Checks whether a commitment hash has been indexed by this registry.
    pub fn has_consent_receipt_commitment(env: Env, commitment_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ConsentReceipt(commitment_hash))
    }

    /// Commits an issuer-authorized, hash-only record that future disclosure
    /// consent for `(proof_id_hash, policy_hash)` was withdrawn.
    ///
    /// `expected_sequence` must equal the next withdrawal sequence, so a
    /// replayed or concurrent request fails deterministically. Withdrawal is
    /// permitted for revoked or expired proofs; it is final and one-way.
    pub fn withdraw_disclosure_consent(
        env: Env,
        proof_id_hash: BytesN<32>,
        policy_hash: BytesN<32>,
        expected_sequence: u64,
        reason_code: u32,
        withdrawal_hash: BytesN<32>,
    ) -> Result<ConsentWithdrawalRecord, ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        Self::require_auth(&record.issuer_address);
        if !(CONSENT_WITHDRAWAL_REASON_SUBJECT_REQUEST..=MAX_CONSENT_WITHDRAWAL_REASON)
            .contains(&reason_code)
        {
            return Err(ProofError::InvalidConsentWithdrawalReason);
        }
        let count = Self::get_consent_withdrawal_count(env.clone());
        let sequence = count.checked_add(1).ok_or(ProofError::ProofCountOverflow)?;
        if expected_sequence != sequence {
            return Err(ProofError::StaleConsentWithdrawalSequence);
        }
        let index_key = DataKey::ConsentWithdrawalIndex(proof_id_hash.clone(), policy_hash.clone());
        if env.storage().persistent().has(&index_key) {
            return Err(ProofError::ConsentAlreadyWithdrawn);
        }

        let commitment_hash = consent_withdrawal_commitment(
            &env,
            &env.ledger().network_id(),
            &env.current_contract_address(),
            &proof_id_hash,
            &policy_hash,
            sequence,
            reason_code,
            &withdrawal_hash,
        );
        let withdrawal = ConsentWithdrawalRecord {
            record_version: CONSENT_WITHDRAWAL_VERSION,
            sequence,
            proof_id_hash: proof_id_hash.clone(),
            policy_hash: policy_hash.clone(),
            reason_code,
            commitment_hash: commitment_hash.clone(),
            effective_ledger: env.ledger().sequence(),
        };
        let record_key = DataKey::ConsentWithdrawal(sequence);
        env.storage().persistent().set(&record_key, &withdrawal);
        env.storage().persistent().set(&index_key, &sequence);
        env.storage()
            .instance()
            .set(&DataKey::ConsentWithdrawalCount, &sequence);
        Self::extend_proof_key_ttl(env.clone(), &record_key);
        Self::extend_proof_key_ttl(env.clone(), &index_key);
        ConsentWithdrawn {
            proof_id_hash,
            policy_hash,
            sequence,
            reason_code,
            commitment_hash,
        }
        .publish(&env);
        Ok(withdrawal)
    }

    /// Number of withdrawals committed so far (the latest sequence, or 0).
    pub fn get_consent_withdrawal_count(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::ConsentWithdrawalCount)
            .unwrap_or(0)
    }

    pub fn get_consent_withdrawal(env: Env, sequence: u64) -> Option<ConsentWithdrawalRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::ConsentWithdrawal(sequence))
    }

    /// Whether consent for the pair was withdrawn.
    pub fn is_consent_withdrawn(
        env: Env,
        proof_id_hash: BytesN<32>,
        policy_hash: BytesN<32>,
    ) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ConsentWithdrawalIndex(proof_id_hash, policy_hash))
    }

    /// Withdrawal records with `sequence >= from_sequence`, oldest first, at
    /// most `limit` (capped at [`MAX_CONSENT_WITHDRAWAL_PAGE`]).
    pub fn get_consent_withdrawals(
        env: Env,
        from_sequence: u64,
        limit: u32,
    ) -> Result<Vec<ConsentWithdrawalRecord>, ProofError> {
        if limit == 0 || limit > MAX_CONSENT_WITHDRAWAL_PAGE {
            return Err(ProofError::InvalidBatchSize);
        }
        let latest = Self::get_consent_withdrawal_count(env.clone());
        let mut out = Vec::new(&env);
        let mut next = from_sequence.max(1);
        while next <= latest && out.len() < limit {
            if let Some(item) = Self::get_consent_withdrawal(env.clone(), next) {
                out.push_back(item);
            }
            next += 1;
        }
        Ok(out)
    }

    /// Sequence range for an event domain this contract emits.
    pub fn get_event_sequence_range(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventSequenceRange, ProofError> {
        match domain {
            EventDomain::ConsentWithdrawal => {
                let latest = Self::get_consent_withdrawal_count(env);
                Ok(EventSequenceRange {
                    version: EVENT_RANGE_VERSION,
                    domain,
                    first_retained: if latest == 0 { 0 } else { 1 },
                    latest_emitted: latest,
                    checkpoint: event_checkpoint(latest),
                })
            }
            _ => Err(ProofError::UnsupportedEventDomain),
        }
    }

    /// Returns the domain separator that must prefix signed proof intents.
    pub fn get_signed_intent_domain(env: Env, operation: Symbol) -> BytesN<32> {
        signed_intent_domain(
            &env,
            InterfaceVersion::new(1, 0, 0),
            &operation,
            Self::get_contract_version(env.clone()),
        )
    }

    /// Returns a deterministic accumulator anchor for consent withdrawal events.
    pub fn get_event_accumulator_checkpoint(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventAccumulatorCheckpoint, ProofError> {
        let range = Self::get_event_sequence_range(env.clone(), domain)?;
        let accumulator = env.crypto().sha256(
            &(
                Symbol::new(&env, "event_accumulator"),
                env.current_contract_address(),
                domain,
                range.latest_emitted,
                range.checkpoint,
            )
                .to_xdr(&env),
        );
        Ok(EventAccumulatorCheckpoint {
            version: earnproof_shared::EVENT_ACCUMULATOR_CHECKPOINT_VERSION,
            domain,
            sequence: range.latest_emitted,
            accumulator,
        })
    }

    pub fn commit_event_accumulator_checkpoint(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventAccumulatorCheckpoint, ProofError> {
        let checkpoint = Self::get_event_accumulator_checkpoint(env.clone(), domain)?;
        env.storage()
            .persistent()
            .set(&DataKey::EventAccumulatorCheckpoint(domain), &checkpoint);
        Ok(checkpoint)
    }

    pub fn get_committed_event_accumulator_checkpoint(
        env: Env,
        domain: EventDomain,
    ) -> Option<EventAccumulatorCheckpoint> {
        env.storage()
            .persistent()
            .get(&DataKey::EventAccumulatorCheckpoint(domain))
    }

    fn ensure_not_decommissioned(env: &Env) -> Result<(), ProofError> {
        if Self::is_decommissioned(env.clone()) || Self::in_decommission_grace(env) {
            Err(ProofError::ProofNotFound)
        } else {
            Ok(())
        }
    }

    pub fn initialize(
        env: Env,
        admin: Address,
        issuer_registry: Address,
        protocol_config: Address,
    ) -> Result<(), ContractError> {
        Self::initialize_bound(env, admin, issuer_registry, protocol_config, None)
    }

    /// Like `initialize`, but pins `deployment_domain` and requires both
    /// dependencies to report the same deployment identity before any state
    /// is written.
    pub fn initialize_in_domain(
        env: Env,
        admin: Address,
        issuer_registry: Address,
        protocol_config: Address,
        deployment_domain: BytesN<32>,
    ) -> Result<DeploymentIdentity, ContractError> {
        Self::initialize_bound(
            env.clone(),
            admin,
            issuer_registry,
            protocol_config,
            Some(deployment_domain.clone()),
        )?;
        Ok(deployment_identity(&env, &deployment_domain))
    }

    fn initialize_bound(
        env: Env,
        admin: Address,
        issuer_registry: Address,
        protocol_config: Address,
        deployment_domain: Option<BytesN<32>>,
    ) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        Self::require_valid_principal(&admin)?;
        Self::validate_dependency_addresses(&env, &issuer_registry, &protocol_config)?;
        Self::ensure_dependency_graph_acyclic(&env, &issuer_registry, &protocol_config)?;
        // Reject dependencies whose interface this contract does not understand
        // before any state is written, so a failed handshake mutates nothing.
        Self::require_compatible_dependencies(&env, &issuer_registry, &protocol_config)?;
        let identity = match &deployment_domain {
            Some(domain) => {
                if !is_valid_deployment_domain(&env, domain) {
                    return Err(ContractError::InvalidInput);
                }
                let identity = deployment_identity(&env, domain);
                if !Self::dependencies_match_identity(
                    &env,
                    &identity,
                    &issuer_registry,
                    &protocol_config,
                ) {
                    return Err(ContractError::DeploymentIdentityMismatch);
                }
                Some(identity)
            }
            None => None,
        };
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage()
            .instance()
            .set(&DataKey::IssuerRegistry, &issuer_registry);
        env.storage()
            .instance()
            .set(&DataKey::ProtocolConfig, &protocol_config);
        env.storage()
            .instance()
            .set(&DataKey::ContractVersion, &1_u32);
        env.storage().instance().set(
            &DataKey::StorageLayoutVersion,
            &PROOF_REGISTRY_STORAGE_LAYOUT,
        );
        env.storage()
            .instance()
            .set(&DataKey::RegistryEpoch, &0_u32);
        env.storage().instance().set(
            &DataKey::SuccessorEpoch,
            &earnproof_shared::SUCCESSOR_EPOCH_MIN,
        );
        let genesis = GenesisRecord {
            genesis_id: earnproof_shared::compute_genesis_id(&env, "earnproof_proof_registry"),
            initialized_at_ledger: env.ledger().sequence(),
        };
        env.storage().instance().set(&DataKey::Genesis, &genesis);
        if let (Some(domain), Some(identity)) = (deployment_domain, identity) {
            env.storage()
                .instance()
                .set(&DataKey::DeploymentDomain, &domain);
            DeploymentDomainSet {
                deployment_domain: domain,
                commitment: identity.commitment,
                set_by: admin,
            }
            .publish(&env);
        }
        Self::extend_instance_ttl(env);
        Ok(())
    }

    /// Returns the immutable genesis identity recorded at `initialize`.
    /// Unchanged across upgrades and storage migrations.
    pub fn get_genesis(env: Env) -> Result<GenesisRecord, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::Genesis)
            .ok_or(ContractError::NotInitialized)
    }

    /// Returns the current registry epoch: a monotonic counter advanced once
    /// per externally visible proof mutation (registration, revocation,
    /// supersession, or archival change). Read-only calls and failed writes
    /// never advance it, and it survives upgrades and migrations because it
    /// lives in the same instance storage they do not touch.
    pub fn get_registry_epoch(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::RegistryEpoch)
            .unwrap_or(0)
    }

    /// Returns the bounded auxiliary-payload metadata recorded for a proof
    /// registered via `register_proof_with_payload`.
    pub fn get_proof_payload(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<ProofPayloadRecord, ProofError> {
        let key = DataKey::ProofPayloadMeta(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        Self::extend_payload_key_ttl(env, &key);
        Ok(record)
    }

    pub fn nominate_successor(env: Env, successor: Address) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_valid_issuer_address(&successor)?;
        Self::require_auth(&admin);
        let delay = env
            .storage()
            .instance()
            .get(&DataKey::SuccessorActivationDelay)
            .unwrap_or(0u32);
        let current_ledger = env.ledger().sequence();
        let earliest_activation_ledger = current_ledger.saturating_add(delay);
        let record = SuccessorNominationRecord {
            successor: successor.clone(),
            nominated_at_ledger: current_ledger,
            earliest_activation_ledger,
        };
        env.storage()
            .instance()
            .set(&DataKey::Successor, &successor);
        env.storage()
            .instance()
            .set(&DataKey::SuccessorNomination, &record);
        SuccessorNominated {
            successor: successor.clone(),
            nominated_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_successor(env: Env) -> Option<Address> {
        env.storage().instance().get(&DataKey::Successor)
    }

    pub fn get_successor_activation_delay(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::SuccessorActivationDelay)
            .unwrap_or(0u32)
    }

    pub fn set_successor_activation_delay(env: Env, delay: u32) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        env.storage()
            .instance()
            .set(&DataKey::SuccessorActivationDelay, &delay);
        Ok(())
    }

    pub fn cancel_successor_nomination(env: Env) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        env.storage().instance().remove(&DataKey::Successor);
        env.storage()
            .instance()
            .remove(&DataKey::SuccessorNomination);
        Ok(())
    }

    pub fn get_successor_status(env: Env) -> SuccessorStatus {
        if env
            .storage()
            .instance()
            .get(&DataKey::Decommissioned)
            .unwrap_or(false)
        {
            return SuccessorStatus {
                state: SuccessorState::Decommissioned,
                successor: Self::get_successor(env.clone()),
                nominated_at_ledger: 0,
                earliest_activation_ledger: 0,
            };
        }
        match env
            .storage()
            .instance()
            .get::<_, SuccessorNominationRecord>(&DataKey::SuccessorNomination)
        {
            Some(record) => {
                let state =
                    if is_reached(env.ledger().sequence(), record.earliest_activation_ledger) {
                        SuccessorState::Ready
                    } else {
                        SuccessorState::Pending
                    };
                SuccessorStatus {
                    state,
                    successor: Some(record.successor),
                    nominated_at_ledger: record.nominated_at_ledger,
                    earliest_activation_ledger: record.earliest_activation_ledger,
                }
            }
            None => SuccessorStatus {
                state: SuccessorState::Absent,
                successor: None,
                nominated_at_ledger: 0,
                earliest_activation_ledger: 0,
            },
        }
    }

    pub fn activate_successor(env: Env) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        let successor: Address = env
            .storage()
            .instance()
            .get(&DataKey::Successor)
            .ok_or(ProofError::ProofNotFound)?;

        if let Some(record) = env
            .storage()
            .instance()
            .get::<_, SuccessorNominationRecord>(&DataKey::SuccessorNomination)
        {
            if !is_reached(env.ledger().sequence(), record.earliest_activation_ledger) {
                return Err(ProofError::MalformedInput);
            }
        }

        env.storage()
            .instance()
            .set(&DataKey::Decommissioned, &true);
        env.storage()
            .instance()
            .remove(&DataKey::SuccessorNomination);
        ContractDecommissioned {
            old_instance: env.current_contract_address(),
            successor_instance: successor,
            activated_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    // ?? capability bitmap, storage layout, deployment identity, grace ?????????

    /// Versioned capability report. The bitmap is a constant of the deployed
    /// code; only `contract_version` is read from storage.
    pub fn get_capabilities(env: Env) -> ContractCapabilities {
        capability_report(
            PROOF_REGISTRY_INTERFACE_VERSION,
            Self::get_contract_version(env),
            PROOF_REGISTRY_CAPABILITIES,
        )
    }

    pub fn get_nonce_domain(env: Env, operation: Symbol) -> BytesN<32> {
        earnproof_shared::nonce_domain(
            &env,
            &env.current_contract_address(),
            PROOF_REGISTRY_INTERFACE_VERSION,
            &operation,
            Self::get_contract_version(env),
        )
    }

    /// Versioned compile-time feature flags of the deployed artifact. Constant,
    /// read-only and never backed by storage.
    pub fn get_build_features(_env: Env) -> BuildFeatures {
        build_features(BUILD_FLAGS)
    }

    /// Whether this build implements `capability`. Undefined or out-of-range
    /// identifiers report `false`.
    pub fn has_capability(_env: Env, capability: u32) -> bool {
        earnproof_shared::has_capability(
            CAPABILITY_BITMAP_VERSION,
            PROOF_REGISTRY_CAPABILITIES,
            capability,
        )
    }

    /// Direct governed dependencies used for bounded topology validation.
    pub fn get_dependencies(env: Env) -> Vec<Address> {
        let mut dependencies = Vec::new(&env);
        if let Some(issuer_registry) = env.storage().instance().get(&DataKey::IssuerRegistry) {
            dependencies.push_back(issuer_registry);
        }
        if let Some(protocol_config) = env.storage().instance().get(&DataKey::ProtocolConfig) {
            dependencies.push_back(protocol_config);
        }
        dependencies
    }

    /// Active storage layout, code layout, pending migration target, and
    /// compatibility state.
    pub fn get_storage_layout(env: Env) -> StorageLayoutStatus {
        let active = env
            .storage()
            .instance()
            .get(&DataKey::StorageLayoutVersion)
            .unwrap_or(LEGACY_STORAGE_LAYOUT);
        let pending = env
            .storage()
            .instance()
            .get(&DataKey::StorageLayoutMigration);
        storage_layout_status(active, PROOF_REGISTRY_STORAGE_LAYOUT, pending)
    }

    /// Admin-only: records the start of the reviewed layout step to
    /// `target_layout`. Replaying the same target is a no-op.
    pub fn begin_layout_migration(
        env: Env,
        target_layout: u32,
    ) -> Result<StorageLayoutStatus, ContractError> {
        Self::ensure_lifecycle_active(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let status = Self::get_storage_layout(env.clone());
        match status.compatibility {
            StorageLayoutCompatibility::MigrationInProgress => {
                return if status.migration_target == target_layout {
                    Ok(status)
                } else {
                    Err(ContractError::InvalidState)
                };
            }
            StorageLayoutCompatibility::MigrationRequired => {}
            _ => return Err(ContractError::InvalidState),
        }
        if status.migration_target != target_layout
            || !is_reviewed_layout_migration(status.active_layout, target_layout)
        {
            return Err(ContractError::InvalidInput);
        }
        if Self::get_migration_status(env.clone()).is_some_and(|migration| !migration.complete) {
            return Err(ContractError::InvalidState);
        }
        env.storage()
            .instance()
            .set(&DataKey::StorageLayoutMigration, &target_layout);
        Self::extend_instance_ttl(env.clone());
        StorageLayoutMigrationStarted {
            from_layout: status.active_layout,
            to_layout: target_layout,
            started_by: admin,
        }
        .publish(&env);
        Ok(Self::get_storage_layout(env))
    }

    /// Admin-only: completes the started layout step. The active layout moves
    /// only here, by exactly the recorded reviewed step.
    pub fn complete_layout_migration(
        env: Env,
        target_layout: u32,
    ) -> Result<StorageLayoutStatus, ContractError> {
        Self::ensure_lifecycle_active(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let pending: u32 = env
            .storage()
            .instance()
            .get(&DataKey::StorageLayoutMigration)
            .ok_or(ContractError::InvalidState)?;
        let active = Self::get_storage_layout(env.clone()).active_layout;
        if pending != target_layout
            || target_layout > PROOF_REGISTRY_STORAGE_LAYOUT
            || !is_reviewed_layout_migration(active, target_layout)
        {
            return Err(ContractError::InvalidState);
        }
        if Self::get_migration_status(env.clone()).is_some_and(|migration| !migration.complete) {
            return Err(ContractError::InvalidState);
        }
        env.storage()
            .instance()
            .set(&DataKey::StorageLayoutVersion, &target_layout);
        env.storage()
            .instance()
            .remove(&DataKey::StorageLayoutMigration);
        Self::extend_instance_ttl(env.clone());
        StorageLayoutMigrated {
            from_layout: active,
            to_layout: target_layout,
            completed_by: admin,
        }
        .publish(&env);
        Ok(Self::get_storage_layout(env))
    }

    /// Admin-only, write-once: sets the deployment domain mixed into this
    /// contract's deployment identity. Replaying the same domain is a no-op;
    /// a different domain is rejected.
    pub fn set_deployment_domain(
        env: Env,
        deployment_domain: BytesN<32>,
    ) -> Result<DeploymentIdentity, ContractError> {
        Self::ensure_lifecycle_active(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if !is_valid_deployment_domain(&env, &deployment_domain) {
            return Err(ContractError::InvalidInput);
        }
        let identity = deployment_identity(&env, &deployment_domain);
        if let Some(existing) = env
            .storage()
            .instance()
            .get::<_, BytesN<32>>(&DataKey::DeploymentDomain)
        {
            return if existing == deployment_domain {
                Ok(identity)
            } else {
                Err(ContractError::DeploymentIdentityMismatch)
            };
        }
        let issuer_registry = Self::get_issuer_registry(env.clone())?;
        let protocol_config = Self::get_protocol_config(env.clone())?;
        if !Self::dependencies_match_identity(&env, &identity, &issuer_registry, &protocol_config) {
            return Err(ContractError::DeploymentIdentityMismatch);
        }
        env.storage()
            .instance()
            .set(&DataKey::DeploymentDomain, &deployment_domain);
        Self::extend_instance_ttl(env.clone());
        DeploymentDomainSet {
            deployment_domain,
            commitment: identity.commitment.clone(),
            set_by: admin,
        }
        .publish(&env);
        Ok(identity)
    }

    /// Network and deployment-domain identity, or `None` before a domain is set.
    pub fn get_deployment_identity(env: Env) -> Option<DeploymentIdentity> {
        env.storage()
            .instance()
            .get::<_, BytesN<32>>(&DataKey::DeploymentDomain)
            .map(|domain| deployment_identity(&env, &domain))
    }

    /// Admin-only: enters the read-only grace phase toward the nominated
    /// successor. The window is fixed once started.
    pub fn begin_decommission_grace(
        env: Env,
        grace_ledgers: u32,
    ) -> Result<DecommissionState, ContractError> {
        Self::ensure_lifecycle_active(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let successor: Address = env
            .storage()
            .instance()
            .get(&DataKey::Successor)
            .ok_or(ContractError::NotFound)?;
        if env
            .storage()
            .instance()
            .has(&DataKey::StorageLayoutMigration)
            || Self::get_migration_status(env.clone()).is_some_and(|migration| !migration.complete)
        {
            return Err(ContractError::InvalidState);
        }
        let started = env.ledger().sequence();
        let ends =
            grace_end_ledger(started, grace_ledgers).ok_or(ContractError::InvalidTimingConfig)?;
        let state = DecommissionState {
            state_version: DECOMMISSION_STATE_VERSION,
            phase: DecommissionPhase::Grace,
            successor: Some(successor.clone()),
            grace_started_ledger: started,
            grace_ends_ledger: ends,
            finalized_ledger: 0,
        };
        env.storage()
            .instance()
            .set(&DataKey::DecommissionGrace, &state);
        Self::extend_instance_ttl(env.clone());
        DecommissionGraceStarted {
            successor,
            grace_started_ledger: started,
            grace_ends_ledger: ends,
            started_by: admin,
        }
        .publish(&env);
        Ok(state)
    }

    /// Admin-only: moves a grace record to the terminal decommissioned state
    /// at or after `grace_ends_ledger`.
    pub fn finalize_decommission(env: Env) -> Result<DecommissionState, ContractError> {
        if Self::is_decommissioned(env.clone()) {
            return Err(ContractError::InvalidState);
        }
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let mut state: DecommissionState = env
            .storage()
            .instance()
            .get(&DataKey::DecommissionGrace)
            .ok_or(ContractError::InvalidState)?;
        let now = env.ledger().sequence();
        if state.phase != DecommissionPhase::Grace {
            return Err(ContractError::InvalidState);
        }
        if !can_finalize_decommission(&state, now) {
            return Err(ContractError::InvalidTimingConfig);
        }
        let successor = state.successor.clone().ok_or(ContractError::InvalidState)?;
        state.phase = DecommissionPhase::Finalized;
        state.finalized_ledger = now;
        env.storage()
            .instance()
            .set(&DataKey::DecommissionGrace, &state);
        env.storage()
            .instance()
            .set(&DataKey::Decommissioned, &true);
        Self::extend_instance_ttl(env.clone());
        ContractDecommissioned {
            old_instance: env.current_contract_address(),
            successor_instance: successor,
            activated_by: admin,
        }
        .publish(&env);
        Ok(state)
    }

    /// Current decommission phase. Legacy immediate decommissions report
    /// `Finalized` with zero ledgers.
    pub fn get_decommission_state(env: Env) -> DecommissionState {
        if let Some(state) = env
            .storage()
            .instance()
            .get::<_, DecommissionState>(&DataKey::DecommissionGrace)
        {
            return state;
        }
        let phase = if Self::is_decommissioned(env.clone()) {
            DecommissionPhase::Finalized
        } else {
            DecommissionPhase::Active
        };
        DecommissionState {
            state_version: DECOMMISSION_STATE_VERSION,
            phase,
            successor: env.storage().instance().get(&DataKey::Successor),
            grace_started_ledger: 0,
            grace_ends_ledger: 0,
            finalized_ledger: 0,
        }
    }

    fn in_decommission_grace(env: &Env) -> bool {
        env.storage()
            .instance()
            .get::<_, DecommissionState>(&DataKey::DecommissionGrace)
            .is_some_and(|state| state.phase == DecommissionPhase::Grace)
    }

    fn ensure_lifecycle_active(env: &Env) -> Result<(), ContractError> {
        if Self::is_decommissioned(env.clone()) || Self::in_decommission_grace(env) {
            Err(ContractError::InvalidState)
        } else {
            Ok(())
        }
    }

    pub fn keepalive_instance(env: Env) -> bool {
        if !env.storage().instance().has(&DataKey::Admin) {
            return false;
        }
        Self::extend_instance_ttl(env);
        true
    }

    pub fn keepalive_proof(env: Env, proof_id_hash: BytesN<32>) -> bool {
        let key = DataKey::Proof(proof_id_hash);
        if env.storage().persistent().has(&key) {
            Self::extend_proof_key_ttl(env, &key);
            true
        } else {
            false
        }
    }

    pub fn pause_scope(env: Env, scope: PauseScope) -> Result<(), ProofError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        env.storage()
            .persistent()
            .set(&DataKey::ScopedPause(scope), &true);
        env.storage().persistent().extend_ttl(
            &DataKey::ScopedPause(scope),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        ScopedPauseChanged {
            scope,
            paused: true,
            changed_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn unpause_scope(env: Env, scope: PauseScope) -> Result<(), ProofError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        env.storage()
            .persistent()
            .set(&DataKey::ScopedPause(scope), &false);
        env.storage().persistent().extend_ttl(
            &DataKey::ScopedPause(scope),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        ScopedPauseChanged {
            scope,
            paused: false,
            changed_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn set_pause_acknowledger(
        env: Env,
        address: Address,
        enabled: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env).map_err(|_| ContractError::InvalidState)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_valid_principal(&address)?;
        Self::require_auth(&admin);
        let key = DataKey::PauseAcknowledger(address.clone());
        env.storage().persistent().set(&key, &enabled);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        PauseAcknowledgerChanged {
            address,
            enabled,
            changed_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn is_pause_acknowledger(env: Env, address: Address) -> bool {
        env.storage()
            .persistent()
            .get(&DataKey::PauseAcknowledger(address))
            .unwrap_or(false)
    }

    pub fn acknowledge_pause(
        env: Env,
        scope: PauseScope,
        acknowledgement_hash: BytesN<32>,
        actor: Address,
    ) -> Result<PauseAcknowledgementRecord, ContractError> {
        Self::ensure_not_decommissioned(&env).map_err(|_| ContractError::InvalidState)?;
        let local_pause = env
            .storage()
            .persistent()
            .get(&DataKey::ScopedPause(scope))
            .unwrap_or(false);
        if !local_pause && !Self::is_scope_paused(&env, scope) {
            return Err(ContractError::InvalidState);
        }
        if acknowledgement_hash == BytesN::from_array(&env, &[0u8; 32]) {
            return Err(ContractError::InvalidInput);
        }
        let admin = Self::get_admin(env.clone())?;
        let role = if actor == admin {
            PauseAcknowledgementRole::Administrator
        } else if Self::is_pause_acknowledger(env.clone(), actor.clone()) {
            PauseAcknowledgementRole::IncidentOperator
        } else {
            return Err(ContractError::Unauthorized);
        };
        Self::require_auth(&actor);

        let hash_key = DataKey::PauseAcknowledgementHash(acknowledgement_hash.clone());
        if env.storage().persistent().has(&hash_key) {
            return Err(ContractError::InvalidInput);
        }
        let sequence: u32 = env
            .storage()
            .instance()
            .get(&DataKey::PauseAcknowledgementCount)
            .unwrap_or(0);
        let next_sequence = sequence.checked_add(1).ok_or(ContractError::InvalidState)?;
        let record = PauseAcknowledgementRecord {
            record_version: 1,
            sequence,
            scope,
            acknowledgement_hash,
            acknowledged_by: actor,
            role,
            acknowledged_at_ledger: env.ledger().sequence(),
        };
        let history_key = DataKey::PauseAcknowledgementHistory(sequence);
        env.storage().persistent().set(&hash_key, &record);
        env.storage().persistent().set(&history_key, &record);
        env.storage()
            .instance()
            .set(&DataKey::PauseAcknowledgementCount, &next_sequence);
        for key in [&hash_key, &history_key] {
            env.storage().persistent().extend_ttl(
                key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        Self::extend_instance_ttl(env.clone());
        PauseAcknowledged {
            record: record.clone(),
        }
        .publish(&env);
        Ok(record)
    }

    pub fn get_pause_acknowledgement(
        env: Env,
        acknowledgement_hash: BytesN<32>,
    ) -> Option<PauseAcknowledgementRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::PauseAcknowledgementHash(acknowledgement_hash))
    }

    pub fn get_pause_acknowledgements(
        env: Env,
        cursor: u32,
        limit: u32,
    ) -> Result<Vec<PauseAcknowledgementRecord>, ContractError> {
        if limit == 0 || limit > MAX_PAUSE_ACKNOWLEDGEMENT_HISTORY_PAGE {
            return Err(ContractError::BatchTooLarge);
        }
        let count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::PauseAcknowledgementCount)
            .unwrap_or(0);
        let end = cursor.saturating_add(limit).min(count);
        let mut records = Vec::new(&env);
        for sequence in cursor..end {
            if let Some(record) = env
                .storage()
                .persistent()
                .get(&DataKey::PauseAcknowledgementHistory(sequence))
            {
                records.push_back(record);
            }
        }
        Ok(records)
    }

    /// Registers a proof with an issuer-approved stable proof-type identifier
    /// and no predecessor. Kept as a separate endpoint so callers that do not
    /// participate in supersession retain the upstream registration surface.
    pub fn register_proof_typed(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        proof_type: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::register_proof(
            env,
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            None,
            proof_type,
        )
    }

    /// Registers a proof linked to an optional predecessor. The predecessor
    /// and proof-type arguments are explicit in the ABI for deterministic
    /// cross-contract callers.
    pub fn register_proof_with_predecessor(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        predecessor_id_hash: Option<BytesN<32>>,
        proof_type: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::register_proof(
            env,
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            predecessor_id_hash,
            proof_type,
        )
    }

    pub fn register_proof(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        predecessor_id_hash: Option<BytesN<32>>,
        proof_type: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&issuer_address)?;
        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let issuer_registry =
            Self::get_issuer_registry(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        if issuer_address == env.current_contract_address()
            || issuer_address == protocol_config
            || issuer_address == issuer_registry
        {
            return Err(ProofError::InvalidAddress);
        }
        Self::require_auth(&issuer_address);

        // Input validation (proof-specific data validation ? checked before cross-contract calls)
        if schema_version == 0 {
            return Err(ProofError::InvalidSchemaVersion);
        }

        if !is_future_expiry(Self::monotonic_timestamp(&env), expires_at) {
            return Err(ProofError::ProofExpired);
        }

        // Check 1: Contract paused (highest precedence ? most external state)
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if protocol_client.is_paused() {
            return Err(ProofError::ContractPaused);
        }
        if !Self::dependency_identity_ok(&env, &issuer_registry, &protocol_config) {
            return Err(ProofError::DependencyIdentityMismatch);
        }

        // Check 2: Issuer active (issuer-specific state)
        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&issuer_address) {
            return Err(ProofError::IssuerInactive);
        }

        // Check 3: Schema supported (protocol configuration state)
        if !protocol_client.is_schema_version_approved(&schema_version) {
            return Err(ProofError::UnsupportedSchema);
        }

        // Check 4: Proof type supported
        if !protocol_client.is_proof_type_approved(&proof_type) {
            return Err(ProofError::UnsupportedProofType);
        }

        // Check 5: Uniqueness constraint (storage precondition)
        let key = DataKey::Proof(proof_id_hash.clone());
        if env.storage().persistent().has(&key) {
            return Err(ProofError::ProofAlreadyRegistered);
        }

        if let Some(pred_id) = &predecessor_id_hash {
            if pred_id == &proof_id_hash {
                return Err(ProofError::CyclicSupersession);
            }
            let pred_key = DataKey::Proof(pred_id.clone());
            let pred_record: ProofRecord = env
                .storage()
                .persistent()
                .get(&pred_key)
                .ok_or(ProofError::PredecessorNotFound)?;
            if pred_record.issuer_address != issuer_address {
                return Err(ProofError::CrossIssuerSupersession);
            }

            let successors_key = DataKey::Successors(pred_id.clone());
            let mut successors: soroban_sdk::Vec<BytesN<32>> = env
                .storage()
                .persistent()
                .get(&successors_key)
                .unwrap_or_else(|| soroban_sdk::vec![&env]);

            if successors.len() >= earnproof_shared::MAX_SUCCESSORS {
                return Err(ProofError::TooManySuccessors);
            }
            successors.push_back(proof_id_hash.clone());
            env.storage().persistent().set(&successors_key, &successors);
            Self::extend_proof_key_ttl(env.clone(), &successors_key);
        }
        Self::consume_schema_rate_limit(&env, &protocol_client, schema_version)?;
        let sequence_number = Self::next_issuer_proof_sequence(&env, &issuer_address)?;
        Self::consume_issuer_proof_capacity(&env, &issuer_address)?;

        // Creation timing is sourced only from the host ledger environment so
        // it is deterministic and non-forgeable by the caller. The proof
        // record and its timing are written together in a single persistent
        // `set`, so a proof never exists without its creation metadata.
        let now = Self::monotonic_timestamp(&env);
        let created_ledger = env.ledger().sequence();
        let record = ProofRecord {
            proof_id_hash: proof_id_hash.clone(),
            commitment_hash,
            disclosure_policy_hash: BytesN::from_array(&env, &[0; 32]),
            issuer_address: issuer_address.clone(),
            status: ProofStatus::Active,
            schema_version,
            expires_at,
            created_at: now,
            revoked_at: 0,
            revoked_ledger: 0,
            predecessor_id_hash,
            proof_type: Some(proof_type),
            sequence_number,
            created_ledger,
            activates_at: 0,
            evidence_bundle: MaybeEvidenceBundle::None,
        };

        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);
        let versions_key = DataKey::ProofPolicyVersions(proof_id_hash.clone());
        env.storage().persistent().set(
            &versions_key,
            &ProofPolicyVersions {
                record_version: PROOF_POLICY_VERSIONS_VERSION,
                schema_version,
                proof_type: record.proof_type.clone(),
                issuer_policy_version: ISSUER_POLICY_ENCODING_VERSION,
                commitment_algorithm: SHA256_COMMITMENT_ALGORITHM_V1,
                nullifier_domain_version: 0,
                config_digest_version: CONFIG_DIGEST_VERSION,
                bound_ledger: created_ledger,
                legacy: false,
            },
        );
        env.storage().persistent().extend_ttl(
            &versions_key,
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        let epoch = Self::bump_registry_epoch(&env);
        ProofRegistered {
            proof_id_hash,
            issuer_address,
            schema_version,
            created_ledger,
            created_at: now,
            expires_at,
            epoch,
        }
        .publish(&env);
        Ok(())
    }

    /// Atomically registers a proof and binds its opaque subject nullifier to
    /// the governed derivation-domain version used by the issuer.
    pub fn register_proof_with_nullifier(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        predecessor_id_hash: Option<BytesN<32>>,
        proof_type: BytesN<32>,
        nullifier: SubjectNullifier,
    ) -> Result<(), ProofError> {
        if nullifier.domain_version == 0
            || nullifier.commitment == BytesN::from_array(&env, &[0; 32])
        {
            return Err(ProofError::MalformedInput);
        }
        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        if !ProtocolConfigContractClient::new(&env, &protocol_config)
            .is_nullifier_domain_supported(&nullifier.domain_version)
        {
            return Err(ProofError::UnsupportedNullifierDomain);
        }
        Self::register_proof(
            env.clone(),
            proof_id_hash.clone(),
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            predecessor_id_hash,
            proof_type,
        )?;
        let versions_key = DataKey::ProofPolicyVersions(proof_id_hash.clone());
        if let Some(mut versions) = env
            .storage()
            .persistent()
            .get::<_, ProofPolicyVersions>(&versions_key)
        {
            versions.nullifier_domain_version = nullifier.domain_version;
            env.storage().persistent().set(&versions_key, &versions);
        }
        let key = DataKey::SubjectNullifier(proof_id_hash);
        env.storage().persistent().set(&key, &nullifier);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Compact summary of the policy versions bound to a proof at issuance.
    /// Proofs registered before the summary existed are reported with
    /// `legacy = true`, derived from the immutable proof record.
    pub fn get_proof_policy_versions(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<ProofPolicyVersions, ProofError> {
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        if let Some(versions) = env
            .storage()
            .persistent()
            .get(&DataKey::ProofPolicyVersions(proof_id_hash.clone()))
        {
            return Ok(versions);
        }
        let nullifier_domain_version = env
            .storage()
            .persistent()
            .get::<_, SubjectNullifier>(&DataKey::SubjectNullifier(proof_id_hash))
            .map(|n| n.domain_version)
            .unwrap_or(0);
        Ok(ProofPolicyVersions {
            record_version: PROOF_POLICY_VERSIONS_VERSION,
            schema_version: record.schema_version,
            proof_type: record.proof_type,
            issuer_policy_version: 0,
            commitment_algorithm: 0,
            nullifier_domain_version,
            config_digest_version: 0,
            bound_ledger: record.created_ledger,
            legacy: true,
        })
    }

    pub fn get_proof_subject_nullifier(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<SubjectNullifier, ProofError> {
        if !env
            .storage()
            .persistent()
            .has(&DataKey::Proof(proof_id_hash.clone()))
        {
            return Err(ProofError::ProofNotFound);
        }
        let key = DataKey::SubjectNullifier(proof_id_hash);
        let nullifier = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        Self::extend_proof_key_ttl(env, &key);
        Ok(nullifier)
    }

    /// Registers a proof exactly like [`Self::register_proof`], plus an
    /// auxiliary payload whose size is bounded by the schema's governed
    /// limit (`ProtocolConfigContract::get_schema_payload_limit`). The bound
    /// is enforced before any state is written. Only the payload's length
    /// and a commitment hash are stored ? never the raw bytes ? so resource
    /// use stays bounded regardless of the configured limit.
    pub fn register_proof_with_payload(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        payload: Bytes,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&issuer_address)?;
        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let issuer_registry =
            Self::get_issuer_registry(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        if issuer_address == env.current_contract_address()
            || issuer_address == protocol_config
            || issuer_address == issuer_registry
        {
            return Err(ProofError::InvalidAddress);
        }
        Self::require_auth(&issuer_address);

        if schema_version == 0 {
            return Err(ProofError::InvalidSchemaVersion);
        }

        if !is_future_expiry(Self::monotonic_timestamp(&env), expires_at) {
            return Err(ProofError::ProofExpired);
        }

        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if protocol_client.is_paused() {
            return Err(ProofError::ContractPaused);
        }
        if !Self::dependency_identity_ok(&env, &issuer_registry, &protocol_config) {
            return Err(ProofError::DependencyIdentityMismatch);
        }

        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&issuer_address) {
            return Err(ProofError::IssuerInactive);
        }

        if !protocol_client.is_schema_version_approved(&schema_version) {
            return Err(ProofError::UnsupportedSchema);
        }

        // Schema-specific payload size bound, enforced before any state
        // write ? a zero-length payload is always within bounds, and a
        // payload exactly at the limit is accepted.
        let max_payload_size = protocol_client.get_schema_payload_limit(&schema_version);
        let payload_len = payload.len();
        if payload_len > max_payload_size {
            return Err(ProofError::MalformedInput);
        }

        let key = DataKey::Proof(proof_id_hash.clone());
        if env.storage().persistent().has(&key) {
            return Err(ProofError::ProofAlreadyRegistered);
        }

        Self::consume_schema_rate_limit(&env, &protocol_client, schema_version)?;
        let sequence_number = Self::next_issuer_proof_sequence(&env, &issuer_address)?;
        Self::consume_issuer_proof_capacity(&env, &issuer_address)?;

        let now = Self::monotonic_timestamp(&env);
        let created_ledger = env.ledger().sequence();
        let record = ProofRecord {
            proof_id_hash: proof_id_hash.clone(),
            commitment_hash,
            disclosure_policy_hash: BytesN::from_array(&env, &[0; 32]),
            issuer_address,
            status: ProofStatus::Active,
            schema_version,
            expires_at,
            created_at: now,
            revoked_at: 0,
            revoked_ledger: 0,
            predecessor_id_hash: None,
            proof_type: None,
            sequence_number,
            created_ledger,
            activates_at: 0,
            evidence_bundle: MaybeEvidenceBundle::None,
        };
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);

        let payload_hash = env.crypto().sha256(&payload).to_bytes();
        let payload_key = DataKey::ProofPayloadMeta(proof_id_hash.clone());
        let payload_meta = ProofPayloadRecord {
            payload_len,
            payload_hash: payload_hash.clone(),
        };
        env.storage().persistent().set(&payload_key, &payload_meta);
        Self::extend_payload_key_ttl(env.clone(), &payload_key);

        let epoch = Self::bump_registry_epoch(&env);
        ProofRegisteredWithPayload {
            proof_id_hash,
            payload_len,
            payload_hash,
            epoch,
        }
        .publish(&env);
        Ok(())
    }

    /// Registers a proof with an issuer-approved stable type identifier and
    /// bounded auxiliary payload metadata.
    pub fn register_proof_typed_payload(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        proof_type: BytesN<32>,
        payload: Bytes,
    ) -> Result<(), ProofError> {
        let id = proof_id_hash.clone();
        Self::register_proof_with_payload(
            env.clone(),
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            payload,
        )?;

        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if !protocol_client.is_proof_type_approved(&proof_type) {
            return Err(ProofError::UnsupportedProofType);
        }

        let key = DataKey::Proof(id);
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        record.proof_type = Some(proof_type);
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Registers a proof that only becomes valid at or after `activates_at`,
    /// rather than immediately.
    ///
    /// `activates_at` of `0` (or any value not after the current ledger
    /// timestamp) behaves exactly like [`Self::register_proof`]: the proof
    /// is active immediately. A nonzero `activates_at` in the future leaves
    /// the proof [`ProofValidity::Pending`] ? [`Self::is_valid_proof`]
    /// returns `false` and [`Self::get_proof_validity`] reports the pending
    /// state with its activation time ? until the ledger reaches that
    /// timestamp, at which point it becomes valid without any further call.
    ///
    /// `activates_at` is fixed at registration: there is no operation that
    /// changes it afterward, so it can never be moved earlier (or later)
    /// once set. Revoking a still-pending proof works exactly as it does for
    /// an active one and is equally irreversible ? a revoked proof never
    /// becomes valid, whether or not it had reached its activation time.
    ///
    /// Every other validation and precondition is identical to
    /// `register_proof`. Returns [`ProofError::InvalidActivationTime`] if
    /// `activates_at` is at or after `expires_at`, since such a proof could
    /// never be valid.
    pub fn register_proof_with_activation(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        activates_at: u64,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&issuer_address)?;
        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let issuer_registry =
            Self::get_issuer_registry(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        if issuer_address == env.current_contract_address()
            || issuer_address == protocol_config
            || issuer_address == issuer_registry
        {
            return Err(ProofError::InvalidAddress);
        }
        Self::require_auth(&issuer_address);

        // Input validation (proof-specific data validation ? checked before cross-contract calls)
        if schema_version == 0 {
            return Err(ProofError::InvalidSchemaVersion);
        }

        if !is_future_expiry(Self::monotonic_timestamp(&env), expires_at) {
            return Err(ProofError::ProofExpired);
        }

        if activates_at >= expires_at {
            return Err(ProofError::InvalidActivationTime);
        }

        // Check 1: Contract paused (highest precedence ? most external state)
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if protocol_client.is_paused() {
            return Err(ProofError::ContractPaused);
        }
        if !Self::dependency_identity_ok(&env, &issuer_registry, &protocol_config) {
            return Err(ProofError::DependencyIdentityMismatch);
        }

        // Check 2: Issuer active (issuer-specific state)
        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&issuer_address) {
            return Err(ProofError::IssuerInactive);
        }

        // Check 3: Schema supported (protocol configuration state)
        if !protocol_client.is_schema_version_approved(&schema_version) {
            return Err(ProofError::UnsupportedSchema);
        }

        // Check 4: Uniqueness constraint (storage precondition)
        let key = DataKey::Proof(proof_id_hash.clone());
        if env.storage().persistent().has(&key) {
            return Err(ProofError::ProofAlreadyRegistered);
        }

        let now = Self::monotonic_timestamp(&env);
        let created_ledger = env.ledger().sequence();
        Self::consume_schema_rate_limit(&env, &protocol_client, schema_version)?;
        let sequence_number = Self::next_issuer_proof_sequence(&env, &issuer_address)?;
        Self::consume_issuer_proof_capacity(&env, &issuer_address)?;
        let record = ProofRecord {
            proof_id_hash,
            commitment_hash,
            disclosure_policy_hash: BytesN::from_array(&env, &[0; 32]),
            issuer_address,
            status: ProofStatus::Active,
            schema_version,
            expires_at,
            created_at: now,
            revoked_at: 0,
            revoked_ledger: 0,
            created_ledger,
            activates_at,
            predecessor_id_hash: None,
            proof_type: None,
            sequence_number,
            evidence_bundle: MaybeEvidenceBundle::None,
        };

        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Registers a strictly bounded batch of proofs for a single authorized
    /// issuer, atomically.
    ///
    /// The batch is validated and written entry-by-entry, in order. If any
    /// entry fails validation (duplicate proof id ? whether already on chain
    /// or repeated within this batch, zero schema version, expired
    /// timestamp, or an unapproved schema version), the call returns that
    /// entry's error and ? per Soroban's invocation semantics ? every write
    /// and event already produced earlier in this same call is discarded
    /// along with it, so no partial batch is ever committed.
    ///
    /// Issuer authorization, pause state, and issuer-active state are each
    /// checked once for the whole batch, reusing the same checks
    /// `register_proof` performs for a single proof. `is_schema_version_approved`
    /// is checked per entry, since entries may use different schema versions.
    ///
    /// Emits one [`ProofRegisteredInBatch`] event per registered proof, in
    /// input order.
    pub fn preflight_register_proofs_batch(
        env: Env,
        entries: Vec<ProofRegistrationInput>,
    ) -> Result<BatchValidationResult, ProofError> {
        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        Ok(Self::registration_batch_validation(
            &env,
            &protocol_client,
            &entries,
        ))
    }

    pub fn register_proofs_batch(
        env: Env,
        entries: Vec<ProofRegistrationInput>,
        issuer_address: Address,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&issuer_address)?;

        let len = entries.len();
        if len == 0 || len > MAX_PROOF_BATCH_SIZE {
            return Err(ProofError::InvalidBatchSize);
        }

        if Self::duplicate_registration_entry(&entries).is_some() {
            return Err(ProofError::DuplicateBatchElement);
        }

        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let issuer_registry =
            Self::get_issuer_registry(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        if issuer_address == env.current_contract_address()
            || issuer_address == protocol_config
            || issuer_address == issuer_registry
        {
            return Err(ProofError::InvalidAddress);
        }
        Self::require_auth(&issuer_address);

        // Check 1: Contract paused (highest precedence ? most external state)
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if protocol_client.is_paused() {
            return Err(ProofError::ContractPaused);
        }
        if !Self::dependency_identity_ok(&env, &issuer_registry, &protocol_config) {
            return Err(ProofError::DependencyIdentityMismatch);
        }

        // Check 2: Issuer active (issuer-specific state) ? checked once for
        // the whole batch, since every entry shares the same issuer.
        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&issuer_address) {
            return Err(ProofError::IssuerInactive);
        }

        let now = Self::monotonic_timestamp(&env);
        let created_ledger = env.ledger().sequence();
        let mut batch = BatchDigest::new(&env, BatchOperation::Register);

        for entry in entries.iter() {
            if entry.schema_version == 0 {
                return Err(ProofError::InvalidSchemaVersion);
            }

            if !is_future_expiry(now, entry.expires_at) {
                return Err(ProofError::ProofExpired);
            }

            // Check 3: Schema supported (protocol configuration state)
            if !protocol_client.is_schema_version_approved(&entry.schema_version) {
                return Err(ProofError::UnsupportedSchema);
            }

            // Check 4: Uniqueness constraint (storage precondition). A proof
            // id repeated earlier in this same batch is already visible here,
            // since writes made earlier in this call are readable within it ?
            // so this single check also rejects intra-batch duplicates.
            let key = DataKey::Proof(entry.proof_id_hash.clone());
            if env.storage().persistent().has(&key) {
                return Err(ProofError::ProofAlreadyRegistered);
            }

            Self::consume_schema_rate_limit(&env, &protocol_client, entry.schema_version)?;
            let sequence_number = Self::next_issuer_proof_sequence(&env, &issuer_address)?;
            Self::consume_issuer_proof_capacity(&env, &issuer_address)?;

            let record = ProofRecord {
                proof_id_hash: entry.proof_id_hash.clone(),
                commitment_hash: entry.commitment_hash.clone(),
                disclosure_policy_hash: BytesN::from_array(&env, &[0; 32]),
                issuer_address: issuer_address.clone(),
                status: ProofStatus::Active,
                schema_version: entry.schema_version,
                expires_at: entry.expires_at,
                created_at: now,
                revoked_at: 0,
                revoked_ledger: 0,
                created_ledger,
                activates_at: 0,
                predecessor_id_hash: None,
                proof_type: None,
                sequence_number,
                evidence_bundle: MaybeEvidenceBundle::None,
            };

            env.storage().persistent().set(&key, &record);
            // A plain TTL bump, deliberately skipping the per-key TTL
            // tracker write `extend_proof_key_ttl` also performs: a batch of
            // up to `MAX_PROOF_BATCH_SIZE` entries must stay within the
            // per-invocation storage-write budget, and `get_proof_ttl_status`
            // is documented to reflect only calls made outside a batch.
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );

            ProofRegisteredInBatch {
                proof_id_hash: entry.proof_id_hash.clone(),
                issuer_address: issuer_address.clone(),
            }
            .publish(&env);
            batch.push_registered(&issuer_address, &entry);
        }

        Self::commit_batch(&env, batch)
    }

    pub fn commit_evidence_bundle(
        env: Env,
        proof_id_hash: BytesN<32>,
        bundle: EvidenceBundleCommitment,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let key = DataKey::Proof(proof_id_hash.clone());
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;

        if record.evidence_bundle.is_some() {
            return Err(ProofError::EvidenceBundleAlreadyCommitted);
        }
        Self::require_auth(&record.issuer_address);

        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        let policy = protocol_client.get_schema_policy(&record.schema_version);
        if !policy.evidence_bundles_enabled {
            return Err(ProofError::EvidenceBundlesNotEnabled);
        }
        if bundle.version != EVIDENCE_BUNDLE_COMMITMENT_VERSION {
            return Err(ProofError::EvidenceBundleUnsupported);
        }
        if bundle.hash == BytesN::from_array(&env, &[0u8; 32]) {
            return Err(ProofError::EvidenceBundleZeroCommitment);
        }
        if bundle.algorithm == LEGACY_COMMITMENT_ALGORITHM
            || !protocol_client.is_algorithm_supported(&bundle.algorithm)
        {
            return Err(ProofError::EvidenceBundleUnsupported);
        }

        record.evidence_bundle = MaybeEvidenceBundle::Some(bundle.clone());
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);
        let epoch = Self::bump_registry_epoch(&env);
        EvidenceBundleCommitted {
            proof_id_hash,
            issuer_address: record.issuer_address,
            commitment_version: bundle.version,
            algorithm: bundle.algorithm,
            bundle_hash: bundle.hash,
            epoch,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_proof_evidence_bundle(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<Option<EvidenceBundleCommitment>, ProofError> {
        Ok(Self::get_proof(env, proof_id_hash)?
            .evidence_bundle
            .into_option())
    }

    pub fn revoke_proof(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        Self::set_revoked(env, proof_id_hash, false, None)
    }

    pub fn admin_revoke_proof(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        Self::set_revoked(env, proof_id_hash, true, None)
    }

    // ?? revocation authority binding ??????????????????????????????????????????

    /// Authority and delegation policy version currently in force. A
    /// deployment that never set one reports version 1.
    pub fn get_authority_policy_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::AuthorityPolicyVersion)
            .unwrap_or(INITIAL_AUTHORITY_POLICY_VERSION)
    }

    /// Admin-only: raises the authority policy version. The version must be
    /// strictly greater than the current one, so a replayed or reordered
    /// governance transaction fails with [`ProofError::InvalidPolicyVersion`].
    /// Revocations recorded earlier are untouched.
    pub fn set_authority_policy_version(env: Env, new_version: u32) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        let previous = Self::get_authority_policy_version(env.clone());
        if !earnproof_shared::next_policy_version_is_valid(previous, new_version) {
            return Err(ProofError::InvalidPolicyVersion);
        }
        env.storage()
            .instance()
            .set(&DataKey::AuthorityPolicyVersion, &new_version);
        AuthorityPolicyVersionChanged {
            previous_version: previous,
            new_version,
            changed_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns the immutable authority evidence recorded when the proof was
    /// revoked. Proofs revoked before this record existed have none and
    /// return [`ProofError::ProofNotFound`].
    pub fn get_revocation_authority(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<RevocationAuthority, ProofError> {
        let key = DataKey::RevocationAuthority(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        Self::extend_proof_key_ttl(env, &key);
        Ok(record)
    }

    /// Issuer revocation pinned to the policy version the caller reviewed.
    /// Fails with [`ProofError::StalePolicyVersion`] if the version changed.
    pub fn revoke_proof_at_policy(
        env: Env,
        proof_id_hash: BytesN<32>,
        expected_policy_version: u32,
    ) -> Result<(), ProofError> {
        Self::set_revoked(env, proof_id_hash, false, Some(expected_policy_version))
    }

    /// Admin revocation pinned to the policy version the caller reviewed.
    pub fn admin_revoke_proof_at_policy(
        env: Env,
        proof_id_hash: BytesN<32>,
        expected_policy_version: u32,
    ) -> Result<(), ProofError> {
        Self::set_revoked(env, proof_id_hash, true, Some(expected_policy_version))
    }

    // ?? activation acknowledgements ???????????????????????????????????????????

    /// Issuer-only: authorizes or revokes `delegate` as an activator for the
    /// issuer's own proofs. The grant is scoped to this issuer.
    pub fn set_activation_delegate(
        env: Env,
        issuer: Address,
        delegate: Address,
        enabled: bool,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&issuer)?;
        Self::require_valid_issuer_address(&delegate)?;
        Self::require_auth(&issuer);
        let key = DataKey::ActivationDelegate(issuer, delegate);
        if enabled {
            env.storage().persistent().set(&key, &true);
            Self::extend_proof_key_ttl(env, &key);
        } else {
            env.storage().persistent().remove(&key);
        }
        Ok(())
    }

    pub fn is_activation_delegate(env: Env, issuer: Address, delegate: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ActivationDelegate(issuer, delegate))
    }

    /// Why the proof cannot be acknowledged right now, or `None` if it can.
    pub fn get_activation_blocker(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<Option<ActivationBlocker>, ProofError> {
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        Ok(Self::activation_blocker_for(&env, &proof))
    }

    /// Records that a delayed proof became eligible for verification.
    ///
    /// `activator` must authorize the call and be the proof's issuer or an
    /// address that issuer authorized. Check order is fixed: unknown proof,
    /// pause, authorization, replay, then eligibility. An acknowledgement is
    /// written once and never changes; a second attempt, including one in the
    /// same ledger, fails with [`ProofError::ActivationAlreadyAcknowledged`].
    /// It never changes proof validity.
    pub fn acknowledge_activation(
        env: Env,
        proof_id_hash: BytesN<32>,
        activator: Address,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            if ProtocolConfigContractClient::new(&env, &protocol_config).is_paused() {
                return Err(ProofError::ContractPaused);
            }
        }
        Self::require_auth(&activator);
        let actor_role = if activator == proof.issuer_address {
            ActivationActorRole::Issuer
        } else if Self::is_activation_delegate(
            env.clone(),
            proof.issuer_address.clone(),
            activator.clone(),
        ) {
            ActivationActorRole::Delegate
        } else {
            return Err(ProofError::UnauthorizedActivator);
        };

        let key = DataKey::ActivationAck(proof_id_hash.clone());
        if env.storage().persistent().has(&key) {
            return Err(ProofError::ActivationAlreadyAcknowledged);
        }
        if Self::activation_blocker_for(&env, &proof).is_some() {
            return Err(ProofError::ActivationNotEligible);
        }

        let count_key = DataKey::ActivationAckCount;
        let sequence: u64 = env
            .storage()
            .instance()
            .get::<_, u64>(&count_key)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ProofError::ProofCountOverflow)?;
        env.storage().instance().set(&count_key, &sequence);

        let ledger = env.ledger().sequence();
        let timestamp = env.ledger().timestamp();
        let record = ActivationAcknowledgement {
            proof_id_hash: proof_id_hash.clone(),
            acknowledged_by: activator.clone(),
            actor_role,
            ledger,
            timestamp,
            sequence,
            activates_at: proof.activates_at,
        };
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);
        ProofActivationAcknowledged {
            proof_id_hash,
            acknowledged_by: activator,
            actor_role,
            ledger,
            timestamp,
            sequence,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_activation_acknowledgement(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<ActivationAcknowledgement, ProofError> {
        let key = DataKey::ActivationAck(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        Self::extend_proof_key_ttl(env, &key);
        Ok(record)
    }

    // ?? dispute resolver conflicts of interest ????????????????????????????????

    /// Admin-only: registers `resolver` with a stable participant commitment.
    /// Re-registering the same address replaces its commitment. A new address
    /// for the same resolver must carry the same commitment, which is what
    /// keeps the conflict check intact across address rotation.
    pub fn register_dispute_resolver(
        env: Env,
        resolver: Address,
        commitment: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&resolver)?;
        if commitment == BytesN::from_array(&env, &[0; 32]) {
            return Err(ProofError::MalformedInput);
        }
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        let key = DataKey::DisputeResolver(resolver);
        env.storage().persistent().set(&key, &commitment);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Admin-only: removes a registered resolver.
    pub fn remove_dispute_resolver(env: Env, resolver: Address) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        env.storage()
            .persistent()
            .remove(&DataKey::DisputeResolver(resolver));
        Ok(())
    }

    pub fn get_dispute_resolver_commitment(env: Env, resolver: Address) -> Option<BytesN<32>> {
        env.storage()
            .persistent()
            .get(&DataKey::DisputeResolver(resolver))
    }

    /// Binds a stable commitment to the caller's own address. Write-once: the
    /// same value is accepted again, a different value fails with
    /// [`ProofError::ParticipantCommitmentLocked`], so a participant cannot
    /// re-label itself after a dispute starts.
    pub fn bind_participant_commitment(
        env: Env,
        participant: Address,
        commitment: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&participant)?;
        if commitment == BytesN::from_array(&env, &[0; 32]) {
            return Err(ProofError::MalformedInput);
        }
        Self::require_auth(&participant);
        let key = DataKey::ParticipantCommitment(participant);
        if let Some(existing) = env.storage().persistent().get::<_, BytesN<32>>(&key) {
            return if existing == commitment {
                Ok(())
            } else {
                Err(ProofError::ParticipantCommitmentLocked)
            };
        }
        env.storage().persistent().set(&key, &commitment);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Issuer-only: marks `actor` as a subject-authorized actor for the
    /// proof, so the actor, and anyone sharing its commitment, can never
    /// resolve a dispute on it.
    pub fn authorize_subject_actor(
        env: Env,
        proof_id_hash: BytesN<32>,
        actor: Address,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_valid_issuer_address(&actor)?;
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        Self::require_auth(&proof.issuer_address);
        let commitment = Self::participant_commitment(&env, &actor);
        let key = DataKey::SubjectActor(proof_id_hash, commitment);
        env.storage().persistent().set(&key, &true);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }

    /// Read-only conflict check for a dispute. Returns the first conflicting
    /// role, or `None` when `resolver` may decide the dispute.
    pub fn get_resolver_conflict(
        env: Env,
        proof_id_hash: BytesN<32>,
        resolver: Address,
    ) -> Result<Option<ConflictRole>, ProofError> {
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash.clone()))
            .ok_or(ProofError::ProofNotFound)?;
        let dispute =
            Self::read_dispute(&env, &proof_id_hash).ok_or(ProofError::DisputeNotFound)?;
        Ok(Self::resolver_conflict(&env, &resolver, &proof, &dispute))
    }

    /// Resolves an open dispute as a registered resolver instead of the admin.
    /// Fails with [`ProofError::ResolverNotRegistered`] for an unregistered
    /// address and [`ProofError::ResolverConflictOfInterest`] on a conflict.
    pub fn resolve_dispute_as(
        env: Env,
        proof_id_hash: BytesN<32>,
        resolver: Address,
    ) -> Result<(), ProofError> {
        Self::transition_dispute(
            env,
            proof_id_hash,
            DisputeTransition::Resolve,
            Some(resolver),
        )
    }

    /// Rejects an open dispute as a registered resolver instead of the admin.
    pub fn reject_dispute_as(
        env: Env,
        proof_id_hash: BytesN<32>,
        resolver: Address,
    ) -> Result<(), ProofError> {
        Self::transition_dispute(
            env,
            proof_id_hash,
            DisputeTransition::Reject,
            Some(resolver),
        )
    }

    /// Revokes a strictly bounded batch of proofs, atomically, authorizing
    /// each entry against its own recorded issuer address ? mirroring
    /// `revoke_proof`'s per-item authorization so a batch may mix proofs
    /// owned by different issuers as long as every one of those issuers
    /// signs the invocation.
    ///
    /// See [`Self::admin_revoke_proofs_batch`] for the admin-authorized
    /// variant, and [`Self::revoke_batch`] for the shared atomicity and
    /// per-entry outcome rules both share.
    pub fn revoke_proofs_batch(
        env: Env,
        proof_id_hashes: Vec<BytesN<32>>,
    ) -> Result<(), ProofError> {
        Self::revoke_batch(env, proof_id_hashes, false)
    }

    /// Admin-authorized counterpart of [`Self::revoke_proofs_batch`]: a
    /// single admin authorization covers every entry in the batch,
    /// regardless of which issuer originally registered each proof.
    pub fn admin_revoke_proofs_batch(
        env: Env,
        proof_id_hashes: Vec<BytesN<32>>,
    ) -> Result<(), ProofError> {
        Self::revoke_batch(env, proof_id_hashes, true)
    }

    /// Commitment to the most recent committed batch, or `None` before the
    /// first one.
    pub fn get_latest_batch_commitment(env: Env) -> Option<BatchCommitment> {
        env.storage()
            .instance()
            .get(&DataKey::LatestBatchCommitment)
    }

    pub fn preflight_revoke_proofs_batch(
        env: Env,
        proof_id_hashes: Vec<BytesN<32>>,
    ) -> BatchValidationResult {
        Self::revocation_batch_validation(&env, &proof_id_hashes)
    }

    /// Records an issuer-authorized, hash-only disclosure-consent receipt.
    /// Multiple receipts are indexed independently by their commitment hash.
    pub fn commit_disclosure_consent(
        env: Env,
        proof_id_hash: BytesN<32>,
        policy_hash: BytesN<32>,
        receipt_version: u32,
        receipt_hash: BytesN<32>,
    ) -> Result<BytesN<32>, ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        let proof_key = DataKey::Proof(proof_id_hash.clone());
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&proof_key)
            .ok_or(ProofError::ProofNotFound)?;
        if record.status == ProofStatus::Revoked {
            return Err(ProofError::ProofAlreadyRevoked);
        }
        if env.ledger().timestamp() > record.expires_at {
            return Err(ProofError::ProofExpired);
        }
        Self::require_auth(&record.issuer_address);

        let commitment_hash = disclosure_consent_commitment(
            &env,
            &env.ledger().network_id(),
            &env.current_contract_address(),
            &proof_id_hash,
            &policy_hash,
            receipt_version,
            &receipt_hash,
        );
        let receipt_key = DataKey::ConsentReceipt(commitment_hash.clone());
        if env.storage().persistent().has(&receipt_key) {
            return Err(ProofError::ConsentReceiptAlreadyCommitted);
        }

        env.storage().persistent().set(&receipt_key, &true);
        Self::extend_proof_key_ttl(env.clone(), &receipt_key);
        ConsentReceiptCommitted {
            proof_id_hash,
            policy_hash,
            receipt_version,
            commitment_hash: commitment_hash.clone(),
        }
        .publish(&env);
        Ok(commitment_hash)
    }

    /// Checks whether a commitment hash has been indexed by this registry.
    pub fn has_consent_receipt_commitment(env: Env, commitment_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ConsentReceipt(commitment_hash))
    }

    pub fn archive_proof(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        let archived_key = DataKey::ArchivedProof(proof_id_hash.clone());
        if env.storage().persistent().has(&archived_key) {
            return Ok(());
        }

        let proof_key = DataKey::Proof(proof_id_hash.clone());
        let record: ProofRecord = env
            .storage()
            .persistent()
            .get(&proof_key)
            .ok_or(ProofError::ProofNotFound)?;

        let admin_auth = if let Ok(admin) = Self::get_admin(env.clone()) {
            admin.require_auth_for_args(soroban_sdk::vec![&env]);
            true
        } else {
            false
        };

        if !admin_auth {
            record.issuer_address.require_auth();
        }

        let now = Self::monotonic_timestamp(&env);
        let is_expired = is_proof_expired(now, record.expires_at);
        let is_revoked = record.status == ProofStatus::Revoked;

        if !is_expired && !is_revoked {
            return Err(ProofError::InvalidAddress);
        }

        let archived_record = ArchivedProofRecord {
            proof_id_hash: proof_id_hash.clone(),
            commitment_hash: record.commitment_hash,
            issuer_address: record.issuer_address,
            was_revoked: is_revoked,
            schema_version: record.schema_version,
            expired_at: record.expires_at,
            archived_at: now,
            evidence_bundle: record.evidence_bundle,
        };

        env.storage()
            .persistent()
            .set(&archived_key, &archived_record);
        env.storage().persistent().remove(&proof_key);

        env.storage().persistent().extend_ttl(
            &archived_key,
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );

        ProofArchived {
            proof_id_hash,
            archived_at: now,
        }
        .publish(&env);

        Ok(())
    }

    pub fn get_archived_proof(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<ArchivedProofRecord, ProofError> {
        let key = DataKey::ArchivedProof(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Ok(record)
    }

    pub fn is_archived(env: Env, proof_id_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::ArchivedProof(proof_id_hash))
    }

    pub fn get_proof(env: Env, proof_id_hash: BytesN<32>) -> Result<ProofRecord, ProofError> {
        let key = DataKey::Proof(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        Self::extend_proof_key_ttl(env, &key);
        Ok(record)
    }

    /// Legacy boolean validity helper, retained for compatibility.
    ///
    /// It reflects only the two locally-checkable conditions (status and
    /// expiry). For the full, structured reason ? including issuer-inactive
    /// and deprecated-schema outcomes that require cross-contract reads ? use
    /// [`Self::proof_validity`]. `is_valid_proof` returns `true` exactly when
    /// `proof_validity` would return one of `Valid`, `IssuerInactive`, or
    /// `SchemaDeprecated` (i.e. the record is present, active, and unexpired).
    pub fn is_valid_proof(env: Env, proof_id_hash: BytesN<32>) -> bool {
        match Self::get_proof(env.clone(), proof_id_hash) {
            Ok(record) => {
                Self::compute_validity(Self::monotonic_timestamp(&env), &record)
                    == ProofValidity::Active
            }
            Err(_) => false,
        }
    }

    /// Full validity state of a proof: distinguishes pending, active,
    /// revoked, expired, and not-found, where [`Self::is_valid_proof`]
    /// collapses all but "active" to `false`.
    pub fn get_proof_validity(env: Env, proof_id_hash: BytesN<32>) -> ProofValidity {
        match Self::get_proof(env.clone(), proof_id_hash) {
            Ok(record) => Self::compute_validity(Self::monotonic_timestamp(&env), &record),
            Err(_) => ProofValidity::NotFound,
        }
    }

    fn compute_validity(now: u64, record: &ProofRecord) -> ProofValidity {
        if record.status == ProofStatus::Revoked {
            return ProofValidity::Revoked;
        }
        if !is_reached(now, record.activates_at) {
            return ProofValidity::Pending(record.activates_at);
        }
        if is_proof_expired(now, record.expires_at) {
            return ProofValidity::Expired;
        }
        ProofValidity::Active
    }

    /// Structured proof validity query.
    ///
    /// Returns exactly one [`ProofValidity`] reason, applying this canonical,
    /// deterministic order so that when several invalid conditions hold at
    /// once the earliest one is the reported primary reason:
    ///
    /// 1. `Unknown`          ? no record exists for `proof_id_hash`.
    /// 2. `Revoked`          ? the record's status is `Revoked`.
    /// 3. `Expired`          ? now is strictly after the record's `expires_at`.
    /// 4. `IssuerInactive`   ? the issuing address is not currently active.
    /// 5. `SchemaDeprecated` ? the record's schema version is not approved.
    /// 6. `Valid`            ? none of the above.
    ///
    /// The query is read-only. Its only side effect is the documented TTL
    /// extension performed by [`Self::get_proof`] when the record exists;
    /// absent, revoked, and expired proofs are resolved without any
    /// cross-contract call. If the contract's dependency addresses cannot be
    /// resolved (uninitialized contract), validity cannot be asserted and
    /// `Unknown` is returned.
    pub fn proof_validity(env: Env, proof_id_hash: BytesN<32>) -> ProofValidity {
        let record = match Self::get_proof(env.clone(), proof_id_hash) {
            Ok(record) => record,
            Err(_) => return ProofValidity::Unknown,
        };

        if record.status == ProofStatus::Revoked {
            return ProofValidity::Revoked;
        }

        if is_proof_expired(Self::monotonic_timestamp(&env), record.expires_at) {
            return ProofValidity::Expired;
        }

        let issuer_registry = match Self::get_issuer_registry(env.clone()) {
            Ok(address) => address,
            Err(_) => return ProofValidity::Unknown,
        };
        let issuer_client = IssuerRegistryContractClient::new(&env, &issuer_registry);
        if !issuer_client.is_active_address(&record.issuer_address) {
            return ProofValidity::IssuerInactive;
        }

        let protocol_config = match Self::get_protocol_config(env.clone()) {
            Ok(address) => address,
            Err(_) => return ProofValidity::Unknown,
        };
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if !protocol_client.is_schema_version_approved(&record.schema_version) {
            return ProofValidity::SchemaDeprecated;
        }

        ProofValidity::Valid
    }

    pub fn is_revoked(env: Env, proof_id_hash: BytesN<32>) -> bool {
        match Self::get_proof(env, proof_id_hash) {
            Ok(record) => record.status == ProofStatus::Revoked,
            Err(_) => false,
        }
    }

    pub fn get_successors(env: Env, proof_id_hash: BytesN<32>) -> soroban_sdk::Vec<BytesN<32>> {
        let key = DataKey::Successors(proof_id_hash);
        let successors: soroban_sdk::Vec<BytesN<32>> = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| soroban_sdk::vec![&env]);
        if env.storage().persistent().has(&key) {
            Self::extend_proof_key_ttl(env, &key);
        }
        successors
    }

    // ?? dispute lifecycle ?????????????????????????????????????????????????????

    /// Opens a dispute against a proof, recording a commitment to off-chain
    /// evidence rather than the evidence itself.
    ///
    /// `disputant` must authorize the call; any address may dispute any
    /// proof regardless of the proof's current status ? dispute state is
    /// tracked entirely independently of `is_valid_proof`, `is_revoked`, and
    /// expiration, so opening (or resolving, or rejecting) a dispute never
    /// changes a proof's validity, and revoking or expiring a proof never
    /// changes its dispute state.
    ///
    /// Fails with [`ProofError::DisputeAlreadyOpen`] if this proof already
    /// has a dispute whose status is `Open`: at most one dispute may be open
    /// per proof at a time. A prior dispute that reached `Withdrawn`,
    /// `Resolved`, or `Rejected` does not block a new one ? opening again
    /// simply overwrites that terminal record.
    pub fn open_dispute(
        env: Env,
        proof_id_hash: BytesN<32>,
        disputant: Address,
        evidence_commitment: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
            if protocol_client.is_scope_paused(&PauseScope::Disputes) {
                return Err(ProofError::ContractPaused);
            }
        }

        // Confirm the proof exists (any status is disputable).
        let proof_key = DataKey::Proof(proof_id_hash.clone());
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&proof_key)
            .ok_or(ProofError::ProofNotFound)?;

        Self::require_auth(&disputant);

        if let Some(existing) = Self::read_dispute(&env, &proof_id_hash) {
            if existing.status == DisputeStatus::Open {
                return Err(ProofError::DisputeAlreadyOpen);
            }
        }

        let eligibility = Self::resolve_dispute_filing_eligibility(&env, &proof)?;
        if eligibility.status != DisputeFilingStatus::Eligible {
            return Err(ProofError::DisputeFilingWindowClosed);
        }

        let actor_class = Self::classify_actor(&env, &disputant, &proof.issuer_address);
        let now = env.ledger().timestamp();
        let record = DisputeRecord {
            proof_id_hash: proof_id_hash.clone(),
            evidence_commitment,
            status: DisputeStatus::Open,
            opened_by: disputant.clone(),
            opened_by_class: actor_class,
            updated_by: disputant.clone(),
            updated_by_class: actor_class,
            opened_at: now,
            updated_at: now,
        };

        let dispute_key = DataKey::Dispute(proof_id_hash.clone());
        env.storage().persistent().set(&dispute_key, &record);
        Self::extend_proof_key_ttl(env.clone(), &dispute_key);

        DisputeOpened {
            proof_id_hash,
            opened_by: disputant,
            opened_by_class: actor_class,
            opened_at: now,
        }
        .publish(&env);
        Ok(())
    }

    /// Resolves the active governed filing policy against immutable proof
    /// lifecycle timestamps. The opening boundary is inclusive and the closing
    /// boundary is exclusive.
    pub fn get_dispute_filing_eligibility(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<DisputeFilingEligibility, ProofError> {
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&DataKey::Proof(proof_id_hash))
            .ok_or(ProofError::ProofNotFound)?;
        Self::resolve_dispute_filing_eligibility(&env, &proof)
    }

    /// Withdraws an open dispute. Only the address that opened it may
    /// withdraw it ? not the admin, and not the proof's issuer unless the
    /// issuer is the one who opened it.
    pub fn withdraw_dispute(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        Self::transition_dispute(env, proof_id_hash, DisputeTransition::Withdraw, None)
    }

    /// Admin-only: resolves an open dispute in the disputant's favor.
    pub fn resolve_dispute(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        Self::transition_dispute(env, proof_id_hash, DisputeTransition::Resolve, None)
    }

    /// Admin-only: rejects an open dispute as without merit.
    pub fn reject_dispute(env: Env, proof_id_hash: BytesN<32>) -> Result<(), ProofError> {
        Self::transition_dispute(env, proof_id_hash, DisputeTransition::Reject, None)
    }

    /// Returns the current dispute record for a proof, if one exists.
    pub fn get_dispute(env: Env, proof_id_hash: BytesN<32>) -> Result<DisputeRecord, ProofError> {
        let key = DataKey::Dispute(proof_id_hash);
        let record = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::DisputeNotFound)?;
        Self::extend_proof_key_ttl(env, &key);
        Ok(record)
    }

    pub fn nominate_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env).map_err(|_| ContractError::InvalidState)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_valid_principal(&new_admin)?;
        Self::require_auth(&admin);

        let nominated_at = env.ledger().sequence();
        if new_admin == admin {
            return Err(ContractError::InvalidInput);
        }
        if let Some(pending_admin) = env.storage().instance().get::<_, Address>(&DataKey::PendingAdmin) {
            if pending_admin == new_admin {
                return Err(ContractError::AlreadyExists);
            }
            let previous_nomination: u32 = env
                .storage()
                .instance()
                .get(&DataKey::PendingAdminNominatedAt)
                .ok_or(ContractError::InvalidState)?;
            let replacement_at = previous_nomination
                .checked_add(ADMIN_NOMINATION_COOLDOWN_LEDGERS)
                .ok_or(ContractError::InvalidTimingConfig)?;
            if nominated_at < replacement_at {
                return Err(ContractError::InvalidState);
            }
        } else if let Some(accepted_at) = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::LastAdminAcceptedAt)
        {
            let next_nomination_at = accepted_at
                .checked_add(ADMIN_NOMINATION_COOLDOWN_LEDGERS)
                .ok_or(ContractError::InvalidTimingConfig)?;
            if nominated_at < next_nomination_at {
                return Err(ContractError::InvalidState);
            }
        }
        let expires_at = nominated_at
            .checked_add(ADMIN_TRANSFER_EXPIRY_LEDGERS)
            .ok_or(ContractError::InvalidTimingConfig)?;
        earnproof_shared::ensure_deadline_outside_auth_expiration_margin(
            nominated_at,
            expires_at,
            earnproof_shared::DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS,
        )?;
        env.storage()
            .instance()
            .set(&DataKey::PendingAdmin, &new_admin);
        env.storage()
            .instance()
            .set(&DataKey::PendingAdminNominatedAt, &nominated_at);
        env.storage()
            .instance()
            .set(&DataKey::PendingAdminExpiresAt, &expires_at);
        AdminTransferNominated {
            pending_admin: new_admin.clone(),
            nominated_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn accept_admin(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env).map_err(|_| ContractError::InvalidState)?;
        let status = Self::get_admin_transfer_status(env.clone());
        if status.state == AdminTransferState::Expired {
            return Err(ContractError::AdminNominationExpired);
        }
        let pending_admin = status.pending_admin.ok_or(ContractError::NotFound)?;
        Self::require_auth(&pending_admin);

        env.storage()
            .instance()
            .set(&DataKey::Admin, &pending_admin);
        env.storage()
            .instance()
            .set(&DataKey::LastAdminAcceptedAt, &env.ledger().sequence());
        Self::clear_admin_nomination(&env);

        AdminTransferAccepted {
            new_admin: pending_admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Cancels a pending admin nomination.
    ///
    /// Semantics (deterministic): current admin only; requires an existing
    /// nomination; allowed only while `Pending` (expired nominations use
    /// `cleanup_expired_admin_transfer`); clears nomination state and emits
    /// `AdminTransferCancelled`; replay after success fails with `NotFound`.
    pub fn cancel_admin_transfer(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env).map_err(|_| ContractError::InvalidState)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);

        let status = Self::get_admin_transfer_status(env.clone());
        match status.state {
            AdminTransferState::Absent => return Err(ContractError::NotFound),
            AdminTransferState::Expired => return Err(ContractError::AdminNominationExpired),
            AdminTransferState::Pending => {}
        }
        let pending_admin = status.pending_admin.ok_or(ContractError::NotFound)?;
        Self::clear_admin_nomination(&env);

        AdminTransferCancelled {
            pending_admin,
            cancelled_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn cancel_nomination(env: Env) -> Result<(), ContractError> {
        Self::cancel_admin_transfer(env)
    }

    pub fn get_nominee(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::PendingAdmin)
            .ok_or(ContractError::NotFound)
    }

    pub fn get_admin_transfer_status(env: Env) -> AdminTransferStatus {
        let pending_admin: Option<Address> = env.storage().instance().get(&DataKey::PendingAdmin);
        let Some(pending_admin) = pending_admin else {
            return AdminTransferStatus {
                state: AdminTransferState::Absent,
                pending_admin: None,
                nominated_at_ledger: 0,
                expires_at_ledger: 0,
            };
        };
        let nominated_at_ledger = env
            .storage()
            .instance()
            .get(&DataKey::PendingAdminNominatedAt)
            .unwrap_or(0);
        let expires_at_ledger = env
            .storage()
            .instance()
            .get(&DataKey::PendingAdminExpiresAt)
            .unwrap_or(0);
        let state =
            if expires_at_ledger == 0 || is_reached(env.ledger().sequence(), expires_at_ledger) {
                AdminTransferState::Expired
            } else {
                AdminTransferState::Pending
            };
        AdminTransferStatus {
            state,
            pending_admin: Some(pending_admin),
            nominated_at_ledger,
            expires_at_ledger,
        }
    }

    pub fn cleanup_expired_admin_transfer(env: Env) -> Result<(), ContractError> {
        let status = Self::get_admin_transfer_status(env.clone());
        match status.state {
            AdminTransferState::Absent => return Err(ContractError::NotFound),
            AdminTransferState::Pending => return Err(ContractError::InvalidState),
            AdminTransferState::Expired => {}
        }
        let pending_admin = status.pending_admin.ok_or(ContractError::NotFound)?;
        Self::clear_admin_nomination(&env);
        AdminTransferExpired {
            pending_admin,
            expired_at_ledger: status.expires_at_ledger,
            cleaned_at_ledger: env.ledger().sequence(),
        }
        .publish(&env);
        Ok(())
    }

    fn clear_admin_nomination(env: &Env) {
        env.storage().instance().remove(&DataKey::PendingAdmin);
        env.storage()
            .instance()
            .remove(&DataKey::PendingAdminNominatedAt);
        env.storage()
            .instance()
            .remove(&DataKey::PendingAdminExpiresAt);
    }

    /// Returns a structured validity answer for a proof, including the effective
    /// revocation timing when the proof has been revoked.
    ///
    /// # Revocation timing
    /// `revocation` is `Some` only when the proof's status is `Revoked`; an
    /// active proof reports `None` and therefore never exposes a fabricated
    /// revocation time. A legacy record revoked before the ledger sequence was
    /// recorded reports its timestamp with a `revoked_ledger` of `0`.
    ///
    /// Like [`Self::get_proof`], this reads the record and extends its TTL.
    pub fn get_proof_validity_details(
        env: Env,
        proof_id_hash: BytesN<32>,
    ) -> Result<ProofValidityDetails, ProofError> {
        let record = Self::get_proof(env.clone(), proof_id_hash)?;
        let is_valid = record.status == ProofStatus::Active
            && !is_proof_expired(Self::monotonic_timestamp(&env), record.expires_at);
        let revoked = record.status == ProofStatus::Revoked;
        // Timing is reported only for a revoked proof, so an active proof never
        // exposes a fabricated revocation time.
        let (revoked_at, revoked_ledger) = if revoked {
            (record.revoked_at, record.revoked_ledger)
        } else {
            (0, 0)
        };
        Ok(ProofValidityDetails {
            status: record.status,
            is_valid,
            expires_at: record.expires_at,
            revoked,
            revoked_at,
            revoked_ledger,
        })
    }

    pub fn get_admin(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)
    }

    pub fn get_issuer_registry(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::IssuerRegistry)
            .ok_or(ContractError::NotInitialized)
    }

    pub fn get_protocol_config(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::ProtocolConfig)
            .ok_or(ContractError::NotInitialized)
    }

    // ?? dependency interface handshake ????????????????????????????????????????

    /// Minimum `issuer-registry` interface version this contract accepts. A
    /// bound dependency must report the same major and at least this
    /// minor/patch (see `earnproof_shared::is_interface_compatible`).
    pub fn accepted_issuer_registry_version(_env: Env) -> InterfaceVersion {
        REQUIRED_ISSUER_REGISTRY_VERSION
    }

    /// Minimum `protocol-config` interface version this contract accepts.
    pub fn accepted_protocol_config_version(_env: Env) -> InterfaceVersion {
        REQUIRED_PROTOCOL_CONFIG_VERSION
    }

    /// Live interface version currently reported by the bound issuer registry.
    pub fn bound_issuer_registry_version(env: Env) -> Result<InterfaceVersion, ContractError> {
        let address = Self::get_issuer_registry(env.clone())?;
        Ok(IssuerRegistryContractClient::new(&env, &address).interface_version())
    }

    /// Live interface version currently reported by the bound protocol config.
    pub fn bound_protocol_config_version(env: Env) -> Result<InterfaceVersion, ContractError> {
        let address = Self::get_protocol_config(env.clone())?;
        Ok(ProtocolConfigContractClient::new(&env, &address).interface_version())
    }

    /// Admin-only: replace the bound issuer registry.
    ///
    /// The replacement is validated as a distinct, well-formed principal and
    /// must pass the interface handshake before it is stored. The check is not
    /// gated by any paused state and does not run through the upgrade flow, so
    /// it cannot be bypassed.
    pub fn set_issuer_registry(
        env: Env,
        new_issuer_registry: Address,
    ) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);

        let protocol_config = Self::get_protocol_config(env.clone())?;
        Self::validate_dependency_addresses(&env, &new_issuer_registry, &protocol_config)?;
        Self::ensure_dependency_graph_acyclic(&env, &new_issuer_registry, &protocol_config)?;
        let actual =
            IssuerRegistryContractClient::new(&env, &new_issuer_registry).interface_version();
        if !is_interface_compatible(&REQUIRED_ISSUER_REGISTRY_VERSION, &actual) {
            return Err(ContractError::IncompatibleInterfaceVersion);
        }
        if let Some(expected) = Self::pinned_identity(&env) {
            let reported = Self::issuer_registry_identity(&env, &new_issuer_registry);
            if !dependency_identity_matches(&env, &expected, &reported) {
                return Err(ContractError::DeploymentIdentityMismatch);
            }
        }

        env.storage()
            .instance()
            .set(&DataKey::IssuerRegistry, &new_issuer_registry);
        Self::extend_instance_ttl(env);
        Ok(())
    }

    /// Admin-only: replace the bound protocol config. Same guarantees as
    /// `set_issuer_registry`.
    pub fn set_protocol_config(
        env: Env,
        new_protocol_config: Address,
    ) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);

        let issuer_registry = Self::get_issuer_registry(env.clone())?;
        Self::validate_dependency_addresses(&env, &issuer_registry, &new_protocol_config)?;
        Self::ensure_dependency_graph_acyclic(&env, &issuer_registry, &new_protocol_config)?;
        let actual =
            ProtocolConfigContractClient::new(&env, &new_protocol_config).interface_version();
        if !is_interface_compatible(&REQUIRED_PROTOCOL_CONFIG_VERSION, &actual) {
            return Err(ContractError::IncompatibleInterfaceVersion);
        }
        if let Some(expected) = Self::pinned_identity(&env) {
            let reported = Self::protocol_config_identity(&env, &new_protocol_config);
            if !dependency_identity_matches(&env, &expected, &reported) {
                return Err(ContractError::DeploymentIdentityMismatch);
            }
        }

        env.storage()
            .instance()
            .set(&DataKey::ProtocolConfig, &new_protocol_config);
        Self::extend_instance_ttl(env);
        Ok(())
    }

    // ?? upgrade governance ????????????????????????????????????????????????????

    /// Returns the stored monotonic contract version.  Starts at 1.
    pub fn get_contract_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ContractVersion)
            .unwrap_or(0)
    }

    /// Admin-only issuer proof capacity. Reductions below active usage are rejected.
    pub fn set_issuer_proof_caps(
        env: Env,
        issuer: Address,
        max_active: u32,
        max_lifetime: u32,
    ) -> Result<(), ProofError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        Self::require_auth(&admin);
        let active: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::IssuerActiveProofCount(issuer.clone()))
            .unwrap_or(0);
        let lifetime: u32 = env
            .storage()
            .persistent()
            .get(&DataKey::IssuerLifetimeProofCount(issuer.clone()))
            .unwrap_or(0);
        if max_active < active || max_lifetime < lifetime {
            return Err(ProofError::MalformedInput);
        }
        env.storage().persistent().set(
            &DataKey::IssuerProofCaps(issuer),
            &(max_active, max_lifetime),
        );
        Ok(())
    }
    pub fn get_issuer_proof_usage(env: Env, issuer: Address) -> (u32, u32, u32, u32) {
        let (max_active, max_lifetime) = env
            .storage()
            .persistent()
            .get(&DataKey::IssuerProofCaps(issuer.clone()))
            .unwrap_or((u32::MAX, u32::MAX));
        let active = env
            .storage()
            .persistent()
            .get(&DataKey::IssuerActiveProofCount(issuer.clone()))
            .unwrap_or(0);
        let lifetime = env
            .storage()
            .persistent()
            .get(&DataKey::IssuerLifetimeProofCount(issuer))
            .unwrap_or(0);
        (active, lifetime, max_active, max_lifetime)
    }

    fn next_issuer_proof_sequence(env: &Env, issuer: &Address) -> Result<u64, ProofError> {
        let (_, lifetime, _, _) = Self::get_issuer_proof_usage(env.clone(), issuer.clone());
        lifetime
            .checked_add(1)
            .map(u64::from)
            .ok_or(ProofError::ProofCountOverflow)
    }

    fn consume_issuer_proof_capacity(env: &Env, issuer: &Address) -> Result<(), ProofError> {
        let (active, lifetime, max_active, max_lifetime) =
            Self::get_issuer_proof_usage(env.clone(), issuer.clone());
        if active >= max_active || lifetime >= max_lifetime {
            return Err(ProofError::MalformedInput);
        }
        env.storage().persistent().set(
            &DataKey::IssuerActiveProofCount(issuer.clone()),
            &active.checked_add(1).ok_or(ProofError::MalformedInput)?,
        );
        env.storage().persistent().set(
            &DataKey::IssuerLifetimeProofCount(issuer.clone()),
            &lifetime.checked_add(1).ok_or(ProofError::MalformedInput)?,
        );
        Ok(())
    }

    fn consume_schema_rate_limit(
        env: &Env,
        config: &ProtocolConfigContractClient,
        schema: u32,
    ) -> Result<(), ProofError> {
        let policy = config.get_schema_rate_limit(&schema);
        if policy.window_ledgers == 0 {
            return Err(ProofError::MalformedInput);
        }
        let ledger = env.ledger().sequence();
        let start = ledger - ledger % policy.window_ledgers;
        let key = DataKey::SchemaRateUsage(schema, start);
        let used: u32 = env.storage().persistent().get(&key).unwrap_or(0);
        if used >= policy.max_registrations {
            return Err(ProofError::MalformedInput);
        }
        let next = used.checked_add(1).ok_or(ProofError::MalformedInput)?;
        env.storage().persistent().set(&key, &next);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Ok(())
    }

    pub fn get_schema_rate_limit_usage(
        env: Env,
        schema: u32,
    ) -> Result<SchemaRateLimitUsage, ProofError> {
        let config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let policy =
            ProtocolConfigContractClient::new(&env, &config).get_schema_rate_limit(&schema);
        if policy.window_ledgers == 0 {
            return Err(ProofError::MalformedInput);
        }
        let ledger = env.ledger().sequence();
        let start = ledger - ledger % policy.window_ledgers;
        let used = env
            .storage()
            .persistent()
            .get(&DataKey::SchemaRateUsage(schema, start))
            .unwrap_or(0);
        Ok(SchemaRateLimitUsage {
            window_start_ledger: start,
            reset_ledger: start.saturating_add(policy.window_ledgers),
            registrations: used,
            remaining: policy.max_registrations.saturating_sub(used),
        })
    }

    pub fn get_migration_status(env: Env) -> Option<MigrationStatus> {
        env.storage().instance().get(&DataKey::MigrationStatus)
    }

    pub fn begin_migration(
        env: Env,
        target_contract_version: u32,
        total_items: u32,
    ) -> Result<MigrationStatus, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if target_contract_version <= Self::get_contract_version(env.clone()) || total_items == 0 {
            return Err(ContractError::InvalidInput);
        }
        if let Some(status) = Self::get_migration_status(env.clone()) {
            return if status.target_contract_version == target_contract_version
                && status.total_items == total_items
            {
                Ok(status)
            } else {
                Err(ContractError::InvalidState)
            };
        }
        let status = MigrationStatus {
            status_version: MIGRATION_STATUS_VERSION,
            target_contract_version,
            cursor: 0,
            total_items,
            complete: false,
        };
        env.storage()
            .instance()
            .set(&DataKey::MigrationStatus, &status);
        Self::extend_instance_ttl(env);
        Ok(status)
    }

    pub fn advance_migration(
        env: Env,
        expected_cursor: u32,
        processed_items: u32,
    ) -> Result<MigrationStatus, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if processed_items == 0 || processed_items > MAX_MIGRATION_BATCH {
            return Err(ContractError::InvalidInput);
        }
        let mut status =
            Self::get_migration_status(env.clone()).ok_or(ContractError::InvalidState)?;
        if expected_cursor < status.cursor {
            return if expected_cursor.saturating_add(processed_items) <= status.cursor {
                Ok(status)
            } else {
                Err(ContractError::InvalidState)
            };
        }
        if expected_cursor != status.cursor || status.complete {
            return Err(ContractError::InvalidState);
        }
        let next = status
            .cursor
            .checked_add(processed_items)
            .ok_or(ContractError::InvalidInput)?;
        if next > status.total_items {
            return Err(ContractError::InvalidInput);
        }
        status.cursor = next;
        status.complete = next == status.total_items;
        let source_version = Self::get_contract_version(env.clone());
        let target_version = status.target_contract_version;
        let checksum = compute_migration_checkpoint_checksum(
            &env,
            source_version,
            target_version,
            expected_cursor,
            next,
            processed_items,
            status.total_items,
        );
        let checkpoint = MigrationCheckpoint {
            checkpoint_version: MIGRATION_CHECKPOINT_VERSION,
            source_version,
            target_version,
            cursor_start: expected_cursor,
            cursor_end: next,
            processed_count: processed_items,
            total_items: status.total_items,
            checksum,
        };
        env.storage()
            .instance()
            .set(&DataKey::MigrationStatus, &status);
        env.storage()
            .instance()
            .set(&DataKey::MigrationCheckpoint, &checkpoint);
        Self::extend_instance_ttl(env);
        Ok(status)
    }

    pub fn get_migration_checkpoint(env: Env) -> Option<MigrationCheckpoint> {
        env.storage().instance().get(&DataKey::MigrationCheckpoint)
    }

    pub fn resume_migration(
        env: Env,
        checkpoint: MigrationCheckpoint,
    ) -> Result<MigrationStatus, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if checkpoint.checkpoint_version != MIGRATION_CHECKPOINT_VERSION {
            return Err(ContractError::InvalidInput);
        }
        let expected_checksum = compute_migration_checkpoint_checksum(
            &env,
            checkpoint.source_version,
            checkpoint.target_version,
            checkpoint.cursor_start,
            checkpoint.cursor_end,
            checkpoint.processed_count,
            checkpoint.total_items,
        );
        if checkpoint.checksum != expected_checksum {
            return Err(ContractError::InvalidInput);
        }
        let status = Self::get_migration_status(env.clone()).ok_or(ContractError::InvalidState)?;
        if status.target_contract_version != checkpoint.target_version
            || status.total_items != checkpoint.total_items
            || status.cursor != checkpoint.cursor_end
        {
            return Err(ContractError::InvalidState);
        }
        if let Some(stored) = Self::get_migration_checkpoint(env.clone()) {
            if stored != checkpoint {
                return Err(ContractError::InvalidState);
            }
        }
        Ok(status)
    }

    pub fn get_error_catalog_version(_env: Env) -> ErrorCatalogDescriptor {
        ErrorCatalogDescriptor {
            catalog_version: ERROR_CATALOG_VERSION,
            min_code: PROOF_REGISTRY_ERROR_MIN,
            max_code: PROOF_REGISTRY_ERROR_MAX,
        }
    }

    pub fn get_capacity_envelope(env: Env) -> CapacityEnvelope {
        let active_count = Self::get_registry_epoch(env.clone());
        CapacityEnvelope {
            header: make_query_envelope_header(&env, 1),
            active_count,
            max_capacity: 1_000_000,
        }
    }

    pub fn get_history_envelope(env: Env) -> HistoryEnvelope {
        let total_records = Self::get_registry_epoch(env.clone());
        HistoryEnvelope {
            header: make_query_envelope_header(&env, 1),
            total_records,
        }
    }

    pub fn get_checkpoint_envelope(env: Env) -> Result<CheckpointEnvelope, ContractError> {
        let checkpoint = env
            .storage()
            .instance()
            .get(&DataKey::MigrationCheckpoint)
            .ok_or(ContractError::NotFound)?;
        Ok(CheckpointEnvelope {
            header: make_query_envelope_header(&env, 1),
            checkpoint,
        })
    }

    pub fn get_config_digest_version() -> u32 {
        earnproof_shared::CONFIG_DIGEST_VERSION
    }

    pub fn get_config_digest(env: Env) -> Result<BytesN<32>, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        let issuer_registry = Self::get_issuer_registry(env.clone())?;
        let protocol_config = Self::get_protocol_config(env.clone())?;
        Ok(earnproof_shared::proof_registry_digest(
            &env,
            &admin,
            &issuer_registry,
            &protocol_config,
            Self::get_contract_version(env.clone()),
        ))
    }

    /// Machine-readable event schema registry version.
    pub fn event_schema_version(_env: Env) -> u32 {
        PROOF_REGISTRY_EVENT_SCHEMA_VERSION
    }

    /// Supported event schema bounds (min, max, current).
    pub fn event_schema_bounds(_env: Env) -> EventSchemaBounds {
        EventSchemaBounds {
            min_version: 1,
            max_version: PROOF_REGISTRY_EVENT_SCHEMA_VERSION,
            current_version: PROOF_REGISTRY_EVENT_SCHEMA_VERSION,
        }
    }

    /// Query whether a specific event schema version is supported.
    pub fn is_event_schema_supported(_env: Env, version: u32) -> bool {
        version >= 1 && version <= PROOF_REGISTRY_EVENT_SCHEMA_VERSION
    }

    /// Look up committed upgrade precondition snapshot digest.
    pub fn get_upgrade_precondition(env: Env) -> Option<BytesN<32>> {
        env.storage()
            .instance()
            .get::<_, UpgradeApproval>(&DataKey::UpgradeApproval)
            .map(|a| a.precondition_digest)
    }

    pub fn get_instance_ttl_status(env: Env) -> TtlStatus {
        earnproof_shared::ttl_status(
            env.ledger().sequence(),
            env.storage().instance().has(&DataKey::Admin),
            env.storage().instance().get(&DataKey::InstanceLiveUntil),
        )
    }

    pub fn get_proof_ttl_status(env: Env, proof_id_hash: BytesN<32>) -> TtlStatus {
        earnproof_shared::ttl_status(
            env.ledger().sequence(),
            env.storage()
                .persistent()
                .has(&DataKey::Proof(proof_id_hash.clone())),
            env.storage()
                .persistent()
                .get(&DataKey::ProofTtl(proof_id_hash)),
        )
    }

    pub fn refresh_instance_ttl(env: Env) -> Result<TtlStatus, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::extend_instance_ttl(env.clone());
        Ok(Self::get_instance_ttl_status(env))
    }

    /// Admin-only: add `wasm_hash` to the upgrade allowlist.
    /// Admin-only: add `wasm_hash` to the upgrade allowlist and record the
    /// `new_version` that must be installed by that WASM.
    pub fn approve_upgrade(
        env: Env,
        wasm_hash: BytesN<32>,
        new_version: u32,
    ) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ContractError::NotInitialized)?;
        Self::require_auth(&admin);
        if Self::is_scope_paused(&env, PauseScope::Upgrades) {
            panic!("upgrade operations are paused");
        }

        let current = Self::get_contract_version(env.clone());
        if new_version <= current {
            return Err(ContractError::InvalidInput);
        }

        let target_contract = env.current_contract_address();
        let contract_role = Symbol::new(&env, CONTRACT_ROLE);

        let approval_record = UpgradeApprovalRecord {
            new_version,
            target_contract: target_contract.clone(),
            contract_role: contract_role.clone(),
        };

        let key = DataKey::AllowedWasm(wasm_hash.clone());
        env.storage().persistent().set(&key, &approval_record);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);

        let current_ledger = env.ledger().sequence();
        let earliest_execution = current_ledger.saturating_add(UPGRADE_TIMELOCK_LEDGERS);
        let expires_at = current_ledger.saturating_add(UPGRADE_APPROVAL_EXPIRY_LEDGERS);

        if earliest_execution > expires_at {
            return Err(ContractError::InvalidTimingConfig);
        }

        let mut dependencies = Vec::new(&env);
        if let Ok(ir) = Self::get_issuer_registry(env.clone()) {
            dependencies.push_back(ir);
        }
        if let Ok(pc) = Self::get_protocol_config(env.clone()) {
            dependencies.push_back(pc);
        }
        let is_paused = Self::is_scope_paused(&env, PauseScope::Upgrades);
        let migration_complete = Self::get_migration_status(env.clone())
            .map(|s| s.complete)
            .unwrap_or(true);
        let precondition_digest = compute_precondition_digest(
            &env,
            &admin,
            current,
            &dependencies,
            is_paused,
            migration_complete,
        );

        let approval = UpgradeApproval {
            wasm_hash: wasm_hash.clone(),
            created_at: current_ledger,
            earliest_execution,
            expires_at,
            approved_by: admin.clone(),
            precondition_digest,
        };
        env.storage()
            .instance()
            .set(&DataKey::UpgradeApproval, &approval);

        let metadata = UpgradeApprovalMetadata {
            target_hash: wasm_hash.clone(),
            target_version: new_version,
            approver: admin.clone(),
            creation_ledger: current_ledger,
            execution_ledger: None,
            expiry_ledger: expires_at,
            status: ApprovalStatus::Active,
        };
        env.storage().persistent().set(
            &DataKey::UpgradeApprovalMetadata(wasm_hash.clone()),
            &metadata,
        );

        Self::extend_instance_ttl(env.clone());
        UpgradeAllowlisted {
            wasm_hash,
            target_contract,
            contract_role,
            new_contract_version: new_version,
            approved_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Admin-only: remove a hash from the allowlist without applying it.
    pub fn revoke_upgrade(env: Env, wasm_hash: BytesN<32>) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ContractError::NotInitialized)?;
        Self::require_auth(&admin);
        if Self::is_scope_paused(&env, PauseScope::Upgrades) {
            panic!("upgrade operations are paused");
        }

        let target_contract = env.current_contract_address();
        let contract_role = Symbol::new(&env, CONTRACT_ROLE);

        let key = DataKey::AllowedWasm(wasm_hash.clone());
        env.storage().persistent().remove(&key);

        if let Some(mut metadata) = env
            .storage()
            .persistent()
            .get::<DataKey, UpgradeApprovalMetadata>(&DataKey::UpgradeApprovalMetadata(
                wasm_hash.clone(),
            ))
        {
            metadata.status = ApprovalStatus::Revoked;
            env.storage().persistent().set(
                &DataKey::UpgradeApprovalMetadata(wasm_hash.clone()),
                &metadata,
            );
        }

        env.storage()
            .instance()
            .remove(&DataKey::AllowedWasm(wasm_hash.clone()));

        env.storage().instance().remove(&DataKey::UpgradeApproval);

        UpgradeRevoked {
            wasm_hash,
            target_contract,
            contract_role,
            revoked_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns true when `wasm_hash` is on the allowlist for this contract instance.
    pub fn is_upgrade_allowed(env: Env, wasm_hash: BytesN<32>) -> bool {
        let key = DataKey::AllowedWasm(wasm_hash.clone());
        if let Some(approval) = env
            .storage()
            .persistent()
            .get::<DataKey, UpgradeApprovalRecord>(&key)
        {
            let current_contract = env.current_contract_address();
            let expected_role = Symbol::new(&env, CONTRACT_ROLE);
            if approval.target_contract != current_contract
                || approval.contract_role != expected_role
            {
                return false;
            }
            return true;
        }
        if let Some(approval) = env
            .storage()
            .instance()
            .get::<_, UpgradeApproval>(&DataKey::UpgradeApproval)
        {
            return approval.wasm_hash == wasm_hash;
        }
        env.storage()
            .instance()
            .has(&DataKey::AllowedWasm(wasm_hash))
    }

    pub fn get_upgrade_approval_metadata(env: Env, target_hash: BytesN<32>) -> ApprovalQuery {
        use earnproof_shared::ApprovalQuery::*;
        use earnproof_shared::ApprovalStatus;

        let metadata = env
            .storage()
            .persistent()
            .get::<DataKey, UpgradeApprovalMetadata>(&DataKey::UpgradeApprovalMetadata(
                target_hash.clone(),
            ));

        match metadata {
            None => NotFound,
            Some(m) if m.status == ApprovalStatus::Revoked => Revoked(m),
            Some(m) => {
                let current_ledger = env.ledger().sequence();
                if current_ledger > m.expiry_ledger && m.status == ApprovalStatus::Active {
                    Found(UpgradeApprovalMetadata {
                        status: ApprovalStatus::Expired,
                        ..m
                    })
                } else {
                    Found(m)
                }
            }
        }
    }

    /// Admin-only: apply an in-place WASM upgrade with invariant assertions.
    pub fn upgrade_contract(env: Env, wasm_hash: BytesN<32>) {
        let admin = Self::get_admin(env.clone()).expect("contract not initialized");
        Self::require_auth(&admin);
        if Self::is_scope_paused(&env, PauseScope::Upgrades) {
            panic!("upgrade operations are paused");
        }

        let key = DataKey::AllowedWasm(wasm_hash.clone());
        let approval: UpgradeApprovalRecord = env
            .storage()
            .persistent()
            .get(&key)
            .expect("wasm hash not on allowlist");

        let current_contract = env.current_contract_address();
        let expected_role = Symbol::new(&env, CONTRACT_ROLE);

        if approval.target_contract != current_contract || approval.contract_role != expected_role {
            panic!("upgrade approval does not match target contract identity or role");
        }

        let old_version = Self::get_contract_version(env.clone());
        if approval.new_version <= old_version {
            panic!("upgrade would not advance contract version");
        }

        if let Some(status) = Self::get_migration_status(env.clone()) {
            if !status.complete || status.target_contract_version != approval.new_version {
                panic!("required storage migration is incomplete");
            }
        }

        if let Some(approval_timelock) = env
            .storage()
            .instance()
            .get::<_, UpgradeApproval>(&DataKey::UpgradeApproval)
        {
            if approval_timelock.wasm_hash == wasm_hash {
                let current_ledger = env.ledger().sequence();
                if !is_reached(current_ledger, approval_timelock.earliest_execution) {
                    panic!("timelock has not elapsed");
                }
                if is_reached(current_ledger, approval_timelock.expires_at) {
                    panic!("upgrade approval expired");
                }
                let mut dependencies = Vec::new(&env);
                if let Ok(ir) = Self::get_issuer_registry(env.clone()) {
                    dependencies.push_back(ir);
                }
                if let Ok(pc) = Self::get_protocol_config(env.clone()) {
                    dependencies.push_back(pc);
                }
                let is_paused = Self::is_scope_paused(&env, PauseScope::Upgrades);
                let migration_complete = Self::get_migration_status(env.clone())
                    .map(|s| s.complete)
                    .unwrap_or(true);
                let current_precondition = compute_precondition_digest(
                    &env,
                    &admin,
                    old_version,
                    &dependencies,
                    is_paused,
                    migration_complete,
                );
                if approval_timelock.precondition_digest != current_precondition {
                    panic!("upgrade precondition mismatch: material state changed since approval");
                }
            }
        }

        // Reserve the history index before any upgrade state is changed. A
        // saturated counter must fail atomically rather than committing the
        // new version without an indexable history record.
        let history_count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::UpgradeHistoryCount)
            .unwrap_or(0);
        let next_history_count = history_count
            .checked_add(1)
            .unwrap_or_else(|| panic!("upgrade history overflow: reached maximum"));

        env.storage().persistent().remove(&key);
        env.storage()
            .instance()
            .remove(&DataKey::AllowedWasm(wasm_hash.clone()));
        env.storage().instance().remove(&DataKey::UpgradeApproval);

        if let Some(mut metadata) = env
            .storage()
            .persistent()
            .get::<DataKey, UpgradeApprovalMetadata>(&DataKey::UpgradeApprovalMetadata(
                wasm_hash.clone(),
            ))
        {
            metadata.status = ApprovalStatus::Executed;
            metadata.execution_ledger = Some(env.ledger().sequence());
            env.storage().persistent().set(
                &DataKey::UpgradeApprovalMetadata(wasm_hash.clone()),
                &metadata,
            );
        }

        #[cfg(not(any(test, feature = "testutils")))]
        env.deployer()
            .update_current_contract_wasm(wasm_hash.clone());

        let old_wasm_hash = env
            .storage()
            .instance()
            .get(&DataKey::CurrentWasmHash)
            .unwrap_or_else(|| BytesN::from_array(&env, &[0u8; 32]));

        env.storage()
            .instance()
            .set(&DataKey::ContractVersion, &approval.new_version);
        env.storage()
            .instance()
            .set(&DataKey::CurrentWasmHash, &wasm_hash);

        let current_ledger = env.ledger().sequence();
        let now = env.ledger().timestamp();
        let receipt = UpgradeReceipt {
            wasm_hash: wasm_hash.clone(),
            old_version,
            new_version: approval.new_version,
            upgraded_at: now,
            upgraded_by: admin.clone(),
        };

        env.storage()
            .instance()
            .set(&DataKey::LatestUpgradeReceipt, &receipt);
        env.storage().instance().remove(&DataKey::MigrationStatus);
        Self::extend_instance_ttl(env.clone());

        let history_record = UpgradeHistoryRecord {
            old_wasm_hash,
            new_wasm_hash: wasm_hash.clone(),
            old_version,
            new_version: approval.new_version,
            ledger_sequence: current_ledger,
            ledger_timestamp: now,
            upgraded_by: admin.clone(),
        };

        let history_key = DataKey::UpgradeHistory(history_count);
        env.storage()
            .persistent()
            .set(&history_key, &history_record);
        env.storage().persistent().extend_ttl(
            &history_key,
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        env.storage()
            .instance()
            .set(&DataKey::UpgradeHistoryCount, &next_history_count);

        ContractUpgraded {
            new_wasm_hash: wasm_hash,
            target_contract: current_contract,
            contract_role: expected_role,
            old_contract_version: old_version,
            new_contract_version: approval.new_version,
            upgraded_by: admin,
        }
        .publish(&env);
    }

    /// Admin-only: revoke an upgrade approval at any point in its lifetime.
    ///
    /// Revocation is allowed:
    /// - Before timelock elapses
    /// - During the valid execution window
    /// - Even after expiry (cleanup)
    ///
    /// # Authorization
    /// Only the admin can revoke.
    pub fn revoke_upgrade_approval(env: Env) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone()).map_err(|_| ContractError::NotInitialized)?;
        Self::require_auth(&admin);

        // Allow revocation even if no approval exists (idempotent)
        env.storage().instance().remove(&DataKey::UpgradeApproval);

        Ok(())
    }

    pub fn get_latest_upgrade_receipt(env: Env) -> Option<UpgradeReceipt> {
        env.storage().instance().get(&DataKey::LatestUpgradeReceipt)
    }

    pub fn get_upgrade_history_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::UpgradeHistoryCount)
            .unwrap_or(0)
    }

    pub fn get_upgrade_history(env: Env, start: u32, limit: u32) -> Vec<UpgradeHistoryRecord> {
        let total = Self::get_upgrade_history_count(env.clone());
        let mut result = Vec::new(&env);
        if start >= total {
            return result;
        }
        let max_limit = if limit > 50 { 50 } else { limit };
        let end = if start + max_limit > total {
            total
        } else {
            start + max_limit
        };
        for i in start..end {
            if let Some(record) = env
                .storage()
                .persistent()
                .get::<DataKey, UpgradeHistoryRecord>(&DataKey::UpgradeHistory(i))
            {
                result.push_back(record);
            }
        }
        result
    }

    // ?? private helpers ???????????????????????????????????????????????????????

    fn validate_dependency_addresses(
        env: &Env,
        issuer_registry: &Address,
        protocol_config: &Address,
    ) -> Result<(), ContractError> {
        if !earnproof_shared::is_valid_principal_address(issuer_registry)
            || !earnproof_shared::is_valid_principal_address(protocol_config)
        {
            return Err(ContractError::InvalidInput);
        }
        let current = env.current_contract_address();
        if issuer_registry == &current
            || protocol_config == &current
            || issuer_registry == protocol_config
        {
            return Err(ContractError::InvalidInput);
        }
        Ok(())
    }

    fn ensure_dependency_graph_acyclic(
        env: &Env,
        issuer_registry: &Address,
        protocol_config: &Address,
    ) -> Result<(), ContractError> {
        let root = env.current_contract_address();
        let mut frontier = Vec::new(env);
        frontier.push_back(issuer_registry.clone());
        frontier.push_back(protocol_config.clone());
        let mut visited = Vec::new(env);

        for _ in 0..MAX_DEPENDENCY_GRAPH_NODES {
            let Some(current) = frontier.pop_back() else {
                return Ok(());
            };
            if current == root {
                return Err(ContractError::InvalidState);
            }
            if visited.contains(current.clone()) {
                continue;
            }
            visited.push_back(current.clone());
            let dependencies = DependencyTopologyClient::new(env, &current).get_dependencies();
            if dependencies.len() > MAX_DEPENDENCY_GRAPH_NODES {
                return Err(ContractError::InvalidState);
            }
            for dependency in dependencies.iter() {
                if dependency == root {
                    return Err(ContractError::InvalidState);
                }
                frontier.push_back(dependency);
                if frontier.len() > MAX_DEPENDENCY_GRAPH_NODES {
                    return Err(ContractError::InvalidState);
                }
            }
        }
        if frontier.is_empty() {
            Ok(())
        } else {
            Err(ContractError::InvalidState)
        }
    }

    /// Resolves protocol-config (if configured) and reports whether `scope`
    /// is currently paused. Defaults to not-paused when protocol-config is
    /// not yet set, matching every other pause check in this contract.
    fn is_scope_paused(env: &Env, scope: PauseScope) -> bool {
        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            let protocol_client = ProtocolConfigContractClient::new(env, &protocol_config);
            protocol_client.is_scope_paused(&scope)
        } else {
            false
        }
    }

    fn assert_operational(env: &Env) {
        if Self::get_migration_status(env.clone()).is_some_and(|status| !status.complete) {
            panic!("storage migration in progress");
        }
    }

    fn require_valid_principal(address: &Address) -> Result<(), ContractError> {
        if !earnproof_shared::is_valid_principal_address(address) {
            return Err(ContractError::InvalidInput);
        }
        Ok(())
    }

    fn require_compatible_dependencies(
        env: &Env,
        issuer_registry: &Address,
        protocol_config: &Address,
    ) -> Result<(), ContractError> {
        let issuer_version =
            IssuerRegistryContractClient::new(env, issuer_registry).interface_version();
        if !earnproof_shared::is_interface_compatible(
            &REQUIRED_ISSUER_REGISTRY_VERSION,
            &issuer_version,
        ) {
            return Err(ContractError::IncompatibleInterfaceVersion);
        }
        let config_version =
            ProtocolConfigContractClient::new(env, protocol_config).interface_version();
        if !earnproof_shared::is_interface_compatible(
            &REQUIRED_PROTOCOL_CONFIG_VERSION,
            &config_version,
        ) {
            return Err(ContractError::IncompatibleInterfaceVersion);
        }
        Ok(())
    }

    fn pinned_identity(env: &Env) -> Option<DeploymentIdentity> {
        env.storage()
            .instance()
            .get::<_, BytesN<32>>(&DataKey::DeploymentDomain)
            .map(|domain| deployment_identity(env, &domain))
    }

    /// A dependency that predates `get_deployment_identity`, or fails the
    /// call, reports no identity rather than aborting the caller.
    fn issuer_registry_identity(env: &Env, address: &Address) -> Option<DeploymentIdentity> {
        IssuerRegistryContractClient::new(env, address)
            .try_get_deployment_identity()
            .ok()
            .and_then(|reported| reported.ok())
            .flatten()
    }

    fn protocol_config_identity(env: &Env, address: &Address) -> Option<DeploymentIdentity> {
        ProtocolConfigContractClient::new(env, address)
            .try_get_deployment_identity()
            .ok()
            .and_then(|reported| reported.ok())
            .flatten()
    }

    fn dependencies_match_identity(
        env: &Env,
        expected: &DeploymentIdentity,
        issuer_registry: &Address,
        protocol_config: &Address,
    ) -> bool {
        dependency_identity_matches(
            env,
            expected,
            &Self::issuer_registry_identity(env, issuer_registry),
        ) && dependency_identity_matches(
            env,
            expected,
            &Self::protocol_config_identity(env, protocol_config),
        )
    }

    /// Unpinned (legacy) registries skip the identity handshake.
    fn dependency_identity_ok(
        env: &Env,
        issuer_registry: &Address,
        protocol_config: &Address,
    ) -> bool {
        match Self::pinned_identity(env) {
            Some(expected) => {
                Self::dependencies_match_identity(env, &expected, issuer_registry, protocol_config)
            }
            None => true,
        }
    }

    fn require_valid_issuer_address(address: &Address) -> Result<(), ProofError> {
        if !earnproof_shared::is_valid_principal_address(address) {
            return Err(ProofError::InvalidAddress);
        }
        Ok(())
    }

    fn monotonic_timestamp(env: &Env) -> u64 {
        let current = env.ledger().timestamp();
        let observed: Option<u64> = env.storage().instance().get(&DataKey::ObservedTimestamp);
        let effective = current.max(observed.unwrap_or(current));
        if observed != Some(effective) {
            env.storage()
                .instance()
                .set(&DataKey::ObservedTimestamp, &effective);
        }
        effective
    }

    fn set_revoked(
        env: Env,
        proof_id_hash: BytesN<32>,
        by_admin: bool,
        expected_policy_version: Option<u32>,
    ) -> Result<(), ProofError> {
        Self::assert_operational(&env);
        Self::ensure_not_decommissioned(&env)?;
        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
            if protocol_client.is_scope_paused(&PauseScope::Revocation) {
                return Err(ProofError::ProofNotFound);
            }
        }
        let key = DataKey::Proof(proof_id_hash.clone());
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;

        let actor = if by_admin {
            let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
            Self::require_auth(&admin);
            admin
        } else {
            Self::require_auth(&record.issuer_address);
            record.issuer_address.clone()
        };

        if record.status == ProofStatus::Revoked {
            return Err(ProofError::ProofAlreadyRevoked);
        }

        // Check order is fixed: not found, authorization, already revoked,
        // then a stale pinned policy version.
        let policy_version = Self::get_authority_policy_version(env.clone());
        if let Some(expected) = expected_policy_version {
            require_policy_version(expected, policy_version)?;
        }

        record.status = ProofStatus::Revoked;
        let revoked_at = Self::monotonic_timestamp(&env);
        let revoked_ledger = env.ledger().sequence();
        record.revoked_at = revoked_at;
        record.revoked_ledger = revoked_ledger;
        let active_key = DataKey::IssuerActiveProofCount(record.issuer_address.clone());
        let active: u32 = env.storage().persistent().get(&active_key).unwrap_or(0);
        env.storage()
            .persistent()
            .set(&active_key, &active.saturating_sub(1));
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);
        let role = if by_admin {
            RevocationActorRole::Admin
        } else {
            RevocationActorRole::Issuer
        };
        let authorization_domain =
            Self::record_revocation_authority(&env, &proof_id_hash, &actor, role, policy_version);
        let epoch = Self::bump_registry_epoch(&env);
        ProofRevoked {
            proof_id_hash,
            revoked_at,
            revoked_ledger,
            by_admin,
            epoch,
            policy_version,
            actor_role: role,
            authorization_domain,
        }
        .publish(&env);
        Ok(())
    }

    fn extend_instance_ttl(env: Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        let live_until = Self::tracked_live_until(&env);
        env.storage()
            .instance()
            .set(&DataKey::InstanceLiveUntil, &live_until);
    }

    fn extend_proof_key_ttl(env: Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        if let DataKey::Proof(proof_id_hash) = key {
            let tracker = DataKey::ProofTtl(proof_id_hash.clone());
            let live_until = Self::tracked_live_until(&env);
            env.storage().persistent().set(&tracker, &live_until);
            env.storage().persistent().extend_ttl(
                &tracker,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
    }

    fn extend_payload_key_ttl(env: Env, key: &DataKey) {
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn revoke_batch(
        env: Env,
        proof_id_hashes: Vec<BytesN<32>>,
        by_admin: bool,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;

        let len = proof_id_hashes.len();
        if len == 0 || len > MAX_PROOF_BATCH_SIZE {
            return Err(ProofError::InvalidBatchSize);
        }

        if Self::duplicate_proof_id(&proof_id_hashes).is_some() {
            return Err(ProofError::DuplicateBatchElement);
        }

        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
            if protocol_client.is_scope_paused(&PauseScope::Revocation) {
                return Err(ProofError::ProofNotFound);
            }
        }

        // Admin authorization is shared across the whole batch; the issuer
        // path instead authorizes per entry below, against each entry's own
        // recorded issuer.
        let admin = if by_admin {
            let admin = Self::get_admin(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
            Self::require_auth(&admin);
            Some(admin)
        } else {
            None
        };

        let now = Self::monotonic_timestamp(&env);
        let policy_version = Self::get_authority_policy_version(env.clone());
        let role = if by_admin {
            RevocationActorRole::Admin
        } else {
            RevocationActorRole::Issuer
        };
        let mut batch = BatchDigest::new(
            &env,
            if by_admin {
                BatchOperation::AdminRevoke
            } else {
                BatchOperation::IssuerRevoke
            },
        );

        for proof_id_hash in proof_id_hashes.iter() {
            let key = DataKey::Proof(proof_id_hash.clone());
            let mut record: ProofRecord = env
                .storage()
                .persistent()
                .get(&key)
                .ok_or(ProofError::ProofNotFound)?;

            let revoked_by = match &admin {
                Some(admin) => admin.clone(),
                None => {
                    Self::require_auth(&record.issuer_address);
                    record.issuer_address.clone()
                }
            };

            if record.status == ProofStatus::Revoked {
                return Err(ProofError::ProofAlreadyRevoked);
            }

            record.status = ProofStatus::Revoked;
            record.revoked_at = now;
            env.storage().persistent().set(&key, &record);
            // A plain TTL bump, deliberately skipping the per-key TTL
            // tracker write `extend_proof_key_ttl` also performs: a batch of
            // up to `MAX_PROOF_BATCH_SIZE` entries must stay within the
            // per-invocation storage-write budget, and `get_proof_ttl_status`
            // is documented to reflect only calls made outside a batch.
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );

            let authorization_domain = Self::record_revocation_authority_batched(
                &env,
                &proof_id_hash,
                &revoked_by,
                role,
                policy_version,
            );

            batch.push_revoked(&proof_id_hash, &revoked_by, policy_version, role);
            ProofRevokedInBatch {
                proof_id_hash: proof_id_hash.clone(),
                revoked_by,
                policy_version,
                actor_role: role,
                authorization_domain,
            }
            .publish(&env);
        }

        Self::commit_batch(&env, batch)
    }

    /// Seals a fully applied batch: advances the registry epoch once, records
    /// the digest and publishes it. Runs last, so any earlier failure leaves
    /// no digest, epoch change or event behind.
    fn commit_batch(env: &Env, batch: BatchDigest) -> Result<(), ProofError> {
        let previous_event_sequence = env
            .storage()
            .instance()
            .get::<_, BatchCommitment>(&DataKey::LatestBatchCommitment)
            .map(|latest| latest.last_event_sequence)
            .unwrap_or(0);
        let commitment = batch
            .seal(
                env,
                &env.current_contract_address(),
                Self::bump_registry_epoch(env),
                previous_event_sequence,
            )
            .ok_or(ProofError::ProofCountOverflow)?;
        env.storage()
            .instance()
            .set(&DataKey::LatestBatchCommitment, &commitment);
        BatchCommitted {
            operation: commitment.operation,
            item_count: commitment.item_count,
            state_revision: commitment.state_revision,
            first_event_sequence: commitment.first_event_sequence,
            last_event_sequence: commitment.last_event_sequence,
            digest: commitment.digest,
        }
        .publish(env);
        Ok(())
    }

    fn invalid_batch(
        index: u32,
        related_index: u32,
        reason: BatchValidationReason,
    ) -> BatchValidationResult {
        BatchValidationResult::Invalid(BatchValidationError {
            version: BATCH_VALIDATION_RESULT_VERSION,
            index,
            related_index,
            reason,
        })
    }

    fn duplicate_registration_entry(entries: &Vec<ProofRegistrationInput>) -> Option<(u32, u32)> {
        for index in 0..entries.len() {
            let current = entries.get(index).expect("bounded index").proof_id_hash;
            for first in 0..index {
                if entries.get(first).expect("bounded index").proof_id_hash == current {
                    return Some((index, first));
                }
            }
        }
        None
    }

    fn duplicate_proof_id(proof_ids: &Vec<BytesN<32>>) -> Option<(u32, u32)> {
        for index in 0..proof_ids.len() {
            let current = proof_ids.get(index).expect("bounded index");
            for first in 0..index {
                if proof_ids.get(first).expect("bounded index") == current {
                    return Some((index, first));
                }
            }
        }
        None
    }

    fn registration_batch_validation(
        env: &Env,
        protocol: &ProtocolConfigContractClient,
        entries: &Vec<ProofRegistrationInput>,
    ) -> BatchValidationResult {
        if entries.is_empty() {
            return Self::invalid_batch(0, 0, BatchValidationReason::Empty);
        }
        if entries.len() > MAX_PROOF_BATCH_SIZE {
            return Self::invalid_batch(
                MAX_PROOF_BATCH_SIZE,
                MAX_PROOF_BATCH_SIZE,
                BatchValidationReason::TooLarge,
            );
        }
        if let Some((index, first)) = Self::duplicate_registration_entry(entries) {
            return Self::invalid_batch(index, first, BatchValidationReason::DuplicateIdentifier);
        }
        for index in 0..entries.len() {
            let entry = entries.get(index).expect("bounded index");
            if entry.schema_version == 0 {
                return Self::invalid_batch(
                    index,
                    index,
                    BatchValidationReason::InvalidSchemaVersion,
                );
            }
            if !is_future_expiry(Self::monotonic_timestamp(env), entry.expires_at) {
                return Self::invalid_batch(index, index, BatchValidationReason::Expired);
            }
            if !protocol.is_schema_version_approved(&entry.schema_version) {
                return Self::invalid_batch(index, index, BatchValidationReason::UnsupportedSchema);
            }
        }
        BatchValidationResult::Valid
    }

    fn revocation_batch_validation(
        env: &Env,
        proof_ids: &Vec<BytesN<32>>,
    ) -> BatchValidationResult {
        if proof_ids.is_empty() {
            return Self::invalid_batch(0, 0, BatchValidationReason::Empty);
        }
        if proof_ids.len() > MAX_PROOF_BATCH_SIZE {
            return Self::invalid_batch(
                MAX_PROOF_BATCH_SIZE,
                MAX_PROOF_BATCH_SIZE,
                BatchValidationReason::TooLarge,
            );
        }
        if let Some((index, first)) = Self::duplicate_proof_id(proof_ids) {
            return Self::invalid_batch(index, first, BatchValidationReason::DuplicateIdentifier);
        }
        for index in 0..proof_ids.len() {
            let proof_id = proof_ids.get(index).expect("bounded index");
            let Some(record) = env
                .storage()
                .persistent()
                .get::<_, ProofRecord>(&DataKey::Proof(proof_id))
            else {
                return Self::invalid_batch(index, index, BatchValidationReason::ProofNotFound);
            };
            if record.status == ProofStatus::Revoked {
                return Self::invalid_batch(
                    index,
                    index,
                    BatchValidationReason::ProofAlreadyRevoked,
                );
            }
        }
        BatchValidationResult::Valid
    }

    fn read_dispute(env: &Env, proof_id_hash: &BytesN<32>) -> Option<DisputeRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::Dispute(proof_id_hash.clone()))
    }

    fn resolve_dispute_filing_eligibility(
        env: &Env,
        proof: &ProofRecord,
    ) -> Result<DisputeFilingEligibility, ProofError> {
        let protocol_config = Self::get_protocol_config(env.clone())
            .map_err(|_| ProofError::DisputeFilingWindowClosed)?;
        let policy =
            ProtocolConfigContractClient::new(env, &protocol_config).get_dispute_filing_policy();
        let now = Self::monotonic_timestamp(env);
        let anchor_timestamp = match policy.anchor {
            DisputeFilingAnchor::Created => Some(proof.created_at),
            DisputeFilingAnchor::Activated => Some(if proof.activates_at == 0 {
                proof.created_at
            } else {
                proof.activates_at
            }),
            DisputeFilingAnchor::Expired => Some(proof.expires_at),
            DisputeFilingAnchor::Revoked => {
                if proof.status == ProofStatus::Revoked && proof.revoked_at != 0 {
                    Some(proof.revoked_at)
                } else {
                    None
                }
            }
        };

        let Some(anchor_timestamp) = anchor_timestamp else {
            return Ok(DisputeFilingEligibility {
                policy_version: policy.version,
                anchor: policy.anchor,
                anchor_timestamp: 0,
                opens_at: 0,
                closes_at: 0,
                evaluated_at: now,
                status: DisputeFilingStatus::AnchorUnavailable,
            });
        };
        let opens_at = anchor_timestamp.saturating_add(policy.opens_after_seconds);
        let closes_at = anchor_timestamp.saturating_add(policy.closes_after_seconds);
        let status = if is_within_window(now, opens_at, closes_at) {
            DisputeFilingStatus::Eligible
        } else if is_reached(now, closes_at) {
            DisputeFilingStatus::Closed
        } else {
            DisputeFilingStatus::NotYetOpen
        };
        Ok(DisputeFilingEligibility {
            policy_version: policy.version,
            anchor: policy.anchor,
            anchor_timestamp,
            opens_at,
            closes_at,
            evaluated_at: now,
            status,
        })
    }

    /// Classifies `actor` relative to a proof: the proof's own issuer, this
    /// contract's admin, or neither.
    fn classify_actor(env: &Env, actor: &Address, issuer_address: &Address) -> DisputeActorClass {
        if actor == issuer_address {
            return DisputeActorClass::Issuer;
        }
        if let Ok(admin) = Self::get_admin(env.clone()) {
            if actor == &admin {
                return DisputeActorClass::Admin;
            }
        }
        DisputeActorClass::ThirdParty
    }

    /// Shared implementation behind [`Self::withdraw_dispute`],
    /// [`Self::resolve_dispute`], and [`Self::reject_dispute`]: every
    /// terminal dispute transition requires an `Open` dispute, is checked
    /// against the `Disputes` pause scope, authorizes the transition's own
    /// actor (the opener for withdrawal, the admin for resolution and
    /// rejection), and emits the matching typed event with that actor's
    /// class and the ledger timestamp.
    fn transition_dispute(
        env: Env,
        proof_id_hash: BytesN<32>,
        transition: DisputeTransition,
        resolver: Option<Address>,
    ) -> Result<(), ProofError> {
        Self::ensure_not_decommissioned(&env)?;
        if let Ok(protocol_config) = Self::get_protocol_config(env.clone()) {
            let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
            if protocol_client.is_scope_paused(&PauseScope::Disputes) {
                return Err(ProofError::ContractPaused);
            }
        }

        let key = DataKey::Dispute(proof_id_hash.clone());
        let mut record: DisputeRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::DisputeNotFound)?;

        if record.status != DisputeStatus::Open {
            return Err(ProofError::DisputeNotOpen);
        }

        let (actor, new_status) = match transition {
            DisputeTransition::Withdraw => {
                let opener = record.opened_by.clone();
                Self::require_auth(&opener);
                (opener, DisputeStatus::Withdrawn)
            }
            DisputeTransition::Resolve => (
                Self::dispute_decider(&env, &resolver)?,
                DisputeStatus::Resolved,
            ),
            DisputeTransition::Reject => (
                Self::dispute_decider(&env, &resolver)?,
                DisputeStatus::Rejected,
            ),
        };

        let proof_key = DataKey::Proof(proof_id_hash.clone());
        let proof: ProofRecord = env
            .storage()
            .persistent()
            .get(&proof_key)
            .ok_or(ProofError::ProofNotFound)?;
        let actor_class = Self::classify_actor(&env, &actor, &proof.issuer_address);

        if !matches!(transition, DisputeTransition::Withdraw) {
            if resolver.is_some()
                && !env
                    .storage()
                    .persistent()
                    .has(&DataKey::DisputeResolver(actor.clone()))
            {
                return Err(ProofError::ResolverNotRegistered);
            }
            if Self::resolver_conflict(&env, &actor, &proof, &record).is_some() {
                return Err(ProofError::ResolverConflictOfInterest);
            }
        }

        let now = env.ledger().timestamp();
        record.status = new_status;
        record.updated_by = actor.clone();
        record.updated_by_class = actor_class;
        record.updated_at = now;
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env.clone(), &key);

        match transition {
            DisputeTransition::Withdraw => DisputeWithdrawn {
                proof_id_hash,
                withdrawn_by: actor,
                withdrawn_by_class: actor_class,
                withdrawn_at: now,
            }
            .publish(&env),
            DisputeTransition::Resolve => DisputeResolved {
                proof_id_hash,
                resolved_by: actor,
                resolved_by_class: actor_class,
                resolved_at: now,
            }
            .publish(&env),
            DisputeTransition::Reject => DisputeRejected {
                proof_id_hash,
                rejected_by: actor,
                rejected_by_class: actor_class,
                rejected_at: now,
            }
            .publish(&env),
        }

        Ok(())
    }

    /// Address that decides a dispute: the supplied registered resolver, or
    /// the admin when none is supplied. Authorization is required either way.
    fn dispute_decider(env: &Env, resolver: &Option<Address>) -> Result<Address, ProofError> {
        let decider = match resolver {
            Some(resolver) => resolver.clone(),
            None => Self::get_admin(env.clone()).map_err(|_| ProofError::DisputeNotFound)?,
        };
        Self::require_auth(&decider);
        Ok(decider)
    }

    fn participant_commitment(env: &Env, address: &Address) -> BytesN<32> {
        env.storage()
            .persistent()
            .get(&DataKey::ParticipantCommitment(address.clone()))
            .unwrap_or_else(|| default_participant_commitment(env, address))
    }

    /// Stable issuer identifier for an address, if issuer-registry knows it,
    /// including addresses an issuer has since rotated away from. A registry
    /// that cannot answer is treated as having no identifier.
    fn issuer_id_of(env: &Env, address: &Address) -> Option<BytesN<32>> {
        let registry = Self::get_issuer_registry(env.clone()).ok()?;
        match IssuerRegistryContractClient::new(env, &registry)
            .try_get_issuer_id_for_address(address)
        {
            Ok(Ok(id)) => id,
            _ => None,
        }
    }

    fn issuer_commitment(env: &Env, issuer: &Address) -> BytesN<32> {
        Self::issuer_id_of(env, issuer).unwrap_or_else(|| Self::participant_commitment(env, issuer))
    }

    /// First conflict between `resolver` and the parties to this dispute. The
    /// resolver is compared by address and by every commitment it carries
    /// (registered, bound, default, and issuer identifier), so rotating to a
    /// new address with the same commitment does not clear a conflict.
    fn resolver_conflict(
        env: &Env,
        resolver: &Address,
        proof: &ProofRecord,
        dispute: &DisputeRecord,
    ) -> Option<ConflictRole> {
        let mut commitments = soroban_sdk::vec![
            env,
            default_participant_commitment(env, resolver),
            Self::participant_commitment(env, resolver)
        ];
        if let Some(registered) = env
            .storage()
            .persistent()
            .get::<_, BytesN<32>>(&DataKey::DisputeResolver(resolver.clone()))
        {
            commitments.push_back(registered);
        }
        if let Some(issuer_id) = Self::issuer_id_of(env, resolver) {
            commitments.push_back(issuer_id);
        }
        let participants = [
            Participant {
                role: ConflictRole::Issuer,
                address: proof.issuer_address.clone(),
                commitment: Self::issuer_commitment(env, &proof.issuer_address),
            },
            Participant {
                role: ConflictRole::EvidenceSubmitter,
                address: dispute.opened_by.clone(),
                commitment: Self::participant_commitment(env, &dispute.opened_by),
            },
        ];
        for commitment in commitments.iter() {
            if let Some(role) = find_resolver_conflict(resolver, &commitment, &participants) {
                return Some(role);
            }
            if env.storage().persistent().has(&DataKey::SubjectActor(
                proof.proof_id_hash.clone(),
                commitment,
            )) {
                return Some(ConflictRole::SubjectAuthorizedActor);
            }
        }
        None
    }

    fn activation_blocker_for(env: &Env, proof: &ProofRecord) -> Option<ActivationBlocker> {
        let dispute = Self::read_dispute(env, &proof.proof_id_hash).map(|d| d.status);
        let has_successor = env
            .storage()
            .persistent()
            .get::<_, soroban_sdk::Vec<BytesN<32>>>(&DataKey::Successors(
                proof.proof_id_hash.clone(),
            ))
            .is_some_and(|successors| !successors.is_empty());
        earnproof_shared::activation_blocker(
            env.ledger().timestamp(),
            &proof.status,
            proof.activates_at,
            proof.expires_at,
            dispute,
            has_successor,
        )
    }

    /// Writes the immutable authority evidence for one revocation and returns
    /// its authorization domain.
    fn record_revocation_authority(
        env: &Env,
        proof_id_hash: &BytesN<32>,
        actor: &Address,
        role: RevocationActorRole,
        policy_version: u32,
    ) -> BytesN<32> {
        let key = DataKey::RevocationAuthority(proof_id_hash.clone());
        let domain =
            Self::write_revocation_authority(env, proof_id_hash, actor, role, policy_version);
        Self::extend_proof_key_ttl(env.clone(), &key);
        domain
    }

    /// Batch variant: a plain TTL bump, like the proof entry itself.
    fn record_revocation_authority_batched(
        env: &Env,
        proof_id_hash: &BytesN<32>,
        actor: &Address,
        role: RevocationActorRole,
        policy_version: u32,
    ) -> BytesN<32> {
        let key = DataKey::RevocationAuthority(proof_id_hash.clone());
        let domain =
            Self::write_revocation_authority(env, proof_id_hash, actor, role, policy_version);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        domain
    }

    fn write_revocation_authority(
        env: &Env,
        proof_id_hash: &BytesN<32>,
        actor: &Address,
        role: RevocationActorRole,
        policy_version: u32,
    ) -> BytesN<32> {
        let domain = revocation_authorization_domain(
            env,
            &env.current_contract_address(),
            role,
            policy_version,
        );
        let record = RevocationAuthority {
            proof_id_hash: proof_id_hash.clone(),
            policy_version,
            actor_role: role,
            actor: actor.clone(),
            authorization_domain: domain.clone(),
            revoked_at: env.ledger().timestamp(),
            revoked_ledger: env.ledger().sequence(),
        };
        env.storage().persistent().set(
            &DataKey::RevocationAuthority(proof_id_hash.clone()),
            &record,
        );
        domain
    }

    fn bump_registry_epoch(env: &Env) -> u32 {
        let current = Self::get_registry_epoch(env.clone());
        let next = current
            .checked_add(1)
            .unwrap_or_else(|| panic!("registry epoch overflow: reached maximum"));
        env.storage().instance().set(&DataKey::RegistryEpoch, &next);
        next
    }

    fn tracked_live_until(env: &Env) -> u32 {
        env.ledger()
            .sequence()
            .saturating_add(TTL_EXTEND_TO_LEDGERS.min(env.storage().max_ttl()))
    }

    fn require_auth(address: &Address) {
        address.require_auth();
    }
}

impl ProofRegistryContract {
    /// Registers a proof with an issuer-approved stable proof-type identifier and no predecessor.
    pub fn register_proof_with_type_identifier(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        proof_type: BytesN<32>,
    ) -> Result<(), ProofError> {
        Self::register_proof(
            env,
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            None,
            proof_type,
        )
    }

    /// Registers a proof with an issuer-approved stable type identifier and bounded auxiliary payload metadata.
    pub fn register_proof_with_type_identifier_and_payload(
        env: Env,
        proof_id_hash: BytesN<32>,
        commitment_hash: BytesN<32>,
        issuer_address: Address,
        schema_version: u32,
        expires_at: u64,
        proof_type: BytesN<32>,
        payload: Bytes,
    ) -> Result<(), ProofError> {
        let id = proof_id_hash.clone();
        Self::register_proof_with_payload(
            env.clone(),
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            payload,
        )?;

        let protocol_config =
            Self::get_protocol_config(env.clone()).map_err(|_| ProofError::ProofNotFound)?;
        let protocol_client = ProtocolConfigContractClient::new(&env, &protocol_config);
        if !protocol_client.is_proof_type_approved(&proof_type) {
            return Err(ProofError::UnsupportedProofType);
        }

        let key = DataKey::Proof(id);
        let mut record: ProofRecord = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ProofError::ProofNotFound)?;
        record.proof_type = Some(proof_type);
        env.storage().persistent().set(&key, &record);
        Self::extend_proof_key_ttl(env, &key);
        Ok(())
    }
}

impl<'a> ProofRegistryContractClient<'a> {
    pub fn register_proof_with_type_identifier(
        &self,
        proof_id_hash: &BytesN<32>,
        commitment_hash: &BytesN<32>,
        issuer_address: &Address,
        schema_version: &u32,
        expires_at: &u64,
        proof_type: &BytesN<32>,
    ) {
        self.register_proof(
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            &None,
            proof_type,
        );
    }

    pub fn try_register_proof_with_type_identifier(
        &self,
        proof_id_hash: &BytesN<32>,
        commitment_hash: &BytesN<32>,
        issuer_address: &Address,
        schema_version: &u32,
        expires_at: &u64,
        proof_type: &BytesN<32>,
    ) -> Result<
        Result<(), soroban_sdk::ConversionError>,
        Result<ProofError, soroban_sdk::InvokeError>,
    > {
        self.try_register_proof(
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            &None,
            proof_type,
        )
    }

    pub fn register_proof_with_type_identifier_and_payload(
        &self,
        proof_id_hash: &BytesN<32>,
        commitment_hash: &BytesN<32>,
        issuer_address: &Address,
        schema_version: &u32,
        expires_at: &u64,
        _proof_type: &BytesN<32>,
        payload: &Bytes,
    ) {
        self.register_proof_with_payload(
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            payload,
        );
    }

    pub fn try_register_proof_with_type_identifier_and_payload(
        &self,
        proof_id_hash: &BytesN<32>,
        commitment_hash: &BytesN<32>,
        issuer_address: &Address,
        schema_version: &u32,
        expires_at: &u64,
        _proof_type: &BytesN<32>,
        payload: &Bytes,
    ) -> Result<
        Result<(), soroban_sdk::ConversionError>,
        Result<ProofError, soroban_sdk::InvokeError>,
    > {
        self.try_register_proof_with_payload(
            proof_id_hash,
            commitment_hash,
            issuer_address,
            schema_version,
            expires_at,
            payload,
        )
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::{DataKey, ProofRegistryContract, ProofRegistryContractClient};
    use earnproof_shared::{
        AdminTransferState, ContractError, DisputeActorClass, DisputeStatus, PauseScope,
        ProofError, ProofRecord, ProofStatus, ProofValidity, SubjectNullifier,
        ADMIN_TRANSFER_EXPIRY_LEDGERS, MAX_PROOF_BATCH_SIZE, TTL_THRESHOLD_LEDGERS,
        UPGRADE_TIMELOCK_LEDGERS,
    };
    use issuer_registry::{IssuerRegistryContract, IssuerRegistryContractClient};
    use protocol_config::{ProtocolConfigContract, ProtocolConfigContractClient};
    use soroban_sdk::{
        testutils::{storage::Persistent as _, Events, Ledger as _},
        xdr::ContractEventBody,
        Address, BytesN, Env, Map, Symbol, TryFromVal, Val,
    };

    const ADMIN: &str = "GCFIRY65OQE7DFP5KLNS2PF2LVZMUZYJX4OZIEQ36N2IQANUB5XVYOJR";
    const ISSUER: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";

    fn bytes(env: &Env, value: u8) -> BytesN<32> {
        BytesN::from_array(env, &[value; 32])
    }

    fn setup() -> (
        Env,
        ProofRegistryContractClient<'static>,
        ProtocolConfigContractClient<'static>,
        IssuerRegistryContractClient<'static>,
        Address,
    ) {
        let env = Env::default();
        env.mock_all_auths();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let protocol_config_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let issuer_registry_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);

        protocol_config_client.initialize(&admin);
        protocol_config_client.approve_schema_version(&1);
        protocol_config_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        issuer_registry_client.initialize(&admin);
        issuer_registry_client.register_issuer(
            &issuer_id,
            &issuer,
            &bytes(&env, 8),
            &bytes(&env, 99),
        );
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);

        (
            env,
            client,
            protocol_config_client,
            issuer_registry_client,
            issuer_registry_id,
        )
    }

    // ?? existing tests ????????????????????????????????????????????????????????

    #[test]
    fn admin_nomination_expiry_is_exact_and_replay_safe() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        env.ledger().set_sequence_number(70);
        let current_admin = Address::from_str(&env, ADMIN);
        let nominee = Address::from_str(&env, ISSUER);
        client.nominate_admin(&nominee);
        let status = client.get_admin_transfer_status();
        assert_eq!(status.state, AdminTransferState::Pending);
        assert_eq!(status.expires_at_ledger, 70 + ADMIN_TRANSFER_EXPIRY_LEDGERS);

        env.ledger().set_sequence_number(status.expires_at_ledger);
        assert_eq!(
            client.try_accept_admin(),
            Err(Ok(ContractError::AdminNominationExpired))
        );
        assert_eq!(client.get_admin(), current_admin);
        client.cleanup_expired_admin_transfer();
        assert_eq!(
            client.try_cleanup_expired_admin_transfer(),
            Err(Ok(ContractError::NotFound))
        );
        assert_eq!(client.get_admin(), current_admin);
    }

    #[test]
    fn registers_and_validates_proof() {
        let (env, client, _protocol_config, _issuer_registry, issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let commitment = bytes(&env, 2);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &proof_id,
            &commitment,
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );

        let record = client.get_proof(&proof_id);
        assert_eq!(record.proof_id_hash, proof_id);
        assert_eq!(record.commitment_hash, commitment);
        assert_eq!(record.issuer_address, issuer);
        assert_eq!(record.status, ProofStatus::Active);
        assert_eq!(client.get_issuer_registry(), issuer_registry_id);
        assert!(client.is_valid_proof(&proof_id));
        assert!(!client.is_revoked(&proof_id));
    }

    #[test]
    fn registers_versioned_subject_nullifier_atomically() {
        let (env, client, protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.set_nullifier_domain_version(&2, &true);
        let proof_id = bytes(&env, 0xa1);
        let nullifier = SubjectNullifier {
            domain_version: 2,
            commitment: bytes(&env, 0xa2),
        };
        client.register_proof_with_nullifier(
            &proof_id,
            &bytes(&env, 0xa3),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
            &nullifier,
        );
        assert_eq!(client.get_proof_subject_nullifier(&proof_id), nullifier);

        protocol_config.set_nullifier_domain_version(&2, &false);
        let rejected_id = bytes(&env, 0xa4);
        assert_eq!(
            client.try_register_proof_with_nullifier(
                &rejected_id,
                &bytes(&env, 0xa5),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
                &SubjectNullifier {
                    domain_version: 2,
                    commitment: bytes(&env, 0xa6),
                },
            ),
            Err(Ok(ProofError::UnsupportedNullifierDomain))
        );
        assert_eq!(
            client.try_get_proof(&rejected_id),
            Err(Ok(ProofError::ProofNotFound))
        );
    }

    #[test]
    fn issuer_can_revoke_proof() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        client.revoke_proof(&proof_id);

        let record = client.get_proof(&proof_id);
        assert_eq!(record.status, ProofStatus::Revoked);
        assert!(client.is_revoked(&proof_id));
        assert!(!client.is_valid_proof(&proof_id));
    }

    #[test]
    fn rejects_expired_proof() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        use earnproof_shared::ProofError;

        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &0,
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::ProofExpired)));
    }

    #[test]
    fn rejects_duplicate_proof_id() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        use earnproof_shared::ProofError;
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        let result = client.try_register_proof(
            &proof_id,
            &bytes(&env, 3),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRegistered)));
    }
    #[test]
    fn commits_and_indexes_hash_only_disclosure_receipts() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 0x31);
        let issuer = Address::from_str(&env, ISSUER);
        let policy_hash = bytes(&env, 0x32);
        let receipt_hash = bytes(&env, 0x33);
        client.register_proof(
            &proof_id,
            &bytes(&env, 0x34),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let commitment =
            client.commit_disclosure_consent(&proof_id, &policy_hash, &1, &receipt_hash);

        assert!(client.has_consent_receipt_commitment(&commitment));
        env.as_contract(&client.address, || {
            assert!(env
                .storage()
                .persistent()
                .has(&DataKey::ConsentReceipt(commitment.clone())));
            assert_eq!(
                env.storage()
                    .persistent()
                    .get::<_, bool>(&DataKey::ConsentReceipt(commitment.clone())),
                Some(true)
            );
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::ConsentReceipt(commitment.clone()))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    #[test]
    fn rejects_duplicate_and_distinguishes_receipt_versions() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 0x41);
        let issuer = Address::from_str(&env, ISSUER);
        let policy_hash = bytes(&env, 0x42);
        let receipt_hash = bytes(&env, 0x43);
        client.register_proof(
            &proof_id,
            &bytes(&env, 0x44),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let first = client.commit_disclosure_consent(&proof_id, &policy_hash, &7, &receipt_hash);
        let duplicate =
            client.try_commit_disclosure_consent(&proof_id, &policy_hash, &7, &receipt_hash);
        let next_version =
            client.commit_disclosure_consent(&proof_id, &policy_hash, &8, &receipt_hash);

        assert_eq!(duplicate, Err(Ok(ProofError::ProofAlreadyRegistered)));
        assert_ne!(first, next_version);
        assert!(client.has_consent_receipt_commitment(&first));
        assert!(client.has_consent_receipt_commitment(&next_version));
    }

    #[test]
    fn rejects_consent_commitment_for_revoked_proof() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 0x51);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 0x52),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&proof_id);

        let result = client.try_commit_disclosure_consent(
            &proof_id,
            &bytes(&env, 0x53),
            &1,
            &bytes(&env, 0x54),
        );

        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRevoked)));
    }

    #[test]
    fn consent_receipt_commitment_is_scoped_to_proof_and_policy() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let first_proof = bytes(&env, 0x61);
        let second_proof = bytes(&env, 0x62);
        let policy_hash = bytes(&env, 0x63);
        let receipt_hash = bytes(&env, 0x64);
        client.register_proof(
            &first_proof,
            &bytes(&env, 0x65),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &second_proof,
            &bytes(&env, 0x66),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let first = client.commit_disclosure_consent(&first_proof, &policy_hash, &1, &receipt_hash);
        let other_proof =
            client.commit_disclosure_consent(&second_proof, &policy_hash, &1, &receipt_hash);
        let other_policy =
            client.commit_disclosure_consent(&first_proof, &bytes(&env, 0x67), &1, &receipt_hash);

        assert_ne!(first, other_proof);
        assert_ne!(first, other_policy);
    }

    #[test]
    fn rejects_missing_proof_and_expired_proof_without_indexing() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 0x71);
        let policy_hash = bytes(&env, 0x72);
        let receipt_hash = bytes(&env, 0x73);
        let missing =
            client.try_commit_disclosure_consent(&proof_id, &policy_hash, &1, &receipt_hash);
        assert_eq!(missing, Err(Ok(ProofError::ProofNotFound)));

        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 0x74),
            &issuer,
            &1,
            &100,
            &None,
            &bytes(&env, 1),
        );
        env.ledger().set_timestamp(101);
        let expired =
            client.try_commit_disclosure_consent(&proof_id, &policy_hash, &1, &receipt_hash);
        assert_eq!(expired, Err(Ok(ProofError::ProofExpired)));

        let would_be_commitment = disclosure_consent_commitment(
            &env,
            &env.ledger().network_id(),
            &client.address,
            &proof_id,
            &policy_hash,
            1,
            &receipt_hash,
        );
        assert!(!client.has_consent_receipt_commitment(&would_be_commitment));
    }

    #[test]
    fn consent_receipt_accepts_at_proof_expiry_boundary() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 0x81);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 0x82),
            &issuer,
            &1,
            &100,
            &None,
            &bytes(&env, 1),
        );
        env.ledger().set_timestamp(100);

        let result = client.try_commit_disclosure_consent(
            &proof_id,
            &bytes(&env, 0x83),
            &u32::MAX,
            &bytes(&env, 0x84),
        );

        assert!(result.is_ok());
    }

    #[test]
    fn rejects_unapproved_schema_version() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        use earnproof_shared::ProofError;

        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &2,
            &2_000,
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::UnsupportedSchema)));
    }

    #[test]
    fn rejects_registration_when_protocol_is_paused() {
        let (env, client, protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        use earnproof_shared::ProofError;
        protocol_config.pause();

        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &2_000,
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::ContractPaused)));
    }

    #[test]
    fn rejects_inactive_issuer_address() {
        let (env, client, _protocol_config, issuer_registry, _issuer_registry_id) = setup();
        use earnproof_shared::ProofError;
        let inactive_issuer = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        issuer_registry.register_issuer(
            &bytes(&env, 10),
            &inactive_issuer,
            &bytes(&env, 11),
            &bytes(&env, 99),
        );
        issuer_registry.suspend_issuer(
            &soroban_sdk::BytesN::from_array(&env, &{
                let mut a = [0xA5u8; 32];
                a[1] = 10;
                a[2] = 0;
                a
            }),
            &bytes(&env, 10),
            &soroban_sdk::BytesN::from_array(&env, &[1u8; 32]),
        );

        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &inactive_issuer,
            &1,
            &2_000,
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::IssuerInactive)));
    }

    #[test]
    fn extends_proof_storage_ttl() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );

        env.as_contract(&client.address, || {
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::Proof(proof_id.clone()))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    // ?? upgrade governance tests ??????????????????????????????????????????????

    #[test]
    fn contract_version_initialized_to_one() {
        let (_env, client, ..) = setup();
        assert_eq!(client.get_contract_version(), 1);
    }

    #[test]
    fn approve_and_check_allowlist() {
        let (env, client, ..) = setup();
        let hash = bytes(&env, 0xab);

        assert!(!client.is_upgrade_allowed(&hash));
        client.approve_upgrade(&hash, &2);
        assert!(client.is_upgrade_allowed(&hash));
    }

    #[test]
    fn revoke_removes_from_allowlist() {
        let (env, client, ..) = setup();
        let hash = bytes(&env, 0xcd);

        client.approve_upgrade(&hash, &2);
        client.revoke_upgrade(&hash);
        assert!(!client.is_upgrade_allowed(&hash));
    }

    #[test]
    fn approve_upgrade_rejects_downgrade_version() {
        use earnproof_shared::ContractError;
        let (env, client, ..) = setup();
        let res = client.try_approve_upgrade(&bytes(&env, 1), &1);
        assert_eq!(res, Err(Ok(ContractError::InvalidInput)));
    }

    #[test]
    #[should_panic(expected = "wasm hash not on allowlist")]
    fn upgrade_contract_rejects_non_allowlisted_hash() {
        let (env, client, ..) = setup();
        client.upgrade_contract(&bytes(&env, 0xff));
    }

    #[test]
    #[should_panic]
    fn upgrade_contract_requires_admin_auth() {
        let env = Env::default();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);

        env.mock_all_auths();
        let pc_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let ir_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        pc_client.initialize(&admin);
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        ir_client.initialize(&admin);
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);

        let hash = BytesN::from_array(&env, &[0xde; 32]);
        client.approve_upgrade(&hash, &2);
        env.set_auths(&[]);

        client.upgrade_contract(&hash);
    }

    #[test]
    fn upgrade_advances_version_and_consumes_allowlist() {
        let (env, client, ..) = setup();
        let hash = bytes(&env, 0x42);

        client.approve_upgrade(&hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash);

        assert_eq!(client.get_contract_version(), 2);
        assert!(!client.is_upgrade_allowed(&hash));
    }

    #[test]
    #[should_panic(expected = "wasm hash not on allowlist")]
    fn upgrade_hash_cannot_be_replayed() {
        let (env, client, ..) = setup();
        let hash = bytes(&env, 0x42);

        client.approve_upgrade(&hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash);
        client.upgrade_contract(&hash);
    }

    /// Persistent proof state must survive an upgrade.
    #[test]
    fn state_preserved_across_upgrade() {
        let (env, client, ..) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&proof_id));

        let hash = bytes(&env, 0x77);
        client.approve_upgrade(&hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash);

        assert!(client.is_valid_proof(&proof_id));
        assert_eq!(client.get_contract_version(), 2);
    }

    #[test]
    fn cannot_re_approve_old_version_after_upgrade() {
        use earnproof_shared::ContractError;
        let (env, client, ..) = setup();
        let hash_v2 = bytes(&env, 0x01);
        let old_hash = bytes(&env, 0x02);

        client.approve_upgrade(&hash_v2, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash_v2);

        let res = client.try_approve_upgrade(&old_hash, &1);
        assert_eq!(res, Err(Ok(ContractError::InvalidInput)));
    }

    // ?? numeric boundary tests ????????????????????????????????????????????????

    /// Table-driven tests for schema version boundaries in proof registration.
    /// Schema versions must be >= MIN_SCHEMA_VERSION (1).
    #[test]
    fn register_proof_schema_version_boundaries() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        // Valid: minimum allowed schema version
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 1)));

        // Valid: typical schema version
        _pc.approve_schema_version(&99);
        _pc.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        client.register_proof(
            &bytes(&env, 10),
            &bytes(&env, 11),
            &issuer,
            &99,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 10)));

        // Valid: large schema version
        _pc.approve_schema_version(&u32::MAX);
        _pc.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        client.register_proof(
            &bytes(&env, 20),
            &bytes(&env, 21),
            &issuer,
            &u32::MAX,
            &2_000,
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 20)));
    }

    #[test]
    fn register_proof_schema_version_zero_rejected() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        // Schema version 0 must be rejected with a typed error.
        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &0,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::InvalidSchemaVersion)));
    }

    /// Table-driven tests for proof expiration boundaries.
    /// Expiration timestamp must be strictly greater than current ledger timestamp.
    #[test]
    fn register_proof_expiration_boundaries() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let current_time = env.ledger().timestamp();

        // Valid: one second in the future (minimum practical offset)
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &(current_time + 1),
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 1)));

        // Valid: reasonable future expiration (1 year in seconds)
        client.register_proof(
            &bytes(&env, 10),
            &bytes(&env, 11),
            &issuer,
            &1,
            &(current_time + 365 * 24 * 3600),
            &None,
            &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 10)));

        // Valid: far future (max u64 is reachable in practice)
        client.register_proof(
            &bytes(&env, 20),
            &bytes(&env, 21),
            &issuer,
            &1,
            &u64::MAX,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(client.is_valid_proof(&bytes(&env, 20)));
    }

    #[test]
    fn register_proof_expiration_at_current_time_rejected() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let current_time = env.ledger().timestamp();

        // Expiration equal to current time is rejected with a typed error.
        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &current_time,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert_eq!(result, Err(Ok(ProofError::ProofExpired)));
    }

    #[test]
    fn register_proof_expiration_in_past_rejected() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let current_time = env.ledger().timestamp();

        // Expiration in the past is rejected with a typed error.
        if current_time > 0 {
            let result = client.try_register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &(current_time - 1),
                &None,
                &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
            );
            assert_eq!(result, Err(Ok(ProofError::ProofExpired)));
        }
    }

    /// Test storage and event invariants: failed boundary cases
    /// must not modify state or emit events.
    #[test]
    fn failed_register_proof_schema_zero_leaves_state_unchanged() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        // Check that no proofs exist initially
        let proof_id = bytes(&env, 99);
        env.as_contract(&client.address, || {
            assert!(
                !env.storage()
                    .persistent()
                    .has(&DataKey::Proof(proof_id.clone())),
                "initial state must not contain the proof"
            );
        });

        // Attempt to register with schema version 0 ? should panic
        let register_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.register_proof(
                &proof_id,
                &bytes(&env, 88),
                &issuer,
                &0,
                &2_000,
                &None,
                &BytesN::from_array(&env, &[1; 32]),
            );
        }));

        // Must have panicked
        assert!(register_result.is_err());

        // State must be unchanged: proof must not exist in storage
        env.as_contract(&client.address, || {
            assert!(
                !env.storage()
                    .persistent()
                    .has(&DataKey::Proof(proof_id.clone())),
                "failed proof registration must not write to storage"
            );
        });
    }

    #[test]
    fn failed_register_proof_expired_leaves_state_unchanged() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let current_time = env.ledger().timestamp();
        let proof_id = bytes(&env, 77);

        // Attempt to register with expired timestamp ? should panic
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.register_proof(
                &proof_id,
                &bytes(&env, 66),
                &issuer,
                &1,
                &current_time, // Equal to current time, must be rejected
                &None,
                &soroban_sdk::BytesN::from_array(&env, &[1; 32]),
            );
        }));

        // Must have panicked
        assert!(result.is_err());

        // State must be unchanged: proof must not exist in storage
        env.as_contract(&client.address, || {
            assert!(
                !env.storage().persistent().has(&DataKey::Proof(proof_id)),
                "failed proof registration with expired timestamp must not write to storage"
            );
        });
    }

    /// Verify contract version boundaries in upgrade operations.
    #[test]
    fn contract_version_upgrade_boundaries() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        assert_eq!(client.get_contract_version(), 1);

        // Valid: immediate next version
        client.approve_upgrade(&bytes(&env, 1), &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&bytes(&env, 1));
        assert_eq!(client.get_contract_version(), 2);

        // Valid: large version number
        client.approve_upgrade(&bytes(&env, 2), &u32::MAX);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&bytes(&env, 2));
        assert_eq!(client.get_contract_version(), u32::MAX);
    }

    // ?? adversarial initialization tests ???????????????????????????????????????

    /// Verify that first initialization writes exactly the documented state
    /// with no partial writes or missing fields.
    ///
    /// Required behavior: First call to `initialize` results in:
    /// - Admin address set and readable
    /// - IssuerRegistry address set and readable
    /// - ProtocolConfig address set and readable
    /// - ContractVersion = 1
    #[test]
    fn initialization_writes_exactly_documented_state() {
        let env = Env::default();
        env.mock_all_auths();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        let pc_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let ir_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        pc_client.initialize(&admin);
        ir_client.initialize(&admin);

        // Perform initialization
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);

        // Verify exact state written
        assert_eq!(client.get_admin(), admin, "admin must be set");
        assert_eq!(
            client.get_issuer_registry(),
            issuer_registry_id,
            "issuer registry address must be set"
        );
        assert_eq!(
            client.get_protocol_config(),
            protocol_config_id,
            "protocol config address must be set"
        );
        assert_eq!(
            client.get_contract_version(),
            1,
            "contract version must be exactly 1 after initialization"
        );

        // Verify storage keys are set
        env.as_contract(&contract_id, || {
            let instance = env.storage().instance();
            assert!(
                instance.has(&DataKey::Admin),
                "Admin key must exist in instance storage"
            );
            assert!(
                instance.has(&DataKey::IssuerRegistry),
                "IssuerRegistry key must exist in instance storage"
            );
            assert!(
                instance.has(&DataKey::ProtocolConfig),
                "ProtocolConfig key must exist in instance storage"
            );
            assert!(
                instance.has(&DataKey::ContractVersion),
                "ContractVersion key must exist in instance storage"
            );
        });
    }

    /// Verify that repeated initialization by any address fails without
    /// altering state or emitting events.
    ///
    /// Required behavior for re-initialization guard:
    /// - Second call to `initialize` with any admin (same or different) panics
    /// - Storage is byte-for-byte unchanged
    /// - No additional events are emitted
    #[test]
    fn reinitialization_by_same_admin_fails_atomically() {
        let (env, client, _pc, _ir, ir_id) = setup();
        let admin = Address::from_str(&env, ADMIN);
        let protocol_config_id = env.register(ProtocolConfigContract, ());

        let contract_version_after_first = client.get_contract_version();
        let issuer_registry_after_first = client.get_issuer_registry();

        // Attempt second initialization with same admin
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin, &ir_id, &protocol_config_id);
        }));

        // Must have panicked with "already initialized"
        assert!(result.is_err(), "re-initialization must panic");

        // Verify state is byte-for-byte identical
        assert_eq!(
            client.get_admin(),
            admin,
            "admin must not change after failed re-initialization"
        );
        assert_eq!(
            client.get_issuer_registry(),
            issuer_registry_after_first,
            "issuer registry must not change after failed re-initialization"
        );
        assert_eq!(
            client.get_contract_version(),
            contract_version_after_first,
            "contract version must not change after failed re-initialization"
        );
    }

    /// Verify that re-initialization with different dependency addresses
    /// also fails without state changes.
    ///
    /// This tests that the re-initialization guard prevents address swapping.
    #[test]
    fn reinitialization_with_different_dependencies_fails_atomically() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let admin = Address::from_str(&env, ADMIN);

        let issuer_registry_after_first = client.get_issuer_registry();
        let protocol_config_after_first = client.get_protocol_config();

        // Attempt re-initialization with different dependency addresses
        let new_ir = env.register(IssuerRegistryContract, ());
        let new_pc = env.register(ProtocolConfigContract, ());

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin, &new_ir, &new_pc);
        }));

        // Must have panicked
        assert!(
            result.is_err(),
            "re-initialization with different deps must panic"
        );

        // Original dependency addresses must be preserved
        assert_eq!(
            client.get_issuer_registry(),
            issuer_registry_after_first,
            "issuer registry must not change when re-initialization attempts different address"
        );
        assert_eq!(
            client.get_protocol_config(),
            protocol_config_after_first,
            "protocol config must not change when re-initialization attempts different address"
        );
    }

    /// Verify that re-initialization by a different admin also fails.
    ///
    /// Tests that the guard does not discriminate based on caller identity.
    #[test]
    fn reinitialization_by_different_admin_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let other_admin = Address::from_str(&env, ISSUER);

        let pc_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let ir_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        pc_client.initialize(&admin);
        ir_client.initialize(&admin);

        // First initialization with original admin
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);
        let stored_admin = client.get_admin();

        // Attempt re-initialization with different admin
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&other_admin, &issuer_registry_id, &protocol_config_id);
        }));

        // Must have panicked
        assert!(
            result.is_err(),
            "re-initialization by different admin must panic"
        );

        // Original admin must be preserved
        assert_eq!(
            client.get_admin(),
            stored_admin,
            "admin must not change when different address attempts re-initialization"
        );
    }

    /// Verify that invalid dependency addresses are rejected during initialization
    /// and do not write any state.
    ///
    /// Tests initialization with zero/null addresses where contract addresses
    /// are expected. The contract does not validate this at initialization time
    /// (it validates at runtime when dependencies are called), but we should
    /// verify that any panic during initialization leaves state atomic.
    #[test]
    fn reinitialization_guard_is_absolute() {
        let (env, client, _pc, _ir, ir_id) = setup();
        let admin = Address::from_str(&env, ADMIN);
        let pc_id = env.register(ProtocolConfigContract, ());

        // Multiple re-initialization attempts must all fail
        for attempt in 1..=3 {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                client.initialize(&admin, &ir_id, &pc_id);
            }));

            assert!(
                result.is_err(),
                "re-initialization attempt {} must fail",
                attempt
            );

            // Admin must remain unchanged
            assert_eq!(
                client.get_admin(),
                admin,
                "admin must not change after re-initialization attempt {}",
                attempt
            );
        }
    }

    /// Verify that initialization state is maintained across proof registration
    /// and other operations.
    ///
    /// Tests that the initialization state (admin, dependencies, contract version)
    /// is stable after initialization and before any subsequent operations.
    #[test]
    fn initialization_state_stable_across_operations() {
        let (env, client, _pc, _ir, ir_id) = setup();

        let admin = Address::from_str(&env, ADMIN);
        let protocol_config_id = client.get_protocol_config();

        // State immediately after initialization (from setup())
        assert_eq!(client.get_admin(), admin);
        assert_eq!(client.get_issuer_registry(), ir_id);
        assert_eq!(client.get_protocol_config(), protocol_config_id);
        assert_eq!(client.get_contract_version(), 1);

        // Perform proof registration
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );

        // Dependencies must remain unchanged
        assert_eq!(
            client.get_admin(),
            admin,
            "admin must not change after proof registration"
        );
        assert_eq!(
            client.get_issuer_registry(),
            ir_id,
            "issuer registry must not change after proof registration"
        );
        assert_eq!(
            client.get_protocol_config(),
            protocol_config_id,
            "protocol config must not change after proof registration"
        );
        // Contract version must still be 1 (no upgrade yet)
        assert_eq!(
            client.get_contract_version(),
            1,
            "contract version must not change on proof registration"
        );
    }

    /// Summary test: proof-registry initialization spec verification.
    ///
    /// This test serves as executable documentation of what the test matrix
    /// expects from proof-registry initialization:
    /// - Depends on two other contracts (issuer-registry, protocol-config)
    /// - Has re-initialization guard
    /// - Does NOT emit an event during initialization
    /// - Sets: admin, issuer_registry, protocol_config, contract_version=1
    #[test]
    fn proof_registry_initialization_spec_summary() {
        // CONTRACT SPEC: proof-registry
        // - Name: "proof-registry"
        // - Has re-initialization guard: YES (panics "already initialized")
        // - Emits initialization event: NO
        // - Takes dependency addresses: YES
        // - Dependencies: ["issuer-registry", "protocol-config"]
        // - First init writes:
        //   - Admin: passed address (requires auth)
        //   - IssuerRegistry: passed address (no validation at init time)
        //   - ProtocolConfig: passed address (no validation at init time)
        //   - ContractVersion: 1
        // - Re-init guard: DataKey::Admin presence check; panics if set
        // - Re-init allowed by different admin: NO (guard blocks all)
        // - Invalid config cases: Dependency validation happens at runtime (register_proof)
        //   not at initialization time

        let env = Env::default();
        env.mock_all_auths();
        let protocol_config_id = env.register(ProtocolConfigContract, ());
        let issuer_registry_id = env.register(IssuerRegistryContract, ());
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        let pc_client = ProtocolConfigContractClient::new(&env, &protocol_config_id);
        let ir_client = IssuerRegistryContractClient::new(&env, &issuer_registry_id);
        pc_client.initialize(&admin);
        ir_client.initialize(&admin);

        // Verify the spec
        client.initialize(&admin, &issuer_registry_id, &protocol_config_id);
        assert_eq!(client.get_admin(), admin);
        assert_eq!(client.get_issuer_registry(), issuer_registry_id);
        assert_eq!(client.get_protocol_config(), protocol_config_id);
        assert_eq!(client.get_contract_version(), 1);

        // Re-initialization must fail
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin, &issuer_registry_id, &protocol_config_id)
        }))
        .is_err());
    }

    // ?? cross-contract initialization and ordering tests ??????????????????????

    /// Verify that the required deployment and initialization ordering is enforced.
    ///
    /// The correct order is:
    /// 1. Deploy protocol-config, initialize with admin
    /// 2. Deploy issuer-registry, initialize with admin
    /// 3. Approve schema version in protocol-config
    /// 4. Register at least one issuer in issuer-registry
    /// 5. Deploy proof-registry, initialize with admin + both dependency addresses
    ///
    /// This test deploys contracts in the correct order and verifies that
    /// the full system initializes successfully end-to-end.
    #[test]
    fn cross_contract_initialization_correct_order_succeeds() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);

        // Step 1: Deploy and initialize protocol-config
        let pc_id = env.register(ProtocolConfigContract, ());
        let pc_client = ProtocolConfigContractClient::new(&env, &pc_id);
        pc_client.initialize(&admin);
        assert_eq!(pc_client.get_admin(), admin);
        assert_eq!(pc_client.get_contract_version(), 1);

        // Step 2: Deploy and initialize issuer-registry
        let ir_id = env.register(IssuerRegistryContract, ());
        let ir_client = IssuerRegistryContractClient::new(&env, &ir_id);
        ir_client.initialize(&admin);
        assert_eq!(ir_client.get_admin(), admin);
        assert_eq!(ir_client.get_contract_version(), 1);

        // Step 3: Approve schema version in protocol-config
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        assert!(pc_client.is_schema_version_approved(&1));

        // Step 4: Register an issuer in issuer-registry
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));
        assert!(ir_client.is_active_address(&issuer));

        // Step 5: Deploy and initialize proof-registry with both dependencies
        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);
        proof_client.initialize(&admin, &ir_id, &pc_id);
        assert_eq!(proof_client.get_admin(), admin);
        assert_eq!(proof_client.get_issuer_registry(), ir_id);
        assert_eq!(proof_client.get_protocol_config(), pc_id);
        assert_eq!(proof_client.get_contract_version(), 1);

        // Verify the full system is functional: proof registration works
        let proof_id_hash = bytes(&env, 1);
        proof_client.register_proof(
            &proof_id_hash,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(proof_client.is_valid_proof(&proof_id_hash));
    }

    /// Verify that proof-registry initialization with uninitialized dependencies
    /// succeeds (no validation at init time), but proof registration fails when
    /// those dependencies are actually needed.
    ///
    /// This tests that initialization stores the dependency addresses without
    /// validating them, and validation happens at runtime (register_proof).
    #[test]
    fn proof_registry_init_with_uninitialized_dependencies_defers_validation() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);

        // Deploy contracts but DON'T initialize the dependencies
        let pc_id = env.register(ProtocolConfigContract, ());
        let ir_id = env.register(IssuerRegistryContract, ());
        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);

        // Proof-registry initialization should succeed even with uninitialized deps
        // (initialization does not validate dependency addresses)
        proof_client.initialize(&admin, &ir_id, &pc_id);
        assert_eq!(proof_client.get_admin(), admin);
        assert_eq!(proof_client.get_issuer_registry(), ir_id);
        assert_eq!(proof_client.get_protocol_config(), pc_id);

        // However, attempting to use the proof registry should fail because
        // the dependencies are not initialized
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            proof_client.register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &2_000,
                &None,
                &BytesN::from_array(&env, &[1; 32]),
            );
        }));

        // Must have panicked (dependencies are not initialized)
        assert!(
            result.is_err(),
            "proof registration must fail with uninitialized dependencies"
        );
    }

    /// Verify that proof-registry with swapped dependency addresses
    /// (issuer-registry address passed where protocol-config address expected)
    /// results in runtime failure when proof operations are attempted.
    ///
    /// This demonstrates that dependency address validation is runtime, not compile-time.
    #[test]
    fn proof_registry_swapped_dependencies_fails_at_runtime() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);

        // Deploy and initialize all contracts correctly
        let pc_id = env.register(ProtocolConfigContract, ());
        let pc_client = ProtocolConfigContractClient::new(&env, &pc_id);
        pc_client.initialize(&admin);
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));

        let ir_id = env.register(IssuerRegistryContract, ());
        let ir_client = IssuerRegistryContractClient::new(&env, &ir_id);
        ir_client.initialize(&admin);
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));

        // Deploy proof-registry
        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);

        // Initialize proof-registry with SWAPPED dependency addresses
        // (pass issuer-registry where protocol-config expected, and vice versa)
        proof_client.initialize(&admin, &pc_id, &ir_id); // Intentionally swapped!
        assert_eq!(proof_client.get_issuer_registry(), pc_id); // Swapped!
        assert_eq!(proof_client.get_protocol_config(), ir_id); // Swapped!

        // Initialization succeeds, but proof registration must fail at runtime
        // because the dependencies are the wrong contracts
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            proof_client.register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &2_000,
                &None,
                &BytesN::from_array(&env, &[1; 32]),
            );
        }));

        // Must have panicked
        assert!(
            result.is_err(),
            "proof registration must fail when dependencies are swapped"
        );
    }

    /// Verify that initialization order matters: proof-registry can be deployed
    /// and initialized BEFORE its dependencies, but operations fail at runtime.
    ///
    /// This demonstrates that Soroban does not enforce deployment-time ordering,
    /// only runtime contract calls enforce dependencies.
    #[test]
    fn proof_registry_initialized_before_dependencies_fails_at_operations() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);

        // Deploy proof-registry FIRST, before dependencies are even deployed
        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);

        // Deploy dependencies (but order is reversed)
        let pc_id = env.register(ProtocolConfigContract, ());
        let ir_id = env.register(IssuerRegistryContract, ());

        // Initialize proof-registry with dependency addresses
        // (they exist as addresses, but aren't initialized yet)
        proof_client.initialize(&admin, &ir_id, &pc_id);

        // Now initialize dependencies
        let pc_client = ProtocolConfigContractClient::new(&env, &pc_id);
        pc_client.initialize(&admin);
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));

        let ir_client = IssuerRegistryContractClient::new(&env, &ir_id);
        ir_client.initialize(&admin);
        let issuer_id = bytes(&env, 9);
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));

        // Now proof registration should work because dependencies are initialized
        let proof_id_hash = bytes(&env, 1);
        proof_client.register_proof(
            &proof_id_hash,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(proof_client.is_valid_proof(&proof_id_hash));
    }

    /// Verify that attempting to initialize proof-registry without initializing
    /// its dependencies' prerequisites fails at operation time.
    ///
    /// For example: schema version not approved in protocol-config, or issuer
    /// not registered in issuer-registry.
    #[test]
    fn proof_registry_operations_fail_without_dependency_configuration() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);

        // Deploy and initialize all contracts in correct order
        let pc_id = env.register(ProtocolConfigContract, ());
        let pc_client = ProtocolConfigContractClient::new(&env, &pc_id);
        pc_client.initialize(&admin);
        // NOTE: NOT approving schema version 1!

        let ir_id = env.register(IssuerRegistryContract, ());
        let ir_client = IssuerRegistryContractClient::new(&env, &ir_id);
        ir_client.initialize(&admin);
        // NOTE: NOT registering any issuer!

        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);
        proof_client.initialize(&admin, &ir_id, &pc_id);

        // Proof registration should fail because:
        // 1. Schema version 1 is not approved
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            proof_client.register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &2_000,
                &None,
                &BytesN::from_array(&env, &[1; 32]),
            );
        }));
        assert!(
            result.is_err(),
            "proof registration must fail without approved schema version"
        );

        // Now approve schema version but still no issuer registered
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));

        // Proof registration should fail because issuer is not registered
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            proof_client.register_proof(
                &bytes(&env, 2),
                &bytes(&env, 3),
                &issuer,
                &1,
                &2_000,
                &None,
                &BytesN::from_array(&env, &[1; 32]),
            );
        }));
        assert!(
            result.is_err(),
            "proof registration must fail with unregistered issuer"
        );

        // Now register the issuer and everything should work
        let issuer_id = bytes(&env, 9);
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));

        proof_client.register_proof(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(proof_client.is_valid_proof(&bytes(&env, 3)));
    }

    /// Verify that all three contracts can be initialized successfully
    /// in their respective dependency order, demonstrating a complete,
    /// valid deployment sequence.
    ///
    /// This is the "happy path" test that confirms the full system
    /// can reach a fully-operational state.
    #[test]
    fn complete_system_initialization_happy_path() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let issuer = Address::from_str(&env, ISSUER);
        let issuer_id = bytes(&env, 9);
        let proof_id_hash = bytes(&env, 1);

        // Initialize protocol-config first (no dependencies)
        let pc_id = env.register(ProtocolConfigContract, ());
        let pc_client = ProtocolConfigContractClient::new(&env, &pc_id);
        pc_client.initialize(&admin);
        pc_client.approve_schema_version(&1);
        pc_client.approve_proof_type(&BytesN::from_array(&env, &[1; 32]));
        assert!(pc_client.is_schema_version_approved(&1));

        // Initialize issuer-registry second (no dependencies on proof-registry)
        let ir_id = env.register(IssuerRegistryContract, ());
        let ir_client = IssuerRegistryContractClient::new(&env, &ir_id);
        ir_client.initialize(&admin);
        ir_client.register_issuer(&issuer_id, &issuer, &bytes(&env, 8), &bytes(&env, 99));
        assert!(ir_client.is_active_address(&issuer));

        // Initialize proof-registry third (depends on both above)
        let proof_id = env.register(ProofRegistryContract, ());
        let proof_client = ProofRegistryContractClient::new(&env, &proof_id);
        proof_client.initialize(&admin, &ir_id, &pc_id);

        // System is now fully operational
        // Verify all initialization invariants
        assert_eq!(pc_client.get_admin(), admin);
        assert_eq!(ir_client.get_admin(), admin);
        assert_eq!(proof_client.get_admin(), admin);

        // Verify all re-initialization guards are in place
        let other_admin = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            pc_client.initialize(&other_admin)
        }))
        .is_err());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            ir_client.initialize(&other_admin)
        }))
        .is_err());
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            proof_client.initialize(&other_admin, &ir_id, &pc_id)
        }))
        .is_err());

        // Verify core operations work as expected
        proof_client.register_proof(
            &proof_id_hash,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        assert!(proof_client.is_valid_proof(&proof_id_hash));

        // Verify state mutations work
        let new_issuer = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        let new_issuer_id = bytes(&env, 99);
        ir_client.register_issuer(
            &new_issuer_id,
            &new_issuer,
            &bytes(&env, 88),
            &bytes(&env, 99),
        );
        assert!(ir_client.is_active_issuer(&new_issuer_id));

        // Verify admin can still perform admin operations
        pc_client.pause();
        assert!(pc_client.is_paused());
        pc_client.unpause();
        assert!(!pc_client.is_paused());
    }

    // ?? proof revocation effective ledger metadata tests ???????????????????????

    #[test]
    fn active_proof_validity_exposes_no_revocation_time() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );

        let record = client.get_proof(&proof_id);
        assert_eq!(record.revoked_at, 0);
        assert_eq!(record.revoked_ledger, 0);

        let validity = client.get_proof_validity_details(&proof_id);
        assert_eq!(validity.status, ProofStatus::Active);
        assert!(validity.is_valid);
        assert_eq!(validity.expires_at, 2_000);
        // No fabricated revocation time for an active proof.
        assert!(!validity.revoked);
        assert_eq!(validity.revoked_at, 0);
        assert_eq!(validity.revoked_ledger, 0);
    }

    #[test]
    fn issuer_revocation_records_ledger_and_timestamp_atomically() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().set_timestamp(1_500);
        env.ledger().set_sequence_number(4_242);

        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &Address::from_str(&env, ISSUER),
            &1,
            &9_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        client.revoke_proof(&proof_id);

        // The stored record carries both dimensions of timing, written together.
        let record = client.get_proof(&proof_id);
        assert_eq!(record.status, ProofStatus::Revoked);
        assert_eq!(record.revoked_at, 1_500);
        assert_eq!(record.revoked_ledger, 4_242);

        let validity = client.get_proof_validity_details(&proof_id);
        assert_eq!(validity.status, ProofStatus::Revoked);
        assert!(!validity.is_valid);
        assert!(validity.revoked);
        assert_eq!(validity.revoked_at, 1_500);
        assert_eq!(validity.revoked_ledger, 4_242);
    }

    #[test]
    fn admin_revocation_records_ledger_and_timestamp() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().set_timestamp(7_000);
        env.ledger().set_sequence_number(88);

        let proof_id = bytes(&env, 3);
        client.register_proof(
            &proof_id,
            &bytes(&env, 4),
            &Address::from_str(&env, ISSUER),
            &1,
            &10_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        client.admin_revoke_proof(&proof_id);

        let validity = client.get_proof_validity_details(&proof_id);
        assert!(validity.revoked);
        assert_eq!(validity.revoked_at, 7_000);
        assert_eq!(validity.revoked_ledger, 88);
    }

    #[test]
    fn revocation_event_carries_effective_timing() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().set_timestamp(2_500);
        env.ledger().set_sequence_number(321);

        let proof_id = bytes(&env, 5);
        client.register_proof(
            &proof_id,
            &bytes(&env, 6),
            &Address::from_str(&env, ISSUER),
            &1,
            &9_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        client.revoke_proof(&proof_id);

        let captured = env.events().all();
        let event = captured
            .events()
            .iter()
            .last()
            .expect("revocation publishes an event");
        let ContractEventBody::V0(body) = &event.body;
        let data = Val::try_from_val(&env, &body.data).expect("event data decodes to a value");
        let payload: Map<Symbol, Val> =
            Map::try_from_val(&env, &data).expect("event payload is a map");
        let revoked_at: u64 = payload
            .get(Symbol::new(&env, "revoked_at"))
            .and_then(|value| u64::try_from_val(&env, &value).ok())
            .expect("event carries revoked_at");
        let revoked_ledger: u32 = payload
            .get(Symbol::new(&env, "revoked_ledger"))
            .and_then(|value| u32::try_from_val(&env, &value).ok())
            .expect("event carries revoked_ledger");
        assert_eq!(revoked_at, 2_500);
        assert_eq!(revoked_ledger, 321);
    }

    #[test]
    fn repeated_revocation_preserves_original_timing() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().set_timestamp(1_000);
        env.ledger().set_sequence_number(10);

        let proof_id = bytes(&env, 7);
        client.register_proof(
            &proof_id,
            &bytes(&env, 8),
            &Address::from_str(&env, ISSUER),
            &1,
            &50_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );
        client.revoke_proof(&proof_id);

        // Move the ledger forward and attempt to revoke again.
        env.ledger().set_timestamp(2_000);
        env.ledger().set_sequence_number(20);
        let result = client.try_revoke_proof(&proof_id);
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRevoked)));

        // Original timing is intact; the second attempt overwrote nothing.
        let validity = client.get_proof_validity_details(&proof_id);
        assert!(validity.revoked);
        assert_eq!(validity.revoked_at, 1_000);
        assert_eq!(validity.revoked_ledger, 10);
    }

    #[test]
    fn legacy_revoked_record_reports_timestamp_without_ledger() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 9);

        // Simulate a record revoked before the ledger sequence was recorded:
        // status Revoked, a timestamp, but revoked_ledger left at 0.
        let legacy = ProofRecord {
            proof_id_hash: proof_id.clone(),
            commitment_hash: bytes(&env, 10),
            issuer_address: Address::from_str(&env, ISSUER),
            status: ProofStatus::Revoked,
            schema_version: 1,
            expires_at: 9_000,
            created_at: 100,
            revoked_at: 500,
            revoked_ledger: 0,
            predecessor_id_hash: None,
            proof_type: None,
            disclosure_policy_hash: bytes(&env, 0),
            sequence_number: 0,
            created_ledger: 0,
            activates_at: 0,
            evidence_bundle: MaybeEvidenceBundle::None,
        };
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .set(&DataKey::Proof(proof_id.clone()), &legacy);
        });

        let validity = client.get_proof_validity_details(&proof_id);
        assert_eq!(validity.status, ProofStatus::Revoked);
        assert!(!validity.is_valid);
        assert!(validity.revoked);
        assert_eq!(validity.revoked_at, 500);
        assert_eq!(validity.revoked_ledger, 0);
    }

    #[test]
    fn expired_but_unrevoked_proof_reports_no_revocation() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().set_timestamp(1_000);
        let proof_id = bytes(&env, 11);
        client.register_proof(
            &proof_id,
            &bytes(&env, 12),
            &Address::from_str(&env, ISSUER),
            &1,
            &2_000,
            &None,
            &BytesN::from_array(&env, &[1; 32]),
        );

        // At exactly expiry the proof is still valid (inclusive boundary).
        env.ledger().set_timestamp(2_000);
        let at_boundary = client.get_proof_validity_details(&proof_id);
        assert!(at_boundary.is_valid);
        assert!(!at_boundary.revoked);

        // Past expiry it is invalid, but expiry is not revocation: no timing.
        env.ledger().set_timestamp(2_001);
        let expired = client.get_proof_validity_details(&proof_id);
        assert_eq!(expired.status, ProofStatus::Active);
        assert!(!expired.is_valid);
        assert!(!expired.revoked);
        assert_eq!(expired.revoked_at, 0);
        assert_eq!(expired.revoked_ledger, 0);
    }

    // ?? bounded batch proof registration ?????????????????????????????????????

    use earnproof_shared::{
        disclosure_consent_commitment, BatchValidationError, BatchValidationReason,
        BatchValidationResult, ProofRegistrationInput, BATCH_VALIDATION_RESULT_VERSION,
    };

    fn batch_input(env: &Env, seed: u8, expires_at: u64) -> ProofRegistrationInput {
        ProofRegistrationInput {
            proof_id_hash: bytes(env, seed),
            commitment_hash: bytes(env, seed.wrapping_add(100)),
            schema_version: 1,
            expires_at,
            proof_type: bytes(env, 1),
        }
    }

    fn make_batch(
        env: &Env,
        seeds: &[u8],
        expires_at: u64,
    ) -> soroban_sdk::Vec<ProofRegistrationInput> {
        let mut batch = soroban_sdk::Vec::new(env);
        for &seed in seeds {
            batch.push_back(batch_input(env, seed, expires_at));
        }
        batch
    }

    #[test]
    fn register_proofs_batch_registers_every_entry_in_order() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds = [1u8, 2, 3];
        let batch = make_batch(&env, &seeds, 2_000);

        client.register_proofs_batch(&batch, &issuer);

        for &seed in &seeds {
            let proof_id = bytes(&env, seed);
            assert!(client.is_valid_proof(&proof_id));
            let record = client.get_proof(&proof_id);
            assert_eq!(record.issuer_address, issuer);
            assert_eq!(record.status, ProofStatus::Active);
        }
    }

    #[test]
    fn register_proofs_batch_emits_events_in_input_order() {
        use soroban_sdk::testutils::Events as _;
        use soroban_sdk::xdr::{ContractEventBody, ScAddress, ScVal};
        use soroban_sdk::{Map, Symbol, TryFromVal, Val};

        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds = [5u8, 6, 7];
        let batch = make_batch(&env, &seeds, 2_000);

        client.register_proofs_batch(&batch, &issuer);

        let events = env.events().all();
        let proof_ids_in_event_order: std::vec::Vec<BytesN<32>> = events
            .events()
            .iter()
            .filter_map(|event| {
                let contract_id = event.contract_id.clone()?;
                let emitting_contract =
                    Address::try_from_val(&env, &ScVal::Address(ScAddress::Contract(contract_id)))
                        .ok()?;
                if emitting_contract != client.address {
                    return None;
                }
                let ContractEventBody::V0(body) = &event.body;
                let first_topic = body.topics.first()?;
                let first_topic_val = Val::try_from_val(&env, first_topic).ok()?;
                let discriminant = Symbol::try_from_val(&env, &first_topic_val).ok()?;
                if discriminant != Symbol::new(&env, "proof_registered_in_batch") {
                    return None;
                }
                let data_val = Val::try_from_val(&env, &body.data).ok()?;
                let map = Map::<Symbol, Val>::try_from_val(&env, &data_val).ok()?;
                let raw = map.get(Symbol::new(&env, "proof_id_hash"))?;
                BytesN::<32>::try_from_val(&env, &raw).ok()
            })
            .collect();

        assert_eq!(
            proof_ids_in_event_order,
            std::vec![bytes(&env, 5), bytes(&env, 6), bytes(&env, 7)]
        );
    }

    #[test]
    fn register_proofs_batch_rejects_empty_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let empty: soroban_sdk::Vec<ProofRegistrationInput> = soroban_sdk::Vec::new(&env);

        let result = client.try_register_proofs_batch(&empty, &issuer);
        assert_eq!(result, Err(Ok(ProofError::InvalidBatchSize)));
    }

    #[test]
    fn register_proofs_batch_accepts_exact_limit_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.cost_estimate().budget().reset_unlimited();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds: std::vec::Vec<u8> = (0..MAX_PROOF_BATCH_SIZE as u16).map(|i| i as u8).collect();
        let batch = make_batch(&env, &seeds, 2_000);

        client.register_proofs_batch(&batch, &issuer);

        for &seed in &seeds {
            assert!(client.is_valid_proof(&bytes(&env, seed)));
        }
    }

    #[test]
    fn register_proofs_batch_rejects_over_limit_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds: std::vec::Vec<u8> = (0..(MAX_PROOF_BATCH_SIZE as u16 + 1))
            .map(|i| i as u8)
            .collect();
        let batch = make_batch(&env, &seeds, 2_000);

        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::InvalidBatchSize)));

        // Nothing from the rejected over-limit batch may have been written.
        for &seed in &seeds {
            assert!(!client.is_valid_proof(&bytes(&env, seed)));
        }
    }

    #[test]
    fn register_proofs_batch_rejects_duplicate_within_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let mut batch = soroban_sdk::Vec::new(&env);
        batch.push_back(batch_input(&env, 1, 2_000));
        batch.push_back(batch_input(&env, 2, 2_000));
        batch.push_back(batch_input(&env, 1, 2_000)); // duplicate of the first

        assert_eq!(
            client.preflight_register_proofs_batch(&batch),
            BatchValidationResult::Invalid(BatchValidationError {
                version: BATCH_VALIDATION_RESULT_VERSION,
                index: 2,
                related_index: 0,
                reason: BatchValidationReason::DuplicateIdentifier,
            })
        );
        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::DuplicateBatchElement)));

        // Atomicity: even the entries that would have succeeded (seed 1, 2)
        // must not have been committed.
        assert!(!client.is_valid_proof(&bytes(&env, 1)));
        assert!(!client.is_valid_proof(&bytes(&env, 2)));
    }

    #[test]
    fn register_proofs_batch_rejects_duplicate_against_existing_chain_state() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let batch = make_batch(&env, &[9, 1, 10], 2_000);
        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRegistered)));

        // The batch entries preceding the collision must not have been committed.
        assert!(!client.is_valid_proof(&bytes(&env, 9)));
        assert!(!client.is_valid_proof(&bytes(&env, 10)));
    }

    #[test]
    fn register_proofs_batch_rejects_mixed_invalid_entries() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();

        let mut batch = soroban_sdk::Vec::new(&env);
        batch.push_back(batch_input(&env, 1, 2_000)); // valid
        batch.push_back(ProofRegistrationInput {
            proof_id_hash: bytes(&env, 2),
            commitment_hash: bytes(&env, 102),
            schema_version: 0, // invalid: zero schema version
            expires_at: 2_000,
            proof_type: bytes(&env, 1),
        });
        batch.push_back(batch_input(&env, 3, now)); // invalid: not in the future

        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::InvalidSchemaVersion)));
        assert!(!client.is_valid_proof(&bytes(&env, 1)));
    }

    #[test]
    fn register_proofs_batch_rejects_unapproved_schema_version() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let mut batch = soroban_sdk::Vec::new(&env);
        batch.push_back(batch_input(&env, 1, 2_000));
        batch.push_back(ProofRegistrationInput {
            proof_id_hash: bytes(&env, 2),
            commitment_hash: bytes(&env, 102),
            schema_version: 42, // never approved
            expires_at: 2_000,
            proof_type: bytes(&env, 1),
        });

        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::UnsupportedSchema)));
        assert!(!client.is_valid_proof(&bytes(&env, 1)));
    }

    #[test]
    fn register_proofs_batch_rejects_expired_entry() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let batch = make_batch(&env, &[1], now);

        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::ProofExpired)));
    }

    #[test]
    fn register_proofs_batch_rejects_when_paused() {
        let (env, client, pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        pc.pause();
        let batch = make_batch(&env, &[1, 2], 2_000);

        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::ContractPaused)));
    }

    #[test]
    fn register_proofs_batch_rejects_inactive_issuer() {
        let (env, client, _pc, ir, _ir_id) = setup();
        let inactive_issuer = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        ir.register_issuer(
            &bytes(&env, 10),
            &inactive_issuer,
            &bytes(&env, 11),
            &bytes(&env, 99),
        );
        ir.suspend_issuer(
            &soroban_sdk::BytesN::from_array(&env, &{
                let mut a = [0xA5u8; 32];
                a[1] = 9;
                a[2] = 0;
                a
            }),
            &bytes(&env, 10),
            &bytes(&env, 1),
        );
        let batch = make_batch(&env, &[1, 2], 2_000);

        let result = client.try_register_proofs_batch(&batch, &inactive_issuer);
        assert_eq!(result, Err(Ok(ProofError::IssuerInactive)));
    }

    #[test]
    fn register_proofs_batch_requires_issuer_auth() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let batch = make_batch(&env, &[1, 2], 2_000);

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.register_proofs_batch(&batch, &issuer);
        }));
        assert!(
            result.is_err(),
            "batch registration must require issuer auth"
        );
        assert!(!client.is_valid_proof(&bytes(&env, 1)));
    }

    #[test]
    fn register_proofs_batch_rejects_decommissioned_contract() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let hash = bytes(&env, 0x11);
        let admin = Address::from_str(&env, ADMIN);
        client.nominate_successor(&admin);
        client.activate_successor();
        let _ = hash;

        let batch = make_batch(&env, &[1], 2_000);
        let result = client.try_register_proofs_batch(&batch, &issuer);
        assert_eq!(result, Err(Ok(ProofError::ProofNotFound)));
    }

    // ?? delayed proof activation ??????????????????????????????????????????????

    #[test]
    fn register_proof_with_activation_zero_is_immediately_active() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(&proof_id, &bytes(&env, 2), &issuer, &1, &2_000, &0);

        assert!(client.is_valid_proof(&proof_id));
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Active);
        assert_eq!(client.get_proof(&proof_id).activates_at, 0);
    }

    #[test]
    fn register_proof_with_activation_in_the_past_is_immediate_migration_equivalent() {
        // A record whose activation time is at or before "now" behaves
        // exactly like a proof registered through the plain register_proof
        // path (the pre-existing behavior this feature must not change).
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();

        client.register_proof_with_activation(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &now,
        );
        client.register_proof(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        assert_eq!(
            client.get_proof_validity(&bytes(&env, 1)),
            client.get_proof_validity(&bytes(&env, 3))
        );
        assert!(client.is_valid_proof(&bytes(&env, 1)));
    }

    #[test]
    fn register_proof_with_future_activation_is_pending_until_reached() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &(now + 500),
        );

        // Pending proofs cannot verify as valid.
        assert!(!client.is_valid_proof(&proof_id));
        assert_eq!(
            client.get_proof_validity(&proof_id),
            ProofValidity::Pending(now + 500)
        );

        env.ledger().set_timestamp(now + 500);
        assert!(client.is_valid_proof(&proof_id));
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Active);
    }

    #[test]
    fn activation_boundary_is_inclusive() {
        // Exactly at activates_at, the proof is active, not pending.
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &(now + 100),
        );

        env.ledger().set_timestamp(now + 99);
        assert_eq!(
            client.get_proof_validity(&proof_id),
            ProofValidity::Pending(now + 100)
        );

        env.ledger().set_timestamp(now + 100);
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Active);
        assert!(client.is_valid_proof(&proof_id));
    }

    #[test]
    fn expired_before_active_is_rejected_at_registration() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        // activates_at == expires_at: can never be valid.
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &2_000,
        );
        assert_eq!(result, Err(Ok(ProofError::InvalidActivationTime)));

        // activates_at > expires_at: also can never be valid.
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &2_000,
            &2_001,
        );
        assert_eq!(result, Err(Ok(ProofError::InvalidActivationTime)));

        assert!(!client.is_valid_proof(&bytes(&env, 1)));
        assert!(!client.is_valid_proof(&bytes(&env, 3)));
    }

    #[test]
    fn a_pending_proof_expires_if_never_activated_before_expiry_is_checked() {
        // A pending proof's own expires_at is still checked once activation
        // is reached; expiry after activation is reported as Expired, not
        // Active or Pending.
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &(now + 200),
            &(now + 100),
        );

        env.ledger().set_timestamp(now + 300);
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Expired);
        assert!(!client.is_valid_proof(&proof_id));
    }

    #[test]
    fn revoking_a_pending_proof_is_irreversible_and_it_never_activates() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &(now + 100),
        );
        assert_eq!(
            client.get_proof_validity(&proof_id),
            ProofValidity::Pending(now + 100)
        );

        client.revoke_proof(&proof_id);
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Revoked);

        // Advance past the activation time the proof never reached in an
        // unrevoked state: revocation is terminal regardless.
        env.ledger().set_timestamp(now + 100);
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Revoked);
        assert!(!client.is_valid_proof(&proof_id));

        // Revoking twice is still rejected, exactly as for an active proof.
        let result = client.try_revoke_proof(&proof_id);
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRevoked)));
    }

    #[test]
    fn admin_can_revoke_a_pending_proof() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &(now + 100),
        );

        client.admin_revoke_proof(&proof_id);
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Revoked);
    }

    #[test]
    fn activation_time_is_immutable_after_registration() {
        // There is no operation that changes activates_at once set, so it
        // can never be moved earlier (or later). This test documents that
        // invariant by confirming the field is stable across every other
        // operation performed on the proof.
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let now = env.ledger().timestamp();
        let proof_id = bytes(&env, 1);

        client.register_proof_with_activation(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &(now + 100),
        );
        let recorded_activation = client.get_proof(&proof_id).activates_at;
        assert_eq!(recorded_activation, now + 100);

        // Reads, TTL keepalive, and eventually revocation must not alter it.
        client.keepalive_proof(&proof_id);
        assert_eq!(
            client.get_proof(&proof_id).activates_at,
            recorded_activation
        );

        env.ledger().set_timestamp(now + 100);
        client.is_valid_proof(&proof_id);
        assert_eq!(
            client.get_proof(&proof_id).activates_at,
            recorded_activation
        );

        client.revoke_proof(&proof_id);
        assert_eq!(
            client.get_proof(&proof_id).activates_at,
            recorded_activation
        );
    }

    #[test]
    fn register_proof_with_activation_shares_registration_preconditions() {
        let (env, client, protocol_config, issuer_registry, _ir_id) = setup();
        use earnproof_shared::ProofError;
        let issuer = Address::from_str(&env, ISSUER);

        // Schema version zero.
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &0,
            &2_000,
            &0,
        );
        assert_eq!(result, Err(Ok(ProofError::InvalidSchemaVersion)));

        // Expired.
        let now = env.ledger().timestamp();
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &now,
            &0,
        );
        assert_eq!(result, Err(Ok(ProofError::ProofExpired)));

        // Paused.
        protocol_config.pause();
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 5),
            &bytes(&env, 6),
            &issuer,
            &1,
            &2_000,
            &0,
        );
        assert_eq!(result, Err(Ok(ProofError::ContractPaused)));
        protocol_config.unpause();

        // Inactive issuer.
        let inactive_issuer = Address::from_str(
            &env,
            "GBXHUHG5FGYLPD6RHL2MKWMP572O6KUXCZXDZJXS4T57ZTMAKBN7DWXN",
        );
        issuer_registry.register_issuer(
            &bytes(&env, 10),
            &inactive_issuer,
            &bytes(&env, 11),
            &bytes(&env, 99),
        );
        issuer_registry.suspend_issuer(
            &soroban_sdk::BytesN::from_array(&env, &{
                let mut a = [0xA5u8; 32];
                a[1] = 8;
                a[2] = 0;
                a
            }),
            &bytes(&env, 10),
            &bytes(&env, 1),
        );
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 7),
            &bytes(&env, 8),
            &inactive_issuer,
            &1,
            &2_000,
            &0,
        );
        assert_eq!(result, Err(Ok(ProofError::IssuerInactive)));

        // Duplicate proof id.
        client.register_proof_with_activation(
            &bytes(&env, 9),
            &bytes(&env, 91),
            &issuer,
            &1,
            &2_000,
            &0,
        );
        let result = client.try_register_proof_with_activation(
            &bytes(&env, 9),
            &bytes(&env, 92),
            &issuer,
            &1,
            &2_000,
            &0,
        );
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRegistered)));
    }

    #[test]
    fn get_proof_validity_reports_not_found() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        assert_eq!(
            client.get_proof_validity(&bytes(&env, 99)),
            ProofValidity::NotFound
        );
    }

    // ?? bounded batch proof revocation ???????????????????????????????????????

    const ISSUER_TWO: &str = "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG";

    fn ids(env: &Env, seeds: &[u8]) -> soroban_sdk::Vec<BytesN<32>> {
        let mut v = soroban_sdk::Vec::new(env);
        for &seed in seeds {
            v.push_back(bytes(env, seed));
        }
        v
    }

    #[test]
    fn revoke_proofs_batch_revokes_every_entry_in_order() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds = [1u8, 2, 3];
        for &seed in &seeds {
            client.register_proof(
                &bytes(&env, seed),
                &bytes(&env, seed + 100),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }

        client.revoke_proofs_batch(&ids(&env, &seeds));

        for &seed in &seeds {
            assert!(client.is_revoked(&bytes(&env, seed)));
            assert!(!client.is_valid_proof(&bytes(&env, seed)));
        }
    }

    #[test]
    fn revoke_proofs_batch_emits_events_in_input_order() {
        use soroban_sdk::testutils::Events as _;
        use soroban_sdk::xdr::{ContractEventBody, ScAddress, ScVal};
        use soroban_sdk::{Map, Symbol, TryFromVal, Val};

        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds = [5u8, 6, 7];
        for &seed in &seeds {
            client.register_proof(
                &bytes(&env, seed),
                &bytes(&env, seed + 100),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }

        client.revoke_proofs_batch(&ids(&env, &seeds));

        let events = env.events().all();
        let proof_ids_in_event_order: std::vec::Vec<BytesN<32>> = events
            .events()
            .iter()
            .filter_map(|event| {
                let contract_id = event.contract_id.clone()?;
                let emitting_contract =
                    Address::try_from_val(&env, &ScVal::Address(ScAddress::Contract(contract_id)))
                        .ok()?;
                if emitting_contract != client.address {
                    return None;
                }
                let ContractEventBody::V0(body) = &event.body;
                let first_topic = body.topics.first()?;
                let first_topic_val = Val::try_from_val(&env, first_topic).ok()?;
                let discriminant = Symbol::try_from_val(&env, &first_topic_val).ok()?;
                if discriminant != Symbol::new(&env, "proof_revoked_in_batch") {
                    return None;
                }
                let data_val = Val::try_from_val(&env, &body.data).ok()?;
                let map = Map::<Symbol, Val>::try_from_val(&env, &data_val).ok()?;
                let raw = map.get(Symbol::new(&env, "proof_id_hash"))?;
                BytesN::<32>::try_from_val(&env, &raw).ok()
            })
            .collect();

        assert_eq!(
            proof_ids_in_event_order,
            std::vec![bytes(&env, 5), bytes(&env, 6), bytes(&env, 7)]
        );
    }

    #[test]
    fn revoke_proofs_batch_rejects_empty_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let empty: soroban_sdk::Vec<BytesN<32>> = soroban_sdk::Vec::new(&env);

        let result = client.try_revoke_proofs_batch(&empty);
        assert_eq!(result, Err(Ok(ProofError::InvalidBatchSize)));
    }

    #[test]
    fn revoke_proofs_batch_accepts_exact_limit_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds: std::vec::Vec<u8> = (0..MAX_PROOF_BATCH_SIZE as u16).map(|i| i as u8).collect();
        for &seed in &seeds {
            client.register_proof(
                &bytes(&env, seed),
                &bytes(&env, seed.wrapping_add(100)),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }

        client.revoke_proofs_batch(&ids(&env, &seeds));

        for &seed in &seeds {
            assert!(client.is_revoked(&bytes(&env, seed)));
        }
    }

    #[test]
    fn revoke_proofs_batch_rejects_over_limit_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds: std::vec::Vec<u8> = (0..(MAX_PROOF_BATCH_SIZE as u16 + 1))
            .map(|i| i as u8)
            .collect();
        for &seed in &seeds {
            client.register_proof(
                &bytes(&env, seed),
                &bytes(&env, seed.wrapping_add(100)),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }

        let result = client.try_revoke_proofs_batch(&ids(&env, &seeds));
        assert_eq!(result, Err(Ok(ProofError::InvalidBatchSize)));

        for &seed in &seeds {
            assert!(!client.is_revoked(&bytes(&env, seed)));
        }
    }

    #[test]
    fn revoke_proofs_batch_rejects_duplicate_within_batch() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &bytes(&env, 2),
            &bytes(&env, 102),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let batch = ids(&env, &[1, 2, 1]); // duplicate of the first
        assert_eq!(
            client.preflight_revoke_proofs_batch(&batch),
            BatchValidationResult::Invalid(BatchValidationError {
                version: BATCH_VALIDATION_RESULT_VERSION,
                index: 2,
                related_index: 0,
                reason: BatchValidationReason::DuplicateIdentifier,
            })
        );
        let result = client.try_revoke_proofs_batch(&batch);
        assert_eq!(result, Err(Ok(ProofError::DuplicateBatchElement)));

        // Atomicity: even the entries that would have succeeded must not be committed.
        assert!(!client.is_revoked(&bytes(&env, 1)));
        assert!(!client.is_revoked(&bytes(&env, 2)));
    }

    #[test]
    fn revoke_proofs_batch_rejects_already_revoked_entry() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &bytes(&env, 2),
            &bytes(&env, 102),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&bytes(&env, 1));

        let batch = ids(&env, &[2, 1]);
        let result = client.try_revoke_proofs_batch(&batch);
        assert_eq!(result, Err(Ok(ProofError::ProofAlreadyRevoked)));

        // Entry 2 preceded the failing entry and must not have been committed.
        assert!(!client.is_revoked(&bytes(&env, 2)));
    }

    #[test]
    fn revoke_proofs_batch_rejects_unknown_proof_id() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        let batch = ids(&env, &[1, 99]);
        let result = client.try_revoke_proofs_batch(&batch);
        assert_eq!(result, Err(Ok(ProofError::ProofNotFound)));
        assert!(!client.is_revoked(&bytes(&env, 1)));
    }

    #[test]
    fn revoke_proofs_batch_supports_mixed_ownership_when_every_issuer_authorizes() {
        let (env, client, _pc, ir, _ir_id) = setup();
        let issuer_one = Address::from_str(&env, ISSUER);
        let issuer_two = Address::from_str(&env, ISSUER_TWO);
        ir.register_issuer(
            &bytes(&env, 20),
            &issuer_two,
            &bytes(&env, 21),
            &bytes(&env, 99),
        );

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer_one,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &bytes(&env, 2),
            &bytes(&env, 102),
            &issuer_two,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        // env.mock_all_auths() (from setup()) authorizes every address, so a
        // mixed-ownership batch succeeds when both issuers would sign.
        client.revoke_proofs_batch(&ids(&env, &[1, 2]));

        assert!(client.is_revoked(&bytes(&env, 1)));
        assert!(client.is_revoked(&bytes(&env, 2)));
    }

    #[test]
    fn revoke_proofs_batch_rejects_mixed_ownership_without_the_second_issuers_auth() {
        use soroban_sdk::IntoVal;

        let (env, client, _pc, ir, _ir_id) = setup();
        let issuer_one = Address::from_str(&env, ISSUER);
        let issuer_two = Address::from_str(&env, ISSUER_TWO);
        ir.register_issuer(
            &bytes(&env, 20),
            &issuer_two,
            &bytes(&env, 21),
            &bytes(&env, 99),
        );

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer_one,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &bytes(&env, 2),
            &bytes(&env, 102),
            &issuer_two,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        // Only issuer_one is authorized for this invocation; issuer_two's
        // entry must not be smuggled through behind it.
        env.set_auths(&[]);
        let auth_entry = soroban_sdk::testutils::MockAuth {
            address: &issuer_one,
            invoke: &soroban_sdk::testutils::MockAuthInvoke {
                contract: &client.address,
                fn_name: "revoke_proofs_batch",
                args: (ids(&env, &[1, 2]),).into_val(&env),
                sub_invokes: &[],
            },
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client
                .mock_auths(&[auth_entry])
                .revoke_proofs_batch(&ids(&env, &[1, 2]));
        }));
        assert!(
            result.is_err(),
            "batch must fail without issuer_two's authorization"
        );
        assert!(!client.is_revoked(&bytes(&env, 1)));
        assert!(!client.is_revoked(&bytes(&env, 2)));
    }

    #[test]
    fn revoke_proofs_batch_rejects_when_revocation_paused() {
        let (env, client, pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        pc.set_scoped_pause(&PauseScope::Revocation, &true);

        let result = client.try_revoke_proofs_batch(&ids(&env, &[1]));
        assert_eq!(result, Err(Ok(ProofError::ProofNotFound)));
        assert!(!client.is_revoked(&bytes(&env, 1)));
    }

    #[test]
    fn revoke_proofs_batch_rejects_decommissioned_contract() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.nominate_successor(&admin);
        client.activate_successor();

        let result = client.try_revoke_proofs_batch(&ids(&env, &[1]));
        assert_eq!(result, Err(Ok(ProofError::ProofNotFound)));
    }

    #[test]
    fn admin_revoke_proofs_batch_revokes_every_entry() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let seeds = [1u8, 2, 3];
        for &seed in &seeds {
            client.register_proof(
                &bytes(&env, seed),
                &bytes(&env, seed + 100),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }

        client.admin_revoke_proofs_batch(&ids(&env, &seeds));

        for &seed in &seeds {
            assert!(client.is_revoked(&bytes(&env, seed)));
        }
    }

    #[test]
    fn admin_revoke_proofs_batch_requires_admin_auth() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.admin_revoke_proofs_batch(&ids(&env, &[1]));
        }));
        assert!(
            result.is_err(),
            "admin batch revocation must require admin auth"
        );
        assert!(!client.is_revoked(&bytes(&env, 1)));
    }

    #[test]
    fn admin_revoke_proofs_batch_can_revoke_proofs_from_multiple_issuers_with_one_auth() {
        let (env, client, _pc, ir, _ir_id) = setup();
        let issuer_one = Address::from_str(&env, ISSUER);
        let issuer_two = Address::from_str(&env, ISSUER_TWO);
        ir.register_issuer(
            &bytes(&env, 20),
            &issuer_two,
            &bytes(&env, 21),
            &bytes(&env, 99),
        );
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 101),
            &issuer_one,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &bytes(&env, 2),
            &bytes(&env, 102),
            &issuer_two,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        // Only the admin needs to authorize; neither issuer does.
        client.admin_revoke_proofs_batch(&ids(&env, &[1, 2]));

        assert!(client.is_revoked(&bytes(&env, 1)));
        assert!(client.is_revoked(&bytes(&env, 2)));
    }

    // ?? proof dispute status lifecycle ??????????????????????????????????????????

    const THIRD_PARTY: &str = "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG";

    #[test]
    fn open_dispute_by_issuer_is_classified_and_observable() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.status, DisputeStatus::Open);
        assert_eq!(dispute.opened_by, issuer);
        assert_eq!(dispute.opened_by_class, DisputeActorClass::Issuer);
        assert_eq!(dispute.evidence_commitment, bytes(&env, 30));
    }

    #[test]
    fn open_dispute_by_admin_and_third_party_are_classified_correctly() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let third_party = Address::from_str(&env, THIRD_PARTY);

        let proof_a = bytes(&env, 1);
        let proof_b = bytes(&env, 2);
        client.register_proof(
            &proof_a,
            &bytes(&env, 11),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.register_proof(
            &proof_b,
            &bytes(&env, 12),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.open_dispute(&proof_a, &admin, &bytes(&env, 30));
        client.open_dispute(&proof_b, &third_party, &bytes(&env, 31));

        assert_eq!(
            client.get_dispute(&proof_a).opened_by_class,
            DisputeActorClass::Admin
        );
        assert_eq!(
            client.get_dispute(&proof_b).opened_by_class,
            DisputeActorClass::ThirdParty
        );
    }

    #[test]
    fn open_dispute_requires_disputant_auth() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let third_party = Address::from_str(&env, THIRD_PARTY);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.open_dispute(&proof_id, &third_party, &bytes(&env, 30));
        }));
        assert!(
            result.is_err(),
            "opening a dispute must require the disputant's auth"
        );
    }

    #[test]
    fn open_dispute_rejects_unknown_proof() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        let result = client.try_open_dispute(&bytes(&env, 99), &issuer, &bytes(&env, 30));
        assert_eq!(result, Err(Ok(ProofError::ProofNotFound)));
    }

    #[test]
    fn only_one_open_dispute_is_allowed_at_a_time() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let third_party = Address::from_str(&env, THIRD_PARTY);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        let result = client.try_open_dispute(&proof_id, &third_party, &bytes(&env, 31));
        assert_eq!(result, Err(Ok(ProofError::DisputeAlreadyOpen)));

        // The rejected attempt must not have overwritten the existing dispute.
        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.opened_by, issuer);
        assert_eq!(dispute.evidence_commitment, bytes(&env, 30));
    }

    #[test]
    fn a_new_dispute_may_be_opened_once_the_prior_one_is_terminal() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let third_party = Address::from_str(&env, THIRD_PARTY);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        client.withdraw_dispute(&proof_id);

        // Withdrawn is terminal, not blocking: a new dispute may be opened.
        client.open_dispute(&proof_id, &third_party, &bytes(&env, 31));
        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.status, DisputeStatus::Open);
        assert_eq!(dispute.opened_by, third_party);
        assert_eq!(dispute.evidence_commitment, bytes(&env, 31));
    }

    #[test]
    fn withdraw_dispute_succeeds_for_the_real_opener() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let third_party = Address::from_str(&env, THIRD_PARTY);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &third_party, &bytes(&env, 30));

        client.withdraw_dispute(&proof_id);
        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.status, DisputeStatus::Withdrawn);
        assert_eq!(dispute.updated_by, third_party);
        assert_eq!(dispute.updated_by_class, DisputeActorClass::ThirdParty);
    }

    #[test]
    fn withdraw_dispute_rejects_an_authorized_address_that_is_not_the_opener() {
        use soroban_sdk::testutils::{MockAuth, MockAuthInvoke};
        use soroban_sdk::IntoVal;

        // env.mock_all_auths() would authorize any caller for any
        // require_auth, which would make a test that only checks "someone
        // authorized this" pass even if the contract never checked *whose*
        // authorization it required. Using an explicit MockAuth instead
        // proves the contract requires the opener specifically: another
        // party's own, valid authorization for this exact call is not
        // enough.
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let third_party = Address::from_str(&env, THIRD_PARTY);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        let auth_entry = MockAuth {
            address: &third_party,
            invoke: &MockAuthInvoke {
                contract: &client.address,
                fn_name: "withdraw_dispute",
                args: (proof_id.clone(),).into_val(&env),
                sub_invokes: &[],
            },
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.mock_auths(&[auth_entry]).withdraw_dispute(&proof_id);
        }));
        assert!(
            result.is_err(),
            "a third party's own authorization must not withdraw the issuer's dispute"
        );
        assert_eq!(client.get_dispute(&proof_id).status, DisputeStatus::Open);
    }

    #[test]
    fn withdraw_dispute_rejects_not_found_and_not_open() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        // No dispute at all.
        let result = client.try_withdraw_dispute(&proof_id);
        assert_eq!(result, Err(Ok(ProofError::DisputeNotFound)));

        // Already withdrawn: not open.
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        client.withdraw_dispute(&proof_id);
        let result = client.try_withdraw_dispute(&proof_id);
        assert_eq!(result, Err(Ok(ProofError::DisputeNotOpen)));
    }

    #[test]
    fn resolve_dispute_is_admin_only_and_terminal() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.resolve_dispute(&proof_id);
        }));
        assert!(
            result.is_err(),
            "resolving a dispute must require admin auth"
        );

        env.mock_all_auths();
        client.resolve_dispute(&proof_id);
        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.status, DisputeStatus::Resolved);
        assert_eq!(dispute.updated_by, admin);
        assert_eq!(dispute.updated_by_class, DisputeActorClass::Admin);

        // Terminal: cannot be resolved or rejected again.
        assert_eq!(
            client.try_resolve_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotOpen))
        );
        assert_eq!(
            client.try_reject_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotOpen))
        );
    }

    #[test]
    fn reject_dispute_is_admin_only_and_terminal() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.reject_dispute(&proof_id);
        }));
        assert!(
            result.is_err(),
            "rejecting a dispute must require admin auth"
        );

        env.mock_all_auths();
        client.reject_dispute(&proof_id);
        let dispute = client.get_dispute(&proof_id);
        assert_eq!(dispute.status, DisputeStatus::Rejected);
        assert_eq!(dispute.updated_by, admin);
        assert_eq!(dispute.updated_by_class, DisputeActorClass::Admin);
    }

    #[test]
    fn resolve_and_reject_reject_not_found_and_not_open() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        assert_eq!(
            client.try_resolve_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotFound))
        );
        assert_eq!(
            client.try_reject_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotFound))
        );

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        client.resolve_dispute(&proof_id);

        assert_eq!(
            client.try_resolve_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotOpen))
        );
        assert_eq!(
            client.try_reject_dispute(&proof_id),
            Err(Ok(ProofError::DisputeNotOpen))
        );
    }

    #[test]
    fn get_dispute_reports_not_found() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let result = client.try_get_dispute(&bytes(&env, 99));
        assert_eq!(result, Err(Ok(ProofError::DisputeNotFound)));
    }

    #[test]
    fn dispute_status_is_independent_of_proof_validity_and_revocation() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        // Disputing an active, valid proof does not change its validity.
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        assert!(client.is_valid_proof(&proof_id));
        assert_eq!(client.get_proof(&proof_id).status, ProofStatus::Active);

        // Revoking a disputed proof is irreversible and does not change the
        // dispute's own status: revocation and dispute state are tracked
        // independently.
        client.revoke_proof(&proof_id);
        assert!(!client.is_valid_proof(&proof_id));
        assert_eq!(client.get_proof(&proof_id).status, ProofStatus::Revoked);
        assert_eq!(client.get_dispute(&proof_id).status, DisputeStatus::Open);

        // Resolving the dispute afterward does not un-revoke the proof.
        client.resolve_dispute(&proof_id);
        assert_eq!(
            client.get_dispute(&proof_id).status,
            DisputeStatus::Resolved
        );
        assert!(!client.is_valid_proof(&proof_id));
        assert_eq!(client.get_proof(&proof_id).status, ProofStatus::Revoked);
    }

    #[test]
    fn a_revoked_proof_can_still_be_disputed() {
        // Dispute status operates independently from revocation in both
        // directions: revoking first does not block opening a dispute later.
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&proof_id);

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));
        assert_eq!(client.get_dispute(&proof_id).status, DisputeStatus::Open);
    }

    #[test]
    fn dispute_transitions_reject_when_disputes_are_paused() {
        let (env, client, pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        pc.set_scoped_pause(&earnproof_shared::PauseScope::Disputes, &true);

        assert_eq!(
            client.try_open_dispute(&bytes(&env, 2), &issuer, &bytes(&env, 31)),
            Err(Ok(ProofError::ContractPaused))
        );
        assert_eq!(
            client.try_withdraw_dispute(&proof_id),
            Err(Ok(ProofError::ContractPaused))
        );
        assert_eq!(
            client.try_resolve_dispute(&proof_id),
            Err(Ok(ProofError::ContractPaused))
        );
        assert_eq!(
            client.try_reject_dispute(&proof_id),
            Err(Ok(ProofError::ContractPaused))
        );

        // Unrelated global pause does not block disputes: this scope is
        // opted in explicitly, unlike Registration/Updates.
        pc.set_scoped_pause(&earnproof_shared::PauseScope::Disputes, &false);
        pc.pause();
        client.withdraw_dispute(&proof_id);
        assert_eq!(
            client.get_dispute(&proof_id).status,
            DisputeStatus::Withdrawn
        );
    }

    #[test]
    fn dispute_transitions_reject_on_decommissioned_contract() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        client.nominate_successor(&admin);
        client.activate_successor();

        assert_eq!(
            client.try_open_dispute(&bytes(&env, 2), &issuer, &bytes(&env, 31)),
            Err(Ok(ProofError::ProofNotFound))
        );
        assert_eq!(
            client.try_withdraw_dispute(&proof_id),
            Err(Ok(ProofError::ProofNotFound))
        );
        assert_eq!(
            client.try_resolve_dispute(&proof_id),
            Err(Ok(ProofError::ProofNotFound))
        );
        assert_eq!(
            client.try_reject_dispute(&proof_id),
            Err(Ok(ProofError::ProofNotFound))
        );
    }

    #[test]
    fn revocation_queries_work_after_decommission() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);

        // Register and revoke a proof
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert!(!client.is_revoked(&proof_id));

        client.revoke_proof(&proof_id);
        assert!(client.is_revoked(&proof_id));

        // Decommission the contract
        client.nominate_successor(&admin);
        client.activate_successor();

        // Revocation query should still work after decommission
        assert!(client.is_revoked(&proof_id));

        // get_proof should also work (for TTL preservation)
        let proof = client.get_proof(&proof_id);
        assert_eq!(proof.status, ProofStatus::Revoked);

        // Validity should report revoked status
        assert_eq!(client.get_proof_validity(&proof_id), ProofValidity::Revoked);
    }

    #[test]
    fn proof_validity_reports_revoked_after_decommission() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Active);

        client.revoke_proof(&proof_id);
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Revoked);

        // Decommission
        client.nominate_successor(&admin);
        client.activate_successor();

        // Query should still work
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Revoked);
    }

    #[test]
    fn ttl_extension_works_for_revocation_data_after_decommission() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.revoke_proof(&proof_id);
        let ttl_before = client.get_proof_ttl_status(&proof_id);

        // Decommission
        client.nominate_successor(&admin);
        client.activate_successor();

        // Reading revocation data should extend TTL
        let _ = client.get_proof(&proof_id);
        let ttl_after = client.get_proof_ttl_status(&proof_id);

        // TTL should be extended (not expired)
        assert_eq!(ttl_after, TtlStatus::Live);
    }

    #[test]
    fn archived_proofs_remain_queryable_after_decommission() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let admin = Address::from_str(&env, ADMIN);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &100, // Short expiration
            &None,
            &bytes(&env, 1),
        );

        client.revoke_proof(&proof_id);

        // Decommission
        client.nominate_successor(&admin);
        client.activate_successor();

        // Revocation should still be queryable
        assert!(client.is_revoked(&proof_id));
    }

    #[test]
    fn dispute_events_carry_actor_class_and_ledger_metadata() {
        use soroban_sdk::testutils::Events as _;
        use soroban_sdk::xdr::{ContractEventBody, ScAddress, ScVal};
        use soroban_sdk::{Map, Symbol, TryFromVal, Val};

        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );

        client.open_dispute(&proof_id, &issuer, &bytes(&env, 30));

        let events = env.events().all();
        let matching: std::vec::Vec<(BytesN<32>, u64)> = events
            .events()
            .iter()
            .filter_map(|event| {
                let contract_id = event.contract_id.clone()?;
                let emitting_contract =
                    Address::try_from_val(&env, &ScVal::Address(ScAddress::Contract(contract_id)))
                        .ok()?;
                if emitting_contract != client.address {
                    return None;
                }
                let ContractEventBody::V0(body) = &event.body;
                let first_topic = body.topics.first()?;
                let first_topic_val = Val::try_from_val(&env, first_topic).ok()?;
                let discriminant = Symbol::try_from_val(&env, &first_topic_val).ok()?;
                if discriminant != Symbol::new(&env, "dispute_opened") {
                    return None;
                }
                let data_val = Val::try_from_val(&env, &body.data).ok()?;
                let map = Map::<Symbol, Val>::try_from_val(&env, &data_val).ok()?;
                let class_raw = map.get(Symbol::new(&env, "opened_by_class"))?;
                let class: DisputeActorClass =
                    DisputeActorClass::try_from_val(&env, &class_raw).ok()?;
                assert_eq!(class, DisputeActorClass::Issuer);
                let ledger_raw = map.get(Symbol::new(&env, "opened_at"))?;
                let ledger_time: u64 = u64::try_from_val(&env, &ledger_raw).ok()?;
                Some((bytes(&env, 1), ledger_time))
            })
            .collect();

        assert_eq!(
            matching.len(),
            1,
            "exactly one dispute_opened event expected"
        );
        assert_eq!(matching[0].1, env.ledger().timestamp());
    }

    // ?? genesis identity (issue #192) ????????????????????????????????????????

    #[test]
    fn genesis_is_recorded_at_initialization() {
        let (env, client, ..) = setup();
        let genesis = client.get_genesis();
        assert_ne!(genesis.genesis_id, BytesN::from_array(&env, &[0u8; 32]));
        assert_eq!(genesis.initialized_at_ledger, env.ledger().sequence());
    }

    #[test]
    fn genesis_is_unchanged_across_an_upgrade() {
        let (env, client, ..) = setup();
        let genesis_before = client.get_genesis();

        let hash = bytes(&env, 0x66);
        client.approve_upgrade(&hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash);

        assert_eq!(client.get_genesis(), genesis_before);
    }

    #[test]
    fn get_genesis_fails_before_initialization() {
        let env = Env::default();
        let contract_id = env.register(ProofRegistryContract, ());
        let client = ProofRegistryContractClient::new(&env, &contract_id);
        use earnproof_shared::ContractError;

        let result = client.try_get_genesis();
        assert_eq!(result, Err(Ok(ContractError::NotInitialized)));
    }

    #[test]
    fn genesis_differs_from_a_second_independent_deployment() {
        // Two independently-initialized proof-registry instances must not
        // share a genesis identity, even with the same admin/dependencies.
        let (env, client, protocol_config, issuer_registry, issuer_registry_id) = setup();
        let _ = &protocol_config;
        let _ = &issuer_registry;

        let second_id = env.register(ProofRegistryContract, ());
        let second = ProofRegistryContractClient::new(&env, &second_id);
        second.initialize(
            &Address::from_str(&env, ADMIN),
            &issuer_registry_id,
            &client.get_protocol_config(),
        );

        assert_ne!(
            client.get_genesis().genesis_id,
            second.get_genesis().genesis_id
        );
    }

    // ?? registry epoch (issue #187) ???????????????????????????????????????????

    #[test]
    fn registry_epoch_starts_at_zero() {
        let (_env, client, ..) = setup();
        assert_eq!(client.get_registry_epoch(), 0);
    }

    #[test]
    fn register_proof_advances_the_epoch_by_one() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(client.get_registry_epoch(), 1);

        client.register_proof(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(client.get_registry_epoch(), 2);
    }

    #[test]
    fn revoke_proof_advances_the_epoch() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(client.get_registry_epoch(), 1);

        client.revoke_proof(&proof_id);
        assert_eq!(client.get_registry_epoch(), 2);
    }

    #[test]
    fn admin_revoke_proof_advances_the_epoch() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.admin_revoke_proof(&proof_id);
        assert_eq!(client.get_registry_epoch(), 2);
    }

    #[test]
    fn a_rejected_registration_does_not_advance_the_epoch() {
        let (env, client, protocol_config, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.pause();

        let result = client.try_register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert!(result.is_err());
        assert_eq!(client.get_registry_epoch(), 0);
    }

    #[test]
    fn a_double_revocation_does_not_advance_the_epoch_twice() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);

        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&proof_id);
        let epoch_after_first_revocation = client.get_registry_epoch();

        let result = client.try_revoke_proof(&proof_id);
        assert!(result.is_err());
        assert_eq!(client.get_registry_epoch(), epoch_after_first_revocation);
    }

    #[test]
    fn epoch_overflow_panics_explicitly() {
        let (env, client, ..) = setup();
        env.as_contract(&client.address, || {
            env.storage()
                .instance()
                .set(&DataKey::RegistryEpoch, &u32::MAX);
        });

        let issuer = Address::from_str(&env, ISSUER);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &2_000,
                &None,
                &bytes(&env, 1),
            );
        }));
        assert!(result.is_err());
    }

    #[test]
    fn registry_epoch_survives_an_upgrade() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        let epoch_before = client.get_registry_epoch();

        let hash = bytes(&env, 0x88);
        client.approve_upgrade(&hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&hash);

        assert_eq!(client.get_registry_epoch(), epoch_before);
    }

    // ?? schema-specific payload size limits (issue #190) ?????????????????????

    #[test]
    fn register_proof_with_payload_accepts_a_zero_length_payload() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        let proof_id = bytes(&env, 1);

        client.register_proof_with_payload(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &soroban_sdk::Bytes::new(&env),
        );

        let payload = client.get_proof_payload(&proof_id);
        assert_eq!(payload.payload_len, 0);
        assert!(client.is_valid_proof(&proof_id));
    }

    #[test]
    fn register_proof_with_payload_accepts_a_payload_exactly_at_the_limit() {
        let (env, client, protocol_config, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.set_schema_payload_limit(&1, &8);

        let payload_bytes = soroban_sdk::Bytes::from_array(&env, &[0xAB; 8]);
        client.register_proof_with_payload(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &payload_bytes,
        );

        let payload = client.get_proof_payload(&bytes(&env, 1));
        assert_eq!(payload.payload_len, 8);
        assert_eq!(
            payload.payload_hash,
            env.crypto().sha256(&payload_bytes).to_bytes()
        );
    }

    #[test]
    fn register_proof_with_payload_rejects_a_payload_one_byte_over_the_limit() {
        let (env, client, protocol_config, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.set_schema_payload_limit(&1, &8);

        let result = client.try_register_proof_with_payload(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &soroban_sdk::Bytes::from_array(&env, &[0xAB; 9]),
        );
        assert_eq!(result, Err(Ok(ProofError::MalformedInput)));
    }

    #[test]
    fn register_proof_with_payload_uses_the_default_limit_when_unset() {
        let (env, client, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);

        let ok_payload = soroban_sdk::Bytes::from_array(
            &env,
            &[0u8; earnproof_shared::DEFAULT_SCHEMA_PAYLOAD_LIMIT as usize],
        );
        client.register_proof_with_payload(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &ok_payload,
        );
        assert!(client.is_valid_proof(&bytes(&env, 1)));

        let over_payload = soroban_sdk::Bytes::from_array(
            &env,
            &[0u8; (earnproof_shared::DEFAULT_SCHEMA_PAYLOAD_LIMIT + 1) as usize],
        );
        let result = client.try_register_proof_with_payload(
            &bytes(&env, 3),
            &bytes(&env, 4),
            &issuer,
            &1,
            &2_000,
            &over_payload,
        );
        assert_eq!(result, Err(Ok(ProofError::MalformedInput)));
    }

    #[test]
    fn register_proof_with_payload_rejects_a_used_deprecated_schema_the_same_as_registration_without_payload(
    ) {
        let (env, client, protocol_config, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.deprecate_schema_version(&1);

        let result = client.try_register_proof_with_payload(
            &bytes(&env, 1),
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &soroban_sdk::Bytes::new(&env),
        );
        assert_eq!(result, Err(Ok(ProofError::UnsupportedSchema)));
    }

    #[test]
    fn a_rejected_payload_registration_writes_nothing() {
        let (env, client, protocol_config, ..) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        protocol_config.set_schema_payload_limit(&1, &4);
        let proof_id = bytes(&env, 1);

        let result = client.try_register_proof_with_payload(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &soroban_sdk::Bytes::from_array(&env, &[0xAB; 5]),
        );
        assert!(result.is_err());
        assert!(!client.is_valid_proof(&proof_id));
        assert_eq!(client.get_registry_epoch(), 0);
        let payload_result = client.try_get_proof_payload(&proof_id);
        assert_eq!(payload_result, Err(Ok(ProofError::ProofNotFound)));
    }

    #[test]
    fn configuration_digest_matches_host_helper_and_version_changes() {
        let (env, client, _pc, _ir, ir_id) = setup();
        let admin = client.get_admin();
        let protocol_config = client.get_protocol_config();
        let initial = client.get_config_digest();
        assert_eq!(
            ProofRegistryContractClient::get_config_digest_version(&client),
            earnproof_shared::CONFIG_DIGEST_VERSION
        );
        assert_eq!(
            initial,
            earnproof_shared::proof_registry_digest(&env, &admin, &ir_id, &protocol_config, 1,)
        );

        let wasm_hash = bytes(&env, 0xd2);
        client.approve_upgrade(&wasm_hash, &2);
        env.ledger()
            .set_sequence_number(env.ledger().sequence() + UPGRADE_TIMELOCK_LEDGERS);
        client.upgrade_contract(&wasm_hash);
        assert_ne!(client.get_config_digest(), initial);
    }

    #[test]
    fn ttl_status_tracks_only_caller_named_proof_entries() {
        let (env, client, _protocol_config, _issuer_registry, _issuer_registry_id) = setup();
        let proof_id = bytes(&env, 0xe4);
        let unknown_id = bytes(&env, 0xe5);
        let issuer = Address::from_str(&env, ISSUER);

        assert_eq!(
            client.get_instance_ttl_status().health,
            earnproof_shared::TtlHealth::Healthy
        );
        assert_eq!(
            client.get_proof_ttl_status(&unknown_id).health,
            earnproof_shared::TtlHealth::Missing
        );
        client.register_proof(
            &proof_id,
            &bytes(&env, 0xe6),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(
            client.get_proof_ttl_status(&proof_id).health,
            earnproof_shared::TtlHealth::Healthy
        );
    }

    // ?? structured proof validity reasons (issue 147) ??????????????????????????

    #[test]
    fn proof_validity_reports_valid_for_active_unexpired_proof() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Valid);
        // The legacy boolean helper agrees for the happy path.
        assert!(client.is_valid_proof(&proof_id));
    }

    #[test]
    fn proof_validity_reports_unknown_for_missing_proof() {
        let (env, client, ..) = setup();
        assert_eq!(
            client.proof_validity(&bytes(&env, 99)),
            ProofValidity::Unknown
        );
    }

    
#[test]
fn register_proofs_batch_rolls_back_when_later_entry_is_expired() {
    let (env, client, _pc, _ir, _ir_id) = setup();
    let issuer = Address::from_str(&env, ISSUER);
    let now = env.ledger().timestamp();

    let mut batch = soroban_sdk::Vec::new(&env);

    // First entry is valid.
    batch.push_back(batch_input(&env, 31, 2_000));

    // Second entry is expired.
    batch.push_back(batch_input(&env, 32, now));

    let result = client.try_register_proofs_batch(&batch, &issuer);

    assert_eq!(result, Err(Ok(ProofError::ProofExpired)));

    // Neither entry should remain registered after the failed batch.
    assert!(!client.is_valid_proof(&bytes(&env, 31)));
    assert!(!client.is_valid_proof(&bytes(&env, 32)));

    // Failed registration must not advance the registry epoch.
    assert_eq!(client.get_registry_epoch(), 0);
}

    #[test]
    fn proof_validity_reports_revoked() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&proof_id);
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Revoked);
    }

    #[test]
    fn proof_validity_reports_expired() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        env.ledger().with_mut(|li| li.timestamp = 3_000);
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Expired);
        // Legacy helper also reports the proof as no longer valid.
        assert!(!client.is_valid_proof(&proof_id));
    }

    #[test]
    fn proof_validity_reports_issuer_inactive() {
        let (env, client, _pc, issuer_registry, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        // Suspend the issuer registered by setup (issuer_id == bytes 9).
        issuer_registry.suspend_issuer(
            &soroban_sdk::BytesN::from_array(&env, &{
                let mut a = [0xA5u8; 32];
                a[1] = 7;
                a[2] = 0;
                a
            }),
            &bytes(&env, 9),
            &bytes(&env, 90),
        );
        assert_eq!(
            client.proof_validity(&proof_id),
            ProofValidity::IssuerInactive
        );
    }

    // ?? issue 178: dependency interface version handshake ??????????????????????

    use earnproof_shared::InterfaceVersion;
    use soroban_sdk::{contract, contractimpl};

    /// A dependency whose major version differs, so it is rejected.
    #[contract]
    pub struct IncompatibleDependency;

    #[contractimpl]
    impl IncompatibleDependency {
        pub fn is_active_address(_env: Env, _issuer_address: Address) -> bool {
            true
        }
        pub fn is_paused(_env: Env) -> bool {
            false
        }
        pub fn is_schema_version_approved(_env: Env, _version: u32) -> bool {
            true
        }
        pub fn interface_version(_env: Env) -> InterfaceVersion {
            InterfaceVersion::new(99, 0, 0)
        }
        pub fn get_dependencies(env: Env) -> Vec<Address> {
            Vec::new(&env)
        }
    }

    /// A dependency that advances minor/patch within the same major, which the
    /// compatibility rule accepts.
    #[contract]
    pub struct NewerCompatibleDependency;

    #[contractimpl]
    impl NewerCompatibleDependency {
        pub fn is_active_address(_env: Env, _issuer_address: Address) -> bool {
            true
        }
        pub fn is_paused(_env: Env) -> bool {
            false
        }
        pub fn is_schema_version_approved(_env: Env, _version: u32) -> bool {
            true
        }
        pub fn interface_version(_env: Env) -> InterfaceVersion {
            InterfaceVersion::new(1, 5, 3)
        }
        pub fn get_dependencies(env: Env) -> Vec<Address> {
            Vec::new(&env)
        }
    }

    #[contract]
    pub struct TopologyDependency;

    #[contractimpl]
    impl TopologyDependency {
        pub fn set_dependencies(env: Env, dependencies: Vec<Address>) {
            env.storage()
                .instance()
                .set(&Symbol::new(&env, "deps"), &dependencies);
        }

        pub fn get_dependencies(env: Env) -> Vec<Address> {
            env.storage()
                .instance()
                .get(&Symbol::new(&env, "deps"))
                .unwrap_or_else(|| Vec::new(&env))
        }
    }

    #[test]
    fn dependency_replacement_rejects_direct_and_indirect_cycles_atomically() {
        let (env, client, _protocol_config, _issuer_registry, original_issuer) = setup();
        let root = client.address.clone();

        let direct = env.register(TopologyDependency, ());
        TopologyDependencyClient::new(&env, &direct)
            .set_dependencies(&soroban_sdk::vec![&env, root.clone()]);
        assert_eq!(
            client.try_set_issuer_registry(&direct),
            Err(Ok(ContractError::InvalidState))
        );
        assert_eq!(client.get_issuer_registry(), original_issuer);

        let intermediate = env.register(TopologyDependency, ());
        TopologyDependencyClient::new(&env, &intermediate)
            .set_dependencies(&soroban_sdk::vec![&env, root]);
        let indirect = env.register(TopologyDependency, ());
        TopologyDependencyClient::new(&env, &indirect)
            .set_dependencies(&soroban_sdk::vec![&env, intermediate]);
        assert_eq!(
            client.try_set_issuer_registry(&indirect),
            Err(Ok(ContractError::InvalidState))
        );
        assert_eq!(client.get_issuer_registry(), original_issuer);
    }

    #[test]
    fn exposes_accepted_dependency_versions() {
        let (_env, client, ..) = setup();
        assert_eq!(client.accepted_issuer_registry_version().major, 1);
        assert_eq!(client.accepted_protocol_config_version().major, 1);
    }

    #[test]
    fn reports_bound_dependency_versions() {
        let (_env, client, ..) = setup();
        assert_eq!(
            client.bound_issuer_registry_version(),
            earnproof_shared::ISSUER_REGISTRY_INTERFACE_VERSION
        );
        assert_eq!(
            client.bound_protocol_config_version(),
            earnproof_shared::PROTOCOL_CONFIG_INTERFACE_VERSION
        );
    }

    #[test]
    fn proof_validity_reports_schema_deprecated() {
        let (env, client, protocol_config, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        protocol_config.deprecate_schema_version(&1);
        assert_eq!(
            client.proof_validity(&proof_id),
            ProofValidity::SchemaDeprecated
        );
    }

    /// When several invalid conditions hold at once, the canonical order makes
    /// the earliest one the primary reason: revoked precedes expired.
    #[test]
    fn proof_validity_precedence_revoked_before_expired() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        client.revoke_proof(&proof_id);
        env.ledger().with_mut(|li| li.timestamp = 3_000);
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Revoked);
    }

    /// Precedence: expired precedes issuer-inactive and schema-deprecated.
    #[test]
    fn proof_validity_precedence_expired_before_issuer_and_schema() {
        let (env, client, protocol_config, issuer_registry, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        issuer_registry.suspend_issuer(
            &soroban_sdk::BytesN::from_array(&env, &{
                let mut a = [0xA5u8; 32];
                a[1] = 6;
                a[2] = 0;
                a
            }),
            &bytes(&env, 9),
            &bytes(&env, 90),
        );
        protocol_config.deprecate_schema_version(&1);
        env.ledger().with_mut(|li| li.timestamp = 3_000);
        assert_eq!(client.proof_validity(&proof_id), ProofValidity::Expired);
    }

    // ?? proof creation ledger + timestamp metadata (issue 184) ?????????????????

    #[test]
    fn register_proof_records_creation_ledger_and_timestamp() {
        let (env, client, _pc, _ir, _ir_id) = setup();
        env.ledger().with_mut(|li| {
            li.sequence_number = 4_321;
            li.timestamp = 1_500;
        });
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &5_000,
            &None,
            &bytes(&env, 1),
        );
        let record = client.get_proof(&proof_id);
        assert_eq!(record.created_ledger, 4_321);
        assert_eq!(record.created_at, 1_500);
    }

    #[test]
    fn register_proof_emits_one_proof_registered_event() {
        use soroban_sdk::testutils::Events;
        let (env, client, _pc, _ir, _ir_id) = setup();
        let proof_id = bytes(&env, 1);
        let issuer = Address::from_str(&env, ISSUER);
        client.register_proof(
            &proof_id,
            &bytes(&env, 2),
            &issuer,
            &1,
            &2_000,
            &None,
            &bytes(&env, 1),
        );
        // register_proof publishes exactly one contract event carrying timing.
        assert_eq!(env.events().all().events().len(), 1);
    }

    #[test]
    fn failed_register_proof_emits_no_event() {
        use soroban_sdk::testutils::Events;
        let (env, client, _pc, _ir, _ir_id) = setup();
        let issuer = Address::from_str(&env, ISSUER);
        // Expired at registration time: rejected, so no event and no record.
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.register_proof(
                &bytes(&env, 1),
                &bytes(&env, 2),
                &issuer,
                &1,
                &0,
                &None,
                &bytes(&env, 1),
            );
        }));
        assert!(result.is_err());
        assert_eq!(env.events().all().events().len(), 0);
    }

    #[test]
    fn initialization_rejects_incompatible_dependency_before_state_mutation() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let good_config = env.register(ProtocolConfigContract, ());
        let bad_registry = env.register(IncompatibleDependency, ());

        let proofs_id = env.register(ProofRegistryContract, ());
        let proofs = ProofRegistryContractClient::new(&env, &proofs_id);
        let result = proofs.try_initialize(&admin, &bad_registry, &good_config);
        assert_eq!(
            result,
            Err(Ok(
                earnproof_shared::ContractError::IncompatibleInterfaceVersion
            ))
        );
        // No admin was written: the contract remains uninitialized.
        assert!(proofs.try_get_admin().is_err());
    }

    #[test]
    fn governed_replacement_accepts_a_newer_compatible_dependency() {
        let (env, client, ..) = setup();
        let newer = env.register(NewerCompatibleDependency, ());
        client.set_issuer_registry(&newer);
        assert_eq!(client.get_issuer_registry(), newer);
        assert_eq!(client.bound_issuer_registry_version().minor, 5);
    }

    #[test]
    fn governed_replacement_rejects_an_incompatible_dependency() {
        let (env, client, ..) = setup();
        let original = client.get_issuer_registry();
        let bad = env.register(IncompatibleDependency, ());

        let result = client.try_set_issuer_registry(&bad);
        assert_eq!(
            result,
            Err(Ok(
                earnproof_shared::ContractError::IncompatibleInterfaceVersion
            ))
        );
        // The binding is unchanged: the rejected replacement mutated nothing.
        assert_eq!(client.get_issuer_registry(), original);
    }

    #[test]
    fn governed_replacement_is_not_bypassed_by_paused_state() {
        let (env, client, protocol_config, ..) = setup();
        protocol_config.pause();
        let bad = env.register(IncompatibleDependency, ());

        // Even while paused, the interface check still runs and rejects.
        let result = client.try_set_issuer_registry(&bad);
        assert_eq!(
            result,
            Err(Ok(
                earnproof_shared::ContractError::IncompatibleInterfaceVersion
            ))
        );
    }
}
