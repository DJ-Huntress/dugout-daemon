//! The reserved-command registry (ADR-0004 vocabulary; spec 001 §4
//! step 6; T-140 tail item).
//!
//! Manager Commands proper land with T-017 (P5) — this registry exists
//! now so a command name can be *reserved* before its mechanics ship,
//! the same posture a declared Rules Profile knob takes: the name is
//! valid vocabulary, the engine understands it, and it refuses with a
//! named reason instead of pretending. A name in this registry is a
//! promise that the wire vocabulary will not fork later.
//!
//! The registry is exhaustively matched: adding a variant without
//! deciding its implementability is a compile error, so "reserved" can
//! never become "silently accepted".

/// A manager command that is named in the vocabulary but unimplemented
/// in this build. Every variant refuses; the refused reason is the
/// command's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ReservedCommand {
    /// `challenge_play` — ask the league to consult Truth about a
    /// Call (target play, flag budget, timing window; GLOSSARY).
    /// Implemented by the rules arc's review mechanics; until then
    /// the engine rejects with "not in this mode" (spec 001 §4 step 6
    /// — the reject path T-140's day-one clause names a test for).
    ChallengePlay,
}

impl ReservedCommand {
    /// The registry, fixed order — the whole reserved vocabulary as a
    /// queryable artifact (command validation, docs, and seat UIs all
    /// read this table, never a copy).
    pub const RESERVED_V1: [ReservedCommand; 1] = [Self::ChallengePlay];

    /// Stable wire token (the instruction-vocabulary spelling).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ChallengePlay => "challenge_play",
        }
    }

    /// Why this command is refused in this build. Exhaustive match:
    /// a newly reserved command cannot exist without an authored
    /// refusal.
    #[must_use]
    pub const fn refusal(self) -> &'static str {
        match self {
            // The spec's exact phrase for challenge_play: the mode
            // (ADR-0021 umpire regime) is what would own review, and
            // no shipped mode has review mechanics.
            Self::ChallengePlay => "not in this mode",
        }
    }
}

/// Validate a reserved command against the current build: always a
/// refusal today, by construction — this fn is the registry's single
/// door, so the reject-path test below stays honest when T-017 grows
/// real commands beside the reserved ones (real commands will arrive
/// as their own accepted path, never by weakening this door).
///
/// # Errors
///
/// Always `Err`, carrying the reserved command's named refusal — that
/// is the registry's contract until a command graduates to a real
/// implementation (which will grow an accepted path, never relax this
/// door).
pub const fn validate(cmd: ReservedCommand) -> Result<(), &'static str> {
    Err(cmd.refusal())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn challenge_play_rejects_not_in_this_mode() {
        // T-140's named reject-path test, verbatim wording.
        assert_eq!(
            validate(ReservedCommand::ChallengePlay),
            Err("not in this mode")
        );
        assert_eq!(ReservedCommand::ChallengePlay.as_str(), "challenge_play");
    }

    #[test]
    fn registry_refuses_everything_it_reserves() {
        for cmd in ReservedCommand::RESERVED_V1 {
            assert_eq!(
                validate(cmd),
                Err(cmd.refusal()),
                "{} must refuse",
                cmd.as_str()
            );
            assert_ne!(cmd.refusal(), "", "{} must name a reason", cmd.as_str());
        }
    }
}
