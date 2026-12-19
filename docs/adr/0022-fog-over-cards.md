# The front office plans under fog; the game plays on truth

Date: 2026-12-17
Status: Accepted
Specs: 007 (primary), 002 (S-C consumers), 006 (creation axis), 005/003 (audience)

## Context

ADR-0021 split Call from Truth on the field: the game advances on calls, truth
is recorded alongside. The old spec (D58/D59/D40, mined 2026-12-17) contained
the same shape in the war room: front offices that never see true player
cards, acting on banded, stats-informed **perceptions**. Without it, every AI
GM is omniscient, leagues optimize instantly into static equilibrium, and
busts, bargains, and scouting controversies — the narrative substance of a
franchise league — cannot exist. With it, GM-vs-reality asymmetry becomes an
emergent story engine.

## Decision

1. **Card-View seam.** Every front-office valuation input — draft boards, FA
   offers and floors, trade valuation, GM decisions (002 T-048/T-049 and the
   S-D trade engine) — reads the **Card View**: the organization's posterior
   on a player. True cards are readable by the sim (in-game), the tape, and
   calibration tooling only. Any future valuation surface that reads true
   cards directly is a review violation.

2. **Visibility axis at league creation** — `full_info | range`. **Range is
   the default**: banded subskills + recency-weighted stats refining within
   the band. `full_info` is the creation opt-out and the regression guard
   (full-info valuations must match the no-fog code path byte-for-byte).
   Frozen into league config; participates in the Tuning Hash family as a
   league-config input.

3. **The Fog is front-office weather, not game weather.** The sim, the
   Player-Agent layer, and in-game Manager AI (whose opponent knowledge is
   the tendency-based Scouting Report, T-037) consume true attributes
   exclusively. A fogged league plays identical baseball once the lineup
   card is filled in.

4. **Asymmetry is GM-vs-reality, never GM-vs-GM-data.** Bands and the public
   perception are public functions (card + calibration + seed), identical for
   every org. Organizations differ only in **interpretation** (Front-Office
   Quality Q sharpens the posterior). No org may hold hidden *data*
   advantages.

5. **Human GM seats are fogged** exactly like AI orgs of their Q — the genre
   promise. The **true-card toggle** is permitted: user-only, default off, a
   pure view (never recorded; the AI never reads it; it is god-mode-adjacent
   by posture and excluded from canonical flows).

6. **Broadcast follows the fiction** (ADR-0015's honesty rule): in `range`
   leagues the broadcast desk is a scouting desk — it may read and voice the
   **public** band/perception ("widely regarded as a 55 defender"); true
   cards are technical-audience data only. In `full_info` leagues it shows
   truth. Audience tags in the 003 filtering regime carry this.

## Consequences

- Bust/bargain dynamics are emergent, not scripted: a low-Q org overpays hot
  streaks at the top of the band; a high-Q org buys the slumped in-band
  player. Calibration (spec 007) tunes how much this costs.
- Every S-C valuation task gains a seam requirement; building T-048/T-049
  before 007 lands would bake in omniscience (the sequencing warning that
  triggered this grill).
- `full_info` mode keeps calibration harnesses, truth-comparison UIs, and
  analysts served without back doors through the fog.
- Eternal-mode perception (the hidden-trajectory extension) slots onto the
  same axis seam later — decided elsewhere, when promoted.
