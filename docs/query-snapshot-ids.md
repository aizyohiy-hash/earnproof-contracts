# Query result snapshot identifiers

`earnproof_shared::query_snapshot` defines `QuerySnapshotId`, a deterministic
identifier that a contract can return alongside a query result.

## Bound fields

`commitment = SHA-256(XDR(snapshot_version, contract_tag, state_revision,
ledger_sequence, query_schema, domains))`

| Field | Meaning |
| --- | --- |
| `snapshot_version` | Encoding version (currently 1). Unknown versions are rejected. |
| `contract_tag` | Symbol identifying the emitting contract. |
| `state_revision` | Monotonic revision supplied by the contract; must increase on every change to a bound domain. |
| `ledger_sequence` | Ledger the result was read at. |
| `query_schema` | Version of the query result schema. |
| `domains` | Ordered storage domains covered (1 to 16). |

## Coverage

A snapshot covers ONLY the listed domains. It makes no claim about global
contract state. Domain order is part of the commitment; use a fixed order per
query schema.

## Failure semantics

`validate_snapshot` checks in this order, all deterministic:

1. `UnsupportedVersion`
2. `InvalidDomains` (empty or more than 16)
3. `CommitmentMismatch` (tampered fields)
4. `SchemaMismatch`
5. `Stale` (revision differs from current; replayed older snapshots land here)

Building a snapshot with zero or more than 16 domains returns `None`.
Building and validating are read-only and need no authorization; they never
mutate state, so concurrent calls within a ledger yield identical results.

## Compatibility

This is an additive shared-library primitive. Existing contract interfaces,
storage layouts and goldens are unchanged. Contracts adopting it must bump
their own interface version when exposing a snapshot query.
