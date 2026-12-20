//! Content as data (ADR-0006): rosters, generator, rules profiles,
//! calibration presets. Library-first (ADR-0017): nothing gameplay-visible
//! is hardcoded past this crate's loaders.
// TESTING-CI §5: pedantic deny on sim/content/harness; allow needs justification.
#![deny(clippy::pedantic)]
