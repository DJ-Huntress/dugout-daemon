# The Rulebook Model — Design

Status: proposed — for maintainer approval. Third subsystem session; companions: ADR-0007,
`2026-12-13-attribute-model.md` (the wall on what rules may never touch).

## Intent

A Rulebook is the rules a Game is played under, supplied as input data (GLOSSARY): real baseball,
a user's fantasy rules, or anything between — and "a Rulebook baked into engine shape" is a wedge
anti-goal. This session answers the question that makes the glossary entry true: **what is a rule,
as data**, such that the engine never bakes rules into its shape, fantasy rules are first-class,
determinism and replay survive, and new ideas get in without upheaval.

One line: **the engine supplies the situations; the Rulebook chooses how they resolve** —
parameters for constants, variants for adjudications, remaps for awards, all hung on a fixed flow
skeleton.

## Goals

1. A flow skeleton with named hook points; each hook holds an engine-implemented **variant menu**
   plus bounded parameters.
2. Rulebook files as **diffs against the default** (real baseball); the default rulebook ships as
   a data instance, not a code path.
3. The **event families** the skeleton emits — the Game Record's event vocabulary, now public
   contract per ADR-0006 (rule authors reach events and outcomes; nothing else).
4. A wedge coverage bar for the default rulebook (maintainer's must-haves) with a **mandatory
   simplifications list** for everything abstracted.
5. Evolution mechanics satisfying "flexible enough to add new ideas down the line."
6. Proof of expressive range: the session's ~30 example rules mapped, without leftovers, onto
   hooks.

## Non-goals

- The dice themselves: how Attributes and Rulebook combine into probabilities is the calibration
  session's artifact.
- Auto-manager semantics — **when** Decisions are raised lives here (hook 10); **how** they get
  answered well is its own later session.
- The Ballpark object's content — a sibling input read by resolution hooks (Tal's Hill is turf
  geometry, not a rule), specified when the broadcast needs it.
- Rule editor UIs, rule-sharing formats.
- Minors: League layer, per GLOSSARY — Rulebooks constrain games, Leagues decide who plays.

## Anti-goals (failure even if it works)

- The default rulebook having special-cased code that shipped data could not express — that is
  the wedge anti-goal returning by side door.
- A Rule ever naming an Attribute — the ADR-0006 wall stands in both directions.
- Rules as programs. "Scripting hooks" was considered and rejected (below); any feature that is
  "just eval a little code" is that decision in disguise.
- A variant change silently altering what an old Game Record means (violates the version stamp).
- Hook sprawl: if two hooks can express the same rule, one of them is wrong.

## The doctrine (decided; ADR-0007)

The engine implements **situations** — the fixed flow skeleton and, at each hook, a menu of
adjudication variants plus parameters. The Rulebook **selects, parameterizes, remaps**. Rules
touch events and outcomes, never the numbers behind them.

Considered and rejected: **hard-coded rules** (violates the glossary entry and anti-goal outright)
· **parameter soup** — config flags only (cannot express remapped awards or alternative catch
rules; the session's own examples break it immediately) · **true scripting** — rules as programs
in an embedded DSL (unbounded expressiveness without engine changes, but the engine becomes an
interpreter: determinism surface, validation nightmare, and the engine-shape problem just relocates
into the sandbox). The maintainer's acceptance test — "flexible enough that we can add new ideas
down the line" — is met by the evolution mechanics instead, and the session evidence: ~30
invented, weird, wonderful rules, **zero** that required inventing a new situation.

**The new-situation path** (keeps "the engine said no" permanently off the table): when a rule
arrives that no hook covers, the *hook* becomes the project — a deliberate, versioned, ADR'd
addition. Rare by evidence, first-class by process: **"not yet," never "no."**

## The flow skeleton and the ten hooks

Skeleton (fixed, engine): Game → inning → half-inning → plate appearance → pitch → swing decision
→ contact adjudication → baserunning advancement → half-inning transition → game termination.

Every hook's default variant is real baseball:

| # | Hook | Governs (session examples in parentheses) |
|---|---|---|
| 1 | Roster & eligibility | roster sizes; DH: none/universal/any-position/multiple; designated runners on/off; replaced-player re-eligibility |
| 2 | Plate-appearance law | walk = 3 balls; K = 4 strikes; foul-tip-always-out; foul-on-two-strikes-out; intentional walk procedure; balks enabled/disabled |
| 3 | Fair/foul model | standard; no-foul-ground (anything on grass/dirt is fair); fan-catches-foul (out vs. home run vs. ignore) |
| 4 | Catch adjudication | tag-up required/waived; one-bounce catch = out (the 1857 rule); reach-and-stay before a catch |
| 5 | Base awards | walk award remap (→ 2nd); HBP award remap; ground-rule double severity (2/3/4); overran-first rules |
| 6 | Baserunning freedom | steal windows (incl. steal-1st-anytime); basepath restrictions on/off; multiple runners per base |
| 7 | Inning structure & transitions | outs per half-inning (4); surplus outs carry to next half-inning; progressive extra-inning defence (one fielder removed per inning) |
| 8 | Game structure & termination | scheduled innings; tie allowed (after N); extras procedure: continue / shootout (params: batters = 3, pitches = 1, score = home runs, sudden death); mercy rule (run line + inning) |
| 9 | Defence constraints | shift allowed/banned — a positioning constraint the fielding resolution reads |
| 10 | Decision moments | which moments raise a **Decision** (pitching change, steal call, intentional walk, bunt sign): human-or-Auto answering is wedge-sealed to Auto, seam stays open |

Composition notes (builder calls, marked): parameters are bounded integers/enums only; a variant
may bring its own parameters; the shootout is variant *8b* (its internal flow is engine code
inside the termination hook, parameterized externally); hook 6's "multiple runners per base" is
a bookkeeping permission the advancement step checks, not physics.

## Event families (the record speaks)

The skeleton emits: **pitches** (with swing decision and result; in-play results carry flight
samples per the wedge), **adjudications** (how an out/award was decided — the rule variant that
fired is in the record, so a broadcast can say *why*), **base-state changes**, **substitutions**,
**Decisions and answers**, **transitions** (inning boundaries, carried outs), **termination**
(reason: regulation, mercy, tie, shootout). Full event type list and record schema: builder, in
the wedge's record design.

## Proof by the session's rule list

Every rule proposed in the design session maps to exactly one hook — the table above embeds them.
Notable stresses and their answers: the hockey shootout → 8b (procedure with parameters, not a
new situation) · progressive man-down extras → 7 (+ 1's minimum fielder count) · designated
runners → 1 (a rule-gated auto-substitution; interacts with hook 10 only through re-eligibility) ·
fan-catches-foul → 3 (an adjudication of an existing situation) · surplus-out carryover → 7
(the transition is a situation the skeleton already visits). Minors, the one "serious" entry,
resolved outside the Rulebook entirely — League layer — which is itself evidence the seam is in
the right place.

## Default rulebook coverage (wedge)

**Must be simulated and visible** (maintainer list): infield fly rule, dropped third strike,
intentional walk, pickoff attempt, bunt attempt, rundown. These become golden-seed fixture
requirements: the wedge's demo game must *contain* them.

Everything else in the Official Rules that the resolution layer collapses into outcome
probabilities must appear on the default rulebook's **simplifications list** — each entry naming
the hook that swallows it and the approximation used. Abstracted may never silently mean forgotten.

## Rulebook files (illustrative; final syntax is the builder's call)

```text
rulebook:
  name: Shootout Ball
  inherits: baseball-real@1        # diffs against the default, no cycles
  termination.extras_procedure: shootout { batters: 3, pitches: 1, score: hr, sudden_death: true }
  pa_law.walk: { balls: 3, award: second }
  fair_foul.model: no_foul_ground
  baserunning.steal_1st: anytime
  defence.shift: banned
```

Validation at load: unknown hook/variant/parameter → refuse the file; parameters checked against
variant schemas; cross-constraint warnings (e.g., designated runners + re-eligibility oddities)
never block, only explain.

## Evolution mechanics

- **Variant menus are additive forever.** Adding a variant or a parameter is adding a pitch type:
  old Rulebooks still resolve; old Records still replay. Nothing is deleted, only tombstoned.
- **Records carry their Rulebook name + version** — the ADR-0005 physics-stamp discipline, applied
  to rules: a shootout game from 2026 replays correctly after the shootout gains parameters.
- **New hook** = engine change with its own ADR (the new-situation path above).

## Acceptance (verified by)

- **Default rulebook is data**: zero engine code paths branch on "is this real baseball"
  (review + a test that loads it through the same validator as a fantasy file).
- **Session corpus compiles**: every rule from this session exists as a fixture Rulebook — the
  loader accepts all, a seeded game plays under each, records replay byte-identical (`cargo test`).
- **Wedge must-haves appear**: golden-seed fixture games contain infield-fly, dropped-third-strike,
  intentional-walk, pickoff, bunt, and rundown events.
- **Replay integrity**: rulebook + rosters + seed → byte-identical Record (inherits the wedge's
  determinism criterion).

## Left to the builder

Full event type list and record schema · variant ids and parameter names · rulebook file syntax
(the sketch is YAML-ish; TOML acceptable) · the simplifications appendix for the default set ·
validation diagnostics wording · shootout internal flow (batting order choice, tied-after-N-batter
mechanics) · fixture seed search for the must-haves.
