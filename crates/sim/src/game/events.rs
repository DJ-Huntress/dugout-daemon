//! The atomic event vocabulary — the tape alphabet of the rules layer.
//!
//! Each event is one physical fact, never a play summary: a double play
//! is two `BatterPutOut`-style facts in resolver-chosen order (T-009), a
//! sac fly is a `RunnerAdvance` into home followed by `BatterPutOut`.
//! Order is part of identity (ADR-0005 construction-order clause), so a
//! tape of these events replays byte-identically.
//!
//! Since T-009 every advance and every runner out carries its
//! **attribution [`AdvanceCause`] / [`OutCause`]** on the fact itself:
//! appendix deviation 4 makes hit/error/FC/sac/WP-vs-PB *typed* outputs,
//! never later derivations from raw advances, and the attribution is
//! scorer judgment — judgment-affecting, so it rides the event, not the
//! event sequence. Legality never consults the cause (a runner advance
//! is legal whatever its cause); the machine applies, the tape
//! remembers.
//!
//! Not in this alphabet *yet* (named doors): the pickoff *attempt* as an
//! act of the pitcher (spec §6 deferred list; the caught-stealing
//! *credit* for a picked-off-then-advancing runner, 9.07, is subsumed by
//! [`OutCause::CaughtStealing`]), the `IntentionalWalk` command (T-017).
//! The `(truth, call, call_kind)` triple wrapper rides the tape at the
//! producer seam (T-140, [`crate::pitch::Adjudicated`]). The strikeout
//! does not distinguish looking/swinging: that distinction is box-score
//! data (T-027) carried by the verdict truth, not state.

/// Why a runner advanced — the scorer's attribution, part of the fact
/// (appendix deviation 4; T-009). The machine never reads it; the tape
/// and every future box score do. Walk/HBP force-chain advances are the
/// machine's own compound event and never appear here: their cause is
/// the count fact, unambiguous on the tape.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AdvanceCause {
    /// Advanced with the batter reaching safely on a batted ball (the
    /// mechanical-by-shape ride of a hit; 9.05 hit typing rides the
    /// `PLAY_TYPE` verdict beside it).
    OnHit,
    /// Advanced while the defense made, or attempted, a play elsewhere
    /// — the fielder's-choice advance (9.12), including advances whose
    /// accompanying WP/PB credit died with a preceding out (9.13: when
    /// an out precedes all advances, no WP/PB is credited).
    OnThrow,
    /// Advanced on a misplay (9.05 error typing rides the verdict).
    OnError,
    /// Tag-up advance after a catch — a sac-fly score, or an advance on
    /// a caught foul tip (2.00 "Foul Tip": live ball, runners at
    /// jeopardy).
    OnCatch,
    /// A stolen-base attempt that stood (9.07: unaided by hit, out,
    /// error, WP, PB — those causes are their own variants).
    Steal,
    /// Advanced on a pitch the pitcher did not command (9.13 "wild").
    WildPitch,
    /// Advanced on a pitch the catcher failed to hold (9.13 "passed").
    PassedBall,
}

impl AdvanceCause {
    /// Every cause, in declaration order (domain iteration, the
    /// house `ALL` pattern — cf. [`PitchType::ALL`]).
    pub const ALL: [Self; 7] = [
        Self::OnHit,
        Self::OnThrow,
        Self::OnError,
        Self::OnCatch,
        Self::Steal,
        Self::WildPitch,
        Self::PassedBall,
    ];

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::OnHit => "on_hit",
            Self::OnThrow => "on_throw",
            Self::OnError => "on_error",
            Self::OnCatch => "on_catch",
            Self::Steal => "steal",
            Self::WildPitch => "wild_pitch",
            Self::PassedBall => "passed_ball",
        }
    }
}

/// Why a runner was put out — the scorer's attribution (T-009). The
/// force/tag split is what 5.09(b)(6) force-removal reasoning and the
/// run-nullification ledger (5.08(a) Exceptions) read; the box-score
/// DP bookkeeping door (9.09–9.11) will too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutCause {
    /// Retired on a force play (force at the bag; DP legs begin here).
    Force,
    /// Retired on a tag play: throw home, go-around DP leg, any non-
    /// force retirement of a runner between bases.
    Tag,
    /// Retired attempting to advance on a live pitch, including after
    /// being returned by a pick throw (9.07: CS includes picked-off-
    /// then-advancing). Also the caught-attempt credit on a live-ball
    /// foul tip or a wild pitch's chaos.
    CaughtStealing,
}

impl OutCause {
    /// Every cause, in declaration order (domain iteration, the house
    /// `ALL` pattern).
    pub const ALL: [Self; 3] = [Self::Force, Self::Tag, Self::CaughtStealing];

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Force => "force",
            Self::Tag => "tag",
            Self::CaughtStealing => "caught_stealing",
        }
    }
}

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
    /// Every base including home (domain iteration, the house `ALL`
    /// pattern; occupation iterates [`Base::OCCUPIABLE`]).
    pub const ALL: [Self; 4] = [Self::First, Self::Second, Self::Third, Self::Home];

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
    /// is the machine's own): batter to first and the forced chain from
    /// first vacates — a full house scores the run (OBR 5.06(b)(3)(B)).
    Ball,
    /// A strike taken or called. A third strike **is** a strikeout.
    CalledStrike,
    /// A swing and a miss. Counts exactly like [`GameEvent::CalledStrike`]
    /// at this layer; the box score will tell them apart later.
    SwingAndMiss,
    /// A foul ball. Two-strike protection lives here: with two strikes
    /// a foul keeps the count as it was.
    Foul,
    /// The pitcher hits the batter: batter to first with the same
    /// forced-chain semantics as a walk.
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
    /// off, caught rounding, force leg, throw home). The at-bat
    /// continues; only the out counts.
    RunnerPutOut {
        /// Base the runner occupied when put out.
        runner: Base,
        /// Scorer attribution of the out (see [`OutCause`]).
        cause: OutCause,
    },
    /// A runner advances one or more bases, explicitly. The resolver
    /// emits lead-runner-first so destinations are empty when they
    /// arrive. `to == Home` scores and removes the runner.
    RunnerAdvance {
        /// Base the runner occupies now.
        from: Base,
        /// Where the runner goes; strictly toward home.
        to: Base,
        /// Scorer attribution of the advance (see [`AdvanceCause`];
        /// legality never consults it).
        cause: AdvanceCause,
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
