# Replays are tapes (seed + command log + tuning hash), not state snapshots

Given ADR-0002 determinism, a game can be recreated exactly from its seed,
its **Tape** (command log), and the config it ran under. We decided replays
and mid-game saves are just tapes plus an immutable config snapshot and the
**Tuning Hash**, with resume implemented as re-sim-to-pause — instead of
serializing sim state (bevy_world_serialization or bespoke DTOs).

## Considered Options
- In-game state snapshots — rejected: large blobs, versioned-migration burden,
  and two parallel replay mechanisms to keep consistent.
- Event-log replays without re-sim — kept as the presentation-side playback
  mechanism (the **Event Stream**), but the tape is canonical: it re-derives
  truth instead of trusting recorded output.

## Consequences
- A **Tuning Hash** mismatch must hard-fail replay with a clear message
  (sim code changed under an old tape); games store config by value so
  roster/profile edits never corrupt old tapes. Cheap scrubbing/resume is
  bought with re-sim CPU, which is trivial for a baseball game.
