//! The sim→wire mapping (T-014): the DTO boundary where the sim's
//! machine alphabet becomes `persist::game_record` wire values.
//! Every mapping is an exhaustive `match` over the sim enum — the
//! compile gate promised by the grill: a new sim variant is a build
//! error HERE, never a silently wrong-coded tape (HISTORY "T-014
//! grill"; persist owns the wire law, this owns the correspondence).

use persist::game_record::{Winner, WireAdjudication, WireEvent, codes};
use sim::adjudication::{Adjudicated, CallKind, Verdict};
use sim::game::FinalResult;
use sim::game::{AdvanceCause, Base, GameEvent, OutCause};
use sim::pitch::{PitchTrail, PitchType};

/// The variant a pitch record carries (slot identity's companion).
#[must_use]
pub const fn variant(pitch: PitchType) -> u8 {
    match pitch {
        PitchType::FourSeam => codes::VARIANT_FOUR_SEAM,
        PitchType::Slider => codes::VARIANT_SLIDER,
        PitchType::Changeup => codes::VARIANT_CHANGEUP,
        PitchType::TwoSeam => codes::VARIANT_TWO_SEAM,
        PitchType::Curve => codes::VARIANT_CURVE,
    }
}

/// The adjudication triple as wire values.
#[must_use]
pub const fn adjudicated(a: Adjudicated) -> WireAdjudication {
    WireAdjudication {
        kind: call_kind(a.kind),
        truth: verdict(a.truth),
        call: verdict(a.call),
    }
}

/// Wire code for the scorer/umpire family of an adjudication.
#[must_use]
pub const fn call_kind(k: CallKind) -> u8 {
    match k {
        CallKind::BallStrike => codes::KIND_BALL_STRIKE,
        CallKind::SafeOut => codes::KIND_SAFE_OUT,
        CallKind::CatchNoCatch => codes::KIND_CATCH_NO_CATCH,
        CallKind::FairFoul => codes::KIND_FAIR_FOUL,
        CallKind::HrBoundary => codes::KIND_HR_BOUNDARY,
        CallKind::Interference => codes::KIND_INTERFERENCE,
        CallKind::PlayType => codes::KIND_PLAY_TYPE,
    }
}

/// Wire code for every verdict the alphabet knows.
#[must_use]
pub const fn verdict(v: Verdict) -> u8 {
    match v {
        Verdict::Ball => codes::VERDICT_BALL,
        Verdict::CalledStrike => codes::VERDICT_CALLED_STRIKE,
        Verdict::SwingingStrike => codes::VERDICT_SWINGING_STRIKE,
        Verdict::HitByPitch => codes::VERDICT_HIT_BY_PITCH,
        Verdict::FairBall => codes::VERDICT_FAIR_BALL,
        Verdict::FoulGround => codes::VERDICT_FOUL_GROUND,
        Verdict::FoulFlyCaught => codes::VERDICT_FOUL_FLY_CAUGHT,
        Verdict::FoulTipCaught => codes::VERDICT_FOUL_TIP_CAUGHT,
        Verdict::FoulTipUncaught => codes::VERDICT_FOUL_TIP_UNCAUGHT,
        Verdict::BuntFoul => codes::VERDICT_BUNT_FOUL,
        Verdict::Safe => codes::VERDICT_SAFE,
        Verdict::Out => codes::VERDICT_OUT,
        Verdict::Caught => codes::VERDICT_CAUGHT,
        Verdict::NoCatch => codes::VERDICT_NO_CATCH,
        Verdict::HomeRun => codes::VERDICT_HOME_RUN,
        Verdict::InPlay => codes::VERDICT_IN_PLAY,
        Verdict::NoInterference => codes::VERDICT_NO_INTERFERENCE,
        Verdict::Interference => codes::VERDICT_INTERFERENCE,
        Verdict::HitSingle => codes::VERDICT_HIT_SINGLE,
        Verdict::HitDouble => codes::VERDICT_HIT_DOUBLE,
        Verdict::HitTriple => codes::VERDICT_HIT_TRIPLE,
        Verdict::Error => codes::VERDICT_ERROR,
        Verdict::FieldersChoice => codes::VERDICT_FIELDERS_CHOICE,
        Verdict::SacFly => codes::VERDICT_SAC_FLY,
        Verdict::SacBunt => codes::VERDICT_SAC_BUNT,
        Verdict::DroppedThirdStrike => codes::VERDICT_DROPPED_THIRD_STRIKE,
    }
}

/// Base code (`Home` is 3 — legal only as an advance target, the
/// codec enforces the domain).
#[must_use]
pub const fn base(b: Base) -> u8 {
    match b {
        Base::First => 0,
        Base::Second => 1,
        Base::Third => 2,
        Base::Home => codes::BASE_HOME,
    }
}

const fn advance_cause(c: AdvanceCause) -> u8 {
    match c {
        AdvanceCause::OnHit => 0,
        AdvanceCause::OnThrow => 1,
        AdvanceCause::OnError => 2,
        AdvanceCause::OnCatch => 3,
        AdvanceCause::Steal => codes::CAUSE_STEAL,
        AdvanceCause::WildPitch => 5,
        AdvanceCause::PassedBall => 6,
    }
}

const fn out_cause(c: OutCause) -> u8 {
    match c {
        OutCause::Force => 0,
        OutCause::Tag => 1,
        OutCause::CaughtStealing => codes::OUT_CAUSE_CAUGHT_STEALING,
    }
}

/// One machine event as its wire mirror.
#[must_use]
pub fn event(e: GameEvent) -> WireEvent {
    match e {
        GameEvent::Ball => WireEvent::Ball,
        GameEvent::CalledStrike => WireEvent::CalledStrike,
        GameEvent::SwingAndMiss => WireEvent::SwingAndMiss,
        GameEvent::Foul => WireEvent::Foul,
        GameEvent::HitByPitch => WireEvent::HitByPitch,
        GameEvent::BatterSafe { base: b } => WireEvent::BatterSafe { base: base(b) },
        GameEvent::HomeRun => WireEvent::HomeRun,
        GameEvent::BatterPutOut => WireEvent::BatterPutOut,
        GameEvent::RunnerPutOut { runner, cause } => WireEvent::RunnerPutOut {
            runner: base(runner),
            cause: out_cause(cause),
        },
        GameEvent::RunnerAdvance { from, to, cause } => WireEvent::RunnerAdvance {
            from: base(from),
            to: base(to),
            cause: advance_cause(cause),
        },
        GameEvent::Substitute { out, r#in } => WireEvent::Substitute {
            out: out.0,
            in_player: r#in.0,
        },
    }
}

/// The whole pitch: plan, principals, verdicts, applied events.
#[must_use]
pub fn pitch_record(t: &PitchTrail) -> persist::game_record::PitchRecord {
    persist::game_record::PitchRecord {
        batter: t.batter.0,
        pitcher: t.pitcher.0,
        slot: t.plan.slot,
        variant: variant(t.plan.pitch),
        intended: (t.plan.intended.col, t.plan.intended.row),
        actual: (t.plan.actual.col, t.plan.actual.row),
        adjudications: t.adjudications.iter().copied().map(adjudicated).collect(),
        events: t.applied_events.iter().copied().map(event).collect(),
        truncated: t.truncated,
    }
}

/// The header's winner declaration.
#[must_use]
pub const fn winner(r: FinalResult) -> Winner {
    match r {
        FinalResult::Away => Winner::Away,
        FinalResult::Home => Winner::Home,
        FinalResult::Tie => Winner::Tie,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_verdict_code_is_in_the_wire_domain() {
        // A probe per adjudication family (full exhaustiveness is the
        // production match's job — this pins the domain bound).
        for v in [
            Verdict::Ball,
            Verdict::Safe,
            Verdict::Caught,
            Verdict::HomeRun,
            Verdict::Interference,
            Verdict::DroppedThirdStrike,
        ] {
            assert!(
                verdict(v) <= codes::MAX_VERDICT,
                "verdict {v:?} out of domain"
            );
        }
    }

    #[test]
    fn variant_codes_match_the_taxonomy_size() {
        let codes: Vec<u8> = PitchType::ALL.iter().map(|p| variant(*p)).collect();
        assert_eq!(codes.len(), 5);
        assert!(codes.iter().all(|c| *c <= codes::MAX_VARIANT));
        let mut sorted = codes.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 5, "variant codes are injective");
    }
}
