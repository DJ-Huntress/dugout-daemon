//! The atomic event vocabulary — the tape alphabet of the rules layer.
//!
//! Each event is one physical fact, never a play summary: a double play
//! is two `BatterPutOut`-style facts in resolver-chosen order (T-009), a
//! sac fly is a `RunnerAdvance` into home followed by `BatterPutOut`.
//! Order is part of identity (ADR-0005 construction-order clause), so a
//! tape of these events replays byte-identically.
//!
//! Not in this alphabet *yet* (named doors): pickoffs and the WP/PB
//! passed-ball advance (T-009 / spec §6 deferred list), the
//! `(truth, call, call_kind)` triple wrapper every adjudicated outcome
//! will carry (T-140 rides M2-3), and the `IntentionalWalk` command
//! (T-017). The strikeout does not distinguish looking/swinging: that
//! distinction is box-score data (T-027), not state.

/// A base in the physical diamond, plus home as the scoring sink.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Base {
    /// First base.
    First,
    /// Second base.
    Second,
    /// Third base.
    Third,
    /// Home plate: a runner arriving here scores and is removed.
    Home,
}

impl Base {
    /// The three occupiable bases, in order.
    pub const OCCUPIABLE: [Base; 3] = [Self::First, Self::Second, Self::Third];

    /// Index into the occupancy array (0..3); `None` for [`Base::Home`].
    #[must_use]
    pub const fn slot(self) -> Option<usize> {
        match self {
            Self::First => Some(0),
            Self::Second => Some(1),
            Self::Third => Some(2),
            Self::Home => None,
        }
    }

    /// Forward order along the path to home; home is the maximum so any
    /// advance target comparison orders correctly.
    #[must_use]
    pub const fn order(self) -> u8 {
        match self {
            Self::First => 0,
            Self::Second => 1,
            Self::Third => 2,
            Self::Home => 3,
        }
    }

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::First => "first",
            Self::Second => "second",
            Self::Third => "third",
            Self::Home => "home",
        }
    }
}

/// One atomic fact the state machine can apply. Legality (occupancy,
/// roster containment, live status) is enforced on apply; an illegal
/// event is refused **without touching state** (rejection purity — the
/// property tests hold this as an invariant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameEvent {
    /// A ball outside the zone. A fourth ball **is** a walk (count flow
    /// is the machine's own); with the bases loaded the forced advance
    /// is deterministic: everyone moves up, the runner on third scores.
    Ball,
    /// A strike taken or called. A third strike **is** a strikeout.
    CalledStrike,
    /// A swing and a miss. Counts exactly like [`GameEvent::CalledStrike`]
    /// at this layer; the box score will tell them apart later.
    SwingAndMiss,
    /// A foul ball. Two-strike protection lives here: with two strikes
    /// a foul keeps the count as it was.
    Foul,
    /// The pitcher hits the batter: batter to first, forced advance when
    /// loaded, exactly like a walk.
    HitByPitch,
    /// Batter reaches safely on a live-ball play (hit, error, fielder's
    /// choice where the batter beats the throw). Runner advances, if
    /// any, are separate `RunnerAdvance` events emitted *before* this
    /// one by the resolver (T-009). Target must be unoccupied.
    BatterSafe {
        /// Where the batter ends up (never home; a home run is its own
        /// event, a ground-rule multi is still a reach to a base).
        base: Base,
    },
    /// Home run: every runner aboard scores, plus the batter. The only
    /// compound scoring fact in the alphabet, because its advance set is
    /// unambiguous.
    HomeRun,
    /// The batter is put out on a live-ball play (groundout, flyout,
    /// lineout, called/looking strikeout arrives via count flow instead
    /// of this event). The half ends on the third such fact.
    BatterPutOut,
    /// A runner aboard is put out attempting something (steal, picked
    /// off, caught rounding). The at-bat continues; only the out counts.
    RunnerPutOut {
        /// Base the runner occupied when put out.
        runner: Base,
    },
    /// A runner advances one or more bases, explicitly. The resolver
    /// emits lead-runner-first so destinations are empty when they
    /// arrive. `to == Home` scores and removes the runner.
    RunnerAdvance {
        /// Base the runner occupies now.
        from: Base,
        /// Where the runner goes; strictly toward home.
        to: Base,
    },
    /// Slot-inheritance substitution (see the [`super::setup`] module
    /// docs): `out`'s batting slot and/or defensive post pass to `in`,
    /// who must be a fresh game-day player. If `out` is aboard, `in`
    /// takes the base too (pinch runner). Timing is not policed here —
    /// T-017 validates when a manager may act.
    Substitute {
        /// The departing participant.
        out: crate::game::setup::PlayerRef,
        /// The fresh game-day player taking the slot(s).
        r#in: crate::game::setup::PlayerRef,
    },
}
