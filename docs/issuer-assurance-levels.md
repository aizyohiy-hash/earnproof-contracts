# Issuer Assurance Level Commitments

Issuer registry governance may publish a compact assurance tier with
`set_issuer_assurance_level`. Version 1 accepts tiers 1 through 255. The value
is a public policy identifier, not accreditation evidence: no certificate,
auditor report, personal data, or other preimage is accepted by the contract.

Each accepted change receives the transaction ledger as its exact effective
boundary and a checked monotonic per-issuer sequence. Repeating the current
version and tier is rejected without a write. Unknown issuers, revoked issuers,
unsupported versions, tier zero, and sequence overflow also fail atomically.

`get_issuer_assurance_level` returns the current commitment.
`get_issuer_assurance_at_sequence` resolves a retained immutable binding, and
`get_issuer_assurance_history` returns at most 16 retained changes in ascending
sequence order. Once the ring advances beyond a sequence, direct lookup returns
`None`; proofs that bind a sequence retain their original proof fields and are
never rewritten by a later assurance change.

## Downgrade Notice and Cooldown Policy

Registry governance may configure a minimum notice/cooldown window in ledgers
for non-emergency assurance downgrades via `set_assurance_downgrade_cooldown`
(bounded by `MAX_ASSURANCE_DOWNGRADE_COOLDOWN_LEDGERS`, defaulting to `0` for
backward compatibility).

When the configured cooldown is nonzero:

* Immediate downgrades through `set_issuer_assurance_level` are rejected with
  `IssuerError::AssuranceDowngradeCooldownActive`.
* Non-emergency downgrades are scheduled with
  `schedule_issuer_assurance_downgrade`, which requires
  `target_assurance_level < current.assurance_level` and
  `effective_ledger >= current_ledger + cooldown_ledgers`. Pending downgrades
  snapshot `cooldown_ledgers` at schedule time so later policy changes cannot
  accelerate an existing notice.
* Pending changes can never authorize a higher or equal assurance tier.
  Applying a pending downgrade via `apply_issuer_assurance_downgrade` is
  rejected before `effective_ledger` and succeeds at or after `effective_ledger`.
* `get_pending_issuer_assurance_downgrade` and
  `get_issuer_assurance_downgrade_state` (`Absent`, `Pending`, `Ready`) expose
  the pending notice metadata and lifecycle state.
* `cancel_issuer_assurance_downgrade` cancels a pending downgrade, and any
  successful `set_issuer_assurance_level` clears stale pending notices.
* Emergency suspension (`suspend_issuer`, `suspend_issuers`,
  `suspend_issuer_by_role`) remains immediate and is unaffected by the
  assurance downgrade cooldown.
