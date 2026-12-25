# Harden Dispute Resolution and Governance Snapshots

## Summary

This PR strengthens dispute resolution, evidence commitment integrity, governance approval snapshots, and distinct approver validation across the EarnProof contracts workspace.

The implementation follows existing contract patterns, preserves backward compatibility, and keeps changes focused on production readiness.

## Changes

### 1. Deterministic Dispute Resolver Conflicts (#440)

- Establish deterministic conflict classification and precedence.
- Preserve participant identity across resolver address rotation.
- Prevent conflicted participants and subject-authorized actors from resolving disputes.
- Preserve resolver registration and authorization requirements.
- Add regression coverage for conflicting identities and concurrent dispute transitions.

### 2. Canonical Dispute Evidence Digests (#441)

- Strengthen canonical evidence commitment validation.
- Preserve explicit commitment versioning and algorithm compatibility.
- Reject unsupported, malformed, and zero-value commitments.
- Prevent duplicate evidence commitment submissions.
- Add deterministic digest and compatibility fixtures using synthetic data only.

### 3. Approval Snapshot TTL Extension (#442)

- Verify approval snapshot and approver snapshot retention.
- Ensure proposal and snapshot expiration behavior is consistent.
- Cover TTL extension and exact-boundary scenarios.
- Preserve existing governance proposal lifecycle semantics.

### 4. Distinct Governance Approvers (#443)

- Enforce distinct governance approver identities.
- Prevent duplicate signer entries from affecting approval thresholds.
- Preserve signer assignment version checks.
- Ensure approval eligibility remains deterministic following governance policy changes.

## Compatibility and Security

- Preserve existing Soroban contract interfaces wherever possible.
- Maintain existing storage and migration compatibility.
- Preserve authorization requirements.
- Reject invalid, stale, unauthorized, and replayed operations.
- Use deterministic synthetic fixtures.
- Do not include secrets, wallet material, private proof data, or production credentials.

## Validation

The following checks must pass before merge.

| Validation | Result |
|---|---|
| `cargo fmt --all --check` | Pending |
| `cargo clippy --workspace --all-targets` | Pending |
| `cargo clippy --all-targets --all-features -- -D warnings` | Pending |
| `cargo test --workspace` | Pending |
| `cargo test --doc --workspace` | Pending |
| `cargo build --workspace` | Pending |
| Relevant fuzz targets | Pending |
| Documentation validation | Pending |

Exact command output and any relevant fuzz execution results will be included after validation.

## Related Issues

Closes #440

Closes #441

Closes #442

Closes #443
