# Personality is a vector; managers are people; difficulty is declared

Date: 2026-12-17
Status: Accepted
Specs: 001 (channels, T-018/T-161), 002 (individuals + ledger, T-162/T-163), 006 (name pools)

## Context

MVP ships two AI managers per game, and until now they were two copies of
one canonical brain (001 T-018). The IDEAS entry promised "levers to make
them unique" without saying what a personality mechanically IS — and three
distinct concepts were drifting under the word "difficulty": HOW a manager
decides (personality), HOW WELL (competence), and who evaluates the WAR
ROOM (Front-Office Q, ADR-0022's org). Conflating them would have produced
either an archetype enum in code, personality-free clubs whose "manager" can
never become a character, or difficulty tiers silently doubling as
personality settings.

## Decision

1. **A personality is a bounded bias-vector over the named Manager-Layer
   channels** (aggression, small-ball, bullpen usage style, defensive
   posture, patience, late-game caution — the channels T-018 already
   weights). Named archetypes (the Aggressor, the Small-Ball Lifer, the
   Matchup Nerd, the Workhorse Whisperer) are AUTHORED PRESET VECTORS —
   data, not code; the house pattern holds. One mechanism serves AI
   defaults, personalities, and human Instructions.

2. **Managers are generated individuals with a ledger.** Each club gets a
   seeded manager individual (006 name pool, archetype vector) and a career
   ledger — games managed, W-L, postseason, awards — accumulating from
   season one (S-A, T-162). Hiring, firing, ejections, and discipline
   dramas stay named doors (deferred), but the ENTITY exists, so the 200-win
   veteran's last stand is a query, not a retrofit.

3. **Difficulty is a competence scalar, declared.** 1.0 = realistic (the
   only shipped tier); lower values mean higher decision variance and
   seeded suboptimal draws at Manager-Layer boundaries — visibly,
   deterministically, tape-logged. MVP declares the scalar and rejects
   anything but 1.0 ("not in this build", ADR-0025 doctrine). Competence is
   ORTHOGONAL to personality: an aggressive bad manager is not a difficulty
   setting, and Legend tier does not make anyone reckless.

4. **Instructions override.** A human seat holder IS the manager: their
   Instructions replace the personality's biases for that game, and the
   DecisionRecord names the decider (personality vs human) — provenance
   stays clean where fairness questions live. Personality governs AI-run
   seats, Assistant defaults, and fallback decisions (the seat keeps its
   skipper's habits even when chat or a shot-clock expiry hands over).

5. **Calibration guardrail:** bias channels are range-bounded in schema, and
   the Monte Carlo harness SAMPLES the personality space — bands must stay
   green across sampled vectors (T-161/T-163), so no authored archetype can
   move the run environment.

## Consequences

- Three dials, three homes: personality (HOW), competence (HOW WELL),
  front-office Q (WAR ROOM) — the glossary forbids conflation.
- Broadcast finally has dugout characters to talk about, and the ledger
  gives awards season (IDEAS) someone to hand the trophy to.
- Difficulty tiers, when promoted, are pure calibration work on a slot that
  already validates — no schema event.
- Manager-firing, if ever promoted, inherits entities, ledgers, and vectors;
  what it must newly design is only the employment layer itself.
