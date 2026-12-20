// Batch calibration + golden/replay tooling lands with M1
// (Tuning Hash builder, manifest verifier, bless flow).
// TESTING-CI §5: pedantic deny on sim/content/harness; allow needs justification.
#![deny(clippy::pedantic)]
// Float gate levels (clippy.toml lists); sim-tree scope (ADR-0002/T-005).
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

fn main() {}
