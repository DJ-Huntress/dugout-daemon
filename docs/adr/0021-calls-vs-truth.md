# The game proceeds on calls; truth is recorded alongside

Baseball does not advance on what happened — it advances on what was
**called**, and everything dramatic about review, ABS, and the human strike
zone lives in the gap between the two. The engine as specced had one truth
per pitch (the resolver *was* the umpire, silently), which means imperfect
umpires, challenges, and replay review would have needed a retrofitted split
inside the event schema — protocol surface #1, frozen by 003's network
version. We decided to pay for the concept now, while it's free: every
adjudicated play resolves to a **(truth, call, call_kind)** triple —
generalized across ball/strike, safe/out, catch/no-catch, fair/foul,
boundary, interference — the **call drives the game state**, both values ship
in every event **always** (no schema fork: MVP's **canonical mode** emits them
equal), and **Umpire Mode** becomes a Rules Profile field
(`canonical | human | abs | hybrid`) whose non-canonical entries arrive later
with their own calibration bands, defaulting to canonical so today's tuning
story is untouched.

## Considered Options
- One conflated outcome, split retrofitted when review ships — rejected: a
  mid-protocol-era semantic change to the event schema with live consumers;
  also, retrofits discover that review's call set is every play, not just
  pitches.
- Pitch calls only — rejected: MLB's actual review set is bag plays, catches,
  boundaries, interference; the special case becomes the general mechanism
  under time pressure.
- Truth hidden from the schema until needed — rejected: audience rules must be
  per-field, not per-schema-version, and 003's filtering regime is the natural
  home for the tiering.

## Consequences
- **Tiered truth (ADR-0011's filtering regime carries it):** manager seats
  NEVER receive live truth — challenges must be decided, not optimized;
  spectators get a Reveal Policy (default: after the next pitch, the
  broadcast-reality setting); technical/tape always.
- `challenge_play` is a **reserved command** in the vocabulary (shape:
  target play, flag budget, timing window) — the door is named, the engine
  rejects it as "not in this mode" until the rules arc builds review.
- Era presets gain "the 1970s zone" as a data knob by construction; umpire
  personalities (per-kind error functions, home bias, veteran persuadability)
  slot in later as *contents* of human mode — a 002 pool/assignment feature,
  parked with its home named (docs/IDEAS.md).
- Terminology law: the pitcher's step 1 is **Selection**; **Call** means
  adjudication, full stop.
