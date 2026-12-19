# The Attribute Model — Design

Status: proposed — for maintainer approval. The wedge reserved this as its own subsystem session
("Attribute model design … this document requires only the legibility constraint"); this is that
session's output. Companion: ADR-0006.

## Intent

The Attribute Model is the set of named numbers the Sim rolls its dice with. It must be
hand-authorable as text (wedge goal 4), calibratable against Statcast-derived targets, and rich
enough that players read as characters — the depth of player abilities is a founding reason for
this project.

One line: Attributes are the dice's internal weights; humans author them, the engine consumes
them, and nothing else ever references them.

## Goals

1. A settled vocabulary: role blocks (Hitting / Pitching / Fielding / Running), a repeatable
   per-pitch template, behavior knobs on the sheet, and up to 3 Traits per Player.
2. One shared scale with verbal anchors — the same words serve simple-mode authoring labels and,
   later, the scouting and broadcast vocabulary.
3. An authoring model: normal mode edits integers directly; simple mode offers named bands that
   expand (with author-side-seeded jitter) to concrete integers **baked into the file**; a filler
   generator uses the same bands for bulk rosters.
4. A Traits doctrine: named, condition-gated, bounded deltas — conditions are engine vocabulary,
   traits are data — with per-condition honesty about calibration claims.
5. An illustrative roster text shape (the final format is left to the builder).

## Non-goals

- Derived/composite ratings — a presentation nicety with no wedge consumer; the GLOSSARY's
  reservation of *rating* stands until one appears.
- Aging, development, injury (a Durability measure): League-layer concepts that mutate Attribute
  values over time. The Game never uses them.
- Bunt *strategy* and pitch-mix *situation logic*: engine or Decision/Rulebook concerns, not
  sheet shape.
- Scouting mechanics: the model only needs to be compatible — Attributes are latent truth, and
  scouting will later be partial, noisy observation of it.
- Editor UIs of any kind (wedge constraint: text sources).

## Anti-goals (failure even if it works)

- An Attribute named after a season outcome (a `K/9`-style number): outcomes-as-inputs collapse
  the matchup (two "outcome" numbers cannot compose) and turn calibration into a tautology.
- Matchup-split attribute sets (`Contact vs LHP` / `Contact vs RHP` and friends): the platoon
  effect is one dial, not vocabulary multiplication.
- Attributes reachable from Rulebooks or fantasy rules — the engine must never let a Rulebook
  read a number that only exists because of one Player's sheet.
- Sim-time randomness anywhere in the authoring path.
- Free-form trait conditions: conditions are a closed, engine-implemented enum, or we've baked a
  second Rulebook into engine shape (the wedge anti-goal, one family over).

## Constraints (inherited, binding)

- **Legibility is a hard requirement**; the wedge anti-goal "an Attribute sheet that blows a
  fantasy creator's mind" is the bar.
- **The primitive count is capped** at roughly a dozen-or-two named numbers per Player. Growing
  the vocabulary is deliberate — versioned, justified by a calibration delta — because curating a
  flood is the harder task for authors (maintainer's reasoning).
- **Determinism**: the file of record contains integers. The Sim never re-rolls a band, ever.
- **Calibration loop**: Attributes → distribution parameters → events → distributions compared to
  Statcast-derived targets. Every Attribute needs exactly one named consumer in that loop.
- **Rosters are human-editable text**; SQLite remains the save store; text is interchange
  (ADR-0002 rules unchanged).
- Public repo: no machine-specific or tooling detail in this document.

## Approaches considered (where the vocabulary comes from)

1. **Invent bespoke.** Lean, no baggage — but every name and every split would be invented and
   defended from scratch, and baseball fans already own strong priors from shipping games.
2. **Clone an OOTP-depth model.** Fan-proven expressiveness, but dozens of Attributes violate the
   cap and the legibility bar outright, and we would inherit a large space we never calibrate.
3. **The Show-adjacent, purged** *(chosen)*. Modern, legible, everyday names; behavior is already
   on their sheet (Baserunning Aggressiveness); pitch-specific Control/Break prove the
   repeat-per-pitch template in a shipped game. Purged of two patterns it ships:
   - *matchup-split attributes* (`CON L/R`, `POW L/R`) → one Contact, one Power, one Platoon split
     dial (handedness is metadata; see below);
   - *outcome-stat attributes* (`H/9`, `K/9`, `BB/9`, `HR/9`) → decomposed into pitch stuff +
     behavior;
   and deferred one: *Durability* → League layer. Their meter vocabulary (PCI zones) describes a
   timing minigame, not dice, and does not transfer.

A fourth posture — **Attributes as the public API for user rules** — was considered and killed
before these pages: rules touch game events and outcomes only (maintainer decision, ADR-0006).

## Model

**Scale** (all Attributes): integers **0–100**, anchored **50 = average major-league starter**;
for behavior knobs, 50 = the league-average tendency. The populated range falls naturally around
20–80. Values outside it are legal (fantasy monsters are first-class) but *unmodelled* —
calibration claims are made for MLB-like sheets only.

**Metadata, not Attributes**: bat/throw handedness and positional eligibility. Metadata changes
*which* dice roll; Attributes change their *weights*. A two-way Player carries both role blocks —
zero extra machinery. Whether a pitcher bats at all (and with which block in force) is Rulebook
configuration, not sheet shape (builder's call).

### Hitting block

| Attribute | Kind | Feeds |
|---|---|---|
| Contact | ability | whiff avoidance; contact-quality floor given launch conditions |
| Power | ability | exit-velocity distribution → barrel capacity |
| Eye | ability | pitch recognition → ball-4 takes, foul counts (ability side of walks) |
| Chase | behavior | willingness to expand the zone (behavioral side of walks) |
| Swinger | behavior | first-swing / 3-0 aggression — deciding to swing at all |
| Pull | behavior | launch-direction bias → HR/fly outcomes, shift relevance |
| Bunt | ability | bunt-in-play quality; *when* to bunt is Decision/Rulebook business |
| Platoon split | ability | one dial (50 = none): the handedness interaction replacing split L/R attribute sets |

### Pitching block

Global: **Stamina** (ability) — velocity/command fade curve over pitch count.

**Repertoire: one template × up to 5 pitches.** Structure multiplies; vocabulary doesn't.

| Per pitch | Kind | Feeds |
|---|---|---|
| Type | metadata | movement archetype; enum mirrors Statcast pitch classes (four-seam, sinker, cutter, slider, sweeper, curve, changeup, splitter, …) so the calibration oracle speaks the same taxonomy |
| Velo | ability | speed distribution — calibrates directly to Statcast velocity |
| Break | ability | movement magnitude; direction derived from Type + throw hand |

*Anchors inside the template are pitch-type-relative*: a Velo of 50 means league-average
**for that pitch type** (builder's call) — otherwise “average” would rank pitch classes against
each other, and the veteran-knuckleballer archetype becomes unauthorable. Command is absolute
(location is location).
| Command | ability | location-error ellipse |
| Usage | behavior | baseline pitch-selection probability; situational mixing is engine/Rulebook logic |

### Fielding block

| Attribute | Kind | Feeds |
|---|---|---|
| Fielding | ability | hands/clean fielding → error and play-completion odds (range is *composed* engine-side from Speed + Reaction + Fielding — one number doesn't own it twice) |
| Arm | ability | throw velocity in out-dice |
| Accuracy | ability | throw-on-target odds |
| Reaction | ability | jump on contact — partly makes up missing range |
| Block | ability | *catcher-only extension*: wild pitches, passed balls |

### Running block

| Attribute | Kind | Feeds |
|---|---|---|
| Speed | ability | legs — beats throws, extends hits, feeds range |
| Stealing | behavior | jump quality and pickoff exposure |
| Aggression | behavior | extra-base stretching, taking on throws |

Count check: ~15 named numbers for a position player; ~10 + template entries for a pitcher.
Inside the cap.

### Traits

A **Trait** is a name + one condition + a **bounded** delta (proposed cap ±10). Every Player has
**up to 3 trait slots**; on the sheet the trait line reads like a scouting report.

Doctrine:

- **Dials say what's true every pitch; traits say what's *extra* true in named moments.**
  Effective parameter = dial + sum of fired trait deltas, computed per situation, deterministically.
- **Conditions are engine vocabulary; traits are data.** Closed enum:
  `first_pitch` · `two_strikes` · `risp` · `late_innings` · `vs_hand` · `pinch_appearance`.
  Adding a condition is an engine change (small, deliberate, versioned); adding a trait is
  authoring.
- Traits only move numbers that already feed dice. **A trait that can create or change an event
  type is a Rulebook in disguise** and is rejected.
- A trait that would *replace* a dial outright is really a preset (an authoring-time, baked
  construct — simple mode territory) or a Rulebook feature; traits only layer.

Conditions and calibration claims:

| Condition | Calibration claim |
|---|---|
| `first_pitch` | real — first-pitch swing/contact splits are measured |
| `two_strikes` | real — two-strike splits |
| `risp` | real — RISP splits |
| `late_innings` | real, weaker — by-inning splits exist |
| `vs_hand` | real — platoon tables (pairs with the Platoon split dial) |
| `pinch_appearance` | **none — declared fiction.** A drama knob kept deliberately: a bench boost gives the bench a reason to exist, which feeds the Decision seam. Fiction is legal when the spec says so out loud. |

Starter examples (the starter library is left to the builder):

- **Survivor** — `two_strikes`: Contact +8, Power −6.
- **First-Pitch Swinger** — `first_pitch`: Swinger +10.
- **Slider, Oh No** — `two_strikes`: Usage[slider] +15 — the pitcher whose third pitch you know
  is coming and hit anyway.

Note on what did *not* become a trait: **Clutch** is out of the model. Clutch-as-ability is
statistically fictional; if pressure moments are ever wanted as gameplay, Rulebook situational
modifiers are the honest home. `Pull` is behavior (swing intent), not hand physics. Catcher's
`Block` is an extension field, not a universal.

### Simple mode & the filler generator

Normal mode edits integers. **Simple mode** shows the verbal ladder — *Low · Medium · High ·
Very High · Extreme* (proposed bands: 0–39 · 40–59 · 60–79 · 80–89 · 90–100) — because hand-authoring needs words, and words that agree with the scale are one
vocabulary doing three jobs (authoring, scouting fog, broadcast pop-ups).

Choosing a band expands it to a value inside the band **using an author-side seed, at authoring
time, baked to a concrete integer in the file**. Re-opening a sheet in simple mode buckets the
stored integers back into labels for display. The same bands feed a **filler generator** ("nine
Medium fielders and one with a High arm"): mass authoring of farm teams and generic opponents,
and later the test-fixture factory. The Sim only ever sees integers, so the determinism spine is
untouched.

## Illustrative roster (shape only; final text format is the builder's call)

```text
player:
  name: Rosa Delgado
  bat: R      throw: R
  positions: [CF, LF]
  hitting:  { contact: 68, power: 41, eye: 72, chase: 35, swinger: 30,
              pull: 44, bunt: 55, platoon_split: 55 }   # >50 = better vs right-handers
  fielding: { fielding: 66, arm: 73, accuracy: 60, reaction: 70 }
  running:  { speed: 78, stealing: 71, aggression: 64 }
  traits: [Line-Drive Hitter]

player:
  name: Cal Mercer
  bat: L      throw: R
  positions: [SP]
  pitching:
    stamina: 62
    pitches:
      - { type: four-seam, velo: 74, break: 61, command: 58, usage: 38 }
      - { type: slider,    velo: 55, break: 80, command: 63, usage: 34 }
      - { type: changeup,  velo: 48, break: 66, command: 70, usage: 28 }
    traits: [Slider, Oh No]
  fielding: { fielding: 45, arm: 55, accuracy: 50, reaction: 50 }
  running:  { speed: 40, stealing: 30, aggression: 35 }
```

## Evolution rules

- **New primitive**: data-version bump + a calibration justification (a delta the old vocabulary
  could not express). Retired primitives get a documentation tombstone before removal (roster
  compatibility).
- **New condition**: engine change, versioned. **New trait**: data, freely authorable.
- Trait deltas stay bounded; if a quirk wants more than the cap, it wants to be a dial.

## Acceptance (verified by)

- **Archetype expressiveness**: five archetype sheets — opposite-field contact machine; 3-K-100
  hacker; two-way star; fastest-base/glove-challenged defender; a veteran with no velo and pure
  Command — written with **zero new vocabulary**. These become test fixtures (`cargo test`).
- **Legibility smoke test**: a fresh reader (maintainer's eyes) reads one full sheet in ~60
  seconds and can narrate the player in a sentence. Human sign-off, as with watchability.
- **Determinism**: the parse→sim path carries integers only; a golden roster fixture re-simulates
  byte-identically.
- **Calibration readiness**: every Attribute has exactly one named distribution-parameter mapping
  in the calibration harness's model; no Attribute without a consumer (checked as part of that
  harness's design).

## Left to the builder

Final roster text format (TOML vs a purpose-built minimal syntax) · the exact trait delta cap ·
the starter trait library · the Attribute→distribution-parameter mappings (the calibration
session's core artifact) · validation lints (ranges, sanity of traits vs positions, usage sums —
treated as weights and normalized, so they need not sum to exactly 100) · model-version stamping
of rosters · scouting-observation compatibility (fog mechanics are a
later League layer).
