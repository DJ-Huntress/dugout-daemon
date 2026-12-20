# 20-80 grades are a derived view; the sim keeps private attributes

Date: 2026-12-17
Status: Accepted
Specs: 007 (defines), 001 (attributes), 002/005/006 (consumers)

## Context

The sim's attribute model (001 §7) is 0–100 with data-tunable curves —
engineer-facing, calibration-facing, physics-of-the-curve facing. Real
scouting talk — the vocabulary fans, scouts, and broadcast desks actually use
— is the 20-80 scale: 50 = league average, 10 points = 1σ, named tools,
overall grade. The old spec (D60) specced a 9-subskill rating layer; our
trunk had a parked 20-80 display idea awaiting "the first card-display
surface that needs it." The Scouting Fog (ADR-0022) is that surface, and
bands must wrap *something* — the choice of unit is architectural.

## Decision

1. **One vocabulary, derived.** A **Subskill layer** — 9 subskills on the
   20-80 scale (position: power / contact / eye / speed / defense / throwing;
   pitcher: stuff / control / durability) plus the **Composite C** (overall
   grade) — is a pure function of the 0–100 attributes (+ position, +
   calibration tables). No subskill is stored independently; a card never
   forks into two truths.

2. **The bands, the display, and the valuation all read subskills.** The Fog
   bands per-subskill (tier-keyed widths + scoutability); scouting/broadcast/
   editor surfaces grade in 20-80; front-office valuation (the ADR-0022 seam)
   is component-aware over the subskill view (a power-starved org overpays
   power). The 0–100 attributes remain the sim's private working units.

3. **Calibration contract.** Each subskill's league distribution ≈ N(50, 10)
   is a generator/calibration invariant; the composite C is the single sort
   key where one number is unavoidable (protection sorts, game-day
   composition default). The WAR-anchor table (80 = 7.0 … 35 = replacement
   0.0) is a calibration target for market curves, not runtime code.

4. **The derivation is versioned.** Subskill functions + tier/anchor tables
   are Tuning-Hash-family versioned content: a re-derivation changes
   posterior → valuation → league evolution, and must announce itself.

## Consequences

- Draft boards, GM screens, editor cards, and announcer soundbites finally
  share one number system; "fringy" (47.5) and "plus" (60) become legal
  display vocabulary everywhere.
- Position-relative grading (an arm at SS ≠ at 1B) is a derivation rule, not
  data duplication.
- Two-layer discipline has a cost: curve calibration stays in 0–100-land
  while scouting UI lives in 20-80-land; the derivation tables are the bridge
  and join the calibration surface that needs golden coverage (007 tests).
- The parked 20-80 IDEAS entry is absorbed and closed.
