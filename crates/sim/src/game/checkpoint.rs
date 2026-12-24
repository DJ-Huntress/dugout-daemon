//! Half-inning checkpoints: the drift tripwire promised by spec 001 §3
//! and deferred at M1 because "a checkpoint hashes *game state*, which
//! does not exist until the P2 rule engine" (HISTORY 2026-12-21). The
//! state exists now; this is the hash.
//!
//! Layout discipline is the replay encoder's (see [`crate::replay`]):
//! canonical little-endian integers, a format magic that *is* the
//! version, fixed-order traversal, no floats anywhere (the rules layer
//! has none to leak). Any incompatible preimage change bumps
//! [`CHECKPOINT_MAGIC`]; harness and replays assert digests, so a silent
//! state-semantics drift turns CI red at the first mismatched boundary.
//!
//! Semantics: the digest covers the state **as the next half begins** —
//! bases empty, count clean, score and order carried over. That is the
//! boundary witness; the final out's mid-frame is not hashed (it is
//! already implied by the event tape). A walk-off ends the game between
//! boundaries, so the last checkpoint of a walk-off game is the last
//! fully-played half — the final state rides the tape's tail.

use super::state::{GameState, Half, Status, TeamIndex};
use crate::hash::sha256;

/// Format identity for checkpoint preimages: `BSIMCHK` + version digit.
/// Bump on any incompatible layout change, exactly like
/// [`crate::replay::FORMAT_MAGIC`].
pub const CHECKPOINT_MAGIC: &[u8; 8] = b"BSIMCHK1";

/// One boundary witness: which half ended, and the SHA-256 of the game
/// state as the next half began.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StateCheckpoint {
    /// Inning the ended half belonged to.
    pub inning: u32,
    /// Which half of that inning completed.
    pub half_ended: Half,
    /// SHA-256 of the canonical preimage ([`CHECKPOINT_MAGIC`] + state).
    pub digest: [u8; 32],
}

impl StateCheckpoint {
    /// Digest a live state at a boundary. `pub(crate)`: boundaries are
    /// the state machine's own moments, never a caller-supplied claim.
    pub(crate) fn from_state(state: &GameState, inning: u32, half_ended: Half) -> Self {
        Self {
            inning,
            half_ended,
            digest: sha256(&preimage(state, inning, half_ended)),
        }
    }

    /// 64 lowercase hex — the repo-wide digest rendering (manifests,
    /// Tuning Hash witnesses, and 64-hex git objects all agree).
    #[must_use]
    pub fn digest_hex(&self) -> String {
        let mut out = String::with_capacity(64);
        for byte in self.digest {
            use std::fmt::Write as _;
            let _ = write!(out, "{byte:02x}");
        }
        out
    }
}

/// Digest a live state mid-game (not a boundary): the same preimage
/// family, keyed to the *current* inning/half frame. Used for drift
/// assertions and rejection-purity checks.
pub(crate) fn state_digest(state: &GameState) -> [u8; 32] {
    sha256(&preimage(state, state.inning, state.half))
}

/// Canonical preimage bytes. Traversal order is fixed and total over
/// everything that can differ between two games: score, counts, order
/// pointers, bases, defense, batting, the three per-team player pools
/// in preserved order, plus the two implemented rules the machine
/// consumes (two games with different rules must not collide just
/// because their states match).
fn preimage(state: &GameState, inning: u32, half_ended: Half) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::with_capacity(256);
    out.extend_from_slice(CHECKPOINT_MAGIC);
    out.extend_from_slice(&inning.to_le_bytes());
    out.push(match half_ended {
        Half::Top => 0,
        Half::Bottom => 1,
    });
    out.push(match state.status {
        Status::Live => 0,
        Status::Final {
            result: super::state::FinalResult::Away,
        } => 1,
        Status::Final {
            result: super::state::FinalResult::Home,
        } => 2,
        Status::Final {
            result: super::state::FinalResult::Tie,
        } => 3,
    });
    out.extend_from_slice(&state.regulation_innings.to_le_bytes());
    out.push(u8::from(state.designated_hitter));
    for side in TeamIndex::ALL {
        let t = state.team(side);
        out.extend_from_slice(&u32::from(t.runs).to_le_bytes());
        out.extend_from_slice(&[t.outs, t.balls, t.strikes, t.batter_ptr]);
        for p in t.batting {
            out.extend_from_slice(&p.0.to_le_bytes());
        }
        for p in t.defense {
            out.extend_from_slice(&p.0.to_le_bytes());
        }
        for base in t.bases {
            if let Some(p) = base {
                out.push(1);
                out.extend_from_slice(&p.0.to_le_bytes());
            } else {
                out.push(0);
                out.extend_from_slice(&0u16.to_le_bytes());
            }
        }
        push_pool(&mut out, &t.game_day);
        push_pool(&mut out, &t.participants);
        push_pool(&mut out, &t.retired);
    }
    out
}

/// One player pool: count then refs, insertion order preserved (the
/// pools are `Vec`s precisely so the digest never sees hash ordering).
fn push_pool(out: &mut Vec<u8>, pool: &[super::setup::PlayerRef]) {
    let len = pool.len().min(usize::from(u16::MAX));
    #[allow(clippy::cast_possible_truncation)] // clamped above; and any
    // roster past 65 535 players fails setup long before a checkpoint.
    out.extend_from_slice(&(len as u16).to_le_bytes());
    for p in &pool[..len] {
        out.extend_from_slice(&p.0.to_le_bytes());
    }
}
