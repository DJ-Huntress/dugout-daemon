# Two roster tiers; the game-day roster is locked bytes

Date: 2026-12-17
Status: Accepted
Specs: 001 (format, from MVP), 002 (composition, S-C), 003 (shot-clock phase)

## Context

Real teams do not field their roster; they field a *daily availability
subset* of it. The old spec (D39) formalized this as active (40) vs game-day
(26); our trunk carried a single "26-man" Rules Profile notion, which cannot
express: the 40-man that drafts/contracts/trades operate on, the injured and
rested out, a human manager composing availability, or why a pinch-runner
cannot summon the 27th man. The question was not whether to adopt two tiers
but **when the tape format learns about it** — a game setup shape is P2-era
code, while composition is an S-C-era feature.

## Decision

1. **Two Rules Profile fields**: `active_roster_size`, `gameday_roster_size`
   (validated gameday ≤ active). Roster legality is a rule, so era profiles
   inherit roster sizes for free — an 1870s profile is 10-man; a fantasy
   league may run 60. League Config references profiles instead of carrying
   caps.

2. **The game-day roster enters the tape at MVP, degenerate.** From day one
   game setup and the tape carry a game-day roster; in MVP it equals the full
   active roster. The FORMAT ships now so that when 002 makes composition
   real, no tape or save format ever changes. A human-composed game-day
   roster is locked bytes — the D26/ADR-0005 principle: the tape closes over
   every human decision.

3. **Composition channels.** AI composition is a deterministic engine step at
   game setup (seeded; decision-logged; excludes IL; respects rest). Human
   composition extends the existing pre-game **LockLineup** command with an
   optional game-day roster (validated lineup ⊆ game-day ⊆ active; absent ⇒
   the degenerate default). No new command vocabulary. Remote/live mode runs
   the composition phase on the standard shot-clock regime with
   composer-fallback on expiry.

4. **Strict containment in play.** In-game substitutions draw only from the
   game-day roster. If the catchers are gone, a position player crouches —
   the sport enforces exactly this, and the 27th-man drama is a feature the
   rule earns. One legality check, tape-visible.

## Consequences

- Drafts, contracts, trades, waivers, and the reallocation engine (all
  active-roster operations) get a stable unit distinct from the game's
  availability list — several future confusions pre-dissolved.
- MVP pays only a schema slot (the degenerate field) and a validity check;
  composition UX and AI composer arrive at S-C as T-154/T-155.
- Per-game size variation (27th-man doubleheader games) deferred as a
  profile-level-only era; making sizes vary per game would widen the tape
  validation surface for flavor nobody has asked for yet.
- Broadcast/HUD may present "inactive" players as a scouting-adjacent story
  (injuries, rest) — presentation of facts already in the tape, no new
  audience class needed.
