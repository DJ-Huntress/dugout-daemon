//! Headless deterministic simulation core (spec 001 §3).
//! Zero Bevy. Zero float math outside the libm module (P1/T-005).
//! Emits the Event Stream; owns all game state (ADR-0001).
// TESTING-CI §5: clippy pedantic is deny on sim/content/harness; an allow
// here needs a justification comment. Additive — no workspace lint conflicts.
#![deny(clippy::pedantic)]
// Float gate (T-005): lists live in repo clippy.toml; levels are per-crate
// so app/persist stay off it (ADR-0002 scope = sim tree).
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
// No crash-to-desktop on shipped code (maintainer ruling 2027-01-01):
// panic!/unreachable! in non-test code fail the build; test modules
// keep panic-as-report (cfg(not(test)) is exactly that line).
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

pub mod adjudication;
pub mod command;
pub mod game;
pub mod hash;
pub mod headless;
pub mod math;
pub mod pitch;
pub mod play;
pub mod replay;
pub mod rng;

/// The sim crate's semver as a constant — an explicit input to the Tuning
/// Hash (spec 001 §3: "sim semver"), exposed from `sim` itself so the
/// version witness is unambiguously *the engine's* version, not whatever
/// crate happens to build the preimage.
pub const SEMVER: &str = env!("CARGO_PKG_VERSION");
