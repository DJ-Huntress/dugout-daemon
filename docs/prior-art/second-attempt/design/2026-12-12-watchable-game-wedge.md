# The Watchable Game (Wedge) — Design

Status: approved. Physics placement (Approach A) confirmed by the wedge spike, 2026-12-12; staging and migration policy recorded in ADR-0005.

## Intent

The core of baseball-sim is a baseball game the user **watches**: 3D, broadcast-style, and
motion-first — the ball's flight must look and feel great, and everything else (scorebug, stat
pop-ups, optional commentary, crowd) wraps around it. Franchise/league depth in the OOTP sense,
user fantasy rules, analytics, and streaming features are layers on top of this core. The wedge
delivers the smallest thing worth showing while making every load-bearing seam exist and pay rent.

One line: a seeded simulation plays a complete game, records it, and the Broadcast makes watching
it beautiful.

## Goals (this slice)

1. **Headless sim**: two teams + a Rulebook + a seed → a complete Game Record of a 9-inning game
   (extras per Rulebook).
2. **Record**: every event and ball-flight sample; the game is a pure function of its inputs, and
   the Broadcast replaying the record cannot diverge from it.
3. **Broadcast**: desktop 3D (Bevy) playing the record like a live feed — pause, scrub, speed
   control, jump-to-inning; camera follows the ball and cuts to reactions; scorebug with count and
   pitch info. Motion quality is the first-class acceptance feature.
4. **Teams**: hand-built fictional rosters as human-editable text sources using the Attribute
   model.
5. **Calibration harness**: batch-sim many games and compare event distributions to
   Statcast-derived targets; property tests plus golden replays gate regressions.
6. **Decision seam**: in-game management moments exist as **Decision** requests answered by the
   **Auto-manager** only — no human provider in the wedge, but the seam must not preclude one
   (including remote viewers answering over a network, far later).

## Non-goals

Seasons/standings/franchise play; human live management; networking or streaming; real player-data
import; text-to-speech or human commentary production; team/rating editor UIs (text sources for
now); implementing fantasy rule variations beyond the engine's shape not precluding them — the
realistic Rulebook is the only one implemented.

## Anti-goals (failure even if it technically runs)

- Event distributions that blow up — Home Run derbies or no-hit droughts — for sensible Attributes.
- A Broadcast that drives or mutates game state.
- A Rulebook baked into engine shape.
- an Attribute sheet that blows a fantasy creator's mind.
- A physics solver as the keeper of game history.
- Any nondeterminism path into the `sim` crate.

## Constraints

- Rust; seeded RNG injected, never global randomness; golden replays run through the public
  interface only.
- Canonical persistence is **one SQLite file per save** (§ How); the `sim` crate never opens the
  database — a persistence adapter loads inputs into structs and writes Records out.
- Public repo: this document stays free of machine-specific detail; dev-environment and tooling
  arrangements are tracked outside it.

## Approaches considered (where physics lives)

- **A — Dice + analytic flight, physics only in the Broadcast** *(chosen, spike-confirmed)*: the Sim
  decides events (Attributes × Rulebook × seeded RNG), then computes true ball flight with a
  deterministic fixed-step analytic model (Magnus + drag), sampling it into the record. Rapier runs
  only in the Broadcast, staging contact moments where determinism is irrelevant.
- **B — Dice + Rapier inside the Sim**: richer emergent contact mess with supported bit-exact
  cross-platform determinism, but a solver becomes load-bearing for every replay ever made,
  bulk-sim throughput suffers, and Rapier rides into any future browser replay client.
- **C — Full emergent physics**: rejected — outcome distributions would be emergent properties,
  fighting the calibration anti-goal directly, and throughput dies with them.

The Game Record contract is identical for A and B, so upgrading later stays open: A is a staging
choice, not a one-way door. **Revisit B when** any of: the Broadcast starts *staging around* what
the record says (contact moments fighting the recorded truth — the design starting to lie on
screen); users want emergent deflections/collisions as gameplay rather than decoration; or season
bulk-sim needs make B's throughput question worth measuring. The revisit runs its **own spike**
distinct from the wedge one — bulk-sim throughput and multi-machine determinism first, feel second
(feel was settled by the wedge spike). ADR-0003 will record B in Considered Options with these
triggers, so the path is findable and not mistaken for a forgotten mistake.

## How (decisions and deciders)

- Crate layout *(agent's call)*: `sim` (headless, no rendering deps) · `broadcast` (Bevy;
  `bevy_rapier3d` for contact staging and flourish) · `persistence` (adapter over rusqlite) ·
  `calibration` (batch bin + property tests).
- Flow *(agreed)*: dice → event → analytic flight from seeded contact conditions → recorded events
  + flight samples → Broadcast interprets the record, never the reverse.
- **SQLite as the canonical save store** *(maintainer's proposal, agent-endorsed)*:
  - One `.sqlite` file per save/league; genuinely single-file in practice — journal mode stays the
    default rollback journal (or WAL checkpointed on close), because WAL's `-wal`/`-shm` sidecars
    betray the "copy one file to back it up" promise.
  - Schema versioned from day one (`PRAGMA user_version` + migrations).
  - Rosters and Rulebooks export/import as text for authoring, sharing, and diffing: the database
    is the save, text formats are the interchange — not two sources of truth.
  - **Decisions** and their answers are stored in the record: future human/stream input becomes
    data, not nondeterminism.
- Bevy is the visual platform *(maintainer's pick, confirmed)*.
- Luck is sanctioned: seeded randomness is a feature, with variety-within-reason as the acceptance
  axis.

## Acceptance criteria (verified by)

- Determinism: two sim runs from identical inputs produce byte-identical records; golden replays
  pass (`cargo test` suite; exact names to come with scaffolding).
- Distribution sanity: the calibration run reports deltas against Statcast-shaped targets and CI
  fails outside agreed bands.
- Single-file save: copying the one `.sqlite` into a fresh checkout replays the game in the
  Broadcast.
- Watchability: maintainer eyes-on — a full game at chosen speed doesn't bore; a human sign-off,
  not automatable.

## Spike (labeled throwaway; agreed)

Feed identical seeded contact conditions through both A's analytic integrator and B's Rapier
(`enhanced-determinism`); compare bit-reproducibility across runs and, where possible, machines;
wall-clock cost for a full game's worth of flight; and — judged by eye — feel, side by side.
Decision point (resolved by the spike, 2026-12-12): determinism and cost proved acceptable on both
paths and flight fidelity matches to centimeters; the decision is recorded as **"A decides, B
stages"** with physics-decided outcomes admitted one event type at a time — own ADR, balance pass,
regression seed corpus, physics-version stamp (ADR-0005). Precondition: the cargo dev-environment
decision, tracked outside this repo.

## Left to the builder

Attribute model design (its own subsystem session; this document requires only the legibility
constraint) · RNG algorithm (seeded, splittable) · flight-sample density and record schema ·
text-format shapes · camera language and choreography · migration mechanics · spike harness
internals. The Broadcast's pacing defaults (per-inning jumps; at-bat skipping as a later nicety)
are the builder's craft calls, not user-visible scope changes.

## Follow-up ADRs (to write on approval)

0002 — SQLite as the canonical save store · 0003 — architecture shape: dice-then-analytic-flight,
Rapier broadcast-only, sim/broadcast split via Game Record · 0004 — Bevy as the Broadcast platform.
