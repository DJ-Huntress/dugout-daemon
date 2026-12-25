//! The game state machine (T-007, spec 001 §6): innings, counts, outs,
//! bases, lineups, substitution legality — plus the per-half-inning
//! [`StateCheckpoint`](checkpoint::StateCheckpoint) that closes T-004's
//! P2 deferral (HISTORY 2026-12-21: a checkpoint hashes *game state*,
//! which starts existing here).
//!
//! # The seam (maintainer ruling 2026-12-23)
//!
//! The machine consumes **atomic, explicit events** ([`GameEvent`]): each
//! one is a single physical fact — a pitch result, a runner advancing, a
//! player put out, a substitution. It never computes *why* a play happened
//! or *who* should advance:
//!
//! * T-008 (pitch pipeline) becomes the **producer** of pitch events.
//! * T-009 (base-running/fielding) becomes the **resolver** that emits
//!   advance/out sequences a double play or a throw home requires — in
//!   lead-runner-first order, since event order is tape order (ADR-0005).
//!
//! Because every fact rides the tape explicitly, a half-inning replays as
//! the same event list, and the checkpoint digests assert the state path,
//! not just the scoreline.
//!
//! # Deliberate implicit rules
//!
//! Count flow is the machine's own (spec §6 "full count/pitch flow"): a
//! fourth ball **is** a walk and a third strike **is** an out — the
//! producer never sends compound results. A walk/HBP forces the chain
//! that starts at first base (OBR 5.06(b)(3)(B)): the first-base runner
//! always vacates, further runners only while the chain holds; the
//! full-house chain sends the run home. Everything else stays explicit.
//!
//! # Deferred (named doors, not silent walls)
//!
//! * Force-play run nullification: shipped as **resolver** sequencing
//!   (T-009, [`crate::play`]) — the machine stays nullification-agnostic
//!   and simply never receives a dead run's advance.
//! * DH forfeiture / re-entry / DH-to-field topologies: substitutions
//!   here are slot-inheritance only (see [`setup`]); the richer DH rule
//!   book is the rules arc.
//! * Pickoff *attempts* (the pitcher's act), balks, catcher's
//!   interference: spec §6 deferred list (the caught-stealing *credit*
//!   shipped T-009 via [`OutCause::CaughtStealing`]).
//! * `auto_runner` and `tie_after_innings` consumption: declared knobs
//!   owned by T-157 (S-A; T-010 grill ruling 2026-12-24) — extra
//!   innings run until a winner per spec §6, and T-010 ships exactly
//!   that completion end to end; formats that can end otherwise land
//!   with the tie-semantics task, not the game walls.
//! * Timing legality (a sub at any moment is accepted; when the Manager
//!   *may* act is T-017's command validation).

pub mod checkpoint;
pub mod events;
pub mod setup;
pub mod state;

pub use checkpoint::{CHECKPOINT_MAGIC, StateCheckpoint};
pub use events::{AdvanceCause, Base, GameEvent, OutCause};
pub use setup::{GameSetup, PlayerRef, SetupProblem, TeamSetup};
pub use state::{ApplyError, Field, FinalResult, GameState, Half, Status, TeamIndex, TeamState};
