//! Two-tier roster data (ADR-0024 / T-153): a roster is a set of player
//! entries; the **sizes that make a roster legal** are Rules Profile
//! rules, not team fields — an 1870s profile makes every roster in its
//! league 10-man for free.
//!
//! Entry shape: identity, hands, and position (2026-12-22, so P2 could
//! build against a stable view while attributes were still unbuilt),
//! plus — T-012 **review ruling 2026-12-30, superseding that ruling's
//! pair-split** — the player's §7 attribute object inline. The 2026-12-22
//! freeze protected P2 sequencing; the sequencing finished, and the
//! review judged cohesion over the split: a player is ONE object, so
//! players copy, move, and extract whole (the law the split needed —
//! coverage/orphans/duplicates — is now structural). The attribute
//! *model* stays owned by `crate::attr`; this entry is its home, and
//! the format history rides `crate::library::attrs`.

use super::ValidationError;
use super::ids::ContentId;
use super::profile::RulesProfile;
use crate::attr::PlayerAttrs;

/// Batting hand.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Bats {
    /// Right-handed batter.
    Right,
    /// Left-handed batter.
    Left,
    /// Switch hitter.
    Switch,
}

/// Throwing hand (no switch throwing exists; no speculative variant).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Throws {
    /// Right-handed thrower.
    Right,
    /// Left-handed thrower.
    Left,
}

impl Bats {
    /// Stable wire token shared by DTOs and messages.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Switch => "switch",
        }
    }
}

impl Throws {
    /// Stable wire token shared by DTOs and messages.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

/// The nine **defensive** positions (lineup and sub-legality vocabulary
/// for T-007). Deliberately defense-only (maintainer ruling, 2026-12-22
/// review): the DH is a game-day **lineup slot**, not a position anyone
/// fields — a pure-hitter player still carries a defensive primary here,
/// and "is this lineup legal under `designated_hitter`?" is a lineup-builder
/// question (M2-3), never a roster question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Position {
    /// The pitcher's spot.
    Pitcher,
    /// Behind the plate.
    Catcher,
    /// First base.
    FirstBase,
    /// Second base.
    SecondBase,
    /// Third base.
    ThirdBase,
    /// Shortstop.
    Shortstop,
    /// Left field.
    LeftField,
    /// Center field.
    CenterField,
    /// Right field.
    RightField,
}

impl Position {
    /// Stable wire token shared by DTOs and messages.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Pitcher => "pitcher",
            Self::Catcher => "catcher",
            Self::FirstBase => "first_base",
            Self::SecondBase => "second_base",
            Self::ThirdBase => "third_base",
            Self::Shortstop => "shortstop",
            Self::LeftField => "left_field",
            Self::CenterField => "center_field",
            Self::RightField => "right_field",
        }
    }
}

/// One player's identity and attributes on a roster (the entry shape,
/// inline-complete since the T-012 review ruling).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Player {
    /// Stable library id.
    pub id: ContentId,
    /// Mutable display name — display only; never identity (ADR-0017).
    pub name: String,
    /// Batting hand.
    pub bats: Bats,
    /// Throwing hand.
    pub throws: Throws,
    /// Primary defensive position.
    pub primary: Position,
    /// Optional verified secondary (sub-legality may consult it; absence
    /// is not a guess).
    pub secondary: Option<Position>,
    /// The player's §7 attribute object (T-011 model v1). Hitting is
    /// schema-mandatory — the universality ruling is a *format* law
    /// now; pitching is elective (`crate::attr` owns both blocks and
    /// their law).
    pub attrs: PlayerAttrs,
}

/// A team roster: ordered player entries (order is content, e.g. depth
/// chart preference — the byte wall hashes it as-is).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Roster {
    /// Entries in authored order.
    pub players: Vec<Player>,
}

impl Roster {
    /// Structural checks that hold regardless of rules profile:
    /// non-empty, unique player ids, display names present.
    #[must_use]
    pub fn validate(&self) -> Vec<ValidationError> {
        let mut out = Vec::new();
        if self.players.is_empty() {
            out.push(ValidationError::new(
                "roster.players",
                "a roster must carry at least one player; empty rosters are an editor state, not library content",
            ));
        }
        if self.players.len() > usize::from(u16::MAX) {
            out.push(ValidationError::new(
                "roster.players",
                format!(
                    "roster has {} players; profiles cap rosters at {}",
                    self.players.len(),
                    u16::MAX
                ),
            ));
        }
        let mut seen: Vec<&str> = Vec::with_capacity(self.players.len());
        for (i, p) in self.players.iter().enumerate() {
            if p.name.trim().is_empty() {
                out.push(ValidationError::new(
                    format!("roster.players[{i}].name"),
                    "display name is empty",
                ));
            }
            if let Some(dup) = seen.iter().find(|id| **id == p.id.as_str()) {
                out.push(ValidationError::new(
                    format!("roster.players[{i}].id"),
                    format!(
                        "player id {:?} repeats (first seen elsewhere in this roster: {dup:?})",
                        p.id.as_str()
                    ),
                ));
            }
            seen.push(p.id.as_str());
        }
        out
    }

    /// Rule cross-check against a profile's tier sizes (ADR-0024). The
    /// profile is a borrow of the league's pinned copy — leagues are
    /// evaluated against their own snapshot, never a live library object
    /// (ADR-0017 pin-by-value).
    #[must_use]
    pub fn validate_against(&self, profile: &RulesProfile) -> Vec<ValidationError> {
        let mut out = Vec::new();
        if self.players.len() > usize::from(profile.active_roster_size) {
            out.push(ValidationError::new(
                "roster.players",
                format!(
                    "roster has {} players but this league's profile caps active rosters at {}",
                    self.players.len(),
                    profile.active_roster_size
                ),
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::profile::default_profile;
    use super::*;
    use crate::attr::HitterAttrs;

    fn player(id: &str, name: &str) -> Player {
        Player {
            id: ContentId::new(id).unwrap_or_else(|_| panic!("test id {id}")),
            name: name.to_owned(),
            bats: Bats::Right,
            throws: Throws::Right,
            primary: Position::Shortstop,
            secondary: None,
            attrs: PlayerAttrs {
                hitting: HitterAttrs {
                    contact: 50,
                    power: 50,
                    eye: 50,
                    discipline: 50,
                    speed: 50,
                    baserunning: 50,
                    fielding: 50,
                    arm: 50,
                },
                pitching: None,
            },
        }
    }

    #[test]
    fn unique_players_validate_clean() {
        let r = Roster {
            players: vec![
                player("p.sswan", "Sam Swan"),
                player("p.sswan.2", "Sam Swan Jr."),
            ],
        };
        assert_eq!(r.validate(), Vec::new(), "expected no findings");
    }

    #[test]
    fn duplicate_ids_and_blank_names_collected() {
        let mut dup = player("p.sswan", "Sam Swan");
        dup.name = "  ".to_owned();
        let r = Roster {
            players: vec![player("p.sswan", "Sam Swan"), dup],
        };
        let errs = r.validate();
        assert_eq!(errs.len(), 2, "both findings surface together: {errs:?}");
    }

    #[test]
    fn empty_roster_rejected() {
        let r = Roster { players: vec![] };
        assert_ne!(
            r.validate(),
            Vec::new(),
            "an empty roster must produce a finding"
        );
    }

    #[test]
    fn oversized_roster_flagged_against_profile() {
        let profile = default_profile(); // 26-man
        let players = (0..27).map(|i| player(&format!("p.{i}"), "Name")).collect();
        let r = Roster { players };
        let errs = r.validate_against(&profile);
        assert_eq!(errs.len(), 1);
        assert!(errs[0].message.contains("caps active rosters at 26"));
    }
}
