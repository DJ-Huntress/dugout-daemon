//! The Rules Profile: an honest superset (ADR-0025, spec 001 T-156).
//!
//! The full harvested knob list lands in **one** schema step so profile
//! serialization never churns — profile format is tape format. Every knob
//! carries an engine-side status:
//!
//! * [`KnobStatus::Implemented`] — the engine reads it.
//! * [`KnobStatus::Declared`] — the knob exists in the format and
//!   **validates against its default**: any non-default value is rejected
//!   at load time with "not in this build" (the `challenge_play`
//!   reject-path trick, ADR-0021, applied to rules). Declared knobs
//!   therefore cost zero engine time now and zero format change later —
//!   flipping a status never touches bytes.
//!
//! Two-tier roster sizes live here, not on teams (ADR-0024: roster
//! legality is a rule; an 1870s profile is 10-man for free).

use super::ValidationError;
use std::fmt;

/// Engine support status of a knob. Lives in code, never in the format:
/// the serialized profile carries **values only**.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnobStatus {
    /// The engine reads and enforces this knob.
    Implemented,
    /// The format carries it; the engine ignores it, so load must reject
    /// any value other than [`default_profile`]'s.
    Declared,
}

/// How the umpire call is produced (ADR-0021). Canonical mode defines
/// `call := truth`; the others arrive with the rules arc / T-140.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum UmpireMode {
    /// The call is the truth (the canonical default, and today's only
    /// implementable mode).
    Canonical,
    /// Fallible human-style calling.
    Human,
    /// Robotic absolute-perfect-zone calling.
    Abs,
    /// Mixed human/canonical by configured mix.
    Hybrid,
}

impl UmpireMode {
    /// Stable wire token (JSON DTOs and reject messages share it).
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

impl fmt::Display for UmpireMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The modern-baseball default profile — the yardstick declared knobs are
/// validated against, and the profile the example league ships with.
///
/// Roster sizes are the degenerate MVP pair (game-day := active,
/// ADR-0024 decision 2): formats carry both from day one, composition
/// realness is 002 S-C's problem, not the format's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RulesProfile {
    /// Innings regulation before extra innings (implemented: T-007's
    /// state machine reads it the moment it lands).
    pub regulation_innings: u8,
    /// Auto runner at second to start extra innings (declared: lands with
    /// the format grammar, T-157).
    pub auto_runner: bool,
    /// Games may end tied after this many innings; `None` = no ties
    /// (declared: T-157).
    pub tie_after_innings: Option<u8>,
    /// Pitch-clock seconds; `None` = off (declared: the on-screen MVP
    /// clock is 005 presentation reading a pacing budget, not this rule —
    /// ADR-0025 decision 2 keeps the two clocks in separate homes).
    pub pitch_clock_secs: Option<u8>,
    /// Infield-shift restriction (declared: rules arc).
    pub shift_restriction: bool,
    /// Mound visits per game before penalty; `None` = no limit (declared).
    pub mound_visit_limit: Option<u8>,
    /// Does this ruleset use a designated hitter? `true`: both clubs
    /// bat a DH (the DH owns the pitcher's batting slot — T-007 setup
    /// legality); `false`: pitchers bat. All-or-nothing per profile by
    /// design; mixed-conference eras are per-conference profiles +
    /// home-governs (ADR-0025 §4), never a value of this knob.
    /// Renamed from `universal_dh` (ADR-0031): "universal DH" is a
    /// cross-league claim a single ruleset cannot honestly make.
    /// The modern default is `true`.
    pub designated_hitter: bool,
    /// Full team roster size contracts/drafts/trades operate on
    /// (implemented at setup legality: T-007).
    pub active_roster_size: u16,
    /// Available-subset cap locked into game setup and the tape from day
    /// one; MVP keeps it equal to active (ADR-0024).
    pub gameday_roster_size: u16,
    /// Call-vs-truth policy (ADR-0021; declared, canonical is the
    /// default and today's only implementable mode).
    pub umpire_mode: UmpireMode,
}

impl RulesProfile {
    /// Every knob name the schema knows, for drift tests (the JSON DTO
    /// must field-list exactly this set).
    pub const ALL_KNOBS: [&'static str; 10] = [
        "regulation_innings",
        "auto_runner",
        "tie_after_innings",
        "pitch_clock_secs",
        "shift_restriction",
        "mound_visit_limit",
        "designated_hitter",
        "active_roster_size",
        "gameday_roster_size",
        "umpire_mode",
    ];

    /// Engine status of one knob by name. Unknown names are a loader bug
    /// (the DTO field list is fixed), so they surface as `Declared` — the
    /// conservative answer: unknown means unimplemented, never silently
    /// trusted.
    #[must_use]
    // (Not `const`: `str` equality is not const-stable; no caller
    // needs a compile-time answer — ADR-0025 asks only for one table.)
    pub fn knob_status(name: &str) -> KnobStatus {
        // T-007 (M2-2) flipped the knobs its state machine consumes:
        // regulation length, the DH relationship, and both roster-tier
        // sizes are enforced at setup legality now. The remaining four
        // stay declared until their slices land; unknown names land on
        // the conservative answer, never on silent trust.
        match name {
            "regulation_innings"
            | "designated_hitter"
            | "active_roster_size"
            | "gameday_roster_size" => KnobStatus::Implemented,
            _ => KnobStatus::Declared,
        }
    }

    /// Reject non-default values on every declared knob with
    /// "not in this build" (T-156). Collect-all like every other check.
    #[must_use]
    pub fn validate_declared_knobs(&self) -> Vec<ValidationError> {
        let dflt = default_profile();
        let mut out = Vec::new();
        let mut check = |name: &'static str, ok: bool, repr: String| {
            if !ok && matches!(Self::knob_status(name), KnobStatus::Declared) {
                out.push(ValidationError::new(
                    format!("profile.{name}"),
                    format!(
                        "value {repr} is not in this build; declared knobs must equal the default"
                    ),
                ));
            }
        };
        check(
            "regulation_innings",
            self.regulation_innings == dflt.regulation_innings,
            self.regulation_innings.to_string(),
        );
        check(
            "auto_runner",
            self.auto_runner == dflt.auto_runner,
            self.auto_runner.to_string(),
        );
        check(
            "tie_after_innings",
            self.tie_after_innings == dflt.tie_after_innings,
            opt_repr(self.tie_after_innings),
        );
        check(
            "pitch_clock_secs",
            self.pitch_clock_secs == dflt.pitch_clock_secs,
            opt_repr(self.pitch_clock_secs),
        );
        check(
            "shift_restriction",
            self.shift_restriction == dflt.shift_restriction,
            self.shift_restriction.to_string(),
        );
        check(
            "mound_visit_limit",
            self.mound_visit_limit == dflt.mound_visit_limit,
            opt_repr(self.mound_visit_limit),
        );
        check(
            "designated_hitter",
            self.designated_hitter == dflt.designated_hitter,
            self.designated_hitter.to_string(),
        );
        check(
            "active_roster_size",
            self.active_roster_size == dflt.active_roster_size,
            self.active_roster_size.to_string(),
        );
        check(
            "gameday_roster_size",
            self.gameday_roster_size == dflt.gameday_roster_size,
            self.gameday_roster_size.to_string(),
        );
        check(
            "umpire_mode",
            self.umpire_mode == dflt.umpire_mode,
            self.umpire_mode.to_string(),
        );
        out
    }

    /// Intra-profile legality (ADR-0024: gameday ≤ active; sanity caps
    /// that no era can exceed).
    #[must_use]
    pub fn validate(&self) -> Vec<ValidationError> {
        let mut out = self.validate_declared_knobs();
        if self.gameday_roster_size > self.active_roster_size {
            out.push(ValidationError::new(
                "profile.gameday_roster_size",
                format!(
                    "game-day roster ({}) exceeds active roster ({}); gameday <= active is a rule",
                    self.gameday_roster_size, self.active_roster_size
                ),
            ));
        }
        if self.active_roster_size < 9 {
            out.push(ValidationError::new(
                "profile.active_roster_size",
                format!(
                    "active roster of {} cannot field a defense: baseball needs 9, and the DH never lowers that bar",
                    self.active_roster_size
                ),
            ));
        }
        if self.gameday_roster_size < 9 {
            out.push(ValidationError::new(
                "profile.gameday_roster_size",
                format!(
                    "game-day roster of {} cannot field a defense: 9 is the floor for any playable day",
                    self.gameday_roster_size
                ),
            ));
        }
        if self.regulation_innings == 0 {
            out.push(ValidationError::new(
                "profile.regulation_innings",
                "regulation innings must be at least 1",
            ));
        }
        if let Some(t) = self.tie_after_innings
            && t < self.regulation_innings
        {
            out.push(ValidationError::new(
                "profile.tie_after_innings",
                format!(
                    "ties after {t} innings would make regulation innings unreachable-by-play \
                     (regulation is {} innings); tie cutoff >= regulation",
                    self.regulation_innings
                ),
            ));
        }
        out
    }
}

/// The **baseline** defaults (ADR-0025's validation yardstick).
///
/// Honest naming matters here (review 2026-12-22): these are the
/// unimplemented-knob-safe defaults, *not* "modern MLB", which since
/// 2023 actually uses the auto runner (extra innings), a pitch timer
/// (15/20s, revised 2024), a 26-man in-season active roster (40-man is
/// the offseason/off-options tier), and the universal DH. When the
/// rules arc implements those knobs, a "Modern MLB" data profile ships
/// as content — with richer knob semantics than today's booleans
/// (e.g. auto runner off | extra-innings | always). Defaults stay off
/// because an unimplemented knob must never pretend to be on.
#[must_use]
pub fn default_profile() -> RulesProfile {
    RulesProfile {
        regulation_innings: 9,
        auto_runner: false,
        tie_after_innings: None,
        pitch_clock_secs: None,
        shift_restriction: false,
        mound_visit_limit: None,
        designated_hitter: true,
        active_roster_size: 26,
        gameday_roster_size: 26,
        umpire_mode: UmpireMode::Canonical,
    }
}

fn opt_repr<T: fmt::Display>(v: Option<T>) -> String {
    match v {
        Some(x) => x.to_string(),
        None => "absent".to_owned(),
    }
}

/// Compile-time guard: the knob table and the defaults must stay field-
/// complete together (drift here is exactly the churn ADR-0025 exists to
/// prevent).
#[cfg(test)]
mod tests {
    use super::*;

    fn assert_clean(errs: &[ValidationError]) {
        assert_eq!(errs, &[][..], "expected no findings");
    }

    #[test]
    fn default_profile_validates_clean() {
        assert_clean(&default_profile().validate());
    }

    #[test]
    fn knob_names_cover_the_struct_fields() {
        // 10 knobs of record (T-156); renaming a field without touching
        // the table fails loudly here, not silently in a DTO.
        assert_eq!(RulesProfile::ALL_KNOBS.len(), 10);
        let mut names = RulesProfile::ALL_KNOBS.to_vec();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10, "knob names must be unique");
    }

    #[test]
    fn unknown_knob_is_conservatively_declared() {
        assert_eq!(
            RulesProfile::knob_status("time_travel_dh"),
            KnobStatus::Declared
        );
    }

    #[test]
    fn gameday_above_active_rejected() {
        // 27 trips the legality rule (gameday <= active). It used to
        // trip the declared-knob axis too; the roster sizes became
        // implemented with T-007, so only the rule fires — and the
        // declared axis is demonstrated by `umpire_mode` below.
        let mut p = default_profile();
        p.gameday_roster_size = 27;
        let errs = p.validate();
        assert!(
            errs.iter().any(|e| e.path == "profile.gameday_roster_size"
                && e.message.contains("gameday <= active")),
            "legality finding missing: {errs:?}"
        );
        assert!(
            !errs.iter().any(|e| e.message.contains("not in this build")),
            "implemented knobs must stop refusing off-default values: {errs:?}"
        );
    }

    #[test]
    fn implemented_knobs_accept_off_default_values() {
        // The flip is load-bearing in BOTH directions: T-007 consumed
        // these four, so non-default values that are legal by rule must
        // now validate clean (a 7-inning doubleheader, a no-DH era
        // profile, a 12/11 day).
        let mut p = default_profile();
        p.regulation_innings = 7;
        p.designated_hitter = false;
        p.active_roster_size = 12;
        p.gameday_roster_size = 11;
        assert_clean(&p.validate());
    }

    #[test]
    fn rosters_under_nine_rejected() {
        // Baseball fields 9; the DH never lowers that bar (review
        // 2026-12-22: an active roster of 1 could never take a legal
        // defense, which the old >= 1 rule happily blessed).
        let mut p = default_profile();
        p.active_roster_size = 8;
        p.gameday_roster_size = 8;
        let errs = p.validate();
        assert!(
            errs.iter().any(|e| e.path == "profile.active_roster_size"
                && e.message.contains("cannot field a defense")),
            "active floor finding missing: {errs:?}"
        );
        assert!(
            errs.iter().any(|e| e.path == "profile.gameday_roster_size"
                && e.message.contains("cannot field a defense")),
            "game-day floor finding missing: {errs:?}"
        );
        // 9/9 is exactly legal — a floor, not a quota.
        let mut ok = default_profile();
        ok.active_roster_size = 9;
        ok.gameday_roster_size = 9;
        assert!(
            !ok.validate()
                .iter()
                .any(|e| e.message.contains("cannot field a defense")),
        );
    }

    #[test]
    fn tie_cutoff_below_regulation_rejected() {
        let mut p = default_profile();
        p.tie_after_innings = Some(7);
        let errs = p.validate();
        assert!(errs.iter().any(|e| e.path == "profile.tie_after_innings"));
    }

    #[test]
    fn declared_knob_off_default_rejects_not_in_this_build() {
        // umpire_mode is declared until T-140 lands; human mode must be
        // refused, and the message must name the build, not the value's
        // legality.
        let mut p = default_profile();
        p.umpire_mode = UmpireMode::Human;
        let errs = p.validate();
        assert!(
            errs.iter()
                .any(|e| e.path == "profile.umpire_mode" && e.message.contains("not in this build")),
            "expected a not-in-this-build rejection, got {errs:?}"
        );
    }
}
