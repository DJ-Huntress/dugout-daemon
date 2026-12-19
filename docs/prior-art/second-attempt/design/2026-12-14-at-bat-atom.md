# The At-Bat Atom — Design

Status: fork decided by the maintainer (2026-12-14): **hybrid pitch loop — every flow-skeleton step
present, contact adjudication a single weighted draw with replaceable internals**. Everything below
is builder calls for review, marked as such; companion ADR-0009. First event-resolution module of
the code era; sits on the B.9 spine (rng + replay harness, 2026-12-14).

## Intent

Make the first *real* decisions and prove the whole seam end to end: **attribute integers → named
formula parameters → dice (the spine RNG) → events → record bytes**. One plate appearance — the
smallest unit of the flow skeleton that decides anything — resolved against one pitcher, with the
outcome emitted into the replay encoding so it is golden-gated from day one, before anyone can
build on top of an ungated decision.

## Goals

1. A pitch-loop PA where each skeleton step exists as its own code step: pitch selection →
   location → swing decision → whiff/foul/contact → contact adjudication → result.
2. Formulas from the decided families (logistic in attribute gaps), every coefficient living in a
   named, versioned calibration input (ADR-0008 no-silent-constants from the first commit).
3. PA records as a new chunk type of the replay encoding, versioned by magic bump.
4. A provisional sanity anchor: all-50 matchups over fixed seeds land in deliberately wide draft
   bands (BB%, K%, HR share) until `modern-2026@1` and its derivation harness land.
5. Hand-rolled monotonicity spot checks (no proptest until dependency time).

## Non-goals (each with its named future owner)

- **Batted-ball distributions, exit velocity, launch angle, flight samples** — the batted-ball /
  flight session; that is what replaces the contact interior (ADR-0003's flight, ADR-0009 trigger).
- **Baserunning, fielding, errors, HBP** — later resolution modules (outcome set is open by design).
- **Stamina / pitch-count fade** — needs an outing; a lone PA has no pitch budget to fade against.
- **Full Rulebook plumbing** — hook 2's parameters exist as a defaults-carrying struct (see Model)
  but only the real-baseball default is reachable until the Rulebook loader lands (ADR-0007).
- **Trait moments** (two-strikes, first-pitch deltas) — the state machine has the count context;
  wiring Traits is a later session.
- **Decisions / Auto-manager** (hook 10) — untouched.

## Constraints (inherited, binding)

Sim sees baked integers only, 0–100, 50 = average MLB starter (ADR-0006); coefficients are
calibration-table data with the version riding in replay identity (ADR-0008); zero dependencies;
injected RNG, pure step functions, byte-identical replays (wedge doc); workspace lints and
`check.sh` unchanged.

## Approaches (the maintainer's fork, decided 2026-12-14)

1. **Hybrid pitch loop** *(chosen)*: full pitch loop; contact resolution stays one weighted draw.
   Every ADR-0007 skeleton step exists and stays; the deferred pieces replace clearly-marked
   interiors, not the shape. First formulas attach exactly to the pitch-level calibration families
   (swing%, chase%, contact/whiff).
2. *Single-roll PA* — rejected: skips the swing-decision and contact-adjudication steps the flow
   model made load-bearing; would be rewritten when pitch-level rules arrive.
3. *Full loop + batted-ball physics now* — rejected: drags exit-velocity calibration, the analytic
   integrator, and park effects into one change; three subsystem sessions colliding.

## Model

### Inputs — `Matchup` (builder)

- **Batter**: Contact, Power, Eye, Chase, Swinger, Pull, Platoon split (integers) + bat handedness
  (metadata). `Bunt` is *absent by design*: it has no consumer inside a plain PA and orphan
  discipline names its owner (the bunt-event module) rather than inventing one.
- **Pitcher**: throwing hand + repertoire array (up to 5) of `{Type, Velo, Break, Command, Usage}`;
  `Stamina` carried in the struct, documented unconsumed (needs the outing module).
- **Calibration**: a `Calibration` struct injected into resolution — the named parameter set, and
  part of replay identity. The *type* lives in `sim` (it is a resolution input); the **draft0
  values** live in the `calibration` crate (`calibration → sim` dependency direction). Version
  string `draft0` — explicitly **not** `modern-2026@1`, which arrives with the derivation harness
  and real bands (that is the harness's job, per its design doc).

### Flow per pitch (hook 2 defaults = real baseball, parameters defaulted in code)

Formula notation: `σ(k₀ + k₁·(Attr−50)/10 ± …)`, every `k` a table coefficient.

1. **Selection**: Usage weights (treated as weights, normalized) → one draw.
2. **Location**: `P(zone) = σ(a₀ + a₁·(Command−50)/10)` → one draw → in/out of zone.
3. **Swing decision**: in zone `P(swing) = σ(b₀ + b₁·Swinger/10 − b₂·Eye/10)`; out of zone
   `P(swing) = σ(c₀ + c₁·(Chase−50)/10 − c₂·(Eye−50)/10)` → one draw.
4. **Take**: in zone → `P(called strike) = σ(d₀ − d₁·(Eye−50)/10)` draw; out of zone → ball.
5. **Swing**: `P(whiff) = σ(e₀ − e₁·(Contact−50)/10 + e₂·(stuff−anchor(type))/10 + platoon)`;
   else `P(foul) = σ(f₀ − f₁·(Contact−50)/10)`; else ball-in-play → step 6.
6. **Contact adjudication (the replaceable interior, ADR-0009)**: ONE weighted draw over
   `{out, 1B, 2B, 3B, HR}`; weights from Contact, Power, Pull vs pitcher stuff; Pull tilts the
   HR/3B share. `stuff` = Velo and Break measured against per-pitch-type anchor rows in the table
   (honoring the attribute doc's pitch-type-relative anchors).
7. **Count machine**: foul = strike unless two strikes (parameter slot exists; the
   "foul-on-two-strikes is out" variant stays unreachable until the loader); 4 balls → BB;
   third strike → K (swinging/looking recorded separately); in-play → PA result.

`stuff` uses the same `σ`-gap idiom throughout so a balance pass reads as a diff of named
coefficients, nothing more.

- **Platoon split gets its consumer here** (builder): a `+(Platoon−50)/10·gapSign` term inside the
  whiff and called-strike formulas (gapSign from bat vs throw hand). One dial, one line each, and
  the no-orphans rule gains its first machine check.
- **Termination guard** (builder): a pitch-count ceiling assert (count < 100) so a probability bug
  fails loudly instead of hanging CI — physics never sees it; it is a bug detector.

### Encoding — replay magic bumps to `BSIMRPY2` (builder)

Payload becomes **typed, length-prefixed chunks** (`type: u8, len: u32 LE, body`):

- `'D'` — the existing draw streams (bodies unchanged; the v1 corpus re-frames, goldens re-bless
  once, content ids documented in the PR).
- `'A'` — **PA record**: `stream_id u64`, result byte (`BB, K_sw, K_look, out, 1B, 2B, 3B, HR`),
  pitch count `u8`, then per pitch: pitch-type id `u8`, flags (`zone, swing, whiff, foul`),
  ball/strike counts after the pitch, and the contact result byte for balls in play.

The PA's stream is `derive_seed(game_seed, pa_stream_id)` — the §53 spine unchanged: records store
seeds and events, never RNG states; flight samples, when they come, ride as new record fields
under another magic bump (ADR-0009's trigger).

### draft0 coefficient policy (builder)

Hand-set so all-50 play is roughly 2024–26-ish (BB ≈ 8–9%, K ≈ 22–23%, HR/PA ≈ 3%), labeled
`draft0` and *deliberately not* tuned to bands: the baseline harness owns tuning and numbers; the
atom's loose anchor bands only prove "not nonsense." A later balance pass replacing draft0 lands
as ADR-0008 ceremony.

## Acceptance (verified by)

- **Count-machine contract tests**: `advance(count, pitch_outcome)` as a pure function tested
  without dice (walks, Ks looking/swinging, foul-on-two-strikes, in-play endings) — the rule logic
  can't hide behind probability.
- **Golden PA fixtures** (≥6: walk, K-looking, K-swinging, HR, single, long foul battle) frozen
  under `BSIMRPY2`; re-run byte identity + seed/load-bearing asserts through the existing bless
  flow.
- **Monotonicity spot checks**: fixed-seed batches (10k PAs) — Power↑ ⇒ HR share↑; Eye↑ ⇒ BB%↑;
  Contact↑ ⇒ K%↓; Command↑ ⇒ strike rate↑, with margins.
- **Draft anchor**: all-50 population inside the stated wide draft bands.
- **No-silent-constants by construction**: resolution takes `&Calibration`; no literal numeric
  probability in resolution code (review rule; machine check lands with the no-orphans CI job).

## Evolution rules

- Contact interior replaced by flight-based resolution: **own ADR + balance pass + re-blessed
  goldens** (ADR-0005's per-event migration discipline, pre-named).
- Rulebook loader replaces defaulted hook-2 params: struct already carries them; no atom change.
- New outcomes (HBP, error) are new result bytes; chunk framing doesn't change.
- Bunt/Stamina consumers arrive with their owners and clear the documented orphan list.

## Left to the builder (for the code session)

Exact draft0 coefficients and clamp choices · chunk enum representation in Rust · whether the PA
fixture builder lives in `sim` test helpers or a tiny shared dev util · long-at-bat stat spot
checks.

## Builder check

Self-pass (no subagent tool). Nothing unanswerable found; the one item worth a maintainer's eye
while reading: the draft bands' width (wide on purpose — tightening is the harness's first act).
