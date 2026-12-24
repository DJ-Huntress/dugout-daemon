# Spec 001 Appendix — OBR Coverage Matrix

**Source of record for rule-area verdicts.** Distilled from the 2026
Official Baseball Rules (maintainer-supplied edition, 192 pp, sha256
`f85860f3…b997859`; the PDF itself is never tracked — MLB owns the text).
Method: full read-through of rules 1.00–7.00 + Definitions; boundary pass
of 9.00 (2026-12-24 session, per HISTORY). Rule numbers are cited as
references only; every statement below is our own distillation.

**Verdicts:**
- ✅ **IMPL** — enforced by the shipped `sim::game` machine (M2-2) and,
  for pitch-level truths, the T-008 `sim::pitch` pipeline.
- 🔜 **M2-3** — inside the T-008/T-009/T-010 spec-§6 MVP scope; this pass
  sharpens *what* those tasks must adjudicate.
- 🚪 **DOOR → home** — deferred with a named door (task, knob, or arc);
  never a silent wall.
- ✂️ **OMIT** — deliberately out of the game model; the reason is stated.
  "by construction" = the architecture makes the situation inexpressible
  on purpose, which is itself the safety property.

Where the machine *today* deviates from OBR behavior at its layer, the row
says so — those rows are T-008/T-009 work items, not bugs at M2-2
granularity.

## 1.00 Objectives of the game
| Area | Cites | Verdict |
|---|---|---|
| Innings, three retirements per half, bat-around, home team last | 1.01–1.06 | ✅ machine (`Field`, `Half`, outs-to-half) |

## 2.00 / 3.00 Field & equipment
| Area | Cites | Verdict |
|---|---|---|
| Field dimensions, boxes, plate layout | 2.01–2.05 | ✂️ neutral generic park (spec §6); era geometry = variant-menu corpus (ROADMAP grill row: mound/base distance) |
| Ball/bat/glove/helmet specs | 3.01–3.10 | ✂️ no equipment-legality model; gloveless-era play = variant corpus |
| Boundary-furniture awards (fence openings, 250-ft line, deflect-outs) | 5.05(a)(5)–(9), 5.06(b)(4)(F)–(H) | 🚪 rules arc — park-feature family (needs a boundary model; nothing emits these facts today) |

## 4.00 Game preliminaries
| Area | Cites | Verdict |
|---|---|---|
| Lineup legality (order + defense present, DH relation, roster containment) | 4.02, 4.03 | ✅ `GameSetup::validate`; lineup-card ceremony itself ✂️ |
| Illegal-player-in-game legalization/correction | 5.10(h) note | 🚪 T-017 (command validation) — machine already refuses non-game-day players by construction |
| Weather/field conditions, called-game authority | 4.04, 7.01(c) | 🚪 M4 weather-calendar grill; see IDEAS "Protests & suspended games" |
| Special ground rules, doubleheader logistics, fraternization/security | 4.05, 4.06, 4.07, 4.08 | ✂️ out of game model (formats = 002 scheduling; profile variants = rules arc) |

## 5.00 Playing the game
| Area | Cites | Verdict |
|---|---|---|
| Live ball from first pitch to game end | 5.01 | ✅ (discrete-event liveness; no clock) |
| Nine defenders, positions occupied | 5.02(a–b) | ✅ (complete defense by construction) |
| Shift restriction (4 infielders on grass, 2/side of 2B, no mid-inning swap) | 5.02(c) | 🚪 declared knob `shift_restriction` (ADR-0025) — validates, rejects non-default |
| Batter's-box rule, refusal strikes, positioning ceremony | 5.04(b)(2)–(5) | ✂️ no pacing model; pace timers ride the declared `pitch_clock` knob |
| Batting order fixed; substitute inherits slot; next-inning batter | 5.04(a) | ✅ |
| Walk: fourth ball → batter to first; forced chain vacates from first | 5.05(b)(1), 5.06(b)(2)(B) | ✅ golden-pinned force chain |
| HBP: batter to first, same chain; ball dead | 5.05(b)(2), 5.06(c)(1) | ✅ fact layer + pipeline truth (T-008: `HIT_BY_PITCH` verdict on the `BALL_STRIKE` kind, drawn dead-ball-distinct from `BALL`); zone/avoidance *curves* are P3 |
| **Dropped third strike**: live K; batter may run unless 1B occupied w/ <2 outs | 5.05(a)(2), 5.09(a)(3), 9.15(a) | ✅ T-009 (2026-12-24 amendment): the live-ball limb ships as resolver **composition** — the dropped K never emits a machine count event (K truth + `DROPPED_THIRD_STRIKE` + safe/out ride the tape; 9.15 credit via verdicts); must-try case (1B occupied, <2 out) retires the batter on the play. Machine third strike stays terminal (round-2 ruling) for every held pitch |
| Ground pitch through zone = ball; dirt-ball swing interplay | 5.05(a)(3) | 🔜 P3 pitch-data detail: the geometric Zone Grid + verdict substrate shipped (T-008); ground-pitch truth rides pitch-type attributes, which are P3 content |
| Batted ball strikes umpire/runner | 5.05(a)(4), 5.06(c)(6) | 🚪 rules arc (rare-physical family) |
| Force entitles following runner; preceding out on tag | 5.06(b)(2) | ✅ |
| Base occupancy: one runner per base; occupancy order | 5.06(a) | ✅ refusal-checked occupancy |
| Base-touching physics (missed bases, retouch, reverse order) | 5.06(b)(1), 5.09(c), 5.09(d) | ✂️ **by construction** — advances are discrete transitions; nobody can miss a base. Consequence: appeal machinery has no referent (see appeals row) |
| Tag-up/retouch after a catch (score-affecting) | 5.09(b)(5) | ✅ T-009 (2026-12-24 amendment): advance *eligibility* is resolver judgment (`AdvanceCause::OnCatch` walks after every catch; sac run gated at <2 outs per 5.08(a)) — still no appeal referent (5.06(b)(1) row above) |
| Force removal after a preceding force out (force→tag flip) | 5.09(b)(6) + Force-play Comment | ✅ T-009 (2026-12-24 amendment): run nullification resolves by **non-emission** — the resolver never emits a home advance the third-out law would kill (force legs, go-around jeopardy, sac timing). The machine stays nullification-agnostic; `OutCause::{Force, Tag}` carries the distinction the reasoning reads |
| Balk advance | 5.06(b)(3)(A), 6.02(a) | 🚪 rules arc (spec §6 defers; grill row: balk-penalty ladder incl. balkless era) |
| Award ladders: catch-then-dugout, glove/cap thrown, overthrows (1B/2B, first-play rule), lodged ball | 5.06(b)(3)(C)(E), 5.06(b)(4)(A–I), 5.12(b)(6) | 🚪 rules arc (award family; needs play-geometry the sim doesn't model) |
| Foul = dead, runners return | 5.06(c)(5) | ✅ trivially (foul is a pure count fact) |
| Pitching mechanics: windup/set, step-before-throw, quick pitch, disengaging | 5.07(a,d,e) | ✂️ delivery is not modeled; pickoff *throws* remain 🚪 (spec §6 deferral — no pitcher act exists; the 9.07 CS-credit shape they'd feed shipped T-009 via `OutCause::CaughtStealing`) |
| Warm-ups, 12/20-second clocks, pitcher delays | 5.07(b,c), 6.02(a)(8) | ✂️ pacing; `pitch_clock` declared-knob home |
| Ambidextrous pitching legality | 5.07(f) | 🚪 rules arc (throws-hand legality with two-way corpus) |
| Run scores on touching all bases before third out | 5.08(a) | ✅ |
| **Run nullification**: third out is force / batter-runner pre-first / preceding-runner-missed | 5.08(a) Exceptions, 5.09(d) | ✅ T-009 (2026-12-24 amendment): force and batter-runner limbs are resolver sequencing law (`crates/sim/src/play` — "a run that must not count is a run never emitted"); missed-base limb ✂️ by construction (row above). RBI/earned-run valuation of these plays stays the stats-arc door (9.04/9.16) |
| Walk-off: force play must be completed (runner home + batter first) | 5.08(b) | ✅ round-4 self-check |
| Walk-off HR exception: all run it out | 7.01(e)(3) EXCEPTION | ✅ (HomeRun scores the board) |
| Fly catch / groundout / lineout / tag | 5.09(a)(1), (a)(10), (b)(4) | ✅ via `BatterPutOut`/`RunnerPutOut` (resolver sequences) |
| Foul-bunt third strike: two-strike bunt foul is an out | 5.09(a)(4), Strike def (d), 9.15(a)(4) | ✅ pipeline (T-008): `BUNT_FOUL` verdict maps to the machine's strike arm — strike below two strikes, third-strike out at two (exact at every count); K credit reads the verdict truth (9.15) |
| **Foul tip**: caught = live-ball strike (runners at jeopardy); not the dead foul | Foul-tip def, Strike def (g) | ✅ call-kind split shipped (T-008), jeopardy limb shipped (T-009, 2026-12-24 amendment): caught tips run per-runner jeopardy after the strike call — advances credit `OnCatch`, cut-down attempts score `CaughtStealing` (9.07's live-ball shape); third-strike tips count the strike through the machine arm, jeopardy enters one out later, and nothing emits after a third out |
| Infield fly (+ intentional-drop interlock) | 5.09(a)(5), (a)(12) | 🚪 rules arc (spec §6 defers; grill trio IFR/IBB/dropped-K) |
| Batter/bat struck by batted ball; double bat contact; three-foot lane | 5.09(a)(7)(8)(11) | 🚪 rare-physical family |
| Runner interference (DP-breakdown, hinder fielder/thrown ball) | 5.09(a)(13), (b)(3), 6.01(a)(5–7), 6.01(j) | 🚪 IF/O family (see 6.00) |
| Two-strike-steal-home ball-touches-runner | 5.09(a)(14) | ✂️ state so: ultra-rare; no variant asks yet |
| Base path, abandonment, running in reverse | 5.09(b)(1,2,10) | ✂️ no physical baserunning |
| Runner touched by batted ball | 5.09(b)(7) | 🚪 rare-physical family |
| Passing a preceding runner | 5.09(b)(9) | ✂️ **by construction** — resolver's lead-runner-first order (tape identity, ADR-0005) cannot express a pass |
| Overrun/overslide (first base return; overslide tags) | 5.09(b)(6) final sent., (b)(11), (c)(3) | ✂️ discrete advances (T-009 advances end *on* the base) |
| Appeal plays (incl. "fourth out") | 5.09(c) | 🚪 rules arc — needs base-touch records ✂️ above; variant corpus (grill row) |
| Retiring the side | 5.09(e) | ✅ |
| Substitutions: dead-ball timing; pitcher faces the batter he found | 5.10(a,f) | 🚪 T-017 (timing legality door, HISTORY-named) |
| Substitute takes replaced player's order slot | 5.10(a) | ✅ slot inheritance |
| No re-entry | 5.10(d) | ✅ by construction (a sub must be fresh) |
| Courtesy runners | 5.10(e) | ✂️ by construction (game-day containment, ADR-0024) |
| Three-batter minimum for pitchers | 5.10(g) | 🚪 T-017 legality + grill row (endurance family) |
| Mound-visit budgets (per-inning removal; per-game limit) | 5.10(l,m) | 🚪 new door — T-017 legality × 002 manager strategy; IDEAS entry added |
| DH: named pre-game; locked into rotation; pinch-hit/pinch-run the DH via slot | 5.11(a)(1,4,6,7) | ✅ both modes (round-2 ruling); slot inheritance keeps the rotation honest |
| DH role-termination topologies (DH to defense, pitcher bats DH slot, position player to mound…) | 5.11(a)(5,8–14) | 🚪 rules arc — needs a DH-role object, not just slots (HISTORY-named) |
| DH must bat once unless lineup churn | 5.11(a)(2) | 🚪 T-017 |
| Starting pitcher as own DH (two-way; listed twice) | 5.11(b) | 🚪 two-way players — ROADMAP grill row (Ohtani mode, queued) |
| "Time"/dead-ball microstructure, injuries, umpire discretion | 5.12 | ✂️ discrete-event model has no clock or interruption surface |

## 6.00 Improper play & misconduct
| Area | Cites | Verdict |
|---|---|---|
| Batter/runner interference family (incl. dropped-K hindrance, squeeze at home, spectator, coach/umpire, obstruction types T1/T2, home-plate collision, bona-fide slide) | 6.01(a–j) | 🚪 **one named family door** → rules arc (penalty-ladder grill: who's out, ball status, award). Spec §6 already defers catcher's & spectator interference into it |
| Balks (all limbs, quick pitch w/ runners) | 6.02(a) | 🚪 rules arc (spec §6; grill: balk ladder incl. balkless era) |
| Illegal pitch, bases empty = ball | 6.02(b) | ✂️ no delivery model (limb collapses with pickoffs absent) |
| Pitching prohibitions (substances, scuffing, aiming at batter) | 6.02(c) | ✂️ no discipline/ejection model |
| Batter illegal action (out-of-box hit, box switch, batter IF, illegal bat) | 6.03(a) | ✂️ no physical/pace model |
| Batting out of turn | 6.03(b) | ✂️ **by construction** — the machine drives the order; an out-of-turn batter is inexpressible |
| Misconduct, ejections, bench conduct | 6.04 | ✂️ out of model |

## 7.00 Ending the game
| Area | Cites | Verdict |
|---|---|---|
| Regulation length; home skips bottom if ahead | 7.01(a) | ✅ `regulation_innings` (implemented knob) |
| Extras until a winner | 7.01(b)(1) | ✅ spec §6 |
| Automatic runner on second in extras | 7.01(b)(2) | 🚪 declared knob `auto_runner` (T-157) |
| Called/shortened regulation (5-inning) games | 7.01(c,d) | 🚪 weather calendar (M4 grill) + IDEAS protest/suspension entry |
| Game-end-on-winning-run + score at game end | 7.01(e) | ✅ (self-check ruling, round 4) |
| Suspended/resumed games | 7.02 | 🚪 IDEAS entry (rules arc + calendar) |
| Forfeits | 7.03 | ✂️ no misconduct source |
| Protests | 7.04 | — none exist in the modern game; nothing to build |

## 8.00 The umpire + General Instructions
| Area | Cites | Verdict |
|---|---|---|
| Crew, mechanics, appeals procedure, reporting | 8.01–8.04, GIU | ✂️ no crew model. Missed/wrong calls belong to the ADR-0004 adjudication layer (T-140 call truth), not to OBR compliance. `umpire_mode` knob stays declared (ADR-0021) |

## 9.00 Official Scorer — boundary pass
Rule 9 never changes *play*; it binds **what the tape must record** so a
box score is reconstructible. Our sim *is* the scorer — these are
adjudication-output constraints on T-008/T-009/T-012.
| Boundary | Cites | Binding |
|---|---|---|
| Hit vs error vs fielder's choice: batter benefit of the doubt; force-out (or would-be) kills the hit; FC on attempted preceding-retire | 9.05, 9.12, FC def | ✅ T-009 (2026-12-24 amendment): `PLAY_TYPE` verdicts classify at resolution time (`HIT_SINGLE/DOUBLE/TRIPLE`, `ERROR`, `FIELDERS_CHOICE`); the 9.12 attempt-with-no-putout is scored a hit by the resolver's branch law; benefit-of-the-doubt calibration (error rate vs fielder curves) is P3 |
| Hit value: over-slide truncation; preceding-runner attempts; walk-off truncation (hit = bases to winning run; HR never truncated) | 9.06(c–g) | 🚪 box-score arc (tape keeps raw advances; valuation is a projection) |
| RBI: earned by scoring plays unaided by error; never on force/reverse-force DP; bases-loaded award = RBI | 9.04 | 🚪 stats ledger (002); the *fact basis* is T-009 sequencing |
| Sac fly (run scores on/out of a catchable fly, <2 outs) & sac bunt (intent caveat) | 9.08 | ✅ sac fly ships (T-009, 2026-12-24 amendment): `SAC_FLY` verdict rides the `OnCatch` home advance + `BatterPutOut` pair, two-out run suppressed (5.08(a)). 🚪 sac bunt awaits a bunt act in the contact tree — the `SAC_BUNT` verdict stands declared-not-produced (placeholder simplification, play module docs) |
| Stolen base: unaided by hit/out/error/WP/PB/balk; CS includes picked-off-then-advancing; indifferent line = FC not SB; muffed-throw no-credit | 9.07 | ✅ T-009 (2026-12-24 amendment): the causes ARE the credit law — `Steal` is by construction the unaided advance (aided shapes are their own causes), CS incl. the picked-off-then-advancing shape is `OutCause::CaughtStealing` on the out fact; indifferent/FC advances carry `OnThrow`, error-aided `OnError` (no SB). Steal-attempt *tendencies* (runner speed vs catcher arm) are P3 curves |
| WP vs PB: wild = uncatchable by ordinary effort (or ground pitch not held); PB = catcher misplay of holdable pitch; both credited *also* on walks/Ks when extra bases follow; neither when an out precedes all advances (rest = FC) | 9.13, 9.12(e,f), WP/PB defs | ✅ T-009 (2026-12-24 amendment): every advance carries its attribution kind (`WildPitch`/`PassedBall` causes); the out-precedes rule re-routes the gift to `OnThrow` inside the arm. Ordinary-effort calibration is P3's; the wild-fourth-ball shape is a named placeholder simplification (the walk is the machine's compound — see play module docs) |
| K scoring: strikeout always charged when third strike is reached, caught or not, batter reaches or not; bunt-foul third strike = K; 2-strike partial PA follows the original batter | 9.15 | 🚧 K truth complete at T-008 (third strike always strikes out — machine terminal-K across every arm incl. `BUNT_FOUL`; swinging/called/bunt-foul type on the tape); partial-PA bookkeeping rides the box-score arc |
| Walk vs HBP split (fourth ball touching batter = HBP); IBB by manager signal scores as IBB | 9.14 | ✅ BB/HBP split ships at the verdict layer (T-008: `HIT_BY_PITCH` distinct from `BALL`, box-score-readable); 🚪 auto-IBB = grill row |
| Putouts/assists/DP bookkeeping | 9.09–9.11 | 🚪 box-score arc; DP "no error between" noted for T-009 sequencing sanity |
| Earned-run reconstruction (rebuild inning w/o errors; what-if third outs) | 9.16 | 🚪 stats ledger (002); rides with auto-runner earned-run caveat 7.01(b)(2)(C) |
| W/L, saves, shutouts, title minimums, cumulative records | 9.17–9.23 | 🚪 season/stats arc (002) |
| Ordinary effort = league-average standard, not this fielder's best | Ord-Eff def | note: our calibration curves (§7) own this standard; scorer rows above use them, never per-actor heroics |

## Cross-cutting deviations to honor (T-008 checklist)
1. **Third strike is a count fact with optional live aftermath** —
   machine terminal-K stands; resolver adds the live-ball limb
   (dropped-K run, WP/PB attribution, batter-reaches-K via
   `BatterSafe`-like advance) — needs T-140 `call_kind` = swinging/called
   + fielding outcome.
2. **`Foul` ≠ foul tip ≠ bunt foul on two strikes.** Three distinct call
   kinds; only the dead-foul two collapse into `Foul`.
3. **Advances are discrete and ordered (lead-runner-first).** Anything
   needing "where the runner physically was" (award timing rules,
   missed bases, passing) is out — the doors above are the escape hatches.
4. **Hit/error/FC/sac/WP/PB are *typed* outputs**, not derived later from
   raw advances, where OBR judgment is outcome-affecting.

*Checklist status, T-008 landing (2026-12-24): item 1 — triple + K-type
ships, live-ball limb shipped later the same day (T-009, amendment
above); item 2 — split ships as five verdicts (caught foul fly,
5.09(a)(1), joins the trio); items 3–4 — shipped with the T-009
resolver (2026-12-24): advances stay discrete and ordered, and every
classification/attribution is typed on its fact (`PLAY_TYPE` verdicts,
`AdvanceCause`/`OutCause`).*

*Amendment 2026-12-24 (T-009 resolver pass): every 🔜 T-009 row above
updated as the arms shipped; the seventh adjudication family
(`PLAY_TYPE`) extends the ADR-0021 roster as the scorer family — the
sim is the scorer (Rule 9 boundary pass); review question open
whether a superseding/addendum ADR rides the merge. HISTORY
"T-009 play resolver".*

*Re-bless doctrine unaffected: this appendix documents; it never changes
bytes. Matrix amendments ride on rule passes, dated, with a HISTORY line.*

*Amendment 2026-12-24 (T-008 pitch pipeline pass): pitch-truth rows for
5.05(a)(2–3), 5.05(b)(2)/5.06(c)(1), 5.09(a)(4), Foul-tip def, 9.14
split, 9.15 updated as the pitch arms shipped; HISTORY "T-008 pitch
pipeline". Remaining 🔜 rows on those lines name what still rides
T-009/P3.*
