# Art integration via an Asset Contract; systems ship first on a mannequin; faces are frozen

We chose **realism pursuit** with a hobby budget, so the art pipeline —
commissioned models, licensed mocap + artist cleanup — is the longest pole
in the tent, and the classic failure is the seam being authored solo by
engineers and inherited by artists ("the animations don't fit the engine").
We decided: artist convocations produce an **Asset Contract** first —
shared skeleton + skinning limits, the director's **Clip List** mapped to
names/frame budgets/blend inputs/cue frames, material & LOD budgets, and
**perpetual redistribution rights, non-negotiable** (free public release) —
and all presentation systems build now against a grey-box rigged
**Mannequin** built to that contract, so commissioned art *drops in* rather
than integrates. Realism budget for v1 is strictly motion ▸ stadium ▸
uniforms; **faces are excluded (the Face Freeze)** as the most expensive,
least-visible spend at broadcast distance.

## Consequences
- 005a–005d (director, HUD/viz, replays, audio) never wait on artists;
  anything built on the mannequin must not assume art-specific internals.
- Every shipped asset carries provenance (source, license, version, date)
  in ASSETS.md + a machine-readable manifest, with a CI release audit gate;
  no unprovenanced file ships.
- The Face Freeze is a budget decision, not an ideology — a future phase
  may lift it; "faces" stays named in the deferred list until someone does.
