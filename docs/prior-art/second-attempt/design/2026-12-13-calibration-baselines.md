# Calibration & Baselines — Design

Status: proposed — for maintainer approval. Fourth subsystem session; companion ADR-0008. Upstream:
the Attribute model (the numbers and their calibration claims), the Rulebook model (the events and
the default rule set), the wedge (goal 5 and the "outside agreed bands" acceptance line this doc
finally defines).

## Intent

Define quantitatively what "a baseball game" means, how the Sim's math keeps it that way, and what
the regression net checks. The maintainer's thesis, adopted verbatim as the design's spine:
**results are logically attached to inputs, not forcibly tracked to some imaginary "target."**
So: the mapping formulas are the truth of how the game plays; **Baselines are health checks on
those attachments, never the cause of them.**

One line: interpretable formulas attach every outcome distribution to named Attributes; a committed,
versioned Baseline says when the attachments start lying.

## Goals

1. A binding baseline: the **current game (2024–2026)** — a committed table of numbers with a
   provenance block (endpoints, derivation date, season range). CI never fetches; the sim never
   reads it at all.
2. The mapping architecture: closed, interpretable functional forms from Attributes (plus matchup
   gaps, rule variants) to every resolution distribution parameter — the families here; the
   coefficients as reviewed, versioned data.
3. The **all-50 anchor invariant**: a synthetic league of average-starter sheets reproduces the
   binding baseline within bands — self-consistency of "50 = average major-league starter."
4. The check stack: anchor (binding), archetype percentile guardrails (binding, wide), property
   tests (monotonicity/sanity), plus the wedge's golden replays unchanged.
5. Determinism integration: the calibration table joins the version-stamp spine — it is an input
   to replay, exactly like the Rulebook and the physics version.
6. The future your way: multiple baselines later; **user-tweaked baselines bind nothing** — they
   flavor a user's league while CI keeps its fixed ground truth.

## Non-goals

- Fit-from-data (ADR-0008 considered and rejected — see Approaches).
- Player-level binding gates; real-player data import (wedge non-goal stands).
- Calibration "eras" as game content (a vintage baseline is a future row, not a mode).
- Tuning UIs; interactive what-if tooling beyond the harness CLI.
- Game-balance philosophy beyond the reference population: fantasy rosters skewing their own
  scoreboards is the feature.

## Anti-goals (failure even if it works)

- A coefficient nobody can explain — B's black box creeping in through C's side door.
- Any live data fetch inside CI or the Sim.
- Bands only the harness's author dares to move.
- A fantasy league "passing" CI by retargeting CI.
- HR derbies and no-hit droughts escaping the bands for sensible sheets (the wedge anti-goal,
  inherited — the bands exist precisely to catch this).

## Approaches (the decided fork)

- **A — Interpretable functional forms, tuned** *(chosen)*. Hand-written closed formulas per
  outcome; tune against the anchor invariant; check archetypes against measured percentile bands.
  *Trades:* slower to build; every constant reviewable — "solver tuning = gameplay" (ADR-0005's
  phrase) demands legibility, and a balance pass reads like equations instead of vibes. The
  maintainer's reason: logical attachment of inputs to outputs.
- **B — Fit from Savant** *(rejected)*. Regress outcome models on real player data with our
  Attributes as latent inputs. It is an inverse problem — Statcast measures outcomes, our
  Attributes are inputs — so it fits causes to effects with our invented vocabulary wedged between;
  the result is a black box a maintainer cannot veto meaningfully.
- **C — Search-based tuning** *(rejected as architecture, adopted as helper)*. Random/genetic
  search over constants minimizing band violations overfits the bands (passing tests ≠ right
  baseball) and explains nothing. Demoted: search may **propose constants inside A's
  parameterization**; every proposal lands as a formula-level, reviewable change.

## Model

### The Baseline

`modern-2026@1` — a committed table (data file, versioned by the same stamp discipline as code)
with a provenance block naming each source endpoint (Baseball Savant leaderboard CSVs; percentile
rankings for archetype bands) and the derivation date. Families, not final numbers (values and
widths land with the harness):

- **Event rates**: K%, BB%, HBP%, in-play outs, SB attempts/success, errors.
- **Batted-ball distributions**: exit velocity, launch angle, pull/center/oppo, hard-hit% and
  barrel% — matching Savant's own columns so the oracle speaks our taxonomy (as designed in the
  Attribute model).
- **Pitch-level**: swing%, zone%, **chase%** (the Chase dial's direct leash), first-pitch swing%.
- **Game-level**: runs-per-game distribution — the wedge's "variety-within-reason" acceptance axis
  expressed as a band on game-score spread, catching blowout-fests and 1-0 slogs.

Bootstrap note (builder): initial band widths derive from binomial sampling noise at the harness's
batch size plus era drift; **tightening is a deliberate act** (balance pass + maintainer sign-off),
never a silent ratchet (§46b discipline inherited).

### The mapping architecture

For every resolution distribution parameter: one closed-form mapping — bounded inputs (Attributes,
handedness gaps, variant flags), named coefficients, human-readable (logistic in gaps, piecewise
linear, and friends; exact families are the builder's choice). Two completion properties, checked
by CI:

- **No orphan Attributes** — every Attribute in the model feeds at least one parameter (the
  Attribute doc's "one named consumer" rule finally gets its machine check).
- **No silent constants** — every coefficient in the resolution math lives in the calibration
  table; a hard-coded magic number in resolution code is, by definition, untunable and fails review.

The table is **data, versioned, and part of replay identity**: Game Records stamp
`rulebook@ver · calibration@ver · physics@ver` (ADR-0005 discipline extended, not invented).
A coefficient change therefore changes replay bytes — and the test suite proves it (below), which
is the spine proving it watches.

### The check stack

1. **Anchor (binding)**: a synthetic all-50 population plays the harness's batch of N games; the
   aggregate distributions land inside `modern-2026@1` bands. This is what the tuning loop drives,
   and what CI fails on regression.
2. **Archetype guardrails (binding, deliberately wide)**: the Attribute doc's five archetype
   sheets land in percentile bands derived from their real-measured equivalents (the hacker's K%
   and HR% in the high-high band; the contact machine's opposite-field rate in-band; et cetera).
   Wide because invented players are not real players — narrow here would calibrate fiction to
   fiction.
3. **Property tests**: monotonicity sweeps via proptest — raising Power, Contact ceteris paribus
   never lowers HR rate; raising Eye never lowers BB-for; sanity bounds at scale extremes (an
   all-90 staff does not crash into nonsense; it just plays ridiculous baseball within stated
   limits). Golden replays (wedge spine) unchanged beneath all of it.

### Tuning and authority

Coefficient changes are **balance passes**: PR with anchor + archetypes + monotonicity green,
plus a human-readable before/after of the touched formulas — "solver tuning = gameplay,"
operationalized. Search helpers propose; formulas dispose. A band edit is the same ceremony:
widenings and tightenings both state why in the PR, both need the maintainer.

### Multi-baseline future

A Baseline is a named, versioned object; adding `small-ball-2010@1` someday is a row. A
user-tweaked baseline for a personal league is legal data whose gate binds **nothing** — the
regression net keeps its fixed ground truth, and the user's league plays by *their* numbers. Two
binding baselines never coexist per Sim version; that is the whole complexity of "multiple
baselines," deferred cleanly.

## Acceptance (verified by)

- **Anchor green**: batch of N seeded games against `modern-2026@1` inside bands (`cargo test`,
  timeboxed budget set with the harness).
- **Archetypes land**: the five sheets in-band; fixtures from the Attribute doc's acceptance list.
- **Monotonicity suite** green (proptest).
- **The spine watches**: a negative test that perturbs one coefficient and asserts the golden
  replay bytes change — proof the calibration stamp is load-bearing, not decorative (guards must
  test their own decision path; the repo's oldest meta-pattern applies to itself).
- **No-orphan check** green: every Attribute feeds ≥1 mapping parameter; every parameter names
  its input Attributes — machine-auditable in CI, both directions.
- **Provenance verified at authoring**: endpoints live and dated in the table header at time of
  derivation; no fetch in CI or sim (grep test: no network calls on the harness's CI path —
  derivation is a separate, explicit, out-of-CI subcommand by design).

## Left to the builder

Exact functional families and coefficient names · initial values and bootstrap of band widths ·
batch size N from the target band half-widths · percentile-band construction for archetypes from
Savant rankings · harness CLI shape and report format · seed corpus governance · tuning log
format · which derived stats get their own row (xstats where Savant publishes them; plain rates
otherwise).
