//! Deterministic snapshot identifiers for query results.
//!
//! A [`QuerySnapshotId`] binds a query result to the exact state it was read
//! from: the contract state revision, the ledger sequence, the query schema
//! version, and an explicit list of storage domains. It deliberately does NOT
//! claim global contract state coverage: only the listed `domains` are bound.
//! Any change to a bound value changes the `commitment`.
//!
//! The commitment is the SHA-256 of the XDR encoding of
//! `(snapshot_version, contract_tag, state_revision, ledger_sequence,
//! query_schema, domains)`. Domains are bound in the order supplied; callers
//! must use a fixed order per query schema. See `docs/query-snapshot-ids.md`.

use soroban_sdk::{contracttype, xdr::ToXdr, BytesN, Env, Symbol, Vec};

/// Encoding version of [`QuerySnapshotId`] and its commitment preimage.
pub const QUERY_SNAPSHOT_VERSION: u32 = 1;

/// Maximum number of storage domains one snapshot may bind.
pub const MAX_SNAPSHOT_DOMAINS: u32 = 16;

/// Identifier of the state a query result was read from.
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct QuerySnapshotId {
    pub snapshot_version: u32,
    pub contract_tag: Symbol,
    pub state_revision: u64,
    pub ledger_sequence: u32,
    pub query_schema: u32,
    pub domains: Vec<Symbol>,
    pub commitment: BytesN<32>,
}

/// Reasons a snapshot is rejected by [`validate_snapshot`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SnapshotError {
    /// No storage domains were bound, or too many.
    InvalidDomains,
    /// Unknown snapshot version.
    UnsupportedVersion,
    /// Commitment does not recompute from the fields.
    CommitmentMismatch,
    /// State revision or ledger differs from the current state.
    Stale,
    /// Query schema differs from the one expected.
    SchemaMismatch,
}

fn compute(
    env: &Env,
    contract_tag: &Symbol,
    state_revision: u64,
    ledger_sequence: u32,
    query_schema: u32,
    domains: &Vec<Symbol>,
) -> BytesN<32> {
    let preimage = (
        QUERY_SNAPSHOT_VERSION,
        contract_tag.clone(),
        state_revision,
        ledger_sequence,
        query_schema,
        domains.clone(),
    )
        .to_xdr(env);
    env.crypto().sha256(&preimage).into()
}

/// Builds a snapshot id for the current ledger. Returns `None` when `domains`
/// is empty or exceeds [`MAX_SNAPSHOT_DOMAINS`].
pub fn build_snapshot_id(
    env: &Env,
    contract_tag: &Symbol,
    state_revision: u64,
    query_schema: u32,
    domains: &Vec<Symbol>,
) -> Option<QuerySnapshotId> {
    if domains.is_empty() || domains.len() > MAX_SNAPSHOT_DOMAINS {
        return None;
    }
    let ledger_sequence = env.ledger().sequence();
    let commitment = compute(
        env,
        contract_tag,
        state_revision,
        ledger_sequence,
        query_schema,
        domains,
    );
    Some(QuerySnapshotId {
        snapshot_version: QUERY_SNAPSHOT_VERSION,
        contract_tag: contract_tag.clone(),
        state_revision,
        ledger_sequence,
        query_schema,
        domains: domains.clone(),
        commitment,
    })
}

/// Consumer-side check of a snapshot against the current revision, ledger and
/// expected schema. Replays of an older snapshot are rejected as `Stale`.
pub fn validate_snapshot(
    env: &Env,
    snapshot: &QuerySnapshotId,
    current_revision: u64,
    expected_schema: u32,
) -> Result<(), SnapshotError> {
    if snapshot.snapshot_version != QUERY_SNAPSHOT_VERSION {
        return Err(SnapshotError::UnsupportedVersion);
    }
    if snapshot.domains.is_empty() || snapshot.domains.len() > MAX_SNAPSHOT_DOMAINS {
        return Err(SnapshotError::InvalidDomains);
    }
    let recomputed = compute(
        env,
        &snapshot.contract_tag,
        snapshot.state_revision,
        snapshot.ledger_sequence,
        snapshot.query_schema,
        &snapshot.domains,
    );
    if recomputed != snapshot.commitment {
        return Err(SnapshotError::CommitmentMismatch);
    }
    if snapshot.query_schema != expected_schema {
        return Err(SnapshotError::SchemaMismatch);
    }
    if snapshot.state_revision != current_revision {
        return Err(SnapshotError::Stale);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{symbol_short, testutils::Ledger, vec};

    fn tag() -> Symbol {
        symbol_short!("proof")
    }

    fn doms(env: &Env) -> Vec<Symbol> {
        vec![env, symbol_short!("proofs"), symbol_short!("issuers")]
    }

    #[test]
    fn deterministic_and_valid() {
        let env = Env::default();
        let d = doms(&env);
        let a = build_snapshot_id(&env, &tag(), 7, 1, &d).unwrap();
        let b = build_snapshot_id(&env, &tag(), 7, 1, &d).unwrap();
        assert_eq!(a, b);
        assert_eq!(a.snapshot_version, QUERY_SNAPSHOT_VERSION);
        assert_eq!(validate_snapshot(&env, &a, 7, 1), Ok(()));
    }

    #[test]
    fn each_bound_field_changes_commitment() {
        let env = Env::default();
        let d = doms(&env);
        let base = build_snapshot_id(&env, &tag(), 7, 1, &d).unwrap();
        let rev = build_snapshot_id(&env, &tag(), 8, 1, &d).unwrap();
        let schema = build_snapshot_id(&env, &tag(), 7, 2, &d).unwrap();
        let other_tag = build_snapshot_id(&env, &symbol_short!("config"), 7, 1, &d).unwrap();
        let fewer =
            build_snapshot_id(&env, &tag(), 7, 1, &vec![&env, symbol_short!("proofs")]).unwrap();
        let reordered = build_snapshot_id(
            &env,
            &tag(),
            7,
            1,
            &vec![&env, symbol_short!("issuers"), symbol_short!("proofs")],
        )
        .unwrap();
        for other in [rev, schema, other_tag, fewer, reordered] {
            assert_ne!(base.commitment, other.commitment);
        }
        env.ledger().with_mut(|l| l.sequence_number += 1);
        let later = build_snapshot_id(&env, &tag(), 7, 1, &d).unwrap();
        assert_ne!(base.commitment, later.commitment);
        assert_eq!(later.ledger_sequence, base.ledger_sequence + 1);
    }

    #[test]
    fn domain_count_boundaries() {
        let env = Env::default();
        assert!(build_snapshot_id(&env, &tag(), 0, 1, &Vec::new(&env)).is_none());
        let mut d = Vec::new(&env);
        for _ in 0..MAX_SNAPSHOT_DOMAINS {
            d.push_back(symbol_short!("d"));
        }
        assert!(build_snapshot_id(&env, &tag(), 0, 1, &d).is_some());
        d.push_back(symbol_short!("d"));
        assert!(build_snapshot_id(&env, &tag(), 0, 1, &d).is_none());
    }

    #[test]
    fn stale_replay_and_schema_rejected() {
        let env = Env::default();
        let s = build_snapshot_id(&env, &tag(), 7, 1, &doms(&env)).unwrap();
        assert_eq!(validate_snapshot(&env, &s, 8, 1), Err(SnapshotError::Stale));
        assert_eq!(validate_snapshot(&env, &s, 6, 1), Err(SnapshotError::Stale));
        assert_eq!(
            validate_snapshot(&env, &s, 7, 2),
            Err(SnapshotError::SchemaMismatch)
        );
    }

    #[test]
    fn tampered_and_future_version_rejected() {
        let env = Env::default();
        let s = build_snapshot_id(&env, &tag(), 7, 1, &doms(&env)).unwrap();
        let mut forged = s.clone();
        forged.state_revision = 9;
        assert_eq!(
            validate_snapshot(&env, &forged, 9, 1),
            Err(SnapshotError::CommitmentMismatch)
        );
        let mut future = s.clone();
        future.snapshot_version += 1;
        assert_eq!(
            validate_snapshot(&env, &future, 7, 1),
            Err(SnapshotError::UnsupportedVersion)
        );
        let mut empty = s;
        empty.domains = Vec::new(&env);
        assert_eq!(
            validate_snapshot(&env, &empty, 7, 1),
            Err(SnapshotError::InvalidDomains)
        );
    }
}
