# Server-authoritative event streaming with audience-filtered fairness — not replication netcode

Multiplayer could mean replicated sim state with rollback/lockstep — but the
sim is headless and instant (ADR-0001/0002), so there is nothing to
replicate and nothing worth rolling back. We decided: the host runs the
authoritative sim; clients only receive audience-tagged domain events over
WebSocket (serde JSON) and submit commands through the same validated
pipeline local seats use. Fairness is a **server-side protocol invariant**:
every event carries an audience (`BROADCAST`, `HOME_DUGOUT`, `AWAY_DUGOUT`,
`HOST`), and hidden information — pitch type/location before delivery,
opponent dugout Instructions, scouting reports — is never sent to an
audience that shouldn't see it, because a modified client is assumed
possible.

## Considered Options
- Client-side prediction / state replication — rejected: solves a latency
  problem a turn-based-pace game doesn't have, and would make clients
  co-authorities.
- Trust mode (full stream, honest clients) — rejected: audience tags are
  cheap at protocol birth and a wire-version-breaking retrofit later;
  competitive seasons depend on the invariant.

## Consequences
- Latency budget is "a few hundred JSON messages per game" — trivial;
  in exchange the host must always run (accepted: host-and-play, §003).
- Every future event type must be tagged; the audience-tag inventory
  (T-061) is a gate for event additions, enforced by differential tests.
