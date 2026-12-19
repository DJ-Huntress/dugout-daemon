# Replay Harness Skeleton — design (2026-12-14)

Status: APPROVED by maintainer in-session, 2026-12-14 (approach and design as stated).

## Intent and why

The wedge's acceptance criteria demand that two sim runs from identical inputs produce
byte-identical records, and that golden replays gate regressions (wedge design doc,
2026-12-12). B.9 (queue §37) makes this the determinism spine; the RNG module was its
first brick. This is the second: the **harness skeleton** that fixes what "replay"
mechanically means before any event-resolution module exists to be replayed.

## Goals

- A canonical, versioned decision-stream byte encoding (`crates/sim/src/replay.rs`),
  deliberately the embryonic Game Record encoding — Records will extend it under a
  magic bump, never silently.
- A golden corpus under `crates/sim/tests/golden/` compared byte-for-byte by
  `cargo test` (so existing CI gates it with zero new wiring).
- An explicit, loud bless flow: goldens regenerate only via
  `SIM_BLESS_GOLDEN=1 ... -- --nocapture`, printing per-fixture old/new content ids.
- An independent oracle: contract tests re-derive expected bytes from `rng` directly
  plus a hand-built layout, so the encoder is validated, not just frozen.

## Non-goals

- No event loop or toy game semantics — no product decision source exists yet; a stub
  invented now would collide with the first event-resolution module.
- No Game Record schema (events, Decision answers, flight samples): needs event
  semantics; it will version-bump this encoding when it lands.
- No `proptest`, no `cargo-mutants`: third-party deps join at dependency time under
  the vet pre-research rule, not here.
- No persistence, no SQLite (ADR-0002): the harness is in-memory bytes.

## Constraints

- Zero dependencies (workspace is dependency-free until vet-gated imports land).
- Replay drives the sim's public API only (wedge design doc constraint); goldens are
  keyed by the format magic.
- CI compares, never blesses; bless is human, reviewable as a golden diff.
- Workspace gates apply unchanged: clippy `-D warnings`, banned unwrap/expect/
  print_stdout (bless reports to stderr), `check.sh` green before push.

## Approaches

1. **Encoder in `src/replay.rs` + test-only driver/goldens** (chosen): the canonical
   encoding is the artifact this change establishes and future product surface; the
   fixture/bless plumbing stays test-only. Trades a small new public surface for
   putting the encoding where Game Records will grow from it.
2. *Harness wholly under `tests/`* (rejected): smaller surface, but hides the one
   durable artifact and defers the encoding decision again.
3. *Define Game Record encoding now* (rejected): pre-emits the schema decisions that
   belong to the first event-resolution module.

## Decisions (agent calls, marked per project convention)

- Format v1 (`BSIMRPY1` magic): fixed header (magic, seed `u64`, stream count `u32`),
  per-stream header (id, u64 count, f64 count), then draws. All integers little-endian;
  `f64` draws as IEEE-754 bit patterns. Stream seed = `derive_seed(fixture.seed,
  stream_id)` — §53's spine; flat stream-id space (nesting is expressible by derived
  ids, e.g. per-inning consumers).
- Corpus: `zero_seed_u64`, `max_seed_mixed`, `inning_tree` (six per-inning-style
  streams), `empty_streams` (header-only edge).
- Mismatch/bless messages carry FNV-1a-64 content ids (test-only helper) so drift is
  legible in logs; the bytes remain the only contract.
- Guard tests: seed, stream id, and stream order are each asserted load-bearing
  (mirrors ADR-0005's construction-order clause and ADR-0008's "guards must bite"
  negative-test doctrine).

## Verified by

Contract suite (6) against an independent re-derivation; golden suite (4) compared
twice and stable across re-bless; full `check.sh` green (fmt, clippy `-D`, tests, vet)
with `Cargo.lock` untouched; red watched first for every encoding assertion (stub
phase). Cross-machine byte-identity remains globally unverified (tracked watch).

## Builder check

Self-pass (no subagent tool; project norm). Open questions for a future builder:
goldens are per-fixture files (add one + one corpus arm to grow); bless visibility is
`--nocapture` by design; nothing here reads files outside `tests/golden/`.
