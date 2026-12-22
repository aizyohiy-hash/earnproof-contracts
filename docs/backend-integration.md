# Backend Integration

This document lists the contract calls the EarnProof API should use when writing proof commitments, reading issuer status, and validating public proof state.

## Protocol Config

Contract responsibility:

- Store protocol administrator.
- Rotate the administrator through a governed nomination and acceptance flow with replacement cooldowns.
- Store pause state.
- Store approved schema versions.
- Expose a configuration version counter.

Backend reads:

```text
get_admin() -> Address
get_nominee() -> Address
is_paused() -> bool
is_schema_version_approved(version: u32) -> bool
get_config_version() -> u32
```

Backend writes:

```text
nominate_admin(new_admin: Address)
cancel_nomination()
accept_admin()
approve_schema_version(version: u32)
deprecate_schema_version(version: u32)
pause()
unpause()
```

Admin authorization is required for writes. `accept_admin` is invoked by the
nominee, not by the admin, and always resolves to the nominee stored at
acceptance time.

Nomination cooldown rules:

- Replacing a pending nomination with a different nominee is rejected until
  `ADMIN_NOMINATION_COOLDOWN_LEDGERS` (5,760 ledgers, about 8 hours) have
  elapsed since the pending nomination was recorded. The boundary is
  inclusive: a replacement at exactly `nomination_sequence + cooldown`
  succeeds.
- Starting a nomination after a successful acceptance is rejected until the
  same cooldown has elapsed since the acceptance.
- A pending nomination can be accepted only while
  `ledger.sequence() <= nomination_sequence + ADMIN_NOMINATION_EXPIRY_LEDGERS`
  (17,280 ledgers, about 24 hours).
- `cancel_nomination` is always available to the admin, regardless of any
  cooldown, and a replacement nomination may follow a cancellation
  immediately. This is the emergency path for a compromised nomination.

## Issuer Registry

Contract responsibility:

- Store approved issuer records.
- Store issuer status.
- Store public metadata hash.
- Rotate issuer wallet addresses.
- Rotate the administrator through the same governed nomination and acceptance flow as the protocol config contract.
- Resolve issuer records by ID hash or Stellar address.

Backend reads:

```text
get_issuer(issuer_id_hash: BytesN<32>) -> IssuerRecord
get_issuer_by_address(issuer_address: Address) -> IssuerRecord
is_active_issuer(issuer_id_hash: BytesN<32>) -> bool
is_active_address(issuer_address: Address) -> bool
get_admin() -> Address
get_nominee() -> Address
```

Backend writes:

```text
register_issuer(issuer_id_hash: BytesN<32>, issuer_address: Address, metadata_hash: BytesN<32>)
update_issuer(issuer_id_hash: BytesN<32>, metadata_hash: BytesN<32>)
suspend_issuer(issuer_id_hash: BytesN<32>)
reactivate_issuer(issuer_id_hash: BytesN<32>)
revoke_issuer(issuer_id_hash: BytesN<32>)
rotate_issuer_address(issuer_id_hash: BytesN<32>, new_address: Address)
nominate_admin(new_admin: Address)
cancel_nomination()
accept_admin()
```

Admin authorization is required for writes. `accept_admin` is invoked by the
nominee and applies the same cooldown and expiry rules as the protocol config
contract.

## Proof Registry

Contract responsibility:

- Store proof commitment records.
- Reject duplicate proof IDs.
- Reject expired proof registrations.
- Revoke proof records.
- Rotate the administrator through the same governed nomination and acceptance flow as the protocol config contract.
- Expose issuer registry and protocol config contract references.

Backend reads:

```text
get_proof(proof_id_hash: BytesN<32>) -> ProofRecord
is_valid_proof(proof_id_hash: BytesN<32>) -> bool
is_revoked(proof_id_hash: BytesN<32>) -> bool
get_issuer_registry() -> Address
get_protocol_config() -> Address
get_admin() -> Address
get_nominee() -> Address
```

Backend writes:

```text
register_proof(
  proof_id_hash: BytesN<32>,
  commitment_hash: BytesN<32>,
  issuer_address: Address,
  schema_version: u32,
  expires_at: u64
)
revoke_proof(proof_id_hash: BytesN<32>)
admin_revoke_proof(proof_id_hash: BytesN<32>)
nominate_admin(new_admin: Address)
cancel_nomination()
accept_admin()
```

Issuer authorization is required for normal proof registration and revocation. Admin authorization is required for administrative revocation and nomination writes. `accept_admin` is invoked by the nominee and applies the same cooldown and expiry rules as the protocol config contract.

## Hashing Rules

The backend should hash public identifiers before passing them to contracts:

```text
proof_id_hash = sha256(proof_id)
issuer_id_hash = sha256(issuer_id)
commitment_hash = sha256(canonical_credential_payload_without_signature)
metadata_hash = sha256(canonical_public_issuer_metadata)
```

## On-Chain Data Boundary

Do not send exact income, raw transaction lists, personal names, emails, or full wallet history to contracts. Store only hashes, status, schema version, issuer address, expiration, and timestamps.

For the complete list of every storage key, TTL policy, lifecycle event, and privacy boundary see the [Storage Model](./storage-model.md) reference.
