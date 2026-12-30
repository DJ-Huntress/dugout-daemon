//! The team's **attrs array** (T-012): one [`AttrsEntry`] per player,
//! joined to the frozen roster entry by id — the concrete shape of the
//! 2026-12-22 ruling that "attributes are a separate P3 object (T-011)
//! that leagues pin alongside" (roster.rs). The roster entry stays
//! identity/hands/position verbatim; the attribute object travels next
//! to it, inside the same team object (grill ruling 2026-12-30: a
//! sibling list, not new file kinds and not inline on the entry).
//!
//! Load-time law (maintainer ruling 2026-12-30, T-012 grill):
//! * **Full coverage** — every roster player has exactly one attrs
//!   entry. A half-written team is a broken team: the hitter block is
//!   universal (§7) and on-demand generation is forbidden (ADR-0017),
//!   so the mound bat must always be drawable from content alone.
//! * **No orphans, no duplicates** — the join is by [`ContentId`]; an
//!   entry for a player this roster does not carry, or two entries for
//!   one player, refuse.
//! * **Role sanity** — a player whose `primary` is pitcher must carry
//!   the pitching block. Rostering an arm that cannot throw is an
//!   authoring mistake, not content.
//!
//! Value law (0–100 scale, arsenal rules) lives on [`PlayerAttrs`];
//! this module owns only the join law around it. Collect-all, as ever.

use super::ValidationError;
use super::ids::ContentId;
use super::roster::{Position, Roster};
use crate::attr::PlayerAttrs;

/// One player's attribute object, pinned beside the roster entry it
/// belongs to (wire: an element of a team's `attrs` array).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttrsEntry {
    /// The roster player this object describes. Identity joins by id;
    /// display names never participate.
    pub player: ContentId,
    /// The player's attribute object (T-011 model v1).
    pub attrs: PlayerAttrs,
}

impl AttrsEntry {
    /// Value findings for this entry's blocks, rooted at `path`.
    #[must_use]
    pub fn validate(&self, path: &str) -> Vec<ValidationError> {
        self.attrs.validate(path)
    }

    /// Team-scope attrs law over a roster and its attrs entries, with
    /// findings rooted under `base` ("" for a standalone team object,
    /// `league.teams[i]` for a pinned copy). Reports: missing coverage
    /// per player, duplicates at the second claim, orphans at the
    /// entry, and the pitcher role law. Value findings ride too, at the
    /// covering entry's path.
    #[must_use]
    pub fn validate_set(roster: &Roster, entries: &[Self], base: &str) -> Vec<ValidationError> {
        let root = |rest: String| {
            if base.is_empty() {
                rest
            } else {
                format!("{base}.{rest}")
            }
        };
        let mut out = Vec::new();

        // Claim bookkeeping keyed by roster position, file order first-claim.
        let mut claim: Vec<Option<usize>> = vec![None; roster.players.len()];
        for (i, e) in entries.iter().enumerate() {
            let epath = root(format!("attrs[{i}]"));
            let Some(j) = roster.players.iter().position(|p| p.id == e.player) else {
                out.push(ValidationError::new(
                    format!("{epath}.player"),
                    format!(
                        "player id {:?} is not on this roster (orphan attrs entry)",
                        e.player.as_str()
                    ),
                ));
                continue;
            };
            if let Some(first) = claim[j] {
                out.push(ValidationError::new(
                    format!("{epath}.player"),
                    format!(
                        "player id {:?} already has an attrs entry at attrs[{first}]",
                        e.player.as_str()
                    ),
                ));
                continue;
            }
            claim[j] = Some(i);
            out.extend(e.validate(&epath));

            // Role law: only once covered — the missing-coverage
            // finding below speaks for pitchers with no entry at all.
            if roster.players[j].primary == Position::Pitcher && e.attrs.pitching.is_none() {
                out.push(ValidationError::new(
                    epath,
                    format!(
                        "primary pitcher {} ({:?}) carries no pitching block",
                        roster.players[j].name,
                        e.player.as_str()
                    ),
                ));
            }
        }

        for (j, p) in roster.players.iter().enumerate() {
            if claim[j].is_none() {
                out.push(ValidationError::new(
                    root(format!("roster.players[{j}]")),
                    format!(
                        "player {} ({:?}) has no attrs entry; every player carries the hitting block (T-011 universality, no on-demand generation)",
                        p.name,
                        p.id.as_str()
                    ),
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::attr::{ArsenalEntry, HitterAttrs, PitchingAttrs};
    use crate::library::roster::{Bats, Player, Throws};
    use sim::pitch::PitchType;

    fn cid(raw: &str) -> ContentId {
        ContentId::new(raw).unwrap_or_else(|e| panic!("test id {raw:?}: {}", e.message))
    }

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
                kind: PitchType::Fastball,
                velo: 65,
                movement: 55,
                command: 55,
            }],
        }
    }

    fn player(id: &str, primary: Position) -> Player {
        Player {
            id: cid(id),
            name: format!("Player {id}"),
            bats: Bats::Right,
            throws: Throws::Right,
            primary,
            secondary: None,
        }
    }

    fn entry(id: &str, pitching: Option<PitchingAttrs>) -> AttrsEntry {
        AttrsEntry {
            player: cid(id),
            attrs: PlayerAttrs {
                hitting: hitter(50),
                pitching,
            },
        }
    }

    #[test]
    fn full_coverage_set_validates_clean() {
        let roster = Roster {
            players: vec![
                player("p.h1", Position::Shortstop),
                player("p.p1", Position::Pitcher),
            ],
        };
        let entries = vec![entry("p.h1", None), entry("p.p1", Some(pitching()))];
        assert_eq!(AttrsEntry::validate_set(&roster, &entries, ""), Vec::new());
    }

    #[test]
    fn missing_duplicate_orphan_all_refuse() {
        let roster = Roster {
            players: vec![
                player("p.a", Position::Catcher),
                player("p.b", Position::Catcher),
            ],
        };
        let entries = vec![
            entry("p.a", None),
            entry("p.a", None),
            entry("p.gone", None),
        ];
        let errs = AttrsEntry::validate_set(&roster, &entries, "league.teams[0]");
        let paths: Vec<&str> = errs.iter().map(|e| e.path.as_str()).collect();
        assert_eq!(
            paths,
            [
                // duplicate refused at the SECOND claim, base-rooted
                "league.teams[0].attrs[1].player",
                // orphan refused at its entry
                "league.teams[0].attrs[2].player",
                // uncovered player reported at its roster slot
                "league.teams[0].roster.players[1]",
            ],
            "collect-all, one finding each: {errs:?}"
        );
    }

    #[test]
    fn pitcher_without_pitching_block_refuses() {
        let roster = Roster {
            players: vec![player("p.p1", Position::Pitcher)],
        };
        let entries = vec![entry("p.p1", None)];
        let errs = AttrsEntry::validate_set(&roster, &entries, "");
        assert_eq!(errs.len(), 1);
        assert!(
            errs[0].message.contains("no pitching block"),
            "{:?}",
            errs[0]
        );
        assert_eq!(errs[0].path, "attrs[0]");
    }

    #[test]
    fn pitcher_missing_entirely_reports_coverage_not_role_twice() {
        // Exactly one finding for the arm with no attrs object at all:
        // the coverage law speaks; the role law does not pile on.
        let roster = Roster {
            players: vec![player("p.p1", Position::Pitcher)],
        };
        let errs = AttrsEntry::validate_set(&roster, &[], "");
        assert_eq!(errs.len(), 1);
        assert!(errs[0].path.ends_with("roster.players[0]"));
    }

    #[test]
    fn value_findings_ride_under_the_covering_entry() {
        let roster = Roster {
            players: vec![player("p.h1", Position::Catcher)],
        };
        let mut attrs = PlayerAttrs {
            hitting: hitter(50),
            pitching: None,
        };
        attrs.hitting.arm = 101;
        let entries = vec![AttrsEntry {
            player: cid("p.h1"),
            attrs,
        }];
        let errs = AttrsEntry::validate_set(&roster, &entries, "");
        assert_eq!(errs.len(), 1);
        assert_eq!(errs[0].path, "attrs[0].hitting.arm");
    }
}
