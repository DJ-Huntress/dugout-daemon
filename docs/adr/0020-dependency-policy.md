# Dependency policy: four clocks, one quarantine, and growth only by phase

Dependencies stop being an improvisation before the first commit. Four
clocks: **(0)** engine/toolchain were pinned by earlier ADRs (Bevy 0.20.1,
rusqlite, libm math, vendored PRNG, MIT). **(1)** From the P0 workspace's
first commit: committed `Cargo.lock`, CI builds `--locked`, `rust-toolchain.toml`
pins the toolchain — nothing has ever entered unversioned. **(2)** From P1:
the **determinism quarantine** — the sim crate's dependency tree must be a
CI-enforced allowlist (`cargo tree -p sim` ⊆ allowlist: sim, content, `libm`,
std only), and sim-math crates pin **exact** (`=x.y.z`); upgrading one is a
ritual — calibration CI + golden replays + intentional Tuning-Hash bump,
never a semver side-effect. **(3)** Dependencies arrive at their spec's phase
and never before: parked features contribute **zero** dependencies today
(tokio/WebSocket/EventSub at 003/004, rav1e/matroska/Opus at clip-export
promotion, xlsx crates at the spreadsheet phase).

## Considered Options
- One lockdown date later — rejected: locks applied after code exists retroactively
  bless whatever crept in; the gate must pre-exist the first dependency.
- Full manual audits of every tree — rejected: Bevy's ~300-crate graph is unauditable
  solo; policy you can't execute is policy you abandon.
- Copyleft runtime deps behind an "it's just ffmpeg" exception — rejected: the ffmpeg
  stance IS the rule: external process if the user has it, never linked or bundled.

## Consequences
- **`cargo vet` untrusted-by-default from T-001 (user decision — stricter than the
  recommended 'vet at 003')**: new crates/versions need an audit entry or an imported
  peer audit (Mozilla-class audit imports absorb the Bevy blob; day-one exemptions
  list reviewed quarterly). `cargo-deny` runs license + advisory gates from day one.
  The quarantined sim allowlist is manually reviewed at every bump regardless — the
  pi-web-access audit method is affordable precisely because that tree is tiny.
- License posture for the MIT release: runtime = MIT/Apache/BSD/ISC/ZLib-class;
  **GPL/AGPL/LGPL runtime = refused** (deny.toml); build-time-only tools exempt
  (they don't ship).
- The dependency graph's growth curve now mirrors the spec roadmap 1:1 — a spec
  phase's first commit adds its crates under this policy, making every addition a
  dated, reviewable event. Ledger: `docs/DEPENDENCIES.md`.
