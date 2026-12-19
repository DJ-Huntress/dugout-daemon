# League state is canonical in the database; determinism extends by derived seeds, not season re-simulation

Spec 001 made each *game* deterministic and replayable from its tape
(ADR-0002, ADR-0005). Seasons add thousands of games plus league-ops
decisions; re-simulating a whole season to restore state would be slow and
brittle, while snapshotting the entire league contradicts "the tape is the
truth" for games. We decided: **league state is canonical in rusqlite**
(autosave per advanced day, checkpointed), while determinism extends
downward — every game's seed is derived from the league seed + date +
matchup index, league-ops and seat decisions are appended to a **League
Tape**, and each game remains individually replayable from its own tape.
Replay/scrubbing of a single game still re-simulates (cheap); restoring the
league reads the DB (instant).

## Consequences
- The Tuning Hash guards a league run across sim versions exactly as it
  guards a game; a mid-season engine bump that changes the hash forces a
  new-season boundary or an explicit accepted-drift marker.
- DB correctness is sim correctness: season schema bugs can corrupt a run,
  so autosave checkpoints + schema versioning + migration policy ship with
  S-A/S-C, and checkpoint hashes (ADR-0002) are asserted on day advance.
- All season-side evolution (scouting tendencies, fatigue state, prospect
  development) must be a seeded function of recorded data — never
  wall-clock, hash iteration order, or a drifting RNG stream.
