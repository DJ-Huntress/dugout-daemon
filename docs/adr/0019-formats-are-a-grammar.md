# Formats are a grammar; the postseason is preset #1, and stages are seeded-table plugins

Season specs usually hardcode October: a bespoke playoff module shaped exactly
like MLB, and "tournament mode" (double-elim, pools→knockout, custom cups)
either never comes or arrives as a rewrite. We decided the reverse: a
**Format** is data — an ordered list of **Stages**, each typed (RoundRobin |
SingleElim | DoubleElim) with a Cut rule, best-of-N series length, home-field
pattern, and a reseed-or-fixed seed rule — and the season postseason *is* a
Format object, with **MLB October as shipped preset #1**. Zero bespoke
playoff logic is ever written, so every format serves the season and the cup
modes from one engine.

## Considered Options
- Bespoke postseason + later tournament mode — rejected: the named rewrite
  trap; S-A would bake MLB shape into code every other format pays tax on.
- Parallel configs sharing an engine — rejected: two schemas describing one
  concept drift, and the editor must author both dialects.
- Preset menu without a grammar — rejected: "customizable formats" becomes
  pick-one-of-five; the next format is a code change.
- Full stage-DAG grammar — rejected: DSL-shaped scope; three stage types
  already cover every baseball format we named.

## Consequences
- **Extensibility is contractual, not hopeful** (user condition): each stage
  type consumes a seeded entrant list and produces a seeded result table;
  configs carry a `format_version`; leagues store formats by value — Swiss or
  new stage types later are additive, and old saves/tapes replay under the
  values they were saved with (library discipline, ADR-0017 lineage).
- The **grammar lands in S-A** — October needs it on day one; that's the
  point of unifying. Double-elim and standalone cups wait for phase S-F.
- Tiebreakers became a **data-driven criteria chain** (head-to-head, run
  differential, records, seeded coin flip, one-game playoff) — MLB's real
  tiebreaker rulebook defers *as a chain customization*, an unlockable door
  for the rulebook arc rather than a code fork.
- Bracket games stay ordinary games: derived seeds, normal tapes; the League
  Tape gains clinch/advance/tiebreak events and champion determinism from
  tape becomes a tested property.
