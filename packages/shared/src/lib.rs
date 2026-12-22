#![no_std]

use soroban_sdk::{contracttype, Address, BytesN};

pub const TTL_THRESHOLD_LEDGERS: u32 = 50_000;
pub const TTL_EXTEND_TO_LEDGERS: u32 = 500_000;

/// Cooldown, in ledgers, that governs admin nomination churn.
///
/// Two rules use this value:
///
/// - A pending nomination cannot be replaced by a different nominee until
///   this many ledgers have elapsed since the pending nomination was made.
///   An admin can always bypass this by cancelling the pending nomination
///   first, which is the emergency path for a compromised nomination.
/// - A new nomination cannot be started until this many ledgers have
///   elapsed since the last successful admin acceptance.
///
/// Boundary semantics are inclusive: a replacement or new nomination is
/// permitted when `ledger.sequence() >= previous + COOLDOWN` and rejected
/// one ledger earlier.
pub const ADMIN_NOMINATION_COOLDOWN_LEDGERS: u32 = 5_760;

/// Lifetime, in ledgers, of a pending admin nomination.
///
/// Acceptance is permitted while
/// `ledger.sequence() <= nomination_sequence + EXPIRY` and rejected from the
/// next ledger onward. Expired nominations are not auto-deleted; the admin
/// cancels them explicitly.
pub const ADMIN_NOMINATION_EXPIRY_LEDGERS: u32 = 17_280;

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum IssuerStatus {
    Active,
    Suspended,
    Revoked,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ProofStatus {
    Active,
    Revoked,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IssuerRecord {
    pub issuer_id_hash: BytesN<32>,
    pub issuer_address: Address,
    pub metadata_hash: BytesN<32>,
    pub status: IssuerStatus,
    pub created_at: u64,
    pub updated_at: u64,
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProofRecord {
    pub proof_id_hash: BytesN<32>,
    pub commitment_hash: BytesN<32>,
    pub issuer_address: Address,
    pub status: ProofStatus,
    pub schema_version: u32,
    pub expires_at: u64,
    pub created_at: u64,
    pub revoked_at: u64,
}
