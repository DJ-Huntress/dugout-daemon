//! Leagues: the object that pins content **by value** (ADR-0017,
//! promoting ADR-0009's by-value snapshot to league scale). A loaded
//! league owns its profile and team copies — editing a library object
//! can never mutate an existing league; "adopt current version" is a
//! later editor verb, not a loader behavior. Teams themselves are
//! standalone objects ([`super::team`]); a league is a bundle of pins,
//! not an owner.

use super::ValidationError;
use super::ids::ContentId;
use super::profile::RulesProfile;
use super::team::Team;

/// A league: profile + pinned teams, as one validated unit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct League {
    /// Stable library id.
    pub id: ContentId,
    /// Mutable display name.
    pub name: String,
    /// The pinned rules snapshot every legality check reads from.
    pub profile: RulesProfile,
    /// Pinned teams in authored order.
    pub teams: Vec<Team>,
}

impl League {
    /// Full-league validation, collect-all: profile legality, per-team
    /// structure, tier sizes against THIS league's pinned profile, and
    /// uniqueness across the league.
    #[must_use]
    pub fn validate(&self) -> Vec<ValidationError> {
        let mut out = self.profile.validate();

        if self.name.trim().is_empty() {
            out.push(ValidationError::new("league.name", "display name is empty"));
        }

        let mut seen_team_ids: Vec<&str> = Vec::with_capacity(self.teams.len());
        for (i, team) in self.teams.iter().enumerate() {
            if team.name.trim().is_empty() {
                out.push(ValidationError::new(
                    format!("league.teams[{i}].name"),
                    "display name is empty",
                ));
            }
            if let Some(_dup) = seen_team_ids.iter().find(|id| **id == team.id.as_str()) {
                out.push(ValidationError::new(
                    format!("league.teams[{i}].id"),
                    format!(
                        "team id {:?} appears twice in this league",
                        team.id.as_str()
                    ),
                ));
            }
            seen_team_ids.push(team.id.as_str());

            for e in team.roster.validate() {
                out.push(ValidationError::new(
                    format!("league.teams[{i}].{}", e.path),
                    e.message,
                ));
            }
            // The attrs law roots its own paths at the pinned-copy slot.
            out.extend(team.validate_attrs(&format!("league.teams[{i}]")));
            for e in team.roster.validate_against(&self.profile) {
                out.push(ValidationError::new(
                    format!("league.teams[{i}].{}", e.path),
                    e.message,
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::super::attrs::AttrsEntry;
    use super::super::profile::default_profile;
    use super::super::roster::{Bats, Player, Position, Roster, Throws};
    use super::*;
    use crate::attr::{HitterAttrs, PlayerAttrs};

    fn cid(raw: &str) -> ContentId {
        ContentId::new(raw).unwrap_or_else(|e| panic!("test id {raw:?}: {}", e.message))
    }

    fn team(id: &str, roster: Roster) -> Team {
        // Mirror the coverage law: one plain attrs entry per player so
        // the roster itself stays the test's variable.
        let attrs = roster
            .players
            .iter()
            .map(|p| AttrsEntry {
                player: p.id.clone(),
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
            })
            .collect();
        Team {
            id: cid(id),
            name: format!("{id} team"),
            roster,
            attrs,
        }
    }

    fn player(n: u32) -> Player {
        Player {
            id: cid(&format!("p.{n}")),
            name: format!("Player {n}"),
            bats: Bats::Right,
            throws: Throws::Right,
            primary: Position::Catcher,
            secondary: None,
        }
    }

    fn league(teams: Vec<Team>) -> League {
        League {
            id: cid("lg.demo"),
            name: "Demo League".to_owned(),
            profile: default_profile(),
            teams,
        }
    }

    #[test]
    fn two_clean_teams_validate() {
        let l = league(vec![
            team(
                "t.a",
                Roster {
                    players: vec![player(1), player(2)],
                },
            ),
            team(
                "t.b",
                Roster {
                    players: vec![player(3)],
                },
            ),
        ]);
        assert_eq!(l.validate(), Vec::new());
    }

    #[test]
    fn duplicate_team_ids_and_rule_violations_collect_together() {
        let big = Roster {
            players: (0..30).map(player).collect(), // > profile's 26
        };
        let l = league(vec![
            team(
                "t.a",
                Roster {
                    players: vec![player(1)],
                },
            ),
            team("t.a", big), // duplicate id AND oversized roster
        ]);
        let errs = l.validate();
        assert!(errs.iter().any(|e| e.message.contains("appears twice")));
        assert!(
            errs.iter()
                .any(|e| e.message.contains("caps active rosters at 26"))
        );
        assert!(errs.len() >= 2, "collect-all: both findings present");
    }

    #[test]
    fn league_reads_its_own_pinned_profile_not_another_copy() {
        // Pin-by-value semantics at the validation level: a league with
        // an older/tighter profile validates its teams against THAT
        // snapshot even if another profile exists elsewhere.
        let mut profile = default_profile();
        profile.active_roster_size = 2;
        profile.gameday_roster_size = 2;
        // keep declared knobs at default
        let l = League {
            id: cid("lg.small"),
            name: "Small".to_owned(),
            profile,
            teams: vec![team(
                "t.a",
                Roster {
                    players: vec![player(1), player(2), player(3)],
                },
            )],
        };
        let errs = l.validate();
        assert!(
            errs.iter()
                .any(|e| e.message.contains("caps active rosters at 2"))
        );
    }
}
