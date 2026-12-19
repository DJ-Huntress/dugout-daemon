# 005 — Broadcast Presentation

- **Status:** Draft for implementation (design grilled to closure 2026-12-17);
  the **art track** additionally gates on artist convocations (W-ART, §7).
- **Builds on:** spec 001 §10's geometric baseline (renderer owns zero
  gameplay truth, ADR-0001), spec 004's leverage gate (replay triggers),
  spec 003 (spectate/audience plumbing unchanged; web page stays flat HTML).
  New ADRs: 0015 (staging = interpretation of the tape), 0016
  (asset-contract art integration; mannequin-first; Face Freeze).
- **User decision of record:** the aesthetic strategy is **realism pursuit**
  with a strict v1 budget — motion, uniforms/equipment, stadium get realism;
  **faces do not** (named later phase).

## 1. Statement

The arc from capsules to broadcast. The governing idea (ADR-0015):
**presentation is interpretation of the tape.** A Broadcast Director reads
event data (outcomes, vectors, timings) and choreographs every play so
movement is *timed to the record*; live and replay are the same tape
interpreted twice and must agree exactly. Emergent ball-physically-staged
fielding is rejected — its last 10% contradicts the tape.

Two tracks with one seam: **systems** (now, mannequins) and **art**
(artists, Asset Contract). The web spectate page deliberately remains flat
HTML — this spec skins the native client, not the web add-on.

## 2. The Broadcast Director (005a — systems core)

- Choreography graphs per play type: delivery → swing/take at the contact
  frame → fielder route to the interception point → throw → catch → tag,
  with runners' leads, tags, slides, and home-plate plays. Positions/timings
  come from event data; the director is deterministic given (events, seed,
  presentation settings).
- Movement is director-driven (interpolation/easing via `bevy::curve` —
  `AnimatableCurve`, `EaseFunction`, `CubicSegment::new_bezier_easing`);
  animation arrives as garnish on top.
- Animation: Bevy 0.20 patterns from the pinned `bevy-animation` skill —
  per-role `AnimationGraph`s, `AnimationTransitions::play` cross-fades,
  `AnimationMask` isolation (upper-body throws while running legs),
  `#[derive(AnimationEvent)]` + `On<E>` observers for audio/VFX cues
  (bat-crack frame, footfalls, release frames).
- Staging rules must be unit-testable against scripted event lists
  (asserted timings/positions, no rendering).
- **Mannequin** (ADR-0016): a grey-box rigged body built **to the Asset
  Contract** (skeleton, skinning limits, clip names) — commissioned art
  drops in without touching the director.

## 3. Broadcast HUD + data viz (005b)

Full-screen treatment: broadcast scorebug, lower thirds, player nameplates
with numbers, count/pitch tracking; Statcast-style viz computed from event
data — trajectory ribbons, exit-velocity/launch-angle labels, pitch AR in
the zone. All viz consumes BROADCAST-audience events (a spectator sees only
what broadcast may show; ADR-0011 invariants still apply).

## 4. Replays & cameras (005c)

- **Instant replay = tape playback**: virtual cameras + speed ramps,
  triggered automatically by the spec-004 leverage gate (HR, walk-off, big
  defensive plays) and manually ("replay that" hotkey); viewer-facing
  auto-roll with skip control.
- Camera set v1: broadcast wide, batter-side, pitcher-side, center-field
  low; director-driven camera policy + replay virtuals.
- Live/replay consistency is a *tested property*: same tape ⇒ same staging.

## 5. Audio (005d)

- Mix policy per the `bevy-audio` skill: application mix groups
  (master / ambience / crowd / SFX / voice) with announcer duck;
  `AudioSink`/`SpatialAudioSink` for park-space sources (built-in spatial
  is stereo panning — fine; HRTF out of scope).
- SFX v1: bat crack varied by exit quality, catch/throw, umpire call
  accent, crowd beds; park ambience (outfield wind, distant PA).
- **Dynamic crowd**: layered crowd audio whose intensity tracks event drama
  and leverage — the cheapest huge realism win.
- **TTS Announcer is LAST (005f)**: offline engine abstraction (no cloud
  dependency for a free release; voice packs treated as licensed assets),
  a voice adapter over the play-by-play text, mix-integrated. Rushing the
  announcer embarrasses the broadcast; it ships when the rest is solid.

## 6. Art integration (005e — contract+delivery gated)

- **Neutral Park (single)**: one realistically treated generic park;
  day/night lighting as pure presentation. **No weather visuals**: the
  rules don't model rainouts, so presenting rain would show a rule that
  doesn't exist (glossary-level lie). Park rosters deferred.
- **Uniforms & equipment**: per-club materials (incl. Channel Club colors
  from 004), cloth treatment, caps/gloves/bats; realism spend #2.
- **Motion**: licensed mocap + commissioned-artist cleanup/retiming to the
  contract's frame budgets; licenses tracked in provenance like all assets.
- **Crowd dressing**: instanced crowds with outfit variation, mocap
  reaction packs, section choreography (wave, 7th-inning stretch).
- Realism budget v1 (strict): motion authenticity ▸ stadium fidelity ▸
  uniforms/equipment. **Faces: excluded — the Face Freeze.** Cap-hiding +
  broadcast camera distances make faces the most expensive, least-visible
  spend; a named later phase may revisit with revenue-shaped eyes.

## 7. The Asset Contract (W-ART workflow — starts NOW, in parallel)

Artist convocations must produce, before any commission is signed:

- Shared skeleton + skinning limits (bone budget, blendshape policy);
- **Clip List** mapped to the director's state machine: clip names, frame
  budgets, blend inputs, event-cue frames — per-role, with left/right and
  RHP/LHP variants;
- Material/texture budgets + LOD tiers (perf budget: 60 fps mid-range
  desktop, measured via `bevy-diagnostics-profiling` gates);
- **Licensing terms: perpetual redistribution rights are non-negotiable**
  (free public release); credit-OK licenses acceptable; provenance
  manifest entries per file (source, version, license, date acquired);
- Acceptance: every clip passes the mannequin integration drop-in test.

ASSETS.md + machine-readable manifest live in `content/`; the audit is a
release gate (no unprovenanced asset ships).

## 8. Verification

- Choreography golden tests: scripted event sets → offscreen renders →
  frame-set snapshots within tolerance (presentation drift allowed only
  inside budget) + a curated **100-play watchlist** (each deferred play
  type represented) reviewed at milestones.
- Director unit tests (timings/positions from events, no render).
- Staging↔tape consistency property test: live render vs replay render of
  the same tape agree.
- Audio: golden loudness/mix snapshots for the drama ladder (silence →
  dinger).

## 9. Explicitly deferred (named)

Clip/video export (upstream `bevy_capture` pins Bevy 0.19 & headless-only —
verified 2026-12-17; homegrown ffmpeg path adds runtime dep — revisit when
upstream moves or demand justifies); faces/facial animation (Face Freeze);
park rosters & bespoke parks; weather visuals (gated on the rulebook's
rainout rule); custom mocap shoots; console/Steam Deck ports; HRTF/advanced
audio graphs; anything web-client.

## 10. Risks

- **Art schedule is the product schedule** for 005e only — the two-track
  plan exists precisely so 005a–d never wait on artists; discipline: any
  system built against the mannequin must not assume art-specific internals.
- **Realism uncanny valley** (chosen risk): mitigated by strict budget
  placement (motion first) and the Face Freeze.
- **Choreography combinatorics**: golden tests + watchlist are the net;
  unhandled plays degrade to "director default staging", never to T-pose.
- **License drift** on mocap/asset packs: provenance manifest + release
  audit gate.

## 11. Worklist (continues from 004's T-088)

### 005a — Director & staging (mannequin)
- [ ] T-089 Asset Contract: draft skeleton standard + clip-list template + license terms; artist convocation agenda
- [ ] T-090 Broadcast Director: play-type choreography engine from event data (deterministic)
- [ ] T-091 Mannequin rig per contract + material/LOD budget placeholder
- [ ] T-092 AnimationGraph wiring: transitions, masks, AnimationEvent cues (bat crack, release, footfalls)
- [ ] T-093 Baserunning & multi-entity staging (leads, tags, slides, home plays)
- [ ] T-094 Choreography golden tests + 100-play watchlist doc

### 005b — HUD & viz
- [ ] T-095 Broadcast HUD skin: scorebug, lower thirds, nameplates/numbers
- [ ] T-096 Data viz: trajectory ribbons, exit velo/launch angle labels, pitch AR (BROADCAST-audience only)

### 005c — Replays & cameras
- [ ] T-097 Instant replay: tape playback, speed ramps, leverage-gated auto-triggers + manual hotkey + skip
- [ ] T-098 Camera set (4 live + replay virtuals) + director camera policy

### 005d — Audio
- [ ] T-099 Mix groups (master/ambience/crowd/SFX/voice) + announcer duck + loudness snapshots
- [ ] T-100 SFX v1 set + park ambience beds
- [ ] T-101 Dynamic crowd audio mapped to drama/leverage

### 005e — Art integration (contract+delivery gated)
- [ ] T-102 Neutral Park: realistic single park + day/night looks (no weather visuals)
- [ ] T-103 Uniforms/equipment system: per-club materials incl. Channel Club colors
- [ ] T-104 Licensed-mocap pipeline: provenance manifest (ASSETS.md), artist cleanup/retiming, drop-in test
- [ ] T-105 Crowd dressing: instancing + variation + reaction packs + section choreography
- [ ] T-106 Release asset audit: every shipped file provenance-complete (CI gate)

### 005f — Announcer (last)
- [ ] T-107 TTS announcer: offline engine abstraction + voice-pack licensing + play-by-play voice adapter
- [ ] T-108 Perf budget: 60 fps mid-range gate via diagnostics; LOD enforcement; published numbers
