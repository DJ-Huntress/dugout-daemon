# ROADMAP — cross-spec milestone ladder

Ratified 2026-12-18 (integration-roadmap grill; four decisions, all
recommended options). This file sequences specs 001–007; each spec still owns
its own phases and task lists. When this file and a spec disagree on
*intra-spec* order, the spec wins; on *cross-spec* order, this file wins.

## Milestones

| # | Milestone | Contents | Exit criteria |
|---|---|---|---|
| M0 | Bootstrap | 001 P0: workspace, MIT LICENSE, dependency policy live (committed lockfile, `--locked` CI, pinned toolchain, deny + vet seeds) | CI green on empty spine |
| M1 | Determinism substrate | 001 P1: vendored PRNG, libm module, quarantine allowlist CI, Tuning Hash builder, **replay encoding before any decision module** (golden-gate-before-decisions, prior-art lesson) | byte-identical double-run in CI |
| M2 | **First playable = headless-complete** | 001 P2–P8 headless half incl. T-164 library-seed slice (no hardcoded rosters — ADR-0017 from game one), full 9-inning game, text feed, golden replays, pause-to-manage hot-seat, tape round-trip | a stranger plays/manages a full game via text feed; tapes replay byte-identically |
| M3 | 001-MVP complete (internal) | Geometric-3D window (001 P6) consuming the finished spine; MVP acceptance as spec'd | window shows a real game from a real tape |
| M4 | Observer league — **PUBLIC RELEASE #1** | 002 S-A incl. format-grammar tasks (T-130/131/133) and the weather/postponement decision **at kickoff** (calendar entanglement, IDEAS) | anyone runs a seeded league: day-advance, standings, boxscores, text broadcast. MIT ratchet crossed here, deliberately small |
| M5 | Manage + content | 006 pipeline (Library UI, editor, packs) ∥ 007 Fog (◇ tasks first) ∥ 002 S-B + S-C (game-day rosters, FA market T-158–160, fantasy T-141–143, manager ledger T-162) | one human seat manages a full franchise season under fog |
| M6 | Network | 003 (+ inherited host-era invariants: sealed-from-humans, market-only negotiation), 002 S-D/S-E as they fall | remote seats in games; audience-filter fairness tests green |
| M7 | Community + broadcast depth | 004 Twitch (triggers: real stream + moderator), 005 depth incl. **005b accessibility gate**, clip export stance v2 | a chat-managed game streams; HUD passes the accessibility rules set at 005b |

## Parallel track — W-ART (starts NOW, decision of record)

Artist convocations + Asset Contract drafting run parallel to M0–M2; zero
code dependency (ADR-0016 mannequin-first exists exactly for this). Contract
must carry: full skeleton incl. head/face bones despite Face Freeze; UMPIRE
role anticipated; palette-rules placeholder (contrast / colorblind-safe
alternates, decided at 005b). Commissioned art is a ratchet — each
convocation is a small, dated, logged commitment.

## Standing sequencing rules

1. Replay encoding + golden gates BEFORE decision-making modules (M1).
2. Format grammar before any postseason behavior (into S-A, M4).
3. 007 ◇ seam tasks (card_view, subskills, visibility axis) before S-C
   valuation work (M5 order: T-144/145/149 → T-048-lineage).
4. T-141 reallocation engine → T-142 fantasy skin → T-143 draft AI.
5. Physics doors never before the instrumented hybrid: Door 1 at 005 replay
   era, Door 2 with the truth arc, Door 3 = T-029 (cite prior-art spike data).
6. Weather postponed representation must be IN the S-A calendar design, not
   retrofitted (M4 kickoff grill).

## Extension story (open source; maintainer ruling 2026-12-18)

Rules variants are engine code — but the project is open source, so the
extension path for "invent a NEW variant" is fork-and-PR, not a scripting
sandbox (the data-only pack wall for user content stands untouched). A PR
must fit the same compatibility laws we hold ourselves to, and the gates are
CI, not vibes: golden-replay byte walls, schema/knob/format **additivity**
checks (tombstones, never deletion), tape-version discipline, license +
advisory gates (deny/vet), determinism quarantine on the sim tree. **As soon
as the M0–M2 base is in place, these contribution gates ship as GitHub
Actions on forks by default** — third-party variant authors get the same
red/green signal we have, no maintainer trust required. Framework over
exhaustive options: variant menus are additive forever; the corpus (Vols
1–3) is the spec, the engine implements on demand, community PRs accelerate
the queue.

## Grill trigger queue (kickoff grills, not parked-forevers)

| Trigger | Grill |
|---|---|
| **P0 kickoff ✅ SETTLED 2026-12-18 → `docs/TESTING-CI.md`** (FIRST grill of the code era) | Tests & CI doctrine: test tiers (unit/property/golden/integration boundaries, nextest/insta/proptest), CI OS × arch matrix (cross-platform byte-identity IS the test; x86_64 + aarch64), release-criteria checklist for M4, fuzz/robustness policy for tape & pack deserialization, flake policy, fmt/clippy strictness |
| M4 kickoff | Weather/postponements × calendar |
| Editor-arc kickoff (T-018) | Library-id default scheme (readable vs UUID — loader is scheme-agnostic; UUIDs fit the charset today; deferred by ruling 2026-12-22, reversible until user saves = ledger ratchet ②) **and** duplicate-id verb UX: update-same-id confirm-on-diff, duplicate-as-new derived ids — decide against real accept-screen friction |
| Rules-arc kickoff (first odd rule on deck; verdict matrix + door homes: docs/specs/001-rules-appendix.md) | **Homework first: T-168 rule-switch inventory (spec 001, charter attached).** Variant-menu rulebook (hooks/variants; prior art: docs/prior-art/second-attempt ADR-0007). Test corpus Vol 2 (2026-12-17): no-foul-territory, 3-2 count league, quarter-innings, no-gloves 1860s, sudden-death innings, positional-anarchy minimums, count-shaped zone, legal-underhand. **Vol 3 (2026-12-18), by family** — Counts: strikes-per-K / balls-per-WW, foul-state family (foul-tip catchable/is-strike; third-foul-is-out; two-strike foul-bunt), zone-position-through-era; Geometry: mound-distance (era + calibration gold), base-distance; Endurance/structure: Iron Man, three-batter minimum, auto-IBB, mercy rule, **21 aces** (1845 win condition); Roster: the Rover (10-man), Extra Hitter FXL + DH variants, steal-legality, **two-way players** (Ohtani mode — lineup/roster legality + tape fields, added 2026-12-22 via old_spec_3 audit); Adjudication: appeal plays, plugging, balk-penalty ladder (incl. balkless era), infield-fly/IBB/dropped-third trio. Poster child: **the HR shootout** (post-regulation, 3 batters × 1 BP pitch, HRs score, sudden death) — prior art already maps it (second-attempt hook 8b, params identical) |
| T-016 bless flow (ADR-0033 witness event) | Manifest schema digit → single-schema law: retire the dead backward-compat arm in check/bless/selftest-manifest (IDEAS "Manifest schema digit: retire the dead-vocabulary arm") |
| Before S-C money deepens | Economy/revenue (may amend Soft Budgets) |
| 005b HUD gate | Accessibility rules (palettes, text scale, captions, Channel Club colors) |
| First expansion ask | Expansion & realignment (reallocation engine exists) |
| Post-P4 | Ghost mode (fork-the-tape what-ifs) |
| First real stream + mod team | 004 kickoff bundle |

## Public-docs policy — SUPERSEDED 2026-12-19 (era shift, maintainer ruling)

The 2026-12-18 crystallization policy ("private design memory; public docs
hand-written at relevance moments") is **retired**: this suite lives
beside the code in the `dugout-daemon` repo — **public from day one**. The
brainstorm trail is the project's own record, and contributors (human or
agent) need it while building, not at release. One carve-out stands: local
security/environment/tooling posture never goes public — it lives in
`private/` (gitignored); HISTORY 2026-12-19 "Era shift". Task effects:

- **T-166 — release #1 doc bundle (trigger: M4 release prep).** Real
  README (product voice; drops the working-title marker if the name
  holds), SECURITY.md, and CONTRIBUTING containing a condensed
  *compatibility laws* section (golden walls, additivity/tombstones,
  tape discipline, deny/vet, determinism quarantine — the rules, not the
  archaeology). Satisfies M4 blocker 8. Re-deriving each law for a public
  audience still doubles as the final audit of the design.
- **T-167 — contributor ARCHITECTURE/INVARIANTS doc (trigger: rules-arc
  kickoff or first variant PR).** Distillation of the invariants a variant
  author must respect — now an in-repo doc over the public ADRs; no
  separate vouching step needed, the ADRs are the public record.
- User-facing docs (pack-author guide T-128, era patch notes, rules cor-
  pus help text) are already normal spec tasks — no extra machinery.

## Non-goals of this file

No task renumbering (specs own IDs; next IDs banked in AGENTS.md: T-165,
ADR-0028). No schedule dates — the ladder is dependency-ordered, not
calendar-ordered; W-ART is the only external calendar and it starts now.
