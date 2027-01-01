//! Team-scope attribute law (T-012). The review round of 2026-12-30
//! gave the attribute object a home *inside* the player entry
//! (roster.rs), superseding the same-day sibling-array shape and, with
//! it, the 2026-12-22 ruling that attrs be "a separate P3 object ...
//! pinned alongside". Once a player is one object, the format join law
//! this module used to enforce — coverage, duplicates, orphans —
//! becomes structural: there is no second half to drift. What remains
//! is the law that crosses fields:
//!
//! * **Role sanity** — a player whose `primary` is pitcher must carry
//!   the pitching block. Rostering an arm that cannot throw is an
//!   authoring mistake, not content.
//! * **Value law** — rides on [`PlayerAttrs::validate`] (0–100 scale,
//!   arsenal rules); this module roots the findings at the owning
//!   player's path.
//!
//! Collect-all, as ever: one player's mistake never hides another's.

use super::ValidationError;
use super::roster::{Position, Roster};

/// Validate every player's attribute object, plus the role law, with
/// findings rooted under `base` ("" for a standalone team object,
/// `league.teams[i]` for a pinned copy).
#[must_use]
pub fn validate_team_players(roster: &Roster, base: &str) -> Vec<ValidationError> {
    let mut out = Vec::new();
    for (j, p) in roster.players.iter().enumerate() {
        let path = if base.is_empty() {
            format!("roster.players[{j}]")
        } else {
            format!("{base}.roster.players[{j}]")
        };
        out.extend(p.attrs.validate(&path));
        if p.primary == Position::Pitcher && p.attrs.pitching.is_none() {
            out.push(ValidationError::new(
                path,
                format!(
                    "primary pitcher {} ({:?}) carries no pitching block",
                    p.name,
                    p.id.as_str()
                ),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::ids::ContentId;
    use super::super::roster::{Bats, Player, Throws};
    use super::*;
    use crate::attr::PitchType;
    use crate::attr::{ArsenalEntry, HitterAttrs, PitchingAttrs, PlayerAttrs};

    fn hitter(v: u8) -> HitterAttrs {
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

    fn pitching() -> PitchingAttrs {
        PitchingAttrs {
            command: 60,
            stamina: 60,
            pickoff: 40,
            arsenal: vec![ArsenalEntry {
                kind: PitchType::FourSeam,
                velo: 65,
                movement: 55,
                command: 55,
            }],
        }
    }

    fn player(id: &str, primary: Position, pitching: Option<PitchingAttrs>) -> Player {
        Player {
            id: ContentId::new(id).unwrap_or_else(|e| panic!("test id {id:?}: {}", e.message)),
            name: format!("Player {id}"),
            bats: Bats::Right,
            throws: Throws::Right,
            primary,
            secondary: None,
            attrs: PlayerAttrs {
                hitting: hitter(50),
                pitching,
            },
        }
    }

    fn roster(players: Vec<Player>) -> Roster {
        Roster { players }
    }

    #[test]
    fn clean_teams_validate_empty_at_both_roots() {
        let r = roster(vec![
            player("p.h1", Position::Shortstop, None),
            player("p.p1", Position::Pitcher, Some(pitching())),
        ]);
        assert_eq!(validate_team_players(&r, ""), Vec::new());
        assert_eq!(validate_team_players(&r, "league.teams[0]"), Vec::new());
    }

    #[test]
    fn value_findings_root_at_the_owning_player() {
        let mut p = player("p.h1", Position::Catcher, None);
        p.attrs.hitting.arm = 101;
        p.attrs.hitting.eye = 255;
        let errs = validate_team_players(&roster(vec![p]), "league.teams[2]");
        let paths: Vec<&str> = errs.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                "league.teams[2].roster.players[0].hitting.eye",
                "league.teams[2].roster.players[0].hitting.arm",
            ],
            "collect-all, model order: {errs:?}"
        );
    }

    #[test]
    fn pitcher_without_pitching_block_refuses() {
        let errs =
            validate_team_players(&roster(vec![player("p.p1", Position::Pitcher, None)]), "");
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].path, "roster.players[0]");
        assert!(
            errs[0].message.contains("no pitching block")
                && errs[0].message.contains("Player p.p1"),
            "{:?}",
            errs[0]
        );
    }

    #[test]
    fn role_law_speaks_only_about_pitchers() {
        // The same honest absence that refuses an arm is perfectly legal
        // for everyone else — pitching is elective in every ruleset.
        let errs =
            validate_team_players(&roster(vec![player("p.h1", Position::LeftField, None)]), "");
        assert_eq!(errs, Vec::new());
    }
}
