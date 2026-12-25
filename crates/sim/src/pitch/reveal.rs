//! Truth visibility — T-140's tail items: the audience truth-tag
//! inventory and the **Reveal Policy** plumbing stub (ADR-0021; spec
//! 001 §4 step 6; spec 003 §audience).
//!
//! Nothing here gates gameplay — the sim always holds full truth and
//! advances on the call regardless. This is the *visibility* seam the
//! network/presentation arcs (003 T-061 fan-out, 005 broadcast) will
//! consume, landed now so the audience model exists before any tape
//! leaves a process. The default policy is the spec's: spectators see
//! a play's truth **after the next pitch** (broadcast reality); seats
//! never see live truth (challenge integrity); the host/technical
//! audience always does.

use crate::adjudication::CallKind;

/// Who is looking. The names are spec 003's audience tags
/// (`BROADCAST, HOME_DUGOUT, AWAY_DUGOUT, HOST`), mirrored here in the
/// sim's vocabulary (the 003 fan-out layer maps them onto its own).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Audience {
    /// Spectators/broadcast: truth per [`RevealPolicy`].
    Broadcast,
    /// The home dugout's seat feed: no live truth, ever (challenge
    /// integrity).
    HomeDugout,
    /// The away dugout's seat feed: same.
    AwayDugout,
    /// Host/technical audience: always full truth (tape, tools,
    /// replay).
    Host,
}

/// When a play's truth may be revealed to [`Audience::Broadcast`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RevealPolicy {
    /// Reveal once the next pitch has been thrown — broadcast reality, the
    /// spec default (001 §4 step 6).
    #[default]
    AfterNextPitch,
    /// Reveal only when the game itself discloses the truth (review).
    /// Declared: no review mechanics yet (rules arc).
    OnReview,
}

/// The play-age threshold (in pitches) for [`RevealPolicy::AfterNextPitch`].
const REVEAL_AFTER_PITCHES: u32 = 1;

/// May `audience` see the truth of a play that happened `pitches_ago`
/// pitches ago, under `policy`?
///
/// `pitches_ago == 0` means the current, still-unpunctuated play.
/// (The plumbing is pure so the 003 fan-out and 005 presentation can
/// call the same law their UIs will obey.)
#[must_use]
pub const fn truth_visible(audience: Audience, pitches_ago: u32, policy: RevealPolicy) -> bool {
    match audience {
        Audience::Host => true,
        Audience::HomeDugout | Audience::AwayDugout => false,
        Audience::Broadcast => match policy {
            RevealPolicy::AfterNextPitch => pitches_ago >= REVEAL_AFTER_PITCHES,
            // No review mechanics exist; nothing self-discloses yet.
            RevealPolicy::OnReview => false,
        },
    }
}

impl CallKind {
    /// The truth-tag inventory (003 T-061's rule, exercised early at
    /// the source): **every** adjudication kind carries a truth tag.
    /// For the six umpiring kinds that is ADR-0021's whole point — a
    /// truth worth a wrong call. `PLAY_TYPE` joins by tape uniformity,
    /// not by a hidden gap: on the scorer layer call IS truth
    /// (ADR-0032), so its tag exists, reveals as a no-op, and the
    /// 003 filter still never special-cases a kind. Either way the
    /// inventory is the kind vocabulary itself. Non-adjudicated facts
    /// (a runner advance, a substitution) are truth-tagless *by
    /// construction*: they are not wrapped in [`super::Adjudicated`]
    /// at all. This fn exists so the inventory is a queryable claim,
    /// not a comment.
    #[must_use]
    pub const fn truth_bearing(self) -> bool {
        // Every kind is truth-bearing; kept as a match so adding a
        // kind without deciding its tag fails review, not silently.
        match self {
            Self::BallStrike
            | Self::SafeOut
            | Self::CatchNoCatch
            | Self::FairFoul
            | Self::HrBoundary
            | Self::Interference
            | Self::PlayType => true,
        }
    }

    /// The whole truth-bearing inventory, fixed order (the artifact
    /// the 003 fan-out pass cross-checks its per-event tags against).
    pub const TRUTH_BEARING_V1: [CallKind; 7] = [
        Self::BallStrike,
        Self::SafeOut,
        Self::CatchNoCatch,
        Self::FairFoul,
        Self::HrBoundary,
        Self::Interference,
        Self::PlayType,
    ];
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seats_never_see_live_truth_any_policy_any_age() {
        for a in [Audience::HomeDugout, Audience::AwayDugout] {
            for p in [RevealPolicy::AfterNextPitch, RevealPolicy::OnReview] {
                for age in [0, 1, 7] {
                    assert!(!truth_visible(a, age, p), "{a:?} {p:?} {age}");
                }
            }
        }
    }

    #[test]
    fn broadcast_default_reveals_after_next_pitch() {
        assert_eq!(RevealPolicy::default(), RevealPolicy::AfterNextPitch);
        assert!(!truth_visible(
            Audience::Broadcast,
            0,
            RevealPolicy::default()
        ));
        assert!(truth_visible(
            Audience::Broadcast,
            1,
            RevealPolicy::default()
        ));
        assert!(truth_visible(
            Audience::Broadcast,
            2,
            RevealPolicy::default()
        ));
    }

    #[test]
    fn on_review_reveals_nothing_until_review_exists() {
        for age in [0, 1, 99] {
            assert!(!truth_visible(
                Audience::Broadcast,
                age,
                RevealPolicy::OnReview
            ));
        }
    }

    #[test]
    fn host_always_sees_truth() {
        for p in [RevealPolicy::AfterNextPitch, RevealPolicy::OnReview] {
            assert!(truth_visible(Audience::Host, 0, p));
        }
    }

    #[test]
    fn truth_tag_inventory_is_the_whole_kind_vocabulary() {
        // The inventory claim: every declared kind is truth-bearing.
        for k in CallKind::TRUTH_BEARING_V1 {
            assert!(k.truth_bearing());
        }
    }
}
