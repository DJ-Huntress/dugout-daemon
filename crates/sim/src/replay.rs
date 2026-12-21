//! Canonical decision-stream encoding: the byte wall under spec 001 §3
//! (determinism) and ADR-0005 (replays are tapes, not state snapshots).
//! This module is the first brick of "identical bytes out", and its encoder
//! is the embryonic form of the Game Record encoding — Records will extend
//! this layout under a magic bump, never silently.
//!
//! Contract:
//! - **Canonical**: every integer little-endian; `f64` draws ride as IEEE-754
//!   bit patterns, never as formatted floats. A stream is seeded with
//!   `derive_seed(fixture.seed, stream_id)` ([`crate::rng::derive_seed`],
//!   the seed spine of ADR-0005) and draws `u64`s first, then `f64`s.
//! - **Versioned**: [`FORMAT_MAGIC`] *is* the format version. Any
//!   incompatible layout change bumps the magic.
//! - **Pure**: no I/O, no wall-clock, no ambient randomness; the same
//!   [`ReplayFixture`] always yields the same bytes.
//! - **Order-sensitive**: stream order is part of replay identity, mirroring
//!   ADR-0005's construction-order clause.
//!
//! The byte-for-byte regression corpus lives in `tests/golden/` (see
//! `tests/replay_golden.rs`); `tests/replay_contract.rs` re-derives expected
//! bytes independently as the oracle.
//!
//! Provenance: ported review-first (not blind-copied) from the project's
//! second-attempt archive via the M1 reuse queue (HISTORY 2026-12-19).
//! Layout and [`FORMAT_MAGIC`] are byte-identical to the reviewed ancestor
//! by obligation, not accident — which makes the port itself verifiable:
//! the ancestor's golden corpus replays bit-for-bit through this encoder,
//! and the count of bytes re-blessed here is zero.
//!
//! # Examples
//!
//! ```
//! use sim::replay::{replay, ReplayFixture, StreamSpec};
//!
//! let fixture = ReplayFixture {
//!     seed: 7,
//!     streams: vec![StreamSpec { stream_id: 1, u64_draws: 4, f64_draws: 2 }],
//! };
//! assert_eq!(replay(&fixture), replay(&fixture));
//! ```

use crate::rng::{self, Rng};

/// Format identity: `BSIMRPY` + version digit. Bump on any incompatible
/// layout change — readers dispatch on this, and goldens are keyed to it.
pub const FORMAT_MAGIC: &[u8; 8] = b"BSIMRPY1";

/// One replayable stream: seeded with `derive_seed(fixture.seed, stream_id)`,
/// then `u64_draws` `u64` draws followed by `f64_draws` `f64` draws.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamSpec {
    pub stream_id: u64,
    pub u64_draws: u32,
    pub f64_draws: u32,
}

/// A complete, deterministic replay job: one seed, one ordered stream list.
/// Game Records will store jobs like this (seeds, never states) plus the
/// data each stream feeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReplayFixture {
    pub seed: u64,
    pub streams: Vec<StreamSpec>,
}

/// Produce the canonical bytes for a fixture.
///
/// Layout (all integers little-endian):
///
/// | offset | bytes | field                                  |
/// |--------|-------|----------------------------------------|
/// | 0      | 8     | [`FORMAT_MAGIC`]                       |
/// | 8      | 8     | fixture seed (`u64`)                   |
/// | 16     | 4     | stream count (`u32`)                   |
/// | 20+    | 20    | per stream: id `u64`, counts `u32×2`   |
/// |        | 8×n   | then the stream's draws                |
///
/// The size arithmetic below is saturation-only: the computed capacity is
/// a hint and correctness never depends on it, so an absurd fixture must
/// not turn into a debug-only overflow panic inside a function this module
/// promises is pure. A fixture large enough to saturate could never encode
/// (it outlives memory long before the hint matters).
#[must_use]
pub fn replay(fixture: &ReplayFixture) -> Vec<u8> {
    let payload_bytes: usize = fixture.streams.iter().fold(0usize, |acc, s| {
        // `as usize` from u32: on every target we build for, usize ≥ u32,
        // so these casts lose nothing (no truncation lint applies).
        let draws = (s.u64_draws as usize).saturating_add(s.f64_draws as usize);
        acc.saturating_add(20usize.saturating_add(8usize.saturating_mul(draws)))
    });
    let mut out = Vec::with_capacity(20usize.saturating_add(payload_bytes));
    out.extend_from_slice(FORMAT_MAGIC);
    out.extend_from_slice(&fixture.seed.to_le_bytes());
    // Wire field is u32. Truncation would need >4.29e9 StreamSpecs (~100 GiB
    // of fixture before encoding) — unreachable, so the cast cannot silently
    // lie in any state that can actually exist.
    #[allow(clippy::cast_possible_truncation)] // See note: the truncated
    // value is unreachable; a fixture that would truncate cannot be built.
    out.extend_from_slice(&(fixture.streams.len() as u32).to_le_bytes());
    for spec in &fixture.streams {
        out.extend_from_slice(&spec.stream_id.to_le_bytes());
        out.extend_from_slice(&spec.u64_draws.to_le_bytes());
        out.extend_from_slice(&spec.f64_draws.to_le_bytes());
        let mut rng = Rng::new(rng::derive_seed(fixture.seed, spec.stream_id));
        for _ in 0..spec.u64_draws {
            out.extend_from_slice(&rng.next_u64().to_le_bytes());
        }
        for _ in 0..spec.f64_draws {
            // f64s ride as IEEE-754 bit patterns, never as platform floats.
            out.extend_from_slice(&rng.next_f64().to_bits().to_le_bytes());
        }
    }
    out
}
