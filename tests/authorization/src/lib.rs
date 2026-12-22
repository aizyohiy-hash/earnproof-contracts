//! Cross-contract authorization tests for EarnProof admin nomination flows.
//!
//! This crate exists so the authorization surface of the nomination,
//! cancellation, and acceptance paths is exercised outside the individual
//! contract crates, against the same shared cooldown constants that govern
//! production behavior.
