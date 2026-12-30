# Attribute model and curve tables arrive unwitnessed — digests move only when curves shape play

- **Status:** Accepted (2026-12-25, T-011 grill round — maintainer ruling,
  all recommendations adopted; the machinery shipped the same day)
- **Amends (clarifies):** ADR-0006 (curve tables are data hashed into
  the Tuning Hash — this ADR rules *when* the slots start riding, not
  *whether*); the T-006 "pinned-empty until P3 / MUST bump" comments,
  which assumed the bump rode the first P3 commit
- **Relates to:** spec 001 §7 (the model), §4 (the seam's draw sites),
  ADR-0002 (float door), GLOSSARY "Curve Table"/"Curve Set"/
  "Breakpoint"/"Attribute Model"/"Arsenal Entry", T-008/T-009 (seam),
  T-016 (the curve-live moment), T-011/T-012

## Context

T-011 lands the §7 attribute model and the probability curve tables.
Three surfaces make its *sequencing* a decision, not an implementation
detail:

1. The **Tuning Hash registry** (T-006) reserved a `CURVE_TABLES` slot
   (named-empty) and an `ATTR_MODEL` version (pinned `0`) "until P3" —
   and T-011 *is* P3's first task. Filling the slots at T-011 moves
   every witness (checkpoints, walls) while **zero games change**:
   every draw is still placeholder-uniform until the wiring swap.
2. The **seam law** (P3 ruling: "swap curves, keep the seam") freezes
   where tables enter the pipeline, not their shape — but whatever
   shape the tables take becomes canonical bytes the day a witness
   first rides them.
3. The repo's realism doctrine (T-008): "P4's bands, not taste, own
   realism" — there are no calibrated curve values to ship yet.

## Decision

1. **T-011 is data + evaluator, nothing else.** Attribute types, curve
   format, canonical encoder, pure tested evaluator; zero draw-site
   change, zero digest movement, zero golden re-bless. Curve wiring
   into draws is T-016's deliberate, loud event.
2. **Witnesses record what shaped the game.** `CURVE_TABLES` stays
   named-empty and `ATTRIBUTE_MODEL_VERSION` stays `0` until a draw
   actually consults a curve — then both fill **together** at the
   curve-live moment (T-016), so one re-bless moves every witness once
   and every digest keeps its meaning.
3. **Curves are piecewise-multilinear over breakpoints**: per-axis
   strictly increasing knot vectors, cell-wise multilinear, **clamped**
   flat outside the domain. Evaluating exactly at knots/corners returns
   table values *exactly* (the weight 1.0/0.0 law); summation order is
   fixed (ascending corner index), keeping the evaluator bit-deterministic
   on pure `+ - * /` — the `sim::math` door is not touched, because the
   evaluator needs no transcendental.
4. **Closed slot registry mirroring the seam.** `CurveSlot` names the
   eight existing rate fields (four `PitchTables`, four `PlayTables`).
   Discriminants are permanent wire ids — **append-only, never
   renumber**. §4.4 contact-quality slots append the day a draw
   consumes one; an open string-keyed map was rejected (typo'd ids
   pass construction, no completeness checking).
5. **Attributes are `u8` validated `0..=100`** — identity-bearing data
   keeps exact equality; curves widen to `f64` at evaluation. Off-scale
   is a loader finding, never a clamp.
6. **Canonical payload = raw IEEE-754 `f64` little-endian**, strict
   field order, `BSIMCTB1` magic, validated construction. Data is Rust
   consts (no parse round-trip), so representation stability is free;
   a fixed-point scale constant was rejected as invented precision.
   Because the payload is unwitnessed until T-016, the format stays
   cheap to evolve; the magic digit is the pre-paid bump path.
7. **No product tables ship.** `CurveSet::empty()` is the product
   state; test fixtures are the only data. Shipping flat 0.5 mirrors or
   hand-tuned starters would put taste where P4's bands rule.
8. **The roster entry stays frozen.** Hands and positions remain on
   `library::roster::Player` (the M2 ruling); `content::attr` carries
   only the numbers — a second source of truth would cost drift. The
   arsenal (`ArsenalEntry`) reuses the sim's `PitchType`: one taxonomy,
   no content-level tag to map or drift.

## Considered Options
- **Fill the hash slots at T-011** (the T-006 comment's literal
  reading) — rejected: a re-bless that carries zero gameplay meaning
  trains reviewers to wave digests through, and spends the one loud
  re-bless event twice.
- **Split fill (`ATTR_MODEL` now, bytes when live)** — rejected: two
  slot lifecycles is a permanent reading burden for no witness gain.
- **Parametric (logistic/tanh) curves** — rejected for MVP: smoother,
  fewer numbers, but transcendental round-trips in the digest path and
  tuning diffs as parameter soup instead of visible shape.
- **Hand-rolled content parser / serde into content** — rejected:
  serde is persist-scoped by the dependency ledger and quarantine; the
  file format rides persist with the T-164 loader (ADR-0030 posture),
  leaving T-011 with zero dependency movement.

## Consequences
- Between T-011 and T-016 the curve machinery is real code with no
  product input — it is kept honest by the golden-byte and evaluator
  tests, and it means the T-016 tuning commit carries *exactly one*
  witness-moving event: slot fill + version bump + wall re-bless,
  together, loudly.
- The T-016 curve swap will re-shape the games (walls re-survey); the
  pinned wall seeds under placeholder draws are expected to need a
  full re-bless + re-survey, per the T-010 handoff note.
- A second curve shape (smooth families, if tuning ever wants them) is
  a format decision, not this ADR's — pre-witness it is free,
  post-witness it rides the magic digit.
- The slot-fill ruling is the *witness-meaning* law in concrete form:
  a digest records what shaped the game, never what merely exists.
  Future tuning surfaces inherit that reading.

## Addendum (2026-12-30 — PR #37 review round)

Maintainer review corrected two shape calls in `content::attr`, before
any witness or consumer exists — the pre-witness window paying for
itself the first time it was needed:

1. **The hitting block is universal.** Teams are rules-agnostic
   content (ADR-0017/0009): any player object can meet any ruleset
   (single non-DH conference; an exhibition run under a no-DH
   profile), on-demand generation is forbidden by library-first, and
   the real-data importer has *no source* for a modern pitcher's
   hitting anyway — synthesis is the generator's job (T-013), not a
   model exception. `PlayerAttrs.hitting` is required; the type system
   retires the unrepresentable no-block state.
2. **One fielding number per player; `fielding (mound)` deleted.** The
   review argument: special-casing the mound's defense while no other
   position gets its own number was an unprincipled asymmetry — right
   field is no more "fielding" than first base. The consistent shape:
   one stored skill value, with primary/secondary/elsewhere position
   context entering as curve *input* (T-016 tuning data). Named doors
   kept unlockable: per-position fielding maps (heavier model, the
   importer/fog cost to justify first) and **throwing accuracy** as an
   independent input dimension — the cannon-arm/wild outfielder vs
   weak-arm/pinpoint second baseman pair says accuracy is a v2 field
   candidate, not a reweighting of `arm`×`fielding` (parked in IDEAS,
   promote trigger: T-016).

"v1 = spec 001 §7" stands unchanged as a claim — §7 was amended in the
same commit, so the model still mirrors the spec verbatim; what moved
is the spec.
