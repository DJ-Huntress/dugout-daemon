# TESTING-CI — Tests & CI doctrine

Status: **ratified doctrine** (settled 2026-12-18, P0-kickoff grill — first
grill of the code era; 2 rounds / 11 decisions via question tool). This file
is the record; ADR-0029 owns the dependency-quarantine *policy*, this file
owns how CI *enforces* tests and determinism.

> **Reconstruction provenance (2026-12-19).** The original file was committed
> in the predecessor repo on 2026-12-18 but was missed by the design-suite
> import and existed nowhere in this repo's history (verified: no commit on
> any ref ever touched it). It is reconstructed here from the dated grill
> record in `docs/HISTORY.md` (entry “Tests & CI doctrine grilled →
> docs/TESTING-CI.md”, 2026-12-18) plus the settled cross-references in
> AGENTS.md, ROADMAP and later HISTORY entries. Every ruling below is
> traceable to that record; where the original wording is definitively lost
> it is marked **[wording lost]**, and §9 keeps only the one anchor the
> surviving references pin (M0 checklist = §9; step 1 = README working
> title). Nothing was invented; gaps are named, not papered over.

**Amendment discipline (settled):** amendments to this file are dated,
reviewed, and recorded in `docs/HISTORY.md` — same bar as ADRs. Never edit a
settled ruling silently.

## §1 Purpose and scope

Defines the test tiers, CI matrix, determinism verification, strictness
floors, flake and fuzz policy, nightly lanes, the M4 release gate, and the
M0 bootstrap checklist (§9). Applies to the whole workspace from the first
commit that adds code.

Preamble amended 2026-12-19 (era shift, HISTORY): agents write code and
docs through `agent/*` branches; the maintainer reviews and merges; the CI
gates defined here are the referee, and agent diffs face the same review bar
as any other contribution. M0 bootstrap runs only on an explicit maintainer
green-light. *(Original preamble wording lost; this paragraph is the
amended-preamble substance as recorded in HISTORY.)*

## §2 CI matrix

- **Five cells on every PR and on merge to `main`:** ubuntu x86_64, ubuntu
  arm64, windows x86_64, macOS arm64, macOS x86_64 (`macos-15-intel`).
  Maintainer ruling: thoroughness over runner cost — public-repo minutes are
  unmetered. Cross-platform **byte identity IS the test** (ADR-0002).
- Windows-arm64 joins only when a product artifact ships there.
- Facts banked (2026-12-18): arm64 GitHub runners GA/free for public repos
  (2025-08); `macos-13` retired 2025-12; Intel macOS runners **sunset
  Aug 2027** → x86_64-macOS determinism becomes a release-time local
  attestation after that date (M4 blocker 9, pre-drafted).
- The 6 h job cap is managed via **nextest partitioning**.

## §3 Determinism verification — byte identity

- **Committed sha256 MANIFEST** per golden: checkpoint digest + event-stream
  digest + boxscore digest. CI verifies; **humans bless**.
- A bless requires a **justification line**; intentional Tuning-Hash bumps
  bless through this door (the patch-notes idea hooks here).
- **In-cell double-run** (same cell, same seed, twice, byte-compare) is a
  **permanent M1 exit criterion** — never retired.
- Determinism quarantine (ADR-0029): sim-tree allowlist `{sim, content,
  libm, std}`, CI-enforced from M1; the `unused_crate_dependencies` deny
  (§5) is the tripwire.

## §4 Test tiers

| Tier | Tooling | Boundary |
|---|---|---|
| T1 unit | `cargo nextest` | fast, hermetic, per-crate |
| T2 property | proptest — **test crates only**; fixed CI seeds; `.proptest-regressions` committed | invariants over generated input |
| T3a golden (**byte wall**) | **manifest verifier, NOT insta** | the §3 digests are the law |
| T3b golden (human-readable) | insta; `INSTA_UPDATE=always` **banned** | readable snapshots reviewed by humans |
| T4 integration | nextest | cross-module seams |

## §5 Strictness floors

- Workspace lints: **deny warnings**.
- clippy **pedantic = deny** on `sim` / `content` / harness; every `allow`
  needs a justification comment.
- `#![forbid(unsafe_code)]` everywhere **except** the persistence crate.
- `unused_crate_dependencies` = deny — the determinism-quarantine tripwire
  (§3).
- rustfmt: default config, no deviations.
- The `fuzz/` subworkspace carries its **own nightly pin** (§7).
- **Float gate** (ADR-0002): clippy `disallowed-methods` is the primary
  enforcement; a grep net in CI catches `#[allow]` abuse. Nightly lane runs
  both.

## §6 Flake policy

- **Zero test retries, workspace-wide.** A flake on a deterministic engine
  is a bug, not noise.
- A quarantined test needs `#[ignore]` + an issue reference + an **expiry
  date**; an expired quarantine turns CI red.
- Any retry override (003-era networking) requires a dated justification.

## §7 Fuzz / robustness policy (tape & pack deserialization)

- **Lane 1 — stable bolero:** corpus replay + bounded random, run as
  ordinary nextest tests on **every matrix cell**; corpora committed in-repo.
- **Lane 2 — nightly cargo-fuzz:** libFuzzer + ASan, scoped to the `fuzz/`
  subworkspace, Linux legs only (cargo-fuzz has no Windows), 2 h/target to
  start.
- A crash reproduces as: crash artifact → committed seed → Lane-1 fixture.
- **Hard parser limits (size / depth / count) from each parser's day one** —
  the caps are compatibility-visible surface once tapes/packs ship.

## §8 Nightly lane & release canaries

- Nightly runs: full calibration table + **1000-game soak** + fuzz (Lane 2)
  + release canary (the canary arms the day 002 S-A lands).
- PRs get a path-filtered **small-N calibration smoke** only.
- Nightly red auto-issues and is **non-blocking for PRs** — but **canary or
  calibration red blocks release**. Triage ≤ 3 working days.

### §8.1 M4 release gate

**Nine blockers + advisories, ratified as drafted 2026-12-18.** Two of the
nine are recoverable from cross-references; the original wording of the
other seven was lost with the file **[wording lost]** — the *ratification*
stands, so the list must be re-derived and re-ratified during the M4
polish (T-166) before release #1, not silently re-invented at deadline.

- **Blocker 8 — public documentation.** Amended 2026-12-19 (era shift): the
  design suite ships public in-repo, so this blocker now means the
  hand-written **release bundle** — real README, SECURITY.md,
  CONTRIBUTING + condensed compatibility laws (T-166).
- **Blocker 9 — Intel-macOS sunset attestation.** After the Aug 2027 runner
  sunset, x86_64-macOS byte identity is proven by release-time local
  attestation (§2).

## §9 M0 bootstrap checklist

The one anchor surviving references fix: **M0 checklist = §9**, and
**step 1 = README stub under the current working title** (2026-12-18
same-day ruling promoted *Dugout Daemon* to M0 working title and updated
this step). The original step wording was lost with the file **[wording
lost]**; the checklist below is derived line-by-line from the ROADMAP M0 row
and the settled rulings it cites — same content, reconstituted text.

1. README stub — working title marked as working, disclaimer block landed.
   ✅ `a7f1544`
2. MIT LICENSE with full holder name (T-001 early half). ✅ `a7f1544`
3. Toolchain pinned (`rust-toolchain.toml`). ✅ `a6fc3c3` — channel
   1.97.1 → **1.100.1** bump ruled 2026-12-19 into M0 (maintainer-landed
   file; Bevy 0.20.1 MSRV 1.97.1 stays the ledger floor). ✅ bump landed
   when the pinned-channel spine build is green.
4. Dependency policy live: `deny.toml` + cargo-vet `supply-chain/` seeds
   (ADR-0020; policy restated by ADR-0029, 2026-12-22). ✅ `a6fc3c3`
5. Cargo workspace skeleton — the empty spine per spec 001 P0; no logic
   outside the quarantine allowlist (§3) once crates exist.
6. `Cargo.lock` committed; CI builds `--locked`.
7. Rust CI workflow implementing §2 matrix + §5 floors — **workflow YAML is
   maintainer-delivered** (platform refuses agent workflow writes; standing
   rule 2026-12-19): agent proposes in PR text, maintainer lands.
8. **M0 exit:** guardrails + Rust CI green on the empty spine.
