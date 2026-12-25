# Invariant checkpoint TTL note (partial #422)

`contracts/protocol-config` currently declares invariant-checkpoint storage keys
(`InvariantCheckpointRing`, `InvariantCheckpointTotal`, `InvariantCheckpointByHash`,
`InvariantCheckpointRetention`) and emits `InvariantCheckpointRecorded` /
related event types, but there is no public or internal function that records or
reads invariant checkpoint receipts (verified by searching `record_invariant_checkpoint`,
`get_invariant_checkpoint`, and `InvariantCheckpointRing` usage in
`contracts/protocol-config/src/lib.rs`; only key/event declarations were found).

Because no contract path persists these records yet, real TTL boundary tests for
invariant checkpoint storage are not yet possible. Tests must not fake TTL
behavior by self-seeding storage outside a real contract write path.
