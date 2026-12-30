//! The attribute model (spec 001 §7, model **v1**) — the separate P3
//! object the frozen M2 roster entry deferred itself to (roster.rs:
//! "attributes are a separate P3 object (T-011) that leagues pin
//! alongside"). Hands and position eligibility therefore stay owned by
//! the roster entry; this module owns only the 0–100 numbers.
//!
//! # What v1 is, and what it deliberately is not
//!
//! * The §7 field list verbatim: 8 hitter attributes, 4 pitcher globals,
//!   and a pitcher **arsenal** as data — one [`ArsenalEntry`] per pitch,
//!   `{kind, velo, movement, command}` over the sim's own [`PitchType`]
//!   taxonomy (T-011 grill: one taxonomy, no content-level tag to drift).
//! * Two-way is *shape*, not schedule: [`PlayerAttrs`] can carry both
//!   blocks; who pitches and who bats stays a manager/lineup question
//!   (the two-way players queue lives in the rules-arc corpus).
//! * Storage and parsing are elsewhere (persist DTOs with the T-164
//!   loader; ADR-0006 split). This module owns *what a valid attribute
//!   object is* — validation is collect-all, the library doctrine.
//! * **Unwitnessed until wired** (ADR-0033): `tuning::ATTRIBUTE_MODEL_VERSION`
//!   stays `0` while every draw is placeholder-uniform. The version flips
//!   — and with it every witness — at the curve-live moment (T-016), so a
//!   digest keeps meaning "what shaped this game".

use crate::library::ValidationError;
use sim::pitch::PitchType;

/// The §7 scale ceiling: attributes are integers `0..=ATTR_MAX`.
/// Values above it are structurally invalid, never clamped — a loader
/// that silently clamps hides the author's mistake (the checker-that-
/// stays-silent doctrine).
pub const ATTR_MAX: u8 = 100;

/// The §7 hitter block: eight 0–100 attributes. Field names are the
/// spec's, so a content diff reads like the spec.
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
    /// Fielding — defensive range at the entry's position.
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
/// movement, command — over the sim's [`PitchType`] taxonomy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ArsenalEntry {
    /// Pitch identity — the sim's own taxonomy (T-011 grill ruling 5).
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

/// The §7 pitcher side: four globals plus the arsenal data list
/// (default three: fastball + breaking + offspeed — data guidance,
/// not a validation rule; a two-pitch arm is legal content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PitchingAttrs {
    /// Command — global location command.
    pub command: u8,
    /// Stamina — workload decay input (**Fatigue**, seasons later).
    pub stamina: u8,
    /// Pickoff — the hold/pickoff adjudication input.
    pub pickoff: u8,
    /// Fielding (mound) — the §7 parenthetical: fielding one's own
    /// position, never a general-fielder value.
    pub fielding: u8,
    /// The **Arsenal**: non-empty, no repeated [`PitchType`].
    pub arsenal: Vec<ArsenalEntry>,
}

impl PitchingAttrs {
    /// Collect findings: off-scale globals, empty arsenal, duplicate
    /// pitch kinds, off-scale entry components.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        check_scale(&format!("{path}.command"), self.command, &mut out);
        check_scale(&format!("{path}.stamina"), self.stamina, &mut out);
        check_scale(&format!("{path}.pickoff"), self.pickoff, &mut out);
        check_scale(&format!("{path}.fielding"), self.fielding, &mut out);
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
                        format!("pitch kind {} repeats in the arsenal", a.kind.as_str()),
                    ));
                }
            }
            out.extend(a.validate(&format!("{path}.arsenal[{i}]")));
        }
        out
    }
}

/// One player's attributes: role blocks, at least one present (T-011
/// grill ruling: two-way is *shape*). Hands and positions live on the
/// roster entry (frozen M2 format) — repeating them here would be a
/// second source of truth, so they are absent by ruling, not omission.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerAttrs {
    /// The §7 hitter block, absent for pure pitchers.
    pub hitting: Option<HitterAttrs>,
    /// The §7 pitcher block, absent for pure hitters.
    pub pitching: Option<PitchingAttrs>,
}

impl PlayerAttrs {
    /// Collect findings across present blocks. Neither block present
    /// is itself a finding: an attribute object with no role pins
    /// nothing, and this struct is the last place that can still say
    /// so — reject it here, not at some future map.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        let mut out = Vec::new();
        if self.hitting.is_none() && self.pitching.is_none() {
            out.push(ValidationError::new(
                path.to_owned(),
                "a pinned attribute object must carry at least one role block",
            ));
            return out;
        }
        if let Some(h) = &self.hitting {
            out.extend(h.validate(&format!("{path}.hitting")));
        }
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
            fielding: 50,
            arsenal,
        }
    }

    #[test]
    fn in_scale_two_way_is_valid() {
        let p = PlayerAttrs {
            hitting: Some(hitter_all(100)),
            pitching: Some(pitcher(vec![
                entry(PitchType::Fastball),
                entry(PitchType::Breaking),
                entry(PitchType::Offspeed),
            ])),
        };
        assert_eq!(p.validate("player"), Vec::new());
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
    fn no_role_block_is_a_finding() {
        let p = PlayerAttrs {
            hitting: None,
            pitching: None,
        };
        let findings = p.validate("p");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "p");
    }

    #[test]
    fn empty_arsenal_is_a_finding() {
        let p = PitchingAttrs {
            command: 0,
            stamina: 0,
            pickoff: 0,
            fielding: 0,
            arsenal: Vec::new(),
        };
        let findings = p.validate("p.pitching");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "p.pitching.arsenal");
    }

    #[test]
    fn duplicate_pitch_kind_is_flagged_at_the_second_entry() {
        let p = pitcher(vec![
            entry(PitchType::Fastball),
            entry(PitchType::Offspeed),
            entry(PitchType::Fastball),
        ]);
        let findings = p.validate("p.pitching");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "p.pitching.arsenal[2].kind");
    }

    #[test]
    fn arsenal_entry_components_are_scale_checked() {
        let mut e = entry(PitchType::Breaking);
        e.movement = 101;
        let findings = e.validate("a[0]");
        assert_eq!(findings.len(), 1);
        assert_eq!(findings[0].path, "a[0].movement");
    }

    #[test]
    fn pure_hitter_and_pure_pitcher_are_each_valid() {
        let h = PlayerAttrs {
            hitting: Some(hitter_all(0)),
            pitching: None,
        };
        let p = PlayerAttrs {
            hitting: None,
            pitching: Some(pitcher(vec![entry(PitchType::Fastball)])),
        };
        assert_eq!(h.validate("h"), Vec::new());
        assert_eq!(p.validate("p"), Vec::new());
    }
}
