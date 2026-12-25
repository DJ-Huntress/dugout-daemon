# The scorer's play classification is a seventh adjudication family

- **Status:** Accepted (2026-12-24, T-010 grill round — maintainer ruling;
  the machinery shipped the same day in T-009, PR #35, `5142efb`, and this
  addendum records the ruling on that surface)
- **Amends:** ADR-0021 (the call-kind roster gains a scorer-side family —
  the six umpiring families and their meanings stand unchanged)
- **Relates to:** spec 001-rules-appendix (Rule 9 boundary pass, deviation
  4), GLOSSARY "Adjudication"/"Call Kind", T-009, T-010

## Context

ADR-0021 fixed adjudication as the (truth, call, call_kind) triple with
six families — the **umpiring** judgment surface: BALL_STRIKE, SAFE_OUT,
CATCH_NO_CATCH, FAIR_FOUL, HR_BOUNDARY, INTERFERENCE. The T-009 resolver
needed one more fact kind: what a completed play *was* in the record —
hit vs error vs fielder's choice, sac fly vs sac bunt vs nothing, the
dropped third strike. Appendix deviation 4 ruled these typed **outputs**
of the resolver, never facts a box score re-derives from raw advances
(the sim *is* the scorer — Rule 9). That demanded a home in the
adjudication vocabulary: family-adjacent-but-distinct was a protocol-
vocabulary decision, so it gets a ruling, not just a code comment.

## Decision

1. **`PLAY_TYPE` joins the roster as the seventh family** (wire token
   `PLAY_TYPE`, verdict members per appendix deviation 4). It is the
   scorer's classification family and expressly **not** an umpiring one:
   the roster now reads six umpiring + one scorer, and the distinction
   lives in the family's documentation, not in a new type or a forked
   channel.
2. **The triple doctrine applies, but on the scorer layer it is an
   identity, not a deferral.** PLAY_TYPE rides `Adjudicated` like
   everything else — and canonical `call := truth` here does **not**
   stand in for a future scorer-error model the way it does for the
   umpiring six: the sim *is* the scorer, so the scorer layer has no
   observational channel that could hold a fact its call missed. A
   scoring mistake is a sim **bug** (wrong truth), never a truth/call
   divergence. The classification rides the adjudication surface for
   tape uniformity — every consumer (tape, replay, reveal tiers, box
   score) already speaks `Adjudicated` — not because a scorer could
   one day call its own truth wrong. Reveal consequence: the truth tag
   exists and carries nothing beyond the public call, so reveal
   filtering is a no-op for this family (see GLOSSARY "Truth", whose
   hiding rationale is an umpiring-layer property).
3. **Advance-level attribution stays outside the family.** WP-vs-PB and
   out-precedes attribution ride the facts as
   [`AdvanceCause`]/[`OutCause`] — event-borne *causes*, not an
   adjudication family. The split "what play was it" (family) vs "what
   carried this runner" (cause) is the durable decision here.
4. **GLOSSARY "Call Kind" updated** — it is the vocabulary home; the
   roster is seven tokens, the scorer family marked as such.

## Considered Options
- Classify inside `SAFE_OUT`/`CATCH_NO_CATCH` verdicts — rejected: it
  conflates contest calls with the scoring record, and the first story
  that made scoring and contest calls diverge (a seat-side scorer —
  see Consequences) would have to fork the very verdicts umpiring
  semantics lean on.
- Re-derive classification from advances at box-score time — rejected
  outright by appendix deviation 4: the record is adjudicated output,
  downstream inference is the failure mode deviation 4 exists to
  prevent.
- A parallel non-adjudicated fact channel for scoring — rejected: every
  consumer (tape, replay, reveal tiers) already understands
  `Adjudicated`; a second channel buys a second truth doctrine to
  enforce at zero wire gain (Game Events carry no byte encoding yet —
  the seam-rides-early posture of T-009).

## Consequences
- The six umpiring families keep their ADR-0021 meanings untouched. A
  future Umpire Mode statement is a statement about the six. A
  *sim-side* scorer-error mode is ruled **incoherent, not deferred**:
  identity admits no error function (Decision 2) — there is no fact
  for the sim's scoring to misobserve. The door that stays open names a
  different *actor*, not a different regime: a future seat-side
  scoring decision (a human official scorer, an Assistant assist)
  would adjudicate against the sim's resolution, and there truth and
  call can genuinely differ — the triple already fits it, which is
  half of why the classification rides this surface. Such a regime is
  its own ADR when a seat needs one.
- **Format-freeze note:** the roster grew by one token *before* the
  first wire schema (T-165 tags at first schema), so the growth costs
  zero wire change — seam-rides-early working as designed, not a
  standing license for an eighth family after schemas exist.
- ADR-0011 tiering carries `PLAY_TYPE` truths like any other tag: the
  tape and technical audiences always carry them. Hiding is vacuous
  for this family while identity holds (truth = the public call); the
  tag rides so the 003 filter never special-cases a kind.
