# Simmed minor leagues are an optional, per-Farm-Level config mode on the same engine

Franchise needs a talent pipeline, and simulated minors are the realism
ceiling for player development — but they multiply simulation cost several
fold and drag in second-league infrastructure. We decided: prospect
development's **base is always abstracted per-Farm-Level tracks**; each farm
level in League Config carries `simulated: false | true` (default **off**),
and enabling it plays that level's games on the *same* engine as the major
league shell — schedules, rosters, boxscores, stats — with minimal
standings/roster/boxscore UI. Simmed play *replaces* abstract development
for that level; the two are never both active.

## Considered Options
- Abstracted-only forever — rejected: caps development realism below where
  the engine (a headless game machine) could genuinely go.
- Simmed minors mandatory at franchise launch — rejected: makes CPU cost
  and minors infra a blocker for the entire franchise phase; benchmark gate
  (T-060) decides defaults with numbers, not arguments.

## Consequences
- Minors must never fork engine code — a "second code path for AAA" is
  the failure mode this ADR exists to prevent; the minors league is just
  another League Config instance with cross-level promotion/demotion rules.
- CPU budget for a simulated-minors season is a published, measured number
  (spec 002 §S-E); presets keep the toggle off until the number is boring.
