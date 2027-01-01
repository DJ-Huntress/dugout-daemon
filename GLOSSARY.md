# Baseball Sim

A self-playing baseball game: AI managers and AI players run real rules on a
deterministic sim; humans may optionally take a dugout and intervene between
pitches. This glossary is the canonical vocabulary for the sim domain.

## Language

### Structure

**Sim Core**:
The headless, deterministic engine that owns all game truth and plays a game
as fast as logic allows.
_Avoid_: engine, backend, server

**Presentation**:
The 3D app that watches the Sim Core's **Event Stream** and paces playback;
owns zero gameplay truth.

**Event Stream**:
The ordered, serializable log of everything the **Sim Core** decides — game
state is reconstructible from it plus a **Tape**.

**Tape**:
The replay record of one game: seed + **Command** log + **Tuning Hash** +
immutable config snapshot.
_Avoid_: replay file, save state, snapshot

**Tuning Hash**:
A digest over the rules profile, probability tables, and attribute-model
version a game ran under; replay refuses mismatched hashes.

### Decisions

**Manager Layer**:
The set of decisions belonging to a dugout — lineup, substitutions, pitching
changes, signs, **Instructions**. Occupied by a human or the **Manager AI**,
never both at once.

**Player-Agent Layer**:
Per-player situational decisions (pitch selection, swing/take, routes,
baserunning judgment). Always AI; influenced by **Instructions**, never
directly commanded.
_Avoid_: micro AI

**Command**:
A one-shot, state-mutating request from a dugout (e.g. pitching change,
pinch hit, intentional walk). Validated by the **Sim Core**; accepted or
rejected as events.
_Avoid_: action, order, input

**Instruction**:
A standing policy nudge from a dugout that biases future **Player-Agent
Layer** decisions (e.g. "take more hacks", "aggressive on the bases").
_Avoid_: sign (a sign is one Command kind), setting

**Sign**:
A pre-arranged **Command** called during live action (steal, pitchout, bunt).

**Manager Seat**:
One dugout's assignment for one game: empty (pure **Manager AI**), human, or
(hot-seat) shared across humans one machine.
_Avoid_: coach, user slot

**Manager AI**:
The data-configured policy brain that plays a **Manager Seat** autonomously.

**Interrupt**:
A suspension of the game at a pitch boundary where a **Manager Seat** may
act; AI seats act instantly, human pauses wait indefinitely.

### Simulation

**Hybrid Model**:
The sim's resolution style: discrete agent decisions + probability
resolution; not full physics, not pure dice.

**Zone Grid**:
The modeled 2D partition of the strike zone and its surroundings that every
pitch targets and lands in; location-dependent contact keys off it.

**Pitch Call**:
A **Player-Agent Layer** choice of pitch type + intended **Zone Grid** cell,
before execution scatter resolves the actual location.
_Avoid_: sign (that's the manager's)

**Arsenal**:
A pitcher's data-defined list of pitches, each with velocity, movement, and
command components.

**Arsenal Entry**:
One pitch in a pitcher's **Arsenal**: the pitch **variant** kind —
four-seam, two-seam, slider, curve, change-up (closed taxonomy,
append-only; fastball/breaking/offspeed are derived families, not
stored kinds; T-013 grill) — plus its velo, movement, and command
components (0–100). One entry per variant: a pitcher doesn't carry
the same pitch twice.

**Plate Discipline**:
A batter attribute cluster governing swing/take: swingeability, chase by
zone, two-strike approach.

**Attribute Model**:
The versioned definition of player skill: 0–100 integer fields — eight
hitter attributes carried by **every** player, three pitcher globals,
plus the per-pitch **Arsenal** (spec 001 §7 is v1). The attribute
object lives inline on a team's player entry (T-012 review ruling:
a player is one object). The version rides the **Tuning Hash**; era
presets add **Curve** tables rather than new fields — a mechanism
preference, not a prohibition (cost never vetoes; AGENTS ledger).

**Curve Table**:
A data-defined probability surface: **Breakpoint** knots per input axis
plus row-major values in [0, 1]; multilinear between knots, flat-clamped
outside the domain. The versioned curve data ADR-0006 hashes when
wired (ADR-0033).
_Avoid_: lookup (it interpolates)

**Curve Set**:
The full bundle of **Curve Table**s, at most one per curve slot; the
shipped product state is empty until curves are live (ADR-0033).

**Breakpoint**:
One knot on a curve axis — an input value with a declared probability;
evaluation at a breakpoint returns the table value exactly.

**Calibration Preset**:
A named, data-defined set of league-aggregate target bands (runs/game, K%,
HR/FB, …) the **Batch Harness** tunes and gates against.

**Batch Harness**:
The headless tool that simulates many seeded games and compares aggregates
to a **Calibration Preset** within tolerances.

### Content & rules

**Rules Profile**:
A named data definition of which rules a game uses (universal DH, roster
size, pitcher batting; eras later). MVP default: Modern MLB.
_Avoid_: ruleset (reserved for the code that implements profiles)

**Roster Pool**:
The generated set of 10–30 fictional clubs available for random matchups,
alongside the two tuned demo teams.

**Demo Teams**:
The two hand-tuned fictional clubs used for readable tuning and fixtures.

**Physics Phase**:
The deferred, to-be-spiked phase where continuous physics may replace parts
of the **Hybrid Model**; nothing in MVP bets on it or precludes it.

### Seasons & franchise

**Competition Tag**:
The kind stamped on every stored game — spring | regular | postseason |
exhibition (T-165). Leaderboards, career ledgers, and standings filter on it;
formats declare the kind their games produce, so exhibition weekends never
poison a career record.
_Avoid_: "game mode" (modes are seat/presentation concepts)

**League Shell**:
The season wrapper around the game engine — schedule, calendar, standings,
stats, AI-run clubs — as defined by **League Config**; what an observer
watches. Phase S-A.
_Avoid_: season mode (ambiguous until franchises exist)

**League Config**:
The named data definition of one league's shape — preset-based (MLB mirror,
quick seasons), consumed by every league-ops and manager brain; hardcoding
league facts is forbidden.
_Avoid_: league settings, options

**Observer**:
The season role with no dugout: advance time, watch any game, browse all
standings/stats; the first season-mode role before club management exists.

**Seat Table**:
The per-club assignment of every club's **Manager Seat** for a season — AI,
local human, or (reserved) remote; hand-off and pick-up change rows, not
modes.

**Assistant**:
An opt-in per-club helper that makes daily chores (lineups, rotation,
closer, rest) under rules the human sets. Manual decisions are the default.
_Avoid_: autopilot, AI GM

**Scouting Report**:
A seeded tendency aggregate (swing% by zone, sequencing, runner aggression)
computed from recorded games; consumed by the **Manager AI** and pitch calls
so a series adapts.

**IL Stint**:
A seeded absence of a player for a duration bucket, driven by the durability
attribute; the entire MVP-scale injury model.

**Recovery Fatigue**:
Workload-driven, rest-healed degradation of attributes across a season —
distinct from in-game stamina decay.

**Contract**:
A player's multi-year agreement with a club: term and annual value; contract
expiry is the only path to free agency.

**Soft Budget**:
A club's spending envelope that front-office AIs respect — mostly; there is
no revenue engine, only limits.

**Waivers**:
The claiming process for a designated player: a claim window, priority by
inverse standings, else the player falls to the **FA Pool**.

**FA Pool**:
The free-agent market: players without a **Contract**, signed by ranked
value under **Soft Budget**s.

**Draft Class**:
The annually generated set of amateur prospects drafted in reverse-standings
order (configurable), the league's entry pipeline.

**Farm Level**:
A named tier of a club's minor-league system in **League Config**; assigned
prospects develop on abstracted tracks — or under **Simmed Minors** if the
level is simulated.

**Simmed Minors**:
An optional, per-**Farm Level** mode where a level plays real games on the
same system as the majors, replacing abstracted development for that level.

**Dynasty**:
A franchise league that chains seasons: contracts expire, players age and
retire, **Draft Class**es arrive, and career records accumulate.

**League Tape**:
The chronological log of league-ops and seat decisions — the non-game half
of a season's replay/audit record, beside per-game **Tape**s.

### Networking

**Host**:
The machine (and its player) running the authoritative sim for a networked
game; the only writer of game truth. A Host may also occupy a **Manager
Seat**.
_Avoid_: server, server-side, lobby

**Invite Token**:
A host-generated, per-game credential carrying a role — spectator or one
bound **Seat Token**; revocable, with no authority across games.

**Seat Token**:
An **Invite Token** bound to a single team's **Manager Seat** for one game.

**Audience**:
The visibility class stamped on every streamed event — **Broadcast View**,
a club's **Dugout View**, or **Host** — filtered server-side, enforced by
test, assumed hostile-client-proof.

**Broadcast View**:
What a spectator may know at the moment it happens: delivered pitches,
plays, scores — nothing called, signaled, or planned ahead.

**Dugout View**:
**Broadcast View** plus one club's private state: its pending
**Instructions**, signs, and scouting reports. Never another club's.
_Avoid_: fog of war (there is none beyond what baseball hides)

**Live Mode**:
An explicitly-entered networking pacing mode with per-seat timing rules;
local hot-seat keeps its indefinite pauses (ADR-0012).

**Shot Clock**:
A Live Mode decision window for one occupied seat; expiry executes that
seat's **Fallback Decision**.

**Fallback Decision**:
The assistant/AI choice recorded on the **Tape** when a **Shot Clock**
expires or a seat drops — a real decision, not the absence of one.

**Manager Console**:
The deliberately tiny web page a **Seat Token** opens: awaits-your-call
state, countdown, command list. The phone-manage path and spec 004's
on-ramp.

**Spectate Page**:
The zero-install web view of any game's **Broadcast View** — scorebug,
play-by-play, pitch tracker.

### Twitch & communities

**Chat Game**:
A **Live Mode** exhibition in which one **Manager Seat** is governed by a
chat community through polls instead of a person.

**Chat Seat**:
The Seat Table role (`chat`) a community occupies; behaves like any seat —
**Commands**, **Instructions**, **Fallback Decision** and all.

**PollOrchestrator**:
The host-side coordinator between a paused decision and a community vote:
template → poll → result → **Command**, with window and tie rules applied.

**CommunityAdapter**:
The interface a community platform plugs into (template out, result in);
Twitch polls are its only implementation — the seam, not a generalization
exercise.
_Avoid_: platform integration layer

**Decision Template**:
The rendering of one decision into at most five legible options: AI-ranked
candidates plus an explicit "AI's choice" and "stick with it". Every poll
must read well to someone who hasn't seen the game.

**Leverage Gate**:
The **Leverage Index** threshold deciding whether a boundary is worth a
vote; Stream Profiles tune it to a target votes-per-game, not vibes.

**Leverage Index**:
The seeded, deterministic measure of how much a boundary's outcome swings
win probability.
_Avoid_: excitement meter

**Stream Profile**:
Named data — vote frequency (Rare/Normal/Frequent), window duration,
points-multiplier — one knob-set per broadcast style.

**Ask Chat**:
The streamer's manual override: force a poll now, or dismiss an
auto-triggered one.

**Chat Sovereignty**:
The governance rule that a legal voted call executes exactly as voted — no
veto, no advisory weighting; the streamer's lever is the **Kill Switch**.

**Kill Switch**:
The streamer control that flips a **Chat Seat** to its seat AI instantly,
reversible at the next boundary.

**Channel Club**:
The chat-managed club's identity, derived from the channel name with seeded
colors/mascot, persisted per channel across games.

**Chat Record**:
The community's aggregate-only ledger: all-time win/loss and the Notoriety
Board of best/worst voted calls. Never attributable to individual voters.

**Notoriety Board**:
The computed hall of shame/glory of voted calls (leverage × outcome
divergence) — celebrating calls, not people.

**Overlay Card**:
The platform-neutral state card in the presentation — "CHAT IS DECIDING…",
countdown, decision banner — fed by **Broadcast View** events so any mirror
or recording narrates itself.

### Broadcast presentation

**Broadcast Director**:
The deterministic system that choreographs every play from event data so
live and replay are the same **Tape** interpreted twice; positions and
timings are its truth, animation is garnish.
_Avoid_: replay engine (too small a name for what it does)

**Staging**:
One play as the Director renders it — routes, timing, camera, cue frames.
A staging is a pure function of (events, seed, presentation settings).

**Mannequin**:
The grey-box rigged body built to the **Asset Contract** that carries all
systems work until commissioned art drops in.
_Avoid_: placeholder (the mannequin is the reference implementation)

**Asset Contract**:
The pre-commission agreement between engineering and artists: shared
skeleton & skinning limits, Clip List, material/LOD budgets,
redistribution-required licensing, provenance format, drop-in acceptance
test.

**Clip List**:
The director state machine's demand sheet in the **Asset Contract**: every
animation by name with frame budget, blend inputs, cue frames, and handedness
variants (L/R, RHP/LHP).

**Neutral Park**:
The single realistically treated generic stadium of v1, with day/night
looks; park rosters and bespoke parks are later content. No weather visuals
until the rules can cancel a game for it.

**Crowd Dressing**:
Instanced spectators with outfit variation, mocap reaction packs, and
section choreography — dressing layered on the dynamic crowd audio.

**Instant Replay**:
A **Tape** playback with virtual cameras and speed ramps, triggered by
leverage like a chat poll or by hotkey; agreement with live staging is a
tested property.

**Announcer**:
The offline TTS voice over the play-by-play feed — offline engine,
licensed voice packs, and deliberately the last thing in the arc.

**Face Freeze**:
The v1 budget rule: motion, stadium, and uniforms get realism; faces and
facial animation are excluded until a future phase lifts the freeze.

### Content pipeline

**Content Library**:
The user's complete universe of authorable objects — teams, leagues, rules
profiles, presets, text templates, name lists, curve sets. There is no
base content; nothing overwrites anything.
_Avoid_: mod manager, database

**Library Object**:
A single authored thing in the library: stable opaque ID, mutable display
name, pure data with zero editor-only state (exportable by construction).

**Immutable Core**:
The small set of non-content the library cannot touch: the fictional-name
denylist, event/params schema keys, and the original built-in calibration
presets (copyable; originals fixed as CI's yardstick).

**Pin & Adopt**:
The versioning rule: leagues snapshot library objects **by value** at
creation; a league changes only through an explicit "adopt current
version" action.

**Example League**:
The deterministic, deletable league offered at first boot — library
content like any other, doubling as the CI boot smoke test.

**Content Pack**:
The folder/zip import-export format for library objects, with a required
manifest (author, license, provenance, versions). Packs add to the library;
they never overlay anything; they never contain executable logic.

**League Wizard**:
The first-boot flow that generates a league into the library from a few
questions (name, size, vibe).

**Calibration Probe**:
The harness-lite report fired when advanced curve edits are saved — a
hundreds-of-games warning like "your league averages 11.2 runs/game."
Warns, never blocks.

**Exportable by Construction**:
The permanent rule that every library object round-trips losslessly through
the pack format, property-tested every CI run — the insurance that makes
the deferred spreadsheet phase an extension instead of a re-architecture.

### Formats & tournaments

**Format**:
An ordered list of Stages, stored by value in league configs with a
`format_version`. The postseason is a Format like any other — MLB October is
preset #1.
_Avoid_: bracket (a Format's presentation, not the thing itself)

**Stage**:
One phase of a Format: a type (RoundRobin, SingleElim, DoubleElim), a Cut,
series lengths, and a seed rule. Every stage type is a plugin consuming a
seeded entrant list and producing a seeded result table — the contract that
keeps future stage types (Swiss) additive.

**Cut**:
A stage's advance rule — top N by seed move to the next Stage.

**Series**:
Best-of-N bundle of ordinary games between two clubs, with a home-field
pattern (2-2-1-1-1, 2-2-1, 2-1, alternating); games carry derived seeds and
normal tapes.

**Clinch**:
The deterministic moment a Series or Stage is decided; a League Tape event
(`series_clinched`).

**Reseed**:
The stage-level seed rule (reseed by standings | fixed bracket) — config, not
taste; MLB presets reseed, esports-style brackets stay fixed.

**Tiebreak Chain**:
An ordered, data-driven criteria list (head-to-head %, run differential,
group record, seeded-PRNG coin flip, one-game playoff). The default chain
reproduces the pre-grammar defaults; MLB's real procedures arrive later as a
chain customization.

**Exhibition Series**:
A standalone best-of-1/3/5/7 between any two clubs — records only, no
league effects; doubles as the playoff-simulation toy.

**Cup**:
A standalone tournament: any set of clubs, any Format, own calendar and
records, transactions frozen by default, own rules-profile reference.

### Dugout (ADR-0027)

**Manager Personality**:
A bounded bias-vector over the named Manager-Layer channels — HOW a manager
leans. Human Instructions override it while seated; it governs AI seats,
Assistant defaults, and fallbacks.
_Avoid_: mixing with Competence (HOW WELL) or Front-Office Q (the war room)

**Archetype**:
An authored preset personality vector with a readable name (the Aggressor,
the Matchup Nerd). Data, not code.

**Competence Scalar**:
The difficulty dial: 1.0 = realistic (only live tier); lower = more decision
variance and seeded suboptimal draws. Declared in MVP — non-1.0 rejects.

**Manager Ledger**:
A manager individual's career record (games managed, W-L, postseason,
awards), accumulating from season one. The entity that hire/fire/legacy
drama would later attach to.

### Rules Profile (ADR-0025)

**Declared Knob**:
A Rules Profile field whose validation exists but whose rule engine does not
yet: accepts its default, rejects everything else with "not in this build."
The rules arc flips knobs to implemented one by one; the reject-path tests
written at declaration become the acceptance net.

**Effective Profile**:
A game's actual rule set — the HOME team's profile (home rules), snapshotted
RESOLVED into the tape. Replay never re-derives a league's profile map.
All profiles in one league share `regulation_innings`.

**Auto Runner**:
A rules knob (default off): from a configured inning, each half-inning opens
with a runner on a configured base — the extra-inning accelerator and the
fast-exhibition lever. Real broadcasts call it the "ghost runner."
_Avoid_: "ghost mode" (an unrelated parked feature — tape-fork what-ifs)

**Tie Game**:
A game result under `tie_after_innings`: level at the end of inning n → T in
the books, W% = W/(W+L+T). Allowed for round-robin stages, rejected for
elimination stages at setup.
_Avoid_: conflating with the Tiebreak Chain (which ranks teams, not games)

**Pitch Clock**:
Baseball's between-pitches rule clock (15/20s): a DECLARED knob — MVP on-
screen clocks are 005 presentation pacing; expiry penalties arrive with the
rules arc.
_Avoid_: using interchangeably with **Shot Clock** (003's seat-decision
pacing) — two clocks, two homes

### Adjudication

**Call**:
What the umpire adjudicated — the value the game advances on. Every
adjudicated play carries one, paired with its Truth.
_Avoid_: using "call" for the pitcher's pitch choice — that is Selection

**Selection**:
The pitcher-agent step of choosing a pitch type and intended Zone Grid cell
(001 §4 step 1). Renamed from "call" 2026-12-17 so that Call means
adjudication and nothing else.
_Avoid_: "call", "pitch call" (broadcast color allowed, design docs not)

**Truth**:
What actually happened, resolved by the engine alongside every Call. Never
sent live to manager seats (challenge integrity); spectators see it per
Reveal Policy; tape and technical audiences always carry it.

**Call Kind**:
The adjudication class on a (Truth, Call) pair: BALL_STRIKE, SAFE_OUT,
CATCH_NO_CATCH, FAIR_FOUL, HR_BOUNDARY, INTERFERENCE — the umpiring six
(ADR-0021) — plus PLAY_TYPE, the scorer's classification family
(ADR-0032; not an umpire call).

**Umpire Mode**:
A Rules Profile field — canonical | human | abs | hybrid. **Canonical mode**
(call := truth, zero variance) is the default and preserves today's
calibration exactly; other modes arrive with their own calibration bands.

**Reveal Policy**:
When spectators/broadcast may see a play's Truth. Default: after the next
pitch (broadcast-reality); strict mode: only when the game itself reveals via
review.

**Challenge Play**:
A reserved manager Command (target play, flag budget, timing window) that
asks the league to consult Truth about a Call. Named in the vocabulary now;
implemented by the rules arc — until then, "not in this mode."

**Game-Day Roster**:
The team available for one game — a subset of the active roster, composed by
the AI engine step or a human's LockLineup, locked into the tape (degenerate
= full active roster in MVP). In-game substitutions draw only from it.
_Avoid_: "lineup" (that is the nine + starter), "starting roster"

**Active Roster**:
The contracted set (Rules Profile `active_roster_size`) that drafts,
contracts, trades, waivers, and reallocation operate on. Injuries and rest
live between active and game-day.

### Scouting Fog (spec 007)

**Scouting Fog**:
The league state where front offices plan on perceptions, never true cards —
the war-room twin of ADR-0021's calls-vs-truth seam. The sim plays on truth;
the war room plans on fog.

**Visibility Axis**:
League-creation choice, frozen into League Config: `full_info` (opt-out,
regression guard) | `range` (default: banded cards). Eternal mode is the
named third slot, unpromoted.

**True Card**:
A player's actual subskill set. Sim/tape/calibration data; broadcast shows it
only in `full_info` leagues. The human GM's true-card toggle is a user-only
pure view — never recorded, never consulted by AI.
_Avoid_: "OVR", stat-sheet shorthand; grade in 20-80 vocabulary

**Subskill**:
One of nine derived 20-80 grades (position: power/contact/eye/speed/defense/
throwing; pitcher: stuff/control/durability) — a pure function of the sim's
private 0–100 attributes (ADR-0023). **Composite C** is their weighted
overall grade (the single sort key when one number is unavoidable).

**Band**:
A player's public read range per subskill — tier-keyed width + scoutability,
clipped to [20, 80], recomputed at season boundaries. Identical for every
org: the Fog hides reality, never other front offices' data.

**Scoutability**:
Hidden per-player seeded scalar: some players are "obvious," some are
"mysteries" — widens bands.

**Public Perception**:
Bands + public stats read without any org's sharpening — the broadcast/HUD
input ("widely regarded as a 55 defender") and every viewer's shared number.

**Card View**:
An org's posterior on a player (bands refined by recency, sharpened by Q) —
the ONLY legal valuation input at front-office seams (ADR-0022); true-card
reads there are review violations.

**Front-Office Quality (Q)**:
Per-org scalar sharpening the Card View (band narrowing + noise reduction).
Audiences see rough reputation; opponents see nothing. No-op in `full_info`.

### Free agency (ADR-0026)

**FA Market**:
The single signing mechanism: sealed simultaneous best offers, one
marquee-first deterministic pass, competitive premium on contested players,
unsigned stay in the Pool. Waivers, releases, and expiries all feed it; no
second path exists.

**Competitive Premium**:
Suitor-count scaling inside the offer formula (valuation × (1 + k·n)) —
interest raises price without negotiation theater.

**Preference Utility**:
The player's deterministic decision function over floor-clearing offers —
money / winning / term / loyalty with seeded per-player taste variance.
Highest bid can lose.

**Loyalty Uplift**:
The incumbent org's utility-side bonus when its own free agent evaluates
offers. Sized in League Config; a nudge, not a privilege — no matching
window exists.

**Penalty-Soft Budget**:
Above-comfort offers are legal: AI pays a steep utility penalty, humans get
warnings. Blocks are for roster legality, never for money.
_Avoid_: calling it a "salary cap" (there is none)

### Roster acquisition

**Reallocation Procedure**:
One engine for moving players among clubs by ordered picks: order rules
(snake, seeded coin flip, reverse standings), eligibility/protection, position
caps with deterministic re-picks, pace regime, leftovers to the FA Pool.
Fantasy, expansion, and future Rule 5 drafts are its parameterizations.

**Fantasy Draft**:
League-creation roster priming where the entire player pool is drafted —
snake order, fresh one-year contracts at pool-derived values, playable by
human seats (Assistant auto-picks on drop), fully auto for observers.
_Avoid_: rookie draft (that is the annual Draft Class, T-049)
