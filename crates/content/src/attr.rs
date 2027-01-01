//! The attribute model (spec 001 §7, model **v1**). Since the T-012
//! review ruling (2026-12-30) the attribute object is *home*d inline
//! on the team's player entry (`crate::library::roster::Player`) —
//! this module still owns *what a valid attribute object is*, and
//! hands/position eligibility remain the entry's own fields. This
//! module owns the 0–100 numbers and their law.
//!
//! # What v1 is, and what it deliberately is not
//!
//! * The §7 field list (post-review-round shape — ADR-0033 addendum,
//!   2026-12-30): 8 hitter attributes carried by **every** player,
//!   3 pitcher globals, and a pitcher **arsenal** as data — one
//!   [`ArsenalEntry`] per pitch, `{kind, velo, movement, command}` over
//!   the sim's variant-level [`PitchType`] taxonomy (T-011 grill: one
//!   taxonomy, no content-level tag to drift; T-013 grill 2026-12-31:
//!   the taxonomy went variant-level — four-seam, two-seam, slider,
//!   curve, change-up, append-only — which retired the sibling
//!   label-field plan: the kind IS the label).
//! * **The hitting block is universal** (maintainer ruling, PR #37
//!   review): teams are rules-agnostic content (ADR-0017/0009), so a
//!   player object can meet any ruleset the consumer chooses — a
//!   single non-DH conference, an exhibition under a no-DH profile —
//!   and on-demand generation is forbidden by library-first; the mound
//!   bat is therefore always drawable.
//! * **One fielding number per player** (same ruling): the mound is a
//!   Position like any other; primary/secondary/elsewhere context
//!   enters as curve *input* data (T-016 tuning), never stored
//!   per-position values. Per-position fielding maps stay a named
//!   door; throwing accuracy is the nearer v2 candidate (IDEAS).
//! * Two-way is *shape*, not schedule: [`PlayerAttrs`] can carry the
//!   pitching block beside the hitting one; who pitches and who bats
//!   stays a manager/lineup question (the two-way players queue lives
//!   in the rules-arc corpus).
//! * Storage and parsing are elsewhere (persist DTOs with the T-164
//!   loader; ADR-0006 split). This module owns *what a valid attribute
//!   object is* — validation is collect-all, the library doctrine.
//! * **Unwitnessed until wired** (ADR-0033): `tuning::ATTRIBUTE_MODEL_VERSION`
//!   stays `0` while every draw is placeholder-uniform. The version flips
//!   — and with it every witness — at the curve-live moment (T-016), so a
//!   digest keeps meaning "what shaped this game".

use crate::library::ValidationError;
// Re-exported (not just used): `kind` is a public field of this type,
// so consumers building arsenals — the persist DTO seam, the T-013
// generator — name the taxonomy through `content::attr` and never need
// a `sim` dependency of their own.
pub use sim::pitch::PitchType;

/// The §7 scale ceiling: attributes are integers `0..=ATTR_MAX`.
/// Values above it are structurally invalid, never clamped — a loader
/// that silently clamps hides the author's mistake (the checker-that-
/// stays-silent doctrine).
pub const ATTR_MAX: u8 = 100;

/// The §7 hitter block: eight 0–100 attributes, carried by **every
/// player** — the universality ruling of the PR #37 review round (see
/// module docs). Field names are the spec's, so a content diff reads
/// like the spec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HitterAttrs {
    /// Contact — bat control on swings in zone.
    pub contact: u8,
    /// Power — outcome upgrade on good contact.
    pub power: u8,
    /// Eye — strike recognition (pitcher-independent, unlike discipline).
    pub eye: u8,
    /// Discipline — chase resistance; the **Plate Discipline** carrier.
    pub discipline: u8,
    /// Speed — baserunning and range input.
    pub speed: u8,
    /// Baserunning — reading and taking.
    pub baserunning: u8,
    /// Fielding — the player's single defensive skill, at any position
    /// including the mound; primary/secondary/elsewhere context is
    /// curve-input tuning data (ADR-0033 addendum), never a second
    /// stored number.
    pub fielding: u8,
    /// Arm — throw velocity carry on defensive throws. Throwing
    /// *accuracy* is not this field and not `fielding`'s either —
    /// parked as an Attribute Model v2 candidate (IDEAS "Throwing
    /// accuracy"); T-016 curves get the first crack at error chance.
    pub arm: u8,
}

impl HitterAttrs {
    /// Collect every off-scale field under `path`.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        let check = |field: &str, value: u8, out: &mut Vec<ValidationError>| {
            check_scale(&format!("{path}.{field}"), value, out);
        };
        check("contact", self.contact, &mut out);
        check("power", self.power, &mut out);
        check("eye", self.eye, &mut out);
        check("discipline", self.discipline, &mut out);
        check("speed", self.speed, &mut out);
        check("baserunning", self.baserunning, &mut out);
        check("fielding", self.fielding, &mut out);
        check("arm", self.arm, &mut out);
        out
    }
}

/// One pitch in a pitcher's data-defined **Arsenal Entry** (GLOSSARY:
/// an element of the pitcher's **Arsenal**). The §7 triple: velo,
/// movement, command — over the sim's variant-level [`PitchType`]
/// taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArsenalEntry {
    /// Pitch identity — the sim's own variant taxonomy (T-011 grill 5,
    /// variant granularity per the T-013 grill).
    pub kind: PitchType,
    /// Velo — velocity, 0–100.
    pub velo: u8,
    /// Movement — the §7 `move`; a Rust keyword yields to the GLOSSARY
    /// word ("velocity, movement, and command").
    pub movement: u8,
    /// Command — the entry's own location command, 0–100. Pitcher-global
    /// `command` is the *baseline* the curves consume; this is per-pitch
    /// deviation from it, both present by design (§7 lists both).
    pub command: u8,
}

impl ArsenalEntry {
    /// Collect off-scale findings for this entry under `path`.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        check_scale(&format!("{path}.velo"), self.velo, &mut out);
        check_scale(&format!("{path}.movement"), self.movement, &mut out);
        check_scale(&format!("{path}.command"), self.command, &mut out);
        out
    }
}

/// The §7 pitcher side: three globals plus the arsenal data list
/// (default three: four-seam + slider + change-up — data guidance,
/// not a validation rule; a two-pitch arm is legal content). The
/// former `fielding (mound)` global is **deleted** by the PR #37
/// review ruling: the mound is a Position, and mound defense draws on
/// [`HitterAttrs::fielding`] with position context.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchingAttrs {
    /// Command — global location command.
    pub command: u8,
    /// Stamina — workload decay input (**Fatigue**, seasons later).
    pub stamina: u8,
    /// Pickoff — the hold/pickoff adjudication input.
    pub pickoff: u8,
    /// The **Arsenal**: non-empty, no repeated [`PitchType`] variant —
    /// *a pitcher doesn't carry the same pitch twice* (the rationale
    /// the T-012 cost audit said this law was missing, earned at the
    /// T-013 grill: same-family pairs like slider + curve are two
    /// distinct kinds, so the law no longer costs anything real).
    pub arsenal: Vec<ArsenalEntry>,
}

impl PitchingAttrs {
    /// Collect findings: off-scale globals, empty arsenal, duplicate
    /// pitch variants, off-scale entry components.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        check_scale(&format!("{path}.command"), self.command, &mut out);
        check_scale(&format!("{path}.stamina"), self.stamina, &mut out);
        check_scale(&format!("{path}.pickoff"), self.pickoff, &mut out);
        if self.arsenal.is_empty() {
            out.push(ValidationError::new(
                format!("{path}.arsenal"),
                "a pitcher must be able to throw at least one pitch",
            ));
        }
        // Quadratic is fine: arsenals are single-digit long, and an
        // O(n log n) sort would reorder what we report duplicates *in*.
        for (i, a) in self.arsenal.iter().enumerate() {
            for (j, b) in self.arsenal.iter().enumerate().skip(i + 1) {
                if a.kind == b.kind {
                    out.push(ValidationError::new(
                        format!("{path}.arsenal[{j}].kind"),
                        format!("pitch variant {} repeats in the arsenal", a.kind.as_str()),
                    ));
                }
            }
            out.extend(a.validate(&format!("{path}.arsenal[{i}]")));
        }
        out
    }
}

/// One player's attributes: the hitting block is required (the
/// universality ruling — a player object must be able to meet any
/// ruleset its game runs under), the pitching block optional (pitching
/// is elective in every legal ruleset, so honest absence stands). The
/// two roles can coexist — a two-way player is simply both present.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerAttrs {
    /// The §7 hitter block — always present; the DH-era pitcher's
    /// block exists precisely for the no-DH game nobody anticipated.
    pub hitting: HitterAttrs,
    /// The §7 pitcher side, absent for players who never pitch.
    pub pitching: Option<PitchingAttrs>,
}

impl PlayerAttrs {
    /// Collect findings across the present blocks. There is no
    /// "no role block" case to report — the type system retired that
    /// state with the universality ruling.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = self.hitting.validate(&format!("{path}.hitting"));
        if let Some(p) = &self.pitching {
            out.extend(p.validate(&format!("{path}.pitching")));
        }
        out
    }
}

/// One 0–100 field: off-scale values are findings, never clamps.
fn check_scale(path: &str, value: u8, out: &mut Vec<ValidationError>) {
    if value > ATTR_MAX {
        out.push(ValidationError::new(
            path.to_owned(),
            format!("attribute value {value} exceeds the 0-{ATTR_MAX} scale"),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hitter_all(v: u8) -> HitterAttrs {
        HitterAttrs {
            contact: v,
            power: v,
            eye: v,
            discipline: v,
            speed: v,
            baserunning: v,
            fielding: v,
            arm: v,
        }
    }

    fn entry(kind: PitchType) -> ArsenalEntry {
        ArsenalEntry {
            kind,
            velo: 60,
            movement: 50,
            command: 55,
        }
    }

    fn pitcher(arsenal: Vec<ArsenalEntry>) -> PitchingAttrs {
        PitchingAttrs {
            command: 55,
            stamina: 70,
            pickoff: 40,
            arsenal,
        }
    }

    #[test]
    fn in_scale_two_way_is_valid() {
        let p = PlayerAttrs {
            hitting: hitter_all(100),
            pitching: Some(pitcher(vec![
                entry(PitchType::FourSeam),
                entry(PitchType::Slider),
                entry(PitchType::Changeup),
            ])),
        };
        assert_eq!(p.validate("player"), Vec::new());
    }

    #[test]
    fn same_family_pair_is_ordinary_content() {
        // T-013 grill: slider + curve are distinct variants of one
        // family — legal, and the whole point of variant granularity.
        let p = pitcher(vec![
            entry(PitchType::FourSeam),
            entry(PitchType::Slider),
            entry(PitchType::Curve),
        ]);
        assert_eq!(p.validate("p.pitching"), Vec::new());
    }

    #[test]
    fn off_scale_fields_are_collected_with_paths() {
        let mut h = hitter_all(50);
        h.power = 101;
        h.arm = 255;
        let findings = h.validate("p.hitting");
        let paths: Vec<&str> = findings.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["p.hitting.power", "p.hitting.arm"]);
    }

    #[test]
    fn empty_arsenal_is_a_finding() {
        let p = PitchingAttrs {
            command: 0,
            stamina: 0,
            pickoff: 0,
            arsenal: Vec::new(),
        };
        let findings = p.validate("p.pitching");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "p.pitching.arsenal");
    }

    #[test]
    fn duplicate_pitch_variant_is_flagged_at_the_second_entry() {
        let p = pitcher(vec![
            entry(PitchType::FourSeam),
            entry(PitchType::Changeup),
            entry(PitchType::FourSeam),
        ]);
        let findings = p.validate("p.pitching");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "p.pitching.arsenal[2].kind");
    }

    #[test]
    fn arsenal_entry_components_are_scale_checked() {
        let mut e = entry(PitchType::Slider);
        e.movement = 101;
        let findings = e.validate("a[0]");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "a[0].movement");
    }

    #[test]
    fn pure_hitter_and_pure_pitcher_are_each_valid() {
        // Universality in both directions: the pure pitcher still
        // carries the hitting block (the no-DH game nobody anticipated
        // must find drawable numbers); the pure hitter carries no
        // pitching block at all (pitching is elective everywhere).
        let h = PlayerAttrs {
            hitting: hitter_all(0),
            pitching: None,
        };
        let p = PlayerAttrs {
            hitting: hitter_all(20),
            pitching: Some(pitcher(vec![entry(PitchType::FourSeam)])),
        };
        assert_eq!(h.validate("h"), Vec::new());
        assert_eq!(p.validate("p"), Vec::new());
    }
}
