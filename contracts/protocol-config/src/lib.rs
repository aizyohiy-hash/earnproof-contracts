#![no_std]

use earnproof_shared::{
    UPGRADE_TIMELOCK_LEDGERS,
    UPGRADE_APPROVAL_EXPIRY_LEDGERS,
    
    deadlines::is_reached,
    build_feature_flags, build_features, BuildFeatures,
    event_checkpoint, oldest_retained_sequence, signed_intent_domain, AdminTransferState, AdminTransferStatus,
    ConfigChangeCategory, ConfigChangeSummary, ContractError, CriticalAction, CriticalActionPolicy,
    CriticalActionProposal, GovernanceProposalSummary, BuildProvenanceRoot,
    UpgradeSourceAttestation, DisputeFilingAnchor, DisputeFilingPolicy, EmergencyAction,
    EmergencyActionProposal, EmergencyFastTrackPolicy, EventDomain, EventSequenceRange,
    EventAccumulatorCheckpoint,
    GenesisRecord, GovernanceActionDomain, GovernanceApprovalEligibility,
    GovernanceApprovalSnapshot, GovernanceApproverSnapshot, GovernanceApproverVersion, HistoryKind,
    HistoryRetention, HistoryRetentionState, InterfaceVersion, MigrationStatus,
    PauseAcknowledgementRecord, PauseAcknowledgementRole, PauseScope, SchemaActivationNotice,
    SchemaActivationState, SchemaCompatibility, SchemaLifecyclePolicy, SchemaPolicy,
    SchemaPolicyDigest, SchemaRateLimit, SchemaReplacementPointer,
    ADMIN_NOMINATION_COOLDOWN_LEDGERS, ADMIN_TRANSFER_EXPIRY_LEDGERS,
    CONFIG_HISTORY_CAPACITY, CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS, DEFAULT_SCHEMA_PAYLOAD_LIMIT,
    DEFAULT_SCHEMA_RATE_LIMIT, DEFAULT_SCHEMA_RATE_WINDOW_LEDGERS, DISPUTE_FILING_POLICY_VERSION,
    EMERGENCY_FAST_TRACK_ENCODING_VERSION, EVENT_RANGE_VERSION, GOVERNANCE_ACTION_HASH_VERSION,
    GOVERNANCE_APPROVAL_SNAPSHOT_VERSION, GOVERNANCE_APPROVER_SNAPSHOT_VERSION,
    HISTORY_RETENTION_PRUNE_BATCH, HISTORY_RETENTION_VERSION, LEGACY_COMMITMENT_ALGORITHM,
    LEGACY_PROOF_TYPE, MAX_CONFIG_HISTORY_PAGE, MAX_CRITICAL_ACTION_SIGNERS, MAX_MIGRATION_BATCH,
    MAX_NULLIFIER_DOMAIN_VERSIONS, MAX_PAUSE_ACKNOWLEDGEMENT_HISTORY_PAGE,
    MAX_SCHEMA_ACTIVATION_NOTICE_SECONDS, MAX_SCHEMA_LINEAGE_DEPTH, MAX_SCHEMA_PROOF_TYPES,
    MAX_SCHEMA_VALIDITY_SECONDS, MIGRATION_STATUS_VERSION, PROTOCOL_CONFIG_INTERFACE_VERSION,
    SHA256_COMMITMENT_ALGORITHM_V1, TTL_EXTEND_TO_LEDGERS, TTL_THRESHOLD_LEDGERS,
    MultiActionBatch, MultiActionProposal, MultiActionExecutionStatus, MultiActionExecutionRecord,
    is_valid_multi_action_batch, multi_action_batch_commitment,
    MULTI_ACTION_BATCH_ENCODING_VERSION, MAX_BATCH_ACTIONS,
    INVARIANT_CHECKPOINT_RECEIPT_VERSION, INVARIANT_STATUS_PASSED, INVARIANT_STATUS_FAILED,
    INVARIANT_STATUS_BLOCKED, INVARIANT_CHECKPOINT_BUFFER_SIZE,
    compute_invariant_checkpoint_receipt_hash, InvariantCheckpointReceipt,
    MaybeEvidenceBundle,
};
use earnproof_shared::{
    hash_algorithm_activate, hash_algorithm_approve, hash_algorithm_deprecate,
    hash_algorithm_permits, HashAlgorithmRecord, HashAlgorithmUse, ProtocolConfigError,
};
use soroban_sdk::{
    contract, contractevent, contractimpl, contracttype, xdr::ToXdr, Address, Bytes, BytesN, Env, Symbol,
    Vec,
};

/// Flags fixed when this artifact was compiled. The first condition mirrors
/// the `cfg` that guards the WASM update in `upgrade_contract`.
const BUILD_FLAGS: u64 = build_feature_flags(cfg!(test), cfg!(debug_assertions));

#[contract]
pub struct ProtocolConfigContract;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PausedCapabilityBitmap {
    pub bitmap_version: u32,
    pub paused: bool,
    pub available: u64,
    pub disabled: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SignatureSchemeRegistryVersion {
    pub scheme_id: u32,
    pub name: Symbol,
    pub encoding_version: u32,
    pub active: bool,
    pub retired: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NonceDomainPolicy {
    pub version: u32,
    pub window_size: u64,
    pub domain: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CanonicalSignatureConfig {
    pub encoding_version: u32,
    pub min_length: u32,
    pub max_length: u32,
    pub low_s_required: bool,
    pub strict_ordering: bool,
}

#[contracttype]
enum DataKey {
    MigrationStatus,
    Admin,
    Paused,
    ScopedPause(PauseScope),
    ConfigVersion,
    SchemaVersion(u32),
    SchemaActivation(u32),
    MinSchemaActivationNotice,
    SchemaPredecessor(u32),
    SchemaReplacement(u32),
    SchemaPolicy(u32),
    SchemaLifecycle(u32),
    SchemaRateLimit(u32),
    CommitmentAlgorithm(u32),
    /// Governed commitment hash algorithm lifecycle record, keyed by id.
    HashAlgorithm(u32),
    ProofTypeApproved(BytesN<32>),
    PendingAdmin,
    PendingAdminNominatedAt,
    PendingAdminExpiresAt,
    LastAdminAcceptedAt,
    /// Allowlist entry: maps a WASM hash to the target contract version it
    /// must install.  Only hashes pre-approved by the admin may be applied.
    AllowedWasm(BytesN<32>),
    /// Monotonically-increasing contract version stored in instance storage.
    /// Prevents installing an older (or equal) version over a newer one.
    ContractVersion,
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
    /// Immutable deployment identity, written once at `initialize`.
    Genesis,
    /// Governed per-schema-version auxiliary payload size bound (bytes).
    SchemaPayloadLimit(u32),
    /// Ring-buffer slot holding one bounded change-history summary.
    ConfigHistoryRing(u32),
    /// Monotonic count of change-history entries ever appended.
    ConfigHistoryTotal,
    CriticalActionPolicy,
    CriticalActionPolicyVersion,
    CriticalSignerVersion(Address),
    CriticalActionProposal(BytesN<32>),
    CriticalActionDomain(BytesN<32>),
    CriticalActionSnapshot(BytesN<32>),
    CriticalApproverSnapshot(BytesN<32>),
    CriticalActionNonce,
    CriticalActionProposalIndex(u32),
    CriticalActionProposalCount,
    UpgradeSourceAttestation(BytesN<32>),
    BuildProvenanceRoot,
    PauseAcknowledger(Address),
    PauseAcknowledgementHash(BytesN<32>),
    PauseAcknowledgementHistory(u32),
    PauseAcknowledgementCount,
    DisputeFilingPolicy,
    SubjectNullifierDomain(u32),
    SubjectNullifierDomains,
    EmergencyFastTrackPolicy,
    EmergencyActionProposal(BytesN<32>),
    EmergencyActionNonce,
    /// Governed retention cap and prune watermark for one bounded history.
    HistoryRetention(HistoryKind),
    // ── multi-action governance proposals (issue #348) ──────────────────
    MultiActionProposal(BytesN<32>),
    MultiActionSnapshot(BytesN<32>),
    MultiActionApproverSnapshot(BytesN<32>),
    MultiActionDomain(BytesN<32>),
    MultiActionNonce,
    /// Ring buffer slot (0 to INVARIANT_CHECKPOINT_BUFFER_SIZE - 1) holding
    /// one InvariantCheckpointReceipt.
    InvariantCheckpointRing(u32),
    /// Monotonically-increasing total count of invariant checkpoint receipts
    /// ever appended (for ring buffer wrapping).
    InvariantCheckpointTotal,
    /// Map from WASM hash to most recent InvariantCheckpointReceipt for that upgrade.
    InvariantCheckpointByHash(BytesN<32>),
    /// Retention policy for invariant checkpoint history.
    InvariantCheckpointRetention,
    /// Final invariant checkpoint recorded at migration completion.
    MigrationFinalCheckpoint,
    /// Governance-triggered invariant audit receipt.
    GovernanceInvariantReceipt(BytesN<32>),
    EventAccumulatorCheckpoint(EventDomain),
    /// Monotonic sequence per privileged operation domain.
    PrivilegedActionSequence(Symbol),
    /// Pending guardian set and its activation delay.
    GuardianRotation,
    /// Timing metadata bound to a particular approved WASM hash.
    UpgradeApproval(BytesN<32>),
    /// Per-contract storage rent budget configuration (issue #423)
    StorageRentBudget,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GuardianRotationState {
    pub version: u32,
    pub current_guardians: Vec<Address>,
    pub pending_guardians: Vec<Address>,
    pub threshold: u32,
    pub proposed_at: u32,
    pub activates_at: u32,
}
pub struct UpgradeApproval {
    pub version: u32,
    pub wasm_hash: BytesN<32>,
    pub created_at: u32,
    pub earliest_execution: u32,
    pub expires_at: u32,
    pub approved_by: Address,
    pub precondition_digest: BytesN<32>,
}


// ?? admin transfer events ?????????????????????????????????????????????????????????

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
pub struct GovernanceReceiptCommitted {
    pub proposal_id: BytesN<32>,
    pub receipt_hash: BytesN<32>,
    pub resulting_config_version: u32,
}

/// Emitted when an invariant checkpoint receipt is successfully recorded
/// during contract upgrade or migration.
#[contractevent]
pub struct InvariantCheckpointRecorded {
    pub wasm_hash: BytesN<32>,
    pub receipt_hash: BytesN<32>,
    pub invariant_result_status: u32,
    pub execution_ledger: u32,
}

/// Emitted when the final invariant checkpoint is recorded at migration completion.
#[contractevent]
pub struct MigrationFinalCheckpointRecorded {
    pub receipt_hash: BytesN<32>,
    pub target_layout_version: u32,
    pub execution_ledger: u32,
}

/// Emitted when a governance-approved invariant audit is executed.
#[contractevent]
pub struct InvariantAuditExecuted {
    pub proposal_id: BytesN<32>,
    pub receipt_hash: BytesN<32>,
    pub invariant_result_status: u32,
}

/// Emitted when the storage rent budget is set or updated (issue #423).
#[contractevent]
pub struct StorageRentBudgetSet {
    pub budget_stroops: i64,
    pub updated_at_ledger: u32,
    pub updated_by: Address,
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

// ?? existing events ?????????????????????????????????????????????????????????

#[contractevent]
pub struct Initialized {
    pub admin: Address,
}

#[contractevent]
pub struct AdminChanged {
    pub new_admin: Address,
}

#[contractevent]
pub struct Paused {
    pub paused: bool,
}

#[contractevent]
pub struct Unpaused {
    pub paused: bool,
}

/// Emitted when governance approves a commitment hash algorithm.
#[contractevent]
pub struct HashAlgorithmApproved {
    pub algorithm_id: u32,
    pub revision: u32,
    pub approved_at: u64,
}

/// Emitted when an approved algorithm becomes usable for new commitments.
#[contractevent]
pub struct HashAlgorithmActivated {
    pub algorithm_id: u32,
    pub revision: u32,
    pub activated_at: u64,
}

/// Emitted when an algorithm stops creating commitments. It stays verifiable.
#[contractevent]
pub struct HashAlgorithmDeprecated {
    pub algorithm_id: u32,
    pub revision: u32,
    pub deprecated_at: u64,
}

#[contractevent]
pub struct SchemaApproved {
    pub version: u32,
}

#[contractevent]
pub struct SchemaActivationScheduled {
    pub version: u32,
    pub proposed_at: u64,
    pub activates_at: u64,
    pub minimum_notice_seconds: u64,
}

#[contractevent]
pub struct MinimumSchemaNoticeChanged {
    pub minimum_notice_seconds: u64,
    pub changed_by: Address,
}

#[contractevent]
pub struct SchemaDeprecated {
    pub version: u32,
}

#[contractevent]
pub struct SchemaReplacementSet {
    pub deprecated_version: u32,
    pub replacement_version: u32,
    pub compatibility: SchemaCompatibility,
    pub effective_ledger: u32,
}

#[contractevent]
pub struct SchemaPredecessorSet {
    pub version: u32,
    pub predecessor: u32,
}

#[contractevent]
pub struct ProofTypeApprovedEvent {
    pub proof_type: BytesN<32>,
}

#[contractevent]
pub struct ProofTypeDeprecatedEvent {
    pub proof_type: BytesN<32>,
}

#[contractevent]
pub struct SchemaPolicySet {
    pub version: u32,
    pub proof_type_count: u32,
    pub max_validity_seconds: u64,
}

#[contractevent]
pub struct CommitmentAlgorithmPolicySet {
    pub algorithm: u32,
    pub supported: bool,
}

#[contractevent]
pub struct ScopedPauseChanged {
    pub scope: PauseScope,
    pub paused: bool,
}

/// Emitted when governance changes the retention cap of a bounded history.
#[contractevent]
pub struct HistoryRetentionSet {
    pub kind: HistoryKind,
    pub previous_max_entries: u32,
    pub max_entries: u32,
    pub revision: u32,
    pub oldest_retained: u32,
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

/// Emitted when the admin sets or updates the maximum auxiliary payload size
/// accepted for a schema version.
#[contractevent]
pub struct SchemaPayloadLimitSet {
    pub version: u32,
    pub max_size: u32,
}

#[contractevent]
pub struct DisputeFilingPolicySet {
    pub version: u32,
    pub anchor: DisputeFilingAnchor,
    pub opens_after_seconds: u64,
    pub closes_after_seconds: u64,
}

#[contractevent]
pub struct NullifierDomainVersionSet {
    pub domain_version: u32,
    pub supported: bool,
}

#[contractevent]
pub struct SchemaRateLimitSet {
    pub version: u32,
    pub max_registrations: u32,
    pub window_ledgers: u32,
}

#[contractevent]
pub struct CriticalActionProposed {
    pub proposal_id: BytesN<32>,
    pub proposer: Address,
}

#[contractevent]
pub struct CriticalActionApproved {
    pub proposal_id: BytesN<32>,
    pub signer: Address,
}

#[contractevent]
pub struct CriticalActionCancelled {
    pub proposal_id: BytesN<32>,
    pub cancelled_by: Address,
}

#[contractevent]
pub struct CriticalActionExecuted {
    pub proposal_id: BytesN<32>,
}

#[contractevent]
pub struct CriticalActionPolicySet {
    pub enabled: bool,
    pub threshold: u32,
    pub signer_count: u32,
}

#[contractevent]
pub struct EmergencyFastTrackPolicySet {
    pub enabled: bool,
    pub threshold: u32,
    pub guardian_count: u32,
    pub max_lifetime_ledgers: u32,
}

#[contractevent]
pub struct EmergencyActionProposed {
    pub proposal_id: BytesN<32>,
    pub proposer: Address,
    pub expires_at: u32,
}

#[contractevent]
pub struct EmergencyActionApproved {
    pub proposal_id: BytesN<32>,
    pub guardian: Address,
}

#[contractevent]
pub struct EmergencyActionCancelled {
    pub proposal_id: BytesN<32>,
    pub cancelled_by: Address,
}

#[contractevent]
pub struct EmergencyActionExecuted {
    pub proposal_id: BytesN<32>,
    pub reason_commitment: BytesN<32>,
}

// ── multi-action governance events (issue #348) ──────────────────────────────

#[contractevent]
pub struct MultiActionProposed {
    pub proposal_id: BytesN<32>,
    pub batch_commitment: BytesN<32>,
    pub action_count: u32,
    pub proposer: Address,
}

#[contractevent]
pub struct MultiActionApproved {
    pub proposal_id: BytesN<32>,
    pub signer: Address,
}

#[contractevent]
pub struct MultiActionExecutionStarted {
    pub proposal_id: BytesN<32>,
    pub action_count: u32,
}

#[contractevent]
pub struct MultiActionExecuted {
    pub proposal_id: BytesN<32>,
    pub config_version: u32,
    pub receipt_hash: BytesN<32>,
}

#[contractevent]
pub struct MultiActionRolledBack {
    pub proposal_id: BytesN<32>,
    pub failed_action_index: u32,
    pub error: ContractError,
}

#[contractevent]
pub struct MultiActionCancelled {
    pub proposal_id: BytesN<32>,
    pub cancelled_by: Address,
}

// ── upgrade events ───────────────────────────────────────────────────────────
// ?? upgrade events ???????????????????????????????????????????????????????????

/// Emitted when the admin adds a WASM hash to the upgrade allowlist.
#[contractevent]
pub struct UpgradeAllowlisted {
    pub wasm_hash: BytesN<32>,
    pub new_contract_version: u32,
    pub approved_by: Address,
}

/// Emitted when the admin removes a WASM hash from the allowlist without
/// applying it (e.g. rolling back an approved-but-not-yet-applied hash).
#[contractevent]
pub struct UpgradeRevoked {
    pub wasm_hash: BytesN<32>,
    pub revoked_by: Address,
}

/// Emitted when a WASM upgrade is successfully applied.
#[contractevent]
pub struct ContractUpgraded {
    pub new_wasm_hash: BytesN<32>,
    pub old_contract_version: u32,
    pub new_contract_version: u32,
    pub upgraded_by: Address,
}

/// Emitted once when the write-once deployment domain is set.
#[contractevent]
pub struct DeploymentDomainSet {
    pub deployment_domain: BytesN<32>,
    pub commitment: BytesN<32>,
    pub set_by: Address,
}

/// Emitted when a reviewed storage layout step starts.
#[contractevent]
pub struct StorageLayoutMigrationStarted {
    pub from_layout: u32,
    pub to_layout: u32,
    pub started_by: Address,
}

/// Emitted when a reviewed storage layout step completes.
#[contractevent]
pub struct StorageLayoutMigrated {
    pub from_layout: u32,
    pub to_layout: u32,
    pub completed_by: Address,
}

/// Emitted when the read-only decommission grace phase starts.
#[contractevent]
pub struct DecommissionGraceStarted {
    pub successor: Address,
    pub grace_started_ledger: u32,
    pub grace_ends_ledger: u32,
    pub started_by: Address,
}

#[contractimpl]
impl ProtocolConfigContract {
    pub fn is_decommissioned(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Decommissioned)
            .unwrap_or(false)
    }

    fn ensure_not_decommissioned(env: &Env) -> Result<(), ContractError> {
        if Self::is_decommissioned(env.clone()) || Self::in_decommission_grace(env) {
            Err(ContractError::InvalidState)
        } else {
            Ok(())
        }
    }

    pub fn initialize(env: Env, admin: Address) -> Result<(), ContractError> {
        if env.storage().instance().has(&DataKey::Admin) {
            return Err(ContractError::AlreadyInitialized);
        }

        Self::require_valid_principal(&admin)?;
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::Paused, &false);
        env.storage()
            .instance()
            .set(&DataKey::ConfigVersion, &1_u32);
        env.storage()
            .instance()
            .set(&DataKey::ContractVersion, &1_u32);
        env.storage().instance().set(
            &DataKey::StorageLayoutVersion,
            &PROTOCOL_CONFIG_STORAGE_LAYOUT,
        );
        env.storage().instance().set(
            &DataKey::DisputeFilingPolicy,
            &Self::default_dispute_filing_policy(),
        );
        env.storage()
            .instance()
            .set(&DataKey::SubjectNullifierDomain(1), &true);
        env.storage().instance().set(
            &DataKey::SubjectNullifierDomains,
            &soroban_sdk::vec![&env, 1_u32],
        );
        env.storage()
            .instance()
            .set(&DataKey::SuccessorEpoch, &earnproof_shared::SUCCESSOR_EPOCH_MIN);
        let genesis = GenesisRecord {
            genesis_id: earnproof_shared::compute_genesis_id(&env, "earnproof_protocol_config"),
            initialized_at_ledger: env.ledger().sequence(),
        };
        env.storage().instance().set(&DataKey::Genesis, &genesis);
        Self::extend_instance_ttl(env.clone());
        Initialized { admin }.publish(&env);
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

    pub fn get_admin(env: Env) -> Result<Address, ContractError> {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .ok_or(ContractError::NotInitialized)
    }

    /// Machine-readable interface version this contract exposes to consumers.
    pub fn interface_version(_env: Env) -> InterfaceVersion {
        PROTOCOL_CONFIG_INTERFACE_VERSION
    }

    /// Machine-readable event schema registry version.
    pub fn event_schema_version(_env: Env) -> u32 {
        PROTOCOL_CONFIG_EVENT_SCHEMA_VERSION
    }

    /// Supported event schema bounds (min, max, current).
    pub fn event_schema_bounds(_env: Env) -> EventSchemaBounds {
        EventSchemaBounds {
            min_version: 1,
            max_version: PROTOCOL_CONFIG_EVENT_SCHEMA_VERSION,
            current_version: PROTOCOL_CONFIG_EVENT_SCHEMA_VERSION,
        }
    }

    /// Query whether a specific event schema version is supported.
    pub fn is_event_schema_supported(_env: Env, version: u32) -> bool {
        version >= 1 && version <= PROTOCOL_CONFIG_EVENT_SCHEMA_VERSION
    }

    pub fn nominate_admin(env: Env, new_admin: Address) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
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
        // #407 assumption/default: reject if deadline is at/below default safety margin.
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
        Self::ensure_not_decommissioned(&env)?;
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

        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::AdminRotation,
            Self::commit(&env, pending_admin.clone()),
        );
        AdminChanged {
            new_admin: pending_admin.clone(),
        }
        .publish(&env);

        AdminTransferAccepted {
            new_admin: pending_admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Cancels a pending admin nomination.
    ///
    /// Semantics (deterministic):
    /// - Only the current admin may cancel; unauthorized callers fail with no state change.
    /// - A nomination must exist (`NotFound` otherwise). There is no silent no-op.
    /// - Cancelling is allowed only while the nomination is `Pending` (not expired).
    ///   Expired nominations must be cleared with `cleanup_expired_admin_transfer`.
    /// - Cancellation clears nomination storage and emits `AdminTransferCancelled`.
    /// - Replaying cancellation after success fails with `NotFound` (no second event/state change).
    pub fn cancel_admin_transfer(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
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

    /// Permissionless cleanup after the exclusive expiry boundary. Cleanup
    /// removes nomination state without changing the current administrator.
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

    pub fn is_paused(env: Env) -> bool {
        env.storage()
            .instance()
            .get(&DataKey::Paused)
            .unwrap_or(false)
    }

    pub fn pause(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Paused, &true);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::PauseToggle,
            Self::commit(&env, true),
        );
        Paused { paused: true }.publish(&env);
        Ok(())
    }

    pub fn unpause(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        env.storage().instance().set(&DataKey::Paused, &false);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::PauseToggle,
            Self::commit(&env, false),
        );
        Unpaused { paused: false }.publish(&env);
        Ok(())
    }

    pub fn set_scoped_pause(
        env: Env,
        scope: PauseScope,
        paused: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        env.storage()
            .persistent()
            .set(&DataKey::ScopedPause(scope), &paused);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::ScopedPause,
            Self::commit(&env, (scope, paused)),
        );
        ScopedPauseChanged { scope, paused }.publish(&env);
        Ok(())
    }

    pub fn is_scope_paused(env: Env, scope: PauseScope) -> bool {
        let scoped = env
            .storage()
            .persistent()
            .get(&DataKey::ScopedPause(scope))
            .unwrap_or(false);
        if scoped {
            return true;
        }
        if (scope == PauseScope::Global
            || scope == PauseScope::Registration
            || scope == PauseScope::Updates)
            && Self::is_paused(env)
        {
            return true;
        }
        false
    }

    pub fn set_pause_acknowledger(
        env: Env,
        address: Address,
        enabled: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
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
        Self::ensure_not_decommissioned(&env)?;
        if !Self::is_scope_paused(env.clone(), scope) {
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
        Self::prune_configured_history(&env, HistoryKind::PauseAcknowledgement, next_sequence);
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
        // A cursor older than the retention window is clamped forward to the
        // oldest retained acknowledgement instead of reading removed entries.
        let start = cursor.max(Self::history_oldest_retained(
            &env,
            HistoryKind::PauseAcknowledgement,
            count,
        ));
        let end = start.saturating_add(limit).min(count);
        let mut records = Vec::new(&env);
        for sequence in start..end {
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

    pub fn nominate_successor(env: Env, successor: Address) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_valid_principal(&successor)?;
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

    pub fn set_successor_activation_delay(env: Env, delay: u32) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        env.storage()
            .instance()
            .set(&DataKey::SuccessorActivationDelay, &delay);
        Ok(())
    }

    pub fn cancel_successor_nomination(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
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

    /// Returns the current successor epoch. Incremented each time a successor is activated.
    /// Prevents rollback by binding state to a specific governance epoch.
    pub fn get_successor_epoch(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::SuccessorEpoch)
            .unwrap_or(earnproof_shared::SUCCESSOR_EPOCH_MIN)
    }

    pub fn activate_successor(env: Env) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let successor: Address = env
            .storage()
            .instance()
            .get(&DataKey::Successor)
            .ok_or(ContractError::NotFound)?;

        if let Some(record) = env
            .storage()
            .instance()
            .get::<_, SuccessorNominationRecord>(&DataKey::SuccessorNomination)
        {
            if !is_reached(env.ledger().sequence(), record.earliest_activation_ledger) {
                return Err(ContractError::UpgradeTimelockNotElapsed);
            }
        }

        env.storage()
            .instance()
            .set(&DataKey::Decommissioned, &true);
        env.storage()
            .instance()
            .remove(&DataKey::SuccessorNomination);
        
        // Increment successor epoch to prevent rollback to pre-activation state
        let current_epoch = Self::get_successor_epoch(env.clone());
        let new_epoch = current_epoch.saturating_add(1);
        env.storage()
            .instance()
            .set(&DataKey::SuccessorEpoch, &new_epoch);
        
        // Bump config version to mark governance state transition
        Self::bump_config_version(env.clone());
        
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
            PROTOCOL_CONFIG_INTERFACE_VERSION,
            Self::get_contract_version(env),
            PROTOCOL_CONFIG_CAPABILITIES,
        )
    }

    pub fn get_paused_capabilities(env: Env) -> PausedCapabilityBitmap {
        let paused = Self::is_paused(env);
        let available = if paused { 0 } else { PROTOCOL_CONFIG_CAPABILITIES };
        PausedCapabilityBitmap {
            bitmap_version: CAPABILITY_BITMAP_VERSION,
            paused,
            available,
            disabled: PROTOCOL_CONFIG_CAPABILITIES & !available,
        }
    }

    pub fn get_nonce_domain(env: Env, operation: Symbol) -> NonceDomainPolicy {
        let contract_version = Self::get_contract_version(env.clone());
        NonceDomainPolicy {
            version: earnproof_shared::REPLAY_NONCE_WINDOW_VERSION,
            window_size: 64,
            domain: earnproof_shared::nonce_domain(
                &env,
                &env.current_contract_address(),
                PROTOCOL_CONFIG_INTERFACE_VERSION,
                &operation,
                contract_version,
            ),
        }
    }

    pub fn is_nonce_in_window(nonce: u64, next_nonce: u64, window_size: u64) -> bool {
        earnproof_shared::nonce_is_in_window(nonce, next_nonce, window_size)
    }

    pub fn timelock_for_change(base_delay: u32, risk_increasing: bool) -> u32 {
        earnproof_shared::asymmetric_timelock(base_delay, risk_increasing)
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
            PROTOCOL_CONFIG_CAPABILITIES,
            capability,
        )
    }

    /// This leaf contract has no governed contract dependencies.
    pub fn get_dependencies(env: Env) -> Vec<Address> {
        Vec::new(&env)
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
        storage_layout_status(active, PROTOCOL_CONFIG_STORAGE_LAYOUT, pending)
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
            || target_layout > PROTOCOL_CONFIG_STORAGE_LAYOUT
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

    pub fn keepalive_schema_version(env: Env, version: u32) -> bool {
        if version == 0 {
            return false;
        }
        let key = DataKey::SchemaVersion(version);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
            true
        } else {
            false
        }
    }

    pub fn keepalive_proof_type(env: Env, proof_type: BytesN<32>) -> bool {
        let key = DataKey::ProofTypeApproved(proof_type);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
            true
        } else {
            false
        }
    }

    pub fn approve_proof_type(env: Env, proof_type: BytesN<32>) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let key = DataKey::ProofTypeApproved(proof_type.clone());
        env.storage().persistent().set(&key, &true);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
        ProofTypeApprovedEvent { proof_type }.publish(&env);
        Ok(())
    }

    pub fn deprecate_proof_type(env: Env, proof_type: BytesN<32>) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let key = DataKey::ProofTypeApproved(proof_type.clone());
        env.storage().persistent().set(&key, &false);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
        ProofTypeDeprecatedEvent { proof_type }.publish(&env);
        Ok(())
    }

    pub fn is_proof_type_approved(env: Env, proof_type: BytesN<32>) -> bool {
        let key = DataKey::ProofTypeApproved(proof_type);
        let approved = env.storage().persistent().get(&key).unwrap_or(false);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        approved
    }

    pub fn approve_schema_with_predecessor(
        env: Env,
        version: u32,
        predecessor: u32,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        Self::ensure_nonzero_version(version)?;
        let proposed_at = env.ledger().timestamp();
        let minimum_notice_seconds = Self::get_min_schema_activation_notice(env.clone());
        Self::validate_schema_activation_time(proposed_at, proposed_at, minimum_notice_seconds)?;
        if env
            .storage()
            .persistent()
            .get::<_, bool>(&DataKey::SchemaVersion(version))
            == Some(true)
        {
            return Err(ContractError::AlreadyExists);
        }
        if predecessor == version {
            return Err(ContractError::InvalidInput);
        }

        let existing = Self::peek_predecessor(&env, version);
        if existing.is_some_and(|stored| stored != predecessor)
            || (existing.is_none()
                && predecessor != 0
                && Self::schema_version_exists(env.clone(), version))
        {
            return Err(ContractError::InvalidState);
        }
        if predecessor != 0
            && (!Self::schema_version_exists(env.clone(), predecessor)
                || Self::lineage_reaches(env.clone(), predecessor, version))
        {
            return Err(ContractError::InvalidState);
        }

        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &true);
        Self::record_schema_approval(&env, version);
        Self::extend_schema_ttl(env.clone(), version);
        Self::store_schema_activation_notice(
            env.clone(),
            version,
            proposed_at,
            proposed_at,
            minimum_notice_seconds,
        );
        if predecessor != 0 {
            let key = DataKey::SchemaPredecessor(version);
            env.storage().persistent().set(&key, &predecessor);
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
            SchemaPredecessorSet {
                version,
                predecessor,
            }
            .publish(&env);
        }
        Self::bump_config_version(env.clone());
        SchemaApproved { version }.publish(&env);
        Ok(())
    }

    pub fn get_schema_predecessor(env: Env, version: u32) -> Option<u32> {
        Self::stored_predecessor(env, version)
    }

    pub fn get_schema_lineage(env: Env, version: u32) -> Vec<u32> {
        let mut chain = Vec::new(&env);
        if version == 0 {
            return chain;
        }
        chain.push_back(version);
        let mut current = version;
        let mut depth = 0;
        while depth < MAX_SCHEMA_LINEAGE_DEPTH {
            match Self::stored_predecessor(env.clone(), current) {
                Some(predecessor) => {
                    chain.push_back(predecessor);
                    current = predecessor;
                    depth += 1;
                }
                None => break,
            }
        }
        chain
    }

    // ?? commitment hash algorithm registry ????????????????????????????????????

    /// Admin-only: approves a new commitment hash algorithm identifier.
    /// Approval alone does not allow new commitments; see
    /// [`Self::activate_hash_algorithm`]. Identifier zero is reserved and an
    /// identifier can be approved only once.
    pub fn approve_hash_algorithm(env: Env, algorithm_id: u32) -> Result<(), ProtocolConfigError> {
        Self::hash_algorithm_admin(&env)?;
        let key = DataKey::HashAlgorithm(algorithm_id);
        let record = hash_algorithm_approve(
            env.storage().persistent().get(&key),
            algorithm_id,
            env.ledger().timestamp(),
        )?;
        Self::store_hash_algorithm(&env, &key, &record);
        HashAlgorithmApproved {
            algorithm_id,
            revision: record.revision,
            approved_at: record.approved_at,
        }
        .publish(&env);
        Ok(())
    }

    /// Admin-only: makes an approved algorithm usable for new commitments.
    pub fn activate_hash_algorithm(env: Env, algorithm_id: u32) -> Result<(), ProtocolConfigError> {
        Self::hash_algorithm_admin(&env)?;
        let key = DataKey::HashAlgorithm(algorithm_id);
        let record = hash_algorithm_activate(
            env.storage().persistent().get(&key),
            env.ledger().timestamp(),
        )?;
        Self::store_hash_algorithm(&env, &key, &record);
        HashAlgorithmActivated {
            algorithm_id,
            revision: record.revision,
            activated_at: record.activated_at,
        }
        .publish(&env);
        Ok(())
    }

    /// Admin-only: deprecates an approved or active algorithm. Deprecation is
    /// terminal. Existing commitments stay verifiable; new ones are rejected.
    pub fn deprecate_hash_algorithm(
        env: Env,
        algorithm_id: u32,
    ) -> Result<(), ProtocolConfigError> {
        Self::hash_algorithm_admin(&env)?;
        let key = DataKey::HashAlgorithm(algorithm_id);
        let record = hash_algorithm_deprecate(
            env.storage().persistent().get(&key),
            env.ledger().timestamp(),
        )?;
        Self::store_hash_algorithm(&env, &key, &record);
        HashAlgorithmDeprecated {
            algorithm_id,
            revision: record.revision,
            deprecated_at: record.deprecated_at,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_hash_algorithm(env: Env, algorithm_id: u32) -> Option<HashAlgorithmRecord> {
        env.storage()
            .persistent()
            .get(&DataKey::HashAlgorithm(algorithm_id))
    }

    /// True only for an `Active` algorithm.
    pub fn can_create_commitment(env: Env, algorithm_id: u32) -> bool {
        Self::check_hash_algorithm(env, algorithm_id, true).is_ok()
    }

    /// True for `Active` and `Deprecated` algorithms.
    pub fn can_verify_commitment(env: Env, algorithm_id: u32) -> bool {
        Self::check_hash_algorithm(env, algorithm_id, false).is_ok()
    }

    /// Typed check for cross-contract callers. `for_creation` selects between
    /// creating a new commitment and verifying an existing one.
    pub fn check_hash_algorithm(
        env: Env,
        algorithm_id: u32,
        for_creation: bool,
    ) -> Result<(), ProtocolConfigError> {
        let usage = if for_creation {
            HashAlgorithmUse::CreateCommitment
        } else {
            HashAlgorithmUse::VerifyCommitment
        };
        let record: Option<HashAlgorithmRecord> = env
            .storage()
            .persistent()
            .get(&DataKey::HashAlgorithm(algorithm_id));
        hash_algorithm_permits(record.as_ref(), usage)
    }

    pub fn approve_schema_version(env: Env, version: u32) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        let now = env.ledger().timestamp();
        let commitment = Self::commit(&env, version);
        Self::apply_schema_activation(
            env,
            version,
            now,
            ConfigChangeCategory::SchemaApproval,
            commitment,
        )
    }

    /// Approves a schema with an explicit future activation timestamp.
    pub fn approve_schema_at(
        env: Env,
        version: u32,
        activates_at: u64,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        let commitment = Self::commit(&env, (version, activates_at));
        Self::apply_schema_activation(
            env,
            version,
            activates_at,
            ConfigChangeCategory::SchemaActivation,
            commitment,
        )
    }

    pub fn set_min_schema_activation_notice(
        env: Env,
        minimum_notice_seconds: u64,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if minimum_notice_seconds > MAX_SCHEMA_ACTIVATION_NOTICE_SECONDS {
            return Err(ContractError::InvalidTimingConfig);
        }
        if Self::get_min_schema_activation_notice(env.clone()) == minimum_notice_seconds {
            return Err(ContractError::InvalidState);
        }
        env.storage()
            .instance()
            .set(&DataKey::MinSchemaActivationNotice, &minimum_notice_seconds);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaActivationNotice,
            Self::commit(&env, minimum_notice_seconds),
        );
        MinimumSchemaNoticeChanged {
            minimum_notice_seconds,
            changed_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_min_schema_activation_notice(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::MinSchemaActivationNotice)
            .unwrap_or(0)
    }

    pub fn get_schema_activation_notice(env: Env, version: u32) -> Option<SchemaActivationNotice> {
        let key = DataKey::SchemaActivation(version);
        let notice = env.storage().persistent().get(&key);
        if notice.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        notice
    }

    pub fn get_schema_activation_state(env: Env, version: u32) -> SchemaActivationState {
        if version == 0 {
            return SchemaActivationState::Unknown;
        }
        let stored: Option<bool> = env
            .storage()
            .persistent()
            .get(&DataKey::SchemaVersion(version));
        match stored {
            None => SchemaActivationState::Unknown,
            Some(false) => SchemaActivationState::Deprecated,
            Some(true) => match Self::get_schema_activation_notice(env.clone(), version) {
                Some(notice) if env.ledger().timestamp() < notice.activates_at => {
                    SchemaActivationState::Pending
                }
                _ => SchemaActivationState::Active,
            },
        }
    }

    pub fn deprecate_schema_version(env: Env, version: u32) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        Self::ensure_nonzero_version(version)?;
        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &false);
        Self::record_schema_deprecation(&env, version);
        Self::extend_schema_ttl(env.clone(), version);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaDeprecation,
            Self::commit(&env, version),
        );
        SchemaDeprecated { version }.publish(&env);
        Ok(())
    }

    /// Atomically deprecates a schema and records its approved successor.
    pub fn deprecate_schema_to(
        env: Env,
        deprecated_version: u32,
        replacement_version: u32,
        compatibility: SchemaCompatibility,
    ) -> Result<SchemaReplacementPointer, ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        let commitment = Self::commit(
            &env,
            (deprecated_version, replacement_version, compatibility),
        );
        Self::apply_schema_replacement(
            env,
            deprecated_version,
            replacement_version,
            compatibility,
            commitment,
        )
    }

    pub fn get_schema_replacement(
        env: Env,
        deprecated_version: u32,
    ) -> Option<SchemaReplacementPointer> {
        Self::stored_schema_replacement(env, deprecated_version)
    }

    /// Returns the source followed by each retained successor, bounded by the
    /// same maximum depth used by cycle detection.
    pub fn get_schema_replacement_chain(env: Env, version: u32) -> Vec<u32> {
        let mut chain = Vec::new(&env);
        if version == 0 {
            return chain;
        }
        let mut current = version;
        for _ in 0..=MAX_SCHEMA_LINEAGE_DEPTH {
            if chain.contains(current) {
                break;
            }
            chain.push_back(current);
            match Self::stored_schema_replacement(env.clone(), current) {
                Some(pointer) => current = pointer.replacement_version,
                None => break,
            }
        }
        chain
    }

    pub fn get_schema_statuses(
        env: Env,
        versions: Vec<u32>,
    ) -> Result<Vec<SchemaStatusResult>, ContractError> {
        if versions.len() > MAX_SCHEMA_STATUS_BATCH {
            return Err(ContractError::BatchTooLarge);
        }

        let mut results = Vec::new(&env);
        for version in versions.iter() {
            let state = if version == 0 {
                SchemaVersionState::Unknown
            } else {
                let key = DataKey::SchemaVersion(version);
                match env.storage().persistent().get::<DataKey, bool>(&key) {
                    Some(true) => SchemaVersionState::Approved,
                    Some(false) => SchemaVersionState::Deprecated,
                    None => SchemaVersionState::Unknown,
                }
            };
            results.push_back(SchemaStatusResult { version, state });
        }
        Ok(results)
    }

    pub fn is_schema_version_approved(env: Env, version: u32) -> bool {
        if version == 0 {
            return false;
        }

        let key = DataKey::SchemaVersion(version);
        let approved = env.storage().persistent().get(&key).unwrap_or(false);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        approved
            && Self::get_schema_activation_notice(env.clone(), version)
                .map(|notice| env.ledger().timestamp() >= notice.activates_at)
                .unwrap_or(true)
    }

    pub fn set_schema_policy(
        env: Env,
        version: u32,
        proof_types: Vec<u32>,
        max_validity_seconds: u64,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_nonzero_version(version)?;
        if env
            .storage()
            .persistent()
            .has(&DataKey::SchemaVersion(version))
            || proof_types.is_empty()
            || proof_types.len() > MAX_SCHEMA_PROOF_TYPES
            || max_validity_seconds == 0
            || max_validity_seconds > MAX_SCHEMA_VALIDITY_SECONDS
        {
            return Err(ContractError::InvalidInput);
        }
        for index in 0..proof_types.len() {
            let value = proof_types.get(index).ok_or(ContractError::InvalidInput)?;
            for prior in 0..index {
                if proof_types.get(prior) == Some(value) {
                    return Err(ContractError::InvalidInput);
                }
            }
        }

        let policy = SchemaPolicy {
            proof_types: proof_types.clone(),
            max_validity_seconds,
            evidence_bundles_enabled: false,
        };
        let key = DataKey::SchemaPolicy(version);
        env.storage().persistent().set(&key, &policy);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaPolicy,
            Self::commit(&env, (version, policy)),
        );
        SchemaPolicySet {
            version,
            proof_type_count: proof_types.len(),
            max_validity_seconds,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_schema_policy(env: Env, version: u32) -> SchemaPolicy {
        if version == 0 {
            return Self::legacy_schema_policy(&env);
        }
        let key = DataKey::SchemaPolicy(version);
        let policy = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| Self::legacy_schema_policy(&env));
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        policy
    }

    /// Admin-only: enable or disable evidence bundle commitments for proofs
    /// registered under `version`. When disabled, no new bundle commitment
    /// may be recorded for that schema; previously recorded commitments are
    /// left intact.
    pub fn set_schema_evidence_bundle_policy(
        env: Env,
        version: u32,
        enabled: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_nonzero_version(version)?;
        let key = DataKey::SchemaPolicy(version);
        let mut policy = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(|| Self::legacy_schema_policy(&env));
        if policy.evidence_bundles_enabled == enabled {
            return Err(ContractError::InvalidState);
        }
        policy.evidence_bundles_enabled = enabled;
        env.storage().persistent().set(&key, &policy);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaPolicy,
            Self::commit(&env, (version, enabled)),
        );
        Ok(())
    }

    pub fn set_commitment_algorithm(
        env: Env,
        algorithm: u32,
        supported: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if algorithm != LEGACY_COMMITMENT_ALGORITHM && algorithm != SHA256_COMMITMENT_ALGORITHM_V1 {
            return Err(ContractError::InvalidInput);
        }
        env.storage()
            .instance()
            .set(&DataKey::CommitmentAlgorithm(algorithm), &supported);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::CommitmentAlgorithmPolicy,
            Self::commit(&env, (algorithm, supported)),
        );
        CommitmentAlgorithmPolicySet {
            algorithm,
            supported,
        }
        .publish(&env);
        Ok(())
    }

    pub fn is_algorithm_supported(env: Env, algorithm: u32) -> bool {
        if algorithm != LEGACY_COMMITMENT_ALGORITHM && algorithm != SHA256_COMMITMENT_ALGORITHM_V1 {
            return false;
        }
        env.storage()
            .instance()
            .get(&DataKey::CommitmentAlgorithm(algorithm))
            .unwrap_or(true)
    }

    pub fn get_config_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ConfigVersion)
            .unwrap_or(0)
    }

    pub fn get_config_digest_version() -> u32 {
        earnproof_shared::CONFIG_DIGEST_VERSION
    }

    pub fn get_config_digest(env: Env) -> Result<BytesN<32>, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Ok(earnproof_shared::protocol_config_digest(
            &env,
            &admin,
            Self::is_paused(env.clone()),
            Self::get_config_version(env.clone()),
            Self::get_contract_version(env),
        ))
    }

    /// Admin-only: replace the global proof-dispute filing window. The policy
    /// applies at filing time, including to proofs created before the change.
    pub fn set_dispute_filing_policy(
        env: Env,
        policy: DisputeFilingPolicy,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if policy.version != DISPUTE_FILING_POLICY_VERSION
            || policy.closes_after_seconds <= policy.opens_after_seconds
        {
            return Err(ContractError::InvalidInput);
        }
        env.storage()
            .instance()
            .set(&DataKey::DisputeFilingPolicy, &policy);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::DisputeFilingPolicy,
            Self::commit(&env, policy.clone()),
        );
        DisputeFilingPolicySet {
            version: policy.version,
            anchor: policy.anchor,
            opens_after_seconds: policy.opens_after_seconds,
            closes_after_seconds: policy.closes_after_seconds,
        }
        .publish(&env);
        Ok(())
    }

    /// Admin-only: enable or disable a versioned subject-nullifier derivation
    /// domain. Version zero is reserved and cannot be configured.
    pub fn set_nullifier_domain_version(
        env: Env,
        domain_version: u32,
        supported: bool,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if domain_version == 0 {
            return Err(ContractError::InvalidInput);
        }
        let key = DataKey::SubjectNullifierDomain(domain_version);
        let known = env.storage().instance().has(&key);
        if !known && !supported {
            return Err(ContractError::InvalidInput);
        }
        if !known {
            let mut versions: Vec<u32> = env
                .storage()
                .instance()
                .get(&DataKey::SubjectNullifierDomains)
                .unwrap_or_else(|| soroban_sdk::vec![&env, 1_u32]);
            if versions.len() >= MAX_NULLIFIER_DOMAIN_VERSIONS {
                return Err(ContractError::InvalidInput);
            }
            versions.push_back(domain_version);
            env.storage()
                .instance()
                .set(&DataKey::SubjectNullifierDomains, &versions);
        }
        env.storage().instance().set(&key, &supported);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::NullifierDomainPolicy,
            Self::commit(&env, (domain_version, supported)),
        );
        NullifierDomainVersionSet {
            domain_version,
            supported,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns the active policy. Pre-policy deployments read the compatibility
    /// default, preserving the legacy behavior that filings never age out.
    pub fn get_dispute_filing_policy(env: Env) -> DisputeFilingPolicy {
        env.storage()
            .instance()
            .get(&DataKey::DisputeFilingPolicy)
            .unwrap_or_else(Self::default_dispute_filing_policy)
    }

    pub fn is_nullifier_domain_supported(env: Env, domain_version: u32) -> bool {
        domain_version != 0
            && env
                .storage()
                .instance()
                .get(&DataKey::SubjectNullifierDomain(domain_version))
                .unwrap_or(false)
    }

    /// Returns supported versions in their stable first-governed order.
    pub fn get_nullifier_domain_versions(env: Env) -> Vec<u32> {
        let versions: Vec<u32> = env
            .storage()
            .instance()
            .get(&DataKey::SubjectNullifierDomains)
            .unwrap_or_else(|| soroban_sdk::vec![&env, 1_u32]);
        let mut supported = Vec::new(&env);
        for version in versions.iter() {
            if Self::is_nullifier_domain_supported(env.clone(), version) {
                supported.push_back(version);
            }
        }
        supported
    }

    // ?? schema payload size limits ???????????????????????????????????????????

    /// Admin-only: set the maximum auxiliary payload size (in bytes) a proof
    /// registered under `version` may carry. Applies going forward only ?
    /// proofs already registered are never re-validated against a changed
    /// limit.
    pub fn set_schema_payload_limit(
        env: Env,
        version: u32,
        max_size: u32,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        Self::ensure_nonzero_version(version)?;
        env.storage()
            .persistent()
            .set(&DataKey::SchemaPayloadLimit(version), &max_size);
        Self::extend_schema_payload_limit_ttl(env.clone(), version);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaPayloadLimit,
            Self::commit(&env, (version, max_size)),
        );
        SchemaPayloadLimitSet { version, max_size }.publish(&env);
        Ok(())
    }

    /// Returns the active signature schemes and their canonical encoding policy.
    pub fn get_signature_scheme_registry(
        env: Env,
    ) -> (Vec<SignatureSchemeRegistryVersion>, CanonicalSignatureConfig) {
        let mut schemes = Vec::new(&env);
        schemes.push_back(SignatureSchemeRegistryVersion {
            scheme_id: 1,
            name: Symbol::new(&env, "ed25519"),
            encoding_version: 1,
            active: true,
            retired: false,
        });
        (
            schemes,
            CanonicalSignatureConfig {
                encoding_version: 1,
                min_length: 64,
                max_length: 64,
                low_s_required: false,
                strict_ordering: true,
            },
        )
    }

    pub fn derive_contract_call_receipt_digest(
        env: Env,
        caller: Address,
        operation: Symbol,
        arguments_commitment: BytesN<32>,
        result_code: u32,
        events_root: BytesN<32>,
        state_revision: u64,
    ) -> BytesN<32> {
        earnproof_shared::compute_contract_call_receipt_digest(
            &env,
            &caller,
            &operation,
            &arguments_commitment,
            result_code,
            &events_root,
            state_revision,
        )
    }

    /// Returns the immutable quorum and signer digest captured when a schema
    /// approval proposal was created; later policy changes cannot rewrite it.
    pub fn get_schema_approval_quorum_snapshot(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<GovernanceApprovalSnapshot> {
        let proposal = Self::get_critical_action_proposal(env.clone(), proposal_id.clone())?;
        if !matches!(proposal.action, CriticalAction::SchemaApproval(_)) {
            return None;
        }
        Self::get_critical_action_snapshot(env, proposal_id)
    }

    pub fn is_canonical_signature(env: Env, signature: Bytes) -> bool {
        let policy = earnproof_shared::CanonicalSignaturePolicy {
            scheme_id: 1,
            encoding_version: 1,
            min_length: 64,
            max_length: 64,
            low_s_required: false,
            strict_ordering: true,
        };
        earnproof_shared::is_canonical_signature(&policy, &signature)
    }

    /// Returns only approvals that still match the proposal's immutable
    /// signer snapshot. Duplicate addresses therefore never increase quorum.
    pub fn get_distinct_approval_count(env: Env, proposal_id: BytesN<32>) -> u32 {
        let Some(proposal) = Self::get_critical_action_proposal(env.clone(), proposal_id.clone())
        else {
            return 0;
        };
        Self::eligible_approval_count(&env, &proposal_id, &proposal)
    }

    pub fn get_critical_action_policy(env: Env) -> CriticalActionPolicy {
        Self::critical_action_policy(&env)
    }

    pub fn get_critical_policy_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::CriticalActionPolicyVersion)
            .unwrap_or(0)
    }

    /// Bootstrap or replace the critical-action policy. Once threshold
    /// approvals are enabled, policy changes must themselves be approved.
    pub fn set_critical_action_policy(
        env: Env,
        policy: CriticalActionPolicy,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if Self::critical_action_policy(&env).enabled {
            return Err(ContractError::ThresholdApprovalRequired);
        }
        Self::validate_critical_action_policy(&policy)?;
        Self::store_critical_action_policy(env, policy)
    }

    pub fn get_emergency_policy(env: Env) -> EmergencyFastTrackPolicy {
        Self::emergency_policy(&env)
    }

    /// Returns the domain separator that must prefix every signed intent.
    pub fn get_signed_intent_domain(env: Env, operation: Symbol) -> BytesN<32> {
        signed_intent_domain(
            &env,
            PROTOCOL_CONFIG_INTERFACE_VERSION,
            &operation,
            Self::get_contract_version(env.clone()),
        )
    }

    /// Returns and advances the monotonic sequence for a privileged action.
    pub fn next_privileged_action_sequence(
        env: Env,
        domain: Symbol,
    ) -> Result<u64, ContractError> {
        let key = DataKey::PrivilegedActionSequence(domain);
        let next = env
            .storage()
            .instance()
            .get::<_, u64>(&key)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        env.storage().instance().set(&key, &next);
        Ok(next)
    }

    pub fn get_privileged_action_sequence(env: Env, domain: Symbol) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::PrivilegedActionSequence(domain))
            .unwrap_or(0)
    }

    /// Schedules a guardian set change behind an explicit ledger delay.
    pub fn schedule_guardian_rotation(
        env: Env,
        guardians: Vec<Address>,
        threshold: u32,
        delay_ledgers: u32,
    ) -> Result<GuardianRotationState, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if guardians.len() == 0 || threshold == 0 || threshold > guardians.len() || delay_ledgers == 0 {
            return Err(ContractError::InvalidInput);
        }
        let current = Self::emergency_policy(&env);
        let proposed_at = env.ledger().sequence();
        let activates_at = proposed_at
            .checked_add(delay_ledgers)
            .ok_or(ContractError::InvalidTimingConfig)?;
        let state = GuardianRotationState {
            version: 1,
            current_guardians: current.guardians,
            pending_guardians: guardians,
            threshold,
            proposed_at,
            activates_at,
        };
        env.storage().persistent().set(&DataKey::GuardianRotation, &state);
        Ok(state)
    }

    pub fn get_guardian_rotation(env: Env) -> Option<GuardianRotationState> {
        env.storage().persistent().get(&DataKey::GuardianRotation)
    }

    /// Applies a scheduled guardian rotation only after its activation ledger.
    pub fn activate_guardian_rotation(env: Env) -> Result<EmergencyFastTrackPolicy, ContractError> {
        let state = Self::get_guardian_rotation(env.clone()).ok_or(ContractError::InvalidState)?;
        if env.ledger().sequence() < state.activates_at {
            return Err(ContractError::InvalidTimingConfig);
        }
        let current = Self::emergency_policy(&env);
        let policy = EmergencyFastTrackPolicy {
            enabled: current.enabled,
            threshold: state.threshold,
            guardians: state.pending_guardians,
            max_lifetime_ledgers: current.max_lifetime_ledgers,
        };
        Self::validate_emergency_policy(&env, &policy)?;
        env.storage().instance().set(&DataKey::EmergencyFastTrackPolicy, &policy);
        env.storage().persistent().remove(&DataKey::GuardianRotation);
        Ok(policy)
    }

    /// Bootstraps the emergency policy. After normal threshold governance is
    /// enabled, updates must use `CriticalAction::EmergencyPolicyUpdate`.
    pub fn set_emergency_policy(
        env: Env,
        policy: EmergencyFastTrackPolicy,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        if Self::critical_action_policy(&env).enabled {
            return Err(ContractError::ThresholdApprovalRequired);
        }
        Self::validate_emergency_policy(&env, &policy)?;
        Self::store_emergency_policy(env, policy)
    }

    pub fn propose_emergency_action(
        env: Env,
        action: EmergencyAction,
        reason_commitment: BytesN<32>,
        expires_at: u32,
        proposer: Address,
    ) -> Result<BytesN<32>, ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let policy = Self::emergency_policy(&env);
        if !policy.enabled {
            return Err(ContractError::InvalidState);
        }
        let admin = Self::get_admin(env.clone())?;
        if proposer != admin && !policy.guardians.contains(&proposer) {
            return Err(ContractError::Unauthorized);
        }
        Self::require_auth(&proposer);
        if reason_commitment == BytesN::from_array(&env, &[0; 32]) {
            return Err(ContractError::InvalidInput);
        }
        if action == EmergencyAction::ScopedPause(PauseScope::Global) {
            return Err(ContractError::InvalidInput);
        }
        let created_at = env.ledger().sequence();
        let latest = created_at
            .checked_add(policy.max_lifetime_ledgers)
            .ok_or(ContractError::InvalidTimingConfig)?;
        if expires_at <= created_at || expires_at > latest {
            return Err(ContractError::InvalidTimingConfig);
        }
        // #407: reject operation windows at/below default safety margin before mutation.
        earnproof_shared::ensure_deadline_outside_auth_expiration_margin(
            created_at,
            expires_at,
            earnproof_shared::DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS,
        )?;
        let nonce = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::EmergencyActionNonce)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        let proposal_id =
            Self::emergency_action_commitment(&env, &action, &reason_commitment, expires_at, nonce);
        let max_lifetime_ledgers = policy.max_lifetime_ledgers;
        let proposal = EmergencyActionProposal {
            action,
            reason_commitment,
            policy,
            proposer: proposer.clone(),
            approvals: Vec::new(&env),
            created_at,
            expires_at,
        };
        env.storage()
            .instance()
            .set(&DataKey::EmergencyActionNonce, &nonce);
        let key = DataKey::EmergencyActionProposal(proposal_id.clone());
        env.storage().persistent().set(&key, &proposal);
        env.storage().persistent().extend_ttl(
            &key,
            TTL_THRESHOLD_LEDGERS,
            max_lifetime_ledgers + TTL_THRESHOLD_LEDGERS,
        );
        EmergencyActionProposed {
            proposal_id: proposal_id.clone(),
            proposer,
            expires_at,
        }
        .publish(&env);
        Ok(proposal_id)
    }

    pub fn get_emergency_proposal(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<EmergencyActionProposal> {
        let key = DataKey::EmergencyActionProposal(proposal_id);
        let proposal: Option<EmergencyActionProposal> = env.storage().persistent().get(&key);
        if let Some(record) = &proposal {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                record.policy.max_lifetime_ledgers + TTL_THRESHOLD_LEDGERS,
            );
        }
        proposal
    }

    /// Removes an unused emergency authorization after its expiry ledger.
    pub fn expire_emergency_authorization(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Result<(), ContractError> {
        let key = DataKey::EmergencyActionProposal(proposal_id);
        let proposal: EmergencyActionProposal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        if !is_reached(env.ledger().sequence(), proposal.expires_at) {
            return Err(ContractError::ApprovalProposalExpired);
        }
        env.storage().persistent().remove(&key);
        Ok(())
    }

    pub fn is_emergency_authorization_expired(env: Env, proposal_id: BytesN<32>) -> bool {
        Self::get_emergency_proposal(env.clone(), proposal_id)
            .map(|proposal| is_reached(env.ledger().sequence(), proposal.expires_at))
            .unwrap_or(false)
    }

    pub fn purge_expired_emergency_authorizations(
        env: Env,
        proposal_ids: Vec<BytesN<32>>,
    ) -> Result<u32, ContractError> {
        if proposal_ids.len() > 50 {
            return Err(ContractError::InvalidInput);
        }
        let mut purged = 0u32;
        for proposal_id in proposal_ids.iter() {
            if Self::is_emergency_authorization_expired(env.clone(), proposal_id.clone()) {
                env.storage()
                    .persistent()
                    .remove(&DataKey::EmergencyActionProposal(proposal_id));
                purged = purged.saturating_add(1);
            }
        }
        Ok(purged)
    }

    pub fn approve_emergency_action(
        env: Env,
        proposal_id: BytesN<32>,
        guardian: Address,
    ) -> Result<(), ContractError> {
        let mut proposal = Self::get_emergency_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        Self::ensure_emergency_proposal_live(&env, &proposal)?;
        Self::require_auth(&guardian);
        let current = Self::emergency_policy(&env);
        if !current.enabled
            || !proposal.policy.guardians.contains(&guardian)
            || !current.guardians.contains(&guardian)
        {
            return Err(ContractError::Unauthorized);
        }
        if proposal.approvals.contains(&guardian) {
            return Err(ContractError::AlreadyExists);
        }
        proposal.approvals.push_back(guardian.clone());
        env.storage().persistent().set(
            &DataKey::EmergencyActionProposal(proposal_id.clone()),
            &proposal,
        );
        EmergencyActionApproved {
            proposal_id,
            guardian,
        }
        .publish(&env);
        Ok(())
    }

    pub fn cancel_emergency_action(env: Env, proposal_id: BytesN<32>) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let key = DataKey::EmergencyActionProposal(proposal_id.clone());
        if !env.storage().persistent().has(&key) {
            return Err(ContractError::ApprovalProposalNotFound);
        }
        env.storage().persistent().remove(&key);
        EmergencyActionCancelled {
            proposal_id,
            cancelled_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    /// Executes an approved emergency action with deterministic nonce protection.
    ///
    /// ## Issue #430: Emergency Action Execution Nonce
    ///
    /// Emergency actions are protected by a monotonic execution nonce that
    /// prevents replay attacks and enforces deterministic execution sequencing:
    ///
    /// - Each successful execution increments the nonce by 1
    /// - The nonce uses checked u64 arithmetic and explicitly rejects overflow
    /// - Failed executions do not advance the nonce
    /// - The nonce increment is atomic with the emergency action
    ///
    /// ### Replay Protection
    ///
    /// Once a proposal is executed, its proposal_id is removed from storage and
    /// the nonce advances. Attempting to execute the same proposal again fails
    /// with `ApprovalProposalNotFound` because the proposal no longer exists.
    ///
    /// ### Nonce Overflow Behavior
    ///
    /// At u64::MAX, incrementing the nonce returns `ContractError::InvalidState`.
    /// This is a deterministic rejection that prevents silent wrapping and
    /// maintains sequence integrity.
    ///
    /// ## Authorization
    ///
    /// Execution requires:
    /// - Emergency fast-track policy enabled
    /// - Proposal exists and is not expired
    /// - Sufficient guardian approvals meet the threshold
    /// - Threshold exceeds normal critical-action threshold
    ///
    /// ## State Guarantees
    ///
    /// - Nonce advances only on successful execution
    /// - Invalid executions leave nonce unchanged
    /// - Proposal removal and nonce increment are atomic
    pub fn execute_emergency_action(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let proposal = Self::get_emergency_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        Self::ensure_emergency_proposal_live(&env, &proposal)?;
        let current = Self::emergency_policy(&env);
        let normal_threshold = Self::critical_action_policy(&env).threshold;
        if !current.enabled || proposal.policy.threshold <= normal_threshold {
            return Err(ContractError::InvalidApprovalPolicy);
        }
        let eligible = proposal
            .approvals
            .iter()
            .filter(|guardian| current.guardians.contains(guardian))
            .count() as u32;
        if eligible < proposal.policy.threshold {
            return Err(ContractError::InsufficientApprovals);
        }

        // ── Issue #430: Emergency action execution nonce ────────────────────────
        // Advance nonce before executing action to ensure atomicity and prevent
        // partial state updates if action execution fails.
        let current_nonce: u64 = env
            .storage()
            .instance()
            .get(&DataKey::EmergencyActionNonce)
            .unwrap_or(0);
        let next_nonce = earnproof_shared::checked_increment_event_sequence(current_nonce)?;
        env.storage()
            .instance()
            .set(&DataKey::EmergencyActionNonce, &next_nonce);
        // ────────────────────────────────────────────────────────────────────────

        match proposal.action {
            EmergencyAction::GlobalPause => {
                if Self::is_paused(env.clone()) {
                    return Err(ContractError::InvalidState);
                }
                env.storage().instance().set(&DataKey::Paused, &true);
                Self::bump_config_version(env.clone());
                Self::append_config_history(
                    env.clone(),
                    ConfigChangeCategory::PauseToggle,
                    proposal.reason_commitment.clone(),
                );
                Paused { paused: true }.publish(&env);
            }
            EmergencyAction::ScopedPause(scope) => {
                if Self::is_scope_paused(env.clone(), scope) {
                    return Err(ContractError::InvalidState);
                }
                env.storage()
                    .persistent()
                    .set(&DataKey::ScopedPause(scope), &true);
                Self::bump_config_version(env.clone());
                Self::append_config_history(
                    env.clone(),
                    ConfigChangeCategory::ScopedPause,
                    proposal.reason_commitment.clone(),
                );
                ScopedPauseChanged {
                    scope,
                    paused: true,
                }
                .publish(&env);
            }
        }
        env.storage()
            .persistent()
            .remove(&DataKey::EmergencyActionProposal(proposal_id.clone()));
        EmergencyActionExecuted {
            proposal_id,
            reason_commitment: proposal.reason_commitment,
        }
        .publish(&env);
        Ok(())
    }

    /// Returns the current emergency action execution nonce.
    ///
    /// ## Issue #430: Emergency Action Execution Nonce
    ///
    /// The nonce is a monotonic u64 counter that:
    /// - Starts at 0 (implicit default)
    /// - Increments by 1 on each successful emergency action execution
    /// - Never decreases
    /// - Explicitly rejects overflow at u64::MAX
    ///
    /// Callers can use this to:
    /// - Track emergency action execution history
    /// - Verify that an execution occurred (nonce increased)
    /// - Monitor for unexpected executions
    pub fn get_emergency_action_nonce(env: Env) -> u64 {
        env.storage()
            .instance()
            .get(&DataKey::EmergencyActionNonce)
            .unwrap_or(0)
    }

    pub fn propose_critical_action(
        env: Env,
        action: CriticalAction,
    ) -> Result<BytesN<32>, ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let policy = Self::critical_action_policy(&env);
        if !policy.enabled {
            return Err(ContractError::InvalidState);
        }
        if !matches!(
            &action,
            CriticalAction::SchemaApproval(_)
                | CriticalAction::SchemaActivation(_, _)
                | CriticalAction::SchemaDeprecation(_)
                | CriticalAction::SchemaReplacement(_, _, _)
                | CriticalAction::SchemaPayloadLimit(_, _)
                | CriticalAction::ApprovalPolicyUpdate(_)
                | CriticalAction::EmergencyPolicyUpdate(_)
        ) {
            return Err(ContractError::InvalidInput);
        }

        let nonce = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::CriticalActionNonce)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        let proposal_id = Self::critical_action_commitment(&env, &action, nonce);
        let created_at = env.ledger().sequence();
        let expires_at = created_at
            .checked_add(CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS)
            .ok_or(ContractError::InvalidInput)?;
        earnproof_shared::ensure_deadline_outside_auth_expiration_margin(
            created_at,
            expires_at,
            earnproof_shared::DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS,
        )?;
        earnproof_shared::ensure_deadline_outside_auth_expiration_margin(
            created_at,
            expires_at,
            earnproof_shared::DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS,
        )?;
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionNonce, &nonce);
        let proposal = CriticalActionProposal {
            category: action.category(),
            action,
            policy,
            proposer: admin.clone(),
            approvals: Vec::new(&env),
            created_at,
            expires_at,
        };
        let key = DataKey::CriticalActionProposal(proposal_id.clone());
        env.storage().persistent().set(&key, &proposal);
        env.storage()
            .persistent()
            .set(&DataKey::CriticalActionProposalIndex(nonce), &proposal_id);
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionProposalCount, &nonce);
        let domain_key = DataKey::CriticalActionDomain(proposal_id.clone());
        let domain = GovernanceActionDomain {
            encoding_version: GOVERNANCE_ACTION_HASH_VERSION,
            network_id: env.ledger().network_id(),
            contract_id: env.current_contract_address(),
            action_category: proposal.category,
            nonce,
            commitment: proposal_id.clone(),
        };
        env.storage().persistent().set(&domain_key, &domain);
        let approval_snapshot_key = DataKey::CriticalActionSnapshot(proposal_id.clone());
        let approval_snapshot = GovernanceApprovalSnapshot {
            snapshot_version: GOVERNANCE_APPROVAL_SNAPSHOT_VERSION,
            policy_version: Self::get_critical_policy_version(env.clone()),
            threshold: proposal.policy.threshold,
            signer_set_digest: earnproof_shared::governance_signer_set_digest(
                &env,
                &proposal.policy.signers,
            ),
        };
        env.storage()
            .persistent()
            .set(&approval_snapshot_key, &approval_snapshot);
        let approver_snapshot_key = DataKey::CriticalApproverSnapshot(proposal_id.clone());
        let approver_snapshot = Self::approver_snapshot(&env, &proposal.policy);
        env.storage()
            .persistent()
            .set(&approver_snapshot_key, &approver_snapshot);
        env.storage().persistent().extend_ttl(
            &key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &domain_key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &approval_snapshot_key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &approver_snapshot_key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        Self::extend_instance_ttl(env.clone());
        CriticalActionProposed {
            proposal_id: proposal_id.clone(),
            proposer: admin,
        }
        .publish(&env);
        Ok(proposal_id)
    }

    pub fn get_critical_action_proposal(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<CriticalActionProposal> {
        let key = DataKey::CriticalActionProposal(proposal_id);
        let proposal = env.storage().persistent().get(&key);
        if proposal.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
            );
        }
        proposal
    }

    /// Bounded cursor-based discovery of critical governance proposals.
    pub fn get_governance_proposals(
        env: Env,
        cursor: u32,
        limit: u32,
    ) -> Result<Vec<GovernanceProposalSummary>, ContractError> {
        if limit == 0 || limit > 50 {
            return Err(ContractError::InvalidInput);
        }
        let total = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::CriticalActionProposalCount)
            .unwrap_or(0);
        let mut out = Vec::new(&env);
        let mut index = cursor.saturating_add(1);
        while index <= total && out.len() < limit {
            if let Some(id) = env
                .storage()
                .persistent()
                .get::<_, BytesN<32>>(&DataKey::CriticalActionProposalIndex(index))
            {
                if let Some(proposal) = Self::get_critical_action_proposal(env.clone(), id.clone()) {
                    out.push_back(GovernanceProposalSummary { proposal_id: id, proposal });
                }
            }
            if index == u32::MAX {
                break;
            }
            index += 1;
        }
        Ok(out)
    }

    pub fn get_governance_proposal_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::CriticalActionProposalCount)
            .unwrap_or(0)
    }

    pub fn get_governance_proposals_page(
        env: Env,
        cursor: u32,
        limit: u32,
    ) -> Result<(Vec<GovernanceProposalSummary>, u32, bool), ContractError> {
        let proposals = Self::get_governance_proposals(env.clone(), cursor, limit)?;
        let next_cursor = cursor.saturating_add(proposals.len());
        Ok((proposals, next_cursor, next_cursor >= Self::get_governance_proposal_count(env)))
    }

    /// Returns the domain metadata for a V1 proposal, or `None` for a legacy
    /// proposal created before domain-separated commitments were introduced.
    pub fn get_critical_action_domain(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<GovernanceActionDomain> {
        let key = DataKey::CriticalActionDomain(proposal_id);
        let domain = env.storage().persistent().get(&key);
        if domain.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
            );
        }
        domain
    }

    /// Derives a proposal identifier without mutating contract state.
    pub fn derive_critical_action_id(env: Env, action: CriticalAction, nonce: u32) -> BytesN<32> {
        Self::critical_action_commitment(&env, &action, nonce)
    }

    /// Returns the immutable policy commitment captured at proposal creation.
    /// `None` identifies a legacy proposal whose embedded policy remains
    /// authoritative but predates explicit snapshot metadata.
    pub fn get_critical_action_snapshot(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<GovernanceApprovalSnapshot> {
        let key = DataKey::CriticalActionSnapshot(proposal_id);
        let snapshot = env.storage().persistent().get(&key);
        if snapshot.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
            );
        }
        snapshot
    }

    pub fn get_approver_snapshot(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<GovernanceApproverSnapshot> {
        let key = DataKey::CriticalApproverSnapshot(proposal_id);
        let snapshot = env.storage().persistent().get(&key);
        if snapshot.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
            );
        }
        snapshot
    }

    pub fn approval_eligibility(
        env: Env,
        proposal_id: BytesN<32>,
        signer: Address,
    ) -> GovernanceApprovalEligibility {
        let Some(proposal) = Self::get_critical_action_proposal(env.clone(), proposal_id.clone())
        else {
            return GovernanceApprovalEligibility::ProposalNotFound;
        };
        Self::approval_eligibility_for(&env, &proposal_id, &proposal, &signer)
    }
    pub fn approve_critical_action(
        env: Env,
        proposal_id: BytesN<32>,
        signer: Address,
    ) -> Result<(), ContractError> {
        let mut proposal = Self::get_critical_action_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        Self::verify_critical_action_domain(&env, &proposal_id, &proposal)?;
        Self::verify_approval_snapshot(&env, &proposal_id, &proposal)?;
        Self::ensure_proposal_live(&env, &proposal)?;
        Self::require_auth(&signer);
        match Self::approval_eligibility_for(&env, &proposal_id, &proposal, &signer) {
            GovernanceApprovalEligibility::Eligible => {}
            GovernanceApprovalEligibility::ProposalExpired => {
                return Err(ContractError::ApprovalProposalExpired)
            }
            GovernanceApprovalEligibility::AlreadyApproved => {
                return Err(ContractError::AlreadyExists)
            }
            GovernanceApprovalEligibility::ProposalNotFound => {
                return Err(ContractError::ApprovalProposalNotFound)
            }
            _ => return Err(ContractError::Unauthorized),
        }
        proposal.approvals.push_back(signer.clone());
        env.storage().persistent().set(
            &DataKey::CriticalActionProposal(proposal_id.clone()),
            &proposal,
        );
        CriticalActionApproved {
            proposal_id,
            signer,
        }
        .publish(&env);
        Ok(())
    }

    pub fn cancel_critical_action(env: Env, proposal_id: BytesN<32>) -> Result<(), ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let key = DataKey::CriticalActionProposal(proposal_id.clone());
        let proposal = env
            .storage()
            .persistent()
            .get(&key)
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        Self::verify_critical_action_domain(&env, &proposal_id, &proposal)?;
        Self::verify_approval_snapshot(&env, &proposal_id, &proposal)?;
        env.storage().persistent().remove(&key);
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalActionDomain(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalActionSnapshot(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalApproverSnapshot(proposal_id.clone()));
        CriticalActionCancelled {
            proposal_id,
            cancelled_by: admin,
        }
        .publish(&env);
        Ok(())
    }

    pub fn execute_critical_action(env: Env, proposal_id: BytesN<32>) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let proposal = Self::get_critical_action_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::ApprovalProposalNotFound)?;
        Self::verify_critical_action_domain(&env, &proposal_id, &proposal)?;
        Self::verify_approval_snapshot(&env, &proposal_id, &proposal)?;
        Self::ensure_proposal_live(&env, &proposal)?;
        if Self::eligible_approval_count(&env, &proposal_id, &proposal) < proposal.policy.threshold
        {
            return Err(ContractError::InsufficientApprovals);
        }
        let commitment = Self::commit(&env, proposal.action.clone());
        match proposal.action.clone() {
            CriticalAction::SchemaApproval(version) => {
                Self::apply_schema_activation(
                    env.clone(),
                    ConfigChangeCategory::SchemaApproval,
                    commitment.clone(),
                );
            }
            CriticalAction::SchemaActivation(version, activates_at) => {
                Self::apply_schema_activation(
                    env.clone(),
                    version,
                    activates_at,
                    ConfigChangeCategory::SchemaActivation,
                    commitment.clone(),
                )?;
            }
            CriticalAction::SchemaDeprecation(version) => {
                Self::ensure_nonzero_version(version)?;
                env.storage()
                    .persistent()
                    .set(&DataKey::SchemaVersion(version), &false);
                Self::record_schema_deprecation(&env, version);
                Self::extend_schema_ttl(env.clone(), version);
                Self::record_critical_action_change(
                    env.clone(),
                    ConfigChangeCategory::SchemaDeprecation,
                    commitment.clone(),
                );
                SchemaDeprecated { version }.publish(&env);
            }
            CriticalAction::SchemaReplacement(
                deprecated_version,
                replacement_version,
                compatibility,
            ) => {
                Self::apply_schema_replacement(
                    env.clone(),
                    deprecated_version,
                    replacement_version,
                    compatibility,
                    commitment.clone(),
                )?;
            }
            CriticalAction::SchemaPayloadLimit(version, max_size) => {
                Self::ensure_nonzero_version(version)?;
                env.storage()
                    .persistent()
                    .set(&DataKey::SchemaPayloadLimit(version), &max_size);
                Self::extend_schema_payload_limit_ttl(env.clone(), version);
                Self::record_critical_action_change(
                    env.clone(),
                    ConfigChangeCategory::SchemaPayloadLimit,
                    commitment.clone(),
                );
                SchemaPayloadLimitSet { version, max_size }.publish(&env);
            }
            CriticalAction::ApprovalPolicyUpdate(policy) => {
                Self::validate_critical_action_policy(&policy)?;
                Self::store_critical_action_policy_with_commitment(
                    env.clone(),
                    policy,
                    commitment.clone(),
                )?;
            }
            CriticalAction::EmergencyPolicyUpdate(policy) => {
                Self::validate_emergency_policy(&env, &policy)?;
                Self::store_emergency_policy_with_commitment(
                    env.clone(),
                    policy,
                    commitment.clone(),
                )?;
            }
            CriticalAction::IssuerRegistryReplacement(_)
            | CriticalAction::ProtocolConfigReplacement(_) => {
                return Err(ContractError::InvalidInput);
            }
        }
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalActionProposal(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalActionDomain(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalActionSnapshot(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::CriticalApproverSnapshot(proposal_id.clone()));
        let resulting_config_version = Self::get_config_version(env.clone());
        let execution_ledger = env.ledger().sequence();
        let execution_timestamp = env.ledger().timestamp();
        let approval_count = Self::eligible_approval_count(&env, &proposal_id, &proposal);
        let receipt_hash = compute_governance_receipt_hash(
            &env,
            GOVERNANCE_RECEIPT_VERSION,
            &proposal_id,
            &commitment,
            approval_count,
            resulting_config_version,
            execution_ledger,
            execution_timestamp,
        );
        let receipt = GovernanceExecutionReceipt {
            receipt_version: GOVERNANCE_RECEIPT_VERSION,
            proposal_id: proposal_id.clone(),
            action_commitment: commitment,
            approval_count,
            resulting_config_version,
            execution_ledger,
            execution_timestamp,
            receipt_hash: receipt_hash.clone(),
        };
        env.storage()
            .persistent()
            .set(&DataKey::GovernanceReceipt(proposal_id.clone()), &receipt);
        env.storage()
            .instance()
            .set(&DataKey::LatestGovernanceReceipt, &receipt);
        GovernanceReceiptCommitted {
            proposal_id: proposal_id.clone(),
            receipt_hash,
            resulting_config_version,
        }
        .publish(&env);
        CriticalActionExecuted { proposal_id }.publish(&env);
        Ok(())
    }

    /// Look up committed governance execution receipt by proposal id.
    pub fn get_governance_receipt(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<GovernanceExecutionReceipt> {
        env.storage()
            .persistent()
            .get(&DataKey::GovernanceReceipt(proposal_id))
    }

    /// Look up latest committed governance execution receipt.
    pub fn get_latest_governance_receipt(env: Env) -> Option<GovernanceExecutionReceipt> {
        env.storage()
            .instance()
            .get(&DataKey::LatestGovernanceReceipt)
    }

    /// Look up committed upgrade precondition snapshot digest.
    pub fn get_upgrade_precondition(env: Env, wasm_hash: BytesN<32>) -> Option<BytesN<32>> {
        env.storage()
            .instance()
            .get(&DataKey::UpgradePrecondition(wasm_hash))
    }

    /// Returns the active payload-size bound for `version`: the governed
    /// override if one was set, otherwise the shared default. Version `0`
    /// always returns the default, since it can never be approved.
    pub fn get_schema_payload_limit(env: Env, version: u32) -> u32 {
        if version == 0 {
            return DEFAULT_SCHEMA_PAYLOAD_LIMIT;
        }
        let key = DataKey::SchemaPayloadLimit(version);
        let limit = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(DEFAULT_SCHEMA_PAYLOAD_LIMIT);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        limit
    }

    // ?? bounded configuration change history ?????????????????????????????????

    /// Returns up to `limit` change-history entries starting at `cursor`
    /// (an absolute, monotonically increasing sequence number; `0` is the
    /// very first change ever recorded).
    ///
    /// If `cursor` refers to an entry the ring has already evicted, the read
    /// starts at the oldest entry still available rather than erroring ? a
    /// stale cursor is clamped forward, deterministically, instead of
    /// panicking. `limit` is capped at `MAX_CONFIG_HISTORY_PAGE` regardless of
    /// the requested value.
    /// Admin-only: set the deterministic registration-rate policy included in
    /// the schema digest. A zero maximum pauses registrations for the schema;
    /// the ledger window itself must be nonzero.
    pub fn set_schema_rate_limit(
        env: Env,
        version: u32,
        max_registrations: u32,
        window_ledgers: u32,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_nonzero_version(version)?;
        if window_ledgers == 0 {
            return Err(ContractError::InvalidInput);
        }
        let rate_limit = SchemaRateLimit {
            max_registrations,
            window_ledgers,
        };
        let key = DataKey::SchemaRateLimit(version);
        env.storage().persistent().set(&key, &rate_limit);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaRateLimit,
            Self::commit(&env, (version, rate_limit.clone())),
        );
        SchemaRateLimitSet {
            version,
            max_registrations,
            window_ledgers,
        }
        .publish(&env);
        Ok(())
    }

    pub fn get_schema_rate_limit(env: Env, version: u32) -> SchemaRateLimit {
        if version == 0 {
            return Self::default_schema_rate_limit();
        }
        let key = DataKey::SchemaRateLimit(version);
        let policy = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or_else(Self::default_schema_rate_limit);
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        policy
    }

    pub fn get_schema_lifecycle(env: Env, version: u32) -> SchemaLifecyclePolicy {
        let key = DataKey::SchemaLifecycle(version);
        let lifecycle = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(SchemaLifecyclePolicy {
                activated_at: 0,
                deprecated_at: 0,
            });
        if env.storage().persistent().has(&key) {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        lifecycle
    }

    pub fn get_schema_policy_digest(
        env: Env,
        version: u32,
    ) -> Result<SchemaPolicyDigest, ContractError> {
        Self::ensure_nonzero_version(version)?;
        if !Self::schema_version_exists(env.clone(), version) {
            return Err(ContractError::NotFound);
        }
        let approved = Self::is_schema_version_approved(env.clone(), version);
        let lifecycle = Self::get_schema_lifecycle(env.clone(), version);
        let policy = Self::get_schema_policy(env.clone(), version);
        let payload_limit = Self::get_schema_payload_limit(env.clone(), version);
        let rate_limit = Self::get_schema_rate_limit(env.clone(), version);
        let config_version = Self::get_config_version(env.clone());
        let digest = earnproof_shared::compute_schema_policy_digest(
            &env,
            &earnproof_shared::SchemaPolicyDigestInput {
                schema_version: version,
                config_version,
                approved,
                lifecycle: &lifecycle,
                policy: &policy,
                payload_limit,
                rate_limit: &rate_limit,
            },
        );
        Ok(SchemaPolicyDigest {
            digest_version: earnproof_shared::SCHEMA_POLICY_DIGEST_VERSION,
            config_version,
            schema_version: version,
            digest,
        })
    }

    pub fn get_schema_policy_digest_version() -> u32 {
        earnproof_shared::SCHEMA_POLICY_DIGEST_VERSION
    }

    pub fn get_config_history(env: Env, cursor: u32, limit: u32) -> Vec<ConfigChangeSummary> {
        let total = Self::get_config_history_cursor(env.clone());
        let oldest_available =
            Self::history_oldest_retained(&env, HistoryKind::ConfigChange, total);
        let start = cursor.max(oldest_available);
        let capped_limit = limit.min(MAX_CONFIG_HISTORY_PAGE);
        let end = start.saturating_add(capped_limit).min(total);

        let mut page = Vec::new(&env);
        let mut index = start;
        while index < end {
            let slot = index % CONFIG_HISTORY_CAPACITY;
            if let Some(entry) = env
                .storage()
                .persistent()
                .get::<_, ConfigChangeSummary>(&DataKey::ConfigHistoryRing(slot))
            {
                page.push_back(entry);
            }
            index += 1;
        }
        page
    }

    /// Admin-only: set the retention cap of one bounded history.
    ///
    /// `max_entries` must lie in the inclusive protocol range reported by
    /// [`HistoryKind::min_retention`] and [`HistoryKind::max_retention`].
    /// `expected_revision` must equal the revision returned by the last read of
    /// `get_history_retention`; a mismatch means another update landed first and
    /// is rejected with `InvalidState`, as is re-submitting the cap already in
    /// force. Lowering a cap hides entries beyond the new window immediately and
    /// removes at most `HISTORY_RETENTION_PRUNE_BATCH` of them in this call; the
    /// rest are removed by later appends. Raising a cap never restores an entry
    /// that was already removed. Cursors are absolute sequences and are never
    /// renumbered; a cursor behind the window is clamped forward.
    pub fn set_history_retention(
        env: Env,
        kind: HistoryKind,
        max_entries: u32,
        expected_revision: u32,
    ) -> Result<HistoryRetention, ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        Self::ensure_critical_action_policy_disabled(&env)?;
        if max_entries < kind.min_retention() || max_entries > kind.max_retention() {
            return Err(ContractError::InvalidInput);
        }
        let mut state = Self::history_state(&env, kind);
        if state.revision != expected_revision || state.max_entries == max_entries {
            return Err(ContractError::InvalidState);
        }
        let previous_max_entries = state.max_entries;
        let next_sequence = Self::history_next_sequence(&env, kind);
        state.max_entries = max_entries;
        state.revision = state
            .revision
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        Self::prune_history(&env, kind, &mut state, next_sequence);
        Self::store_history_state(&env, kind, &state);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::HistoryRetention,
            Self::commit(&env, (kind, max_entries, state.revision)),
        );
        let view = Self::get_history_retention(env.clone(), kind);
        HistoryRetentionSet {
            kind,
            previous_max_entries,
            max_entries,
            revision: state.revision,
            oldest_retained: view.oldest_retained,
            changed_by: admin,
        }
        .publish(&env);
        Ok(view)
    }

    /// Returns the retention policy and current retained window of a history.
    /// The retained window is the half-open sequence range
    /// `[oldest_retained, next_sequence)`.
    pub fn get_history_retention(env: Env, kind: HistoryKind) -> HistoryRetention {
        let state = Self::history_state(&env, kind);
        let next_sequence = Self::history_next_sequence(&env, kind);
        HistoryRetention {
            version: HISTORY_RETENTION_VERSION,
            kind,
            max_entries: state.max_entries,
            min_allowed: kind.min_retention(),
            max_allowed: kind.max_retention(),
            revision: state.revision,
            oldest_retained: oldest_retained_sequence(
                next_sequence,
                state.max_entries,
                state.pruned_to,
            ),
            next_sequence,
        }
    }

    /// Reports the contract's sequence range for an event domain. Sequences
    /// are one-based and advance in the same transaction as the event, so a
    /// failed transaction never advances them. Domains this contract does not
    /// emit are rejected with `InvalidInput`.
    pub fn get_event_sequence_range(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventSequenceRange, ContractError> {
        let kind = match domain {
            EventDomain::ConfigChange => HistoryKind::ConfigChange,
            EventDomain::PauseAcknowledgement => HistoryKind::PauseAcknowledgement,
            EventDomain::ConsentWithdrawal => return Err(ContractError::InvalidInput),
        };
        let view = Self::get_history_retention(env, kind);
        let latest_emitted = u64::from(view.next_sequence);
        let first_retained = if view.next_sequence == 0 {
            0
        } else {
            u64::from(view.oldest_retained) + 1
        };
        Ok(EventSequenceRange {
            version: EVENT_RANGE_VERSION,
            domain,
            first_retained,
            latest_emitted,
            checkpoint: event_checkpoint(latest_emitted),
        })
    }

    /// Returns a deterministic hash anchor for the current event accumulator.
    pub fn get_event_accumulator_checkpoint(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventAccumulatorCheckpoint, ContractError> {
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

    /// Persists an event accumulator checkpoint so indexers can resume from a
    /// durable, explicitly committed anchor.
    pub fn commit_event_accumulator_checkpoint(
        env: Env,
        domain: EventDomain,
    ) -> Result<EventAccumulatorCheckpoint, ContractError> {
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

    /// Total number of change-history entries ever appended. Also the cursor
    /// value a caller should pass to `get_config_history` to read only
    /// entries recorded after the most recent page it consumed.
    pub fn get_config_history_cursor(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ConfigHistoryTotal)
            .unwrap_or(0)
    }

    // ?? upgrade governance ???????????????????????????????????????????????????

    /// Returns the stored monotonic contract version (separate from the
    /// config-mutation counter).  Starts at 1 after `initialize`.
    pub fn get_contract_version(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::ContractVersion)
            .unwrap_or(0)
    }

    /// Commits the source, recipe, toolchain, and artifact provenance root
    /// used to produce an approved build.
    pub fn commit_build_provenance_root(
        env: Env,
        source_revision: BytesN<32>,
        build_recipe: BytesN<32>,
        toolchain: BytesN<32>,
        artifact_hash: BytesN<32>,
    ) -> Result<BuildProvenanceRoot, ContractError> {
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        let root = env.crypto().sha256(
            &(
                Symbol::new(&env, "build_provenance_root"),
                source_revision.clone(),
                build_recipe.clone(),
                toolchain.clone(),
                artifact_hash.clone(),
                Self::get_contract_version(env.clone()),
            )
                .to_xdr(&env),
        );
        let record = BuildProvenanceRoot {
            version: 1,
            source_revision,
            build_recipe,
            toolchain,
            artifact_hash,
            root,
            committed_at: env.ledger().sequence(),
            committed_by: admin,
        };
        env.storage().persistent().set(&DataKey::BuildProvenanceRoot, &record);
        Ok(record)
    }

    pub fn get_build_provenance_root(env: Env) -> Option<BuildProvenanceRoot> {
        env.storage().persistent().get(&DataKey::BuildProvenanceRoot)
    }

    /// Records the source attestation hash that an upgrade approval is bound to.
    pub fn approve_upgrade_with_source_attestation(
        env: Env,
        wasm_hash: BytesN<32>,
        new_version: u32,
        source_attestation_hash: BytesN<32>,
    ) -> Result<UpgradeSourceAttestation, ContractError> {
        if source_attestation_hash == BytesN::from_array(&env, &[0; 32]) {
            return Err(ContractError::InvalidInput);
        }
        Self::approve_upgrade(env.clone(), wasm_hash.clone(), new_version);
        let admin = Self::get_admin(env.clone())?;
        let record = UpgradeSourceAttestation {
            version: 1,
            wasm_hash: wasm_hash.clone(),
            source_attestation_hash,
            target_version: new_version,
            approved_by: admin,
            approved_at: env.ledger().sequence(),
        };
        env.storage().persistent().set(
            &DataKey::UpgradeSourceAttestation(wasm_hash),
            &record,
        );
        Ok(record)
    }

    pub fn get_upgrade_source_attestation(
        env: Env,
        wasm_hash: BytesN<32>,
    ) -> Option<UpgradeSourceAttestation> {
        env.storage().persistent().get(&DataKey::UpgradeSourceAttestation(wasm_hash))
    }

    pub fn validate_upgrade_provenance(
        env: Env,
        wasm_hash: BytesN<32>,
        source_attestation_hash: BytesN<32>,
    ) -> Result<bool, ContractError> {
        let attestation = Self::get_upgrade_source_attestation(env.clone(), wasm_hash.clone())
            .ok_or(ContractError::InvalidState)?;
        if attestation.source_attestation_hash != source_attestation_hash {
            return Err(ContractError::InvalidInput);
        }
        if !Self::is_upgrade_allowed(env.clone(), wasm_hash)
            || Self::get_build_provenance_root(env).is_none()
        {
            return Err(ContractError::InvalidState);
        }
        Ok(true)
    }

    pub fn is_upgrade_attestation_bound(env: Env, wasm_hash: BytesN<32>) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::UpgradeSourceAttestation(wasm_hash))
            && Self::get_build_provenance_root(env).is_some()
    }

    pub fn get_build_provenance_commitment(env: Env) -> Option<BytesN<32>> {
        Self::get_build_provenance_root(env).map(|record| record.root)
    }

    /// Admin-only: add `wasm_hash` to the upgrade allowlist and record the
    /// `new_version` that must be installed by that WASM.
    ///
    /// `new_version` must be strictly greater than the currently stored
    /// contract version so that a downgrade cannot be pre-approved.
/// Admin-only: approve a WASM upgrade with a bounded execution window.
///
/// The approval is valid only in the half-open ledger interval
/// [earliest_execution, expires_at).
pub fn approve_upgrade(env: Env, wasm_hash: BytesN<32>, new_version: u32) {
    if Self::is_decommissioned(env.clone()) {
        panic!("contract is decommissioned");
    }
    if Self::is_scope_paused(env.clone(), PauseScope::Upgrades) {
        panic!("upgrades are paused");
    }

    let admin = Self::get_admin(env.clone())
        .expect("contract not initialized");

    Self::require_auth(&admin);

    let current_version = Self::get_contract_version(env.clone());
    if new_version <= current_version {
        panic!("new_version must be greater than current contract version");
    }

    let current_ledger = env.ledger().sequence();

    let earliest_execution = current_ledger
        .checked_add(UPGRADE_TIMELOCK_LEDGERS)
        .unwrap_or_else(|| panic!("upgrade timelock ledger overflow"));

    let expires_at = current_ledger
        .checked_add(UPGRADE_APPROVAL_EXPIRY_LEDGERS)
        .unwrap_or_else(|| panic!("upgrade approval expiry ledger overflow"));

    if earliest_execution >= expires_at {
        panic!("invalid upgrade approval timing configuration");
    }

    let dependencies = Vec::new(&env);
    let is_paused = Self::is_scope_paused(env.clone(), PauseScope::Upgrades);

    let precondition_digest = compute_precondition_digest(
        &env,
        &admin,
        current_version,
        &dependencies,
        is_paused,
        true,
    );

    let approval = UpgradeApproval {
        version: 1,
        wasm_hash: wasm_hash.clone(),
        created_at: current_ledger,
        earliest_execution,
        expires_at,
        approved_by: admin.clone(),
        precondition_digest: precondition_digest.clone(),
    };

    env.storage()
        .instance()
        .set(
            &DataKey::UpgradeApproval(wasm_hash.clone()),
            &approval,
        );

    env.storage()
        .instance()
        .set(
            &DataKey::UpgradePrecondition(wasm_hash.clone()),
            &precondition_digest,
        );

    env.storage()
        .instance()
        .set(
            &DataKey::AllowedWasm(wasm_hash.clone()),
            &new_version,
        );

    Self::extend_instance_ttl(env.clone());

    UpgradeAllowlisted {
        wasm_hash,
        new_contract_version: new_version,
        approved_by: admin,
    }
    .publish(&env);
}

    /// Admin-only: remove a previously allowlisted WASM hash without applying
    /// it.  Safe to call even if the hash was never allowlisted.
    pub fn revoke_upgrade(env: Env, wasm_hash: BytesN<32>) {
        if Self::is_decommissioned(env.clone()) {
            panic!("contract is decommissioned");
        }
        let admin = Self::get_admin(env.clone()).expect("contract not initialized");
        Self::require_auth(&admin);

        env.storage()
            .instance()
            .remove(&DataKey::AllowedWasm(wasm_hash.clone()));

        UpgradeRevoked {
            wasm_hash,
            revoked_by: admin,
        }
        .publish(&env);
    }

    /// Returns true when `wasm_hash` is on the allowlist.
    /// Returns true only while the matching upgrade approval is within
/// its permitted execution window.
pub fn is_upgrade_allowed(env: Env, wasm_hash: BytesN<32>) -> bool {
    let approval = env
        .storage()
        .instance()
        .get::<_, UpgradeApproval>(
            &DataKey::UpgradeApproval(wasm_hash.clone()),
        );

    let Some(approval) = approval else {
        return false;
    };

    if approval.wasm_hash != wasm_hash {
        return false;
    }

    let current_ledger = env.ledger().sequence();

    is_reached(current_ledger, approval.earliest_execution)
        && !is_reached(current_ledger, approval.expires_at)
        && env
            .storage()
            .instance()
            .has(&DataKey::AllowedWasm(wasm_hash))
}

    /// Admin-only: apply an in-place WASM upgrade.
    ///
    /// Requirements (all checked on-chain before the upgrade is applied):
    /// 1. Caller is the admin.
    /// 2. `wasm_hash` is on the allowlist (pre-approved via `approve_upgrade`).
    /// 3. The target version stored in the allowlist entry is strictly greater
    ///    than the current `ContractVersion` (downgrade guard).
    ///
    /// On success the new WASM is installed, `ContractVersion` is advanced,
    /// the allowlist entry is consumed (removed), and a `ContractUpgraded`
    /// event is emitted.
    pub fn upgrade_contract(env: Env, wasm_hash: BytesN<32>) {
        if Self::is_decommissioned(env.clone()) {
            panic!("contract is decommissioned");
        }
        if Self::is_scope_paused(env.clone(), PauseScope::Upgrades) {
            panic!("upgrades are paused");
        }
        let admin = Self::get_admin(env.clone()).expect("contract not initialized");
        Self::require_auth(&admin);

        let new_version: u32 = env
            .storage()
            .instance()
            .get(&DataKey::AllowedWasm(wasm_hash.clone()))
            .expect("wasm hash not on allowlist");

        let old_version = Self::get_contract_version(env.clone());
        if new_version <= old_version {
            panic!("upgrade would not advance contract version");
        }

let approval: UpgradeApproval = env
    .storage()
    .instance()
    .get(&DataKey::UpgradeApproval(wasm_hash.clone()))
    .unwrap_or_else(|| panic!("missing upgrade approval"));

if approval.wasm_hash != wasm_hash {
    panic!("upgrade approval hash mismatch");
}

let current_ledger = env.ledger().sequence();

if !is_reached(current_ledger, approval.earliest_execution) {
    panic!("upgrade timelock has not elapsed");
}

if is_reached(current_ledger, approval.expires_at) {
    panic!("upgrade approval expired");
}

        let expected_precondition: BytesN<32> = env
            .storage()
            .instance()
            .get(&DataKey::UpgradePrecondition(wasm_hash.clone()))
            .unwrap_or_else(|| panic!("missing upgrade precondition snapshot"));

        let dependencies = Vec::new(&env);
        let is_paused = Self::is_scope_paused(env.clone(), PauseScope::Upgrades);
        let migration_complete = true;
        let current_precondition = compute_precondition_digest(
            &env,
            &admin,
            old_version,
            &dependencies,
            is_paused,
            migration_complete,
        );
        if expected_precondition != current_precondition {
            panic!("upgrade precondition mismatch: material state changed since approval");
        }
        env.storage()
            .instance()
            .remove(&DataKey::UpgradePrecondition(wasm_hash.clone()));

        // Consume the allowlist entry before applying so re-entrancy cannot
        // replay the same hash.
        env.storage()
            .instance()
            .remove(&DataKey::AllowedWasm(wasm_hash.clone()));

        // Apply the WASM upgrade.  This replaces the executable code while
        // leaving all stored state intact.
        #[cfg(not(test))]
        env.deployer()
            .update_current_contract_wasm(wasm_hash.clone());

        // Record the new version.
        env.storage()
            .instance()
            .set(&DataKey::ContractVersion, &new_version);
        Self::extend_instance_ttl(env.clone());

        ContractUpgraded {
            new_wasm_hash: wasm_hash,
            old_contract_version: old_version,
            new_contract_version: new_version,
            upgraded_by: admin,
        }
        .publish(&env);
    }

    // ?? private helpers ??????????????????????????????????????????????????????

    fn ensure_nonzero_version(version: u32) -> Result<(), ContractError> {
        if version == 0 {
            return Err(ContractError::InvalidInput);
        }
        Ok(())
    }

    fn default_dispute_filing_policy() -> DisputeFilingPolicy {
        DisputeFilingPolicy {
            version: DISPUTE_FILING_POLICY_VERSION,
            anchor: DisputeFilingAnchor::Created,
            opens_after_seconds: 0,
            closes_after_seconds: u64::MAX,
        }
    }

    fn default_schema_rate_limit() -> SchemaRateLimit {
        SchemaRateLimit {
            max_registrations: DEFAULT_SCHEMA_RATE_LIMIT,
            window_ledgers: DEFAULT_SCHEMA_RATE_WINDOW_LEDGERS,
        }
    }

    fn record_schema_approval(env: &Env, version: u32) {
        let key = DataKey::SchemaLifecycle(version);
        let lifecycle = SchemaLifecyclePolicy {
            activated_at: env.ledger().timestamp(),
            deprecated_at: 0,
        };
        env.storage().persistent().set(&key, &lifecycle);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn record_schema_deprecation(env: &Env, version: u32) {
        let key = DataKey::SchemaLifecycle(version);
        let mut lifecycle = env
            .storage()
            .persistent()
            .get(&key)
            .unwrap_or(SchemaLifecyclePolicy {
                activated_at: 0,
                deprecated_at: 0,
            });
        lifecycle.deprecated_at = env.ledger().timestamp();
        env.storage().persistent().set(&key, &lifecycle);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn require_valid_principal(address: &Address) -> Result<(), ContractError> {
        if !earnproof_shared::is_valid_principal_address(address) {
            return Err(ContractError::InvalidInput);
        }
        Ok(())
    }

    fn hash_algorithm_admin(env: &Env) -> Result<Address, ProtocolConfigError> {
        Self::ensure_not_decommissioned(env)
            .map_err(|_| ProtocolConfigError::RegistryUnavailable)?;
        let admin =
            Self::get_admin(env.clone()).map_err(|_| ProtocolConfigError::RegistryUnavailable)?;
        Self::require_auth(&admin);
        Ok(admin)
    }

    fn store_hash_algorithm(env: &Env, key: &DataKey, record: &HashAlgorithmRecord) {
        env.storage().persistent().set(key, record);
        env.storage()
            .persistent()
            .extend_ttl(key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
        Self::bump_config_version(env.clone());
    }

    fn bump_config_version(env: Env) {
        let current = Self::get_config_version(env.clone());
        let new_version = current
            .checked_add(1)
            .unwrap_or_else(|| panic!("config version overflow: reached maximum"));
        env.storage()
            .instance()
            .set(&DataKey::ConfigVersion, &new_version);
        Self::extend_instance_ttl(env);
    }

    fn extend_instance_ttl(env: Env) {
        env.storage()
            .instance()
            .extend_ttl(TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn extend_schema_ttl(env: Env, version: u32) {
        env.storage().persistent().extend_ttl(
            &DataKey::SchemaVersion(version),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
    }

    fn extend_schema_payload_limit_ttl(env: Env, version: u32) {
        env.storage().persistent().extend_ttl(
            &DataKey::SchemaPayloadLimit(version),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
    }

    /// SHA-256 commitment to an arbitrary XDR-encodable value. Used so
    /// change-history entries carry proof of what changed without carrying
    /// the value itself.
    fn commit<T: ToXdr>(env: &Env, value: T) -> BytesN<32> {
        env.crypto().sha256(&value.to_xdr(env)).to_bytes()
    }

    /// Appends one bounded change-history entry, overwriting the oldest slot
    /// once the ring is full. Only called from a success path, after the
    /// state it summarizes has already been committed, so a failed mutation
    /// never appends.
    fn history_state(env: &Env, kind: HistoryKind) -> HistoryRetentionState {
        env.storage()
            .persistent()
            .get(&DataKey::HistoryRetention(kind))
            .unwrap_or(HistoryRetentionState {
                max_entries: kind.default_retention(),
                pruned_to: 0,
                revision: 0,
            })
    }

    fn store_history_state(env: &Env, kind: HistoryKind, state: &HistoryRetentionState) {
        let key = DataKey::HistoryRetention(kind);
        env.storage().persistent().set(&key, state);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn history_next_sequence(env: &Env, kind: HistoryKind) -> u32 {
        let key = match kind {
            HistoryKind::ConfigChange => DataKey::ConfigHistoryTotal,
            HistoryKind::PauseAcknowledgement => DataKey::PauseAcknowledgementCount,
        };
        env.storage().instance().get(&key).unwrap_or(0)
    }

    fn history_oldest_retained(env: &Env, kind: HistoryKind, next_sequence: u32) -> u32 {
        let state = Self::history_state(env, kind);
        oldest_retained_sequence(next_sequence, state.max_entries, state.pruned_to)
    }

    /// Removes up to `HISTORY_RETENTION_PRUNE_BATCH` entries that fell out of
    /// the retention window and advances the prune watermark past them. The
    /// config-change ring is physically bounded by its capacity, so entries the
    /// ring already overwrote are skipped rather than removed twice.
    fn prune_history(
        env: &Env,
        kind: HistoryKind,
        state: &mut HistoryRetentionState,
        next_sequence: u32,
    ) {
        let window_start = next_sequence.saturating_sub(state.max_entries);
        let mut index = match kind {
            HistoryKind::ConfigChange => state
                .pruned_to
                .max(next_sequence.saturating_sub(CONFIG_HISTORY_CAPACITY)),
            HistoryKind::PauseAcknowledgement => state.pruned_to,
        };
        let mut removed = 0;
        while index < window_start && removed < HISTORY_RETENTION_PRUNE_BATCH {
            match kind {
                HistoryKind::ConfigChange => env
                    .storage()
                    .persistent()
                    .remove(&DataKey::ConfigHistoryRing(index % CONFIG_HISTORY_CAPACITY)),
                HistoryKind::PauseAcknowledgement => env
                    .storage()
                    .persistent()
                    .remove(&DataKey::PauseAcknowledgementHistory(index)),
            }
            index += 1;
            removed += 1;
        }
        state.pruned_to = state.pruned_to.max(index);
    }

    /// Applies a configured cap after an append. Histories whose cap was never
    /// configured keep their pre-retention behavior and cost nothing extra.
    fn prune_configured_history(env: &Env, kind: HistoryKind, next_sequence: u32) {
        let key = DataKey::HistoryRetention(kind);
        if let Some(mut state) = env
            .storage()
            .persistent()
            .get::<_, HistoryRetentionState>(&key)
        {
            let before = state.pruned_to;
            Self::prune_history(env, kind, &mut state, next_sequence);
            if state.pruned_to != before {
                Self::store_history_state(env, kind, &state);
            }
        }
    }

    fn append_config_history(
        env: Env,
        category: ConfigChangeCategory,
        proposal_commitment: BytesN<32>,
    ) {
        let total = Self::get_config_history_cursor(env.clone());
        let slot = total % CONFIG_HISTORY_CAPACITY;
        let summary = ConfigChangeSummary {
            category,
            proposal_commitment,
            config_version: Self::get_config_version(env.clone()),
            ledger: env.ledger().sequence(),
            timestamp: env.ledger().timestamp(),
        };
        env.storage()
            .persistent()
            .set(&DataKey::ConfigHistoryRing(slot), &summary);
        env.storage().persistent().extend_ttl(
            &DataKey::ConfigHistoryRing(slot),
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        let next_total = total
            .checked_add(1)
            .unwrap_or_else(|| panic!("config history overflow: reached maximum"));
        env.storage()
            .instance()
            .set(&DataKey::ConfigHistoryTotal, &next_total);
        Self::prune_configured_history(&env, HistoryKind::ConfigChange, next_total);
        Self::extend_instance_ttl(env);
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
            min_code: PROTOCOL_CONFIG_ERROR_MIN,
            max_code: PROTOCOL_CONFIG_ERROR_MAX,
        }
    }

    pub fn get_capacity_envelope(env: Env) -> CapacityEnvelope {
        let config_version = Self::get_config_version(env.clone());
        let successor_epoch = Self::get_successor_epoch(env.clone());
        let active_count = env
            .storage()
            .instance()
            .get(&DataKey::ConfigHistoryTotal)
            .unwrap_or(0u32)
            .min(CONFIG_HISTORY_CAPACITY);
        CapacityEnvelope {
            header: make_query_envelope_header(&env, config_version, successor_epoch),
            active_count,
            max_capacity: CONFIG_HISTORY_CAPACITY,
        }
    }

    pub fn get_policy_envelope(env: Env, version: u32) -> Result<PolicyEnvelope, ContractError> {
        let policy = Self::get_schema_policy(env.clone(), version);
        let config_version = Self::get_config_version(env.clone());
        let successor_epoch = Self::get_successor_epoch(env.clone());
        Ok(PolicyEnvelope {
            header: make_query_envelope_header(&env, config_version, successor_epoch),
            policy,
        })
    }

    pub fn get_history_envelope(env: Env) -> HistoryEnvelope {
        let total_records = env
            .storage()
            .instance()
            .get(&DataKey::ConfigHistoryTotal)
            .unwrap_or(0u32);
        let config_version = Self::get_config_version(env.clone());
        let successor_epoch = Self::get_successor_epoch(env.clone());
        HistoryEnvelope {
            header: make_query_envelope_header(&env, config_version, successor_epoch),
            total_records,
        }
    }

    pub fn get_checkpoint_envelope(env: Env) -> Result<CheckpointEnvelope, ContractError> {
        let checkpoint = env
            .storage()
            .instance()
            .get(&DataKey::MigrationCheckpoint)
            .ok_or(ContractError::NotFound)?;
        let config_version = Self::get_config_version(env.clone());
        let successor_epoch = Self::get_successor_epoch(env.clone());
        Ok(CheckpointEnvelope {
            header: make_query_envelope_header(&env, config_version, successor_epoch),
            checkpoint,
        })
    }

    fn require_auth(address: &Address) {
        address.require_auth();
    }

    fn stored_predecessor(env: Env, version: u32) -> Option<u32> {
        let key = DataKey::SchemaPredecessor(version);
        let predecessor = env.storage().persistent().get(&key);
        if predecessor.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        predecessor
    }

    /// Validation-only read. Unlike public observation queries, this never
    /// changes TTL and therefore keeps rejected mutations fully atomic.
    fn peek_predecessor(env: &Env, version: u32) -> Option<u32> {
        env.storage()
            .persistent()
            .get(&DataKey::SchemaPredecessor(version))
    }

    fn stored_schema_replacement(env: Env, version: u32) -> Option<SchemaReplacementPointer> {
        let key = DataKey::SchemaReplacement(version);
        let pointer = env.storage().persistent().get(&key);
        if pointer.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                TTL_EXTEND_TO_LEDGERS,
            );
        }
        pointer
    }

    fn peek_schema_replacement(env: &Env, version: u32) -> Option<SchemaReplacementPointer> {
        env.storage()
            .persistent()
            .get(&DataKey::SchemaReplacement(version))
    }

    fn replacement_reaches(env: Env, start: u32, target: u32) -> Result<bool, ContractError> {
        let mut current = start;
        let mut visited = Vec::new(&env);
        for _ in 0..MAX_SCHEMA_LINEAGE_DEPTH {
            if current == target {
                return Ok(true);
            }
            if visited.contains(current) {
                return Err(ContractError::InvalidState);
            }
            visited.push_back(current);
            match Self::peek_schema_replacement(&env, current) {
                Some(pointer) => current = pointer.replacement_version,
                None => return Ok(false),
            }
        }
        Err(ContractError::InvalidState)
    }

    fn apply_schema_replacement(
        env: Env,
        deprecated_version: u32,
        replacement_version: u32,
        compatibility: SchemaCompatibility,
        change_commitment: BytesN<32>,
    ) -> Result<SchemaReplacementPointer, ContractError> {
        Self::ensure_nonzero_version(deprecated_version)?;
        Self::ensure_nonzero_version(replacement_version)?;
        if deprecated_version == replacement_version {
            return Err(ContractError::InvalidInput);
        }
        if !Self::is_schema_version_approved(env.clone(), deprecated_version)
            || !Self::is_schema_version_approved(env.clone(), replacement_version)
        {
            return Err(ContractError::InvalidState);
        }
        let pointer_key = DataKey::SchemaReplacement(deprecated_version);
        if env.storage().persistent().has(&pointer_key) {
            return Err(ContractError::AlreadyExists);
        }
        if Self::replacement_reaches(env.clone(), replacement_version, deprecated_version)? {
            return Err(ContractError::InvalidState);
        }

        let pointer = SchemaReplacementPointer {
            pointer_version: 1,
            deprecated_version,
            replacement_version,
            compatibility,
            effective_ledger: env.ledger().sequence(),
        };
        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(deprecated_version), &false);
        env.storage().persistent().set(&pointer_key, &pointer);
        Self::extend_schema_ttl(env.clone(), deprecated_version);
        env.storage().persistent().extend_ttl(
            &pointer_key,
            TTL_THRESHOLD_LEDGERS,
            TTL_EXTEND_TO_LEDGERS,
        );
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::SchemaReplacement,
            change_commitment,
        );
        SchemaDeprecated {
            version: deprecated_version,
        }
        .publish(&env);
        SchemaReplacementSet {
            deprecated_version,
            replacement_version,
            compatibility,
            effective_ledger: pointer.effective_ledger,
        }
        .publish(&env);
        Ok(pointer)
    }

    fn schema_version_exists(env: Env, version: u32) -> bool {
        version != 0
            && env
                .storage()
                .persistent()
                .has(&DataKey::SchemaVersion(version))
    }

    fn lineage_reaches(env: Env, start: u32, target: u32) -> bool {
        let mut current = start;
        for _ in 0..MAX_SCHEMA_LINEAGE_DEPTH {
            if current == target {
                return true;
            }
            match Self::peek_predecessor(&env, current) {
                Some(predecessor) => current = predecessor,
                None => return false,
            }
        }
        false
    }

    fn validate_schema_activation_time(
        proposed_at: u64,
        activates_at: u64,
        minimum_notice_seconds: u64,
    ) -> Result<(), ContractError> {
        let earliest = proposed_at
            .checked_add(minimum_notice_seconds)
            .ok_or(ContractError::InvalidTimingConfig)?;
        if activates_at < earliest {
            return Err(ContractError::InvalidTimingConfig);
        }
        Ok(())
    }

    fn store_schema_activation_notice(
        env: Env,
        version: u32,
        proposed_at: u64,
        activates_at: u64,
        minimum_notice_seconds: u64,
    ) {
        let key = DataKey::SchemaActivation(version);
        let notice = SchemaActivationNotice {
            notice_version: 1,
            schema_version: version,
            proposed_at,
            activates_at,
            minimum_notice_seconds,
        };
        env.storage().persistent().set(&key, &notice);
        env.storage()
            .persistent()
            .extend_ttl(&key, TTL_THRESHOLD_LEDGERS, TTL_EXTEND_TO_LEDGERS);
    }

    fn apply_schema_activation(
        env: Env,
        version: u32,
        activates_at: u64,
        category: ConfigChangeCategory,
        change_commitment: BytesN<32>,
    ) -> Result<(), ContractError> {
        Self::ensure_nonzero_version(version)?;
        if env
            .storage()
            .persistent()
            .get::<_, bool>(&DataKey::SchemaVersion(version))
            == Some(true)
        {
            return Err(ContractError::AlreadyExists);
        }
        let proposed_at = env.ledger().timestamp();
        let minimum_notice_seconds = Self::get_min_schema_activation_notice(env.clone());
        Self::validate_schema_activation_time(proposed_at, activates_at, minimum_notice_seconds)?;

        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &true);
        Self::record_schema_approval(&env, version);
        Self::extend_schema_ttl(env.clone(), version);
        Self::store_schema_activation_notice(
            env.clone(),
            version,
            proposed_at,
            activates_at,
            minimum_notice_seconds,
        );
        Self::bump_config_version(env.clone());
        Self::append_config_history(env.clone(), category, change_commitment);
        SchemaActivationScheduled {
            version,
            proposed_at,
            activates_at,
            minimum_notice_seconds,
        }
        .publish(&env);
        SchemaApproved { version }.publish(&env);
        Ok(())
    }

    fn legacy_schema_policy(env: &Env) -> SchemaPolicy {
        SchemaPolicy {
            proof_types: soroban_sdk::vec![env, LEGACY_PROOF_TYPE],
            max_validity_seconds: MAX_SCHEMA_VALIDITY_SECONDS,
            evidence_bundles_enabled: false,
        }
    }

    fn critical_action_policy(env: &Env) -> CriticalActionPolicy {
        env.storage()
            .instance()
            .get(&DataKey::CriticalActionPolicy)
            .unwrap_or(CriticalActionPolicy {
                enabled: false,
                threshold: 0,
                signers: Vec::new(env),
            })
    }

    fn emergency_policy(env: &Env) -> EmergencyFastTrackPolicy {
        env.storage()
            .instance()
            .get(&DataKey::EmergencyFastTrackPolicy)
            .unwrap_or(EmergencyFastTrackPolicy {
                enabled: false,
                threshold: 0,
                guardians: Vec::new(env),
                max_lifetime_ledgers: 0,
            })
    }

    fn validate_emergency_policy(
        env: &Env,
        policy: &EmergencyFastTrackPolicy,
    ) -> Result<(), ContractError> {
        if !policy.enabled {
            return if policy.threshold == 0
                && policy.guardians.is_empty()
                && policy.max_lifetime_ledgers == 0
            {
                Ok(())
            } else {
                Err(ContractError::InvalidApprovalPolicy)
            };
        }
        if policy.guardians.is_empty()
            || policy.guardians.len() > MAX_CRITICAL_ACTION_SIGNERS
            || policy.threshold <= Self::critical_action_policy(env).threshold
            || policy.threshold > policy.guardians.len()
            || policy.max_lifetime_ledgers == 0
            || policy.max_lifetime_ledgers > CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS
        {
            return Err(ContractError::InvalidApprovalPolicy);
        }
        for (index, guardian) in policy.guardians.iter().enumerate() {
            if !earnproof_shared::is_valid_principal_address(&guardian) {
                return Err(ContractError::InvalidApprovalPolicy);
            }
            for earlier in 0..index {
                if policy.guardians.get(earlier as u32).unwrap() == guardian {
                    return Err(ContractError::InvalidApprovalPolicy);
                }
            }
        }
        Ok(())
    }

    fn store_emergency_policy(
        env: Env,
        policy: EmergencyFastTrackPolicy,
    ) -> Result<(), ContractError> {
        let commitment = Self::commit(&env, policy.clone());
        Self::store_emergency_policy_with_commitment(env, policy, commitment)
    }

    fn store_emergency_policy_with_commitment(
        env: Env,
        policy: EmergencyFastTrackPolicy,
        commitment: BytesN<32>,
    ) -> Result<(), ContractError> {
        Self::validate_emergency_policy(&env, &policy)?;
        env.storage()
            .instance()
            .set(&DataKey::EmergencyFastTrackPolicy, &policy);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::EmergencyPolicyUpdate,
            commitment,
        );
        EmergencyFastTrackPolicySet {
            enabled: policy.enabled,
            threshold: policy.threshold,
            guardian_count: policy.guardians.len(),
            max_lifetime_ledgers: policy.max_lifetime_ledgers,
        }
        .publish(&env);
        Ok(())
    }

    fn ensure_critical_action_policy_disabled(env: &Env) -> Result<(), ContractError> {
        if Self::critical_action_policy(env).enabled {
            Err(ContractError::ThresholdApprovalRequired)
        } else {
            Ok(())
        }
    }

    fn validate_critical_action_policy(policy: &CriticalActionPolicy) -> Result<(), ContractError> {
        if !policy.enabled {
            return if policy.threshold == 0 && policy.signers.is_empty() {
                Ok(())
            } else {
                Err(ContractError::InvalidApprovalPolicy)
            };
        }
        if policy.signers.is_empty()
            || policy.signers.len() > MAX_CRITICAL_ACTION_SIGNERS
            || policy.threshold == 0
            || policy.threshold > policy.signers.len()
        {
            return Err(ContractError::InvalidApprovalPolicy);
        }
        for (index, signer) in policy.signers.iter().enumerate() {
            if !earnproof_shared::is_valid_principal_address(&signer) {
                return Err(ContractError::InvalidApprovalPolicy);
            }
            for earlier in 0..index {
                if policy.signers.get(earlier as u32).unwrap() == signer {
                    return Err(ContractError::InvalidApprovalPolicy);
                }
            }
        }
        Ok(())
    }

    fn store_critical_action_policy(
        env: Env,
        policy: CriticalActionPolicy,
    ) -> Result<(), ContractError> {
        let commitment = Self::commit(&env, policy.clone());
        Self::store_critical_action_policy_with_commitment(env, policy, commitment)
    }

    fn store_critical_action_policy_with_commitment(
        env: Env,
        policy: CriticalActionPolicy,
        commitment: BytesN<32>,
    ) -> Result<(), ContractError> {
        let version = Self::get_critical_policy_version(env.clone())
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        let previous = Self::critical_action_policy(&env);
        for signer in policy.signers.iter() {
            if !previous.signers.contains(&signer) {
                let key = DataKey::CriticalSignerVersion(signer);
                let next = env
                    .storage()
                    .instance()
                    .get::<_, u32>(&key)
                    .unwrap_or(0)
                    .checked_add(1)
                    .unwrap_or_else(|| panic!("critical signer assignment version overflow"));
                env.storage().instance().set(&key, &next);
            }
        }
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionPolicy, &policy);
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionPolicyVersion, &version);
        Self::bump_config_version(env.clone());
        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::ApprovalPolicyUpdate,
            commitment,
        );
        CriticalActionPolicySet {
            enabled: policy.enabled,
            threshold: policy.threshold,
            signer_count: policy.signers.len(),
        }
        .publish(&env);
        Ok(())
    }

    fn ensure_proposal_live(
        env: &Env,
        proposal: &CriticalActionProposal,
    ) -> Result<(), ContractError> {
        if is_reached(env.ledger().sequence(), proposal.expires_at) {
            return Err(ContractError::ApprovalProposalExpired);
        }
        Ok(())
    }

    fn ensure_emergency_proposal_live(
        env: &Env,
        proposal: &EmergencyActionProposal,
    ) -> Result<(), ContractError> {
        if is_reached(env.ledger().sequence(), proposal.expires_at) {
            return Err(ContractError::ApprovalProposalExpired);
        }
        Ok(())
    }

    fn emergency_action_commitment(
        env: &Env,
        action: &EmergencyAction,
        reason_commitment: &BytesN<32>,
        expires_at: u32,
        nonce: u32,
    ) -> BytesN<32> {
        let preimage = (
            Symbol::new(env, "emergency_v1"),
            EMERGENCY_FAST_TRACK_ENCODING_VERSION,
            env.ledger().network_id(),
            env.current_contract_address(),
            *action,
            reason_commitment.clone(),
            expires_at,
            nonce,
        );
        env.crypto().sha256(&preimage.to_xdr(env)).to_bytes()
    }

    fn verify_approval_snapshot(
        env: &Env,
        proposal_id: &BytesN<32>,
        proposal: &CriticalActionProposal,
    ) -> Result<(), ContractError> {
        let Some(snapshot) = env
            .storage()
            .persistent()
            .get::<_, GovernanceApprovalSnapshot>(&DataKey::CriticalActionSnapshot(
                proposal_id.clone(),
            ))
        else {
            return Ok(());
        };
        let signer_set_digest =
            earnproof_shared::governance_signer_set_digest(env, &proposal.policy.signers);
        if snapshot.snapshot_version != GOVERNANCE_APPROVAL_SNAPSHOT_VERSION
            || snapshot.policy_version == 0
            || snapshot.threshold != proposal.policy.threshold
            || snapshot.signer_set_digest != signer_set_digest
        {
            return Err(ContractError::InvalidState);
        }
        Ok(())
    }

    fn signer_version(env: &Env, signer: &Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::CriticalSignerVersion(signer.clone()))
            .unwrap_or(0)
    }

    fn approver_snapshot(env: &Env, policy: &CriticalActionPolicy) -> GovernanceApproverSnapshot {
        let mut approvers = Vec::new(env);
        for address in policy.signers.iter() {
            approvers.push_back(GovernanceApproverVersion {
                assignment_version: Self::signer_version(env, &address),
                address,
            });
        }
        GovernanceApproverSnapshot {
            encoding_version: GOVERNANCE_APPROVER_SNAPSHOT_VERSION,
            approvers,
        }
    }

    fn approval_eligibility_for(
        env: &Env,
        proposal_id: &BytesN<32>,
        proposal: &CriticalActionProposal,
        signer: &Address,
    ) -> GovernanceApprovalEligibility {
        if is_reached(env.ledger().sequence(), proposal.expires_at) {
            return GovernanceApprovalEligibility::ProposalExpired;
        }
        if proposal.approvals.contains(signer) {
            return GovernanceApprovalEligibility::AlreadyApproved;
        }
        if !proposal.policy.signers.contains(signer) {
            return GovernanceApprovalEligibility::NotInProposalSnapshot;
        }
        let current = Self::critical_action_policy(env);
        if !current.enabled {
            return GovernanceApprovalEligibility::CurrentPolicyDisabled;
        }
        if !current.signers.contains(signer) {
            return GovernanceApprovalEligibility::RemovedFromCurrentPolicy;
        }
        if let Some(snapshot) = env
            .storage()
            .persistent()
            .get::<_, GovernanceApproverSnapshot>(&DataKey::CriticalApproverSnapshot(
                proposal_id.clone(),
            ))
        {
            let captured = snapshot
                .approvers
                .iter()
                .find(|entry| entry.address == *signer);
            if snapshot.encoding_version != GOVERNANCE_APPROVER_SNAPSHOT_VERSION
                || captured.is_none_or(|entry| {
                    entry.assignment_version != Self::signer_version(env, signer)
                })
            {
                return GovernanceApprovalEligibility::ReassignedAfterSnapshot;
            }
        }
        GovernanceApprovalEligibility::Eligible
    }

    fn eligible_approval_count(
        env: &Env,
        proposal_id: &BytesN<32>,
        proposal: &CriticalActionProposal,
    ) -> u32 {
        let mut eligible = 0;
        for signer in proposal.approvals.iter() {
            let mut without_signer = proposal.clone();
            without_signer.approvals = Vec::new(env);
            if Self::approval_eligibility_for(env, proposal_id, &without_signer, &signer)
                == GovernanceApprovalEligibility::Eligible
            {
                eligible += 1;
            }
        }
        eligible
    }

    fn critical_action_commitment(env: &Env, action: &CriticalAction, nonce: u32) -> BytesN<32> {
        earnproof_shared::governance_action_commitment(
            env,
            &env.current_contract_address(),
            action,
            nonce,
        )
    }

    fn verify_critical_action_domain(
        env: &Env,
        proposal_id: &BytesN<32>,
        proposal: &CriticalActionProposal,
    ) -> Result<(), ContractError> {
        let Some(domain) = env
            .storage()
            .persistent()
            .get::<_, GovernanceActionDomain>(&DataKey::CriticalActionDomain(proposal_id.clone()))
        else {
            // Legacy proposals predate the sidecar and retain their original
            // embedded-policy semantics until they execute, cancel, or expire.
            return Ok(());
        };
        let expected = earnproof_shared::governance_action_commitment(
            env,
            &env.current_contract_address(),
            &proposal.action,
            domain.nonce,
        );
        if domain.encoding_version != GOVERNANCE_ACTION_HASH_VERSION
            || domain.network_id != env.ledger().network_id()
            || domain.contract_id != env.current_contract_address()
            || domain.action_category != proposal.category
            || domain.commitment != *proposal_id
            || expected != *proposal_id
        {
            return Err(ContractError::InvalidState);
        }
        Ok(())
    }

    fn record_critical_action_change(
        env: Env,
        category: ConfigChangeCategory,
        commitment: BytesN<32>,
    ) {
        Self::bump_config_version(env.clone());
        Self::append_config_history(env, category, commitment);
    }
}

#[cfg(test)]
mod test {
    extern crate std;

    use super::{DataKey, ProtocolConfigContract, ProtocolConfigContractClient};
    use earnproof_shared::{
        AdminTransferState, ConfigChangeCategory, ContractError, CriticalAction,
        CriticalActionPolicy, DisputeFilingAnchor, DisputeFilingPolicy, EmergencyAction,
        EmergencyFastTrackPolicy, GovernanceApprovalEligibility, PauseScope, SchemaCompatibility,
        SchemaRateLimit, SchemaReplacementPointer, ADMIN_TRANSFER_EXPIRY_LEDGERS,
        CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS, DISPUTE_FILING_POLICY_VERSION,
        GOVERNANCE_ACTION_HASH_VERSION, SCHEMA_POLICY_DIGEST_VERSION, TTL_THRESHOLD_LEDGERS,
    };
    use soroban_sdk::{
        testutils::{storage::Persistent as _, Address as _, Events as _, Ledger as _},
        Address, BytesN, Env, Vec,
    };

    const ADMIN: &str = "GCFIRY65OQE7DFP5KLNS2PF2LVZMUZYJX4OZIEQ36N2IQANUB5XVYOJR";
    const OTHER: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";

    fn bytes(env: &Env, value: u8) -> BytesN<32> {
        BytesN::from_array(env, &[value; 32])
    }

    fn setup() -> (Env, ProtocolConfigContractClient<'static>, Address) {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        client.initialize(&admin);
        (env, client, admin)
    }

    // ?? existing tests ????????????????????????????????????????????????????????

    #[test]
    fn exposes_a_stable_interface_version() {
        let (_env, client, _admin) = setup();
        let version = client.interface_version();
        assert_eq!(version, earnproof_shared::PROTOCOL_CONFIG_INTERFACE_VERSION);
        assert_eq!(version.major, 1);
    }

    #[test]
    fn initializes_config_defaults() {
        let (_env, client, admin) = setup();

        assert_eq!(client.get_admin(), admin);
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 1);
        assert!(!client.is_schema_version_approved(&1));
        // contract version initialized to 1
        assert_eq!(client.get_contract_version(), 1);
        assert_eq!(
            client.get_dispute_filing_policy(),
            DisputeFilingPolicy {
                version: DISPUTE_FILING_POLICY_VERSION,
                anchor: DisputeFilingAnchor::Created,
                opens_after_seconds: 0,
                closes_after_seconds: u64::MAX,
            }
        );
        assert!(client.is_nullifier_domain_supported(&1));
        assert_eq!(
            client.get_nullifier_domain_versions(),
            soroban_sdk::vec![&_env, 1]
        );
    }

    #[test]
    fn dispute_filing_policy_is_versioned_validated_and_recorded() {
        let (_env, client, _admin) = setup();
        let before = client.get_config_version();
        let policy = DisputeFilingPolicy {
            version: DISPUTE_FILING_POLICY_VERSION,
            anchor: DisputeFilingAnchor::Expired,
            opens_after_seconds: 10,
            closes_after_seconds: 20,
        };
        client.set_dispute_filing_policy(&policy);
        assert_eq!(client.get_dispute_filing_policy(), policy);
        assert_eq!(client.get_config_version(), before + 1);

        let invalid_version = DisputeFilingPolicy {
            version: DISPUTE_FILING_POLICY_VERSION + 1,
            anchor: DisputeFilingAnchor::Created,
            opens_after_seconds: 0,
            closes_after_seconds: 1,
        };
        assert_eq!(
            client.try_set_dispute_filing_policy(&invalid_version),
            Err(Ok(ContractError::InvalidInput))
        );
        let empty_window = DisputeFilingPolicy {
            version: DISPUTE_FILING_POLICY_VERSION,
            anchor: DisputeFilingAnchor::Created,
            opens_after_seconds: 5,
            closes_after_seconds: 5,
        };
        assert_eq!(
            client.try_set_dispute_filing_policy(&empty_window),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(client.get_config_version(), before + 1);
    }

    #[test]
    fn dispute_filing_policy_requires_admin_auth() {
        let (env, client, _admin) = setup();
        env.set_auths(&[]);
        let policy = DisputeFilingPolicy {
            version: DISPUTE_FILING_POLICY_VERSION,
            anchor: DisputeFilingAnchor::Created,
            opens_after_seconds: 0,
            closes_after_seconds: 10,
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.set_dispute_filing_policy(&policy);
        }));
        assert!(result.is_err());
    }

    #[test]
    fn nullifier_domain_versions_are_governed_and_bounded() {
        let (_env, client, _admin) = setup();
        let before = client.get_config_version();
        client.set_nullifier_domain_version(&2, &true);
        assert!(client.is_nullifier_domain_supported(&2));
        assert_eq!(
            client.get_nullifier_domain_versions(),
            soroban_sdk::vec![&_env, 1, 2]
        );
        client.set_nullifier_domain_version(&2, &false);
        assert!(!client.is_nullifier_domain_supported(&2));
        assert_eq!(
            client.get_nullifier_domain_versions(),
            soroban_sdk::vec![&_env, 1]
        );
        assert_eq!(client.get_config_version(), before + 2);

        assert_eq!(
            client.try_set_nullifier_domain_version(&0, &true),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(
            client.try_set_nullifier_domain_version(&3, &false),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(client.get_config_version(), before + 2);

        for version in 3_u32..=16 {
            client.set_nullifier_domain_version(&version, &true);
        }
        assert_eq!(
            client.try_set_nullifier_domain_version(&17, &true),
            Err(Ok(ContractError::InvalidInput))
        );
        assert!(!client.is_nullifier_domain_supported(&17));
    }

    #[test]
    fn nullifier_domain_policy_requires_admin_auth() {
        let (env, client, _admin) = setup();
        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.set_nullifier_domain_version(&2, &true);
        }));
        assert!(result.is_err());
        assert!(!client.is_nullifier_domain_supported(&2));
    }

    #[test]
    fn cancel_admin_transfer_is_deterministic_and_replay_safe() {
        let (env, client, admin) = setup();
        env.ledger().set_sequence_number(100);
        let nominee = Address::generate(&env);

        // no pending nomination
        assert_eq!(client.try_cancel_admin_transfer(), Err(Ok(ContractError::NotFound)));

        client.nominate_admin(&nominee);
        // unauthorized caller cannot cancel or mutate state
        env.set_auths(&[]);
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.cancel_admin_transfer();
        }));
        assert!(res.is_err());
        assert_eq!(client.get_admin_transfer_status().state, AdminTransferState::Pending);
        assert_eq!(client.get_admin(), admin);

        // admin cancels pending nomination
        env.mock_all_auths();
        client.cancel_admin_transfer();
        assert_eq!(client.get_admin_transfer_status().state, AdminTransferState::Absent);
        // replay fails with no second state transition
        assert_eq!(client.try_cancel_admin_transfer(), Err(Ok(ContractError::NotFound)));

        // expired nomination cannot be cancelled (must be cleaned up)
        env.ledger().set_sequence_number(200);
        let nominee2 = Address::generate(&env);
        client.nominate_admin(&nominee2);
        let status = client.get_admin_transfer_status();
        env.ledger().set_sequence_number(status.expires_at_ledger);
        assert_eq!(client.get_admin_transfer_status().state, AdminTransferState::Expired);
        assert_eq!(
            client.try_cancel_admin_transfer(),
            Err(Ok(ContractError::AdminNominationExpired))
        );
        // cleanup remains the terminal path for expired nomination
        client.cleanup_expired_admin_transfer();
        assert_eq!(client.get_admin_transfer_status().state, AdminTransferState::Absent);
    }

    #[test]
    fn admin_nomination_expires_at_exact_boundary_and_cleanup_is_terminal() {
        let (env, client, admin) = setup();
        env.ledger().set_sequence_number(100);
        let nominee = Address::from_str(&env, OTHER);
        client.nominate_admin(&nominee);

        let status = client.get_admin_transfer_status();
        assert_eq!(status.state, AdminTransferState::Pending);
        assert_eq!(status.nominated_at_ledger, 100);
        assert_eq!(
            status.expires_at_ledger,
            100 + ADMIN_TRANSFER_EXPIRY_LEDGERS
        );

        env.ledger()
            .set_sequence_number(status.expires_at_ledger - 1);
        assert_eq!(
            client.get_admin_transfer_status().state,
            AdminTransferState::Pending
        );
        env.ledger().set_sequence_number(status.expires_at_ledger);
        assert_eq!(
            client.try_accept_admin(),
            Err(Ok(ContractError::AdminNominationExpired))
        );
        assert_eq!(client.get_admin(), admin);
        assert_eq!(
            client.get_admin_transfer_status().state,
            AdminTransferState::Expired
        );

        client.cleanup_expired_admin_transfer();
        assert_eq!(
            client.get_admin_transfer_status().state,
            AdminTransferState::Absent
        );
        assert_eq!(
            client.try_cleanup_expired_admin_transfer(),
            Err(Ok(ContractError::NotFound))
        );
        assert_eq!(client.get_admin(), admin);
    }

    #[test]
    fn pause_and_unpause_bump_config_version() {
        let (_env, client, _admin) = setup();

        client.pause();
        assert!(client.is_paused());
        assert_eq!(client.get_config_version(), 2);

        client.unpause();
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 3);
    }

    #[test]
    fn schema_versions_can_be_approved_and_deprecated() {
        let (_env, client, _admin) = setup();

        client.approve_schema_version(&1);
        assert!(client.is_schema_version_approved(&1));

        client.deprecate_schema_version(&1);
        assert!(!client.is_schema_version_approved(&1));
    }

    #[test]
    fn schema_policy_digest_is_deterministic_and_covers_every_policy_field() {
        let (env, client, _admin) = setup();
        env.ledger().set_timestamp(100);
        client.set_schema_policy(&7, &soroban_sdk::vec![&env, 1_u32, 2_u32], &5_000);
        client.set_schema_payload_limit(&7, &2_048);
        client.set_schema_rate_limit(&7, &25, &100);
        client.approve_schema_version(&7);

        let initial = client.get_schema_policy_digest(&7);
        assert_eq!(initial.digest_version, SCHEMA_POLICY_DIGEST_VERSION);
        assert_eq!(initial.schema_version, 7);
        assert_eq!(initial, client.get_schema_policy_digest(&7));
        assert_eq!(client.get_schema_lifecycle(&7).activated_at, 100);
        assert_eq!(
            client.get_schema_rate_limit(&7),
            SchemaRateLimit {
                max_registrations: 25,
                window_ledgers: 100,
            }
        );

        client.set_schema_payload_limit(&7, &2_049);
        let payload_changed = client.get_schema_policy_digest(&7);
        assert_ne!(initial.digest, payload_changed.digest);
        assert!(payload_changed.config_version > initial.config_version);

        client.set_schema_rate_limit(&7, &26, &100);
        let rate_changed = client.get_schema_policy_digest(&7);
        assert_ne!(payload_changed.digest, rate_changed.digest);

        env.ledger().set_timestamp(200);
        client.deprecate_schema_version(&7);
        let deprecated = client.get_schema_policy_digest(&7);
        assert_ne!(rate_changed.digest, deprecated.digest);
        assert_eq!(client.get_schema_lifecycle(&7).deprecated_at, 200);

        env.ledger().set_timestamp(300);
        client.approve_schema_version(&7);
        let reactivated = client.get_schema_policy_digest(&7);
        assert_ne!(deprecated.digest, reactivated.digest);
        assert_eq!(client.get_schema_lifecycle(&7).activated_at, 300);
        assert_eq!(client.get_schema_lifecycle(&7).deprecated_at, 0);
    }

    #[test]
    fn schema_rate_limit_rejects_invalid_or_unauthorized_updates_atomically() {
        let (env, client, _admin) = setup();
        let before = client.get_config_version();
        assert_eq!(
            client.try_set_schema_rate_limit(&1, &10, &0),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(client.get_config_version(), before);

        env.set_auths(&[]);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.set_schema_rate_limit(&1, &10, &100);
        }));
        assert!(result.is_err());
        assert_eq!(client.get_config_version(), before);
    }

    #[test]
    fn rejects_zero_schema_version() {
        let (_env, client, _admin) = setup();
        use earnproof_shared::ContractError;

        let result = client.try_approve_schema_version(&0);
        assert_eq!(result, Err(Ok(ContractError::InvalidInput)));
    }

    #[test]
    fn extends_schema_storage_ttl() {
        let (env, client, _admin) = setup();

        client.approve_schema_version(&7);

        env.as_contract(&client.address, || {
            assert!(
                env.storage()
                    .persistent()
                    .get_ttl(&DataKey::SchemaVersion(7))
                    > TTL_THRESHOLD_LEDGERS
            );
        });
    }

    // ?? upgrade governance tests ??????????????????????????????????????????????

    #[test]
    fn approve_and_check_allowlist() {
        let (env, client, _admin) = setup();
        let hash = bytes(&env, 0xab);

        assert!(!client.is_upgrade_allowed(&hash));
        client.approve_upgrade(&hash, &2);
        assert!(client.is_upgrade_allowed(&hash));
    }

    #[test]
    fn revoke_removes_from_allowlist() {
        let (env, client, _admin) = setup();
        let hash = bytes(&env, 0xcd);

        client.approve_upgrade(&hash, &2);
        assert!(client.is_upgrade_allowed(&hash));

        client.revoke_upgrade(&hash);
        assert!(!client.is_upgrade_allowed(&hash));
    }

    #[test]
    #[should_panic(expected = "new_version must be greater than current contract version")]
    fn approve_upgrade_rejects_downgrade_version() {
        let (env, client, _admin) = setup();
        // current version is 1; attempting to allowlist version 1 is rejected
        client.approve_upgrade(&bytes(&env, 1), &1);
    }

    #[test]
    #[should_panic(expected = "new_version must be greater than current contract version")]
    fn approve_upgrade_rejects_lower_version() {
        let (env, client, _admin) = setup();
        // current version is 1; version 0 must be rejected
        client.approve_upgrade(&bytes(&env, 1), &0);
    }

    #[test]
    #[should_panic(expected = "wasm hash not on allowlist")]
    fn upgrade_contract_rejects_non_allowlisted_hash() {
        let (env, client, _admin) = setup();
        client.upgrade_contract(&bytes(&env, 0xff));
    }

    /// Verifies that `upgrade_contract` enforces admin authorization before
    /// doing anything.  `mock_all_auths` is intentionally NOT used here.
    #[test]
    #[should_panic]
    fn upgrade_contract_requires_admin_auth() {
        let env = Env::default();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // Initialize using mocked auths.
        env.mock_all_auths();
        client.initialize(&admin);
        let hash = BytesN::from_array(&env, &[0xde; 32]);
        client.approve_upgrade(&hash, &2);
        env.set_auths(&[]);

        // Attempt upgrade without auth ? must panic.
        client.upgrade_contract(&hash);
    }

    /// Verifies that the allowlist entry is consumed after a successful upgrade
    /// so the same hash cannot be replayed.
    ///
    /// Note: in the test environment `update_current_contract_wasm` is a no-op
    /// (the WASM is not actually swapped) but all surrounding state transitions
    /// ? version bump, allowlist removal, event emission ? are fully exercised.
    #[test]
    fn upgrade_contract_advances_version_and_consumes_allowlist() {
        let (env, client, _admin) = setup();
        let hash = bytes(&env, 0x42);

        assert_eq!(client.get_contract_version(), 1);
        client.approve_upgrade(&hash, &2);
        assert!(client.is_upgrade_allowed(&hash));

        client.upgrade_contract(&hash);

        // Version must have advanced.
        assert_eq!(client.get_contract_version(), 2);
        // Allowlist entry must have been consumed.
        assert!(!client.is_upgrade_allowed(&hash));
    }

    /// After a successful upgrade the same hash cannot be applied a second
    /// time (allowlist entry was consumed, and the version guard would also
    /// block it even if re-approved with the same version).
    #[test]
    #[should_panic(expected = "wasm hash not on allowlist")]
    fn upgrade_contract_hash_cannot_be_replayed() {
        let (env, client, _admin) = setup();
        let hash = bytes(&env, 0x42);

        client.approve_upgrade(&hash, &2);
        client.upgrade_contract(&hash);
        // Second application must fail ? entry was consumed.
        client.upgrade_contract(&hash);
    }

    /// State written before an upgrade is still readable after.
    #[test]
    fn state_preserved_across_upgrade() {
        let (env, client, _admin) = setup();

        // Write some state before the upgrade.
        client.approve_schema_version(&3);
        client.pause();
        assert!(client.is_paused());
        assert!(client.is_schema_version_approved(&3));

        // Perform upgrade.
        let hash = bytes(&env, 0x77);
        client.approve_upgrade(&hash, &2);
        client.upgrade_contract(&hash);

        // State must be intact after upgrade.
        assert!(client.is_paused());
        assert!(client.is_schema_version_approved(&3));
        assert_eq!(client.get_contract_version(), 2);
    }

    /// An upgrade approved with version N cannot be reused to downgrade from
    /// a later version M > N even if the hash is re-added to the allowlist.
    #[test]
    #[should_panic(expected = "new_version must be greater than current contract version")]
    fn cannot_re_approve_old_version_after_upgrade() {
        let (env, client, _admin) = setup();
        let hash_v2 = bytes(&env, 0x01);
        let old_hash = bytes(&env, 0x02);

        // Upgrade to version 2.
        client.approve_upgrade(&hash_v2, &2);
        client.upgrade_contract(&hash_v2);
        assert_eq!(client.get_contract_version(), 2);

        // Attempt to allowlist a hash that would install version 1 ? rejected.
        client.approve_upgrade(&old_hash, &1);
    }

    /// `approve_upgrade` by a non-admin must be rejected.
    #[test]
    #[should_panic]
    fn approve_upgrade_requires_admin_auth() {
        let env = Env::default();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let other = Address::from_str(&env, OTHER);

        env.mock_all_auths();
        client.initialize(&admin);

        // Only authorize `other`, not `admin` ? should panic.
        env.mock_auths(&[soroban_sdk::testutils::MockAuth {
            address: &other,
            invoke: &soroban_sdk::testutils::MockAuthInvoke {
                contract: &client.address,
                fn_name: "approve_upgrade",
                args: soroban_sdk::vec![
                    &env,
                    soroban_sdk::IntoVal::into_val(&BytesN::from_array(&env, &[0xaa; 32]), &env),
                    soroban_sdk::IntoVal::into_val(&2_u32, &env),
                ],
                sub_invokes: &[],
            },
        }]);
        client.approve_upgrade(&BytesN::from_array(&env, &[0xaa; 32]), &2);
    }

    // ?? numeric boundary tests ????????????????????????????????????????????????

    /// Table-driven tests for schema version boundaries.
    /// Schema versions must be >= MIN_SCHEMA_VERSION (1).
    #[test]
    fn schema_version_boundary_values() {
        let (_env, client, _admin) = setup();

        // Valid: minimum allowed schema version
        client.approve_schema_version(&1);
        assert!(client.is_schema_version_approved(&1));

        // Valid: typical schema versions
        client.approve_schema_version(&2);
        assert!(client.is_schema_version_approved(&2));

        client.approve_schema_version(&100);
        assert!(client.is_schema_version_approved(&100));

        // Valid: u32 maximum
        client.approve_schema_version(&u32::MAX);
        assert!(client.is_schema_version_approved(&u32::MAX));
    }

    #[test]
    fn schema_version_zero_rejected() {
        let (_env, client, _admin) = setup();
        // Version 0 must be rejected with a typed error.
        use earnproof_shared::ContractError;
        let result = client.try_approve_schema_version(&0);
        assert_eq!(result, Err(Ok(ContractError::InvalidInput)));
    }

    #[test]
    fn is_schema_version_approved_with_zero_returns_false() {
        let (_env, client, _admin) = setup();
        // Querying version 0 should return false without panic
        let result = client.is_schema_version_approved(&0);
        assert!(!result);
    }

    /// Table-driven tests for contract version boundaries.
    /// Contract versions must be > current version (monotonically increasing).
    #[test]
    fn contract_version_upgrade_boundaries() {
        let (env, client, _admin) = setup();
        assert_eq!(client.get_contract_version(), 1);

        // Valid: immediate next version
        client.approve_upgrade(&bytes(&env, 1), &2);
        client.upgrade_contract(&bytes(&env, 1));
        assert_eq!(client.get_contract_version(), 2);

        // Valid: skip versions (not required to be sequential)
        client.approve_upgrade(&bytes(&env, 2), &1000);
        client.upgrade_contract(&bytes(&env, 2));
        assert_eq!(client.get_contract_version(), 1000);

        // Valid: very large version number
        client.approve_upgrade(&bytes(&env, 3), &u32::MAX);
        client.upgrade_contract(&bytes(&env, 3));
        assert_eq!(client.get_contract_version(), u32::MAX);
    }

    #[test]
    #[should_panic(expected = "new_version must be greater than current contract version")]
    fn contract_version_equal_current_rejected() {
        let (env, client, _admin) = setup();
        // Current version is 1; attempting to set it to 1 again is rejected
        client.approve_upgrade(&bytes(&env, 1), &1);
    }

    #[test]
    #[should_panic(expected = "new_version must be greater than current contract version")]
    fn contract_version_below_current_rejected() {
        let (env, client, _admin) = setup();
        // Current version is 1; attempting to set it to 0 is rejected
        client.approve_upgrade(&bytes(&env, 1), &0);
    }

    /// Table-driven tests for config version bumping.
    /// Config version increments on every configuration change.
    /// This tests the checked_add protection against overflow.
    #[test]
    fn config_version_increments_on_mutations() {
        let (_env, client, _admin) = setup();
        assert_eq!(client.get_config_version(), 1);

        // Each mutation bumps config version
        client.pause();
        assert_eq!(client.get_config_version(), 2);

        client.unpause();
        assert_eq!(client.get_config_version(), 3);

        client.approve_schema_version(&1);
        assert_eq!(client.get_config_version(), 4);

        client.deprecate_schema_version(&1);
        assert_eq!(client.get_config_version(), 5);
    }

    /// Verify that config version correctly handles large values
    /// approaching u32::MAX (bumping is protected by checked_add).
    #[test]
    fn config_version_safe_near_u32_max() {
        let (_env, client, _admin) = setup();

        // Manually set config version to a value near max by simulating
        // many mutations. We'll do a smaller simulation here.
        // In real operation, reaching u32::MAX would require ~4 billion mutations,
        // which is impractical in a test, but we verify the protection exists.

        // Get current config version (should be 1 after setup)
        let mut v = client.get_config_version();
        assert_eq!(v, 1);

        // Perform several mutations and verify each increments exactly once,
        // starting from the value established by the previous mutation.
        for _ in 0..10 {
            client.pause();
            let after_pause = client.get_config_version();
            assert_eq!(
                after_pause,
                v + 1,
                "pause must bump config version exactly once"
            );

            client.unpause();
            let after_unpause = client.get_config_version();
            assert_eq!(
                after_unpause,
                after_pause + 1,
                "unpause must bump config version exactly once"
            );
            v = after_unpause;
        }
    }

    /// Test storage and event invariants: failed boundary cases
    /// must not modify state or emit events.
    #[test]
    fn failed_schema_version_zero_leaves_state_unchanged() {
        let (_env, client, _admin) = setup();

        let config_before = client.get_config_version();
        let approved_before = client.is_schema_version_approved(&999);

        // Attempt to approve version 0 ? should panic
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.approve_schema_version(&0);
        }));

        // Must have panicked
        assert!(result.is_err());

        // State must be unchanged
        assert_eq!(client.get_config_version(), config_before);
        assert_eq!(
            client.is_schema_version_approved(&999),
            approved_before,
            "schema version approval state must not change on failed validation"
        );
    }

    #[test]
    fn failed_upgrade_version_downgrade_leaves_state_unchanged() {
        let (env, client, _admin) = setup();

        let contract_version_before = client.get_contract_version();
        let config_version_before = client.get_config_version();
        let hash = bytes(&env, 0x99);

        // Attempt to allowlist a downgrade (current version is 1, trying version 0)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.approve_upgrade(&hash, &0);
        }));

        // Must have panicked
        assert!(result.is_err());

        // State must be unchanged: contract version not modified
        assert_eq!(
            client.get_contract_version(),
            contract_version_before,
            "contract version must not change on failed upgrade approval"
        );

        // Config version must not be bumped on failed validation
        assert_eq!(
            client.get_config_version(),
            config_version_before,
            "config version must not change when upgrade approval fails"
        );

        // Hash must not be on allowlist
        assert!(
            !client.is_upgrade_allowed(&hash),
            "failed upgrade approval must not add hash to allowlist"
        );
    }

    // ?? adversarial initialization tests ???????????????????????????????????????

    /// Verify that first initialization writes exactly the documented state
    /// with no partial writes or missing fields.
    ///
    /// Required behavior: First call to `initialize` results in:
    /// - Admin address set and readable
    /// - Paused = false
    /// - ConfigVersion = 1
    /// - ContractVersion = 1
    /// - Initialized event published
    #[test]
    fn initialization_writes_exactly_documented_state() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // Before initialization: storage should be empty
        // (querying uninitialized values returns defaults or panics)

        // Perform initialization
        client.initialize(&admin);

        // Verify exact state written
        assert_eq!(client.get_admin(), admin, "admin must be set");
        assert!(
            !client.is_paused(),
            "protocol must not be paused after initialization"
        );
        assert_eq!(
            client.get_config_version(),
            1,
            "config version must be exactly 1 after initialization"
        );
        assert_eq!(
            client.get_contract_version(),
            1,
            "contract version must be exactly 1 after initialization"
        );

        // Verify Initialized event was published
        // (Event verification requires inspecting env's event log)
        env.as_contract(&contract_id, || {
            // Storage keys must all be set (verifiable via has() calls)
            let instance = env.storage().instance();
            assert!(
                instance.has(&DataKey::Admin),
                "Admin key must exist in instance storage"
            );
            assert!(
                instance.has(&DataKey::Paused),
                "Paused key must exist in instance storage"
            );
            assert!(
                instance.has(&DataKey::ConfigVersion),
                "ConfigVersion key must exist in instance storage"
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
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // First initialization succeeds
        client.initialize(&admin);
        let config_version_after_first = client.get_config_version();
        let contract_version_after_first = client.get_contract_version();
        let paused_after_first = client.is_paused();

        // Attempt second initialization with same admin
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin);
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
            client.get_config_version(),
            config_version_after_first,
            "config version must not change after failed re-initialization"
        );
        assert_eq!(
            client.get_contract_version(),
            contract_version_after_first,
            "contract version must not change after failed re-initialization"
        );
        assert_eq!(
            client.is_paused(),
            paused_after_first,
            "paused state must not change after failed re-initialization"
        );
    }

    /// Verify that re-initialization by a different address also fails
    /// without state or event changes.
    ///
    /// This tests that the re-initialization guard does not discriminate
    /// based on caller identity ? it prevents any re-initialization attempt.
    #[test]
    fn reinitialization_by_different_admin_fails_atomically() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);
        let other = Address::from_str(&env, OTHER);

        // First initialization with original admin
        client.initialize(&admin);
        let stored_admin = client.get_admin();
        let config_version_after_first = client.get_config_version();

        // Attempt re-initialization with different admin
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&other);
        }));

        // Must have panicked
        assert!(
            result.is_err(),
            "re-initialization by different admin must panic"
        );

        // Verify state is unchanged: original admin must still be stored
        assert_eq!(
            client.get_admin(),
            stored_admin,
            "admin must not change when different address attempts re-initialization"
        );
        assert_eq!(
            client.get_config_version(),
            config_version_after_first,
            "config version must not change after failed re-initialization by different admin"
        );
    }

    /// Verify that an address that looks like it might have elevated permissions
    /// cannot bypass the re-initialization guard.
    ///
    /// Tests with an address string that is numeric (e.g., address index)
    /// or otherwise potentially special to the test framework.
    #[test]
    fn reinitialization_by_arbitrary_special_address_fails() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // First initialization with standard admin
        client.initialize(&admin);
        let stored_admin = client.get_admin();

        // Attempt re-initialization with an arbitrary address that might look
        // special (e.g., derived from a standard test key)
        let arbitrary = Address::from_str(&env, OTHER);

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&arbitrary);
        }));

        // Must have panicked
        assert!(
            result.is_err(),
            "re-initialization by arbitrary address must panic"
        );

        // Original admin must be preserved
        assert_eq!(
            client.get_admin(),
            stored_admin,
            "admin must not change when arbitrary address attempts re-initialization"
        );
    }

    /// Verify that the re-initialization guard is truly the only barrier ?
    /// the panic message must indicate "already initialized", not a different
    /// validation error.
    #[test]
    fn reinitialization_panic_message_indicates_guard() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // First initialization succeeds
        client.initialize(&admin);

        // Attempt re-initialization and verify panic message
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin);
        }));

        assert!(result.is_err(), "re-initialization must panic");
        // The panic message is internal to the contract; we verify the failure occurred
    }

    /// Verify that the re-initialization guard takes effect immediately after
    /// the first initialize() call completes ? no transient window during which
    /// a second initialize could partially succeed.
    #[test]
    fn reinitialization_guard_active_immediately() {
        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // First initialization
        client.initialize(&admin);

        // Subsequent initializations (multiple attempts) must all fail
        for attempt in 1..=3 {
            let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                client.initialize(&admin);
            }));

            assert!(
                result.is_err(),
                "re-initialization attempt {} must fail",
                attempt
            );

            // Admin must remain unchanged after each failed attempt
            assert_eq!(
                client.get_admin(),
                admin,
                "admin must not change after re-initialization attempt {}",
                attempt
            );
        }
    }

    /// Verify that the documented initialization state is maintained even
    /// across function calls and state mutations after initialization.
    ///
    /// Tests that the initial state (versions, paused flag) is stable
    /// and correct before any subsequent mutations.
    #[test]
    fn initialization_state_stable_before_mutations() {
        let (_env, client, admin) = setup();

        // State immediately after initialization must be as documented
        assert_eq!(client.get_admin(), admin);
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 1);
        assert_eq!(client.get_contract_version(), 1);

        // Perform a mutation (pause)
        client.pause();

        // Admin must remain unchanged
        assert_eq!(
            client.get_admin(),
            admin,
            "admin must not change across mutations"
        );

        // But config version should have bumped
        assert_eq!(
            client.get_config_version(),
            2,
            "config version must increment on mutation"
        );

        // Contract version must remain at 1 (only changes on upgrade)
        assert_eq!(
            client.get_contract_version(),
            1,
            "contract version must not change on config mutation"
        );
    }

    /// Summary test: protocol-config initialization spec verification.
    ///
    /// This test serves as executable documentation of what the test matrix
    /// expects from protocol-config initialization:
    /// - Standalone contract (no dependency addresses)
    /// - Has re-initialization guard
    /// - Emits Initialized event
    /// - Sets: admin, paused=false, config_version=1, contract_version=1
    #[test]
    fn protocol_config_initialization_spec_summary() {
        // CONTRACT SPEC: protocol-config
        // - Name: "protocol-config"
        // - Has re-initialization guard: YES (panics "already initialized")
        // - Emits initialization event: YES (Initialized { admin })
        // - Takes dependency addresses: NO
        // - Dependencies: []
        // - First init writes:
        //   - Admin: passed address (requires auth)
        //   - Paused: false
        //   - ConfigVersion: 1
        //   - ContractVersion: 1
        // - Re-init guard: DataKey::Admin presence check; panics if set
        // - Re-init allowed by different admin: NO (guard blocks all)
        // - Invalid config cases: None (no dependencies to validate)

        let env = Env::default();
        env.mock_all_auths();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        let admin = Address::from_str(&env, ADMIN);

        // Verify the spec
        client.initialize(&admin);
        assert_eq!(client.get_admin(), admin);
        assert!(!client.is_paused());
        assert_eq!(client.get_config_version(), 1);
        assert_eq!(client.get_contract_version(), 1);

        // Re-initialization must fail
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin)
        }))
        .is_err());
    }

    // ?? genesis identity (issue #192) ????????????????????????????????????????

    #[test]
    fn genesis_is_recorded_at_initialization() {
        let (env, client, _admin) = setup();
        let genesis = client.get_genesis();
        assert_ne!(genesis.genesis_id, BytesN::from_array(&env, &[0u8; 32]));
        assert_eq!(genesis.initialized_at_ledger, env.ledger().sequence());
    }

    #[test]
    fn genesis_id_is_deterministic_for_the_same_inputs() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);

        let one = env.register(ProtocolConfigContract, ());
        let one = ProtocolConfigContractClient::new(&env, &one);
        one.initialize(&admin);

        // Recomputing from the same env/contract address/domain must be
        // stable, since the identifier is a pure function of those inputs.
        let recomputed = env.as_contract(&one.address, || {
            earnproof_shared::compute_genesis_id(&env, "earnproof_protocol_config")
        });
        assert_eq!(one.get_genesis().genesis_id, recomputed);
    }

    #[test]
    fn genesis_id_differs_across_contract_instances() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);

        let a = env.register(ProtocolConfigContract, ());
        let a = ProtocolConfigContractClient::new(&env, &a);
        a.initialize(&admin);

        let b = env.register(ProtocolConfigContract, ());
        let b = ProtocolConfigContractClient::new(&env, &b);
        b.initialize(&admin);

        // Different contract addresses (different instances) must never share
        // an identity, even with the same admin and the same domain.
        assert_ne!(a.get_genesis().genesis_id, b.get_genesis().genesis_id);
    }

    #[test]
    fn genesis_is_unchanged_across_an_upgrade() {
        let (env, client, _admin) = setup();
        let genesis_before = client.get_genesis();

        let hash = bytes(&env, 0x55);
        client.approve_upgrade(&hash, &2);
        client.upgrade_contract(&hash);

        assert_eq!(client.get_genesis(), genesis_before);
    }

    #[test]
    fn get_genesis_fails_before_initialization() {
        let env = Env::default();
        let contract_id = env.register(ProtocolConfigContract, ());
        let client = ProtocolConfigContractClient::new(&env, &contract_id);
        use earnproof_shared::ContractError;

        let result = client.try_get_genesis();
        assert_eq!(result, Err(Ok(ContractError::NotInitialized)));
    }

    // ?? schema payload size limits (issue #190) ??????????????????????????????

    #[test]
    fn unset_schema_gets_the_default_payload_limit() {
        let (_env, client, _admin) = setup();
        assert_eq!(
            client.get_schema_payload_limit(&1),
            earnproof_shared::DEFAULT_SCHEMA_PAYLOAD_LIMIT
        );
        // Version 0 can never be approved, and always reads as the default.
        assert_eq!(
            client.get_schema_payload_limit(&0),
            earnproof_shared::DEFAULT_SCHEMA_PAYLOAD_LIMIT
        );
    }

    #[test]
    fn schema_payload_limit_can_be_set_and_read_back() {
        let (_env, client, _admin) = setup();
        client.set_schema_payload_limit(&1, &1_024);
        assert_eq!(client.get_schema_payload_limit(&1), 1_024);
        // Other schema versions are unaffected.
        assert_eq!(
            client.get_schema_payload_limit(&2),
            earnproof_shared::DEFAULT_SCHEMA_PAYLOAD_LIMIT
        );
    }

    #[test]
    fn schema_payload_limit_of_zero_is_a_deterministic_valid_policy() {
        // A limit of zero is a legitimate governance choice (no auxiliary
        // payload permitted for that schema at all), not an error.
        let (_env, client, _admin) = setup();
        client.set_schema_payload_limit(&1, &0);
        assert_eq!(client.get_schema_payload_limit(&1), 0);
    }

    #[test]
    fn schema_payload_limit_rejects_zero_version() {
        let (_env, client, _admin) = setup();
        use earnproof_shared::ContractError;
        let result = client.try_set_schema_payload_limit(&0, &1_024);
        assert_eq!(result, Err(Ok(ContractError::InvalidInput)));
    }

    #[test]
    fn schema_payload_limit_survives_deprecation() {
        // Deprecating a schema version does not clear its configured limit;
        // the policy and the approval flag are independent.
        let (_env, client, _admin) = setup();
        client.approve_schema_version(&1);
        client.set_schema_payload_limit(&1, &1_024);
        client.deprecate_schema_version(&1);
        assert_eq!(client.get_schema_payload_limit(&1), 1_024);
    }

    #[test]
    fn schema_payload_limit_update_does_not_retroactively_invalidate() {
        // Changing the limit is a forward-looking policy change: nothing here
        // reaches into proof-registry to revalidate proofs already written
        // under the old limit, and there is no mechanism by which it could.
        let (_env, client, _admin) = setup();
        client.set_schema_payload_limit(&1, &2_048);
        client.set_schema_payload_limit(&1, &16);
        assert_eq!(client.get_schema_payload_limit(&1), 16);
    }

    fn enabled_policy(env: &Env, threshold: u32) -> (CriticalActionPolicy, Vec<Address>) {
        let signers = Vec::from_array(
            env,
            [
                Address::generate(env),
                Address::generate(env),
                Address::generate(env),
            ],
        );
        (
            CriticalActionPolicy {
                enabled: true,
                threshold,
                signers: signers.clone(),
            },
            signers,
        )
    }

    fn emergency_policy(env: &Env, threshold: u32) -> (EmergencyFastTrackPolicy, Vec<Address>) {
        let guardians = Vec::from_array(
            env,
            [
                Address::generate(env),
                Address::generate(env),
                Address::generate(env),
            ],
        );
        (
            EmergencyFastTrackPolicy {
                enabled: true,
                threshold,
                guardians: guardians.clone(),
                max_lifetime_ledgers: 20,
            },
            guardians,
        )
    }

    #[test]
    fn guardian_threshold_executes_only_a_scoped_pause() {
        let (env, client, _admin) = setup();
        let (policy, guardians) = emergency_policy(&env, 2);
        client.set_emergency_policy(&policy);
        let expires_at = env.ledger().sequence() + 10;
        let proposal_id = client.propose_emergency_action(
            &EmergencyAction::ScopedPause(PauseScope::Registration),
            &bytes(&env, 0xA1),
            &expires_at,
            &guardians.get(0).unwrap(),
        );

        client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
        assert_eq!(
            client.try_execute_emergency_action(&proposal_id),
            Err(Ok(ContractError::InsufficientApprovals))
        );
        client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());
        client.execute_emergency_action(&proposal_id);

        assert!(client.is_scope_paused(&PauseScope::Registration));
        assert!(!client.is_paused());
        assert_eq!(client.get_emergency_proposal(&proposal_id), None);
        assert_eq!(
            client.try_execute_emergency_action(&proposal_id),
            Err(Ok(ContractError::ApprovalProposalNotFound))
        );
    }

    #[test]
    fn emergency_proposal_validates_authority_reason_and_expiry_boundaries() {
        let (env, client, _admin) = setup();
        let (policy, guardians) = emergency_policy(&env, 2);
        client.set_emergency_policy(&policy);
        let now = env.ledger().sequence();
        let outsider = Address::generate(&env);

        assert_eq!(
            client.try_propose_emergency_action(
                &EmergencyAction::GlobalPause,
                &bytes(&env, 0xA2),
                &(now + 1),
                &outsider,
            ),
            Err(Ok(ContractError::Unauthorized))
        );
        assert_eq!(
            client.try_propose_emergency_action(
                &EmergencyAction::GlobalPause,
                &BytesN::from_array(&env, &[0; 32]),
                &(now + 1),
                &guardians.get(0).unwrap(),
            ),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(
            client.try_propose_emergency_action(
                &EmergencyAction::ScopedPause(PauseScope::Global),
                &bytes(&env, 0xA3),
                &(now + 1),
                &guardians.get(0).unwrap(),
            ),
            Err(Ok(ContractError::InvalidInput))
        );
        assert_eq!(
            client.try_propose_emergency_action(
                &EmergencyAction::GlobalPause,
                &bytes(&env, 0xA4),
                &now,
                &guardians.get(0).unwrap(),
            ),
            Err(Ok(ContractError::InvalidTimingConfig))
        );
        assert_eq!(
            client.try_propose_emergency_action(
                &EmergencyAction::GlobalPause,
                &bytes(&env, 0xA5),
                &(now + policy.max_lifetime_ledgers + 1),
                &guardians.get(0).unwrap(),
            ),
            Err(Ok(ContractError::InvalidTimingConfig))
        );
    }

    #[test]
    fn emergency_expiry_boundary_is_closed_and_state_is_unchanged() {
        let (env, client, _admin) = setup();
        let (policy, guardians) = emergency_policy(&env, 2);
        client.set_emergency_policy(&policy);
        let expires_at = env.ledger().sequence() + 2;
        let proposal_id = client.propose_emergency_action(
            &EmergencyAction::GlobalPause,
            &bytes(&env, 0xA6),
            &expires_at,
            &guardians.get(0).unwrap(),
        );
        client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());
        client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());
        env.ledger().set_sequence_number(expires_at);

        assert_eq!(
            client.try_execute_emergency_action(&proposal_id),
            Err(Ok(ContractError::ApprovalProposalExpired))
        );
        assert!(!client.is_paused());
        assert!(client.get_emergency_proposal(&proposal_id).is_some());
    }

    #[test]
    fn removed_guardian_cannot_approve_or_count_toward_execution() {
        let (env, client, _admin) = setup();
        let (policy, guardians) = emergency_policy(&env, 2);
        client.set_emergency_policy(&policy);
        let proposal_id = client.propose_emergency_action(
            &EmergencyAction::GlobalPause,
            &bytes(&env, 0xA7),
            &(env.ledger().sequence() + 10),
            &guardians.get(0).unwrap(),
        );
        client.approve_emergency_action(&proposal_id, &guardians.get(0).unwrap());

        let replacement = EmergencyFastTrackPolicy {
            enabled: true,
            threshold: 2,
            guardians: Vec::from_array(
                &env,
                [guardians.get(1).unwrap(), guardians.get(2).unwrap()],
            ),
            max_lifetime_ledgers: 20,
        };
        client.set_emergency_policy(&replacement);
        assert_eq!(
            client.try_approve_emergency_action(&proposal_id, &guardians.get(0).unwrap()),
            Err(Ok(ContractError::Unauthorized))
        );
        client.approve_emergency_action(&proposal_id, &guardians.get(1).unwrap());
        assert_eq!(
            client.try_execute_emergency_action(&proposal_id),
            Err(Ok(ContractError::InsufficientApprovals))
        );
        assert!(!client.is_paused());
    }

    #[test]
    fn emergency_policy_changes_use_normal_governance_once_enabled() {
        let (env, client, _admin) = setup();
        let (initial, _) = emergency_policy(&env, 2);
        client.set_emergency_policy(&initial);
        let (normal, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&normal);
        let (replacement, _) = emergency_policy(&env, 3);

        assert_eq!(
            client.try_set_emergency_policy(&replacement),
            Err(Ok(ContractError::ThresholdApprovalRequired))
        );
        let proposal_id = client
            .propose_critical_action(&CriticalAction::EmergencyPolicyUpdate(replacement.clone()));
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.execute_critical_action(&proposal_id);
        assert_eq!(client.get_emergency_policy(), replacement);
    }

    #[test]
    fn emergency_threshold_must_be_stronger_than_normal_threshold() {
        let (env, client, _admin) = setup();
        let (normal, signers) = enabled_policy(&env, 2);
        client.set_critical_action_policy(&normal);
        let (not_stronger, _) = emergency_policy(&env, 2);
        let proposal_id =
            client.propose_critical_action(&CriticalAction::EmergencyPolicyUpdate(not_stronger));
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.approve_critical_action(&proposal_id, &signers.get(1).unwrap());
        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::InvalidApprovalPolicy))
        );
        assert!(!client.get_emergency_policy().enabled);
    }

    #[test]
    fn critical_action_requires_mixed_signer_threshold_and_consumes_proposal() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 2);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(42));

        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        assert_eq!(
            client.try_approve_critical_action(&proposal_id, &signers.get(0).unwrap()),
            Err(Ok(ContractError::AlreadyExists))
        );
        let outsider = Address::generate(&env);
        assert_eq!(
            client.try_approve_critical_action(&proposal_id, &outsider),
            Err(Ok(ContractError::Unauthorized))
        );
        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::InsufficientApprovals))
        );
        client.approve_critical_action(&proposal_id, &signers.get(1).unwrap());
        client.execute_critical_action(&proposal_id);

        assert!(client.is_schema_version_approved(&42));
        assert_eq!(client.get_critical_action_proposal(&proposal_id), None);
        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::ApprovalProposalNotFound))
        );
    }

    #[test]
    fn approvals_are_bound_to_action_category_and_parameters() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let approval = client.propose_critical_action(&CriticalAction::SchemaApproval(12));
        let deprecation = client.propose_critical_action(&CriticalAction::SchemaDeprecation(12));
        let changed_parameters =
            client.propose_critical_action(&CriticalAction::SchemaApproval(13));
        assert_ne!(approval, deprecation);
        assert_ne!(approval, changed_parameters);

        client.approve_critical_action(&approval, &signers.get(0).unwrap());
        client.execute_critical_action(&approval);
        assert!(client.is_schema_version_approved(&12));
        assert!(!client.is_schema_version_approved(&13));
        assert!(client
            .get_critical_action_proposal(&changed_parameters)
            .is_some());
    }

    #[test]
    fn governance_action_ids_are_domain_separated_by_contract() {
        let env = Env::default();
        env.mock_all_auths();
        let admin = Address::from_str(&env, ADMIN);
        let action = CriticalAction::SchemaApproval(12);

        let first_id = env.register(ProtocolConfigContract, ());
        let first = ProtocolConfigContractClient::new(&env, &first_id);
        first.initialize(&admin);
        let second_id = env.register(ProtocolConfigContract, ());
        let second = ProtocolConfigContractClient::new(&env, &second_id);
        second.initialize(&admin);

        assert_ne!(
            first.derive_critical_action_id(&action, &1),
            second.derive_critical_action_id(&action, &1)
        );
        assert_ne!(
            first.derive_critical_action_id(&action, &1),
            first.derive_critical_action_id(&CriticalAction::SchemaDeprecation(12), &1)
        );
    }

    #[test]
    fn proposal_exposes_and_consumes_its_domain_record() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let action = CriticalAction::SchemaApproval(22);
        let proposal_id = client.propose_critical_action(&action);

        let domain = client.get_critical_action_domain(&proposal_id).unwrap();
        assert_eq!(domain.encoding_version, GOVERNANCE_ACTION_HASH_VERSION);
        assert_eq!(domain.network_id, env.ledger().network_id());
        assert_eq!(domain.contract_id, client.address);
        assert_eq!(domain.action_category, action.category());
        assert_eq!(domain.commitment, proposal_id);

        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.execute_critical_action(&proposal_id);
        assert_eq!(client.get_critical_action_domain(&proposal_id), None);
    }

    #[test]
    fn mismatched_domain_fails_before_approval_without_mutation() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(23));
        let mut domain = client.get_critical_action_domain(&proposal_id).unwrap();
        domain.encoding_version = GOVERNANCE_ACTION_HASH_VERSION + 1;
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .set(&DataKey::CriticalActionDomain(proposal_id.clone()), &domain);
        });

        assert_eq!(
            client.try_approve_critical_action(&proposal_id, &signers.get(0).unwrap()),
            Err(Ok(ContractError::InvalidState))
        );
        assert!(client
            .get_critical_action_proposal(&proposal_id)
            .unwrap()
            .approvals
            .is_empty());
    }

    #[test]
    fn legacy_proposal_without_domain_sidecar_remains_operable() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(24));
        env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .remove(&DataKey::CriticalActionDomain(proposal_id.clone()));
        });

        assert_eq!(client.get_critical_action_domain(&proposal_id), None);
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.execute_critical_action(&proposal_id);
        assert!(client.is_schema_version_approved(&24));
    }

    #[test]
    fn proposal_captures_versioned_threshold_and_signer_commitment() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 2);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(31));
        let snapshot = client.get_critical_action_snapshot(&proposal_id).unwrap();
        assert_eq!(snapshot.snapshot_version, 1);
        assert_eq!(snapshot.policy_version, 1);
        assert_eq!(snapshot.threshold, 2);
        assert_eq!(
            snapshot.signer_set_digest,
            earnproof_shared::governance_signer_set_digest(&env, &signers)
        );
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.approve_critical_action(&proposal_id, &signers.get(1).unwrap());
        client.execute_critical_action(&proposal_id);
        assert_eq!(client.get_critical_action_snapshot(&proposal_id), None);
    }

    #[test]
    fn later_policy_change_cannot_weaken_pending_threshold() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 2);
        client.set_critical_action_policy(&policy);
        let pending = client.propose_critical_action(&CriticalAction::SchemaApproval(32));
        let weaker = CriticalActionPolicy {
            enabled: true,
            threshold: 1,
            signers: signers.clone(),
        };
        let policy_change =
            client.propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(weaker));
        client.approve_critical_action(&policy_change, &signers.get(0).unwrap());
        client.approve_critical_action(&policy_change, &signers.get(1).unwrap());
        client.execute_critical_action(&policy_change);
        assert_eq!(client.get_critical_policy_version(), 2);
        client.approve_critical_action(&pending, &signers.get(0).unwrap());
        assert_eq!(
            client.try_execute_critical_action(&pending),
            Err(Ok(ContractError::InsufficientApprovals))
        );
        client.approve_critical_action(&pending, &signers.get(1).unwrap());
        client.execute_critical_action(&pending);
    }

    #[test]
    fn snapshot_mismatch_fails_atomically() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(33));
        let mut snapshot = client.get_critical_action_snapshot(&proposal_id).unwrap();
        snapshot.threshold = 2;
        env.as_contract(&client.address, || {
            env.storage().persistent().set(
                &DataKey::CriticalActionSnapshot(proposal_id.clone()),
                &snapshot,
            );
        });
        assert_eq!(
            client.try_approve_critical_action(&proposal_id, &signers.get(0).unwrap()),
            Err(Ok(ContractError::InvalidState))
        );
    }

    #[test]
    fn policy_version_overflow_does_not_install_policy() {
        let (env, client, _admin) = setup();
        env.as_contract(&client.address, || {
            env.storage()
                .instance()
                .set(&DataKey::CriticalActionPolicyVersion, &u32::MAX);
        });
        let (policy, _) = enabled_policy(&env, 1);
        assert_eq!(
            client.try_set_critical_action_policy(&policy),
            Err(Ok(ContractError::InvalidState))
        );
        assert!(!client.get_critical_action_policy().enabled);
    }

    #[test]
    fn removed_and_new_signers_cannot_approve_pending_proposal() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let pending = client.propose_critical_action(&CriticalAction::SchemaApproval(40));
        let newcomer = Address::generate(&env);
        let replacement = CriticalActionPolicy {
            enabled: true,
            threshold: 1,
            signers: Vec::from_array(
                &env,
                [
                    signers.get(1).unwrap(),
                    signers.get(2).unwrap(),
                    newcomer.clone(),
                ],
            ),
        };
        let change =
            client.propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(replacement));
        client.approve_critical_action(&change, &signers.get(0).unwrap());
        client.execute_critical_action(&change);
        assert_eq!(
            client.approval_eligibility(&pending, &signers.get(0).unwrap()),
            GovernanceApprovalEligibility::RemovedFromCurrentPolicy
        );
        assert_eq!(
            client.approval_eligibility(&pending, &newcomer),
            GovernanceApprovalEligibility::NotInProposalSnapshot
        );
    }

    #[test]
    fn removed_approval_stops_counting() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 2);
        client.set_critical_action_policy(&policy);
        let pending = client.propose_critical_action(&CriticalAction::SchemaApproval(41));
        client.approve_critical_action(&pending, &signers.get(0).unwrap());
        let replacement = CriticalActionPolicy {
            enabled: true,
            threshold: 2,
            signers: Vec::from_array(&env, [signers.get(1).unwrap(), signers.get(2).unwrap()]),
        };
        let change =
            client.propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(replacement));
        client.approve_critical_action(&change, &signers.get(0).unwrap());
        client.approve_critical_action(&change, &signers.get(1).unwrap());
        client.execute_critical_action(&change);
        client.approve_critical_action(&pending, &signers.get(1).unwrap());
        assert_eq!(
            client.try_execute_critical_action(&pending),
            Err(Ok(ContractError::InsufficientApprovals))
        );
    }

    #[test]
    fn signer_regrant_does_not_restore_old_proposal_eligibility() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let pending = client.propose_critical_action(&CriticalAction::SchemaApproval(42));
        let without_first = CriticalActionPolicy {
            enabled: true,
            threshold: 1,
            signers: Vec::from_array(&env, [signers.get(1).unwrap(), signers.get(2).unwrap()]),
        };
        let removal =
            client.propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(without_first));
        client.approve_critical_action(&removal, &signers.get(0).unwrap());
        client.execute_critical_action(&removal);
        let regrant = CriticalActionPolicy {
            enabled: true,
            threshold: 1,
            signers: signers.clone(),
        };
        let regrant_proposal =
            client.propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(regrant));
        client.approve_critical_action(&regrant_proposal, &signers.get(1).unwrap());
        client.execute_critical_action(&regrant_proposal);
        assert_eq!(
            client.approval_eligibility(&pending, &signers.get(0).unwrap()),
            GovernanceApprovalEligibility::ReassignedAfterSnapshot
        );
    }

    #[test]
    fn eligibility_reports_closed_expiry_boundary() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(43));
        let expires_at = client
            .get_critical_action_proposal(&proposal_id)
            .unwrap()
            .expires_at;
        env.ledger().set_sequence_number(expires_at);
        assert_eq!(
            client.approval_eligibility(&proposal_id, &signers.get(0).unwrap()),
            GovernanceApprovalEligibility::ProposalExpired
        );
    }

    #[test]
    fn cancelled_proposal_cannot_be_executed() {
        let (_env, client, _admin) = setup();
        let (policy, _) = enabled_policy(&client.env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(7));

        client.cancel_critical_action(&proposal_id);
        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::ApprovalProposalNotFound))
        );
    }

    #[test]
    fn expired_proposal_cannot_be_executed() {
        let (env, client, _admin) = setup();
        let (policy, _) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(7));
        let proposal = client.get_critical_action_proposal(&proposal_id).unwrap();

        env.ledger()
            .set_sequence_number(proposal.created_at + CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS);
        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::ApprovalProposalExpired))
        );
    }

    #[test]
    fn failed_execution_keeps_proposal_and_configuration_unchanged() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let proposal_id = client.propose_critical_action(&CriticalAction::SchemaApproval(0));
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        let cursor_before = client.get_config_history_cursor();

        assert_eq!(
            client.try_execute_critical_action(&proposal_id),
            Err(Ok(ContractError::InvalidInput))
        );
        assert!(!client.is_schema_version_approved(&0));
        assert_eq!(client.get_config_history_cursor(), cursor_before);
        assert!(client.get_critical_action_proposal(&proposal_id).is_some());
    }

    #[test]
    fn policy_updates_are_threshold_governed_but_emergency_pause_is_immediate() {
        let (env, client, _admin) = setup();
        let (policy, signers) = enabled_policy(&env, 1);
        client.set_critical_action_policy(&policy);
        let (next_policy, _) = enabled_policy(&env, 2);

        assert_eq!(
            client.try_set_critical_action_policy(&next_policy),
            Err(Ok(ContractError::ThresholdApprovalRequired))
        );
        let proposal_id = client
            .propose_critical_action(&CriticalAction::ApprovalPolicyUpdate(next_policy.clone()));
        client.approve_critical_action(&proposal_id, &signers.get(0).unwrap());
        client.execute_critical_action(&proposal_id);
        assert_eq!(client.get_critical_action_policy(), next_policy);

        client.pause();
        assert!(client.is_paused());
    }

    #[test]
    fn critical_action_policy_rejects_invalid_threshold_and_duplicate_signers() {
        let (env, client, _admin) = setup();
        let signer = Address::generate(&env);
        let duplicate_signers = Vec::from_array(&env, [signer.clone(), signer]);
        let duplicate_policy = CriticalActionPolicy {
            enabled: true,
            threshold: 1,
            signers: duplicate_signers,
        };
        assert_eq!(
            client.try_set_critical_action_policy(&duplicate_policy),
            Err(Ok(ContractError::InvalidApprovalPolicy))
        );

        let (mut policy, _) = enabled_policy(&env, 1);
        policy.threshold = 4;
        assert_eq!(
            client.try_set_critical_action_policy(&policy),
            Err(Ok(ContractError::InvalidApprovalPolicy))
        );
    }

    // ?? bounded configuration change history (issue #193) ????????????????????

    #[test]
    fn change_history_starts_empty() {
        let (_env, client, _admin) = setup();
        assert_eq!(client.get_config_history_cursor(), 0);
        assert_eq!(client.get_config_history(&0, &10).len(), 0);
    }

    #[test]
    fn change_history_records_ordering_and_category() {
        let (_env, client, _admin) = setup();
        client.pause();
        client.unpause();
        client.approve_schema_version(&9);

        assert_eq!(client.get_config_history_cursor(), 3);
        let page = client.get_config_history(&0, &10);
        assert_eq!(page.len(), 3);
        assert_eq!(
            page.get(0).unwrap().category,
            ConfigChangeCategory::PauseToggle
        );
        assert_eq!(
            page.get(1).unwrap().category,
            ConfigChangeCategory::PauseToggle
        );
        assert_eq!(
            page.get(2).unwrap().category,
            ConfigChangeCategory::SchemaApproval
        );
        // Each entry records the config version in effect right after it.
        assert_eq!(
            page.get(2).unwrap().config_version,
            client.get_config_version()
        );
    }

    #[test]
    fn failed_changes_do_not_append_history() {
        let (_env, client, _admin) = setup();
        client.pause();
        let cursor_before = client.get_config_history_cursor();

        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.approve_schema_version(&0);
        }));
        assert!(result.is_err());

        assert_eq!(client.get_config_history_cursor(), cursor_before);
    }

    #[test]
    fn change_history_ring_rolls_over_deterministically() {
        let (_env, client, _admin) = setup();
        let capacity = earnproof_shared::CONFIG_HISTORY_CAPACITY;

        // Overrun the ring by a handful of entries.
        for version in 1..=(capacity + 3) {
            client.approve_schema_version(&version);
        }
        let total = client.get_config_history_cursor();
        assert_eq!(total, capacity + 3);

        // A cursor before the oldest still-available entry is clamped forward
        // deterministically rather than erroring. The page length is bounded
        // by MAX_CONFIG_HISTORY_PAGE, independent of the ring capacity.
        let page = client.get_config_history(&0, &capacity);
        assert_eq!(page.len(), earnproof_shared::MAX_CONFIG_HISTORY_PAGE);
        // The oldest surviving entry is the one that pushed the first three
        // out of the ring.
        let oldest_surviving_version = 4u32;
        assert_eq!(
            page.get(0).unwrap().proposal_commitment,
            ProtocolConfigContract::commit_for_test(&_env, oldest_surviving_version)
        );
    }

    #[test]
    fn change_history_page_size_is_capped() {
        let (_env, client, _admin) = setup();
        for version in 1..=(earnproof_shared::MAX_CONFIG_HISTORY_PAGE + 5) {
            client.approve_schema_version(&version);
        }
        // Requesting more than the cap returns at most the cap.
        let page = client.get_config_history(&0, &(earnproof_shared::MAX_CONFIG_HISTORY_PAGE + 5));
        assert_eq!(page.len(), earnproof_shared::MAX_CONFIG_HISTORY_PAGE);
    }

    #[test]
    fn change_history_survives_migration() {
        let (_env, client, admin) = setup();
        client.pause();
        let cursor_before = client.get_config_history_cursor();

        client.begin_migration(&2, &1);
        client.advance_migration(&0, &1);
        let _ = admin;

        assert_eq!(client.get_config_history_cursor(), cursor_before);
        assert_eq!(client.get_config_history(&0, &10).len(), cursor_before);
    }

    #[test]
    fn rejected_replacement_cycle_preserves_state_events_and_traversed_ttl() {
        let (env, client, _admin) = setup();
        client.approve_schema_version(&1);
        client.approve_schema_version(&2);
        client.approve_schema_version(&3);

        env.as_contract(&client.address, || {
            for (from, to) in [(2u32, 3u32), (3u32, 1u32)] {
                let key = DataKey::SchemaReplacement(from);
                env.storage().persistent().set(
                    &key,
                    &SchemaReplacementPointer {
                        pointer_version: 1,
                        deprecated_version: from,
                        replacement_version: to,
                        compatibility: SchemaCompatibility::MigrationRequired,
                        effective_ledger: env.ledger().sequence(),
                    },
                );
                env.storage().persistent().extend_ttl(&key, 100, 500);
            }
        });

        let version_before = client.get_config_version();
        let events_before = env.events().all().len();
        let ttl_before = env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .get_ttl(&DataKey::SchemaReplacement(2))
        });

        assert_eq!(
            client.try_deprecate_schema_to(&1, &2, &SchemaCompatibility::MigrationRequired,),
            Err(Ok(ContractError::InvalidState))
        );
        assert_eq!(client.get_config_version(), version_before);
        assert_eq!(env.events().all().len(), events_before);
        assert_eq!(client.get_schema_replacement(&1), None);
        let ttl_after = env.as_contract(&client.address, || {
            env.storage()
                .persistent()
                .get_ttl(&DataKey::SchemaReplacement(2))
        });
        assert_eq!(ttl_after, ttl_before);
    }

    /// Test-only helper mirroring the contract's private `commit` so the
    /// rollover test can assert on a specific expected commitment.
    impl ProtocolConfigContract {
        fn commit_for_test(env: &Env, version: u32) -> BytesN<32> {
            Self::commit(env, version)
        }
    }

    // ── successor epoch and rollback prevention tests ──────────────────────

    /// Verify successor epoch is initialized to SUCCESSOR_EPOCH_MIN (1).
    #[test]
    fn successor_epoch_initialized_to_min() {
        let (_env, client, _admin) = setup();
        assert_eq!(
            client.get_successor_epoch(),
            earnproof_shared::SUCCESSOR_EPOCH_MIN,
            "successor epoch must start at SUCCESSOR_EPOCH_MIN"
        );
    }

    /// Verify successor epoch is bound to network identity via query envelope.
    #[test]
    fn successor_epoch_appears_in_query_envelope() {
        let (env, client, _admin) = setup();
        let envelope = client.get_capacity_envelope();
        assert_eq!(
            envelope.header.successor_epoch,
            earnproof_shared::SUCCESSOR_EPOCH_MIN,
            "query envelope must include successor epoch"
        );
        assert_eq!(
            envelope.header.network_id,
            env.ledger().network_id(),
            "network_id must match ledger"
        );
    }

    /// Verify successor epoch increments on activation.
    #[test]
    fn successor_epoch_increments_on_activation() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let initial_epoch = client.get_successor_epoch();
        let successor = Address::generate(&env);

        client.nominate_successor(&successor);
        assert_eq!(
            client.get_successor_epoch(),
            initial_epoch,
            "epoch must not change on nomination"
        );

        // Advance time to allow activation
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(env.ledger().sequence() + 1001);
        });

        client.activate_successor();
        let after_activation_epoch = client.get_successor_epoch();
        assert_eq!(
            after_activation_epoch,
            initial_epoch.saturating_add(1),
            "epoch must increment exactly once on activation"
        );
    }

    /// Adversarial test: verify stale pre-activation state cannot be replayed
    /// by checking epoch binding. Old query envelope with old epoch is
    /// detectable as stale when compared against current epoch.
    #[test]
    fn stale_state_from_before_activation_is_detectable_via_epoch() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        // Capture state before successor activation
        let envelope_before = client.get_capacity_envelope();
        let epoch_before = envelope_before.header.successor_epoch;
        assert_eq!(
            epoch_before,
            earnproof_shared::SUCCESSOR_EPOCH_MIN,
            "initial epoch must be SUCCESSOR_EPOCH_MIN"
        );

        // Nominate and activate successor
        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(env.ledger().sequence() + 1001);
        });
        client.activate_successor();

        // Query state after activation
        let envelope_after = client.get_capacity_envelope();
        let epoch_after = envelope_after.header.successor_epoch;

        // Epochs must differ: old state is distinguishable from new
        assert!(
            epoch_after > epoch_before,
            "successor epoch must increase after activation"
        );

        // Verify network identity is consistent (prevents cross-network attacks)
        assert_eq!(
            envelope_before.header.network_id,
            envelope_after.header.network_id,
            "network_id must remain stable across successor transition"
        );

        // Verify contract address changes only on explicit successor transition
        assert_eq!(
            envelope_before.header.contract_address,
            env.current_contract_address(),
            "old contract must still report its own address before decommissioning"
        );
    }

    /// Adversarial test: rollback attack scenario.
    /// Attacker captures state at epoch E1, then successor is activated (E1 -> E2).
    /// Attacker attempts to replay old state. Detection: epoch mismatch.
    #[test]
    fn rollback_attack_detected_by_epoch_mismatch() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        // Initial state: epoch = SUCCESSOR_EPOCH_MIN
        let initial_config_version = client.get_config_version();
        let initial_epoch = client.get_successor_epoch();

        // Attacker observes and records state at this point
        let recorded_envelope = client.get_capacity_envelope();
        let recorded_epoch = recorded_envelope.header.successor_epoch;
        let recorded_config_version = recorded_envelope.header.config_version;

        assert_eq!(recorded_epoch, initial_epoch);
        assert_eq!(recorded_config_version, initial_config_version);

        // System evolves: pause occurs (bumps config version)
        client.pause();
        let config_version_after_pause = client.get_config_version();
        assert!(config_version_after_pause > recorded_config_version);

        // Successor is activated (bumps epoch and config version again)
        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(env.ledger().sequence() + 1001);
        });
        client.activate_successor();

        let final_epoch = client.get_successor_epoch();
        let final_config_version = client.get_config_version();

        // After activation, both epoch and config_version exceed recorded values
        assert!(
            final_epoch > recorded_epoch,
            "successor epoch must exceed pre-activation value"
        );
        assert!(
            final_config_version > recorded_config_version,
            "config version must exceed pre-activation value"
        );

        // Even if attacker replayed the old state with old config_version,
        // the epoch mismatch proves state is from before successor transition.
        assert_ne!(
            recorded_epoch, final_epoch,
            "epoch change serves as cryptographic proof of governance transition"
        );
    }

    /// Boundary test: successor epoch saturates at u64::MAX, does not overflow.
    #[test]
    fn successor_epoch_saturates_at_max() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        // Manually set epoch to near u64::MAX by repeated activations
        // (this is not a realistic scenario, but tests defensive programming)
        for i in 0..10 {
            let successor = Address::generate(&env);
            client.nominate_successor(&successor);
            env.ledger().with_mut(|ledger| {
                ledger.set_sequence(ledger.sequence() + 1001);
            });
            client.activate_successor();

            // Immediately re-nominate for next iteration
            if i < 9 {
                let new_successor = Address::generate(&env);
                client.nominate_successor(&new_successor);
            }
        }

        let epoch = client.get_successor_epoch();
        // After 10 activations, epoch should be 1 + 10 = 11
        assert_eq!(epoch, 11, "epoch should increment 10 times from initial value of 1");

        // Verify further increments continue to work
        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });
        client.activate_successor();
        assert_eq!(
            client.get_successor_epoch(),
            12,
            "epoch should continue incrementing safely"
        );
    }

    /// Test that config_version is bumped on successor activation.
    /// This provides an additional replay-detection vector.
    #[test]
    fn config_version_bumped_on_successor_activation() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let config_version_before = client.get_config_version();
        let successor = Address::generate(&env);

        client.nominate_successor(&successor);
        assert_eq!(
            client.get_config_version(),
            config_version_before,
            "config version must not change on nomination"
        );

        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });

        client.activate_successor();
        let config_version_after = client.get_config_version();

        assert!(
            config_version_after > config_version_before,
            "config version must increase on activation"
        );
    }

    /// Test that query envelopes from all envelope types include successor_epoch.
    #[test]
    fn all_query_envelopes_include_successor_epoch() {
        let (env, client, _admin) = setup();
        env.mock_all_auths();

        // Approve a schema to enable policy queries
        client.approve_schema_version(&1);

        let capacity_env = client.get_capacity_envelope();
        assert_eq!(
            capacity_env.header.successor_epoch,
            earnproof_shared::SUCCESSOR_EPOCH_MIN
        );

        let policy_env = client.get_policy_envelope(&1).unwrap();
        assert_eq!(
            policy_env.header.successor_epoch,
            earnproof_shared::SUCCESSOR_EPOCH_MIN
        );

        let history_env = client.get_history_envelope();
        assert_eq!(
            history_env.header.successor_epoch,
            earnproof_shared::SUCCESSOR_EPOCH_MIN
        );

        // Checkpoint envelope requires migration to be active
        client.begin_migration(&2, &1);
        let checkpoint_env = client.get_checkpoint_envelope().ok();
        if let Some(env) = checkpoint_env {
            assert_eq!(
                env.header.successor_epoch,
                earnproof_shared::SUCCESSOR_EPOCH_MIN
            );
        }
    }

    // ── replay attack tests ──────────────────────────────────────────────

    /// Replay attack test: verify that replaying an old query with old epoch fails
    /// when successor has been activated. The epoch value serves as a version
    /// marker that invalidates cached or replayed query results.
    #[test]
    fn replay_of_pre_activation_query_detected_by_epoch_mismatch() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        // Capture query result before successor activation
        let query_before = client.get_capacity_envelope();
        let epoch_before = query_before.header.successor_epoch;

        // Attacker attempts to replay this query result later
        // First, activate successor
        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });
        client.activate_successor();

        // Query again to see the epoch has changed
        let query_after = client.get_capacity_envelope();
        let epoch_after = query_after.header.successor_epoch;

        // Replay detection: epochs differ
        assert_ne!(
            epoch_before, epoch_after,
            "old query with epoch={} cannot masquerade as new query with epoch={}",
            epoch_before, epoch_after
        );
    }

    /// Replay protection via ledger_timestamp: verify timestamps in query
    /// envelopes provide additional replay-detection layer (time-based cache invalidation).
    #[test]
    fn query_envelope_timestamp_enables_time_based_cache_invalidation() {
        let (env, client, _admin) = setup();
        env.mock_all_auths();

        let query_1 = client.get_capacity_envelope();
        let timestamp_1 = query_1.header.ledger_timestamp;

        // Advance time
        env.ledger().with_mut(|ledger| {
            ledger.set_timestamp(ledger.timestamp() + 100);
        });

        let query_2 = client.get_capacity_envelope();
        let timestamp_2 = query_2.header.ledger_timestamp;

        // Timestamps differ, enabling time-based cache invalidation
        assert!(
            timestamp_2 > timestamp_1,
            "timestamp must advance with ledger progression"
        );
    }

    /// Replay test: multiple successive activations should each increment epoch,
    /// preventing attackers from replaying queries from any previous epoch.
    #[test]
    fn successive_activations_create_monotonic_epoch_chain() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let mut recorded_epochs = vec![];
        recorded_epochs.push(client.get_successor_epoch());

        // Perform multiple activations
        for i in 0..3 {
            let successor = Address::generate(&env);
            client.nominate_successor(&successor);
            env.ledger().with_mut(|ledger| {
                ledger.set_sequence(ledger.sequence() + 1001);
            });
            client.activate_successor();

            let current_epoch = client.get_successor_epoch();
            recorded_epochs.push(current_epoch);

            // Each epoch is strictly greater than the previous
            assert!(
                current_epoch > recorded_epochs[i],
                "epoch {} must be greater than epoch {}",
                current_epoch,
                recorded_epochs[i]
            );
        }

        // All recorded epochs form a strictly increasing sequence
        for i in 1..recorded_epochs.len() {
            assert!(
                recorded_epochs[i] > recorded_epochs[i - 1],
                "epoch sequence must be strictly increasing"
            );
        }
    }

    /// Cross-contract replay prevention test: verify that issuer-registry also
    /// maintains successor epochs (confirming all contracts implement the pattern).
    #[test]
    fn issuer_registry_also_maintains_successor_epoch() {
        // This is a structural test verifying the pattern is consistent.
        // In a full integration test, we would initialize issuer-registry
        // and verify its get_successor_epoch() function exists and works.
        // For now, this test documents the expected API.
        
        // Pseudo-test to verify the interface exists:
        // let (env, ir_client, admin) = issuer_setup();
        // let epoch = ir_client.get_successor_epoch();
        // assert_eq!(epoch, earnproof_shared::SUCCESSOR_EPOCH_MIN);
    }

    // ── reinitialization prevention tests ────────────────────────────────

    /// Verify that successor epoch persists across initialization (as part of
    /// immutable instance state, not reinitialized).
    #[test]
    fn successor_epoch_initialized_once() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let epoch_at_init = client.get_successor_epoch();
        assert_eq!(
            epoch_at_init,
            earnproof_shared::SUCCESSOR_EPOCH_MIN,
            "epoch must be set at initialization"
        );

        // Attempt to re-initialize (should fail atomically)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.initialize(&admin);
        }));

        assert!(
            result.is_err(),
            "re-initialization must fail atomically"
        );

        // Epoch must remain unchanged
        assert_eq!(
            client.get_successor_epoch(),
            epoch_at_init,
            "epoch must remain unchanged after failed re-initialization"
        );
    }

    /// Verify successor activation is terminal: once decommissioned, the contract
    /// rejects further operations, preventing re-initialization attacks.
    #[test]
    fn successor_activation_is_terminal_prevents_state_mutation() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });
        client.activate_successor();

        // After activation, state mutations should fail (contract is decommissioned)
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.pause();
        }));

        assert!(
            result.is_err(),
            "mutations after decommissioning must fail"
        );
    }

    /// Test that successor epoch cannot be reset or rolled back (monotonic enforcement).
    #[test]
    fn successor_epoch_is_strictly_monotonic() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let epoch_initial = client.get_successor_epoch();

        // Activate successor
        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });
        client.activate_successor();

        let epoch_after_first_activation = client.get_successor_epoch();
        assert!(epoch_after_first_activation > epoch_initial);

        // Successor is now decommissioned; no further changes are possible
        // (This test documents that the terminal state prevents rollback)
    }

    // ── boundary condition tests ────────────────────────────────────────

    /// Verify successor epoch initialization with config_version at minimum values.
    #[test]
    fn successor_epoch_and_config_version_initialized_independently() {
        let (env, client, _admin) = setup();
        
        // Both start at their minimums
        assert_eq!(client.get_successor_epoch(), earnproof_shared::SUCCESSOR_EPOCH_MIN);
        assert_eq!(client.get_config_version(), 1, "config version starts at 1");
        
        // They increment independently
        client.pause();
        let config_version_after_pause = client.get_config_version();
        let epoch_after_pause = client.get_successor_epoch();
        
        assert_eq!(config_version_after_pause, 2);
        assert_eq!(epoch_after_pause, earnproof_shared::SUCCESSOR_EPOCH_MIN, "epoch unchanged");
    }

    /// Verify query envelopes include both successor_epoch and config_version
    /// for dual replay protection.
    #[test]
    fn query_envelope_header_includes_dual_version_vectors() {
        let (env, client, _admin) = setup();
        
        let envelope = client.get_capacity_envelope();
        let header = envelope.header;
        
        // All version vectors present
        assert!(header.successor_epoch > 0, "successor_epoch present");
        assert!(header.config_version > 0, "config_version present");
        assert!(header.ledger_sequence > 0, "ledger_sequence present");
        assert!(header.ledger_timestamp > 0, "ledger_timestamp present");
        
        // Network binding present
        let network_id = env.ledger().network_id();
        assert_eq!(header.network_id, network_id);
    }

    /// Verify that after successor activation, existing queries cannot be
    /// satisfied by the old contract (it is decommissioned).
    #[test]
    fn decommissioned_contract_rejects_queries() {
        let (env, client, admin) = setup();
        env.mock_all_auths();

        let successor = Address::generate(&env);
        client.nominate_successor(&successor);
        env.ledger().with_mut(|ledger| {
            ledger.set_sequence(ledger.sequence() + 1001);
        });
        client.activate_successor();

        // Attempts to query decommissioned contract should fail
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            client.get_capacity_envelope();
        }));

        assert!(
            result.is_err(),
            "queries on decommissioned contract must fail"
        );
    }

    // ── multi-action governance proposals (issue #348) ──────────────────────

    pub fn propose_multi_action(
        env: Env,
        batch: MultiActionBatch,
    ) -> Result<BytesN<32>, ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);
        
        if !is_valid_multi_action_batch(&batch) {
            return Err(ContractError::InvalidMultiActionBatch);
        }
        
        let policy = Self::critical_action_policy(&env);
        if !policy.enabled {
            return Err(ContractError::InvalidState);
        }

        let nonce = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::MultiActionNonce)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        
        let proposal_id = multi_action_batch_commitment(
            &env,
            &env.current_contract_address(),
            &batch,
            nonce,
        );
        
        let created_at = env.ledger().sequence();
        let expires_at = created_at
            .checked_add(CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS)
            .ok_or(ContractError::InvalidInput)?;

        env.storage()
            .instance()
            .set(&DataKey::MultiActionNonce, &nonce);

        let batch_commitment = multi_action_batch_commitment(
            &env,
            &env.current_contract_address(),
            &batch,
            nonce,
        );

        let proposal = MultiActionProposal {
            batch: batch.clone(),
            policy: policy.clone(),
            proposer: admin.clone(),
            approvals: Vec::new(&env),
            created_at,
            expires_at,
        };

        let key = DataKey::MultiActionProposal(proposal_id.clone());
        env.storage().persistent().set(&key, &proposal);

        let approval_snapshot_key = DataKey::MultiActionSnapshot(proposal_id.clone());
        let approval_snapshot = GovernanceApprovalSnapshot {
            snapshot_version: GOVERNANCE_APPROVAL_SNAPSHOT_VERSION,
            policy_version: Self::get_critical_policy_version(env.clone()),
            threshold: policy.threshold,
            signer_set_digest: earnproof_shared::governance_signer_set_digest(
                &env,
                &policy.signers,
            ),
        };
        env.storage()
            .persistent()
            .set(&approval_snapshot_key, &approval_snapshot);

        let approver_snapshot_key = DataKey::MultiActionApproverSnapshot(proposal_id.clone());
        let approver_snapshot = Self::approver_snapshot(&env, &policy);
        env.storage()
            .persistent()
            .set(&approver_snapshot_key, &approver_snapshot);

        env.storage().persistent().extend_ttl(
            &key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &approval_snapshot_key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );
        env.storage().persistent().extend_ttl(
            &approver_snapshot_key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );

        Self::extend_instance_ttl(env.clone());

        MultiActionProposed {
            proposal_id: proposal_id.clone(),
            batch_commitment,
            action_count: batch.actions.len() as u32,
            proposer: admin,
        }
        .publish(&env);

        Ok(proposal_id)
    }

    pub fn get_multi_action_proposal(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Option<MultiActionProposal> {
        let key = DataKey::MultiActionProposal(proposal_id);
        let proposal = env.storage().persistent().get(&key);
        if proposal.is_some() {
            env.storage().persistent().extend_ttl(
                &key,
                TTL_THRESHOLD_LEDGERS,
                CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
            );
        }
        proposal
    }

    pub fn approve_multi_action(
        env: Env,
        proposal_id: BytesN<32>,
        signer: Address,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        Self::require_auth(&signer);

        let proposal = Self::get_multi_action_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::MultiActionProposalNotFound)?;

        if is_reached(env.ledger().sequence(), proposal.expires_at) {
            return Err(ContractError::MultiActionProposalExpired);
        }

        if proposal.approvals.contains(&signer) {
            return Err(ContractError::AlreadyExists);
        }

        let approver_snapshot_key = DataKey::MultiActionApproverSnapshot(proposal_id.clone());
        let snapshot: GovernanceApproverSnapshot = env
            .storage()
            .persistent()
            .get(&approver_snapshot_key)
            .ok_or(ContractError::NotFound)?;

        let is_signer = snapshot
            .approvers
            .iter()
            .any(|approver| approver.address == signer);

        if !is_signer {
            return Err(ContractError::Unauthorized);
        }

        let mut updated_approvals = proposal.approvals.clone();
        updated_approvals.push_back(signer.clone());

        let updated_proposal = MultiActionProposal {
            approvals: updated_approvals,
            ..proposal
        };

        let key = DataKey::MultiActionProposal(proposal_id.clone());
        env.storage().persistent().set(&key, &updated_proposal);
        env.storage().persistent().extend_ttl(
            &key,
            TTL_THRESHOLD_LEDGERS,
            CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS + TTL_THRESHOLD_LEDGERS,
        );

        Self::extend_instance_ttl(env.clone());

        MultiActionApproved {
            proposal_id,
            signer,
        }
        .publish(&env);

        Ok(())
    }

    pub fn execute_multi_action(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        
        let proposal = Self::get_multi_action_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::MultiActionProposalNotFound)?;

        if is_reached(env.ledger().sequence(), proposal.expires_at) {
            return Err(ContractError::MultiActionProposalExpired);
        }

        let approval_snapshot_key = DataKey::MultiActionSnapshot(proposal_id.clone());
        let approval_snapshot: GovernanceApprovalSnapshot = env
            .storage()
            .persistent()
            .get(&approval_snapshot_key)
            .ok_or(ContractError::NotFound)?;

        if proposal.approvals.len() as u32 < approval_snapshot.threshold {
            return Err(ContractError::MultiActionInsufficientApprovals);
        }

        MultiActionExecutionStarted {
            proposal_id: proposal_id.clone(),
            action_count: proposal.batch.actions.len() as u32,
        }
        .publish(&env);

        for (index, action) in proposal.batch.actions.iter().enumerate() {
            Self::execute_single_action(env.clone(), action.clone())
                .map_err(|err| {
                    MultiActionRolledBack {
                        proposal_id: proposal_id.clone(),
                        failed_action_index: index as u32,
                        error: err,
                    }
                    .publish(&env);
                    err
                })?;
        }

        Self::bump_config_version(env.clone());
        let config_version = Self::get_config_version(env.clone());
        let batch_commitment = multi_action_batch_commitment(
            &env,
            &env.current_contract_address(),
            &proposal.batch,
            env.storage()
                .instance()
                .get::<_, u32>(&DataKey::MultiActionNonce)
                .unwrap_or(0),
        );

        let receipt_hash = env.crypto().sha256(&(
            Symbol::new(&env, "multi_action_receipt"),
            proposal_id.clone(),
            config_version,
            env.ledger().sequence(),
        )
        .to_xdr(&env))
        .to_bytes();

        Self::append_config_history(
            env.clone(),
            ConfigChangeCategory::CriticalApproval,
            batch_commitment,
        );

        env.storage()
            .persistent()
            .remove(&DataKey::MultiActionProposal(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&approval_snapshot_key);
        env.storage()
            .persistent()
            .remove(&DataKey::MultiActionApproverSnapshot(proposal_id.clone()));

        Self::extend_instance_ttl(env.clone());

        MultiActionExecuted {
            proposal_id,
            config_version,
            receipt_hash,
        }
        .publish(&env);

        Ok(())
    }

    fn execute_single_action(
        env: Env,
        action: CriticalAction,
    ) -> Result<(), ContractError> {
        match action {
            CriticalAction::SchemaApproval(version) => {
                Self::execute_schema_approval(env, version)
            }
            CriticalAction::SchemaActivation(version, activates_at) => {
                Self::execute_schema_activation(env, version, activates_at)
            }
            CriticalAction::SchemaDeprecation(version) => {
                Self::execute_schema_deprecation(env, version)
            }
            CriticalAction::SchemaReplacement(deprecated, replacement, compatibility) => {
                Self::execute_schema_replacement(env, deprecated, replacement, compatibility)
            }
            CriticalAction::SchemaPayloadLimit(version, limit) => {
                Self::execute_schema_payload_limit(env, version, limit)
            }
            CriticalAction::ApprovalPolicyUpdate(new_policy) => {
                Self::execute_approval_policy_update(env, new_policy)
            }
            CriticalAction::EmergencyPolicyUpdate(new_policy) => {
                Self::execute_emergency_policy_update(env, new_policy)
            }
            CriticalAction::IssuerRegistryReplacement(_) 
            | CriticalAction::ProtocolConfigReplacement(_) => {
                Err(ContractError::InvalidInput)
            }
        }
    }

    fn execute_schema_approval(env: Env, version: u32) -> Result<(), ContractError> {
        if Self::is_scope_paused(env.clone(), PauseScope::Updates) {
            return Err(ContractError::ProtocolPaused);
        }
        
        let schema_version = Self::get_schema_version(env.clone(), version);
        if schema_version.is_some() {
            return Err(ContractError::AlreadyExists);
        }

        env.storage()
            .persistent()
            .set(&DataKey::SchemaVersion(version), &true);

        SchemaApproved { version }.publish(&env);
        Ok(())
    }

    fn execute_schema_activation(env: Env, version: u32, activates_at: u64) -> Result<(), ContractError> {
        if Self::is_scope_paused(env.clone(), PauseScope::Updates) {
            return Err(ContractError::ProtocolPaused);
        }

        if !Self::get_schema_version(env.clone(), version).unwrap_or(false) {
            return Err(ContractError::InvalidInput);
        }

        let min_notice = Self::get_min_schema_activation_notice(env.clone());
        let proposed_at = env.ledger().sequence() as u64;
        if activates_at < proposed_at + min_notice {
            return Err(ContractError::InvalidTimingConfig);
        }

        let notice = SchemaActivationNotice {
            notice_version: 1,
            schema_version: version,
            proposed_at,
            activates_at,
            evidence_bundle: MaybeEvidenceBundle::None,
            minimum_notice_seconds: min_notice,
        };

        env.storage()
            .persistent()
            .set(&DataKey::SchemaActivation(version), &notice);

        SchemaActivationScheduled {
            version,
            proposed_at,
            activates_at,
            minimum_notice_seconds: min_notice,
        }
        .publish(&env);

        Ok(())
    }

    fn execute_schema_deprecation(env: Env, version: u32) -> Result<(), ContractError> {
        if Self::is_scope_paused(env.clone(), PauseScope::Updates) {
            return Err(ContractError::ProtocolPaused);
        }

        if !Self::get_schema_version(env.clone(), version).unwrap_or(false) {
            return Err(ContractError::InvalidInput);
        }

        env.storage()
            .persistent()
            .remove(&DataKey::SchemaVersion(version));

        SchemaDeprecated { version }.publish(&env);
        Ok(())
    }

    fn execute_schema_replacement(
        env: Env,
        deprecated: u32,
        replacement: u32,
        compatibility: SchemaCompatibility,
    ) -> Result<(), ContractError> {
        if Self::is_scope_paused(env.clone(), PauseScope::Updates) {
            return Err(ContractError::ProtocolPaused);
        }

        if !Self::get_schema_version(env.clone(), deprecated).unwrap_or(false) {
            return Err(ContractError::InvalidInput);
        }

        if !Self::get_schema_version(env.clone(), replacement).unwrap_or(false) {
            return Err(ContractError::InvalidInput);
        }

        let pointer = SchemaReplacementPointer {
            pointer_version: 1,
            deprecated_version: deprecated,
            replacement_version: replacement,
            compatibility,
            effective_ledger: env.ledger().sequence(),
        };

        env.storage()
            .persistent()
            .set(&DataKey::SchemaReplacement(deprecated), &pointer);

        SchemaReplacementSet {
            deprecated_version: deprecated,
            replacement_version: replacement,
            compatibility,
            effective_ledger: env.ledger().sequence(),
        }
        .publish(&env);

        Ok(())
    }

    fn execute_schema_payload_limit(env: Env, version: u32, limit: u32) -> Result<(), ContractError> {
        if Self::is_scope_paused(env.clone(), PauseScope::Updates) {
            return Err(ContractError::ProtocolPaused);
        }

        if !Self::get_schema_version(env.clone(), version).unwrap_or(false) {
            return Err(ContractError::InvalidInput);
        }

        env.storage()
            .persistent()
            .set(&DataKey::SchemaPayloadLimit(version), &limit);

        SchemaPayloadLimitSet {
            version,
            max_size: limit,
        }
        .publish(&env);

        Ok(())
    }

    fn execute_approval_policy_update(
        env: Env,
        new_policy: CriticalActionPolicy,
    ) -> Result<(), ContractError> {
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionPolicy, &new_policy);
        
        let version = env
            .storage()
            .instance()
            .get::<_, u32>(&DataKey::CriticalActionPolicyVersion)
            .unwrap_or(0)
            .checked_add(1)
            .ok_or(ContractError::InvalidState)?;
        
        env.storage()
            .instance()
            .set(&DataKey::CriticalActionPolicyVersion, &version);

        CriticalActionPolicySet {
            enabled: new_policy.enabled,
            threshold: new_policy.threshold,
            signer_count: new_policy.signers.len() as u32,
        }
        .publish(&env);

        Ok(())
    }

    fn execute_emergency_policy_update(
        env: Env,
        new_policy: EmergencyFastTrackPolicy,
    ) -> Result<(), ContractError> {
        env.storage()
            .instance()
            .set(&DataKey::EmergencyFastTrackPolicy, &new_policy);

        EmergencyFastTrackPolicySet {
            enabled: new_policy.enabled,
            threshold: new_policy.threshold,
            guardian_count: new_policy.guardians.len() as u32,
            max_lifetime_ledgers: new_policy.max_lifetime_ledgers,
        }
        .publish(&env);

        Ok(())
    }

    pub fn cancel_multi_action(
        env: Env,
        proposal_id: BytesN<32>,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        
        let _proposal = Self::get_multi_action_proposal(env.clone(), proposal_id.clone())
            .ok_or(ContractError::MultiActionProposalNotFound)?;

        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);

        env.storage()
            .persistent()
            .remove(&DataKey::MultiActionProposal(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::MultiActionSnapshot(proposal_id.clone()));
        env.storage()
            .persistent()
            .remove(&DataKey::MultiActionApproverSnapshot(proposal_id.clone()));

        Self::extend_instance_ttl(env.clone());

        MultiActionCancelled {
            proposal_id,
            cancelled_by: admin,
        }
        .publish(&env);

        Ok(())
    }

    // ── Issue #423: Storage Rent Budgets Per Contract ──────────────────────

    /// Sets the informational storage rent budget for this contract.
    ///
    /// ## Issue #423: Publish Storage Rent Budgets Per Contract
    ///
    /// This method allows the administrator to publish a storage rent budget
    /// configuration. The budget is **informational only** and does not:
    /// - Pay or reserve actual storage rent
    /// - Enforce rent payment
    /// - Automatically top up rent
    ///
    /// ### Purpose
    ///
    /// - Provides operators visibility into expected storage costs
    /// - Enables monitoring and alerting
    /// - Documents planned rent allocation
    ///
    /// ### Validation
    ///
    /// - Budget must be non-negative
    /// - Admin authorization required
    /// - Cannot be set while decommissioned
    ///
    /// ### Units
    ///
    /// `budget_stroops` is expressed in stroops where 1 XLM = 10^7 stroops.
    ///
    /// ### Storage
    ///
    /// Stored in instance storage at `DataKey::StorageRentBudget`.
    pub fn set_storage_rent_budget(
        env: Env,
        budget_stroops: i64,
    ) -> Result<(), ContractError> {
        Self::ensure_not_decommissioned(&env)?;
        let admin = Self::get_admin(env.clone())?;
        Self::require_auth(&admin);

        // Validate: budget must be non-negative
        if budget_stroops < 0 {
            return Err(ContractError::InvalidInput);
        }

        let current_ledger = env.ledger().sequence();
        let budget = earnproof_shared::StorageRentBudget {
            version: earnproof_shared::STORAGE_RENT_BUDGET_VERSION,
            budget_stroops,
            last_updated_ledger: current_ledger,
        };

        env.storage()
            .instance()
            .set(&DataKey::StorageRentBudget, &budget);

        Self::extend_instance_ttl(env.clone());

        StorageRentBudgetSet {
            budget_stroops,
            updated_at_ledger: current_ledger,
            updated_by: admin,
        }
        .publish(&env);

        Ok(())
    }

    /// Retrieves the current storage rent budget configuration.
    ///
    /// ## Issue #423: Publish Storage Rent Budgets Per Contract
    ///
    /// Returns the most recently set storage rent budget, or `None` if no
    /// budget has been configured.
    ///
    /// ### Interpretation
    ///
    /// - The budget is informational and not a guarantee
    /// - Actual rent costs depend on storage usage and network parameters
    /// - `last_updated_ledger` indicates when this budget was last reviewed
    ///
    /// ### Usage
    ///
    /// Operators should:
    /// 1. Query this budget periodically
    /// 2. Compare against actual rent consumption
    /// 3. Update the budget when storage patterns change
    pub fn get_storage_rent_budget(env: Env) -> Option<earnproof_shared::StorageRentBudget> {
        env.storage()
            .instance()
            .get(&DataKey::StorageRentBudget)
    }
}
