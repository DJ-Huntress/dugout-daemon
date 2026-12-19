# Two-layer decisions; one command vocabulary for humans and AI

The dugout seat is optional and may be human or AI — possibly remote — so
the interface between "a manager's intent" and the sim must be a protocol,
not a code path. We decided on two decision layers: the **Manager Layer**
(lineup, substitutions, pitching changes, signs, **Instructions**) is the
full command vocabulary, executed by a human seat or the **Manager AI**
through the identical **Command**/**Instruction** protocol; the
**Player-Agent Layer** (per-pitch selection, swing/take, routes, baserunning
judgment) is always AI, steerable by Instructions but never directly
commanded.

## Consequences
- A human manager can never be "more connected" than the AI: same commands,
  same effects — which makes AI-vs-AI and human-vs-AI games structurally
  fair and lets an empty seat be filled by policy data.
- Managers cannot micromanage pitches or fielding routes by accident of API
  growth; adding a command means extending both consumers deliberately.
