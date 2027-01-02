//! The adjudication triple — T-140 rides M2-3 (ADR-0021; spec 001 §4
//! step 6; GLOSSARY "Adjudication").
//!
//! Every adjudicated pitch outcome resolves to a [`Verdict`] pair wrapped
//! as [`Adjudicated`]: what actually happened (**truth**), what was
//! **called**, and the **call kind** classing the pair. The game advances
//! on the *call*; the truth rides the tape. MVP ships **canonical mode**
//! only (`call := truth`, zero variance — today's behavior), and this
//! module makes that structural: [`Adjudicated::canonical`] is the only
//! constructor, so a truth/call divergence cannot exist in a canonical
//! build at all. Non-canonical modes arrive with the umpire-error model
//! (their error functions, calibration bands, and cross-family calls —
//! truth in one kind, call in another — land together; until then the
//! pipeline refuses to build off canonical, the declared-knob trick).
//!
//! The kind vocabulary is fixed by ADR-0021 / GLOSSARY: `BALL_STRIKE`,
//! `SAFE_OUT`, `CATCH_NO_CATCH`, `FAIR_FOUL`, `HR_BOUNDARY`,
//! `INTERFERENCE`. [`CallKind::Interference`] is declared, never produced
//! — interference/obstruction is a named deferral (spec 001 §6; the
//! rules-arc ONE-family grill owns its roster).
//!
//! # The play-classification family (T-009)
//!
//! `PLAY_TYPE` is the seventh family: the **scorer's** classification of
//! what a completed play *was* (appendix Rule 9: "our sim *is* the
//! scorer"). Umpiring calls are the six ADR-0021 families; classification
//! is a distinct adjudicative surface, so it extends the roster rather
//! than hiding inside one. Deviation 4 makes hit/error/FC/sac the typed
//! outputs the resolver must emit, never facts a box score re-derives
//! from raw advances; and like every family it rides [`Adjudicated`],
//! canonical `call := truth` — on this layer an **identity, not a
//! deferral** (ADR-0032): the sim *is* the scorer, so there is no
//! observational gap a scoring call could miss; a scoring mistake is a
//! sim bug (wrong truth), never a truth/call divergence. The triple's
//! shape is kept because every tape consumer speaks it. The advance-
//! level half of deviation 4 (WP-vs-PB and friends) rides the events
//! themselves as [`crate::game::AdvanceCause`].
//!
//! # The foul family (appendix cross-cutting deviation 2)
//!
//! OBR does not have one "foul" outcome; the rules pass (2026-12-24)
//! enumerated three call kinds the old `GameEvent::Foul` silently fused:
//! the dead foul, the **foul tip** (live ball, runners at jeopardy), and
//! the **two-strike bunt foul**, which is an OUT (5.09(a)(4)). The
//! caught-foul-fly (5.09(a)(1)) is a fourth out-shaped fact in the same
//! family. [`Verdict`] splits them all the way down;
//! [`Verdict::machine_event`] is the only place that collapses them onto
//! the machine alphabet — every distinction survives on the tape.

use crate::game::GameEvent;

/// The adjudication class of a (truth, call) pair (ADR-0021 vocabulary).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CallKind {
    /// The pitch was a ball or a strike (including HBP — the umpire's
    /// pitch call), per OBR 2.00 definitions of ball/strike.
    BallStrike,
    /// The batter is safe or out on a live-ball play.
    SafeOut,
    /// A batted fly/line ball was caught or not caught.
    CatchNoCatch,
    /// Fair or foul on a batted ball — the foul family splits live here.
    FairFoul,
    /// A batted ball did or did not clear the boundary (5.05(a)(6),
    /// 7.05(a)): home run or still in play.
    HrBoundary,
    /// Interference/obstruction adjudication. **Declared, not
    /// produced** at M2-3: the deferral family and its verdict roster
    /// belong to the rules-arc grill (IDEAS, ONE-family).
    Interference,
    /// The scorer's classification of a completed play (T-009; appendix
    /// Rule 9 boundary pass — hit vs error vs FC, sac classification,
    /// the dropped-third-strike live-ball limb). Not an umpire call: the
    /// sim holds scorer truth the way it holds zone truth, and canonical
    /// mode makes the classification its own call.
    PlayType,
}

impl CallKind {
    /// Every family, in declaration order (domain iteration, the
    /// house `ALL` pattern — cf. [`crate::pitch::PitchType::ALL`]).
    pub const ALL: [Self; 7] = [
        Self::BallStrike,
        Self::SafeOut,
        Self::CatchNoCatch,
        Self::FairFoul,
        Self::HrBoundary,
        Self::Interference,
        Self::PlayType,
    ];

    /// Stable wire token — the GLOSSARY spelling.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::BallStrike => "BALL_STRIKE",
            Self::SafeOut => "SAFE_OUT",
            Self::CatchNoCatch => "CATCH_NO_CATCH",
            Self::FairFoul => "FAIR_FOUL",
            Self::HrBoundary => "HR_BOUNDARY",
            Self::Interference => "INTERFERENCE",
            Self::PlayType => "PLAY_TYPE",
        }
    }
}

/// One adjudicated value — a family member of [`CallKind`]. Truths and
/// calls are the same type: in canonical mode they are the same value;
/// the seam exists so the umpire-error model later can make them differ
/// without any format change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    // ---- BALL_STRIKE family ----
    /// A pitch outside the zone, not swung at (2.00 "Ball").
    Ball,
    /// A pitch in the zone, taken (2.00 "Strike" (a)).
    CalledStrike,
    /// A swung-at pitch missed (2.00 "Strike" (b)) — the swinging-K
    /// truth that the appendix demands `call_kind` carry.
    SwingingStrike,
    /// A pitch outside the zone that touched the batter (6.08(b)).
    HitByPitch,
    // ---- FAIR_FOUL family ----
    /// A batted ball that landed/came to rest fair.
    FairBall,
    /// A foul ball no fielder touched cleanly: dead ball, strike,
    /// two-strike protection applies (2.00 "Foul Ball").
    FoulGround,
    /// A foul fly ball legally caught (5.09(a)(1)): an OUT, not a
    /// strike-and-continue.
    FoulFlyCaught,
    /// A batted ball hit sharply to the catcher and caught cleanly: a
    /// live-ball strike; third strike retires the batter, runners are
    /// at jeopardy (2.00 "Foul Tip").
    FoulTipCaught,
    /// A foul tip not caught: still a foul ball for the count; its
    /// live-ball aftermath (dropped-third-strike limb) is T-009 — the
    /// machine's terminal-K simplification stands until the resolver
    /// extends it (round-2 ruling, appendix deviation 1).
    FoulTipUncaught,
    /// A bunted ball fouled: a strike, and with two strikes AN OUT
    /// (5.09(a)(4)) — carried as the third-strike fact the appendix
    /// requires, so the machine's strikeout arm emits it correctly.
    BuntFoul,
    // ---- SAFE_OUT family ----
    /// The batter-runner reached a base safely on the play.
    Safe,
    /// The batter was put out on the play.
    Out,
    // ---- CATCH_NO_CATCH family ----
    /// A fair fly/line ball caught before touching ground (5.09(a)(1)).
    Caught,
    /// A fair fly/line ball not caught.
    NoCatch,
    // ---- HR_BOUNDARY family ----
    /// A batted ball that cleared the fence fair (5.05(a)(6)).
    HomeRun,
    /// A batted ball still in play after the boundary check.
    InPlay,
    // ---- INTERFERENCE family (declared; roster lands with the grill) ----
    /// No interference/obstruction occurred.
    NoInterference,
    /// Interference or obstruction occurred; the sub-roster (batter /
    /// runner / spectator / umpire) is the rules-arc grill's to name.
    Interference,
    // ---- PLAY_TYPE family (T-009: scorer classification, deviation 4) ----
    /// Batter reached on a clean hit — one base (9.05: value = bases the
    /// scorer credits the batter's own hit; the resolver's advance table
    /// and this verdict are one decision).
    HitSingle,
    /// A two-base hit (9.06(a): value from the hit, not the game state).
    HitDouble,
    /// A three-base hit.
    HitTriple,
    /// The play owed its outcome to a misplay (9.12: a play ordinary
    /// effort — the league-average standard, Ord-Eff def — would have
    /// made; batter reaches on ERROR, never a hit).
    Error,
    /// Batter reached while the defense retired, or attempted to
    /// retire, a preceding runner (FC def, 9.12). The attempt is the
    /// play's shape even when the attempt fails — a failed attempt
    /// with no putout anywhere is scored a hit, and the resolver
    /// classifies accordingly.
    FieldersChoice,
    /// The out that plated a run: fly ball out on which a run scored
    /// (9.08; the run is credited, the batter has no hit). Sequenced on
    /// the tape as `RunnerAdvance { cause: OnCatch }` then
    /// [`GameEvent::BatterPutOut`].
    SacFly,
    /// Bunt out advancing a runner (9.08's intent caveat). **Declared,
    /// not produced**: the placeholder contact tree has no bunt act yet
    /// (named door, appendix 9.08 row); the variant exists so the
    /// classification vocabulary never churns when bunts land.
    SacBunt,
    /// Third strike not caught (5.05(a)(2), 9.15). The marker that this
    /// pitch's *machine* facts are a live-ball composition, not the
    /// terminal count arm: the K itself is still truth on the
    /// `BALL_STRIKE` verdict beside it; whether the batter reaches is
    /// the `SAFE_OUT` verdict.
    DroppedThirdStrike,
}

impl Verdict {
    /// Every verdict, in declaration order (domain iteration, the
    /// house `ALL` pattern). The taxonomy law — append-only — keeps
    /// this list's completeness a review-visible diff.
    pub const ALL: [Self; 26] = [
        Self::Ball,
        Self::CalledStrike,
        Self::SwingingStrike,
        Self::HitByPitch,
        Self::FairBall,
        Self::FoulGround,
        Self::FoulFlyCaught,
        Self::FoulTipCaught,
        Self::FoulTipUncaught,
        Self::BuntFoul,
        Self::Safe,
        Self::Out,
        Self::Caught,
        Self::NoCatch,
        Self::HomeRun,
        Self::InPlay,
        Self::NoInterference,
        Self::Interference,
        Self::HitSingle,
        Self::HitDouble,
        Self::HitTriple,
        Self::Error,
        Self::FieldersChoice,
        Self::SacFly,
        Self::SacBunt,
        Self::DroppedThirdStrike,
    ];

    /// The family this verdict belongs to.
    #[must_use]
    pub const fn kind(self) -> CallKind {
        match self {
            Self::Ball | Self::CalledStrike | Self::SwingingStrike | Self::HitByPitch => {
                CallKind::BallStrike
            }
            Self::FairBall
            | Self::FoulGround
            | Self::FoulFlyCaught
            | Self::FoulTipCaught
            | Self::FoulTipUncaught
            | Self::BuntFoul => CallKind::FairFoul,
            Self::Safe | Self::Out => CallKind::SafeOut,
            Self::Caught | Self::NoCatch => CallKind::CatchNoCatch,
            Self::HomeRun | Self::InPlay => CallKind::HrBoundary,
            Self::NoInterference | Self::Interference => CallKind::Interference,
            Self::HitSingle
            | Self::HitDouble
            | Self::HitTriple
            | Self::Error
            | Self::FieldersChoice
            | Self::SacFly
            | Self::SacBunt
            | Self::DroppedThirdStrike => CallKind::PlayType,
        }
    }

    /// The machine-alphabet event this verdict collapses onto, when it
    /// maps 1:1. In-play verdicts (`SAFE_OUT` / `HR_BOUNDARY` /
    /// `CATCH_NO_CATCH`) do not: they need a base target or compound
    /// event sequencing, which the pipeline composes.
    ///
    /// The foul-family collapses are the load-bearing ones (each is a
    /// deliberate machine simplification, witnessed by the tape's
    /// finer truth):
    ///
    /// * [`Verdict::FoulFlyCaught`] → [`GameEvent::BatterPutOut`]: the
    ///   out ends the at-bat, so the strike the batter also earned is
    ///   moot.
    /// * [`Verdict::FoulTipCaught`] → [`GameEvent::SwingAndMiss`]: the
    ///   machine's strike arm *is* the tip's count behavior — strike,
    ///   and at two strikes the terminal-K. The live-ball jeopardy the
    ///   tip leaves (runners may advance/be put out) is the resolver's
    ///   limb (T-009).
    /// * [`Verdict::FoulTipUncaught`] → [`GameEvent::Foul`]: correct
    ///   count fact (strike, two-strike protection); the dropped-K
    ///   aftermath of an *uncought* tip with two strikes waits on the
    ///   resolver (appendix deviation 1 — the machine's third strike
    ///   is terminal until T-009 extends it).
    /// * [`Verdict::BuntFoul`] → [`GameEvent::SwingAndMiss`]: strike
    ///   below two strikes, OUT at two strikes (5.09(a)(4)) — exactly
    ///   the machine's strike arm, and the K rides the box score via
    ///   this verdict's truth (9.15).
    #[must_use]
    pub const fn machine_event(self) -> Option<GameEvent> {
        match self {
            Self::Ball => Some(GameEvent::Ball),
            Self::CalledStrike => Some(GameEvent::CalledStrike),
            Self::SwingingStrike | Self::FoulTipCaught | Self::BuntFoul => {
                Some(GameEvent::SwingAndMiss)
            }
            Self::HitByPitch => Some(GameEvent::HitByPitch),
            Self::FoulGround | Self::FoulTipUncaught => Some(GameEvent::Foul),
            Self::FoulFlyCaught => Some(GameEvent::BatterPutOut),
            // In-play adjudications: sequenced by the producer, never a
            // single 1:1 event.
            Self::FairBall
            | Self::Safe
            | Self::Out
            | Self::Caught
            | Self::NoCatch
            | Self::HomeRun
            | Self::InPlay
            | Self::NoInterference
            | Self::Interference
            | Self::HitSingle
            | Self::HitDouble
            | Self::HitTriple
            | Self::Error
            | Self::FieldersChoice
            | Self::SacFly
            | Self::SacBunt
            | Self::DroppedThirdStrike => None,
        }
    }

    /// Stable wire token.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Ball => "BALL",
            Self::CalledStrike => "CALLED_STRIKE",
            Self::SwingingStrike => "SWINGING_STRIKE",
            Self::HitByPitch => "HIT_BY_PITCH",
            Self::FairBall => "FAIR_BALL",
            Self::FoulGround => "FOUL_GROUND",
            Self::FoulFlyCaught => "FOUL_FLY_CAUGHT",
            Self::FoulTipCaught => "FOUL_TIP_CAUGHT",
            Self::FoulTipUncaught => "FOUL_TIP_UNCAUGHT",
            Self::BuntFoul => "BUNT_FOUL",
            Self::Safe => "SAFE",
            Self::Out => "OUT",
            Self::Caught => "CAUGHT",
            Self::NoCatch => "NO_CATCH",
            Self::HomeRun => "HOME_RUN",
            Self::InPlay => "IN_PLAY",
            Self::NoInterference => "NO_INTERFERENCE",
            Self::Interference => "INTERFERENCE",
            Self::HitSingle => "HIT_SINGLE",
            Self::HitDouble => "HIT_DOUBLE",
            Self::HitTriple => "HIT_TRIPLE",
            Self::Error => "ERROR",
            Self::FieldersChoice => "FIELDERS_CHOICE",
            Self::SacFly => "SAC_FLY",
            Self::SacBunt => "SAC_BUNT",
            Self::DroppedThirdStrike => "DROPPED_THIRD_STRIKE",
        }
    }
}

/// One adjudicated outcome: the (truth, call, `call_kind`) triple
/// (T-140's day-one clause: events carry all three, always). The kind is
/// stored, not derived at the sink — the tape format names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Adjudicated {
    /// The adjudication class.
    pub kind: CallKind,
    /// What actually happened.
    pub truth: Verdict,
    /// What was called — the value the game advances on.
    pub call: Verdict,
}

impl Adjudicated {
    /// Canonical mode's only constructor: `call := truth` (ADR-0021,
    /// zero variance). A divergence is unrepresentable in a canonical
    /// build — the constructor the umpire-error model will sit beside
    /// is deliberately not scaffolded yet.
    #[must_use]
    pub const fn canonical(v: Verdict) -> Self {
        Self {
            kind: v.kind(),
            truth: v,
            call: v,
        }
    }

    /// The machine event the *call* collapses to, when 1:1 (see
    /// [`Verdict::machine_event`]). Producers drive state from the
    /// call, never the truth (ADR-0021).
    #[must_use]
    pub const fn call_event(&self) -> Option<GameEvent> {
        self.call.machine_event()
    }
}

/// The game's umpiring regime — the engine mirror of the Rules Profile's
/// declared `umpire_mode` knob (ADR-0021, ADR-0025: this enum mirrors
/// `content`'s `UmpireMode` by *name*, deliberately; the sim cannot
/// import content types, the dependency arrow).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UmpireMode {
    /// `call := truth` for every kind — implemented, default.
    Canonical,
    /// Human-umpire error model: declared, "not in this build".
    Human,
    /// ABS/robot-umpire error model: declared, "not in this build".
    /// **Not** the same as [`UmpireMode::Canonical`]: canonical has no
    /// call generator at all (`call := truth`, zero variance by
    /// construction), while ABS *generates* the call from a noisy
    /// measurement of the engine's truth — tracking precision and
    /// margin at the zone edge make near-pitch divergence possible
    /// (truth = strike, measured hair off → ball), just with a smaller
    /// error function than `human`. Ball/strike-kind-scoped, with
    /// challenge-window economics riding the rules arc's
    /// `challenge_play`. Error functions and their calibration bands
    /// are a future grill's to author (spec 001 §4 step 6).
    Abs,
    /// Mixed human/ABS model: declared, "not in this build".
    Hybrid,
}

impl UmpireMode {
    /// Stable wire token (matches the profile knob's spelling).
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Canonical => "canonical",
            Self::Human => "human",
            Self::Abs => "abs",
            Self::Hybrid => "hybrid",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_constructor_never_diverges() {
        let a = Adjudicated::canonical(Verdict::BuntFoul);
        assert_eq!(a.truth, Verdict::BuntFoul);
        assert_eq!(a.call, Verdict::BuntFoul);
        assert_eq!(a.kind, CallKind::FairFoul);
        assert_eq!(a.call_event(), Some(GameEvent::SwingAndMiss));
    }

    #[test]
    fn families_partition_the_verdicts() {
        // kind() is total and every verdict names its family back.
        for v in [
            Verdict::Ball,
            Verdict::CalledStrike,
            Verdict::SwingingStrike,
            Verdict::HitByPitch,
            Verdict::FairBall,
            Verdict::FoulGround,
            Verdict::FoulFlyCaught,
            Verdict::FoulTipCaught,
            Verdict::FoulTipUncaught,
            Verdict::BuntFoul,
            Verdict::Safe,
            Verdict::Out,
            Verdict::Caught,
            Verdict::NoCatch,
            Verdict::HomeRun,
            Verdict::InPlay,
            Verdict::NoInterference,
            Verdict::Interference,
            Verdict::HitSingle,
            Verdict::HitDouble,
            Verdict::HitTriple,
            Verdict::Error,
            Verdict::FieldersChoice,
            Verdict::SacFly,
            Verdict::SacBunt,
            Verdict::DroppedThirdStrike,
        ] {
            let expected = match v.kind() {
                CallKind::BallStrike => matches!(
                    v,
                    Verdict::Ball
                        | Verdict::CalledStrike
                        | Verdict::SwingingStrike
                        | Verdict::HitByPitch
                ),
                CallKind::FairFoul => matches!(
                    v,
                    Verdict::FairBall
                        | Verdict::FoulGround
                        | Verdict::FoulFlyCaught
                        | Verdict::FoulTipCaught
                        | Verdict::FoulTipUncaught
                        | Verdict::BuntFoul
                ),
                CallKind::SafeOut => matches!(v, Verdict::Safe | Verdict::Out),
                CallKind::CatchNoCatch => matches!(v, Verdict::Caught | Verdict::NoCatch),
                CallKind::HrBoundary => matches!(v, Verdict::HomeRun | Verdict::InPlay),
                CallKind::Interference => {
                    matches!(v, Verdict::NoInterference | Verdict::Interference)
                }
                CallKind::PlayType => matches!(
                    v,
                    Verdict::HitSingle
                        | Verdict::HitDouble
                        | Verdict::HitTriple
                        | Verdict::Error
                        | Verdict::FieldersChoice
                        | Verdict::SacFly
                        | Verdict::SacBunt
                        | Verdict::DroppedThirdStrike
                ),
            };
            assert!(expected, "{v:?} misfiled under {:?}", v.kind());
        }
    }

    #[test]
    fn foul_family_maps_each_call_kind_to_its_own_machine_fact() {
        // Appendix deviation 2: the three (here five) foul shapes are
        // distinct facts at the machine seam, not one `Foul`.
        assert_eq!(Verdict::FoulGround.machine_event(), Some(GameEvent::Foul));
        assert_eq!(
            Verdict::FoulFlyCaught.machine_event(),
            Some(GameEvent::BatterPutOut)
        );
        assert_eq!(
            Verdict::FoulTipCaught.machine_event(),
            Some(GameEvent::SwingAndMiss)
        );
        assert_eq!(
            Verdict::FoulTipUncaught.machine_event(),
            Some(GameEvent::Foul)
        );
        assert_eq!(
            Verdict::BuntFoul.machine_event(),
            Some(GameEvent::SwingAndMiss)
        );
    }

    #[test]
    fn strikeout_type_is_carried_by_verdict_granularity() {
        // Appendix deviation 1: the K type (swinging/called) rides the
        // triple, so the box score never re-derives it from state.
        let swinging = Adjudicated::canonical(Verdict::SwingingStrike);
        let called = Adjudicated::canonical(Verdict::CalledStrike);
        assert_eq!(swinging.kind, called.kind);
        assert_ne!(swinging.truth, called.truth);
    }
}
