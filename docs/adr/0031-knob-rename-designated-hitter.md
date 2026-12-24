# ADR-0031: Rules Profile knob `universal_dh` is renamed `designated_hitter`

- **Status:** Accepted (2026-12-23, M2-2 review round 3 — maintainer ruling)
- **Amends:** ADR-0025 (decision 1, knob name only — every other decision
  of that ADR stands, including the freeze doctrine itself)
- **Relates to:** ADR-0030 (JSON v1 envelope carries the key), spec 001
  T-156, spec 006 (era presets, future consumer)

## Context

Review of the M2-2 slice asked how pre-2023 MLB (AL with DH, NL without)
is expressible. The answer was already in ADR-0025 §4: mixed-DH eras are
**per-conference profiles plus home-rules-govern** at the league layer,
with the tape carrying the resolved snapshot — pure data, no code. But
that answer exposed the knob name as a liar at exactly the moment the
era feature would make it user-visible: "universal DH" is a
**cross-league** claim in baseball speech, so a league export showing
an AL-era profile `universal_dh: true` beside an NL-era profile
`universal_dh: false` asserts universality in the same breath as it
denies it. The knob ships in ruleset exports and league configs; anyone
baseball-literate reads that pair as a contradiction.

## Decision

1. **Rename the knob to `designated_hitter: bool`** across every surface
   of library format v1: schema, loader DTO, example league, test
   fixtures, the engine mirror (`GameSetup`/`GameState` field and
   accessor), specs, and the ADR-0025 text (annotated, not rewritten).
   Semantics are unchanged: `true` — this ruleset uses a DH; both clubs
   bat one; the pitcher never bats. `false` — pitchers bat. A profile
   is all-DH or no-DH; any split lives one layer up (§4 mapping), never
   as a value of this knob.
2. **The freeze doctrine is honored by amendment, not by breaking.**
   ADR-0025 froze profile serialization "from the first commit" to stop
   *piecemeal churn as engines ship*; this is the opposite event: one
   dated, argued rename while the only copies of the format in the
   world are inside this repository — no user profile, save, or league
   file exists to break (reversibility ledger: ratchet ② uncrossed).
   Had era presets or shipped configs predated the finding, the answer
   would have to be a versioned alias instead; the ledger's
   "named, unlockable doors, never silent walls" cuts this way while
   nothing is public. Format version stays **v1** — no v1 bytes exist
   in the wild to distinguish from.
3. **Fixture home designation is structural, not a policy gap.** Every
   game shape (`TeamIndex::Away`/`Home`) names a governing home side by
   construction; a no-home game cannot be represented and therefore
   needs no resolution rule. Neutral-venue fixtures pick a side to
   govern as pure fixture data.

## Consequences

- Mixed-DH historical leagues stay pure data and the export reads
  honestly: each profile says only what its own ruleset does.
- The checkpoint golden survives untouched: the `BSIMCHK1` preimage
  hashes the **boolean value**, never the name — a demonstration that
  the byte wall sits below vocabulary, exactly where a rename can't
  reach it.
- Doctrine note for future sessions: renames under the freeze are
  admissible **only** pre-ratchet, only by amendment ADR of this class,
  with the dated trail; post-ratchet the answer changes to
  alias-and-version, never rename.
- Counters: ADRs from 0032.
