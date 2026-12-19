# Strict cross-platform determinism with f64 + libm (not fixed-point, not "no promises")

Replay-by-tape, deterministic tests, seed-based tuning, and any future
client/server split all require the sim to re-simulate identically — and we
want that across Windows/macOS/Linux. We decided on strict cross-platform
determinism using plain f64 operators (Rust does not emit FMA contractions by
default, and we will never enable them) with *all* transcendentals via the
`libm` crate, a vendored PRNG, explicit iteration order, and half-inning
checkpoint hashes to detect drift.

## Considered Options
- No determinism guarantee (event-log replays only) — rejected: kills
  replay-by-seed, resume-by-replay, and bisectable tuning regressions.
- Fixed-point/integer math — rejected: full determinism is achievable far
  cheaper; fixed-point costs precision, performance, and feel for a
  requirement (client-side re-simulation) we don't have.

## Consequences
- Sim code must never call `std` float methods that lower to platform
  implementations (`sin`, `cos`, `powf`, `exp`, `ln`, `atan2`, float
  `rem_euclid`, …) — CI enforces this; math goes through the `libm` module.
- Any sim-side dependency is subject to this audit; `HashMap` iteration order
  is banned in decision paths.
