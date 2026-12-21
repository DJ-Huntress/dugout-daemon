# 003 — Networked Matches & Spectating

- **Status:** Draft for implementation (design grilled to closure 2026-12-17)
- **Builds on:** spec 001 (headless core, event/command protocol,
  Manager Seat), spec 002 (Seat Table with reserved `remote` role, T-045
  contract tests). New ADRs: 0011, 0012, 0013.
- **Scope decision:** remote manager seats + spectator feed/web contract.
  **Deferred by name:** Twitch chat-managed games (→ spec 004; the manager
  console here is its on-ramp), persistent league host, official
  relay/lobby service, in-game text chat, spectator-side speed override.

## 1. Statement

Games become shareable: the machine running the sim **is** the server
(host-and-play). Remote humans occupy Seat Table rows exactly as local ones
do; spectators watch any game from native or web. There is no netcode in the
replication sense (ADR-0011): clients never simulate, never roll back, and
never hold truth — the server pushes domain events and accepts commands.

## 2. Transport & protocol

- **WebSocket + serde JSON.** One protocol for native and web clients;
  human-debuggable (browser console / websocat); baseball's event rate
  (~hundreds/game) makes JSON cost irrelevant.
- **Envelope:** `{version, seq, audience[], payload}`. Version handshake is
  strict: mismatched protocol ⇒ connection rejected with an upgrade message;
  no compat drift.
- **Event fan-out:** reuses spec-001 sim events verbatim inside the
  envelope; every event type gets an audience tag during an inventory pass
  (T-061). `audience ∈ {BROADCAST, HOME_DUGOUT, AWAY_DUGOUT, HOST}`.
- **Truth policy (ADR-0021):** adjudication events carry (truth, call);
  `HOME_DUGOUT`/`AWAY_DUGOUT` feeds **never** receive live truth — seats
  decide challenges blind (integrity, same class as dugout secrecy). BROADCAST
  receives truth per **Reveal Policy** (server-side timing; default: after the
  next pitch — the broadcast-reality setting; strict mode: only when the game
  reveals via review). HOST/technical + tape carry both unconditionally.
- **Command intake:** remote commands enter the same validated pipeline as
  local seat input; the server is authoritative on legality regardless of
  what a client believes.
- **Join/snapshot/reconnect:** on connect (or rejoin) the server sends a
  state-snapshot event then the live tail; no sequence-gap repair — the
  game's Tape covers history, snapshots cover present.
- **Pacing metadata:** host controls game speed; clients follow live with
  local smoothing. `broadcast_delay_secs` (default 0) optionally delays the
  BROADCAST audience feed for streamers.

## 3. Fair view (protocol invariant)

The server enforces per-audience visibility so a modified client cannot see
hidden information (ADR-0011). Invariants, test-enforced:

- Pitch **type and location** become BROADCAST-visible at delivery — never
  at call.
- Dugout-side state (pending Instructions, signs not yet executed, internal
  manager reasoning, scouting reports) is club-private: never leaves for
  another audience.
- Spectators receive exactly BROADCAST; each seat receives BROADCAST +
  own-dugout.

## 4. Trust & access

- **Host invite tokens:** host generates codes/links carrying a role —
  spectator, or a **Seat Token** bound to one team. Token entropy per
  current best practice, scope = one game session, revocable by host.
  No accounts, no external identity required.
- Server-side rate limits, message size caps, token attempts throttled.
- Cloudflare **Access** (free ≤50 users) documented as an optional front
  door for hosts who want real logins; never required by the game.

## 5. Live mode (ADR-0012)

Networked games layer pacing rules over spec-001's pause model:

- **Shot clock:** each occupied remote human seat gets a decision window at
  a pause (default 60s; host-configurable 15–600s).
- **Fallback default:** expiry executes the seat's assistant/AI default
  decision; the game never stalls on an absent manager.
- **Drops:** disconnect hands the seat to assistant coverage immediately;
  rejoin permitted anytime within the same game (same token); rejoin
  receives a snapshot and resumes.
- **Local play unchanged:** hot-seat pauses still wait indefinitely.
  Indefinite-pause remains the local product's soul; live mode is an
  explicitly-entered mode, not a global default.

## 6. Clients

- **Native app client:** join-by-link; spectate any game or occupy a seat
  with the full spec-001 UX. The host process can also play/host-seat
  locally at zero cost.
- **Spectate web page:** pure HTML/CSS/JS over the JSON protocol —
  scorebug, play-by-play, pitch/strike-zone tracker, game picker.
- **Manager console web page (minimal is a hard constraint):** seat token
  in; shows "dugout awaits your call" with the shot-clock countdown and a
  command list sufficient for core Manager Layer calls. The phone-manage
  fantasy and spec 004's on-ramp.

## 7. Hosting & exposure (ADR-0013)

Host-and-play: the game serves WebSocket on localhost. Exposure is
**documented, never integrated**:

- **Cloudflare Tunnel quickstart** (facts, verified 2026-12-17): full
  WebSocket support per Cloudflare's own FAQ; outbound-only (no port
  forwards); free on all plans; optional Access gating free ≤50 users.
- **Tailscale note:** great for persistent friend-group rooms (clients
  install Tailscale, game serves its port); embeddable `tsnet` is Go-only —
  Rust integration is deliberately not on the roadmap.
- Port-forwarding appendix for the brave (dynamic-DNS + no-TLS caveats).
  The guide trio (Cloudflare Tunnel / Tailscale / port-forward) ships in
  the README with the T-166 doc bundle — old_spec_3 ask, 2026-12-22.
- No tunnel binaries shelled out from game code; a join link is just a URL.

## 8. Persistence & determinism

Unchanged on purpose: networked games produce identical **Tape**s (remote
commands are commands), boxscores, and Tuning Hash records; the DB lives on
the host; the sim crate learns nothing about sockets (server/pacing/auth
code lives in host/app crates).

## 9. Testing

- Fairness differential tests: adversarial audience traces assert the §3
  invariants (no pre-delivery pitch data, no cross-dugout leaks).
- Reconnect fuzz: random drops/rejoins vs assistant coverage; tape equals
  an equivalent no-drop run with fallback decisions recorded.
- Shot-clock unit tests incl. fallback decisions landing on tape.
- Version-handshake rejection; token auth negative tests; rate-limit tests.
- End-to-end local e2e: server + 2 remote human seats + spectator, full
  game, over loopback WebSocket.
- Season parity: remote seats during a 002 day-advance (T-071).

## 10. Risks

- **Protocol versioning pain:** mitigated by strict handshake from v1;
  publish the schema doc (T-073) so community clients pin deliberately.
- **Web console scope creep:** "minimal" is spec'd; additions go through a
  spec amendment, not a PR.
- **Token leakage ≈ identity theft for a seat:** tokens are per-game,
  revocable, and carry no cross-game authority; document the threat.
- **Free-tier drift (CF):** we only document tunnels, so provider policy
  changes cost a doc update, never a rewrite.

## 11. Worklist (continues from 002's T-060)

- [ ] T-061 WS server in host crate: event fan-out; audience tag inventory for every event type
- [ ] T-062 Command intake into the validated pipeline; strict version handshake + rejection UX
- [ ] T-063 Invite/seat tokens: issue, bind, revoke; rate limits, size caps, throttle tests
- [ ] T-064 Audience filter engine + fairness differential tests (§3 invariants)
- [ ] T-065 Live mode: shot clocks, fallback defaults, drop→assistant, rejoin-with-snapshot
- [ ] T-066 Native client mode: join-by-link, spectate, seat occupation
- [ ] T-067 Join snapshot event (state snapshot + live tail), late-join UX
- [ ] T-068 Spectate web page (scorebug, play-by-play, pitch tracker, game picker)
- [ ] T-069 Manager console web page (token, awaits-call state, countdown, command list)
- [ ] T-070 E2E: loopback server + two human seats + spectator, full game, tape equality
- [ ] T-071 Season parity: remote seats live against 002 day cadence (closes T-045's contract)
- [ ] T-072 Hosting guide: CF Tunnel + Access quickstart, Tailscale note, port-forward appendix
- [ ] T-073 Publish protocol/schema doc for community web clients
