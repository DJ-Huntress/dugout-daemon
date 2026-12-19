# 004 — Twitch Plays Baseball

- **Status:** Draft for implementation (design grilled to closure 2026-12-17)
- **Builds on:** spec 003 (Live Mode shot clocks, Fallback Decision, host
  server, audience-filtered events), spec 002 Seat Table, spec 001 Manager
  Layer vocabulary (ADR-0004). New ADR: 0014.
- **Scope decision:** chat collectively manages one club in hosted games.
  **Deferred by name:** chat season seat (fixture games), "manager of the
  night" single-viewer format, flavor polls, pre-game instruction vote,
  non-Twitch community adapters, predictions API, text-vote counting,
  clip/summary export.

## 1. Statement

A **Chat Game** is a networked exhibition game (spec 003) where one Seat
Table row carries a new role — `chat` — governed through native Twitch
polls. Chat is sovereign: legal-but-terrible calls execute, and the
community's record stands forever. The streamer's lever is the kill switch,
never a veto.

## 2. Bridge & identity

- The **PollOrchestrator** runs in the host process. Community integration
  sits behind a `CommunityAdapter` interface (DecisionTemplate out,
  VoteResult in); the only implementation is `TwitchPollAdapter`.
- Facts pinned 2026-12-17 (verified vs Twitch docs): polls = 2–5 choices,
  one concurrent poll, duration set per poll, one free vote per account
  (channel-points multiplier optional — exposed, default off); results via
  EventSub `poll.begin/progress/end`; poll creation requires a **user
  access token whose ID matches the broadcaster** (scope
  `channel:manage:polls`) — the bridge therefore runs on the streamer's own
  grant, per-channel, no app-verification queue (which is paused anyway);
  polls require the (now non-Affiliate-gated) Monetized Streamer Agreement.
- **Secret storage:** OS keyring (Windows Credential Manager / macOS
  Keychain / Linux Secret Service); documented 0600 plaintext fallback for
  BSDs/headless, with an in-UI warning. Scopes minimal: polls
  create/read only — no chat-reading scope required.

## 3. Vote flow at a pitch boundary

1. Sim pauses at a boundary (Live Mode). **Leverage Gate** scores the
   pending decision; if ≥ threshold (or streamer hits **Ask Chat**),
   continue; else the seat's AI executes with chat's standing Instructions.
2. Decision renders as a **Decision Template** (≤5 options; §4).
3. Adapter creates the poll (duration = Vote Window; default 60s,
   profile-configurable). Overlay Card: "CHAT IS DECIDING…" + countdown.
4. Result → Command into the standard validated pipeline:
   - majority wins → that command;
   - **tie → the seat's AI picks among the tied options** (seeded; tape
     records the tie and the pick);
   - no votes / poll expired unanswered → **Fallback Decision** (spec 003).
5. Manual **Ask Chat** preempts an in-flight auto-poll (discard, rerun).
6. Illegal-but-voted options can't exist: templates only offer legal
   options; the rules engine remains the final authority regardless.

**Failure doctrine:** poll-creation failure → one retry → Fallback Decision
(executed, noted in streamer UI, game continues). EventSub disconnect →
resubscribe, but the window deadline never extends: unresolved votes
resolve by Fallback. Tape equality holds: every outcome is a recorded
decision.

## 4. Decision Templates (the ≤5 ceiling, embraced)

Templates = data + AI candidate ranking, so every poll reads well with the
game unseen. Always includes an explicit **"AI's choice"** option and a
**"stick with it"** (status-quo) option. v1 set:

- **Pitching change:** top 3 relievers by AI evaluation + AI's choice + stick
- **Pinch hitter:** top 2 position players + AI's choice + stick
- **Steal / extra-base signs:** go / no + AI's choice
- **Bunt sign:** bunt / swing away + AI's choice
- **Intentional walk:** walk him / pitch + AI's choice
- **Pull the starter now:** yes / no + AI's choice
- **Instruction dial** (one dial per poll, e.g. baserunning aggression):
  that dial's bounded values — manual-Ask-Chat only (not auto-polled)

## 5. Leverage Gate

- Sim computes **Leverage Index** (standard baseball-analytics LI from base/
  out/score/inning context) per boundary — seeded, deterministic, golden
  tests against known table values.
- **Stream Profiles** (data): Rare ≈ 3–5 polls/game, Normal ≈ 8–12,
  Frequent ≈ 15–20 (threshold-tuned so profile means votes, not vibes).
- Manual override works both directions: force a poll, or dismiss an
  auto-triggered one.

## 6. Sovereignty & moderation

- Chat's legal calls execute as voted. No veto window, no advisory
  weighting — the drama is the product (ADR-0014).
- **Kill switch:** flips the `chat` seat to the seat AI instantly
  (broadcast event + overlay state); re-enable at the next boundary.
- Twitch-native moderation applies untouched: ending a poll, timeouts,
  slow mode, follower-only voting rules are streamer settings we neither
  own nor override.
- **Anti-harassment default (hard rule): aggregate-only vote records.**
  Nothing attributes a decision to individual voters — the Notoriety Board
  celebrates calls, not people.

## 7. Stream packaging (in-scope picks)

- **Channel Club:** identity auto-derived from the channel name, seeded
  colors/mascot from the generator; persisted per channel (DB) across games.
  Chat's club bats at home.
- **Chat Record:** per-channel all-time W/L; **Notoriety Board** of
  best/worst voted calls — computed from tape/boxscore queries (highest
  leverage × outcome divergence), a stats feature, not a video editor.
- **Overlay Card** in the presentation view: idle / CHAT IS DECIDING +
  countdown / decision banner ("CHAT CHOSE: THE CLOSER. IT COULD GO
  WORSE."). Card state rides BROADCAST-audience events, so the 003 web
  spectate page and recordings narrate themselves. Twitch's native poll UI
  renders in parallel; the Card is the platform-neutral layer.

## 8. Testing

- `FakeAdapter`: scripted deterministic vote streams for e2e + proptests
  (full chat game end-to-end; determinism and tape equality vs equivalent
  recorded-decision run).
- Adapter contract tests against recorded Helix/EventSub payloads.
- Leverage Gate golden values; tie → AI-picks-among-tied seeded determinism.
- Failure-injection: poll-create failure, EventSub drop mid-window, token
  expiry — each must degrade to Fallback per §3 doctrine.
- Sovereignty: voted-but-illegal options cannot appear in templates; rules
  engine rejection path still exercised.

## 9. Risks

- **Poll fatigue:** the profiles exist to make vote frequency a tuned
  number; Notoriety Board is the antidote to "why are we voting" apathy.
- **Twitch API drift:** bridge is one adapter behind an interface; drift
  costs a patch, and the FakeAdapter keeps the game testable regardless.
- **Token = channel authority:** scoped to polls, keyring-stored, revocable
  by the streamer from Twitch itself at any time; documented plainly.
- **Mob dynamics:** aggregate-only records + native moderation + kill
  switch are the whole safety story on purpose; anything heavier is a
  feature of the platform, not of the game.

## 10. Worklist (continues from 003's T-073)

- [ ] T-074 Leverage Index metric in sim (seeded; golden-table tests)
- [ ] T-075 CommunityAdapter interface + FakeAdapter (scripted votes)
- [ ] T-076 TwitchPollAdapter: Helix poll create + EventSub results (contract tests vs recorded payloads)
- [ ] T-077 Broadcaster OAuth grant flow + keyring storage (file-fallback UX + warning)
- [ ] T-078 Seat Table `chat` role wired to Live Mode host games
- [ ] T-079 Decision Template engine: candidate ranking, ≤5 options, "AI's choice"/"stick" semantics
- [ ] T-080 PollOrchestrator: gate→poll→command; window→Fallback; tie→seeded AI; manual preemption
- [ ] T-081 Stream Profiles: Rare/Normal/Frequent thresholds, window durations, points-multiplier toggle
- [ ] T-082 Kill switch UX + seat-state events + overlay states
- [ ] T-083 Overlay Card (native) + BROADCAST-audience card events (web page picks it up free)
- [ ] T-084 Channel Club identity: channel-derived name, seeded colors/mascot, per-channel persistence
- [ ] T-085 Chat Record: per-channel W/L; Notoriety Board queries from tape/boxscores (aggregate-only)
- [ ] T-086 Failure doctrine: retry→Fallback, token-expiry UX, EventSub resubscribe without window extension
- [ ] T-087 E2E chat game via FakeAdapter: determinism + tape equality + sovereignty rejection paths
- [ ] T-088 Streamer guide: monetization-agreement prerequisite, scopes, kill-switch etiquette (docs)
