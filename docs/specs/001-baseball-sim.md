# 001 — Baseball Sim: MVP Specification

- **Status:** Draft for implementation (design grilled to closure 2026-12-17)
- **Decisions of record:** see `docs/adr/0001`–`0008`; vocabulary in `GLOSSARY.md`
- **Stack:** Bevy 0.20.1 (presentation app only), rusqlite (persistence), Rust workspace

## 1. Product statement

A baseball sim that plays itself. Games are AI vs AI from first pitch to last,
watched in 3D. Humans optionally occupy the **Manager Seat** (0, 1, or 2 per
game, hot-seat) and may interrupt the flow between pitches to issue
**Commands** and **Instructions**. Single-game scope for MVP; seasons,
franchise, and playoffs stack on top later without schema rework.

Ultimate ambition (later phases, in-spec): broadcast-quality presentation and
networked / Twitch-viewer-managed games. MVP must not preclude either.

Posture: free public release (GitHub/itch), builds for Linux/Windows/macOS
(BSD best-effort), English-only, no audio in MVP. License: **MIT for code**
(assets get a separate CC-style license at release time if/when assets land).

## 2. Non-goals (explicit deferred list)

Full-physics/agent sim (feasibility spike only), seasons/franchise/playoffs,
broadcast presentation (rigged/animated characters, stadium art, crowd,
audio), full MLB rulebook (balks, infield fly, pickoff moves, catcher's
interference, spectator interference), personality/difficulty manager-AI
presets, real-data importer, historical rules profiles, networked play,
web-manager add-on, mid-game "take the dugout", localization, mods.

## 3. Architecture

```
crates/
  sim/        # headless, no Bevy dependency. Pure logic. Deterministic.
  content/    # rosters, generator, rules profiles, calibration presets (data)
  persist/    # rusqlite: boxscores, tapes, configs
  app/        # Bevy presentation + UI + Manager Seat UX (the only Bevy crate)
  harness/    # headless batch calibration + golden/replay tooling (bin)
```

- The **Sim Core** runs a whole game as fast as logic allows and emits an
  **Event Stream** (serializable, versioned). Presentation subscribes and
  paces playback (1x/2x/4x/fast-forward/pause). All game *state* lives in the
  sim; the renderer owns zero gameplay truth (ADR-0001).
- **Commands** (state-mutating requests: substitutions, pitching changes,
  signs, intentional walks) and **Instructions** (standing policy nudges)
  form one protocol consumed *identically* by human input and the **Manager
  AI** (ADR-0004). Local MVP = in-process queue; a later network transport is
  a swap, not a rewrite. Events and commands must stay serde-serializable and
  free of pointers/entity indices that can't cross processes.
- **Determinism contract** (ADR-0002), enforced across all sim logic:
  - f64 plain Rust operators only for arithmetic; FMA stays off (Rust default);
    no target-feature flags enabling contractions.
  - All transcendentals/special functions via `libm` — never `std` float
    methods (`sin`, `cos`, `powf`, `exp`, `ln`, `atan2`, …). Enforce with a
    clippy-optional wrapper module + a lint/CI grep gate.
  - Pinned, vendored PRNG (e.g. a `wyrand`/`xoshiro` implementation checked
    into `sim::rng`) seeded per game; never `rand` distribution internals.
  - Explicit iteration order everywhere: `BTreeMap`/`IndexMap` or sorted
    vectors in any decision path; no `HashMap` order observable by sim output.
  - Every game records a **Tuning Hash** over: rules profile, probability
    curve tables, attribute-model version, sim semver. Replay requires a
    matching Tuning Hash or refuses with a clear error.
  - Sim emits a `StateCheckpoint` (state hash) each half-inning; harness and
    replays assert checkpoints to catch drift early.

## 4. Sim model — hybrid (ADR-0003)

Per pitch, in order:

1. **Selection** — pitcher agent (or pitcher Instructions) selects pitch type from
   the arsenal and an intended **Zone Grid** cell, given count, bases, outs,
   matchup scout tendencies, and Manager Instructions.
   (Renamed from "Call" 2026-12-17 — "Call" now means adjudication, ADR-0021.)
2. **Execution** — intended location + control scatter + pickoff/hold runner
   events resolve to actual location.
3. **Decision** — batter agent: swing/take from plate discipline
   (swingeability, chase-by-zone, two-strike approach) vs pitch type,
   location, count, situation.
4. **Contact & outcome** — contact probability/quality from
   attribute-vs-attribute curves + location → out types, hit types, ball in
   play vectors.
5. **Running & fielding** — outcome resolution with baserunner judgment,
   fielder range/throws, caught stealing, throws home, tagging up, sacrifice
   flies, errors, wild pitches/passed balls.

Ball flight is *resolved logically*; the renderer interpolates plausible
trajectories from outcome data. A **physics-phase spike** (documented
feasibility report, no production code) revisits: full-pitch physics with
locations emerging from the physics, and whether hybrid tuning survives it.
The spike is really a THREE-DOOR LADDER (2026-12-17, see IDEAS 'Physics
ladder'): (1) presentation-side trajectory reconstruction, (2) physical
boundary-truth adjudication, (3) full resolver swap — only (3) is T-029.

6. **Adjudication** (ADR-0021) — every adjudicated outcome resolves to a
   **(truth, call, call_kind)** triple: what actually happened, what was
   called, and the call class (`BALL_STRIKE | SAFE_OUT | CATCH_NO_CATCH |
   FAIR_FOUL | HR_BOUNDARY | INTERFERENCE`). **The game advances on the
   call, never the truth.** MVP ships **canonical mode**: `call := truth`
   for every kind — today's behavior, zero calibration impact — but the
   split is structural from day one: events always carry both, and
   **Umpire Mode** is a Rules Profile field
   (`canonical | human | abs | hybrid`) whose non-canonical entries (with
   per-kind error functions — what umpire personalities will be made of)
   arrive later, calibration bands and all (see docs/IDEAS.md).
- Reserved command (registry, ADR-0004 vocabulary): **`challenge_play`** —
  the shape of a manager challenge (target play, flag budget, timing window);
  unimplemented until the rules arc ships review mechanics; engine rejects
  with "not in this mode" until then.
- Truth visibility is **tiered by audience** (003's filtering regime carries
  the policy): seats never receive live truth (challenge integrity),
  spectators get a Reveal Policy (default: after the next pitch), technical
  audience always. Full policy: spec 003 §audience + ADR-0021.

## 5. Decision layers (ADR-0004)

- **Manager Layer** (human seat or Manager AI): lineup card; pitching change
  & bullpen usage; pinch hit/run; defensive replacement; position shifts;
  intentional walk; signs (steal, pitchout, bunt); Instructions.
- **Manager personalities (ADR-0027, added 2026-12-17):** a personality is a
  BOUNDED bias-vector over those named Manager-Layer channels; named
  archetypes are authored preset vectors (data). MVP ships one **Neutral
  Realistic** preset as the canonical brain (T-018 unchanged); the vector
  schema + a **competence scalar** (difficulty: 1.0 = realistic, the only
  live tier — non-1.0 rejected "not in this build", declared-knob style) are
  declared from day one. Human Instructions OVERRIDE the personality for the
  game — the seat holder IS the manager; personality governs only AI-run
  seats and fallbacks. Personality ≠ competence ≠ Front-Office Q (three
  orthogonal dials, three homes).
- **Player-Agent Layer** (always AI): per-pitch selection/location,
  swing/take, contact, route-taking, baserunning judgment. Humans never call
  pitches or route fielders; they steer via Instructions.
- **Instruction vocabulary** (data-defined keys, bounded enums):
  `swing_approach {passive..hack}`, `at_bat_focus {contact..power}`,
  `baserunning_aggression {conservative..very}`,
  `pitching_approach {precision..attack}`, `bullpen_usage {conservative..hot}`,
  `defensive_alignment {standard..shift_extreme}`,
  `steal_authority {off..green}`, `pitcher_pull_threshold {1..5}`.
- **Timing model:** instant sim, paced playback. Game auto-runs; AI seats
  act at once. A human pause suspends at the next pitch boundary
  indefinitely (no shot clock); the sim waits for input. Seat assignment is
  pre-game; hot-seat = both humans share the machine, input unlocks at pauses.

## 6. Rules (ADR-0006)

- Rules live in data as a **Rules Profile**: universal DH, roster size,
  pitcher batting, (later: era toggles). MVP default profile: **Modern MLB**
  (universal DH, 26-man roster, ~13 pitchers).
- **Two-tier rosters (ADR-0024, added 2026-12-17):** Rules Profile carries
  `active_roster_size` and `gameday_roster_size` (validated ≤ active); era
  profiles inherit roster sizes for free (an 1870s profile is 10-man). The
  **game-day roster** is first-class in game setup AND in the tape from MVP
  day one — in MVP it is the degenerate case (game-day := full active
  roster), but the FORMAT never changes. Composition (AI engine step or
  human LockLineup extension) lands with 002; strict containment applies
  once subs exist: in-game substitutions draw only from the game-day roster.
- **Profile schema v1 = the honest superset (ADR-0025, added 2026-12-17):**
  when rules work lands, the schema adopts the full harvested knob list —
  `regulation_innings` (1–15), `auto_runner` (extra-inning runner: from-inning
  + base), `tie_after_innings`, `pitch_clock` (**declared**: MVP display is a
  005 presentation reading of dead-ball pacing; the expiry-penalty RULE ships
  only with the rules arc), `shift_restriction`, `mound_visit_limit`,
  `designated_hitter` (renamed from `universal_dh`, ADR-0031), two-tier
  roster sizes (ADR-0024), `umpire_mode` (ADR-0021).
  Knobs carry **implemented vs declared** status; declared knobs validate but
  reject non-default values with "not in this build" (the challenge_play
  reject-path trick). Profile serialization never churns.
- **Cross-validations adopted:** `tie_after_innings ≥ regulation_innings`;
  tie-enabled profiles rejected for elimination stages (002 §6A validation,
  at setup); per-group profiles share `regulation_innings` (one league =
  comparable run environments; ADR-0025).
- MVP rules: full count/pitch flow, walks, HBP, K, 1B/2B/3B/HR, sac flies,
  errors, WP/PB, steal attempts + caught stealing, baserunning throws,
  tag-ups, double plays (force + go-around), relief pitching with lineup
  construction legality, extra innings until a winner. Neutral generic park.
- Deferred (roadmap): balks, infield fly rule, pickoff attempts, catcher's
  interference, spectator interference, shift restrictions, other profiles.
- **Rule-by-rule coverage: `docs/specs/001-rules-appendix.md`** — the OBR
  distillation matrix (2026-12-24): every rule area → implemented /
  planned / named door / deliberately omitted, cited by rule number.
  The two lists above are summaries; the matrix is the record, and the
  appendix's T-008 checklist binds the pitch pipeline.

## 7. Attribute model (moderate, two-way)

0–100 scale; explicit, data-tunable curves map attributes → probabilities.

| Hitter (8, universal) | Pitcher arsenal (data list, default 3 pitches: four-seam + slider + change-up) | Pitcher global (3) |
|-----------------|---------------------------------------------------------------------------|--------------------|
| contact         | per pitch: `velo`, `move`, `cmd`                                          | command (location) |
| power           |                                                                           | stamina            |
| eye             |                                                                           | pickoff            |
| discipline      |                                                                           |                    |
| speed           |                                                                           |                    |
| baserunning     |                                                                           |                    |
| fielding        |                                                                           |                    |
| arm             |                                                                           |                    |

Players: bats/throws, position eligibility. This is the shared currency for
the generator, (later) real-data importer, and web add-on. Era presets
(ADR-0006) later add curves, not new fields.

Arsenal **kind is a variant taxonomy** (T-013 grill 2026-12-31): four-seam,
two-seam, slider, curve, change-up — closed and append-only, with the
fastball/breaking/offspeed families kept as *derived* grouping, never
stored kinds. One entry per variant: a pitcher doesn't carry the same
pitch twice; same-family pairs (slider + curve) are ordinary distinct
entries.

The hitter block is **universal** — every player carries it: teams are
rules-agnostic content (ADR-0017/0009), any game may run under a no-DH
profile (trades between conferences, exhibitions), and on-demand
generation is forbidden, so the mound bat must always be drawable.
**Fielding is one number per player** (review ruling 2026-12-30,
supersedes the draft's `fielding (mound)` global): the mound is a
Position like any other, and primary/secondary/elsewhere context
enters as curve *input* (T-016 tuning data), never stored per-position
values — see ADR-0033 addendum.

## 8. Content

- Two hand-tuned demo teams (readable tuning fixtures).
- Procedural generator: name generation + position-adequate attribute
  distributions → pool of 10–30 fictional clubs for random matchups.
  Generator is the seed of later franchise content. Generated pools land
  as ordinary league bytes through the T-164 loader, reproducibly seeded
  (`sim::rng`: same seed, byte-identical pool); the matchup picker is a
  harness CLI verb that only picks (T-013 grill 2026-12-31).
- Fictional names only, clearly non-MLB (ADR-0007). Park: one neutral
  generic field; park factors are later content data.

## 9. Calibration (data, enforced)

- **Calibration Presets**: named target bands (runs/game, AVG/OBP/SLG, K%,
  BB%, HR/FB, SB attempts%) shipped as data. Default: modern-MLB-like.
  Include an **old-school preset** (lower run environment; will pair with a
  future classic Rules Profile). Users can add presets.
- **Batch harness** (`harness` crate): N×headless games across a seed set,
  aggregate vs preset, tolerance table; runs in CI on any change to sim
  tables/logic. Deterministic seeds make regressions bisectable. Game
  bytes (T-014 grill 2027-01-01): one canonical LE record per game,
  lossless per-pitch entries carrying the arsenal slot — HISTORY
  "T-014 grill".

## 10. Presentation (MVP fidelity)

Geometric 3D: field geometry, bases, ball with motion trail, capsule/block
players sliding base-to-base. Camera: auto broadcast-style + free orbit.
HUD: play-by-play text feed (event-driven), scorebug + bases/count,
strike-zone/pitch-tracker overlay, playback speed + pause, camera cycle.
Events carry text keys + params (i18n later; English literals in MVP).
No rigged characters, textures beyond flat materials, crowd, or audio —
those belong to the broadcast-presentation arc.

## 11. Persistence (rusqlite from MVP)

Single-file SQLite (WAL, `busy_timeout`, `BEGIN IMMEDIATE`, `prepare_cached`
— write `rusqlite-conventions` project skill when work starts).

Tables (sketch): `players`, `teams` (roster + config refs), `games` (seed,
rules profile, Tuning Hash, status), `tapes` (command log per game),
`boxscores` (completed-game record).

- **Tape replay** (ADR-0005): replay/resume = seed + tape + Tuning Hash +
  *immutable config snapshot* (rosters/profile copied by value into the game
  row so later roster edits never break old tapes). Mid-game resume is
  re-sim-to-pause, then live-step. Box scores are write-once facts.

## 12. Testing & CI

- Sim: golden-seed tests (checkpoint + outcome hashes), property tests
  (conservation of runs/outs, legality invariants), rule-engine unit tests;
  `cargo nextest`. Float-method lint gate + HashMap-order guard in CI.
- Harness calibration preset check in CI (nightly or PR with budget flag).
- App-level smoke: headless `App::update` boot, feed renders without panic.
- Toolchain pinned (`rust-toolchain.toml`), fmt + clippy `-D warnings`.

## 13. Worklist (stable IDs; keep here until churn, then split to tasks file)

### P0 — Bootstrap
- [x] T-001 Add LICENSE (MIT, decided 2026-12-17) + README stub — LICENSE landed early with the 2026-12-19 baseline import; README stub ships with M0 (TESTING-CI §9 step 1). Closed at M0; ticked at M1 exit review 2026-12-22
- [x] T-002 Cargo workspace + crates above; rust-toolchain pin; fmt/clippy/nextest in CI — closed at M0 (spine `4e357b2`); ticked at M1 exit review 2026-12-22
- [x] T-003 Commit this spec, GLOSSARY.md, ADRs as the repo's decision baseline — DONE 2026-12-19: baseline import commit in the dugout-daemon repo (single public repo, era shift — HISTORY 2026-12-19)

### P1 — Determinism substrate
- [x] T-004 Vendored PRNG + seeding API; checkpoint hash per half-inning — DONE M1 (`sim::rng`, pinned B-V vectors); checkpoint hash **deferred to P2**, lands with T-007 state machine (HISTORY 2026-12-21, reaffirmed at exit review 2026-12-22) — **CLOSED M2-2 2026-12-23**: `sim::game::checkpoint`, magic `BSIMCHK1`, per-half digest pinned golden in `sim/tests/game_rules.rs` (HISTORY "M2-2")
- [x] T-005 Float discipline: `libm` math module; CI grep/clippy gate for std float methods — DONE M1 (sole door `sim::math`; clippy `disallowed-*` primary + grep net; libm `=0.2.6` network-audited pin)
- [x] T-006 Tuning Hash builder (profile + tables + model version) — DONE 2026-12-21 (#19: `sim::hash` vendored SHA-256 + `content::tuning`; witness `c35ce1a6…638f6e16`)

### P2 — Rule engine (headless, library-seed rosters)
- [ ] T-164 Library-seed slice (minimal 006 subset pulled forward, ROADMAP M2): content-library storage + league loader + example-league format + load-time validation. No hardcoded-roster shortcut (ADR-0017 from the first game); full Library UI/editor/packs stay in 006.
- [x] T-007 Game state machine: innings, counts, outs, bases, lineups, subs legality — M2-2 2026-12-23: `sim::game`, atomic-event seam for T-008 (producer) / T-009 (resolver); count flow + loaded-bases force owned by the machine; both DH modes; extras-until-winner mechanics included — T-010 keeps the AI-default completion and formats that end tied (read 2026-12-24: tie formats RULED to T-157, not T-010 — grill ruling, HISTORY "T-010 headless games"). Knob flips + deferral doors: HISTORY "M2-2"
- [x] T-008 Pitch pipeline §4 with placeholder uniform probabilities — M2-3 2026-12-24: `sim::pitch` producer (steps 1–5: uniform Selection over arsenal × Zone Grid, identity Execution, uniform Decision coin, fixed-tree Contact & outcome with a documented draw ledger); foul family split per appendix deviation 2 (five verdicts, one collapse table); placeholder in-play arm = typed verdicts + uniform mechanical ride (every runner rides the batter's base count, capped at home, lead-runner-first; T-009 replaces the arm); `drive()` loop with walk-off mid-play truncation; placeholder tables injectable — P3 swaps curves, P4 bands own realism: HISTORY "T-008 pitch pipeline"
- [x] T-009 Base-running/fielding resolution (force plays, DP, throw home, CS) — M2-3 2026-12-24: `sim::play` resolver (spec §4 step 5) replaces the placeholder ride — typed hits/errors/FC with judged rides, force + go-around DP with run nullification by non-emission, sac flies with 5.08(a) gating, tag-up walks, steals/caught stealing, WP/PB attribution on every advance fact (9.13 out-precedes law), dropped-K composition (never a count event — round-2 ruling stands; K truth rides the verdicts, 9.15), caught-tip jeopardy. Deviation 4 machinery: `PLAY_TYPE` verdict family (seventh adjudication family, scorer-side; ADR-0021 extension flagged for review) + `AdvanceCause`/`OutCause` on the facts; no wire cost (Game Events have no byte encoding yet — seam-rides-early). Machine untouched beyond the two cause fields; checkpoint goldens byte-identical: HISTORY "T-009 play resolver"
- [x] T-010 Extra innings; full headless game end-to-end, both teams AI-default — M2-3 2026-12-24: `sim::headless::play_game` (zero-decision AI-default RULED — Manager AI stays T-018; extras-until-winner witness pinned at a real 9-inning wall, seed 4 reaches the 10th; tie/auto_runner formats ride T-157); `drive()` verdict trail; golden game walls (`DUGWALL1`, test-local; manifest schema 2 kind `gamewall`) + game-channel double-run (`harness dump-games`); scorer family recorded ADR-0032: HISTORY "T-010 headless games"

### P3 — Attributes, curves, content
- [x] T-011 Attribute model (§7) + probability curve tables (data) — M2-4 2026-12-25: `content::attr` (v1 = §7 shape verbatim: 8 hitter + 4 pitcher globals + `ArsenalEntry{kind, velo, movement, command}` over the sim's `PitchType`; hands/positions stay on the frozen roster entry) + `content::curves` (closed `CurveSlot` registry mirroring the eight seam rate fields, append-only ids; clamped multilinear evaluation, knot-exact, pure `+ - * /`; canonical `CURVE_TABLES` bytes = raw f64 LE). **Unwitnessed** (ADR-0033): hash slots stay named-empty/zero, product `CurveSet` empty, zero re-bless — wiring + slot fill + first taste all ride T-016; HISTORY "T-011 attribute model + curves" — review fix 2026-12-30: hitting block universal, `fielding (mound)` deleted, mound defense = curve input over the single fielding (ADR-0033 addendum)
- [x] T-012 Two tuned demo teams — shipped AS example-league content through the T-164 loader (ADR-0017: no base content) — M2-4 2026-12-30, grill-RULED + REVIEW ROUND: player entries inline-complete — `hitting` schema-mandatory, `pitching` elective, joined law superseded into structure (review ruling 2026-12-30 supersedes the 2026-12-22 "separate object pinned alongside" clause; ADR-0030 addendum — v1 in place); role sanity (`primary: pitcher` ⇒ pitching block) + 0–100 value law collect-all; demo pitching scope pitchers-only, §7 default arsenals; identity tuning = Rustbirds speed club vs Dockyard power club, bands 25–85 (corpus README is the authoring record); loader contract incl. tamper battery; zero re-bless — sim reads no attrs until T-016 (ADR-0033): HISTORY "T-012 tuned demo teams" + review entry
- [x] T-013 Procedural generator + 10–30 club pool; matchup picker (config/CLI) — M2-4 2027-01-01, grill-RULED + MERGED (`0ccc2e5`, PR #43 with #44/#45 as one story): variant `PitchType` taxonomy lands (rename-in-place + append-only; label plan retired; dup law kept with rationale), pool = league bytes via the T-164 loader, seeded `content::generator`, `harness pool/matchup` picks, zero re-bless: HISTORY "T-013 grill" + review round

### P4 — Calibration
- [x] T-014 Batch harness (seeded N-game aggregate vs preset tolerances) — grill RULED 2027-01-01: game bytes born — pitch-granular **lossless** game record (arsenal SLOT + variant inline per pitch; slot-identity clause MET, IDEAS "Pitch splits" joint 2 closed), hand-rolled canonical LE, DTO in `persist`; `harness batch <pool-seed> [clubs] [games]` (pool seed drives all; per-game derived matchup + seed); per game encode→decode→aggregate inside the wall; Calibration Preset schema ships with placeholder numbers (data + CI green ride T-015); zero re-bless: HISTORY "T-014 grill". **✓ MERGED 2027-01-02 `a0ca7ad` (#46; three review rounds — round laws: HISTORY "T-014 review round")**
- [ ] T-015 Modern-MLB preset green in CI; old-school preset stub documented
- [ ] T-016 First tuning pass: run environment, K%/BB%/HR/FB inside bands

### P5 — Commands & Manager AI
- [ ] T-017 Command/Instruction protocol + validation + accept/reject events
- [ ] T-018 Canonical Manager AI (policy-weight data: bullpen thresholds, aggression dials)
- [ ] T-161 Personality substrate (ADR-0027): named bias-channel set + bounded ranges (schema); Neutral Realistic preset wired as canonical default; competence scalar declared (reject-path test for ≠ 1.0); Instructions-override provenance (DecisionRecord names personality vs human as decider); harness sweep: sampled personality vectors keep calibration bands green
- [ ] T-019 Instruction effects threaded into player-agent decisions

### P6 — Presentation
- [ ] T-020 Bevy app subscribes Event Stream; geometric 3D field/ball/trail/capsules
- [ ] T-021 Paced playback: 1x/2x/4x/FF, pause at pitch boundaries
- [ ] T-022 HUD: play-by-play feed, scorebug, strike-zone overlay, cameras

### P7 — Manager Seat
- [ ] T-023 Pre-game seat assignment (0/1/2 humans, hot-seat)
- [ ] T-024 Pause-to-manage UX: command palette for Manager Layer; indefinite wait

### P8 — Persistence & replay
- [ ] T-025 rusqlite store: games/tapes/boxscores/immutable config snapshots; `rusqlite-conventions` skill drafted
- [ ] T-165 Competition tag at birth: every stored game carries `competition: spring | regular | postseason | exhibition`; boxscores/leaderboards/ledgers filter by it from the first schema revision (002 S-A standings + manager ledger consume; formats/presets declare their kind — spring training and Time Machine games land correctly with zero later work; standalone tournament mode's tag mapping — own tag vs `exhibition` — is decided at this schema freeze, not after (old_spec_3 audit 2026-12-22))
- [ ] T-026 Tape replay + mid-game resume via re-sim; Tuning Hash guard
- [ ] T-027 Minimal box-score browsing (list/detail, plain UI)

### P9 — Release
- [ ] T-028 CI builds: Linux/Windows/macOS artifacts; README-ware; itch/GitHub release cut
- [ ] T-029 Physics-phase spike report (feasibility of §"physics-phase", go/no-go) — timeboxed

## 14. Risks

- **Tuning swamp:** probability curves can absorb infinite fiddling — the
  §9 CI gate is the escape hatch; treat preset bands as law.
- **Determinism erosion via dependencies:** any sim-side dep gain must pass
  the lint/grep gate; keep `sim` dependency list tiny and audited.
- **Bevy upgrade churn:** sim crate deliberately Bevy-free so 0.20→0.21 is
  an app-crate problem only.
- **Std float leaks:** documented sharp edge (`sin/powf/rem_euclid`…); P1
  tooling exists specifically for this.

### Adjudication seam — added 2026-12-17 (ADR-0021)
- [x] T-140 Resolver emits (truth, call, call_kind) for every adjudication; events carry both fields always; canonical mode (call := truth) default; `umpire_mode` Rules Profile field (canonical|human|abs|hybrid, default canonical); `challenge_play` reserved-command registry entry (reject-path test: "not in this mode"); audience truth-tags inventoried (003 T-061 pass) + Reveal Policy plumbing stub (default: reveal after next pitch) — M2-3 2026-12-24 (rode T-008): `Adjudicated` wrapper at the producer seam (machine alphabet + checkpoint format untouched — canonical mode is zero-byte at the state layer); canonical-only constructor makes divergence unrepresentable; sim-side `UmpireMode` mirror, non-canonical refuses at the pipeline constructor ("not in this build"); `command::ChallengePlay` reserved with the named reject-path test; truth-tag inventory = the whole kind vocabulary; `reveal` policy stub (AfterNextPitch default)
- [ ] T-153 Two-tier roster format (ADR-0024): `active_roster_size` + `gameday_roster_size` Rules Profile fields (validated); game-day roster present in game setup + tape from day one (MVP = degenerate full-active); LockLineup payload grows OPTIONAL game-day roster (validated lineup ⊆ game-day ⊆ active; absent ⇒ defaults to active); sub-legality checker reads the game-day set; format test: MVP tapes byte-identical with field absent-vs-degenerate
- [ ] T-156 Rules Profile schema v1 (ADR-0025): full harvested field list at once; implemented-vs-declared status per knob; declared knobs validate + reject non-default ("not in this build") with reject-path tests; cross-validations (tie ≥ regulation; elimination-rejects-ties hook for 002; shared regulation_innings across a league's profile map); profile serialization frozen from first commit

### Rules coverage — switch inventory pass (added 2026-12-31, maintainer ruling)
- [ ] T-168 Rule-switch inventory pass over the OBR — **run before rules-arc kickoff; the ledger is the variant-menu grill's raw feed.** Charter: (1) unit = SWITCH, not area — every lettered/numbered sub-clause of 1.00–7.00 + Definitions, plus a FULL pass of 9.00 + appendices (the 2026-12-24 matrix pass was area-granular with 9.00 boundary-only, and area rows swallow sub-clause switches — demonstrated 2026-12-31: the position-player mound gate is an overlay embedded in 4.03(c) — date-based pitcher designation caps, two-way-player exemption, appear-as-pitcher exceptions for extra innings past 9 / ≥8-run deficit / ≥10-run 9th-inning lead — with no matrix row; the ✅ on 4.02/4.03 covers order + defense-present + containment only); (2) every ledger entry terminates at exactly one of: existing matrix row · named door · Rules Profile knob (T-156 family) · ✂️ with stated reason · NEW switch candidate (the harvest); (3) overlay sweep — every "Major League Rule" / "See Rule" / amended cross-reference (19 in our corpus) and every rule-bearing Comment block gets its own ledger line — the (c)(4) species by name; (4) era-sensitivity flag per clause → feeds the Vol 2/Vol 3 variant corpus (ROADMAP rules-arc row); (5) reconciliation — every 🔜 M2-3 verdict re-checked against what T-008–T-010 actually shipped, ahead of T-016's witness event; (6) discipline — the ledger is private session scratch (~1k entries, never a tracked file; spec-size hygiene), the harvest lands in the coverage matrix as distilled own-words prose with rule numbers as references only — **no OBR text in tracked files, ever; this pass is exactly where that temptation lives** (copyright gate, HISTORY 2026-12-24)
