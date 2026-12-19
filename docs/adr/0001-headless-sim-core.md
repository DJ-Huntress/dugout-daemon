# Headless sim core with event/command streams; Bevy only in the presentation app

We want a watchable 3D baseball game now, networked/Twitch-viewer-managed
games later, and seasons after that — all sharing one rules truth. We decided
the **Sim Core** is a Bevy-free deterministic crate that plays games
instantly and communicates only via serializable event streams and command
queues; the Bevy app is one consumer that paces playback. Presentation,
future netcode, and future web add-ons become transports/consumers, not
rewrites (the obvious alternative — gameplay state living in ECS systems —
would make every one of those a surgery).

Consequences: sim never touches Bevy types or wall-clock; anything the
renderer needs must exist as an event or a queryable sim snapshot.
