# The free-agent market is sealed; the player chooses

Date: 2026-12-17
Status: Accepted
Specs: 002 (S-C, T-158–T-160), 007 (valuation seam), 001 (league-ops tape)

## Context

S-C's front office was specced as one line — "AI signings from FA Pool by
ranked value under budget" — which hides every real decision: who offers
first (serial markets degenerate into a speed contest the old spec tried and
retired, D53), who says yes (an answerless "signings happen" makes money a
prop and bust/bargain narratives impossible), how budgets bite (hard caps
flat-line contested stars exactly when drama peaks), and what the old club
gets (structurally conservatory matching rights vs a market-shaped nudge).
The Scouting Fog (ADR-0022) already decided offers are per-org posterior
valuations; the market is where those different valuations finally meet
reality, so its mechanism is a protocol decision, not tuning.

## Decision

1. **Sealed simultaneous offers, one deterministic pass.** Each offseason
   step, after aging/retirement and expiry processing, every org files a
   sealed best offer (term + annual value) per interested FA. Resolution is
   a single pass, marquee-first (descending market value, ties → player id),
   re-validating against running budgets. There is no order to exploit:
   filing order can permute with byte-identical outcomes (test-enforced).

2. **Competitive premium.** Offers scale with suitor count (valuation ×
   (1 + k·n), calibrated k): contested players price up because interest is
   visible in the formula, not because of negotiation theater.

3. **The player chooses.** Among offers clearing the player's floor, a
   per-player **preference utility** — money, winning (contender proxy),
   term/security, loyalty — with **seeded taste variance** (the mercenary,
   the loyalist, the cup-chaser) picks the winner. Highest bid can lose;
   franchise stories and signing-bust stories both become possible, and
   orgs can misread what a player wants.

4. **Penalty-soft budgets.** Offers above the comfort budget are legal.
   AI orgs pay a steep configurable utility penalty (so contenders overpay
   and tankers don't); human GMs get loud warnings, not blocks. The
   competitive premium can fire near the cap — that intersection is where
   money-ball drama lives. Hard caps would silently flat-line contested FAs.

5. **Loyalty uplift, no privileges.** Re-signing runs through the SAME
   sealed market; the incumbent's offer carries a loyalty uplift on the
   player's utility side, sized in League Config. No matching window, no
   player market privilege. "The franchise couldn't match the market" stays
   a legitimate story.

6. **Recording & seams.** Every signing is a League Tape event plus an audit
   record carrying offers, the winner, and the utility breakdown. All offer
   valuations read 007's `card_view(org, player)` — a Fog league's bad
   signings are the fog working. Human GM offers are pinned decisions; the
   Assistant proposes the org's AI default. Fantasy-started leagues run the
   market day one (draft leftovers → Pool → signings: S-C's cold-start fix,
   now with a mechanism).

## Consequences

- Waivers, releases, and expiry processing all feed ONE Pool and ONE market
  mechanism — no second signing path ever.
- Determinism discipline unchanged: the market is a pure function of (league
  state, config, seed) + pinned human decisions; one golden covers it.
- Valuation calibration inherits Fog calibration (007 T-152): if low-Q orgs'
  signings don't underperform high-Q orgs' over long markets, the whole
  valuation stack is mis-tuned — the market is the Fog's exam.
- The **auction mode** (visible tick bidding wars, old D56) stays parked as
  an opt-in mode OF this market, not an alternative mechanism — one engine,
  variants as data, house pattern.
- Sign-and-trade remains a rules-eligibility composition (IDEAS, S-D),
  deliberately NOT a transaction type.
