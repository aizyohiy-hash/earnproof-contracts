#![no_std]

use soroban_sdk::{
    contracterror, contracttype, xdr::ToXdr, Address, Bytes, BytesN, Env, String, Symbol, Vec,
};

pub mod policy_bindings;
pub mod storage_namespaces;

pub use policy_bindings::*;

pub use storage_namespaces::{StorageClass, StorageNamespace, STORAGE_NAMESPACES};
pub mod error_catalog;

pub mod address_encoding;

pub use error_catalog::{Domain, ErrorSpec, Retry, Status, ERROR_CATALOG};
pub mod batch_digest;
pub mod build_features;
pub mod capabilities;
pub mod deadlines;
pub mod decommission;
pub mod deployment_identity;
pub mod query_snapshot;
pub mod migration_state_roots;
pub mod mutation_budgets;
pub mod privileged_rate_limits;
pub mod storage_layout;
pub mod storage_namespace_versions;

pub use batch_digest::{
    BatchCommitment, BatchDigest, BatchOperation, BATCH_DIGEST_VERSION, BATCH_OUTCOME_REGISTERED,
    BATCH_OUTCOME_REVOKED,
};
pub use build_features::{
    build_feature_flags, build_features, is_release_build, BuildFeatures, BUILD_FEATURES_VERSION,
    BUILD_FLAG_DEBUG_ASSERTIONS, BUILD_FLAG_UPGRADE_STUBBED, KNOWN_BUILD_FLAGS_V1,
};
pub use capabilities::{
    capabilities_are_additive, capabilities_are_valid, capability_bit, capability_report,
    capability_transition_is_allowed, classify_capability_transition, has_capability,
    CapabilityTransition, ContractCapabilities, CAPABILITY_BITMAP_VERSION,
    ISSUER_REGISTRY_CAPABILITIES, PROOF_REGISTRY_CAPABILITIES, PROTOCOL_CONFIG_CAPABILITIES,
};
pub use decommission::{
    can_finalize_decommission, decommission_phase_permits_mutation, grace_end_ledger,
    is_decommission_transition_allowed, DecommissionPhase, DecommissionState,
    DECOMMISSION_STATE_VERSION, MAX_DECOMMISSION_GRACE_LEDGERS, MIN_DECOMMISSION_GRACE_LEDGERS,
};
pub use deployment_identity::{
    dependency_identity_matches, deployment_identity, deployment_identity_commitment,
    is_valid_deployment_domain, DeploymentIdentity, DEPLOYMENT_IDENTITY_VERSION,
};
pub use query_snapshot::{
    build_snapshot_id, validate_snapshot, QuerySnapshotId, SnapshotError, MAX_SNAPSHOT_DOMAINS,
    QUERY_SNAPSHOT_VERSION,
};
pub use migration_state_roots::{
    advance_migration_roots, begin_migration_roots, complete_migration_roots,
    compute_checkpoint_root, MigrationRootError, MigrationStateRoots, MIGRATION_STATE_ROOT_DOMAIN,
    MIGRATION_STATE_ROOT_VERSION,
};
pub use mutation_budgets::{
    consume_mutation_budget, mutation_window_start, next_mutation_window_start,
    remaining_mutation_budget, validate_mutation_budget_policy, MutationBudgetError,
    MutationBudgetPolicy, MutationBudgetUsage, MutationDomain, MAX_MUTATION_WINDOW_LEDGERS,
    MUTATION_BUDGET_POLICY_VERSION,
};
pub use privileged_rate_limits::{
    consume_privileged_operation, consume_privileged_operations,
    default_privileged_rate_limit_policy, validate_privileged_rate_limit_policy,
    PrivilegedLedgerUsage, PrivilegedOperation, PrivilegedRateLimitError,
    PrivilegedRateLimitPolicy, DEFAULT_PRIVILEGED_OPERATION_LIMIT, DEFAULT_PRIVILEGED_TOTAL_LIMIT,
    MAX_PRIVILEGED_LIMIT_PER_LEDGER, PRIVILEGED_RATE_LIMIT_VERSION,
};
pub use storage_layout::{
    is_reviewed_layout_migration, next_layout_step, storage_layout_status,
    StorageLayoutCompatibility, StorageLayoutStatus, ISSUER_REGISTRY_STORAGE_LAYOUT,
    LEGACY_STORAGE_LAYOUT, PROOF_REGISTRY_STORAGE_LAYOUT, PROTOCOL_CONFIG_STORAGE_LAYOUT,
    STORAGE_LAYOUT_STATUS_VERSION,
};
pub use storage_namespace_versions::{
    begin_namespace_advance, complete_namespace_advance, storage_namespace_status,
    StorageNamespaceAdvance, StorageNamespaceCompatibility, StorageNamespaceError,
    StorageNamespaceVersionStatus, ISSUER_REGISTRY_STORAGE_NAMESPACE, LEGACY_STORAGE_NAMESPACE,
    MIN_COMPATIBLE_STORAGE_NAMESPACE, PROOF_REGISTRY_STORAGE_NAMESPACE,
    PROTOCOL_CONFIG_STORAGE_NAMESPACE, STORAGE_NAMESPACE_STATUS_VERSION,
};

// Export upgrade approval types for use across all contracts
pub use soroban_sdk::String as SorobanString;

pub const TTL_THRESHOLD_LEDGERS: u32 = 50_000;

/// Target ledgers for extended TTL after triggering a preemptive extension.
pub const TTL_EXTEND_TO_LEDGERS: u32 = 500_000;

/// Sentinel written into ledger-sequence metadata fields for records that were
/// created before those fields existed (legacy records). A live ledger
/// sequence is always >= 1, so `0` is an unambiguous "unknown / not recorded"
/// marker that consumers can detect and treat as legacy.
pub const LEDGER_SEQUENCE_UNSET: u32 = 0;

/// Sentinel written into ledger-timestamp metadata fields for legacy records.
/// A live ledger timestamp is always > 0, so `0` unambiguously marks
/// "unknown / not recorded".
pub const LEDGER_TIMESTAMP_UNSET: u64 = 0;

/// Initial metadata revision assigned to an issuer at registration. Each
/// accepted metadata update increments the revision by one.
pub const METADATA_REVISION_INITIAL: u32 = 1;
/// Current encoding version for issuer revocation tombstones.
pub const ISSUER_REVOCATION_TOMBSTONE_VERSION: u32 = 1;

/// Minimum ledgers between approval and execution (timelock).
/// Prevents immediate execution of just-approved upgrades.
/// ~1 day at 5s/ledger = 17,280 ledgers
pub const UPGRADE_TIMELOCK_LEDGERS: u32 = 17_280;

/// Maximum ledgers an approval remains valid after creation.
/// Stale approvals expire and must be re-approved.
/// ~30 days at 5s/ledger = 518_400 ledgers
pub const UPGRADE_APPROVAL_EXPIRY_LEDGERS: u32 = 518_400;
/// Maximum lifetime of an administrator transfer nomination. A nomination is
/// valid in `[nominated_at_ledger, expires_at_ledger)`.
pub const ADMIN_TRANSFER_EXPIRY_LEDGERS: u32 = 120_960;
/// Minimum delay before replacing a pending admin nomination or nominating
/// again after an accepted transfer.
pub const ADMIN_NOMINATION_COOLDOWN_LEDGERS: u32 = 5_760;
/// Compatibility name used by nomination flows and cross-contract tests.
pub const ADMIN_NOMINATION_EXPIRY_LEDGERS: u32 = ADMIN_TRANSFER_EXPIRY_LEDGERS;
/// Maximum number of distinct signers in a critical-action approval policy.
pub const MAX_CRITICAL_ACTION_SIGNERS: u32 = 16;
/// Maximum lifetime of a critical-action proposal, in ledgers.
pub const CRITICAL_ACTION_APPROVAL_EXPIRY_LEDGERS: u32 = 518_400;
/// Storage layout version for the migration checkpoint record.
pub const MIGRATION_STATUS_VERSION: u32 = 1;

/// Maximum number of records a single migration invocation may commit.
pub const MAX_MIGRATION_BATCH: u32 = 100;

/// Version tag for [`StorageRentBudget`] encoding.
pub const STORAGE_RENT_BUDGET_VERSION: u32 = 1;

/// Per-contract storage rent budget configuration.
///
/// ## Issue #423: Publish Storage Rent Budgets Per Contract
///
/// This struct represents an informational storage rent budget published by
/// each contract. It does **not** represent actual rent payment or reservation.
///
/// ### Purpose
///
/// - Provides visibility into expected storage costs
/// - Allows operators to plan rent top-ups
/// - Enables monitoring and alerting on storage usage
///
### Semantics
///
/// - **Informational only**: Setting a budget does not pay or reserve rent
/// - **Per-contract**: Each contract maintains its own budget independently
/// - **Units**: `budget_stroops` is expressed in stroops (1 stroop = 0.0000001 XLM)
/// - **Validation**: Budgets must be non-negative and within reasonable bounds
///
/// ### Storage
///
/// Stored in instance storage with DataKey::StorageRentBudget.
/// Updated via admin-only `set_storage_rent_budget` method.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StorageRentBudget {
    /// Encoding version for forward compatibility
    pub version: u32,
    /// Rent budget in stroops (1 XLM = 10^7 stroops)
    /// Informational only - does not reserve or pay rent
    pub budget_stroops: i64,
    /// Ledger sequence when this budget was last updated
    pub last_updated_ledger: u32,
}

/// Maximum number of proofs a single batch registration or batch revocation
/// call may contain. Bounded not just by CPU/memory but by Soroban's
/// per-invocation ledger footprint limit (100 entries in this environment):
/// each proof touches a persistent data entry and its TTL entry, and a
/// batch revocation touching state written by prior calls was measured to
/// exceed that footprint limit at 25. 20 leaves comfortable headroom on
/// both the registration and revocation paths.
pub const MAX_PROOF_BATCH_SIZE: u32 = 20;

/// Maximum number of issuer entries a single bounded discovery page may return.
/// The cap is intentionally strict and shared across the registry's public
/// discovery APIs so callers cannot force large reads into the contract.
pub const MAX_ISSUER_PAGE: u32 = 20;
pub const MAX_ISSUER_DISCOVERY_PAGE: u32 = 20;
pub const MAX_ISSUER_ENUM_PAGE: u32 = 20;
pub const MAX_SCHEMA_PAGE: u32 = 20;

/// Resumable progress marker shared by every contract upgrade path.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MigrationStatus {
    pub status_version: u32,
    pub target_contract_version: u32,
    pub cursor: u32,
    pub total_items: u32,
    pub complete: bool,
}

pub const MIGRATION_CHECKPOINT_VERSION: u32 = 1;

/// Deterministic migration checkpoint recording processed ranges, counts, and checksum.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MigrationCheckpoint {
    pub checkpoint_version: u32,
    pub source_version: u32,
    pub target_version: u32,
    pub cursor_start: u32,
    pub cursor_end: u32,
    pub processed_count: u32,
    pub total_items: u32,
    pub checksum: BytesN<32>,
}

pub fn compute_migration_checkpoint_checksum(
    env: &Env,
    source_version: u32,
    target_version: u32,
    cursor_start: u32,
    cursor_end: u32,
    processed_count: u32,
    total_items: u32,
) -> BytesN<32> {
    let mut payload = soroban_sdk::Bytes::new(env);
    payload.append(&env.ledger().network_id().into());
    payload.append(&env.current_contract_address().to_xdr(env));
    payload.extend_from_array(&MIGRATION_CHECKPOINT_VERSION.to_be_bytes());
    payload.extend_from_array(&source_version.to_be_bytes());
    payload.extend_from_array(&target_version.to_be_bytes());
    payload.extend_from_array(&cursor_start.to_be_bytes());
    payload.extend_from_array(&cursor_end.to_be_bytes());
    payload.extend_from_array(&processed_count.to_be_bytes());
    payload.extend_from_array(&total_items.to_be_bytes());
    env.crypto().sha256(&payload).into()
}

pub const ERROR_CATALOG_VERSION: u32 = 1;
pub const PROTOCOL_CONFIG_ERROR_MIN: u32 = 1;
pub const PROTOCOL_CONFIG_ERROR_MAX: u32 = 199;
pub const ISSUER_REGISTRY_ERROR_MIN: u32 = 200;
pub const ISSUER_REGISTRY_ERROR_MAX: u32 = 299;
pub const PROOF_REGISTRY_ERROR_MIN: u32 = 300;
pub const PROOF_REGISTRY_ERROR_MAX: u32 = 399;

/// Query descriptor for contract error catalog versions and code ranges.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ErrorCatalogDescriptor {
    pub catalog_version: u32,
    pub min_code: u32,
    pub max_code: u32,
}

/// Lifecycle states for nominated successor contracts.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum SuccessorState {
    Absent = 0,
    Pending = 1,
    Ready = 2,
    Decommissioned = 3,
}

/// Status descriptor for successor contract nomination and timelock progress.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuccessorStatus {
    pub state: SuccessorState,
    pub successor: Option<Address>,
    pub nominated_at_ledger: u32,
    pub earliest_activation_ledger: u32,
}

/// Stored record of an active successor contract nomination.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SuccessorNominationRecord {
    pub successor: Address,
    pub nominated_at_ledger: u32,
    pub earliest_activation_ledger: u32,
}

/// Monotonic epoch counter incremented each time a successor is activated.
/// Prevents rollback by ensuring any state from a previous epoch is stale.
pub const SUCCESSOR_EPOCH_MIN: u64 = 1;

pub const QUERY_ENVELOPE_SCHEMA_VERSION: u32 = 1;

/// Common metadata header identifying query context, contract, and network.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QueryEnvelopeHeader {
    pub schema_version: u32,
    pub contract_address: Address,
    pub network_id: BytesN<32>,
    pub ledger_sequence: u32,
    pub ledger_timestamp: u64,
    pub config_version: u32,
    pub successor_epoch: u64,
}

/// Capacity query response envelope.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CapacityEnvelope {
    pub header: QueryEnvelopeHeader,
    pub active_count: u32,
    pub max_capacity: u32,
}

/// Policy query response envelope.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PolicyEnvelope {
    pub header: QueryEnvelopeHeader,
    pub policy: SchemaPolicy,
}

/// Checkpoint query response envelope.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckpointEnvelope {
    pub header: QueryEnvelopeHeader,
    pub checkpoint: MigrationCheckpoint,
}

/// History query response envelope.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryEnvelope {
    pub header: QueryEnvelopeHeader,
    pub total_records: u32,
}

pub fn make_query_envelope_header(
    env: &Env,
    config_version: u32,
    successor_epoch: u64,
) -> QueryEnvelopeHeader {
    QueryEnvelopeHeader {
        schema_version: QUERY_ENVELOPE_SCHEMA_VERSION,
        contract_address: env.current_contract_address(),
        network_id: env.ledger().network_id(),
        ledger_sequence: env.ledger().sequence(),
        ledger_timestamp: env.ledger().timestamp(),
        config_version,
        successor_epoch,
    }
}

/// Canonical configuration digest payload version.
pub const CONFIG_DIGEST_VERSION: u32 = 1;
/// Canonical encoding version for per-schema policy digests.
pub const SCHEMA_POLICY_DIGEST_VERSION: u32 = 1;

/// Version tag mixed into every computed genesis identifier so a future
/// change to the derivation scheme is distinguishable from a collision.
pub const GENESIS_ID_VERSION: u32 = 1;

/// Fallback maximum auxiliary payload size (in bytes) applied to a schema
/// version that has no explicit override configured in protocol-config.
pub const DEFAULT_SCHEMA_PAYLOAD_LIMIT: u32 = 4096;

/// Default deterministic ledger window used when a schema has no governed rate
/// limit. A zero maximum means registrations are paused for that schema.
pub const DEFAULT_SCHEMA_RATE_WINDOW_LEDGERS: u32 = 1_000;
pub const DEFAULT_SCHEMA_RATE_LIMIT: u32 = u32::MAX;

/// Maximum validity duration that protocol governance may assign to a schema.
pub const MAX_SCHEMA_VALIDITY_SECONDS: u64 = 3_153_600_000;
/// Maximum governed notice before a schema may become active (one year).
pub const MAX_SCHEMA_ACTIVATION_NOTICE_SECONDS: u64 = 31_536_000;
/// Maximum number of numeric proof types allowed in one schema policy.
pub const MAX_SCHEMA_PROOF_TYPES: u32 = 16;
/// Maximum number of nullifier domain versions governance may keep indexed.
pub const MAX_NULLIFIER_DOMAIN_VERSIONS: u32 = 16;
/// Compatibility proof type used by legacy registration entry points.
pub const LEGACY_PROOF_TYPE: u32 = 0;
/// Stable commitment algorithm identifiers; zero retains the legacy behavior.
pub const LEGACY_COMMITMENT_ALGORITHM: u32 = 0;
pub const SHA256_COMMITMENT_ALGORITHM_V1: u32 = 1;

/// Current encoding version for an evidence bundle commitment bound to a proof.
pub const EVIDENCE_BUNDLE_COMMITMENT_VERSION: u32 = 1;

/// Current encoding version for governed proof-dispute filing windows.
pub const DISPUTE_FILING_POLICY_VERSION: u32 = 1;

/// Authorization expiration safety margin (issue #407).
///
/// Assumption/defaults (recorded): default 720 ledgers, min 1, max 7200.
/// Contracts cannot inspect Soroban auth-entry expiration from contract code;
/// this margin is enforced only for contract-controlled time-limited operation
/// windows (proposal/approval/nomination expiries) at creation time.
pub const DEFAULT_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS: u32 = 720;
pub const MIN_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS: u32 = 1;
pub const MAX_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS: u32 = 7_200;

pub fn validate_auth_expiration_safety_margin(margin: u32) -> Result<(), ContractError> {
    if !(MIN_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS..=MAX_AUTH_EXPIRATION_SAFETY_MARGIN_LEDGERS)
        .contains(&margin)
    {
        return Err(ContractError::InvalidTimingConfig);
    }
    Ok(())
}

/// Rejects a contract-created deadline that is at or inside the unsafe margin.
/// `deadline_ledger` is the first/last ledger boundary used by existing
/// `is_reached` semantics (deadline reached at/after this ledger).
pub fn ensure_deadline_outside_auth_expiration_margin(
    current_ledger: u32,
    deadline_ledger: u32,
    margin_ledgers: u32,
) -> Result<(), ContractError> {
    validate_auth_expiration_safety_margin(margin_ledgers)?;
    let min_deadline = current_ledger
        .checked_add(margin_ledgers)
        .ok_or(ContractError::InvalidTimingConfig)?;
    // reject at or below the margin before any state change
    if deadline_ledger <= min_deadline {
        return Err(ContractError::InvalidTimingConfig);
    }
    Ok(())
}

/// Governed, fixed-size issuance policy for one schema version.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaRateLimit {
    pub max_registrations: u32,
    pub window_ledgers: u32,
}

/// Observable usage for the current deterministic schema window.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaRateLimitUsage {
    pub window_start_ledger: u32,
    pub reset_ledger: u32,
    pub registrations: u32,
    pub remaining: u32,
}

/// Computes a deterministic, domain-separated genesis identifier for a
/// contract instance.
///
/// The identifier is derived from a version tag, a role-specific domain
/// symbol (e.g. `"earnproof_proof_registry"`), the network passphrase
/// digest, and this contract's own address. Because the domain differs per
/// contract role and the network id differs per network, two instances can
/// never share an identity by accident, even if deployed from the same WASM
/// to the same address space on different networks.
///
/// The result is immutable by construction: every input is fixed at the
/// moment `initialize` runs and never changes afterwards.
pub fn compute_genesis_id(env: &Env, domain: &str) -> BytesN<32> {
    let payload = (
        GENESIS_ID_VERSION,
        Symbol::new(env, domain),
        env.ledger().network_id(),
        env.current_contract_address(),
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

/// Immutable deployment identity, written once during `initialize` and
/// carried unchanged across upgrades and storage migrations.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GenesisRecord {
    /// Domain-separated identifier computed by [`compute_genesis_id`].
    pub genesis_id: BytesN<32>,
    /// Ledger sequence at which `initialize` committed this record.
    pub initialized_at_ledger: u32,
}

/// Record for an auxiliary payload commitment stored alongside a proof.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofPayloadRecord {
    /// Length in bytes of the auxiliary payload supplied at registration.
    pub payload_len: u32,
    /// SHA-256 hash of the auxiliary payload.
    pub payload_hash: BytesN<32>,
}

/// Per-schema registration policy. Proof-type identifiers are stable numeric
/// values defined by the integrating application; the legacy identifier `0`
/// is reserved for the original registration API.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaPolicy {
    pub proof_types: soroban_sdk::Vec<u32>,
    pub max_validity_seconds: u64,
    pub evidence_bundles_enabled: bool,
}

/// A versioned, opaque commitment to an off-chain evidence bundle.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EvidenceBundleCommitment {
    pub version: u32,
    pub algorithm: u32,
    pub hash: BytesN<32>,
}

/// Soroban-contracttype-safe optional evidence bundle commitment.
///
/// Why not `Option<EvidenceBundleCommitment>`?
/// On `soroban-sdk = 27.0.0` with `testutils` enabled, `#[contracttype]`
/// structs containing `Option<custom contracttype>` fail to compile in test
/// builds (E0277: missing `ScVal` conversion for the Option inner type).
/// `cargo check --lib` may pass but `--tests/--all-targets` does not, which
/// breaks workspace CI. A custom enum compiles in both lib and test builds and
/// keeps the same on-chain meaning (absent/present).
///
/// Format/API note: this is a stored/XDR format choice for fields that carry an
/// optional evidence bundle. It is layout-compatible between test and wasm
/// builds because the same type is used in both. If a deployment already stored
/// `Option<EvidenceBundleCommitment>` for these fields, a migration would be
/// required before upgrading (none known; develop was not buildable/deployed in
/// this state).
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MaybeEvidenceBundle {
    None,
    Some(EvidenceBundleCommitment),
}

impl MaybeEvidenceBundle {
    pub fn is_some(&self) -> bool {
        matches!(self, MaybeEvidenceBundle::Some(_))
    }

    pub fn into_option(self) -> Option<EvidenceBundleCommitment> {
        match self {
            MaybeEvidenceBundle::Some(b) => Option::Some(b),
            MaybeEvidenceBundle::None => Option::None,
        }
    }

    pub fn from_option(opt: Option<EvidenceBundleCommitment>) -> Self {
        match opt {
            Option::Some(b) => MaybeEvidenceBundle::Some(b),
            Option::None => MaybeEvidenceBundle::None,
        }
    }
}

/// Immutable lifecycle timestamp used as the origin of a dispute filing window.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DisputeFilingAnchor {
    Created,
    Activated,
    Expired,
    Revoked,
}

/// Governed dispute filing window. A filing is eligible when the ledger
/// timestamp is in `[anchor + opens_after_seconds, anchor + closes_after_seconds)`.
/// Saturating timestamp arithmetic is required by every consumer.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeFilingPolicy {
    pub version: u32,
    pub anchor: DisputeFilingAnchor,
    pub opens_after_seconds: u64,
    pub closes_after_seconds: u64,
}

/// Deterministic reason returned by the proof-registry eligibility query.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DisputeFilingStatus {
    Eligible,
    NotYetOpen,
    Closed,
    AnchorUnavailable,
}

/// Fully resolved filing-window result for one proof and one policy snapshot.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeFilingEligibility {
    pub policy_version: u32,
    pub anchor: DisputeFilingAnchor,
    pub anchor_timestamp: u64,
    pub opens_at: u64,
    pub closes_at: u64,
    pub evaluated_at: u64,
    pub status: DisputeFilingStatus,
}

/// Latest governed activation/deprecation timestamps for a schema version.
/// Kept as a sidecar so legacy schema approval entries remain decodable.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaLifecyclePolicy {
    pub activated_at: u64,
    pub deprecated_at: u64,
}

/// Versioned schema-policy commitment returned to clients.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaPolicyDigest {
    pub digest_version: u32,
    pub config_version: u32,
    pub schema_version: u32,
    pub digest: BytesN<32>,
}

/// Inputs committed by the version-1 schema-policy digest.
pub struct SchemaPolicyDigestInput<'a> {
    pub schema_version: u32,
    pub config_version: u32,
    pub approved: bool,
    pub lifecycle: &'a SchemaLifecyclePolicy,
    pub policy: &'a SchemaPolicy,
    pub payload_limit: u32,
    pub rate_limit: &'a SchemaRateLimit,
}

/// Hashes the canonical version-1 schema-policy tuple. Field order is part of
/// the public encoding and must only change under a new digest version.
pub fn compute_schema_policy_digest(env: &Env, input: &SchemaPolicyDigestInput<'_>) -> BytesN<32> {
    let payload = (
        SCHEMA_POLICY_DIGEST_VERSION,
        Symbol::new(env, "earnproof_schema_policy"),
        input.schema_version,
        input.config_version,
        input.approved,
        input.lifecycle.activated_at,
        input.lifecycle.deprecated_at,
        input.policy.proof_types.clone(),
        input.policy.max_validity_seconds,
        input.payload_limit,
        input.rate_limit.max_registrations,
        input.rate_limit.window_ledgers,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

/// Immutable registration metadata kept separately from `ProofRecord` so
/// existing persisted proof records remain decodable across upgrades.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofPolicySnapshot {
    pub proof_type: u32,
    pub commitment_algorithm: u32,
    pub max_validity_seconds: u64,
}

pub fn protocol_config_digest(
    env: &Env,
    admin: &Address,
    paused: bool,
    config_version: u32,
    contract_version: u32,
) -> BytesN<32> {
    let payload = (
        CONFIG_DIGEST_VERSION,
        Symbol::new(env, "earnproof_protocol_config"),
        admin.clone(),
        paused,
        config_version,
        contract_version,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

pub fn issuer_registry_digest(env: &Env, admin: &Address, contract_version: u32) -> BytesN<32> {
    let payload = (
        CONFIG_DIGEST_VERSION,
        Symbol::new(env, "earnproof_issuer_registry"),
        admin.clone(),
        contract_version,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

pub fn proof_registry_digest(
    env: &Env,
    admin: &Address,
    issuer_registry: &Address,
    protocol_config: &Address,
    contract_version: u32,
) -> BytesN<32> {
    let payload = (
        CONFIG_DIGEST_VERSION,
        Symbol::new(env, "earnproof_proof_registry"),
        admin.clone(),
        issuer_registry.clone(),
        protocol_config.clone(),
        contract_version,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

/// Canonical, network- and registry-scoped disclosure-consent commitment.
pub fn disclosure_consent_commitment(
    env: &Env,
    network_id: &BytesN<32>,
    registry_address: &Address,
    proof_id_hash: &BytesN<32>,
    policy_hash: &BytesN<32>,
    receipt_version: u32,
    receipt_hash: &BytesN<32>,
) -> BytesN<32> {
    let payload = (
        1_u32,
        Symbol::new(env, "earnproof_consent_receipt"),
        network_id.clone(),
        registry_address.clone(),
        proof_id_hash.clone(),
        policy_hash.clone(),
        receipt_version,
        receipt_hash.clone(),
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TtlHealth {
    Missing,
    NearExpiry,
    Healthy,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct TtlStatus {
    pub health: TtlHealth,
    pub remaining_ledgers: u32,
    pub threshold_ledgers: u32,
}

pub fn ttl_status(current_ledger: u32, exists: bool, live_until: Option<u32>) -> TtlStatus {
    let remaining = live_until
        .filter(|_| exists)
        .map(|ledger| ledger.saturating_sub(current_ledger))
        .unwrap_or(0);
    let health = if !exists || live_until.is_none() || remaining == 0 {
        TtlHealth::Missing
    } else if remaining <= TTL_THRESHOLD_LEDGERS {
        TtlHealth::NearExpiry
    } else {
        TtlHealth::Healthy
    };
    TtlStatus {
        health,
        remaining_ledgers: remaining,
        threshold_ledgers: TTL_THRESHOLD_LEDGERS,
    }
}

// A Stellar strkey address (G...) is always exactly 56 ASCII characters.
// soroban_sdk::String has no .chars() (unlike std::string::String, and
// unlike Symbol, this isn't even gated off-WASM only - it simply doesn't
// exist on any target in this SDK version) and doesn't implement
// PartialEq<&str>, only String == String - copy_into_slice() into a fixed
// buffer and comparing raw ASCII bytes is the actual supported way to
// inspect a soroban_sdk::String's contents on every target.
const STRKEY_ADDRESS_LEN: usize = 56;

fn address_bytes(address: &Address) -> [u8; STRKEY_ADDRESS_LEN] {
    let value = address.to_string();
    let mut buf = [0u8; STRKEY_ADDRESS_LEN];
    if value.len() as usize == STRKEY_ADDRESS_LEN {
        value.copy_into_slice(&mut buf);
    }
    buf
}

// The strkey encoding of an all-zero (32-byte) ed25519 public key: version
// byte 'G' + 32 zero payload bytes + a real CRC16/XMODEM checksum over
// those 33 bytes, base32-encoded. The checksum is NOT itself all zero bits
// (a correct checksum over an all-zero payload is not the all-zero
// checksum), so this string does not end in all 'A's ? comparing the
// full string against this one known-correct value is the only way to
// recognize it; a pattern check like "G followed by all A's" would (and
// previously did) silently never match a real, correctly-checksummed
// all-zero-payload address at all.
const ZERO_PAYLOAD_STRKEY: &[u8; STRKEY_ADDRESS_LEN] =
    b"GAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAWHF";

pub fn is_zero_or_sentinel_address(address: &Address) -> bool {
    let bytes = address_bytes(address);
    &bytes == ZERO_PAYLOAD_STRKEY
}

// ---------------------------------------------------------------------------
// Dependency interface versioning
//
// Cross-contract dependencies expose a machine-readable interface version so
// that a consumer (e.g. proof-registry) can refuse to bind to a dependency
// whose interface it does not understand.
//
// The version follows a semver-style major/minor/patch tuple:
//   - A `major` bump is a breaking change: the consumer must match it exactly.
//   - `minor`/`patch` are backward compatible within the same `major`: a
//     dependency may advance them freely and remain acceptable, but it must be
//     at least the minimum the consumer requires.
//
// Compatibility rule (see `is_interface_compatible`):
//   actual.major == required.major
//     && (actual.minor, actual.patch) >= (required.minor, required.patch)
// ---------------------------------------------------------------------------

/// A machine-readable interface version exposed by a cross-contract dependency.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct InterfaceVersion {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

impl InterfaceVersion {
    pub const fn new(major: u32, minor: u32, patch: u32) -> Self {
        InterfaceVersion {
            major,
            minor,
            patch,
        }
    }
}

/// The interface version implemented by `issuer-registry`.
///
/// 1.2.0 adds `get_capabilities`, `has_capability`, `get_storage_layout`,
/// `get_deployment_identity`, and the decommission grace entrypoints.
/// 1.3.0 adds `get_build_features`.
pub const ISSUER_REGISTRY_INTERFACE_VERSION: InterfaceVersion = InterfaceVersion::new(1, 3, 0);

/// The interface version implemented by `protocol-config`.
///
/// 1.4.0 adds `get_build_features`.
pub const PROTOCOL_CONFIG_INTERFACE_VERSION: InterfaceVersion = InterfaceVersion::new(1, 4, 0);

/// Machine-readable bounds on supported event schema registry versions.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct EventSchemaBounds {
    pub min_version: u32,
    pub max_version: u32,
    pub current_version: u32,
}

pub const PROTOCOL_CONFIG_EVENT_SCHEMA_VERSION: u32 = 1;
pub const ISSUER_REGISTRY_EVENT_SCHEMA_VERSION: u32 = 1;
pub const PROOF_REGISTRY_EVENT_SCHEMA_VERSION: u32 = 1;

/// Canonical execution precondition snapshot version.
pub const PRECONDITION_SNAPSHOT_VERSION: u32 = 1;

/// Snapshot of critical execution preconditions recorded at upgrade approval
/// and revalidated atomically before execution.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradePreconditionSnapshot {
    pub admin: Address,
    pub current_version: u32,
    pub dependencies: Vec<Address>,
    pub is_paused: bool,
    pub migration_complete: bool,
}

pub fn compute_precondition_digest(
    env: &Env,
    admin: &Address,
    current_version: u32,
    dependencies: &Vec<Address>,
    is_paused: bool,
    migration_complete: bool,
) -> BytesN<32> {
    let payload = (
        PRECONDITION_SNAPSHOT_VERSION,
        Symbol::new(env, "upgrade_precondition"),
        admin.clone(),
        current_version,
        dependencies.clone(),
        is_paused,
        migration_complete,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

/// Canonical governance execution receipt version.
pub const GOVERNANCE_RECEIPT_VERSION: u32 = 1;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ReplayNonceWindow {
    pub domain: BytesN<32>,
    pub next_nonce: u64,
    pub window_size: u64,
    pub floor_nonce: u64,
}

pub const REPLAY_NONCE_WINDOW_VERSION: u32 = 1;

pub fn nonce_is_in_window(nonce: u64, next_nonce: u64, window_size: u64) -> bool {
    window_size > 0 && nonce >= next_nonce && nonce < next_nonce.saturating_add(window_size)
}

pub fn asymmetric_timelock(base_delay: u32, risk_increasing: bool) -> u32 {
    if risk_increasing {
        base_delay.saturating_mul(2)
    } else {
        base_delay
    }
}

pub fn nonce_domain(
    env: &Env,
    contract: &Address,
    interface_version: u32,
    operation: &Symbol,
    contract_version: u32,
) -> BytesN<32> {
    env.crypto()
        .sha256(
            &(
                Symbol::new(env, "earnproof_nonce_domain"),
                env.ledger().network_id(),
                contract.clone(),
                interface_version,
                operation.clone(),
                contract_version,
            )
                .to_xdr(env),
        )
        .to_bytes()
}

/// Stable, canonical receipt binding proposal execution state, approvals,
/// action outcome, and resulting configuration version without private data.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceExecutionReceipt {
    pub receipt_version: u32,
    pub proposal_id: BytesN<32>,
    pub action_commitment: BytesN<32>,
    pub approval_count: u32,
    pub resulting_config_version: u32,
    pub execution_ledger: u32,
    pub execution_timestamp: u64,
    pub receipt_hash: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractCallReceiptDigest {
    pub version: u32,
    pub caller: Address,
    pub operation: Symbol,
    pub arguments_commitment: BytesN<32>,
    pub result_code: u32,
    pub events_root: BytesN<32>,
    pub state_revision: u64,
    pub digest: BytesN<32>,
}

pub const CONTRACT_CALL_RECEIPT_DIGEST_VERSION: u32 = 1;

pub fn compute_contract_call_receipt_digest(
    env: &Env,
    caller: &Address,
    operation: &Symbol,
    arguments_commitment: &BytesN<32>,
    result_code: u32,
    events_root: &BytesN<32>,
    state_revision: u64,
) -> BytesN<32> {
    env.crypto()
        .sha256(
            &(
                CONTRACT_CALL_RECEIPT_DIGEST_VERSION,
                Symbol::new(env, "contract_call_receipt"),
                caller.clone(),
                operation.clone(),
                arguments_commitment.clone(),
                result_code,
                events_root.clone(),
                state_revision,
            )
                .to_xdr(env),
        )
        .to_bytes()
}

#[allow(clippy::too_many_arguments)]
pub fn compute_governance_receipt_hash(
    env: &Env,
    receipt_version: u32,
    proposal_id: &BytesN<32>,
    action_commitment: &BytesN<32>,
    approval_count: u32,
    resulting_config_version: u32,
    execution_ledger: u32,
    execution_timestamp: u64,
) -> BytesN<32> {
    let payload = (
        receipt_version,
        Symbol::new(env, "gov_exec_receipt"),
        proposal_id.clone(),
        action_commitment.clone(),
        approval_count,
        resulting_config_version,
        execution_ledger,
        execution_timestamp,
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

/// Versioned record of invariant verification results at a specific contract state.
/// Recorded during upgrade execution to bind invariant success/failure to code hash,
/// storage layout version, and config version.
///
/// Fields:
/// - `receipt_version`: Encoding version (not storage layout version)
/// - `wasm_hash`: Target code hash for this upgrade
/// - `source_layout_version`: Storage layout version before upgrade
/// - `target_layout_version`: Storage layout version after upgrade (if migration)
/// - `source_config_version`: Config version before upgrade
/// - `target_config_version`: Config version after upgrade
/// - `execution_ledger`: Ledger sequence where upgrade was executed
/// - `execution_timestamp`: Unix timestamp of upgrade execution
/// - `invariant_result_status`: 0 = Passed, 1 = Failed, 2 = Blocked
/// - `failure_reason`: Reason if status != 0 (e.g., "InvalidIssuerState")
/// - `receipt_hash`: Deterministic binding of all fields to ledger state
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct InvariantCheckpointReceipt {
    pub receipt_version: u32,
    pub wasm_hash: BytesN<32>,
    pub source_layout_version: u32,
    pub target_layout_version: u32,
    pub source_config_version: u32,
    pub target_config_version: u32,
    pub execution_ledger: u32,
    pub execution_timestamp: u64,
    pub invariant_result_status: u32,
    pub failure_reason: Symbol,
    pub receipt_hash: BytesN<32>,
}

/// Receipt version for InvariantCheckpointReceipt encoding.
pub const INVARIANT_CHECKPOINT_RECEIPT_VERSION: u32 = 1;

/// Invariant check result status: all invariants passed
pub const INVARIANT_STATUS_PASSED: u32 = 0;

/// Invariant check result status: one or more invariants failed
pub const INVARIANT_STATUS_FAILED: u32 = 1;

/// Invariant check result status: check blocked by external condition (pause, precondition)
pub const INVARIANT_STATUS_BLOCKED: u32 = 2;

/// Ring buffer capacity for invariant checkpoint history
pub const INVARIANT_CHECKPOINT_BUFFER_SIZE: u32 = 50;

/// Computes the deterministic receipt hash for an InvariantCheckpointReceipt.
///
/// The hash includes all mutable fields to bind the receipt to a specific ledger state.
/// Includes network ID and contract address for domain separation.
#[allow(clippy::too_many_arguments)]
pub fn compute_invariant_checkpoint_receipt_hash(
    env: &Env,
    wasm_hash: &BytesN<32>,
    source_layout_version: u32,
    target_layout_version: u32,
    source_config_version: u32,
    target_config_version: u32,
    execution_ledger: u32,
    execution_timestamp: u64,
    invariant_result_status: u32,
    failure_reason: &Symbol,
) -> BytesN<32> {
    let mut payload = soroban_sdk::Bytes::new(env);

    // Domain separation: network ID and contract address
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &env.ledger().network_id().to_array(),
    ));
    payload.append(&env.current_contract_address().to_xdr(env));

    // Version header
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &INVARIANT_CHECKPOINT_RECEIPT_VERSION.to_be_bytes(),
    ));

    // Core fields
    payload.append(&soroban_sdk::Bytes::from_array(env, &wasm_hash.to_array()));
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &source_layout_version.to_be_bytes(),
    ));
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &target_layout_version.to_be_bytes(),
    ));
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &source_config_version.to_be_bytes(),
    ));
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &target_config_version.to_be_bytes(),
    ));

    // Execution context
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &execution_ledger.to_be_bytes(),
    ));
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &execution_timestamp.to_be_bytes(),
    ));

    // Result binding
    payload.append(&soroban_sdk::Bytes::from_array(
        env,
        &invariant_result_status.to_be_bytes(),
    ));
    payload.append(&failure_reason.to_xdr(env));

    // Finalize: SHA-256 hash
    env.crypto().sha256(&payload).into()
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AdminTransferState {
    Absent,
    Pending,
    Expired,
}

/// Query result shared by every contract that supports two-step admin transfer.
/// Zero ledger values identify a legacy nomination without expiry sidecars.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AdminTransferStatus {
    pub state: AdminTransferState,
    pub pending_admin: Option<Address>,
    pub nominated_at_ledger: u32,
    pub expires_at_ledger: u32,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GovernanceRole {
    ProtocolPause,
    SchemaManagement,
    IssuerManagement,
    ProofAdministration,
    DependencyManagement,
    UpgradeManagement,
    Recovery,
}

/// Maximum configurable delay between granting a governance role and its
/// activation (approximately one week at five-second ledgers).
pub const MAX_GOVERNANCE_ROLE_ACTIVATION_DELAY_LEDGERS: u32 = 120_960;

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GovernanceAssignmentState {
    Pending,
    Active,
    Expired,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceRoleAssignment {
    pub role: GovernanceRole,
    pub address: Address,
    pub activation_ledger: u32,
    pub expiration_ledger: Option<u32>,
    pub proposal_id: BytesN<32>,
}

impl GovernanceRoleAssignment {
    pub fn is_active_at(&self, ledger: u32) -> bool {
        deadlines::is_reached(ledger, self.activation_ledger)
            && self
                .expiration_ledger
                .map(|expiration| !deadlines::is_reached(ledger, expiration))
                .unwrap_or(true)
    }

    pub fn is_pending_at(&self, ledger: u32) -> bool {
        !deadlines::is_reached(ledger, self.activation_ledger)
    }

    pub fn state_at(&self, ledger: u32) -> GovernanceAssignmentState {
        if self.is_pending_at(ledger) {
            GovernanceAssignmentState::Pending
        } else if self.is_active_at(ledger) {
            GovernanceAssignmentState::Active
        } else {
            GovernanceAssignmentState::Expired
        }
    }
}

/// Explicit ledger-relative state of a governance role assignment.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GovernanceRoleState {
    Missing,
    Pending,
    Active,
    Expired,
}

/// Derives a network- and contract-scoped key for one-time governance
/// proposal execution tracking.
pub fn proposal_domain_key(
    env: &Env,
    contract_name: Symbol,
    proposal_id: &BytesN<32>,
) -> BytesN<32> {
    let network_id = env.ledger().network_id();
    let payload = (
        Symbol::new(env, "earnproof_proposal_v1"),
        network_id,
        contract_name,
        proposal_id.clone(),
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RotationRecord {
    pub old_address: Address,
    pub new_address: Address,
    pub rotated_at: u64,
    pub ledger_sequence: u32,
}

/// Returns true when `actual` is compatible with the `required` minimum.
///
/// The `major` component must match exactly (a breaking-change boundary); the
/// `minor`/`patch` components of `actual` must be greater than or equal to the
/// required minimum, compared lexicographically. Newer compatible dependencies
/// (higher minor/patch, same major) are therefore accepted.
pub fn is_interface_compatible(required: &InterfaceVersion, actual: &InterfaceVersion) -> bool {
    actual.major == required.major
        && (actual.minor, actual.patch) >= (required.minor, required.patch)
}

pub fn is_valid_principal_address(address: &Address) -> bool {
    let value = address.to_string();
    if value.is_empty() || value.len() as usize != STRKEY_ADDRESS_LEN {
        return false;
    }
    let bytes = address_bytes(address);
    if is_zero_or_sentinel_address(address) {
        return false;
    }
    bytes
        .iter()
        .all(|&byte| matches!(byte, b'A'..=b'Z' | b'2'..=b'7'))
}

// ---------------------------------------------------------------------------
// Error Codes
//
// Error ranges are allocated to prevent collisions:
// - Common errors:       1-99
// - Protocol Config:     100-199
// - Issuer Registry:     200-299
// - Proof Registry:      300-399
//
// Each error code is stable and machine-readable. Backend integrations
// should map these codes to appropriate HTTP status codes and user messages.
// ---------------------------------------------------------------------------

/// Common errors shared across all contracts.
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ContractError {
    // Initialization errors (1-19)
    AlreadyInitialized = 1,
    NotInitialized = 2,

    // Authorization errors (20-39)
    Unauthorized = 20,

    // State errors (40-59)
    AlreadyExists = 40,
    NotFound = 41,
    InvalidState = 42,

    // Input validation errors (60-79)
    InvalidInput = 60,
    InvalidAddress = 61,
    /// A nominated administrator attempted acceptance at or after the
    /// nomination's exclusive expiry ledger.
    AdminNominationExpired = 63,
    /// A bounded batch query supplied more items than its documented maximum.
    BatchTooLarge = 64,
    /// A cross-contract dependency reported an interface version outside the
    /// range the consumer accepts.
    IncompatibleInterfaceVersion = 62,
    /// A cross-contract dependency reported a deployment identity (network
    /// and deployment domain) different from the consumer's own.
    DeploymentIdentityMismatch = 65,

    // Protocol state errors (80-99)
    ProtocolPaused = 80,

    // Upgrade timing errors (90-99)
    NoUpgradeApproval = 90,
    UpgradeTimelockNotElapsed = 91,
    UpgradeApprovalExpired = 92,
    WasmHashMismatch = 93,
    InvalidTimingConfig = 94,
    ThresholdApprovalRequired = 95,
    ApprovalProposalNotFound = 96,
    ApprovalProposalExpired = 97,
    InsufficientApprovals = 98,
    InvalidApprovalPolicy = 99,

    // Multi-action governance errors (100-104)
    InvalidMultiActionBatch = 100,
    MultiActionProposalNotFound = 101,
    MultiActionProposalExpired = 102,
    MultiActionPartialFailure = 103,
    MultiActionInsufficientApprovals = 104,
}

/// Issuer-specific errors (200-299).
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum IssuerError {
    IssuerAlreadyRegistered = 200,
    IssuerNotFound = 201,
    IssuerAddressAlreadyRegistered = 202,
    IssuerAddressNotFound = 203,
    IssuerRevoked = 204,
    IssuerInactive = 205,
    InvalidTransition = 206,
    InvalidAddress = 207,
    /// Registering or reactivating this issuer would exceed the governed
    /// maximum active-issuer capacity.
    IssuerCapacityExceeded = 208,
    /// The metadata commitment did not match the required fixed-size format.
    InvalidMetadataCommitment = 211,
    /// A batch query supplied more identifiers than [`MAX_ISSUER_STATUS_BATCH`].
    BatchTooLarge = 212,
    /// The assurance policy version or compact assurance tier is outside the
    /// supported version-1 bounds.
    InvalidAssuranceLevel = 213,
    /// A per-issuer monotonic sequence cannot be advanced without overflow.
    SequenceOverflow = 214,
    /// A non-emergency issuer assurance downgrade requires the configured
    /// notice/cooldown window to elapse before taking effect.
    AssuranceDowngradeCooldownActive = 215,
    /// A requested capacity limit is below the current active-issuer usage and
    /// no explicit override was supplied.
    MaxBelowActiveUsage = 209,
    /// The suspended issuer's reactivation cooldown has not yet elapsed.
    ReactivationCooldownActive = 210,
}

/// Proof-specific errors (300-399).
#[contracterror]
#[derive(Copy, Clone, Debug, Eq, PartialEq, PartialOrd, Ord)]
#[repr(u32)]
pub enum ProofError {
    ProofAlreadyRegistered = 300,
    ProofNotFound = 301,
    ProofAlreadyRevoked = 302,
    ProofExpired = 303,
    InvalidSchemaVersion = 304,
    SchemaVersionNotApproved = 305,
    InvalidAddress = 306,
    // Separated precondition errors (307-310)
    /// Contract is paused ? proof registration is temporarily disabled.
    /// Recovery: monitor for unpause event before retrying.
    ContractPaused = 307,
    /// Issuer account is not active or not authorized to register proofs.
    /// Distinct from authorization failure ? the issuer exists but is inactive.
    /// Recovery: contact platform to activate the issuer account.
    IssuerInactive = 308,
    /// The proof schema identifier is not supported or not registered.
    /// Distinct from malformed input ? the schema reference is well-formed
    /// but unknown to this contract.
    /// Recovery: check supported schemas via get_supported_schemas().
    UnsupportedSchema = 309,
    /// Proof input data is malformed ? fails format or size validation.
    /// Distinct from unsupported schema ? the input itself is invalid.
    /// Recovery: validate input against the schema before resubmitting.
    MalformedInput = 310,
    /// The proof registry has reached its configured capacity.
    ProofCapacityReached = 318,
    /// Proof-count accounting must be reconciled before registration can proceed.
    ProofAccountingUnavailable = 319,
    /// A proof-count counter cannot be incremented without overflowing.
    ProofCountOverflow = 320,
    /// A batch operation was given zero entries or more than
    /// `MAX_PROOF_BATCH_SIZE` entries.
    /// Recovery: split the batch into chunks of at most `MAX_PROOF_BATCH_SIZE`.
    InvalidBatchSize = 311,
    /// `register_proof_with_activation` was given an `activates_at` at or
    /// after `expires_at`, so the proof could never be valid.
    /// Recovery: choose an activation time strictly before the expiration.
    InvalidActivationTime = 312,
    /// `open_dispute` was called for a proof that already has an `Open`
    /// dispute. Recovery: withdraw, resolve, or reject the existing dispute
    /// before opening a new one ? retrying the identical request will not
    /// help, since the dispute is cleared by a different call, not by this
    /// one succeeding on its own.
    DisputeAlreadyOpen = 313,
    /// `withdraw_dispute`, `resolve_dispute`, or `reject_dispute` referenced
    /// a proof with no dispute record.
    /// Recovery: open a dispute first, or confirm the proof id.
    DisputeNotFound = 314,
    /// A dispute transition was attempted on a dispute that is not `Open`
    /// (already withdrawn, resolved, or rejected).
    /// Recovery: read the dispute's current status; it is terminal.
    DisputeNotOpen = 315,
    /// The proof-type identifier is unknown or deprecated in protocol config.
    UnsupportedProofType = 316,
    /// The network passphrase or asset identifier is not canonical, or the
    /// passphrase does not match the current ledger network.
    InvalidProofContext = 317,
    /// A proof cannot supersede itself or create a supersession cycle.
    CyclicSupersession = 321,
    /// Supersession is restricted to proofs from the same issuer.
    CrossIssuerSupersession = 322,
    /// The specified predecessor proof was not found.
    PredecessorNotFound = 323,
    /// The predecessor already has the maximum number of successors.
    TooManySuccessors = 324,
    /// The governed dispute filing window has not opened, has closed, or its
    /// lifecycle anchor does not exist for this proof.
    DisputeFilingWindowClosed = 325,
    /// The requested subject-nullifier domain version is not currently
    /// supported by protocol governance.
    UnsupportedNullifierDomain = 326,
    /// The same disclosure-consent receipt commitment was already recorded.
    ConsentReceiptAlreadyCommitted = 327,
    /// Consent for this proof and policy was already withdrawn. Withdrawal is
    /// terminal, so the same request must not be replayed.
    ConsentAlreadyWithdrawn = 328,
    /// A new disclosure receipt was refused because consent for this proof and
    /// policy has been withdrawn. Receipts committed earlier are unaffected.
    ConsentWithdrawn = 329,
    /// The caller's expected withdrawal sequence is not the registry's next
    /// sequence, so the caller acted on stale state.
    StaleConsentWithdrawalSequence = 330,
    /// The withdrawal reason code is not a published version-1 code.
    InvalidConsentWithdrawalReason = 331,
    /// The requested event domain is not reported by this contract.
    UnsupportedEventDomain = 332,
    /// Caller pinned a revocation policy version that does not match the
    /// registry's current version.
    StalePolicyVersion = 339,
    /// The evidence bundle algorithm or encoding version is unsupported.
    EvidenceBundleUnsupported = 333,
    /// The evidence bundle commitment hash is all zeros.
    EvidenceBundleZeroCommitment = 334,
    /// An evidence bundle commitment is already recorded for this proof.
    EvidenceBundleAlreadyCommitted = 335,
    /// The proof schema does not permit evidence bundle commitments.
    EvidenceBundlesNotEnabled = 336,
    /// A mutating batch repeats an identifier already present earlier in the
    /// same request. Recovery: remove the duplicate and resubmit the batch.
    DuplicateBatchElement = 337,
}

/// Versioned asset identifier accepted by context-aware proof registration.
/// Issued asset codes are case-sensitive ASCII alphanumeric strings of 1-12
/// characters; the variant tag keeps native XLM distinct from an issued asset
/// whose code happens to be `XLM`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofAssetIdentifier {
    Native,
    Issued(String, Address),
}

/// Public commitments that bind a proof claim to the network and asset policy
/// used by the backend. The raw network passphrase and asset identifier are
/// never stored in proof-registry.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofContextCommitments {
    pub version: u32,
    pub network_commitment: BytesN<32>,
    pub asset_commitment: BytesN<32>,
    pub proof_context_commitment: BytesN<32>,
}

/// Context options supplied by an issuer during context-aware proof
/// registration. Raw passphrases and asset identifiers are not persisted.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofRegistrationContext {
    pub network_passphrase: String,
    pub asset: ProofAssetIdentifier,
    pub payload: Option<Bytes>,
    /// Fixed-size opaque commitment. All-zero bytes mean no pseudonym was
    /// supplied; non-zero values are stored as opaque bytes only.
    pub subject_pseudonym_commitment: BytesN<32>,
}

/// Computes version-1 network, asset, and claim-context commitments.
///
/// Network passphrases must be 1-128 visible ASCII bytes with no leading or
/// trailing spaces. Issued asset identifiers use the exact case-sensitive
/// ASCII code and a valid Stellar account address as issuer.
pub fn compute_proof_context_commitments(
    env: &Env,
    claim_commitment: &BytesN<32>,
    network_passphrase: &String,
    asset: &ProofAssetIdentifier,
) -> Option<ProofContextCommitments> {
    let network_bytes = network_passphrase.to_bytes();
    let network_len = network_bytes.len();
    if network_len == 0 || network_len > 128 {
        return None;
    }
    for index in 0..network_len {
        let byte = network_bytes.get(index)?;
        if !(0x20..=0x7e).contains(&byte)
            || (index == 0 || index == network_len - 1) && byte == b' '
        {
            return None;
        }
    }
    if env.crypto().sha256(&network_bytes).to_bytes() != env.ledger().network_id() {
        return None;
    }

    let mut network_preimage = Bytes::from_slice(env, b"earnproof.network.v1\0");
    network_preimage.append(&network_bytes);
    let network_commitment = env.crypto().sha256(&network_preimage).to_bytes();

    let mut asset_preimage = Bytes::from_slice(env, b"earnproof.asset.v1\0");
    match asset {
        ProofAssetIdentifier::Native => asset_preimage.append(&Bytes::from_slice(env, b"native")),
        ProofAssetIdentifier::Issued(code, issuer) => {
            let code_bytes = code.to_bytes();
            let code_len = code_bytes.len();
            if code_len == 0 || code_len > 12 || !is_valid_account_address(issuer) {
                return None;
            }
            for index in 0..code_len {
                let byte = code_bytes.get(index)?;
                if !byte.is_ascii_alphanumeric() {
                    return None;
                }
            }
            asset_preimage.append(&Bytes::from_slice(env, b"issued\0"));
            asset_preimage.append(&Bytes::from_array(env, &[code_len as u8]));
            asset_preimage.append(&code_bytes);
            asset_preimage.append(&issuer.to_string().to_bytes());
        }
    };
    let asset_commitment = env.crypto().sha256(&asset_preimage).to_bytes();

    let mut context_preimage = Bytes::from_slice(env, b"earnproof.proof-context.v1\0");
    context_preimage.append(&Bytes::from_slice(
        env,
        claim_commitment.to_array().as_slice(),
    ));
    context_preimage.append(&network_commitment.to_bytes());
    context_preimage.append(&asset_commitment.to_bytes());
    let proof_context_commitment = env.crypto().sha256(&context_preimage).to_bytes();

    Some(ProofContextCommitments {
        version: 1,
        network_commitment,
        asset_commitment,
        proof_context_commitment,
    })
}

/// Returns true for a canonical account address, excluding contract addresses
/// that cannot issue a classic Stellar asset.
pub fn is_valid_account_address(address: &Address) -> bool {
    is_valid_principal_address(address) && address.to_string().to_bytes().get(0) == Some(b'G')
}

/// Derives a storage identifier for a context-bound proof record. Reusing the
/// same caller claim ID with a different network or asset yields a distinct
/// record key.
pub fn derive_contextual_proof_id(
    env: &Env,
    claim_id: &BytesN<32>,
    context_commitment: &BytesN<32>,
) -> BytesN<32> {
    let mut preimage = Bytes::from_slice(env, b"earnproof.proof-record.v1\0");
    preimage.append(&claim_id.to_bytes());
    preimage.append(&context_commitment.to_bytes());
    env.crypto().sha256(&preimage).to_bytes()
}

/// Computes an issuer- and purpose-scoped commitment for a subject pseudonym.
/// The raw pseudonym is input only and is never included in a persisted record.
pub fn compute_subject_pseudonym_commitment(
    env: &Env,
    issuer_address: &Address,
    domain: &String,
    subject_pseudonym: &BytesN<32>,
) -> Option<BytesN<32>> {
    if !is_valid_account_address(issuer_address) {
        return None;
    }
    let domain_bytes = domain.to_bytes();
    let domain_len = domain_bytes.len();
    if domain_len == 0 || domain_len > 64 {
        return None;
    }
    for index in 0..domain_len {
        let byte = domain_bytes.get(index)?;
        if !(0x21..=0x7e).contains(&byte) {
            return None;
        }
    }

    let mut preimage = Bytes::from_slice(env, b"earnproof.subject-pseudonym.v1\0");
    preimage.append(&Bytes::from_array(env, &[domain_len as u8]));
    preimage.append(&domain_bytes);
    preimage.append(&issuer_address.to_string().to_bytes());
    preimage.append(&subject_pseudonym.to_bytes());
    Some(env.crypto().sha256(&preimage).to_bytes())
}

/// A proof's opaque subject nullifier together with the governed derivation
/// domain version used by the issuer. The raw subject identifier is never
/// stored.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SubjectNullifier {
    pub domain_version: u32,
    pub commitment: BytesN<32>,
}

/// Computes a versioned subject-nullifier commitment. Version 1 delegates to
/// the legacy pseudonym derivation byte-for-byte so existing commitments remain
/// stable. Later versions use an XDR-encoded, version-tagged domain.
pub fn compute_subject_nullifier_commitment(
    env: &Env,
    issuer_address: &Address,
    domain_version: u32,
    domain: &String,
    subject_pseudonym: &BytesN<32>,
) -> Option<BytesN<32>> {
    if domain_version == 0 {
        return None;
    }
    if domain_version == 1 {
        return compute_subject_pseudonym_commitment(
            env,
            issuer_address,
            domain,
            subject_pseudonym,
        );
    }
    if !is_valid_account_address(issuer_address) {
        return None;
    }
    let domain_bytes = domain.to_bytes();
    let domain_len = domain_bytes.len();
    if domain_len == 0 || domain_len > 64 {
        return None;
    }
    for index in 0..domain_len {
        if !(0x21..=0x7e).contains(&domain_bytes.get(index)?) {
            return None;
        }
    }
    let payload = (
        Symbol::new(env, "earnproof_subject_nullifier"),
        domain_version,
        issuer_address.clone(),
        domain.clone(),
        subject_pseudonym.clone(),
    )
        .to_xdr(env);
    Some(env.crypto().sha256(&payload).to_bytes())
}

/// Interprets the all-zero commitment sentinel as explicit absence.
pub fn optional_subject_pseudonym_commitment(commitment: &BytesN<32>) -> Option<BytesN<32>> {
    if commitment.to_array() == [0; 32] {
        None
    } else {
        Some(commitment.clone())
    }
}

/// Fixed capacity of the protocol-config change-history ring. Once this many
/// entries have been recorded, the oldest entry is overwritten by the next
/// append ? rollover is deterministic rather than unbounded growth.
pub const CONFIG_HISTORY_CAPACITY: u32 = 32;

/// Maximum number of entries a single `get_config_history` call may return,
/// regardless of the requested limit, so a query cannot be used to force an
/// unbounded read.
pub const MAX_CONFIG_HISTORY_PAGE: u32 = 20;

/// Category of a recorded protocol-config change. Distinct from the raw
/// parameter value: history entries carry only this tag, a commitment to the
/// changed value, and version/ledger metadata ? never the sensitive value
/// itself.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ConfigChangeCategory {
    AdminRotation,
    PauseToggle,
    ScopedPause,
    SchemaApproval,
    SchemaActivation,
    SchemaActivationNotice,
    SchemaDeprecation,
    SchemaReplacement,
    SchemaPayloadLimit,
    SchemaPolicy,
    SchemaRateLimit,
    CommitmentAlgorithmPolicy,
    ApprovalPolicyUpdate,
    DisputeFilingPolicy,
    NullifierDomainPolicy,
    EmergencyPolicyUpdate,
    HistoryRetention,
}

/// Category of a protocol mutation that may require threshold approval.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum CriticalActionCategory {
    SchemaApproval,
    SchemaActivation,
    SchemaDeprecation,
    SchemaReplacement,
    SchemaPayloadLimit,
    IssuerRegistryReplacement,
    ProtocolConfigReplacement,
    ApprovalPolicyUpdate,
    EmergencyPolicyUpdate,
}

/// Canonical parameters for a threshold-governed protocol action.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CriticalAction {
    SchemaApproval(u32),
    SchemaActivation(u32, u64),
    SchemaDeprecation(u32),
    SchemaReplacement(u32, u32, SchemaCompatibility),
    SchemaPayloadLimit(u32, u32),
    IssuerRegistryReplacement(Address),
    ProtocolConfigReplacement(Address),
    ApprovalPolicyUpdate(CriticalActionPolicy),
    EmergencyPolicyUpdate(EmergencyFastTrackPolicy),
}

impl CriticalAction {
    pub fn category(&self) -> CriticalActionCategory {
        match self {
            Self::SchemaApproval(_) => CriticalActionCategory::SchemaApproval,
            Self::SchemaActivation(_, _) => CriticalActionCategory::SchemaActivation,
            Self::SchemaDeprecation(_) => CriticalActionCategory::SchemaDeprecation,
            Self::SchemaReplacement(_, _, _) => CriticalActionCategory::SchemaReplacement,
            Self::SchemaPayloadLimit(_, _) => CriticalActionCategory::SchemaPayloadLimit,
            Self::IssuerRegistryReplacement(_) => CriticalActionCategory::IssuerRegistryReplacement,
            Self::ProtocolConfigReplacement(_) => CriticalActionCategory::ProtocolConfigReplacement,
            Self::ApprovalPolicyUpdate(_) => CriticalActionCategory::ApprovalPolicyUpdate,
            Self::EmergencyPolicyUpdate(_) => CriticalActionCategory::EmergencyPolicyUpdate,
        }
    }
}

/// Compatibility guidance published with a schema replacement pointer.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SchemaCompatibility {
    BackwardCompatible,
    MigrationRequired,
    Breaking,
}

/// Immutable, versioned pointer from a deprecated schema to its successor.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaReplacementPointer {
    pub pointer_version: u32,
    pub deprecated_version: u32,
    pub replacement_version: u32,
    pub compatibility: SchemaCompatibility,
    pub effective_ledger: u32,
}

/// Immutable activation boundary captured when a schema is scheduled.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaActivationNotice {
    pub notice_version: u32,
    pub schema_version: u32,
    pub proposed_at: u64,
    pub activates_at: u64,
    pub evidence_bundle: MaybeEvidenceBundle,
    pub minimum_notice_seconds: u64,
}

/// Query state for a schema activation schedule.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SchemaActivationState {
    Unknown,
    Pending,
    Active,
    Deprecated,
}

/// Optional multi-party approval policy for critical protocol actions.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CriticalActionPolicy {
    pub enabled: bool,
    pub threshold: u32,
    pub signers: Vec<Address>,
}

/// Persisted proposal and approval window for a critical protocol action.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CriticalActionProposal {
    pub action: CriticalAction,
    pub category: CriticalActionCategory,
    pub policy: CriticalActionPolicy,
    pub proposer: Address,
    pub approvals: Vec<Address>,
    pub created_at: u32,
    pub expires_at: u32,
}

/// Encoding version for governance action commitments that are separated by
/// network, contract, and action category.
pub const GOVERNANCE_ACTION_HASH_VERSION: u32 = 1;

/// Public metadata proving which domain was bound into a proposal identifier.
/// This is stored beside (rather than inside) the original proposal record so
/// proposals created by older contract versions remain decodable.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceActionDomain {
    pub encoding_version: u32,
    pub network_id: BytesN<32>,
    pub contract_id: Address,
    pub action_category: CriticalActionCategory,
    pub nonce: u32,
    pub commitment: BytesN<32>,
}

/// Computes the canonical V1 identifier for a critical governance action.
/// Soroban XDR supplies unambiguous length and variant framing for every field.
pub fn governance_action_commitment(
    env: &Env,
    contract_id: &Address,
    action: &CriticalAction,
    nonce: u32,
) -> BytesN<32> {
    let preimage = (
        Symbol::new(env, "gov_action"),
        GOVERNANCE_ACTION_HASH_VERSION,
        env.ledger().network_id(),
        contract_id.clone(),
        action.category(),
        action.clone(),
        nonce,
    );
    env.crypto().sha256(&preimage.to_xdr(env)).to_bytes()
}

/// Encoding version for approval-policy snapshots attached to proposals.
pub const GOVERNANCE_APPROVAL_SNAPSHOT_VERSION: u32 = 1;

/// Immutable policy metadata captured when a governance proposal is created.
/// The proposal retains the full policy while this compact record gives
/// clients a stable version and signer-set commitment to index.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceApprovalSnapshot {
    pub snapshot_version: u32,
    pub policy_version: u32,
    pub threshold: u32,
    pub signer_set_digest: BytesN<32>,
}

/// Commits to the exact, ordered signer vector used by a governance policy.
/// Signer ordering is part of the canonical policy encoding.
pub fn governance_signer_set_digest(env: &Env, signers: &Vec<Address>) -> BytesN<32> {
    let preimage = (
        Symbol::new(env, "gov_signers"),
        GOVERNANCE_APPROVAL_SNAPSHOT_VERSION,
        signers.clone(),
    );
    env.crypto().sha256(&preimage.to_xdr(env)).to_bytes()
}

/// Why an address can or cannot approve a pending critical action.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum GovernanceApprovalEligibility {
    Eligible,
    ProposalNotFound,
    ProposalExpired,
    AlreadyApproved,
    NotInProposalSnapshot,
    CurrentPolicyDisabled,
    RemovedFromCurrentPolicy,
    ReassignedAfterSnapshot,
}

/// The complete allow-list of actions that may bypass normal governance
/// timing. Deliberately excludes unpause, upgrades, and arbitrary calls.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum EmergencyAction {
    GlobalPause,
    ScopedPause(PauseScope),
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceApproverVersion {
    pub address: Address,
    pub assignment_version: u32,
}

/// Assignment generations captured for every signer in a proposal policy.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceApproverSnapshot {
    pub encoding_version: u32,
    pub approvers: Vec<GovernanceApproverVersion>,
}

pub const GOVERNANCE_APPROVER_SNAPSHOT_VERSION: u32 = 1;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyFastTrackPolicy {
    pub enabled: bool,
    pub threshold: u32,
    pub guardians: Vec<Address>,
    pub max_lifetime_ledgers: u32,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EmergencyActionProposal {
    pub action: EmergencyAction,
    pub reason_commitment: BytesN<32>,
    pub policy: EmergencyFastTrackPolicy,
    pub proposer: Address,
    pub approvals: Vec<Address>,
    pub created_at: u32,
    pub expires_at: u32,
}

pub const EMERGENCY_FAST_TRACK_ENCODING_VERSION: u32 = 1;

// ── atomic multi-action governance proposals (issue #348) ──────────────────

/// Encoding version for multi-action batch commitments.
pub const MULTI_ACTION_BATCH_ENCODING_VERSION: u32 = 1;

/// Maximum number of actions allowed in a single multi-action batch.
pub const MAX_BATCH_ACTIONS: u32 = 8;

/// Bounded ordered list of critical actions to be executed atomically.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultiActionBatch {
    pub batch_version: u32,
    pub actions: Vec<CriticalAction>,
}

/// Execution status of a multi-action proposal.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum MultiActionExecutionStatus {
    Pending,
    Approved,
    Executing,
    Succeeded,
    PartialFailure(u32),
    Cancelled,
}

/// Persisted execution record for a multi-action proposal.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultiActionExecutionRecord {
    pub record_version: u32,
    pub proposal_id: BytesN<32>,
    pub batch_commitment: BytesN<32>,
    pub status: MultiActionExecutionStatus,
    pub approval_count: u32,
    pub config_version: u32,
    pub ledger: u32,
    pub timestamp: u64,
    pub receipt_hash: BytesN<32>,
}

/// Persisted multi-action proposal with full policy snapshot.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MultiActionProposal {
    pub batch: MultiActionBatch,
    pub policy: CriticalActionPolicy,
    pub proposer: Address,
    pub approvals: Vec<Address>,
    pub created_at: u32,
    pub expires_at: u32,
}

/// Validates that a batch is within acceptable bounds.
pub fn is_valid_multi_action_batch(batch: &MultiActionBatch) -> bool {
    let len = batch.actions.len();
    if len == 0 || len > MAX_BATCH_ACTIONS {
        return false;
    }
    // no duplicate categories; no replacement actions in a batch
    for i in 0..len {
        let Some(action) = batch.actions.get(i) else {
            return false;
        };
        let category = action.category();
        if matches!(
            category,
            CriticalActionCategory::ProtocolConfigReplacement
                | CriticalActionCategory::IssuerRegistryReplacement
        ) {
            return false;
        }
        for j in 0..i {
            if let Some(prev) = batch.actions.get(j) {
                if prev.category() == category {
                    return false;
                }
            }
        }
    }
    true
}

/// Computes the canonical multi-action batch commitment (proposal ID).
pub fn multi_action_batch_commitment(
    env: &Env,
    contract_id: &Address,
    batch: &MultiActionBatch,
    nonce: u32,
) -> BytesN<32> {
    let preimage = (
        Symbol::new(env, "gov_batch"),
        MULTI_ACTION_BATCH_ENCODING_VERSION,
        env.ledger().network_id(),
        contract_id.clone(),
        batch.clone(),
        nonce,
    );
    env.crypto().sha256(&preimage.to_xdr(env)).to_bytes()
}

/// One bounded, on-chain summary of a governance change, as stored in the
/// change-history ring.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConfigChangeSummary {
    /// What kind of change this was.
    pub category: ConfigChangeCategory,
    /// Commitment to the changed value(s); never the raw value.
    pub proposal_commitment: BytesN<32>,
    /// Configuration version in effect immediately after this change.
    pub config_version: u32,
    /// Ledger sequence at which the change committed.
    pub ledger: u32,
    /// Ledger timestamp at which the change committed.
    pub timestamp: u64,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PauseScope {
    Global,
    Registration,
    Updates,
    Revocation,
    Upgrades,
    Disputes,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum PauseAcknowledgementRole {
    Administrator,
    IncidentOperator,
}

/// Immutable commitment-only evidence that an authorized operator reviewed an
/// active pause. It deliberately contains no raw incident response data.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PauseAcknowledgementRecord {
    pub record_version: u32,
    pub sequence: u32,
    pub scope: PauseScope,
    pub acknowledgement_hash: BytesN<32>,
    pub acknowledged_by: Address,
    pub role: PauseAcknowledgementRole,
    pub acknowledged_at_ledger: u32,
}

pub const MAX_PAUSE_ACKNOWLEDGEMENT_HISTORY_PAGE: u32 = 20;

// ?? governed history retention (issue #298) ????????????????????????????????

/// Encoding version of [`HistoryRetention`] and [`HistoryRetentionState`].
pub const HISTORY_RETENTION_VERSION: u32 = 1;
/// Protocol minimum number of change-history entries governance may retain.
pub const CONFIG_HISTORY_MIN_RETENTION: u32 = 8;
/// Protocol minimum number of pause acknowledgements governance may retain.
pub const PAUSE_ACKNOWLEDGEMENT_MIN_RETENTION: u32 = 16;
/// Protocol maximum number of pause acknowledgements governance may retain.
/// This is also the default, so a deployment that never configures retention
/// keeps its full audit trail up to the maximum.
pub const PAUSE_ACKNOWLEDGEMENT_MAX_RETENTION: u32 = 1_024;
/// Maximum number of expired history entries physically removed by one call.
/// Entries beyond the retention window stay hidden from queries immediately;
/// the remainder is removed by later appends, so no call does unbounded work.
pub const HISTORY_RETENTION_PRUNE_BATCH: u32 = 8;

/// Bounded histories whose retention is governed by protocol-config.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum HistoryKind {
    /// The change-history ring read by `get_config_history`.
    ConfigChange,
    /// The pause acknowledgement log read by `get_pause_acknowledgements`.
    PauseAcknowledgement,
}

impl HistoryKind {
    /// Smallest cap governance may set. Guarantees a minimum audit trail.
    pub const fn min_retention(self) -> u32 {
        match self {
            HistoryKind::ConfigChange => CONFIG_HISTORY_MIN_RETENTION,
            HistoryKind::PauseAcknowledgement => PAUSE_ACKNOWLEDGEMENT_MIN_RETENTION,
        }
    }

    /// Largest cap governance may set. For the config-change ring this is the
    /// physical ring capacity, which keeps the slot layout unchanged.
    pub const fn max_retention(self) -> u32 {
        match self {
            HistoryKind::ConfigChange => CONFIG_HISTORY_CAPACITY,
            HistoryKind::PauseAcknowledgement => PAUSE_ACKNOWLEDGEMENT_MAX_RETENTION,
        }
    }

    /// Cap in force before governance configures one.
    pub const fn default_retention(self) -> u32 {
        self.max_retention()
    }
}

/// Stored retention state for one history. `pruned_to` is the lowest sequence
/// that may still be physically present and never decreases, so raising a cap
/// cannot resurrect an entry that was already removed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryRetentionState {
    pub max_entries: u32,
    pub pruned_to: u32,
    pub revision: u32,
}

/// Public view of one history's retention policy and current window.
/// Sequences are zero-based absolute indexes; the retained window is the
/// half-open range `[oldest_retained, next_sequence)`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryRetention {
    pub version: u32,
    pub kind: HistoryKind,
    pub max_entries: u32,
    pub min_allowed: u32,
    pub max_allowed: u32,
    pub revision: u32,
    pub oldest_retained: u32,
    pub next_sequence: u32,
}

/// Oldest sequence still retained by a history. The window is the newest
/// `max_entries` sequences, never reaching below the physical `pruned_to`
/// watermark. All arithmetic saturates so an empty or short history is valid.
pub const fn oldest_retained_sequence(next_sequence: u32, max_entries: u32, pruned_to: u32) -> u32 {
    let windowed = next_sequence.saturating_sub(max_entries);
    if windowed > pruned_to {
        windowed
    } else {
        pruned_to
    }
}

// ?? event sequence checkpoint ranges (issue #299) ??????????????????????????

/// Encoding version of [`EventSequenceRange`].
pub const EVENT_RANGE_VERSION: u32 = 1;
/// Spacing between reported checkpoint sequences.
pub const EVENT_CHECKPOINT_INTERVAL: u64 = 16;

/// Stable accumulator checkpoint exposed to indexers for privileged/event streams.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventAccumulatorCheckpoint {
    pub version: u32,
    pub domain: EventDomain,
    pub sequence: u64,
    pub accumulator: BytesN<32>,
}

pub const EVENT_ACCUMULATOR_CHECKPOINT_VERSION: u32 = 1;

/// Domain-separates every signed intent by contract, interface, operation, and
/// deployed contract version. Callers can include this value in signatures.
pub fn signed_intent_domain(
    env: &Env,
    interface_version: InterfaceVersion,
    operation: &Symbol,
    contract_version: u32,
) -> BytesN<32> {
    env.crypto()
        .sha256(
            &(
                Symbol::new(env, "earnproof_signed_intent"),
                env.current_contract_address(),
                interface_version,
                operation.clone(),
                contract_version,
            )
                .to_xdr(env),
        )
        .into()
}

/// Event domains for which a contract reports a sequence range. Every event
/// in a domain advances that domain's sequence by exactly one, in the same
/// transaction, so a rolled-back transaction advances nothing.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum EventDomain {
    /// protocol-config: entries of the change history.
    ConfigChange,
    /// protocol-config and proof-registry: pause acknowledgements.
    PauseAcknowledgement,
    /// proof-registry: disclosure consent withdrawals.
    ConsentWithdrawal,
}

/// Contract-reported sequence range for one event domain. Sequences are
/// one-based: sequence `n` is the n-th event ever emitted in the domain.
///
/// * `latest_emitted` is `0` until the first event commits.
/// * `first_retained` is the lowest sequence whose backing record is still
///   queryable from contract state, or `0` while the domain is empty.
/// * `checkpoint` is `latest_emitted` rounded down to a multiple of
///   [`EVENT_CHECKPOINT_INTERVAL`], giving indexers fixed anchors to compare.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct EventSequenceRange {
    pub version: u32,
    pub domain: EventDomain,
    pub first_retained: u64,
    pub latest_emitted: u64,
    pub checkpoint: u64,
}

/// Checkpoint sequence for `latest_emitted`.
pub const fn event_checkpoint(latest_emitted: u64) -> u64 {
    latest_emitted - latest_emitted % EVENT_CHECKPOINT_INTERVAL
}

/// Safely increments an event sequence number with explicit overflow behavior.
///
/// ## Issue #424: Event Sequence Overflow Behavior
///
/// Event sequences use `u64` and must reject overflow deterministically rather
/// than wrapping silently. This checked increment returns an error when
/// attempting to advance beyond `u64::MAX`, ensuring sequence integrity and
/// preventing duplicate or invalid sequence numbers.
///
/// ### Overflow Policy
///
/// - Normal increments succeed and return the next sequence number
/// - Attempting to increment `u64::MAX` returns `ContractError::InvalidState`
/// - The error is deterministic: retrying the same increment always fails
/// - State remains consistent: failed increments do not modify storage
///
/// ### Usage
///
/// ```ignore
/// let next_seq = checked_increment_event_sequence(current_seq)?;
/// storage.set(&DataKey::EventSequence(domain), &next_seq);
/// emit_event_with_sequence(next_seq);
/// ```
///
/// ## Returns
///
/// - `Ok(next)` where `next = current + 1`, when `current < u64::MAX`
/// - `Err(ContractError::InvalidState)` when `current == u64::MAX`
///
/// ## Panics
///
/// Never panics. All failure paths return Result.
pub fn checked_increment_event_sequence(current: u64) -> Result<u64, ContractError> {
    current
        .checked_add(1)
        .ok_or(ContractError::InvalidState)
}

// ?? disclosure consent withdrawal records (issue #301) ?????????????????????

/// Encoding version of [`ConsentWithdrawalRecord`] and its commitment.
pub const CONSENT_WITHDRAWAL_VERSION: u32 = 1;
/// The subject asked for consent to be withdrawn.
pub const CONSENT_WITHDRAWAL_REASON_SUBJECT_REQUEST: u32 = 1;
/// The disclosure policy changed and the earlier consent no longer applies.
pub const CONSENT_WITHDRAWAL_REASON_POLICY_CHANGE: u32 = 2;
/// The issuer withdrew consent on the subject's behalf.
pub const CONSENT_WITHDRAWAL_REASON_ISSUER_ACTION: u32 = 3;
/// Consent expired by agreement with the subject.
pub const CONSENT_WITHDRAWAL_REASON_EXPIRED: u32 = 4;
/// Largest published version-1 reason code.
pub const MAX_CONSENT_WITHDRAWAL_REASON: u32 = 4;
/// Maximum number of withdrawal records returned by one query.
pub const MAX_CONSENT_WITHDRAWAL_PAGE: u32 = 20;

/// Immutable, hash-only record that future disclosure consent for one proof
/// and policy was withdrawn. It carries a coded reason, never reason text.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ConsentWithdrawalRecord {
    pub record_version: u32,
    pub sequence: u64,
    pub proof_id_hash: BytesN<32>,
    pub policy_hash: BytesN<32>,
    pub reason_code: u32,
    pub commitment_hash: BytesN<32>,
    pub effective_ledger: u32,
}

/// Canonical, network- and registry-scoped consent withdrawal commitment.
///
/// The XDR-encoded tuple is, in order: version `1_u32`, the
/// `earnproof_consent_withdrawal` domain separator, network id, registry
/// address, proof id hash, policy hash, withdrawal sequence, reason code, and
/// the caller's secret-salted `withdrawal_hash`.
#[allow(clippy::too_many_arguments)]
pub fn consent_withdrawal_commitment(
    env: &Env,
    network_id: &BytesN<32>,
    registry_address: &Address,
    proof_id_hash: &BytesN<32>,
    policy_hash: &BytesN<32>,
    sequence: u64,
    reason_code: u32,
    withdrawal_hash: &BytesN<32>,
) -> BytesN<32> {
    let payload = (
        CONSENT_WITHDRAWAL_VERSION,
        Symbol::new(env, "earnproof_consent_withdrawal"),
        network_id.clone(),
        registry_address.clone(),
        proof_id_hash.clone(),
        policy_hash.clone(),
        sequence,
        reason_code,
        withdrawal_hash.clone(),
    )
        .to_xdr(env);
    env.crypto().sha256(&payload).to_bytes()
}

// ?? proof policy version summaries (issue #300) ????????????????????????????

/// Encoding version of [`ProofPolicyVersions`].
pub const PROOF_POLICY_VERSIONS_VERSION: u32 = 1;
/// Issuer policy commitment encoding version bound to new proofs. Matches the
/// only `IssuerPolicyCommitments::encoding_version` the issuer registry accepts.
pub const ISSUER_POLICY_ENCODING_VERSION: u32 = 1;

/// Compact, immutable summary of every policy version bound to a proof when
/// it was issued. It contains versions and the proof-type identifier only, so
/// it can never expose a private claim. `nullifier_domain_version` is `0` when
/// the proof was issued without a subject nullifier.
///
/// `legacy` is `true` for proofs registered before the summary was recorded:
/// their schema version, proof type, and nullifier domain are read from the
/// immutable proof record and the remaining versions are reported as `0`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofPolicyVersions {
    pub record_version: u32,
    pub schema_version: u32,
    pub proof_type: Option<BytesN<32>>,
    pub issuer_policy_version: u32,
    pub commitment_algorithm: u32,
    pub nullifier_domain_version: u32,
    pub config_digest_version: u32,
    pub bound_ledger: u32,
    pub legacy: bool,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssuerStatus {
    Active,
    Suspended,
    Revoked,
}

/// Public issuer summary intended for bounded discovery pages. It excludes the
/// private metadata commitments and policy values, while still exposing the
/// stable identifier and current status needed for indexing and filtering.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerDiscoveryEntry {
    pub issuer_id_hash: BytesN<32>,
    pub issuer_address: Address,
    pub status: IssuerStatus,
    pub updated_at: u64,
}

pub type IssuerSummary = IssuerDiscoveryEntry;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaVersionSummary {
    pub version: u32,
    pub approved: bool,
}

pub type SchemaSummary = SchemaVersionSummary;
pub type SchemaVersionDiscoveryEntry = SchemaVersionSummary;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofStatus {
    Active,
    Revoked,
}

/// Stores temporal metadata for an upgrade approval.
///
/// # Timing invariants
/// - `created_at` ? `earliest_execution` ? `expires_at`
/// - execution is rejected before `earliest_execution`
/// - execution is rejected at or after `expires_at`
/// - re-approval resets ALL three fields (no stale reuse)
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeApproval {
    /// WASM hash approved for upgrade
    pub wasm_hash: BytesN<32>,
    /// Ledger sequence when approval was created
    pub created_at: u32,
    /// Earliest ledger at which execution is permitted
    /// = created_at + UPGRADE_TIMELOCK_LEDGERS
    pub earliest_execution: u32,
    /// Ledger sequence after which approval is invalid
    /// = created_at + UPGRADE_APPROVAL_EXPIRY_LEDGERS
    pub expires_at: u32,
    /// Address that created this approval
    pub approved_by: Address,
    /// Committed execution precondition digest
    pub precondition_digest: BytesN<32>,
}

/// Source-attestation binding captured alongside an upgrade approval.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeSourceAttestation {
    pub version: u32,
    pub wasm_hash: BytesN<32>,
    pub source_attestation_hash: BytesN<32>,
    pub target_version: u32,
    pub approved_by: Address,
    pub approved_at: u32,
}

/// Immutable build provenance root committed by governance.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BuildProvenanceRoot {
    pub version: u32,
    pub source_revision: BytesN<32>,
    pub build_recipe: BytesN<32>,
    pub toolchain: BytesN<32>,
    pub artifact_hash: BytesN<32>,
    pub root: BytesN<32>,
    pub committed_at: u32,
    pub committed_by: Address,
}

/// Bounded governance proposal discovery result.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GovernanceProposalSummary {
    pub proposal_id: BytesN<32>,
    pub proposal: CriticalActionProposal,
}

/// Upper bound on the number of identifiers a single bounded batch issuer
/// status query may carry. The limit is enforced before any storage access so
/// an oversized request cannot force unbounded host work.
pub const MAX_ISSUER_STATUS_BATCH: u32 = 50;

/// Status of a single issuer as reported by a bounded batch status query.
///
/// Unlike [`IssuerStatus`], this carries an explicit `NotFound` so an unknown
/// identifier is unambiguous rather than being conflated with any live state.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssuerQueryStatus {
    Active,
    Suspended,
    Revoked,
    NotFound,
}

/// One entry in a bounded batch issuer status response.
///
/// The identifier is echoed back next to its status so callers can correlate
/// results by value; combined with preserved input ordering this makes
/// duplicate identifiers in the request unambiguous in the response.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerStatusResult {
    pub issuer_id_hash: BytesN<32>,
    pub status: IssuerQueryStatus,
}

/// Minimal durable evidence that an issuer identifier was revoked. It excludes
/// addresses, metadata, policy commitments, and revocation reasons.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerRevocationTombstone {
    pub version: u32,
    pub issuer_id_hash: BytesN<32>,
    pub revoked_at: u64,
    pub revoked_ledger: u32,
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum IssuerRevocationState {
    Unknown,
    NotRevoked,
    Revoked,
}

/// One direct or bounded-batch revocation lookup result.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerRevocationResult {
    pub issuer_id_hash: BytesN<32>,
    pub state: IssuerRevocationState,
    /// Zero for `Unknown` and `NotRevoked`.
    pub version: u32,
    /// Zero for `Unknown` and `NotRevoked`.
    pub revoked_at: u64,
    /// Zero for `Unknown` and `NotRevoked`.
    pub revoked_ledger: u32,
}

/// Privacy-safe issuer signing-key commitment. Only a key digest and algorithm
/// identifier are persisted; raw public or private keys are never accepted.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningKeyCommitment {
    pub key_hash: BytesN<32>,
    pub algorithm: u32,
    pub activated_ledger: u32,
}

/// Immutable, privacy-safe evidence that an issuer signing-key commitment was
/// declared compromised. Raw public or private key material is never stored.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompromisedSigningKeyRecord {
    pub record_version: u32,
    pub issuer_id_hash: BytesN<32>,
    pub key_hash: BytesN<32>,
    pub algorithm: u32,
    pub effective_ledger: u32,
    pub reason_hash: BytesN<32>,
    pub sequence: u32,
}

/// Maximum number of compromised-key records returned by one history query.
pub const MAX_SIGNING_KEY_COMPROMISE_HISTORY_PAGE: u32 = 20;

/// Number of most-recent key lifecycle transitions retained per issuer.
pub const SIGNING_KEY_LIFECYCLE_HISTORY_CAPACITY: u32 = 32;
/// Maximum lifecycle transitions returned by one query.
pub const MAX_SIGNING_KEY_LIFECYCLE_PAGE: u32 = 20;

/// Checked advancement used by signing-key lifecycle transitions. Callers
/// reserve every sequence a compound transition needs before writing state.
pub fn checked_signing_key_sequence(current: u64, steps: u32) -> Option<u64> {
    current.checked_add(u64::from(steps))
}

#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum SigningKeyLifecycleTransition {
    Proposed,
    Activated,
    Retired,
    Compromised,
}

/// Versioned public lifecycle sidecar for an issuer signing-key commitment.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SigningKeyLifecycleRecord {
    pub record_version: u32,
    pub key_hash: BytesN<32>,
    pub algorithm: u32,
    pub transition: SigningKeyLifecycleTransition,
    pub sequence: u64,
    pub effective_ledger: u32,
}

/// Versioned opaque commitments for issuer classification policy documents.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerPolicyCommitments {
    pub encoding_version: u32,
    pub category_commitment: BytesN<32>,
    pub jurisdiction_commitment: BytesN<32>,
}

/// Encoding version for issuer assurance tier commitments.
pub const ISSUER_ASSURANCE_COMMITMENT_VERSION: u32 = 1;
/// Assurance tiers are deliberately compact public policy identifiers. Raw
/// accreditation material is never accepted or stored.
pub const MAX_ISSUER_ASSURANCE_LEVEL: u32 = 255;
/// Number of most-recent assurance changes retained per issuer.
pub const ISSUER_ASSURANCE_HISTORY_CAPACITY: u32 = 16;
/// Maximum number of assurance history records returned by one query.
pub const MAX_ISSUER_ASSURANCE_HISTORY_PAGE: u32 = 16;
/// Maximum governed notice/cooldown window for non-emergency issuer assurance
/// downgrades (~7 days at 5 seconds per ledger).
pub const MAX_ASSURANCE_DOWNGRADE_COOLDOWN_LEDGERS: u32 = 120_960;

/// Versioned issuer assurance tier committed by registry governance.
///
/// `sequence` is monotonic per issuer. Proof policies that bind this value can
/// retain the exact sequence independently; changing the current tier never
/// mutates an earlier record or an existing proof.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerAssuranceLevelCommitment {
    pub commitment_version: u32,
    pub assurance_level: u32,
    pub effective_ledger: u32,
    pub sequence: u32,
}

/// Lifecycle state of a scheduled non-emergency issuer assurance downgrade.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum AssuranceDowngradeState {
    Absent,
    Pending,
    Ready,
}

/// Immutable notice record for a scheduled non-emergency issuer assurance
/// downgrade. `cooldown_ledgers` is snapshotted at schedule time so later
/// policy changes never accelerate a pending downgrade.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PendingIssuerAssuranceDowngrade {
    pub commitment_version: u32,
    pub current_assurance_level: u32,
    pub target_assurance_level: u32,
    pub scheduled_at_ledger: u32,
    pub effective_ledger: u32,
    pub cooldown_ledgers: u32,
}

/// Maximum schema versions accepted by one bounded status query.
pub const MAX_SCHEMA_STATUS_BATCH: u32 = 50;

/// Lifecycle state for one schema version in a batch query.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum SchemaVersionState {
    Unknown,
    Approved,
    Deprecated,
}

/// One version and its status in a bounded schema query response.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaStatusResult {
    pub version: u32,
    pub state: SchemaVersionState,
}

/// Maximum number of predecessor links a schema-lineage query may traverse.
pub const MAX_SCHEMA_LINEAGE_DEPTH: u32 = 32;

/// Canonical reason returned by the dependency-aware proof validity query.
#[contracttype]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ProofValidityReason {
    Valid,
    Unknown,
    Revoked,
    Expired,
    IssuerInactive,
    SchemaDeprecated,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerRecord {
    pub issuer_id_hash: BytesN<32>,
    pub issuer_address: Address,
    /// Hash commitment over the canonical issuer metadata document (content
    /// hash). See the `metadata-commitment` docs for the domain-separation
    /// and canonical-byte rules a backend must follow to reproduce it.
    pub metadata_hash: BytesN<32>,
    /// Hash commitment over the canonical metadata document URI (location
    /// hash), stored separately from `metadata_hash` so off-chain resolvers
    /// can distinguish a change of location from a change of content. A value
    /// of all-zero bytes is the documented "no URI commitment recorded"
    /// sentinel (used for records registered before a URI commitment was set).
    pub metadata_uri_hash: BytesN<32>,
    /// Monotonically increasing revision, starting at
    /// [`METADATA_REVISION_INITIAL`]. Each accepted metadata update increments
    /// it by one.
    pub metadata_revision: u32,
    pub provenance_commitment: BytesN<32>,
    pub status: IssuerStatus,
    pub created_at: u64,
    pub updated_at: u64,
    /// Ledger sequence at which the current `status` became effective.
    /// [`LEDGER_SEQUENCE_UNSET`] marks a legacy record predating this field.
    pub status_effective_ledger: u32,
    /// Ledger timestamp at which the current `status` became effective.
    /// [`LEDGER_TIMESTAMP_UNSET`] marks a legacy record predating this field.
    pub status_effective_timestamp: u64,
    pub reason_commitment: Option<BytesN<32>>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofRecord {
    pub proof_id_hash: BytesN<32>,
    pub commitment_hash: BytesN<32>,
    pub disclosure_policy_hash: BytesN<32>,
    pub issuer_address: Address,
    pub status: ProofStatus,
    pub schema_version: u32,
    pub expires_at: u64,
    pub created_at: u64,
    pub revoked_at: u64,
    /// Ledger sequence at which the proof was revoked; zero while active.
    pub revoked_ledger: u32,
    pub predecessor_id_hash: Option<BytesN<32>>,
    /// Stable protocol proof type. `None` is the explicit legacy marker for
    /// records written before proof types were committed to storage.
    pub proof_type: Option<BytesN<32>>,
    /// Monotonically increasing sequence number for proofs issued by this
    /// issuer. The first proof for an issuer is `1`.
    pub sequence_number: u64,
    /// Ledger sequence at which this proof was created (registered).
    /// [`LEDGER_SEQUENCE_UNSET`] marks a legacy record predating this field.
    pub created_ledger: u32,
    /// Ledger timestamp at or after which this proof is considered active.
    /// `0` means the proof was registered without a delay and is active
    /// immediately (subject to `status` and `expires_at` as before). This
    /// field is fixed at registration and is never mutated afterward ? there
    /// is no operation that moves it, earlier or later.
    pub activates_at: u64,
    /// Committed off-chain evidence bundle. Absent until
    /// `commit_evidence_bundle` is called; never cleared after that.
    pub evidence_bundle: MaybeEvidenceBundle,
}

/// The full validity state of a proof, distinguishing every reason a proof
/// might not currently verify from the single boolean `is_valid_proof`
/// returns.
///
/// Two independent queries return this type, each populating a different
/// subset of variants:
///
/// - [`ProofRegistryContract::get_proof_validity`] performs only
///   locally-checkable comparisons against the stored record (status,
///   `activates_at`, `expires_at`) and reports one of `Active`, `Pending`,
///   `Revoked`, `Expired`, or `NotFound`.
/// - [`ProofRegistryContract::proof_validity`] additionally resolves the
///   issuer-registry and protocol-config dependencies to check whether the
///   issuer is still active and the schema version still approved,
///   evaluated in a documented, deterministic order so that when several
///   invalid conditions hold at once the earliest is the reported primary
///   reason: `Unknown` (no record), `Revoked`, `Expired`,
///   `IssuerInactive`, `SchemaDeprecated`, then `Valid`.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofValidity {
    /// `status == Active`, `activates_at` has been reached, and `expires_at`
    /// has not.
    Active,
    /// Registered and not revoked, but the ledger has not yet reached
    /// `activates_at`. Carries that timestamp (`Pending(activates_at)`) so a
    /// caller can know when to check again.
    Pending(u64),
    /// `status == Revoked`. Terminal: a revoked proof never becomes valid
    /// again, including one revoked while still pending.
    Revoked,
    /// Active and past its activation time, but at or after `expires_at`.
    Expired,
    /// No record exists for this proof id.
    NotFound,
    /// Returned by `proof_validity` instead of [`Self::NotFound`] when no
    /// record exists, or when the contract's dependency addresses cannot be
    /// resolved and validity cannot be asserted.
    Unknown,
    /// Returned by `proof_validity`: the record exists, is unexpired and
    /// unrevoked, but its issuing address is no longer active.
    IssuerInactive,
    /// Returned by `proof_validity`: the record exists, is unexpired and
    /// unrevoked, and its issuer is active, but its schema version is no
    /// longer approved.
    SchemaDeprecated,
    /// Returned by `proof_validity`: none of the above conditions hold.
    Valid,
}

/// Detailed timing metadata returned alongside a proof validity summary.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofValidityDetails {
    pub status: ProofStatus,
    pub is_valid: bool,
    pub expires_at: u64,
    pub revoked: bool,
    pub revoked_at: u64,
    pub revoked_ledger: u32,
}

/// One entry of a bounded batch registration request.
///
/// Mirrors the per-proof arguments of `register_proof` minus `issuer_address`,
/// since a batch registers proofs for a single authorized issuer.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofRegistrationInput {
    pub proof_id_hash: BytesN<32>,
    pub commitment_hash: BytesN<32>,
    pub schema_version: u32,
    pub expires_at: u64,
    pub proof_type: BytesN<32>,
}

/// Encoding version for bounded batch preflight responses.
pub const BATCH_VALIDATION_RESULT_VERSION: u32 = 1;

/// Stable, non-sensitive reason codes returned by batch preflight queries.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum BatchValidationReason {
    Empty,
    TooLarge,
    DuplicateIdentifier,
    InvalidSchemaVersion,
    Expired,
    UnsupportedSchema,
    ProofNotFound,
    ProofAlreadyRevoked,
}

/// Location and reason for one rejected batch. No input value is echoed.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BatchValidationError {
    pub version: u32,
    pub index: u32,
    /// First occurrence for duplicate identifiers; equal to `index` otherwise.
    pub related_index: u32,
    pub reason: BatchValidationReason,
}

/// Bounded structured preflight result. An enum avoids optional user-defined
/// values in contract XDR while preserving an explicit valid state.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BatchValidationResult {
    Valid,
    Invalid(BatchValidationError),
}

/// Lifecycle state of a proof dispute. Terminal once `Withdrawn`, `Resolved`,
/// or `Rejected`: none of those transitions back to `Open`, and a new
/// dispute can only be opened once the previous one has reached one of them.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DisputeStatus {
    /// Under review. The only status a proof may have at most one of at a
    /// time.
    Open,
    /// Withdrawn by whoever opened it, before any resolution.
    Withdrawn,
    /// Resolved by the admin in the disputant's favor.
    Resolved,
    /// Rejected by the admin as without merit.
    Rejected,
}

/// Coarse category of who took a dispute action, recorded alongside the
/// address itself so an indexer can distinguish "the issuer disputed their
/// own proof" from "a third party disputed it" without re-deriving it from
/// other contract state.
#[contracttype]
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum DisputeActorClass {
    /// The address is the proof's own recorded issuer.
    Issuer,
    /// The address is the proof-registry contract's admin.
    Admin,
    /// Any other address.
    ThirdParty,
}

/// Bounded, on-chain dispute state for one proof.
///
/// Deliberately does not store raw evidence or a free-form reason: only a
/// commitment hash to evidence held off-chain, mirroring how issuer-registry
/// records a `reason_commitment` rather than the reason text itself. Dispute
/// status is tracked independently of `ProofRecord.status`: opening,
/// resolving, or rejecting a dispute never changes a proof's validity or
/// revocation state, and revoking or expiring a proof never changes its
/// dispute state.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DisputeRecord {
    pub proof_id_hash: BytesN<32>,
    /// Hash of off-chain evidence. Never the evidence itself.
    pub evidence_commitment: BytesN<32>,
    pub status: DisputeStatus,
    pub opened_by: Address,
    pub opened_by_class: DisputeActorClass,
    pub opened_at: u64,
    /// Address that produced the current `status` ? the opener while still
    /// `Open`, or whoever withdrew/resolved/rejected it.
    pub updated_by: Address,
    pub updated_by_class: DisputeActorClass,
    pub updated_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SchemaRecord {
    pub version: u32,
    pub metadata_hash: BytesN<32>,
    pub is_approved: bool,
    pub activated_at: u64,
    pub deprecated_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeReceipt {
    pub wasm_hash: BytesN<32>,
    pub old_version: u32,
    pub new_version: u32,
    pub upgraded_at: u64,
    pub upgraded_by: Address,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeCompatibilityAttestation {
    pub version: u32,
    pub abi_commitment: BytesN<32>,
    pub storage_commitment: BytesN<32>,
    pub review_commitment: BytesN<32>,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AttestedUpgradeReceipt {
    pub receipt: UpgradeReceipt,
    pub attestation: UpgradeCompatibilityAttestation,
}

/// Bounded, on-chain record of a proof that has been archived after
/// expiring or being revoked. Kept separate from `ProofRecord` storage so
/// live-proof lookups never have to filter out archived entries.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArchivedProofRecord {
    pub proof_id_hash: BytesN<32>,
    pub commitment_hash: BytesN<32>,
    pub issuer_address: Address,
    pub was_revoked: bool,
    pub schema_version: u32,
    pub expired_at: u64,
    pub archived_at: u64,
    pub evidence_bundle: MaybeEvidenceBundle,
}

/// On-chain record of an approved-but-not-yet-executed contract upgrade,
/// keyed by the approved WASM hash. Distinct from `UpgradeApprovalMetadata`,
/// which is the off-chain-facing query result derived from this record.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeApprovalRecord {
    pub new_version: u32,
    pub target_contract: Address,
    pub contract_role: Symbol,
}

/// One entry in a contract's append-only upgrade history log.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct UpgradeHistoryRecord {
    pub old_wasm_hash: BytesN<32>,
    pub new_wasm_hash: BytesN<32>,
    pub old_version: u32,
    pub new_version: u32,
    pub ledger_sequence: u32,
    pub ledger_timestamp: u64,
    pub upgraded_by: Address,
}
// ?? Upgrade Approval Metadata ??????????????????????????????????????????????????
// Metadata for an upgrade approval, exposed for off-chain verification.
//
// This is the single shared structure used across all contracts that
// implement upgrade approval workflows. Generated clients see a consistent
// type regardless of which contract they interact with.
//
// # Off-chain verification use cases
// - Verify an upgrade plan matches the approved hash and version
// - Check the approval window (creation ? expiry) to assess staleness
// - Confirm the execution ledger matches when approval was consumed
// - Audit which approver authorized the upgrade

#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub struct UpgradeApprovalMetadata {
    /// SHA-256 hash of the WASM bytecode approved for upgrade.
    /// Operators compare this against the upgrade package hash.
    pub target_hash: BytesN<32>,

    /// Semantic version string of the target contract version.
    /// Format: "MAJOR.MINOR.PATCH" (e.g. "1.2.0")
    pub target_version: u32,

    /// Address that submitted and signed this approval.
    pub approver: Address,

    /// Ledger sequence when the approval was created.
    pub creation_ledger: u32,

    /// Ledger sequence when the approved upgrade was executed.
    /// None if the approval has not yet been consumed.
    pub execution_ledger: Option<u32>,

    /// Ledger sequence after which this approval expires and cannot be used.
    pub expiry_ledger: u32,

    /// Current status of this approval.
    pub status: ApprovalStatus,
}

/// Unambiguous status for an upgrade approval.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum ApprovalStatus {
    /// Approval is valid and within its window.
    Active,

    /// Approval was used ? upgrade has been executed.
    Executed,

    /// Approval was explicitly revoked before execution.
    Revoked,

    /// Approval window has passed without execution.
    Expired,
}

/// Result of an approval metadata query.
/// Distinguishes "unknown" from "revoked" unambiguously.
#[contracttype]
#[derive(Clone, Debug, PartialEq)]
pub enum ApprovalQuery {
    /// Approval exists ? metadata included.
    Found(UpgradeApprovalMetadata),

    /// No approval record exists for this hash.
    /// Distinct from Revoked ? the approval never existed or was pruned.
    NotFound,

    /// Approval existed but was explicitly revoked.
    /// Included metadata shows who approved and when, for audit purposes.
    Revoked(UpgradeApprovalMetadata),
}

// ?? Shared Test Utilities ??????????????????????????????????????????????????????
// These utilities provide common patterns for initialization adversarial testing
// across all contracts, ensuring consistent test coverage for re-initialization
// guards, invalid dependencies, and state/event immutability on failure.

pub const MAX_SUCCESSORS: u32 = 5;

#[cfg(test)]
mod interface_version_tests {
    use super::*;

    const BASE: InterfaceVersion = InterfaceVersion::new(1, 2, 3);

    #[test]
    fn exact_match_is_compatible() {
        assert!(is_interface_compatible(&BASE, &BASE));
    }

    #[test]
    fn newer_patch_and_minor_within_major_are_compatible() {
        assert!(is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(1, 2, 4)
        ));
        assert!(is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(1, 3, 0)
        ));
        assert!(is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(1, 9, 9)
        ));
    }

    #[test]
    fn older_minor_or_patch_is_incompatible() {
        assert!(!is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(1, 2, 2)
        ));
        assert!(!is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(1, 1, 9)
        ));
    }

    #[test]
    fn a_different_major_is_incompatible_in_both_directions() {
        assert!(!is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(2, 0, 0)
        ));
        assert!(!is_interface_compatible(
            &BASE,
            &InterfaceVersion::new(0, 9, 9)
        ));
    }
}

#[cfg(test)]
mod proof_context_tests {
    extern crate std;

    use super::*;
    use soroban_sdk::{contract, contractimpl, testutils::Ledger as _, Env};

    #[contract]
    pub struct TestContextContract;

    #[contractimpl]
    impl TestContextContract {
        pub fn ping(_env: Env) {}
    }

    const TESTNET_PASSPHRASE: &str = "Test SDF Network ; September 2015";
    const ISSUER: &str = "GCATS5YOVB6ROX2WUNKGNQ2MP3GMXDMKSG2O4N5CLX3A6W4PZGZZI55U";
    const OTHER_ISSUER: &str = "GDWUSKGGFDI4FRXK5EBTRECZSVQSSWJHHJOGH6JWG3AUMFFMQ435DIAG";

    fn bytes32(env: &Env, hex: &str) -> BytesN<32> {
        assert_eq!(hex.len(), 64);
        let mut bytes = [0_u8; 32];
        for (index, pair) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            bytes[index] = u8::from_str_radix(core::str::from_utf8(pair).unwrap(), 16).unwrap();
        }
        BytesN::from_array(env, &bytes)
    }

    fn vector_hex(id: &str) -> &'static str {
        include_str!("../../../tests/fixtures/encoding/vectors.tsv")
            .lines()
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .find_map(|line| {
                let fields: std::vec::Vec<&str> = line.split('\t').collect();
                (fields[0] == id).then_some(fields[3])
            })
            .unwrap_or_else(|| panic!("missing encoding vector {id}"))
    }

    #[test]
    fn cross_language_context_vectors_match() {
        let env = Env::default();
        let claim = bytes32(
            &env,
            "7261c38367d18cd03b133d7011956d1a8a35daf3e379aed2d45cdf33be235f35",
        );
        let claim_id = bytes32(
            &env,
            "c5aecb1a93a48d868c6708d746a71d7eb57f0cfd7a18f0659f97d34fc63efa19",
        );
        let passphrase = String::from_str(&env, TESTNET_PASSPHRASE);
        env.ledger()
            .set_network_id(env.crypto().sha256(&passphrase.to_bytes()).to_array());

        let native = compute_proof_context_commitments(
            &env,
            &claim,
            &passphrase,
            &ProofAssetIdentifier::Native,
        )
        .unwrap();
        assert_eq!(
            native.network_commitment,
            bytes32(&env, vector_hex("network-v1"))
        );
        assert_eq!(
            native.asset_commitment,
            bytes32(&env, vector_hex("asset-native-v1"))
        );
        assert_eq!(
            native.proof_context_commitment,
            bytes32(&env, vector_hex("context-native-v1"))
        );
        assert_eq!(
            derive_contextual_proof_id(&env, &claim_id, &native.proof_context_commitment),
            bytes32(&env, vector_hex("record-native-v1"))
        );

        let issuer = Address::from_str(&env, ISSUER);
        let issued = compute_proof_context_commitments(
            &env,
            &claim,
            &passphrase,
            &ProofAssetIdentifier::Issued(String::from_str(&env, "USDC"), issuer),
        )
        .unwrap();
        assert_eq!(
            issued.asset_commitment,
            bytes32(&env, vector_hex("asset-issued-usdc-v1"))
        );
        assert_eq!(
            issued.proof_context_commitment,
            bytes32(&env, vector_hex("context-issued-usdc-v1"))
        );
        assert_eq!(
            derive_contextual_proof_id(&env, &claim_id, &issued.proof_context_commitment),
            bytes32(&env, vector_hex("record-issued-usdc-v1"))
        );
        assert_ne!(
            native.proof_context_commitment,
            issued.proof_context_commitment
        );
    }

    #[test]
    fn malformed_or_wrong_network_context_is_rejected() {
        let env = Env::default();
        let claim = BytesN::from_array(&env, &[1; 32]);
        let passphrase = String::from_str(&env, TESTNET_PASSPHRASE);
        let bad_code = ProofAssetIdentifier::Issued(
            String::from_str(&env, "USDC-USD"),
            Address::from_str(&env, ISSUER),
        );
        assert!(compute_proof_context_commitments(&env, &claim, &passphrase, &bad_code).is_none());

        for value in [
            "",
            " Test SDF Network ; September 2015",
            "Test SDF Network ; September 2015 ",
            "Mainnet",
        ] {
            assert!(compute_proof_context_commitments(
                &env,
                &claim,
                &String::from_str(&env, value),
                &ProofAssetIdentifier::Native,
            )
            .is_none());
        }

        let contract_issuer = env.register(TestContextContract, ());
        let contract_asset =
            ProofAssetIdentifier::Issued(String::from_str(&env, "USDC"), contract_issuer);
        assert!(
            compute_proof_context_commitments(&env, &claim, &passphrase, &contract_asset).is_none()
        );
    }

    #[test]
    fn same_claim_is_bound_to_distinct_network_ids() {
        let env = Env::default();
        let claim = BytesN::from_array(&env, &[7; 32]);
        let claim_id = BytesN::from_array(&env, &[8; 32]);
        let testnet = String::from_str(&env, TESTNET_PASSPHRASE);
        let testnet_id = env.crypto().sha256(&testnet.to_bytes()).to_array();
        env.ledger().set_network_id(testnet_id);
        let testnet_context = compute_proof_context_commitments(
            &env,
            &claim,
            &testnet,
            &ProofAssetIdentifier::Native,
        )
        .unwrap();

        let public_passphrase =
            String::from_str(&env, "Public Global Stellar Network ; September 2015");
        let public_id = env
            .crypto()
            .sha256(&public_passphrase.to_bytes())
            .to_array();
        env.ledger().set_network_id(public_id);
        let public_context = compute_proof_context_commitments(
            &env,
            &claim,
            &public_passphrase,
            &ProofAssetIdentifier::Native,
        )
        .unwrap();

        assert_ne!(
            testnet_context.network_commitment,
            public_context.network_commitment
        );
        assert_ne!(
            testnet_context.proof_context_commitment,
            public_context.proof_context_commitment
        );
        assert_ne!(
            derive_contextual_proof_id(&env, &claim_id, &testnet_context.proof_context_commitment),
            derive_contextual_proof_id(&env, &claim_id, &public_context.proof_context_commitment)
        );
    }

    #[test]
    fn accepted_asset_code_and_network_length_boundaries() {
        let env = Env::default();
        let claim = BytesN::from_array(&env, &[9; 32]);
        let issuer = Address::from_str(&env, ISSUER);
        let network_text = "A".repeat(128);
        let network = String::from_str(&env, &network_text);
        env.ledger()
            .set_network_id(env.crypto().sha256(&network.to_bytes()).to_array());
        for code in ["A", "ABCDEFGHIJKL"] {
            let asset = ProofAssetIdentifier::Issued(String::from_str(&env, code), issuer.clone());
            assert!(compute_proof_context_commitments(&env, &claim, &network, &asset).is_some());
        }
        let too_long_code =
            ProofAssetIdentifier::Issued(String::from_str(&env, "ABCDEFGHIJKLM"), issuer);
        assert!(
            compute_proof_context_commitments(&env, &claim, &network, &too_long_code).is_none()
        );

        let too_long_network_text = "A".repeat(129);
        let too_long_network = String::from_str(&env, &too_long_network_text);
        env.ledger()
            .set_network_id(env.crypto().sha256(&too_long_network.to_bytes()).to_array());
        assert!(compute_proof_context_commitments(
            &env,
            &claim,
            &too_long_network,
            &ProofAssetIdentifier::Native,
        )
        .is_none());
    }

    #[test]
    fn subject_pseudonym_commitment_matches_vector_and_is_issuer_domain_scoped() {
        let env = Env::default();
        let pseudonym = bytes32(
            &env,
            "1111111111111111111111111111111111111111111111111111111111111111",
        );
        let issuer = Address::from_str(&env, ISSUER);
        let other_issuer = Address::from_str(&env, OTHER_ISSUER);
        let domain = String::from_str(&env, "credential-verification");
        let commitment =
            compute_subject_pseudonym_commitment(&env, &issuer, &domain, &pseudonym).unwrap();

        assert_eq!(
            commitment,
            bytes32(&env, vector_hex("subject-pseudonym-v1"))
        );
        assert_ne!(
            commitment,
            compute_subject_pseudonym_commitment(
                &env,
                &issuer,
                &String::from_str(&env, "analytics"),
                &pseudonym,
            )
            .unwrap()
        );
        assert_ne!(
            commitment,
            compute_subject_pseudonym_commitment(&env, &other_issuer, &domain, &pseudonym).unwrap()
        );
    }

    #[test]
    fn subject_pseudonym_domain_and_zero_sentinel_boundaries_are_explicit() {
        let env = Env::default();
        let issuer = Address::from_str(&env, ISSUER);
        let pseudonym = BytesN::from_array(&env, &[0x22; 32]);
        for value in ["", "contains spaces", " bad-edge", "bad-edge "] {
            assert!(compute_subject_pseudonym_commitment(
                &env,
                &issuer,
                &String::from_str(&env, value),
                &pseudonym,
            )
            .is_none());
        }
        let max_domain = String::from_str(&env, &"d".repeat(64));
        let too_long_domain = String::from_str(&env, &"d".repeat(65));
        assert!(
            compute_subject_pseudonym_commitment(&env, &issuer, &max_domain, &pseudonym).is_some()
        );
        assert!(
            compute_subject_pseudonym_commitment(&env, &issuer, &too_long_domain, &pseudonym)
                .is_none()
        );
        assert!(
            optional_subject_pseudonym_commitment(&BytesN::from_array(&env, &[0; 32])).is_none()
        );
        assert_eq!(
            optional_subject_pseudonym_commitment(&pseudonym),
            Some(pseudonym)
        );
        let contract_issuer = env.register(TestContextContract, ());
        assert!(compute_subject_pseudonym_commitment(
            &env,
            &contract_issuer,
            &String::from_str(&env, "credential-verification"),
            &BytesN::from_array(&env, &[0x33; 32]),
        )
        .is_none());
    }

    #[test]
    fn nullifier_domain_versions_preserve_v1_and_separate_later_versions() {
        let env = Env::default();
        let issuer = Address::from_str(&env, ISSUER);
        let domain = String::from_str(&env, "credential-verification");
        let pseudonym = BytesN::from_array(&env, &[0x42; 32]);
        let legacy = compute_subject_pseudonym_commitment(&env, &issuer, &domain, &pseudonym)
            .expect("legacy commitment");
        assert_eq!(
            compute_subject_nullifier_commitment(&env, &issuer, 1, &domain, &pseudonym),
            Some(legacy.clone())
        );
        let v2 = compute_subject_nullifier_commitment(&env, &issuer, 2, &domain, &pseudonym)
            .expect("v2 commitment");
        assert_ne!(legacy, v2);
        assert_eq!(
            v2,
            compute_subject_nullifier_commitment(&env, &issuer, 2, &domain, &pseudonym)
                .expect("deterministic v2 commitment")
        );
        assert!(
            compute_subject_nullifier_commitment(&env, &issuer, 0, &domain, &pseudonym).is_none()
        );
    }
}

#[cfg(test)]
mod signing_key_sequence_tests {
    use super::checked_signing_key_sequence;

    #[test]
    fn sequence_advancement_rejects_overflow_atomically() {
        assert_eq!(checked_signing_key_sequence(0, 1), Some(1));
        assert_eq!(
            checked_signing_key_sequence(u64::MAX - 1, 1),
            Some(u64::MAX)
        );
        assert_eq!(checked_signing_key_sequence(u64::MAX - 1, 2), None);
        assert_eq!(checked_signing_key_sequence(u64::MAX, 1), None);
    }
}

#[cfg(test)]
mod retention_range_consent_tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, Address, BytesN, Env};

    #[test]
    fn oldest_retained_sequence_saturates_and_respects_the_watermark() {
        assert_eq!(oldest_retained_sequence(0, 8, 0), 0);
        assert_eq!(oldest_retained_sequence(5, 8, 0), 0);
        assert_eq!(oldest_retained_sequence(40, 32, 0), 8);
        assert_eq!(oldest_retained_sequence(40, 32, 20), 20);
        assert_eq!(oldest_retained_sequence(u32::MAX, 8, 0), u32::MAX - 8);
    }

    #[test]
    fn event_checkpoint_rounds_down_to_the_interval() {
        assert_eq!(event_checkpoint(0), 0);
        assert_eq!(event_checkpoint(15), 0);
        assert_eq!(event_checkpoint(16), 16);
        assert_eq!(event_checkpoint(33), 32);
        assert_eq!(event_checkpoint(u64::MAX) % EVENT_CHECKPOINT_INTERVAL, 0);
    }

    #[test]
    fn consent_withdrawal_commitment_binds_every_input() {
        let env = Env::default();
        let h = |v: u8| BytesN::from_array(&env, &[v; 32]);
        let registry = Address::generate(&env);
        let other_registry = Address::generate(&env);
        let base = consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(3), 1, 1, &h(4));
        assert_eq!(
            base,
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(3), 1, 1, &h(4))
        );
        let variants = [
            consent_withdrawal_commitment(&env, &h(9), &registry, &h(2), &h(3), 1, 1, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &other_registry, &h(2), &h(3), 1, 1, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(9), &h(3), 1, 1, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(9), 1, 1, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(3), 2, 1, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(3), 1, 2, &h(4)),
            consent_withdrawal_commitment(&env, &h(1), &registry, &h(2), &h(3), 1, 1, &h(9)),
        ];
        for variant in variants {
            assert_ne!(base, variant);
        }
    }
}

#[cfg(test)]
pub mod test_utils {
    extern crate std;
    use super::*;
    use std::vec;
    use std::vec::Vec;

    /// Represents the expected state after successful initialization.
    /// Used to verify that first initialization produces exactly the documented
    /// state with no partial writes.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct InitializedState {
        /// The admin address that was set during initialization.
        pub admin: Address,
        /// True if the contract emitted an event during initialization.
        pub event_emitted: bool,
        /// Additional state keys that should be present after initialization.
        pub expected_keys: Vec<&'static str>,
    }

    /// Test result for re-initialization attempts.
    /// Captures whether the attempt failed and whether state remained unchanged.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct ReinitAttemptResult {
        /// True if re-initialization attempt failed (panicked or errored).
        pub failed: bool,
        /// True if storage state is byte-for-byte identical before and after attempt.
        pub state_unchanged: bool,
        /// True if no new events were emitted during the failed attempt.
        pub no_new_events: bool,
    }

    /// Test result for invalid dependency/configuration initialization attempts.
    /// Captures whether the attempt failed and whether state remained atomic.
    #[derive(Clone, Debug, Eq, PartialEq)]
    pub struct InvalidDependencyResult {
        /// True if initialization attempt failed.
        pub failed: bool,
        /// True if storage state is unchanged after the failed attempt.
        pub atomic_failure: bool,
        /// True if no events were emitted during the failed attempt.
        pub no_events: bool,
    }

    /// Documents the initialization contract's behavior for test purposes.
    /// This structure is filled out for each contract being tested and serves
    /// as the specification against which adversarial tests validate behavior.
    #[derive(Clone, Debug)]
    pub struct ContractInitSpec {
        /// Name of the contract being tested.
        pub contract_name: &'static str,
        /// True if this contract has a re-initialization guard.
        pub has_reinit_guard: bool,
        /// True if this contract emits an event during initialization.
        pub emits_init_event: bool,
        /// True if this contract takes dependency addresses as initialization parameters.
        pub takes_dependencies: bool,
        /// List of dependency contract names this contract requires (e.g., ["issuer-registry", "protocol-config"]).
        pub dependency_names: Vec<&'static str>,
    }

    impl ContractInitSpec {
        /// Helper to create a spec for a standalone contract with a re-initialization guard.
        pub fn standalone_with_guard(name: &'static str, emits_event: bool) -> Self {
            ContractInitSpec {
                contract_name: name,
                has_reinit_guard: true,
                emits_init_event: emits_event,
                takes_dependencies: false,
                dependency_names: vec![],
            }
        }

        /// Helper to create a spec for a contract with dependencies and a re-initialization guard.
        pub fn with_dependencies_and_guard(
            name: &'static str,
            deps: Vec<&'static str>,
            emits_event: bool,
        ) -> Self {
            ContractInitSpec {
                contract_name: name,
                has_reinit_guard: true,
                emits_init_event: emits_event,
                takes_dependencies: true,
                dependency_names: deps,
            }
        }
    }
}

#[cfg(test)]
mod invariant_checkpoint_receipt_hash_tests;
