# DEPENDENCIES.md — the dependency ledger

Policy: ADR-0020. This file is the ledger: what is decided, what is tiered,
what arrives when. A dependency not listed here does not exist; a dependency
entering the workspace without a row here is a review violation.

## Tier 1 — Determinism quarantine (sim-core; exact pins; manual review every bump)

| Crate | Pin | Role | Notes |
|---|---|---|---|
| (none yet — workspace lands at T-001) | | | Allowlist is CI-enforced: `cargo tree -p sim` ⊆ {sim, content, libm, std} |
| `libm` | `=0.2.6` | transcendentals (ADR-0002) | Pinned to the network-audited version (mozilla/firefox import: safe-to-deploy, Makoto Kato) — zero local audit work. Chosen partly because 0.2.6 predates the `arch` feature (`default = []`); from 0.2.12 up it ships `default = ["arch"]` (SIMD/asm) — a bump MUST set `default-features = false` + re-bless the math bit-wall. Bump ritual: audit via `cargo vet diff 0.2.6 <new>` (~10k lines to 0.2.16) + calibration CI + golden replays + intentional Tuning-Hash bump. Never bump for `powi` — no libm has it and none ever will (MUSL ports C; `powi` is an LLVM intrinsic); door-local helper is the path if the semantics are ever needed (HISTORY 2026-12-21) |
| vendored PRNG | in-repo module | all sim randomness | not a dependency; the point |

The sim crate does not link rusqlite, Bevy, serde_json (beyond tape DTOs at
the crate boundary), networking, or anything touching wall-clock/timezones.
That is structural (crate boundaries), not disciplined restraint.

## Tier 2 — Trusted-major (decided, phase-tagged; semver + lockfile + cargo vet)

| Crate (class) | Version posture | Arrives | Used by |
|---|---|---|---|
| `bevy` | `0.20.1` (exact; MSRV 1.97.1) | T-001 | app/presentation crate ONLY |
| `rusqlite` | bundled feature (ships SQLite) | T-001 | persist crate only |
| `serde` + `serde_json` | semver | T-001 (tape DTOs), more later | persist, netcode (003) |
| `tokio`-class async + WebSocket | vet'd at arrival | spec 003 phase start | netcode + Twitch EventSub (004) |
| `rav1e` + `rust-av/matroska` | vet'd at arrival | clip-export promotion (post-T-097) | exporter module |
| Opus bindings | vet'd at arrival | clip audio (stance v2 lane) | exporter module |
| xlsx/CSV crates (`rust_xlsxwriter`, `calamine` class) | — | spreadsheet phase (deferred) | 006 content I/O |
| offline TTS engine | — | 005f T-107 | announcer |

## Tier 3 — Build-time-only (exempt from runtime license rules)

`nextest`, `cargo-deny`, `cargo-vet`, `criterion`-class, `insta`, `proptest`
(test-only crates in dev-deps ARE code the sim may observe — proptest floats
must never leak into sim source; review rule, not link rule).

## Refused-by-default

- **GPL / AGPL / LGPL runtime linking** — `deny.toml` gate. External-process
  exception template (the ffmpeg stance): auto-detect the user's binary, never
  bundle, never require.
- Any crate whose functionality belongs inside the quarantine (float math,
  RNG, calendar/time-zone logic in sim paths).

## Rituals

- **Registry snapshot refresh (added 2026-12-20):** the agent sandbox's cargo
  home is seeded from the host's cache and treated as a build accelerator,
  never as the security boundary — that stays `cargo vet` + `deny` + lockfile
  + human merge. When a dependency-approval PR lands: the maintainer runs
  `cargo fetch --locked` once on the merged lockfile (one command, batched,
  never per-build), and the agent re-seeds the sandbox home from the snapshot
  (hardlink copy). Vetting stays at the ritual; downloads stay cheap.
- **`--locked` CI from the first commit**; toolchain pinned via
  `rust-toolchain.toml` (root).
- **cargo vet, untrusted-by-default from T-001** (user decision 2026-12-17):
  `supply-chain/` config committed; imported peer audits configured at T-001;
  day-one exemptions list; review = deltas, not trees; quarterly exemption
  review.
- **Upgrade windows**: Tier 2 patch/minor upgrades land only in quiet weeks
  (no parallel gameplay work) so regressions attribute cleanly; Tier 1 bumps
  run the full Tuning-Hash ritual (ADR-0002).
- `cargo deny` advisories gate every CI; `Y` (yank)/unsound advisories block.

## Phase-arrival map (growth = roadmap)

P0/T-001: workspace, toolchain, lock, deny, vet skeleton + bevy/rusqlite/serde.
P1: libm exact-pin + quarantine CI live. P2+: nothing new until a phase needs
it — see Tier 2 "Arrives" column. Parked ideas in docs/IDEAS.md carry their
future deps in their entries; parking costs zero dependencies.
