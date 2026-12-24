# The Rules Profile is an honest superset; home rules govern

Date: 2026-12-17
Status: Accepted — **amended 2026-12-23 by ADR-0031** (knob `universal_dh`
renamed `designated_hitter`; every other decision stands)
Specs: 001 (schema, T-156), 002 (§6A ties, T-157), 005 (clock display), 006 (era presets)

## Context

The old-spec mining harvested a decade's worth of baseball rule knobs
(regulation innings, the extra-inning auto runner, tie games, pitch clock,
shift restrictions, mound-visit limits) that our Rules Profile had no fields
for, and the format grammar (ADR-0019) is already asking: what does a
round-robin group stage do about draws? Meanwhile two clocks are confusingly
named — 003's manager **shot clocks** (seat decision pacing) and baseball's
**pitch clock** (a rule with run-environment consequences). Deciding the
schema piecemeal, knob-by-knob as engines ship, would churn the profile's
serialization format for years — and profile format is tape format.

## Decision

1. **Adopt the full harvested field list in one schema step** (001 T-156):
   `regulation_innings`, `auto_runner`, `tie_after_innings`, `pitch_clock`,
   `shift_restriction`, `mound_visit_limit`, `designated_hitter` (name per
   ADR-0031; originally `universal_dh`), two-tier roster
   sizes (ADR-0024), `umpire_mode` (ADR-0021). Every knob carries
   **implemented vs declared** status: declared knobs validate and reject
   non-default values with "not in this build" — the `challenge_play`
   reject-path trick applied to rules. Profile serialization is frozen from
   the first commit and never churns.

2. **Two clocks, two homes.** The **pitch clock** is a declared rule; the
   MVP-era clock on screen is 005 presentation reading a dead-ball pacing
   budget — it penalizes nothing. The expiry-penalty rule (and its AI
   hurry-up behavior and calibration burden) ships only with the rules arc.
   The **shot clock** remains 003's seat-pacing mechanism; the words are
   never interchangeable.

3. **Ties and the auto runner land with the format grammar (T-157)**,
   because the grammar needs them: a tie records **T**; standings rank on
   W/(W+L+T); the tiebreak chain (teams) consumes head-to-head ties as data.
   Tie-enabled profiles are allowed for round-robin stages and **rejected at
   setup for elimination stages**. `auto_runner` (default OFF) is a
   place-a-runner engine enabling fast exhibition leagues; the
   `seven_inning` preset (7 regulation, no auto runner, no ties) rides along.
   Cross-validation: `tie_after_innings ≥ regulation_innings`.

4. **Home rules govern; the tape closes over the resolved profile.** A
   league may map profiles per group/conference; the home team's profile is
   the game's effective profile; the tape carries the RESOLVED snapshot
   (replay never re-derives maps — ADR-0009 consistency). One league-wide
   constraint: **all profiles share `regulation_innings`** — standings and
   leaderboards must stay a like-for-like surface; mixing game lengths in
   one leaderboard is a statistics lie.

## Consequences

- Mixed-DH historical leagues (AL/NL era) and draw-able group stages become
  pure data, no code.
- The rules arc inherits a complete, validated vocabulary: each arriving
  rule flips a knob from declared to implemented, and the reject-path tests
  written at declaration time become its acceptance net.
- Era presets (006/IDEAS) now have slots to fill — era authorship stays
  data authorship.
- The declared-knob doctrine generalizes: **declare early, reject loudly,
  implement when calibrated** — now written down for rules as well as
  commands and tape fields.
