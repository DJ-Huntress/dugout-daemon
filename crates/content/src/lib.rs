//! Content as data (ADR-0006): rosters, generator, rules profiles,
//! calibration presets. Library-first (ADR-0017): nothing gameplay-visible
//! is hardcoded past this crate's loaders.
// TESTING-CI §5: pedantic deny on sim/content/harness; allow needs justification.
#![deny(clippy::pedantic)]
// Float gate levels (clippy.toml lists); sim-tree scope (ADR-0002/T-005).
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

pub mod attr;
pub mod curves;
pub mod generator;
pub mod library;
pub mod tuning;
