# Plate appearances run the pitch loop now; contact adjudication is one replaceable draw

The first event-resolution module (the at-bat atom) runs the full pitch-level loop of ADR-0007's
flow skeleton — pitch selection, location, swing decision, whiff/foul, count state — so the
load-bearing steps exist as code from the first decision ever made, while contact adjudication
stays a single weighted draw over `{out, 1B, 2B, 3B, HR}` whose **interior is replaceable**:
batted-ball physics, flight sampling, and park effects swap in beneath it later without reshaping
the skeleton or the seam. PA results enter the determinism spine as typed chunks (`'A'`) of the
replay encoding, magic bumped to `BSIMRPY2`, with coefficients from an injected calibration input
versioned `draft0` — hand-set to "not nonsense," explicitly not `modern-2026@1`, whose harness
owns tuning.

Considered Options: **Single-roll PA** — rejected: it skips the swing-decision and
contact-adjudication steps the flow model made load-bearing and would be rewritten when
pitch-level rules (foul variants, intentional walk procedure) arrive; cheap in a way that
compounds. **Full loop + batted-ball physics now** — rejected: three subsystem sessions in one
change (exit-velocity calibration, the analytic integrator, parks), and it pre-emits flight
decisions that belong to their own design session. **Hybrid pitch loop** *(chosen, the
maintainer's call 2026-12-14)*: the whole seam — attribute integers → named formulas → seeded dice
→ events → record bytes — lands under the golden gate, with every deferral a marked interior, not
a missing step.

Consequences accepted: draft0 coefficients and deliberately wide draft bands stand in until the
baseline harness lands (tightening is its first deliberate act); `Bunt` and `Stamina` remain
documented orphans whose consumers own them (bunt-event module, outing module) rather than being
force-fed into a lone PA; the record format takes its first magic bump now, setting the precedent
that record evolution is versioned, loud, and re-blessed; the contact interior's eventual
replacement is a per-event migration per ADR-0005 — own ADR, balance pass, re-goldened seeds.

Full model: `docs/design/2026-12-14-at-bat-atom.md`.

Verified by: count-machine contract tests (rule logic proven without dice), golden PA fixtures
under `BSIMRPY2` with re-run byte identity, fixed-seed monotonicity spot checks (Power→HR,
Eye→BB, Contact→K, Command→strikes), and the all-50 draft-anchor band test.
