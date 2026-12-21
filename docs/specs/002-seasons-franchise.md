# 002 — Seasons & Franchise

- **Status:** Draft for implementation (design grilled to closure 2026-12-17;
  **Formats & Tournaments amendment grilled & added same day** — §6A, ADR-0019)
- **Builds on:** spec 001 (single-game sim, Manager Seat, rusqlite base,
  rules-profiles-as-data). Decisions of record: ADR-0009, ADR-0010 (new);
  vocabulary extended in `GLOSSARY.md`.
- **Role roadmap (user-stated order):** observer league → manage one club
  (+ god-mode toggle) → network-controlled teams (transport deferred with
  all netcode per spec 001; the Seat Table below is the design hook).

## 1. Statement

Seasons wrap the single-game engine in a league: config-driven shape,
day-stepped calendar, AI clubs playing every day, standings/stats/history to
browse, and — as a later phase — a front office you run. MVP-001 stays a
standalone product; nothing here retroactively enlarges it.

Phase ladder: **S-A League Shell → S-B Seats in a season → S-C Franchise
core → S-D Trades → S-E Simmed minors (optional) → S-F Formats & Tournaments**.
The format *grammar* (§6A) is S-A work — the postseason is a preset of it, not a
parallel system.

## 2. Phase S-A — League Shell (observer season mode)

- **League Config is data** (ADR-0006 precedent): club set, groups/divisions,
  schedule spec (series lengths, home/away balance, inter-group weights —
  named rival series are just weight profiles, data-only; old_spec_3
  2026-12-22),
  roster sizes via Rules Profile fields (ADR-0024 — profile carries
  active/gameday sizes; IL slots stay Config), postseason format, deadline date
  flag, All-Star flag, farm level definitions (§S-E). Presets: **MLB mirror**
  (30 × 162, WC+DS+LCS+WS), **12 × 86**, **10 × 50 quick**. AI league-ops and
  AI managers consume config; hardcoding league facts is a review violation.
- **Calendar:** day-step advance + "sim to next off-day/break". One league
  year per run (observer). Games run on the spec-001 engine; day-advance
  parallelism policy and perf budget are set by measurement (T-039).
- **Injuries:** simple IL stints — durability attribute + seeded absence with
  duration buckets (7/15/60-style). Full body-part system: deferred.
- **Fatigue:** recovery-based. Workload tracking (pitcher outings, everyday
  hitter days) degrades relevant attributes modestly and recovers with rest;
  tuned so late-season aggregates stay within the active **Calibration
  Preset** bands. Deep endurance/slump dynamics: deferred.
- **Stat surfaces:** season stats (player/team), standings, leaderboards,
  game logs, box-score archive — all derived from stored boxscores
  (no duplicated stat truth). Watch any game's tape, any team, free.
- **AI Scouting Reports:** tendency aggregates (swing% by zone, sequencing,
  runner aggression) computed from event data; consumed by Manager AI and
  the pitch-call layer so AI-vs-AI adapts across a series; viewable panel.
  NOTE: adaptive AI shifts the run environment — §8 recalibration applies.
- **Postseason:** **IS tournament preset #1** (§6A, ADR-0019) — no bespoke
  postseason logic is ever written; the config carries a Format object (MLB
  October default). Tiebreak defaults preserved into the new chain (§6A).

## 3. Phase S-B — Seats in a season

- **Seat Table:** every club has a seat assignment — AI / local human /
  (reserved) remote. Pre-season assignment; hot-seat; mid-season hand-off to
  AI and pick-up of any club = the god-mode toggle. Remote seats are carried
  as table shape + contract tests only; no transport in this spec.
- **In-season Manager Seat:** spec-001 pause-at-pitch-boundary UX, reached
  from the season cadence (manage your club's games live; guests watch
  anyone).
- **Assistant (opt-in per club):** auto-decides daily chores — lineups,
  rotation, closer, rest — under user-set rules (rest veterans, platoon
  edges, pitch-count caps). Manual is the default everywhere.
- **All-Star break (config flag):** formula-selected rosters (leaderboards),
  one simmed exhibition. Lands here because the MLB-mirror preset advertises
  it.

## 4. Phase S-C — Franchise core

> **Spec 007 (Scouting Fog) integration (2026-12-17):** every valuation seam
> in this phase — T-048 FA valuation, T-049 draft boards, the T-143 draft
> value table, and S-D's T-054 trade model — consumes 007's `card_view(org,
> player)` posterior (ADR-0022), never true cards; grading vocabulary is the
> 20-80 subskill layer (ADR-0023). 007 tasks marked ◇ sequence ahead of these.

- **Money:** contracts (multi-year, annual dollar values) + per-club **Soft
  Budget** the AI front office respects (mostly). No revenue simulation.
- **Transactions (B1):** designations, **Waivers** v1 (claim window, priority
  = inverse standings, else → **FA Pool**), IL moves, releases; AI signings
  from FA Pool — mechanism per the **FA Market** bullet below (ADR-0026
  supersedes the original "ranked value" one-liner). Roster legality = **caps +
  contracts only**: no service time, options, or arbitration — but player
  records carry reserved fields (`service_time`, `options_used`) so those
  subsystems bolt on without migration.
- **FA Market (ADR-0026, added 2026-12-17):** each offseason step, after
  aging/retirement and expiry processing, every org files a **sealed best
  offer** (term + annual value) per interested FA; one deterministic
  resolution pass, marquee-first (descending org-independent market value,
  ties → player id). Offer = `card_view(org, player)` valuation (007 seam)
  × need weighting × **competitive premium** (more suitors → higher price),
  budget-bitten under **penalty-soft** budgets (above-comfort offers are
  legal; AI pays a steep configurable utility penalty, humans get loud
  warnings — no hard blocks). The PLAYER chooses among offers clearing their
  floor via a per-player **preference utility** (money / winning / term /
  loyalty + seeded taste variance — the mercenary vs the cup-chaser). The
  incumbent re-signs through the SAME market with a **loyalty uplift**
  (utility-side, sized in League Config; no matching privilege). Unsigned
  players stay in the Pool; every signing is a League Tape event + audit
  record carrying the winner's utility breakdown; human-GM offers are
  pinned decisions (Assistant proposes the org's AI default). Runs day one
  for fantasy-started leagues (leftovers → market). Auction mode = parked
  opt-in (IDEAS). The market precedes the annual Draft so the draft sees
  settled rosters.
- **Draft:** annual **Draft Class** of generated prospects; preset default
  10 rounds (config knob); picks = reverse standings (configurable).
- **Fantasy draft & reallocation procedures** (added 2026-12-17): a new league
  primes rosters by **Generate** (default) or **Fantasy Draft** — snake over
  the full player pool, seeded-coin-flip order, **fresh one-year contracts**
  at pool-derived values (year-0 finances legible; no inherited dead money),
  **playable** for human seats (per-round pick screen; Assistant auto-picks
  on drop/away) and fully auto for observers. Fantasy Draft is parameterization
  #1 of a general **Reallocation Procedure** engine — pick order rules,
  eligibility/protection, position-cap legality (rejected pick → forced
  re-pick, deterministic), pace (local indefinite / networked shot clock
  regime), **leftovers → FA Pool** (day-0 market: S-C's cold-start fix).
  **Expansion draft** and future **Rule 5** are the same engine's other
  parameterizations — one wall, named doors (the house pattern again, cf.
  ADR-0019: one engine, variants as data). AI drafting = the ranked-value
  front-office engine (T-048) under a draft value table.
- **Prospects:** develop on **abstracted per-Farm-Level tracks** (dev rate,
  class quality). This is the base; S-E may replace a level's abstract dev
  with simmed play (ADR-0010). Application timing: automatic on day-advance
  (default) **or manually triggered at any point in the season** — the day
  cursor is the hook; dynasty-manual is a preference, not a subsystem
  (old_spec_3 ask, 2026-12-22).
- **Dynasty:** seasons chain — contracts run out, attributes age/develop
  year over year, age-based retirements, new Draft Classes, career records
  accumulate; Hall of Fame at retirement milestones. Morale/personality:
  absent, schema-ready (records shaped for a later layer).

## 5. Phase S-D — Trades

- **B2:** trade value model + legality checks; AI-initiated offers and
  human-built proposals; simple, explainable value logic (team control
  years, surplus value, need/depth).
- **B3:** negotiation UX — counteroffers, accept/reject; AI posture varies
  with budget pressure and standings position ("sell at deadline").
- Deadline date flag drives league-ops and AI posture around it.

## 6. Phase S-E — Simmed minors (optional, ADR-0010)

- Each **Farm Level** in League Config carries `simulated: false | true`
  (default false). True = that level plays real leagues on the *same engine*
  as S-A (schedules, rosters, stats, boxscores) — no forked minors code.
- Simmed play replaces abstracted development for that level (never both):
  prospect attribute growth keys off playing time + aging curves, stats
  accrue for real.
- Minimal UI: minors standings, rosters, box-score browse. No minors
  broadcast view; watch tapes instead.
- A CPU budget gate (T-060) benchmarks a simulated-minors season; if it
  blows the budget, the preset keeps it off and the number gets documented.

## 6A. Phase S-F — Formats & Tournaments (amended 2026-12-17; ADR-0019)

**Grammar (built during S-A — the postseason is a preset of it, not parallel
logic):** a **Format** is an ordered list of **Stages**; each stage declares a
type (**RoundRobin | SingleElim | DoubleElim**), a **Cut** (top N advance by
seed), **series** length (best-of-1/3/5/7, with home-pattern field: 2-2-1-1-1,
2-2-1, 2-1, alternating), and a **seed rule** (reseed by standings | fixed
bracket).

**Extensibility contract (user condition, made structural):** every stage type
is a plugin that *consumes a seeded entrant list and produces a seeded result
table*; configs carry a `format_version`, and leagues store their Format by
value (006 discipline) — so **Swiss** or new stage types can be added later
additively, and old saves/tapes replay under the values they were saved with.

**Shared spine:** the stage runner, series accumulation, and clinch logic live
in ONE engine; bracket games are ordinary games with derived seeds (ADR-0009)
— determinism, tapes, and standings discipline untouched. League Tape gains
`series_clinched`, `bracket_advance`, `tiebreak_game_scheduled` events.

**Tiebreak chain (the named swamp, shaped):** configs carry an ORDERED
CRITERIA list — head-to-head %, run differential, group/division record,
seeded-PRNG coin flip (tape-safe), one-game playoff as a real derived-seed
game. The default chain reproduces this spec's original default (h2h →
one-game playoff). MLB's real tiebreaker procedures are deferred **as a chain
customization** (rulebook arc), i.e., an unlockable door by data, not code.

**Tiebreak chain ≠ tie game (added 2026-12-17, ADR-0025):** the chain ranks
*teams*; a **tie game** (`tie_after_innings`, 001 T-156/T-157) is a game
result — recorded T, W% = W/(W+L+T), and feeds the chain as a shared head-to-
head datum. Tie-able profiles are allowed for round-robin stages (a group
stage that cannot draw is a bracket in disguise) and rejected for elimination
stages at setup.

**Preset #1 — MLB October:** WC3 → LDS5 → LCS5 → WS7, reseeding, 2-2-1-1-1.

**Beyond the season (S-F proper):**
- **Exhibition series:** any two clubs, best-of-N, records-only — doubles as
  the playoff-simulation toy (matchup × curves is just config).
- **Standalone cup:** any set of clubs, any Format, own calendar & records;
  transactions frozen by default; own rules-profile reference.
- **Double elimination:** loser bracket, standing-seeded byes, rest gaps via
  existing fatigue rules; **no bracket reset** (default) — a "reset" mode is
  deferred by name as a config flag.

**006 surface:** the schedule-spec designer exposes format presets and custom
stage authoring; the league wizard gains a Format step (editor-first — no
file-hand-editing required).

**Named deferreds:** Swiss stages (enabled by the stage contract, no consumer
yet); mid-season invitationals (calendar integration); composite-team cups
(all-star roster model); full stage DAGs (DSL-shaped); bracket reset; MLB
real tiebreakers.

## 8. Determinism & persistence

Per **ADR-0009**: league state is canonical in rusqlite (autosave per
advanced day); determinism extends via *derived game seeds* (league seed +
date + matchup), a **League Tape** log of league-ops and seat commands, and
spec-001 per-game tapes. Tuning Hash guards any league run across sim
versions. Scouting reports, fatigue state, and development are all seeded
functions of recorded data — never wall-clock or RNG-stream drift.
Calibration note: a full season of adaptive AI is itself a calibration
surface — harness preset "season drift" check (bands must hold in month 6,
not just month 4).

## 9. Explicitly deferred

Full injury system; deep endurance/slump dynamics; awards ceremony screen;
service time/arbitration/option-year legality; revenue/economy sim; morale
& personality systems; networked-seat transport; expansion/relocation/
relocation; full minors presentation layer; fully custom league creation
beyond presets (**now owned by spec 006**); historical-era leagues;
tournament-side: Swiss stages, mid-season invitationals, composite-team cups,
full stage DAGs, bracket reset, MLB real tiebreaker procedures (chain
customization). Umpire pool & game assignments (feature design in
`docs/IDEAS.md`; the adjudication seam is DONE — ADR-0021).

## 10. Risks

- **Day-advance performance:** 30×162 ≈ 4,860 games/season. Mitigated by
  headless speed + parallel days; decided by T-039 measurement, not hope.
- **Scouting feedback loops:** adaptive AI can drift the run environment
  mid-season; season-drift calibration check is mandatory (T-035/T-037 exit).
- **Front-office AI cringe:** weak ranked-value signings or trade logic read
  as unreality on every sim day; B1/B2 ship with explainable decision logs
  (why the AI signed/declined) so it's debuggable and reviewable.
- **Config explosion:** league-config × preset test matrix; CI sims one
  quick preset fully + smoke-runs others.
- **Simmed minors cost creep:** gated by T-060; default OFF is a product
  decision, not a cop-out.

## 11. Worklist (continues spec-001 IDs)

### S-A — League Shell
- [ ] T-030 League config schema + presets (MLB mirror, 12×86, 10×50)
- [ ] T-031 Schedule generator (series shapes, balance, group weights)
- [ ] T-032 Season DB: leagues/clubs/schedule/standings/day-cursor; derived game seeds (ADR-0009); standings/leaderboards honor the competition tag (T-165, 001 P8)
- [ ] T-033 Day-advance engine: day-step, sim-to-offday, parallel day batches
- [ ] T-162 Manager individuals (ADR-0027): generated per club (006 name pool, seeded archetype vector), career ledger (games managed, W-L, postseason, awards) accumulating from season one; names in broadcast/UI/Tape attribution; assistant + fallback decisions run under the club's manager personality; hiring/firing/ejections stay named doors
- [ ] T-163 Personality rollout test: seeded variety across league archetypes (no monoculture), ledger correctness across dynasty rollover, sweep across generated personalities keeps run-environment bands green
- [ ] T-034 IL v1: durability attribute, seeded stints, roster legality vs IL slots
- [ ] T-035 Recovery fatigue: workload model, degrade/recover curves, late-season band tuning
- [ ] T-036 Season aggregates: SQL views (player/team stats, standings, leaderboards, game logs)
- [ ] T-037 Scouting pipeline: tendency aggregation → Manager AI/pitch-call consumers → UI panel
- [ ] T-038 Season browser UI: standings, schedule, leaders, archive, watch-any-tape
- [ ] T-039 Perf gate: measure headless league-day + full season; publish budget

### S-B — Seats in a season
- [ ] T-040 Seat Table: per-club AI/local-human (+ reserved remote), pre-season assignment
- [ ] T-041 In-season Manager Seat UX wired to day cadence
- [ ] T-042 Mid-season hand-off/pick-up; god-mode toggle; hot-seat
- [ ] T-043 Opt-in Assistant: rules-driven lineups/rotation/closer/rest
- [ ] T-044 All-Star break (flag): formula rosters + simmed exhibition
- [ ] T-045 Remote-seat contract tests (shape only, no transport)

### S-C — Franchise core
- [ ] T-046 Contracts + Soft Budgets; FA eligibility from contract expiry
- [ ] T-047 Waivers v1: designation, claim window, inverse-standings priority, FA Pool
- [ ] T-048 AI front office: FA market participation (offers via ADR-0026 mechanics, T-158–T-160), budget respect, depth-aware; decision logs
- [ ] T-049 Draft: generated Draft Class, default 10 rounds (config), reverse-order picks, signing
- [ ] T-050 Abstracted prospect development per Farm Level
- [ ] T-051 Dynasty year rollover: aging, retirement, records, HoF, new league year
- [ ] T-052 Reserved player fields (service time, options) + morale-ready schema note
- [ ] T-053 Season save/restore + autosave checkpoints (ADR-0009)

### S-D — Trades
- [ ] T-054 Trade value model + legality; AI-initiated and human proposals
- [ ] T-055 Negotiation UX: counters, accept/reject, budget/standings-driven AI posture
- [ ] T-056 Deadline flag: league-ops behavior + AI sell/buy posture

### S-E — Simmed minors (optional)
- [ ] T-057 Per-level `simulated` toggle; minors leagues reusing League Shell machinery
- [ ] T-058 Prospect stat accrual replacing abstract dev; promotion/demotion wiring
- [ ] T-059 Minors minimal UI: standings/rosters/boxscores
- [ ] T-060 CPU gate: benchmark simulated-minors season vs budget; document default

### S-F — Formats & Tournaments (added 2026-12-17; grammar tasks sequence into S-A)
- [ ] T-129 Format grammar schema: stage types RR/SE/DE; cut rules; best-of-N + home patterns; seed rule; `format_version`; stored by value
- [ ] T-130 Stage/series engine (SEQUENCES INTO S-A): seeded-table plugin contract; series accumulation, clinch; derived game seeds
- [ ] T-131 Tiebreak chain: ordered criteria data (h2h %, run differential, records, PRNG coin flip, one-game playoff); default = legacy behavior
- [ ] T-132 League Tape bracket events: `series_clinched`, `bracket_advance`, `tiebreak_game_scheduled` + replay determinism tests
- [ ] T-133 MLB October preset #1 (WC3→LDS5→LCS5→WS7, reseed, 2-2-1-1-1) wired into league presets
- [ ] T-134 Double elimination: loser bracket, seeded byes, rest gaps; bracket-reset left as named deferred flag
- [ ] T-135 Standalone cups: club picker, own records/rules profile, transactions frozen
- [ ] T-136 Exhibition series (two clubs, best-of-N) incl. playoff-sim entry
- [ ] T-137 006 integration: format presets + custom authoring in schedule-spec designer; wizard Format step
- [ ] T-138 Bracket & series UI: playoff bracket viewer (SE in S-B era); DE loser-bracket presentation here
- [ ] T-139 Format test matrix: golden sims per preset; chain tests; DE table; champion-determinism-from-tape

### S-C additions — FA market (added 2026-12-17, ADR-0026)
- [ ] T-158 Sealed market procedure: simultaneous best-offer filing, competitive-premium formula (suitor-count k, calibrated), single deterministic pass marquee-first with re-validation against running budgets, unsigned → Pool; League Tape events + per-signing audit record (offers, winner, utility breakdown); no-first-mover property test (permuted filing order → identical outcomes)
- [ ] T-159 Preference utility: floor (age/value-derived); money / winning (contender proxy) / term / loyalty factors + seeded per-player taste; loyalty uplift applied to incumbent, League-Config sized; sensitivity tests (uplift off → poaching rate rises; taste variance visible across seeds)
- [ ] T-160 Budget bite + human seat + matrix: penalty-soft budget wiring (utility penalty curve for AI; warning UI for humans); human GM offer screen (pass/amount/term, AI default suggestion, decision pinned); market determinism golden (state+config+seed → identical signings, contracts, budgets); pipeline order test (rollover → expiries → market → draft); fantasy day-0 market sanity (leftovers signable, AI front office fed)

### S-A additions — format-dependent rules (added 2026-12-17, ADR-0025)
- [ ] T-157 Tie-game semantics + auto_runner engine: T results in boxscores/standings, W/(W+L+T), chain consumes head-to-head ties; elimination stages reject tie-enabled profiles at setup (hook from 001 T-156); auto_runner places a configured runner per half-inning from a configured inning (default OFF); `seven_inning` preset (regulation 7, no auto_runner, no ties); tests: round-robin groups with draws, elimination rejection, auto_runner run-environment sanity

### S-C additions — game-day rosters (added 2026-12-17, ADR-0024)
- [ ] T-154 AI game-day composer: deterministic engine step at game setup (seeded, decision-logged; excludes IL per T-034, respects rest rules from S-E when active); human composition via LockLineup's optional game-day roster; live-mode composition phase on the standard shot-clock regime with composer fallback
- [ ] T-155 Game-day roster test matrix: composer determinism from tape; strict containment (no sub beyond game-day set; position-player-catcher edge reachable); replay closure over human-composed rosters; 27th-man-style per-game size stays a deferred knob (profile-level only in v1)

### S-C additions — fantasy draft (added 2026-12-17)
- [ ] T-141 Reallocation procedure engine: seeded order (snake/coin-flip/reverse, config), eligibility/protection, position-cap legality + deterministic re-pick, pace regime, leftovers→FA Pool; league-ops tape events
- [ ] T-142 Fantasy draft: wizard priming step (generate | fantasy draft, 006 integration), fresh-contract rule, playable pick screen + auto-pick fallback, observer auto mode
- [ ] T-143 AI draft value table on the ranked-value engine (T-048); draft test matrix: snake determinism from tape, legality sweeps, day-0 FA market sanity
