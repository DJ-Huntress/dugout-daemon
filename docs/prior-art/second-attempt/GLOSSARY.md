# baseball-sim

A baseball simulation whose core is a watchable game; league and franchise play are optional layers on top. This glossary is the project's canonical domain vocabulary — design discussion and code use these terms, not their avoid-list synonyms.

## Language

**Sim**:
The authoritative engine that plays a baseball Game and produces its complete record. It is never driven by the Broadcast.
_Avoid_: engine, backend

**Broadcast**:
The 3D presentation a user watches — field, motion, scorebug, pop-ups, commentary — reading the Sim's record of a Game.
_Avoid_: viewer, renderer (renderer is a part of the Broadcast, not the whole)

**Rulebook**:
The rules a Game is played under, supplied as input data: real baseball, a user's fantasy rules, or anything between. Changing the Rulebook never requires changing the Sim's shape. A Rulebook acts by occupying **Hook**s — selecting variants, setting parameters, remapping awards — never by executing code.
_Avoid_: settings, game options

**Rule**:
One authored statement inside a **Rulebook**, occupying one **Hook** of the Game flow: a variant choice from the engine's menus, a bounded parameter, or a remapped award. A Rule is always data — never a program, never naming an **Attribute**.
_Avoid_: setting, option, script, mod

**Hook**:
A named point in the engine's fixed flow skeleton where a **Rulebook** may replace the default: it selects a variant from an engine-implemented menu, sets parameters, or remaps an award. Adding a Hook is an engine change; occupying one is data.
_Avoid_: extension point, plugin, slot

**Resolution**:
One application of dice to a situation in the flow skeleton: it reads the situation and **Attribute** weights, draws from the seeded RNG stream, and emits events. The contact Resolution is currently a single weighted draw with a replaceable interior (ADR-0009).
_Avoid_: computation, dice roll (a roll is one draw inside a Resolution, not the step)

**Attribute**:
One named, editable measure of a Player's ability, and an internal weight of the Sim's dice: Rulebooks and fantasy rules reference events and outcomes, never Attributes. The Attribute model is deliberately small enough that a fantasy creator can look at a full Player sheet without being overwhelmed.
_Avoid_: stat, skill, rating (rating reserved for derived/composite values, if any)

**Trait**:
A named quirk of a Player, one of at most three slots: a bounded delta layered onto **Attribute** weights when a named moment arrives (first pitch, two strikes, RISP). A Trait never creates events and never overwrites a dial's unconditional value.
_Avoid_: perk, special, tendency (tendency is carried by the sheet's behavior Attributes)

**Baseline**:
The committed set of target distributions naming which baseball the Sim is checked against — a versioned, named object with provenance (the binding one: the current game, 2024–2026). A Baseline is a health check on the Sim's math, never an input to play; a user-tweaked Baseline flavors a League without moving any gate.
_Avoid_: ground truth, goal (targets check the formulas; they do not cause them)

**Decision**:
A management choice offered during a Game (lineup, pitching change, steal call, and similar). It is answered by a human or by the Auto-manager, and every answer is recorded in the Game's record.
_Avoid_: input, command

**Game Record**:
The complete, replayable account of a Game — its events, **Decision**s and answers, and ball-flight samples. It is the only channel from the **Sim** to the **Broadcast**.
_Avoid_: replay (a replay is the act of playing back a Game Record), log, save (a save is a stored collection of Game Records plus League state)

**Auto-manager**:
The AI that answers a **Decision** when no human does — by choice, or because a timeout elapsed.
_Avoid_: CPU, bot

**League**:
Any of the optional, customizable layers above the Game — seasons, minors, scouting, finances, front-office personalities. A League consumes the Sim; nothing in a League changes how a single Game is played beyond its **Rulebook**.
_Avoid_: franchise, dynasty (names of specific future League layers, not the concept)
