# Spec 007 — Scouting Fog: perception, subskills, front-office quality

Status: DRAFT v1 (grilled 2026-12-17 — all six decisions settled; no open
questions). ADRs 0022 (fog seam) + 0023 (derived subskills). Prior art:
`docs/prior-art/OLD_SPEC.md` §9.2.6/§9.2.7/D40/D58/D59 (mined 2026-12-17).

## 1. What this spec is

The war-room fog: front offices (AI and human) plan on **perceptions**, never
true cards. The sister decision of ADR-0021 — that spec split Call from Truth
on the field; this one splits **View from Truth** in the front office. Ships
as the league-creation default (`range`), so the AI league is a league of
scouts who are wrong in different ways — busts, bargains, and hot-streak
overpays are the point, not bugs.

It also carries the **20-80 subskill layer** (ADR-0023): the shared grading
vocabulary that the Fog, the scouting UI (002 T-037 surfaces), the editor
(006), and the broadcast desk (005) all read.

**Depends on:** spec 002 (S-A league config; S-C valuation tasks T-048/T-049
are the seam's first consumers; S-D trades inherit), spec 001 (attribute
model, tape/checkpoint doctrine untouched), spec 006 (creation wizard gains
the visibility axis), spec 003 (audience tags carry the visibility classes).
**Sequence:** lands with S-C; tasks marked ◇ must precede the S-C valuation
work they gate.

## 2. The visibility axis (league creation)

- `visibility: full_info | range` — frozen at league creation into League
  Config (002 S-A), surfaced in the 006 wizard, part of the Tuning-Hash
  family (league-config input).
- `range` (default): Card View = banded subskills + recency-weighted stats
  refining within the band (ADR-0022 §2).
- `full_info`: Card View = true subskills. **Regression guard:** full-info
  valuations byte-identical to the no-fog code path.
- Eternal mode (wide prior + hidden trajectories) is the named third axis
  slot — parked (IDEAS §B), rides this seam when promoted.

## 3. Subskill layer (ADR-0023)

- 9 subskills, 20-80, + Composite C; pure function `s_i = f_i(attributes,
  position)`; tier table floor ≤45 / middle 45–60 / star 60–70 / elite 70–80
  (no perfect 80s); display half-grades (47.5 "fringy" / 52.5 "solid
  average"); defense/throwing position-relative.
- Calibration invariants: per-subskill league distribution ≈ N(50, 10);
  per-team C spread within band (draft must not break it — joins 002's draft
  invariants); WAR-anchor table as market-curve target.
- Derivation + tables versioned in the Tuning Hash family.

## 4. Bands, scoutability, and the posterior

- **Band** (per subskill, per player, public): `[s_i − w_i, s_i + w_i]`
  clipped to [20, 80]; `w_i = tier_width(s_i) + scoutability_bump`. Tier
  widths model inter-scout disagreement (elite ≈ ±2, floor ≈ ±4.5 —
  calibration table); recomputed at each season boundary, so card drift is a
  visible band shift.
- **Scoutability**: per-player hidden seeded scalar (some players are
  "obvious," some "mysteries"); small shared bump across their subskills.
- **Posterior v1 (ADR-0022 §2 / grill Q4)**: recency-weighted stats (current
  season heaviest, geometric decay) refine the estimate **within the band**,
  clamped — hot streaks push toward the top of the band, slumps to the
  bottom, nothing escapes. The full inverse-expectation machinery is deferred
  with eternal mode.
- **Composite band** derives from subskill bands; the exact composite is
  never shown in `range` (exact subskills would leak it).

## 5. Front-Office Quality (Q)

- Per-org scalar, seeded at creation; the user org's Q is user-settable at
  setup. Q sharpens the posterior: effective band narrowing ∝ Q +
  lower-noise stats weighting. A no-op under `full_info`.
- **Presentation rule (grill Q6):** audiences may see a rough **reputation**
  read (panned → praised); opponents never see numbers, and no org sees
  another's posterior. Q *improvement* (hires, upgrades) is a named door
  behind the parked revenue/economy idea (IDEAS §A).

## 6. The Card-View seam (ADR-0022 §1)

- Interface shape: `card_view(org, player) → posterior over subskills (+
  bands, + public perception)` — the ONLY valuation input for draft boards,
  FA offers/floors/utility, trade valuation, GM decisions. True-card reads
  are sim/tape/calibration territory.
- The public perception (bands + public stats read, no Q sharpening) is the
  broadcast/HUD input: announcer soundbites, "consensus boards," prospect
  rankings are **public-perception renderings** — the same number for every
  viewer (ADR-0015 honesty: in `range` leagues the broadcast desk is a
  scouting desk; truth is technical-audience-tagged).
- Twitch (004): a chat-managed club's GM decisions run on that club's
  Card View like any org; chat sees what the seat sees.

## 7. Human GM seat & the true-card toggle

- Human GM seats are fogged exactly like AI orgs of their Q (ADR-0022 §5).
- **True-card toggle**: user-only, default off, a pure view — never
  recorded, never consulted by AI, excluded from canonical flows (god-mode
  posture). Shows true subskills + C; per-pitch grade sub-view optional later.

## 8. Determinism & audience

- Bands, scoutability, Q, posterior: all seeded setup-phase facts;
  recomputable, pure functions of (card, stats store, calibration, seed,
  org). The Fog never touches the sim, the tape of a game, or Player-Agents
  (ADR-0022 §3): the same lineup card plays identical baseball fogged or not.
- Audience classes (003 regime): true card → technical/tape; public
  band/perception → everyone; per-org posterior → that org's seats +
  technical. Live-truth leakage to any non-technical audience in a `range`
  league is a fairness-bug-class defect.

## 9. Explicitly deferred (named doors)

Eternal league mode (hidden OU trajectories, inverse machinery, corrector) —
IDEAS §B, rides §2's axis. Q improvement via economy/hires — behind revenue
idea. Bounded-eternal axis slot (band prior + hidden τ) — noted, unspecced.
Per-pitch 20-80 sub-views in the true-card UI. Scouting *staff* hiring as
band-narrowing purchases (economy-adjacent).

## 10. Worklist

◇ = must precede the S-C valuation work it gates.

- [ ] T-144 ◇ Subskill layer: 9 f_i derivations + Composite C + tier/half-grade/position-relative tables (data); WAR-anchor table (calibration data); derivation version into Tuning Hash family; distribution invariants (N(50,10) per subskill, per-team C spread) as generator/calibration tests
- [ ] T-145 ◇ Visibility axis: League Config `visibility` field (default range; frozen at creation; Tuning-Hash input); 006 wizard step; full_info = no-fog code path + byte-identical regression guard
- [ ] T-146 Bands: tier-width calibration table + seeded per-player scoutability scalar + clipping + boundary recompute; composite band derivation; public-identical invariant test (bands identical across orgs)
- [ ] T-147 ◇ Posterior engine v1: recency-weighted stats (decay + usage shrinkage) refined-within-band + clamp; per-org Q adjustment (band narrowing + noise weighting); pure-function + determinism goldens (same seed → same posterior)
- [ ] T-148 Q: org attribute (seeded; user-org settable at setup); reputation presentation rules (audience-rough, never numeric to opponents, no cross-org posterior visibility)
- [ ] T-149 ◇ Card-View seam: `card_view(org, player)` interface; wire draft boards (T-049), FA valuation (T-048), GM decision utilities; ban direct true-card reads at valuation seams (lint/review rule + allowlist)
- [ ] T-150 True-card toggle: user-only pure view (default off; never recorded; AI never reads); true subskills + C rendering
- [ ] T-151 Broadcast reads: audience-tag public band/perception feed; soundbite variables ("widely regarded…", consensus boards, prospect rankings as public-perception renderings); live-truth-leak detector in the 003 audience audit
- [ ] T-152 Fog test matrix: fog determinism goldens; full-info regression guard; asymmetry invariants (public-identical bands; posterior purity; no hidden data advantages); sim-immunity spot-check (same lineup card → byte-identical game fogged/unfogged); bust/bargain calibration probe (low-Q orgs' signings underperform high-Q orgs' over long markets — band target, not hard invariant)
