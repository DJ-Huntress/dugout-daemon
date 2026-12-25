//! One-call full games (T-010; spec 001 P2: "full headless game
//! end-to-end, both teams AI-default").
//!
//! The zero-decision posture is RULED, not implied (grill ruling
//! 2026-12-24): no seat, no command, no Manager AI — the starter
//! pitches the complete game and every in-game decision is the
//! placeholder pipeline's own draw. Manager decisions arrive with
//! T-018 (P5); this module must not pre-empt them with a "default
//! strategy" of its own, so it has none.
//!
//! The loop is [`crate::pitch::drive`] — the walk-off law lives at that
//! apply seam, and extras run until a winner because that is spec §6's
//! MVP rule (tie-enabled formats ride T-157, ruling 2026-12-24). This
//! module adds only the game-scale payload the loop cannot own: the
//! final score, the checkpoint chain, and the decision trail — the
//! exact material [`crate::headless::GameResult`] hands the golden
//! game walls (`sim/tests/game_golden.rs`) and the batch harness
//! (T-014) it feeds next.

use crate::game::{GameSetup, GameState, SetupProblem, StateCheckpoint, Status, TeamIndex};
use crate::pitch::{
    self, DriveStopped, ModeRefused, Pipeline, PitchTables, PitchTrail, UmpireMode,
};
use crate::play::PlayTables;
use crate::rng::{self, Rng};

/// Stream id of a headless game's draw spine. The seed law is
/// ADR-0005's: a seeded consumer derives its stream, it never claims a
/// raw seed — so a game runs on `derive_seed(seed, GAME_STREAM)` and
/// fixture seeds stay reusable across consumers. The id is a numeric
/// echo of T-010 (deliberately not an ASCII mnemonic, and distinct
/// from other consumers' ids like the pipeline tests' 0x0049).
pub const GAME_STREAM: u64 = 0x0110;

/// Everything a finished headless game says about itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameResult {
    /// Final status. Extras-until-winner means the result is always a
    /// leader; [`crate::game::FinalResult::Tie`] stays unreachable
    /// until a tie-enabled profile ships (T-157).
    pub status: Status,
    /// Runs scored by the away team.
    pub away_runs: u16,
    /// Runs scored by the home team.
    pub home_runs: u16,
    /// Inning the game ended in: `≤ regulation` is a regulation finish,
    /// `> regulation` proves extras were played (the T-010 extras
    /// witness the walls pin a seed for).
    pub inning: u32,
    /// Pitches resolved (a walk-off pitch counts once; see
    /// [`crate::pitch::DriveReport`]).
    pub pitches: u32,
    /// Half-inning boundary digests in order (BSIMCHK1 semantics). A
    /// walk-off ends between boundaries, so a walk-off game's last
    /// checkpoint is the last fully-played half — the final state
    /// rides the trail's tail (checkpoint module doc).
    pub checkpoints: Vec<StateCheckpoint>,
    /// Per-pitch decision trail in play order — the wall payload
    /// (Tape is truth; see [`crate::pitch::PitchTrail`]).
    pub trail: Vec<PitchTrail>,
}

/// Why a headless game could not be played.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HeadlessError {
    /// The matchup failed setup validation; every problem is reported.
    Setup {
        /// The legality problems, as the machine found them.
        problems: Vec<SetupProblem>,
    },
    /// The driver stopped short of a final: a producer bug (machine
    /// refusal) or the runaway guard. Both are bug reports, never
    /// retry-worthy (drive's contract, inherited).
    Drive(DriveStopped),
    /// The pipeline refused its umpire mode. Unreachable through this
    /// door — [`play_game`] passes [`UmpireMode::Canonical`] as a
    /// literal and canonical never refuses (ADR-0021) — but refusal
    /// stays a VALUE on this API, never a panic: the door posture must
    /// stay honest if the mode literal ever moves.
    Mode(ModeRefused),
}

impl core::fmt::Display for HeadlessError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Setup { problems } => {
                write!(f, "matchup rejected at setup ({} problems)", problems.len())
            }
            Self::Drive(stopped) => write!(f, "driver stopped: {stopped}"),
            Self::Mode(refused) => write!(f, "umpire mode refused: {refused}"),
        }
    }
}

impl std::error::Error for HeadlessError {}

/// Play a complete game: canonical placeholder pipeline, zero in-game
/// decisions, extras until a winner (spec §6). `max_pitches` bounds the
/// runaway guard exactly as [`crate::pitch::drive`] does — the wall
/// tests pass a real-shape cap; a finished game is never a refusal.
///
/// # Errors
///
/// [`HeadlessError::Setup`] if the matchup is illegal;
/// [`HeadlessError::Mode`] if the pipeline refuses its umpire mode
/// (unreachable through this literal-canonical door — see the variant);
/// [`HeadlessError::Drive`] if the driver stops short of a final
/// (producer bug or runaway guard — both mean the sim is broken, not
/// that the game is unfinished).
pub fn play_game(
    setup: &GameSetup,
    seed: u64,
    max_pitches: u32,
) -> Result<GameResult, HeadlessError> {
    let mut state = GameState::new(setup).map_err(|problems| HeadlessError::Setup { problems })?;
    // Canonical is a literal: Pipeline::new refuses only off-canonical
    // modes (ADR-0021's declared-knob door). The refusal rides out as
    // a value, never a panic — the door stays honest if the literal
    // ever moves.
    let pipeline = Pipeline::new(
        PitchTables::placeholder(),
        PlayTables::placeholder(),
        UmpireMode::Canonical,
    )
    .map_err(HeadlessError::Mode)?;
    let mut rng = Rng::new(rng::derive_seed(seed, GAME_STREAM));
    let report =
        pitch::drive(&mut state, &pipeline, &mut rng, max_pitches).map_err(HeadlessError::Drive)?;
    Ok(GameResult {
        status: state.status(),
        away_runs: state.team(TeamIndex::Away).runs,
        home_runs: state.team(TeamIndex::Home).runs,
        inning: state.inning(),
        pitches: report.pitches,
        checkpoints: state.checkpoints().to_vec(),
        trail: report.trail,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn team(base: u16) -> crate::game::TeamSetup {
        let p = |i: u16| crate::game::PlayerRef(base + i);
        crate::game::TeamSetup {
            game_day: (0..12).map(p).collect(),
            batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
            defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
        }
    }

    fn setup(regulation: u8) -> GameSetup {
        GameSetup {
            regulation_innings: regulation,
            designated_hitter: false,
            away: team(0),
            home: team(100),
        }
    }

    #[test]
    fn every_seeded_game_finishes_with_a_leader() {
        // Extras-until-winner as a property over seeds: always Final,
        // never Tie, never Live; runs conserved-check lives in
        // game_props, this is the completion witness.
        for seed in 0..24 {
            let g =
                play_game(&setup(1), seed, 100_000).unwrap_or_else(|e| panic!("seed {seed}: {e}"));
            assert!(
                matches!(
                    g.status,
                    Status::Final {
                        result: crate::game::FinalResult::Away | crate::game::FinalResult::Home
                    }
                ),
                "seed {seed}: {:?}",
                g.status
            );
            assert!(g.inning >= 1, "seed {seed}: ended in inning {}", g.inning);
            // Extras-until-winner witness in miniature: regulation is
            // 1, so inning > 1 means the extras arm ran (seed 0 does)
            // and the game still lands a leader (asserted above) — a
            // tie never ends a game while T-157's knobs stay declared.
            assert_ne!(g.away_runs, g.home_runs, "a finished game is never tied");
            assert!(g.pitches > 0);
            // The top of the first always completes before any
            // walk-off can: at least one boundary digest exists.
            assert_ne!(
                g.checkpoints,
                [] as [StateCheckpoint; 0],
                "seed {seed}: a played game carries boundary digests"
            );
        }
    }

    #[test]
    fn same_seed_replays_byte_identical_at_game_scale() {
        // The in-process half of the T-010 double-run wall; the
        // two-process half rides the harness emitter.
        for seed in [7, 1234, u64::MAX] {
            let a = play_game(&setup(3), seed, 200_000).unwrap_or_else(|e| panic!("{e}"));
            let b = play_game(&setup(3), seed, 200_000).unwrap_or_else(|e| panic!("{e}"));
            assert_eq!(a, b, "seed {seed}: game-scale divergence");
        }
    }

    #[test]
    fn illegal_matchup_refuses_at_the_front_door() {
        let mut bad = setup(3);
        bad.away.batting = [crate::game::PlayerRef(0); 9];
        let Err(HeadlessError::Setup { problems }) = play_game(&bad, 1, 100) else {
            panic!("duplicate-name-free but out-of-roster refs must refuse at setup");
        };
        assert_ne!(
            problems,
            [] as [SetupProblem; 0],
            "refusal must name its reasons"
        );
    }
}
