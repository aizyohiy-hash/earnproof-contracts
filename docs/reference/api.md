# Generated Contract API

<!-- BEGIN GENERATED: do not edit. -->

## issuer-registry::accept_admin

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::accept_issuer_address_rotation

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::activate_issuer_signing_key

- Parameters: `env: Env, issuer_id: BytesN<32>`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::activate_successor

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::advance_migration

- Parameters: `env: Env, expected_cursor: u32, processed_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::apply_issuer_assurance_downgrade

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Result<IssuerAssuranceLevelCommitment, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::approve_upgrade

- Parameters: `env: Env, proposal_id: BytesN<32>, wasm_hash: BytesN<32>, new_version: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::begin_decommission_grace

- Parameters: `env: Env, proposal_id: BytesN<32>, grace_ledgers: u32,`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::begin_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::begin_migration

- Parameters: `env: Env, target_contract_version: u32, total_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::cancel_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: clears pending admin nomination state only when a `Pending` nomination exists.
- Event effect: emits `AdminTransferCancelled` on successful cancel only.
- Failure atomicity: Soroban invocation rollback; no state/event mutation on failure.
- Deterministic errors: `NotFound` when no nomination exists or on replay after successful cancellation; `AdminNominationExpired` when nomination is expired (use `cleanup_expired_admin_transfer`).
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::cancel_issuer_address_rotation

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::cancel_issuer_assurance_downgrade

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::cancel_successor_nomination

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::cleanup_expired_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::complete_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::event_schema_bounds

- Parameters: `_env: Env`
- Result: `EventSchemaBounds`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::event_schema_version

- Parameters: `_env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::finalize_decommission

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_active_issuer_count

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_active_issuer_signing_key

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Option<SigningKeyCommitment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_address_ttl_status

- Parameters: `env: Env, issuer_address: Address`
- Result: `TtlStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_admin

- Parameters: `env: Env`
- Result: `Result<Address, ContractError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_admin_transfer_status

- Parameters: `env: Env`
- Result: `AdminTransferStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_assurance_downgrade_cooldown

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_build_features

- Parameters: `_env: Env`
- Result: `BuildFeatures`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_capabilities

- Parameters: `env: Env`
- Result: `ContractCapabilities`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_capacity_envelope

- Parameters: `env: Env`
- Result: `CapacityEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_checkpoint_envelope

- Parameters: `env: Env`
- Result: `Result<CheckpointEnvelope, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_compromised_key_history

- Parameters: `env: Env, issuer_id: BytesN<32>, cursor: u32, limit: u32,`
- Result: `Result<Vec<CompromisedSigningKeyRecord>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_config_digest

- Parameters: `env: Env`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_config_digest_version

- Parameters: ``
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_contract_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_decommission_state

- Parameters: `env: Env`
- Result: `DecommissionState`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_deployment_identity

- Parameters: `env: Env`
- Result: `Option<DeploymentIdentity>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_earliest_reactivation

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_error_catalog_version

- Parameters: `_env: Env`
- Result: `ErrorCatalogDescriptor`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_genesis

- Parameters: `env: Env`
- Result: `Result<GenesisRecord, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_governance_assignment

- Parameters: `env: Env, role: GovernanceRole, address: Address,`
- Result: `Option<GovernanceRoleAssignment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_governance_assignment_state

- Parameters: `env: Env, role: GovernanceRole, address: Address,`
- Result: `Option<GovernanceAssignmentState>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_history_envelope

- Parameters: `env: Env`
- Result: `HistoryEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_instance_ttl_status

- Parameters: `env: Env`
- Result: `TtlStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `Result<IssuerRecord, IssuerError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_assurance_at_sequence

- Parameters: `env: Env, issuer_id: BytesN<32>, sequence: u32,`
- Result: `Option<IssuerAssuranceLevelCommitment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_assurance_downgrade_state

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `AssuranceDowngradeState`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_assurance_history

- Parameters: `env: Env, issuer_id: BytesN<32>, offset: u32, limit: u32,`
- Result: `Result<Vec<IssuerAssuranceLevelCommitment>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_assurance_level

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Option<IssuerAssuranceLevelCommitment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_by_address

- Parameters: `env: Env, issuer_address: Address,`
- Result: `Result<IssuerRecord, IssuerError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_epoch

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_id_for_address

- Parameters: `env: Env, address: Address`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_policy_commitments

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Option<IssuerPolicyCommitments>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_revocation_statuses

- Parameters: `env: Env, issuer_id_hashes: Vec<BytesN<32>>,`
- Result: `Result<Vec<IssuerRevocationResult>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_revocation_tombstone

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `IssuerRevocationResult`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_signing_key_state

- Parameters: `env: Env, issuer_id: BytesN<32>, key_hash: BytesN<32>, algorithm: u32,`
- Result: `Option<SigningKeyLifecycleRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_signing_key_state

- Parameters: `env: Env, issuer_id: BytesN<32>, key_hash: BytesN<32>, algorithm: u32,`
- Result: `Option<CompromisedSigningKeyRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_statuses

- Parameters: `env: Env, issuer_id_hashes: Vec<BytesN<32>>,`
- Result: `Result<Vec<IssuerStatusResult>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_issuer_ttl_status

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `TtlStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_latest_upgrade_receipt

- Parameters: `env: Env`
- Result: `Option<UpgradeReceipt>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_max_active_issuers

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_migration_checkpoint

- Parameters: `env: Env`
- Result: `Option<MigrationCheckpoint>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_migration_status

- Parameters: `env: Env`
- Result: `Option<MigrationStatus>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_nonce_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_pending_issuer_assurance_downgrade

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Option<PendingIssuerAssuranceDowngrade>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_pending_issuer_rotation

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `Option<PendingIssuerRotation>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_prior_issuer_signing_keys

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Vec<SigningKeyCommitment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_provenance_commitment

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `Result<BytesN<32>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_reactivation_cooldown

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_role_activation_delay

- Parameters: `env: Env, role: GovernanceRole`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_rotation_count

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `Result<u32, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_rotation_history

- Parameters: `env: Env, issuer_id_hash: BytesN<32>, offset: u32, limit: u32,`
- Result: `Result<soroban_sdk::Vec<RotationRecord>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_signed_intent_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_signing_key_lifecycle

- Parameters: `env: Env, issuer_id: BytesN<32>, cursor: u64, limit: u32,`
- Result: `Result<Vec<SigningKeyLifecycleRecord>, IssuerError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_signing_key_usage_sequence

- Parameters: `env: Env, issuer_id: BytesN<32>`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_storage_layout

- Parameters: `env: Env`
- Result: `StorageLayoutStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_successor

- Parameters: `env: Env`
- Result: `Option<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_successor_activation_delay

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_successor_epoch

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_successor_status

- Parameters: `env: Env`
- Result: `SuccessorStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_suspension_authority

- Parameters: `env: Env, issuer_id_hash: BytesN<32>,`
- Result: `Option<SuspensionAuthority>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::get_upgrade_precondition

- Parameters: `env: Env`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::governance_role_state

- Parameters: `env: Env, role: GovernanceRole, address: Address,`
- Result: `GovernanceRoleState`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::grant_governance_role

- Parameters: `env: Env, proposal_id: BytesN<32>, role: GovernanceRole, address: Address, activation_ledger: u32, expiration_ledger: Option<u32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::has_capability

- Parameters: `_env: Env, capability: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::initialize

- Parameters: `env: Env, admin: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::interface_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_active_address

- Parameters: `env: Env, issuer_address: Address`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_active_issuer

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_decommissioned

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_event_schema_supported

- Parameters: `_env: Env, version: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_proposal_executed

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::is_upgrade_allowed

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::keepalive_address_issuer

- Parameters: `env: Env, issuer_address: Address`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::keepalive_instance

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::keepalive_issuer

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::keepalive_revocation_tombstone

- Parameters: `env: Env, issuer_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::mark_signing_key_compromised

- Parameters: `env: Env, issuer_id: BytesN<32>, key_hash: BytesN<32>, algorithm: u32, reason_hash: BytesN<32>,`
- Result: `Result<CompromisedSigningKeyRecord, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::migrate

- Parameters: `env: Env, active_issuer_count: u32`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::nominate_admin

- Parameters: `env: Env, new_admin: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::nominate_successor

- Parameters: `env: Env, proposal_id: BytesN<32>, successor: Address,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::propose_issuer_signing_key

- Parameters: `env: Env, issuer_id: BytesN<32>, key_hash: BytesN<32>, algorithm: u32,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::reactivate_issuer

- Parameters: `env: Env, proposal_id: BytesN<32>, issuer_id_hash: BytesN<32>, reason_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::record_signing_key_compromise

- Parameters: `env: Env, issuer_id: BytesN<32>, key_hash: BytesN<32>, algorithm: u32,`
- Result: `Result<SigningKeyLifecycleRecord, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::refresh_instance_ttl

- Parameters: `env: Env`
- Result: `Result<TtlStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::register_issuer

- Parameters: `env: Env, issuer_id_hash: BytesN<32>, issuer_address: Address, metadata_hash: BytesN<32>, provenance_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::remove_governance_role

- Parameters: `env: Env, role: GovernanceRole, address: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::resume_migration

- Parameters: `env: Env, checkpoint: MigrationCheckpoint,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::retire_issuer_signing_key

- Parameters: `env: Env, issuer_id: BytesN<32>,`
- Result: `Result<SigningKeyLifecycleRecord, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::revoke_issuer

- Parameters: `env: Env, proposal_id: BytesN<32>, issuer_id_hash: BytesN<32>, reason_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::revoke_upgrade

- Parameters: `env: Env, proposal_id: BytesN<32>, wasm_hash: BytesN<32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::revoke_upgrade_approval

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::rotate_issuer_address

- Parameters: `env: Env, issuer_id_hash: BytesN<32>, new_address: Address,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::schedule_issuer_assurance_downgrade

- Parameters: `env: Env, issuer_id: BytesN<32>, commitment_version: u32, target_assurance_level: u32, effective_ledger: u32,`
- Result: `Result<PendingIssuerAssuranceDowngrade, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_assurance_downgrade_cooldown

- Parameters: `env: Env, cooldown_ledgers: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_deployment_domain

- Parameters: `env: Env, deployment_domain: BytesN<32>,`
- Result: `Result<DeploymentIdentity, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_issuer_assurance_level

- Parameters: `env: Env, issuer_id: BytesN<32>, commitment_version: u32, assurance_level: u32,`
- Result: `Result<IssuerAssuranceLevelCommitment, IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_issuer_metadata_commitment

- Parameters: `env: Env, issuer_id_hash: BytesN<32>, metadata_hash: BytesN<32>, metadata_uri_hash: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_issuer_policy_commitments

- Parameters: `env: Env, issuer_id: BytesN<32>, commitments: IssuerPolicyCommitments,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_max_active_issuers

- Parameters: `env: Env, new_max: u32, allow_below_usage: bool,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_reactivation_cooldown

- Parameters: `env: Env, cooldown_seconds: u64`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_role_activation_delay

- Parameters: `env: Env, role: GovernanceRole, delay_ledgers: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::set_successor_activation_delay

- Parameters: `env: Env, delay: u32`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::suspend_issuer

- Parameters: `env: Env, proposal_id: BytesN<32>, issuer_id_hash: BytesN<32>, reason_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::suspend_issuer_by_role

- Parameters: `env: Env, proposal_id: BytesN<32>, issuer_id_hash: BytesN<32>, reason_commitment: BytesN<32>, actor: Address,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::suspend_issuers

- Parameters: `env: Env, issuer_id_hashes: Vec<BytesN<32>>, incident_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::suspend_issuers

- Parameters: `env: Env, issuer_id_hashes: Vec<BytesN<32>>, incident_commitment: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::update_issuer

- Parameters: `env: Env, issuer_id_hash: BytesN<32>, metadata_hash: BytesN<32>,`
- Result: `Result<(), IssuerError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## issuer-registry::upgrade_contract

- Parameters: `env: Env, wasm_hash: BytesN<32>, new_version: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/issuer-registry/src/lib.rs`

## proof-registry::accept_admin

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::accepted_issuer_registry_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::accepted_protocol_config_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::acknowledge_activation

- Parameters: `env: Env, proof_id_hash: BytesN<32>, activator: Address,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::acknowledge_pause

- Parameters: `env: Env, scope: PauseScope, acknowledgement_hash: BytesN<32>, actor: Address,`
- Result: `Result<PauseAcknowledgementRecord, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::activate_successor

- Parameters: `env: Env`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::admin_revoke_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::admin_revoke_proof_at_policy

- Parameters: `env: Env, proof_id_hash: BytesN<32>, expected_policy_version: u32,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::admin_revoke_proofs_batch

- Parameters: `env: Env, proof_id_hashes: Vec<BytesN<32>>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::advance_migration

- Parameters: `env: Env, expected_cursor: u32, processed_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::approve_upgrade

- Parameters: `env: Env, wasm_hash: BytesN<32>, new_version: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::archive_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::authorize_proof_expiry_extension

- Parameters: `env: Env, proof_id_hash: BytesN<32>, expected_expires_at: u64, new_expires_at: u64, reason_code: u32,`
- Result: `Result<ProofExpiryExtension, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::authorize_subject_actor

- Parameters: `env: Env, proof_id_hash: BytesN<32>, actor: Address,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::begin_decommission_grace

- Parameters: `env: Env, grace_ledgers: u32,`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::begin_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::begin_migration

- Parameters: `env: Env, target_contract_version: u32, total_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::bind_participant_commitment

- Parameters: `env: Env, participant: Address, commitment: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::bound_issuer_registry_version

- Parameters: `env: Env`
- Result: `Result<InterfaceVersion, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::bound_protocol_config_version

- Parameters: `env: Env`
- Result: `Result<InterfaceVersion, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::cancel_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: clears pending admin nomination state only when a `Pending` nomination exists.
- Event effect: emits `AdminTransferCancelled` on successful cancel only.
- Failure atomicity: Soroban invocation rollback; no state/event mutation on failure.
- Deterministic errors: `NotFound` when no nomination exists or on replay after successful cancellation; `AdminNominationExpired` when nomination is expired (use `cleanup_expired_admin_transfer`).
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::cancel_successor_nomination

- Parameters: `env: Env`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::cleanup_expired_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::commit_disclosure_consent

- Parameters: `env: Env, proof_id_hash: BytesN<32>, policy_hash: BytesN<32>, receipt_version: u32, receipt_hash: BytesN<32>,`
- Result: `Result<BytesN<32>, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::commit_disclosure_consent

- Parameters: `env: Env, proof_id_hash: BytesN<32>, policy_hash: BytesN<32>, receipt_version: u32, receipt_hash: BytesN<32>,`
- Result: `Result<BytesN<32>, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::commit_disclosure_consent

- Parameters: `env: Env, proof_id_hash: BytesN<32>, policy_hash: BytesN<32>, receipt_version: u32, receipt_hash: BytesN<32>,`
- Result: `Result<BytesN<32>, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::commit_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventAccumulatorCheckpoint, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::commit_evidence_bundle

- Parameters: `env: Env, proof_id_hash: BytesN<32>, bundle: EvidenceBundleCommitment,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::complete_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::event_schema_bounds

- Parameters: `_env: Env`
- Result: `EventSchemaBounds`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::event_schema_version

- Parameters: `_env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::finalize_decommission

- Parameters: `env: Env`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_activation_acknowledgement

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<ActivationAcknowledgement, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_activation_blocker

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<Option<ActivationBlocker>, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_admin

- Parameters: `env: Env`
- Result: `Result<Address, ContractError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_admin_transfer_status

- Parameters: `env: Env`
- Result: `AdminTransferStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_archived_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<ArchivedProofRecord, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_authority_policy_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_build_features

- Parameters: `_env: Env`
- Result: `BuildFeatures`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_capabilities

- Parameters: `env: Env`
- Result: `ContractCapabilities`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_capacity_envelope

- Parameters: `env: Env`
- Result: `CapacityEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_checkpoint_envelope

- Parameters: `env: Env`
- Result: `Result<CheckpointEnvelope, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_committed_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Option<EventAccumulatorCheckpoint>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_config_digest

- Parameters: `env: Env`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_config_digest_version

- Parameters: ``
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_consent_withdrawal

- Parameters: `env: Env, sequence: u64`
- Result: `Option<ConsentWithdrawalRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_consent_withdrawal_count

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_consent_withdrawals

- Parameters: `env: Env, from_sequence: u64, limit: u32,`
- Result: `Result<Vec<ConsentWithdrawalRecord>, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_contract_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_decommission_state

- Parameters: `env: Env`
- Result: `DecommissionState`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_deployment_identity

- Parameters: `env: Env`
- Result: `Option<DeploymentIdentity>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dispute

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<DisputeRecord, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dispute_filing_eligibility

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<DisputeFilingEligibility, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_dispute_resolver_commitment

- Parameters: `env: Env, resolver: Address`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_error_catalog_version

- Parameters: `_env: Env`
- Result: `ErrorCatalogDescriptor`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventAccumulatorCheckpoint, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_event_sequence_range

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventSequenceRange, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_genesis

- Parameters: `env: Env`
- Result: `Result<GenesisRecord, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_history_envelope

- Parameters: `env: Env`
- Result: `HistoryEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_instance_ttl_status

- Parameters: `env: Env`
- Result: `TtlStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_issuer_proof_usage

- Parameters: `env: Env, issuer: Address`
- Result: `(u32, u32, u32, u32)`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_issuer_registry

- Parameters: `env: Env`
- Result: `Result<Address, ContractError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_latest_batch_commitment

- Parameters: `env: Env`
- Result: `Option<BatchCommitment>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_latest_upgrade_receipt

- Parameters: `env: Env`
- Result: `Option<UpgradeReceipt>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_migration_checkpoint

- Parameters: `env: Env`
- Result: `Option<MigrationCheckpoint>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_migration_status

- Parameters: `env: Env`
- Result: `Option<MigrationStatus>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_nonce_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_pause_acknowledgement

- Parameters: `env: Env, acknowledgement_hash: BytesN<32>,`
- Result: `Option<PauseAcknowledgementRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_pause_acknowledgements

- Parameters: `env: Env, cursor: u32, limit: u32,`
- Result: `Result<Vec<PauseAcknowledgementRecord>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<ProofRecord, ProofError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_evidence_bundle

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<Option<EvidenceBundleCommitment>, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_expiry_extension

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Option<ProofExpiryExtension>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_payload

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<ProofPayloadRecord, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_policy_versions

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<ProofPolicyVersions, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_subject_nullifier

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<SubjectNullifier, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_ttl_status

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `TtlStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_validity

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `ProofValidity`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_proof_validity_details

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<ProofValidityDetails, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_protocol_config

- Parameters: `env: Env`
- Result: `Result<Address, ContractError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_registry_epoch

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_resolver_conflict

- Parameters: `env: Env, proof_id_hash: BytesN<32>, resolver: Address,`
- Result: `Result<Option<ConflictRole>, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_revocation_authority

- Parameters: `env: Env, proof_id_hash: BytesN<32>,`
- Result: `Result<RevocationAuthority, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_schema_rate_limit_usage

- Parameters: `env: Env, schema: u32,`
- Result: `Result<SchemaRateLimitUsage, ProofError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_signed_intent_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_storage_layout

- Parameters: `env: Env`
- Result: `StorageLayoutStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_successor

- Parameters: `env: Env`
- Result: `Option<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_successor_activation_delay

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_successor_status

- Parameters: `env: Env`
- Result: `SuccessorStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_successors

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `soroban_sdk::Vec<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_upgrade_approval_metadata

- Parameters: `env: Env, target_hash: BytesN<32>`
- Result: `ApprovalQuery`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_upgrade_history

- Parameters: `env: Env, start: u32, limit: u32`
- Result: `Vec<UpgradeHistoryRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_upgrade_history_count

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::get_upgrade_precondition

- Parameters: `env: Env`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::has_capability

- Parameters: `_env: Env, capability: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::has_consent_receipt_commitment

- Parameters: `env: Env, commitment_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::has_consent_receipt_commitment

- Parameters: `env: Env, commitment_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::has_consent_receipt_commitment

- Parameters: `env: Env, commitment_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::initialize

- Parameters: `env: Env, admin: Address, issuer_registry: Address, protocol_config: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::initialize_in_domain

- Parameters: `env: Env, admin: Address, issuer_registry: Address, protocol_config: Address, deployment_domain: BytesN<32>,`
- Result: `Result<DeploymentIdentity, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::interface_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::interface_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_activation_delegate

- Parameters: `env: Env, issuer: Address, delegate: Address`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_active_address

- Parameters: `_env: Env, _issuer_address: Address`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_active_address

- Parameters: `_env: Env, _issuer_address: Address`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_archived

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_consent_withdrawn

- Parameters: `env: Env, proof_id_hash: BytesN<32>, policy_hash: BytesN<32>,`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_decommissioned

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_event_schema_supported

- Parameters: `_env: Env, version: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_pause_acknowledger

- Parameters: `env: Env, address: Address`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_paused

- Parameters: `_env: Env`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_paused

- Parameters: `_env: Env`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_revoked

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_schema_version_approved

- Parameters: `_env: Env, _version: u32`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_schema_version_approved

- Parameters: `_env: Env, _version: u32`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_upgrade_allowed

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::is_valid_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::keepalive_instance

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::keepalive_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::nominate_admin

- Parameters: `env: Env, new_admin: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::nominate_successor

- Parameters: `env: Env, successor: Address`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::open_dispute

- Parameters: `env: Env, proof_id_hash: BytesN<32>, disputant: Address, evidence_commitment: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::pause_scope

- Parameters: `env: Env, scope: PauseScope`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::preflight_register_proofs_batch

- Parameters: `env: Env, entries: Vec<ProofRegistrationInput>,`
- Result: `Result<BatchValidationResult, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::preflight_revoke_proofs_batch

- Parameters: `env: Env, proof_id_hashes: Vec<BytesN<32>>,`
- Result: `BatchValidationResult`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::proof_validity

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `ProofValidity`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::refresh_instance_ttl

- Parameters: `env: Env`
- Result: `Result<TtlStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_dispute_resolver

- Parameters: `env: Env, resolver: Address, commitment: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, predecessor_id_hash: Option<BytesN<32>>, proof_type: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_typed

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, proof_type: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_typed_payload

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, proof_type: BytesN<32>, payload: Bytes,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_activation

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, activates_at: u64,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_nullifier

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, predecessor_id_hash: Option<BytesN<32>>, proof_type: BytesN<32>, nullifier: SubjectNullifier,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_payload

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, payload: Bytes,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_predecessor

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, predecessor_id_hash: Option<BytesN<32>>, proof_type: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_type_identifier

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, proof_type: BytesN<32>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_type_identifier

- Parameters: `&self, proof_id_hash: &BytesN<32>, commitment_hash: &BytesN<32>, issuer_address: &Address, schema_version: &u32, expires_at: &u64, proof_type: &BytesN<32>,`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_type_identifier_and_payload

- Parameters: `env: Env, proof_id_hash: BytesN<32>, commitment_hash: BytesN<32>, issuer_address: Address, schema_version: u32, expires_at: u64, proof_type: BytesN<32>, payload: Bytes,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proof_with_type_identifier_and_payload

- Parameters: `&self, proof_id_hash: &BytesN<32>, commitment_hash: &BytesN<32>, issuer_address: &Address, schema_version: &u32, expires_at: &u64, _proof_type: &BytesN<32>, payload: &Bytes,`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::register_proofs_batch

- Parameters: `env: Env, entries: Vec<ProofRegistrationInput>, issuer_address: Address,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::reject_dispute

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::reject_dispute_as

- Parameters: `env: Env, proof_id_hash: BytesN<32>, resolver: Address,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::remove_dispute_resolver

- Parameters: `env: Env, resolver: Address`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::resolve_dispute

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::resolve_dispute_as

- Parameters: `env: Env, proof_id_hash: BytesN<32>, resolver: Address,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::resume_migration

- Parameters: `env: Env, checkpoint: MigrationCheckpoint,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::revoke_proof

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::revoke_proof_at_policy

- Parameters: `env: Env, proof_id_hash: BytesN<32>, expected_policy_version: u32,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::revoke_proofs_batch

- Parameters: `env: Env, proof_id_hashes: Vec<BytesN<32>>,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::revoke_upgrade

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::revoke_upgrade_approval

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_activation_delegate

- Parameters: `env: Env, issuer: Address, delegate: Address, enabled: bool,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_authority_policy_version

- Parameters: `env: Env, new_version: u32`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_dependencies

- Parameters: `env: Env, dependencies: Vec<Address>`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_deployment_domain

- Parameters: `env: Env, deployment_domain: BytesN<32>,`
- Result: `Result<DeploymentIdentity, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_issuer_proof_caps

- Parameters: `env: Env, issuer: Address, max_active: u32, max_lifetime: u32,`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_issuer_registry

- Parameters: `env: Env, new_issuer_registry: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_pause_acknowledger

- Parameters: `env: Env, address: Address, enabled: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_protocol_config

- Parameters: `env: Env, new_protocol_config: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::set_successor_activation_delay

- Parameters: `env: Env, delay: u32`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::try_register_proof_with_type_identifier

- Parameters: `&self, proof_id_hash: &BytesN<32>, commitment_hash: &BytesN<32>, issuer_address: &Address, schema_version: &u32, expires_at: &u64, proof_type: &BytesN<32>,`
- Result: `Result< Result<(), soroban_sdk::ConversionError>, Result<ProofError, soroban_sdk::InvokeError>, >`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::try_register_proof_with_type_identifier_and_payload

- Parameters: `&self, proof_id_hash: &BytesN<32>, commitment_hash: &BytesN<32>, issuer_address: &Address, schema_version: &u32, expires_at: &u64, _proof_type: &BytesN<32>, payload: &Bytes,`
- Result: `Result< Result<(), soroban_sdk::ConversionError>, Result<ProofError, soroban_sdk::InvokeError>, >`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::unpause_scope

- Parameters: `env: Env, scope: PauseScope`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::upgrade_contract

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::withdraw_disclosure_consent

- Parameters: `env: Env, proof_id_hash: BytesN<32>, policy_hash: BytesN<32>, expected_sequence: u64, reason_code: u32, withdrawal_hash: BytesN<32>,`
- Result: `Result<ConsentWithdrawalRecord, ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## proof-registry::withdraw_dispute

- Parameters: `env: Env, proof_id_hash: BytesN<32>`
- Result: `Result<(), ProofError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/proof-registry/src/lib.rs`

## protocol-config::accept_admin

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::acknowledge_pause

- Parameters: `env: Env, scope: PauseScope, acknowledgement_hash: BytesN<32>, actor: Address,`
- Result: `Result<PauseAcknowledgementRecord, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::activate_guardian_rotation

- Parameters: `env: Env`
- Result: `Result<EmergencyFastTrackPolicy, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::activate_hash_algorithm

- Parameters: `env: Env, algorithm_id: u32`
- Result: `Result<(), ProtocolConfigError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::activate_successor

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::advance_migration

- Parameters: `env: Env, expected_cursor: u32, processed_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approval_eligibility

- Parameters: `env: Env, proposal_id: BytesN<32>, signer: Address,`
- Result: `GovernanceApprovalEligibility`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_critical_action

- Parameters: `env: Env, proposal_id: BytesN<32>, signer: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_emergency_action

- Parameters: `env: Env, proposal_id: BytesN<32>, guardian: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_hash_algorithm

- Parameters: `env: Env, algorithm_id: u32`
- Result: `Result<(), ProtocolConfigError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_multi_action

- Parameters: `env: Env, proposal_id: BytesN<32>, signer: Address,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_proof_type

- Parameters: `env: Env, proof_type: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_schema_at

- Parameters: `env: Env, version: u32, activates_at: u64,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_schema_version

- Parameters: `env: Env, version: u32`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_schema_with_predecessor

- Parameters: `env: Env, version: u32, predecessor: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_upgrade

- Parameters: `env: Env, wasm_hash: BytesN<32>, new_version: u32`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::approve_upgrade_with_source_attestation

- Parameters: `env: Env, wasm_hash: BytesN<32>, new_version: u32, source_attestation_hash: BytesN<32>,`
- Result: `Result<UpgradeSourceAttestation, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::begin_decommission_grace

- Parameters: `env: Env, grace_ledgers: u32,`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::begin_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::begin_migration

- Parameters: `env: Env, target_contract_version: u32, total_items: u32,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::can_create_commitment

- Parameters: `env: Env, algorithm_id: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::can_verify_commitment

- Parameters: `env: Env, algorithm_id: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cancel_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: clears pending admin nomination state only when a `Pending` nomination exists.
- Event effect: emits `AdminTransferCancelled` on successful cancel only.
- Failure atomicity: Soroban invocation rollback; no state/event mutation on failure.
- Deterministic errors: `NotFound` when no nomination exists or on replay after successful cancellation; `AdminNominationExpired` when nomination is expired (use `cleanup_expired_admin_transfer`).
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cancel_critical_action

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cancel_emergency_action

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cancel_multi_action

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cancel_successor_nomination

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::check_hash_algorithm

- Parameters: `env: Env, algorithm_id: u32, for_creation: bool,`
- Result: `Result<(), ProtocolConfigError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::cleanup_expired_admin_transfer

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::commit_build_provenance_root

- Parameters: `env: Env, source_revision: BytesN<32>, build_recipe: BytesN<32>, toolchain: BytesN<32>, artifact_hash: BytesN<32>,`
- Result: `Result<BuildProvenanceRoot, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::commit_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventAccumulatorCheckpoint, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::complete_layout_migration

- Parameters: `env: Env, target_layout: u32,`
- Result: `Result<StorageLayoutStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::deprecate_hash_algorithm

- Parameters: `env: Env, algorithm_id: u32,`
- Result: `Result<(), ProtocolConfigError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::deprecate_proof_type

- Parameters: `env: Env, proof_type: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::deprecate_schema_to

- Parameters: `env: Env, deprecated_version: u32, replacement_version: u32, compatibility: SchemaCompatibility,`
- Result: `Result<SchemaReplacementPointer, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::deprecate_schema_version

- Parameters: `env: Env, version: u32`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::derive_contract_call_receipt_digest

- Parameters: `env: Env, caller: Address, operation: Symbol, arguments_commitment: BytesN<32>, result_code: u32, events_root: BytesN<32>, state_revision: u64,`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::derive_critical_action_id

- Parameters: `env: Env, action: CriticalAction, nonce: u32`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::event_schema_bounds

- Parameters: `_env: Env`
- Result: `EventSchemaBounds`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::event_schema_version

- Parameters: `_env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::execute_critical_action

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::execute_emergency_action

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::execute_multi_action

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::expire_emergency_authorization

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::finalize_decommission

- Parameters: `env: Env`
- Result: `Result<DecommissionState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_admin

- Parameters: `env: Env`
- Result: `Result<Address, ContractError>`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_admin_transfer_status

- Parameters: `env: Env`
- Result: `AdminTransferStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_approver_snapshot

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<GovernanceApproverSnapshot>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_build_features

- Parameters: `_env: Env`
- Result: `BuildFeatures`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_build_provenance_commitment

- Parameters: `env: Env`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_build_provenance_root

- Parameters: `env: Env`
- Result: `Option<BuildProvenanceRoot>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_capabilities

- Parameters: `env: Env`
- Result: `ContractCapabilities`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_capacity_envelope

- Parameters: `env: Env`
- Result: `CapacityEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_checkpoint_envelope

- Parameters: `env: Env`
- Result: `Result<CheckpointEnvelope, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_committed_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Option<EventAccumulatorCheckpoint>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_config_digest

- Parameters: `env: Env`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_config_digest_version

- Parameters: ``
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_config_history

- Parameters: `env: Env, cursor: u32, limit: u32`
- Result: `Vec<ConfigChangeSummary>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_config_history_cursor

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_config_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_contract_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_critical_action_domain

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<GovernanceActionDomain>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_critical_action_policy

- Parameters: `env: Env`
- Result: `CriticalActionPolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_critical_action_proposal

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<CriticalActionProposal>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_critical_action_snapshot

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<GovernanceApprovalSnapshot>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_critical_policy_version

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_decommission_state

- Parameters: `env: Env`
- Result: `DecommissionState`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_dependencies

- Parameters: `env: Env`
- Result: `Vec<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_deployment_identity

- Parameters: `env: Env`
- Result: `Option<DeploymentIdentity>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_dispute_filing_policy

- Parameters: `env: Env`
- Result: `DisputeFilingPolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_distinct_approval_count

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_emergency_policy

- Parameters: `env: Env`
- Result: `EmergencyFastTrackPolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_emergency_proposal

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<EmergencyActionProposal>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_error_catalog_version

- Parameters: `_env: Env`
- Result: `ErrorCatalogDescriptor`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_event_accumulator_checkpoint

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventAccumulatorCheckpoint, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_event_sequence_range

- Parameters: `env: Env, domain: EventDomain,`
- Result: `Result<EventSequenceRange, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_genesis

- Parameters: `env: Env`
- Result: `Result<GenesisRecord, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_governance_proposal_count

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_governance_proposals

- Parameters: `env: Env, cursor: u32, limit: u32,`
- Result: `Result<Vec<GovernanceProposalSummary>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_governance_proposals_page

- Parameters: `env: Env, cursor: u32, limit: u32,`
- Result: `Result<(Vec<GovernanceProposalSummary>, u32, bool), ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_governance_receipt

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<GovernanceExecutionReceipt>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_guardian_rotation

- Parameters: `env: Env`
- Result: `Option<GuardianRotationState>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_hash_algorithm

- Parameters: `env: Env, algorithm_id: u32`
- Result: `Option<HashAlgorithmRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_history_envelope

- Parameters: `env: Env`
- Result: `HistoryEnvelope`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_history_retention

- Parameters: `env: Env, kind: HistoryKind`
- Result: `HistoryRetention`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_latest_governance_receipt

- Parameters: `env: Env`
- Result: `Option<GovernanceExecutionReceipt>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_migration_checkpoint

- Parameters: `env: Env`
- Result: `Option<MigrationCheckpoint>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_migration_status

- Parameters: `env: Env`
- Result: `Option<MigrationStatus>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_min_schema_activation_notice

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_multi_action_proposal

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<MultiActionProposal>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_nonce_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `NonceDomainPolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_nullifier_domain_versions

- Parameters: `env: Env`
- Result: `Vec<u32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_pause_acknowledgement

- Parameters: `env: Env, acknowledgement_hash: BytesN<32>,`
- Result: `Option<PauseAcknowledgementRecord>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_pause_acknowledgements

- Parameters: `env: Env, cursor: u32, limit: u32,`
- Result: `Result<Vec<PauseAcknowledgementRecord>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_paused_capabilities

- Parameters: `env: Env`
- Result: `PausedCapabilityBitmap`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_policy_envelope

- Parameters: `env: Env, version: u32`
- Result: `Result<PolicyEnvelope, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_privileged_action_sequence

- Parameters: `env: Env, domain: Symbol`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_activation_notice

- Parameters: `env: Env, version: u32`
- Result: `Option<SchemaActivationNotice>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_activation_state

- Parameters: `env: Env, version: u32`
- Result: `SchemaActivationState`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_approval_quorum_snapshot

- Parameters: `env: Env, proposal_id: BytesN<32>,`
- Result: `Option<GovernanceApprovalSnapshot>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_lifecycle

- Parameters: `env: Env, version: u32`
- Result: `SchemaLifecyclePolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_lineage

- Parameters: `env: Env, version: u32`
- Result: `Vec<u32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_payload_limit

- Parameters: `env: Env, version: u32`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_policy

- Parameters: `env: Env, version: u32`
- Result: `SchemaPolicy`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_policy_digest

- Parameters: `env: Env, version: u32,`
- Result: `Result<SchemaPolicyDigest, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_policy_digest_version

- Parameters: ``
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_predecessor

- Parameters: `env: Env, version: u32`
- Result: `Option<u32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_rate_limit

- Parameters: `env: Env, version: u32`
- Result: `SchemaRateLimit`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_replacement

- Parameters: `env: Env, deprecated_version: u32,`
- Result: `Option<SchemaReplacementPointer>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_replacement_chain

- Parameters: `env: Env, version: u32`
- Result: `Vec<u32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_schema_statuses

- Parameters: `env: Env, versions: Vec<u32>,`
- Result: `Result<Vec<SchemaStatusResult>, ContractError>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_signature_scheme_registry

- Parameters: `env: Env,`
- Result: `(Vec<SignatureSchemeRegistryVersion>, CanonicalSignatureConfig)`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_signed_intent_domain

- Parameters: `env: Env, operation: Symbol`
- Result: `BytesN<32>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_storage_layout

- Parameters: `env: Env`
- Result: `StorageLayoutStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_successor

- Parameters: `env: Env`
- Result: `Option<Address>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_successor_activation_delay

- Parameters: `env: Env`
- Result: `u32`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_successor_epoch

- Parameters: `env: Env`
- Result: `u64`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_successor_status

- Parameters: `env: Env`
- Result: `SuccessorStatus`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_upgrade_precondition

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `Option<BytesN<32>>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::get_upgrade_source_attestation

- Parameters: `env: Env, wasm_hash: BytesN<32>,`
- Result: `Option<UpgradeSourceAttestation>`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::has_capability

- Parameters: `_env: Env, capability: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::initialize

- Parameters: `env: Env, admin: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::interface_version

- Parameters: `_env: Env`
- Result: `InterfaceVersion`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_algorithm_supported

- Parameters: `env: Env, algorithm: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_canonical_signature

- Parameters: `env: Env, signature: Bytes`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_decommissioned

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_emergency_authorization_expired

- Parameters: `env: Env, proposal_id: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_event_schema_supported

- Parameters: `_env: Env, version: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_nonce_in_window

- Parameters: `nonce: u64, next_nonce: u64, window_size: u64`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_nullifier_domain_supported

- Parameters: `env: Env, domain_version: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_pause_acknowledger

- Parameters: `env: Env, address: Address`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_paused

- Parameters: `env: Env`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_proof_type_approved

- Parameters: `env: Env, proof_type: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_schema_version_approved

- Parameters: `env: Env, version: u32`
- Result: `bool`
- Authorization: none
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_scope_paused

- Parameters: `env: Env, scope: PauseScope`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_upgrade_allowed

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::is_upgrade_attestation_bound

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: read-only
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::keepalive_instance

- Parameters: `env: Env`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::keepalive_proof_type

- Parameters: `env: Env, proof_type: BytesN<32>`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::keepalive_schema_version

- Parameters: `env: Env, version: u32`
- Result: `bool`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::next_privileged_action_sequence

- Parameters: `env: Env, domain: Symbol,`
- Result: `Result<u64, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::nominate_admin

- Parameters: `env: Env, new_admin: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::nominate_successor

- Parameters: `env: Env, successor: Address`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::pause

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::propose_critical_action

- Parameters: `env: Env, action: CriticalAction,`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::propose_emergency_action

- Parameters: `env: Env, action: EmergencyAction, reason_commitment: BytesN<32>, expires_at: u32, proposer: Address,`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::propose_multi_action

- Parameters: `env: Env, batch: MultiActionBatch,`
- Result: `Result<BytesN<32>, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::purge_expired_emergency_authorizations

- Parameters: `env: Env, proposal_ids: Vec<BytesN<32>>,`
- Result: `Result<u32, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::resume_migration

- Parameters: `env: Env, checkpoint: MigrationCheckpoint,`
- Result: `Result<MigrationStatus, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::revoke_upgrade

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::schedule_guardian_rotation

- Parameters: `env: Env, guardians: Vec<Address>, threshold: u32, delay_ledgers: u32,`
- Result: `Result<GuardianRotationState, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_commitment_algorithm

- Parameters: `env: Env, algorithm: u32, supported: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_critical_action_policy

- Parameters: `env: Env, policy: CriticalActionPolicy,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_deployment_domain

- Parameters: `env: Env, deployment_domain: BytesN<32>,`
- Result: `Result<DeploymentIdentity, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_dispute_filing_policy

- Parameters: `env: Env, policy: DisputeFilingPolicy,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_emergency_policy

- Parameters: `env: Env, policy: EmergencyFastTrackPolicy,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_history_retention

- Parameters: `env: Env, kind: HistoryKind, max_entries: u32, expected_revision: u32,`
- Result: `Result<HistoryRetention, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_min_schema_activation_notice

- Parameters: `env: Env, minimum_notice_seconds: u64,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_nullifier_domain_version

- Parameters: `env: Env, domain_version: u32, supported: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_pause_acknowledger

- Parameters: `env: Env, address: Address, enabled: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_schema_evidence_bundle_policy

- Parameters: `env: Env, version: u32, enabled: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_schema_payload_limit

- Parameters: `env: Env, version: u32, max_size: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_schema_policy

- Parameters: `env: Env, version: u32, proof_types: Vec<u32>, max_validity_seconds: u64,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_schema_rate_limit

- Parameters: `env: Env, version: u32, max_registrations: u32, window_ledgers: u32,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_scoped_pause

- Parameters: `env: Env, scope: PauseScope, paused: bool,`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::set_successor_activation_delay

- Parameters: `env: Env, delay: u32`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::timelock_for_change

- Parameters: `base_delay: u32, risk_increasing: bool`
- Result: `u32`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::unpause

- Parameters: `env: Env`
- Result: `Result<(), ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::upgrade_contract

- Parameters: `env: Env, wasm_hash: BytesN<32>`
- Result: `()`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

## protocol-config::validate_upgrade_provenance

- Parameters: `env: Env, wasm_hash: BytesN<32>, source_attestation_hash: BytesN<32>,`
- Result: `Result<bool, ContractError>`
- Authorization: current admin
- Storage effect: documented in lifecycle specification
- Event effect: none unless documented in lifecycle specification
- Failure atomicity: Soroban invocation rollback
- Source: `contracts/protocol-config/src/lib.rs`

<!-- END GENERATED -->
