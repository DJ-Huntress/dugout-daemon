//! Teams are **standalone library objects**: a club exists whether or
//! not a league pins it (maintainer ruling, 2026-12-22 review — you can
//! author teams first, then select or autogenerate the membership of a
//! league; `team.*.json` files load with no league present). A league
//! holds a *copy* of a team's value (ADR-0017 pin-by-value), never a
//! reference it depends on — so this module knows nothing about
//! leagues, and deleting a league can never orphan a team.

use super::ValidationError;
use super::attrs::AttrsEntry;
use super::ids::ContentId;
use super::roster::Roster;

/// A team: identity, display name, roster, and the attrs array pinned
/// alongside it (T-012 — the join law lives in [`super::attrs`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Team {
    /// Stable library id.
    pub id: ContentId,
    /// Mutable display name — display only; never identity.
    pub name: String,
    /// The roster this team fields (authored order).
    pub roster: Roster,
    /// One attribute object per player, joined by id; full coverage is
    /// load-time law (maintainer ruling 2026-12-30, T-012 grill).
    pub attrs: Vec<AttrsEntry>,
}

impl Team {
    /// Structural validation of the team as one object: names present,
    /// roster rules. (League-scope rules — tier sizes vs a pinned
    /// profile, membership uniqueness — live on [`super::league::League`],
    /// because they are properties of the *league*.)
    #[must_use]
    pub fn validate(&self) -> Vec<ValidationError> {
        let mut out = Vec::new();
        if self.name.trim().is_empty() {
            out.push(ValidationError::new("team.name", "display name is empty"));
        }
        out.extend(self.roster.validate());
        out.extend(self.validate_attrs(""));
        out
    }

    /// The attrs-array law for this team, findings rooted under `base`
    /// ("" standalone, `league.teams[i]` for a pinned copy).
    #[must_use]
    pub fn validate_attrs(&self, base: &str) -> Vec<ValidationError> {
        AttrsEntry::validate_set(&self.roster, &self.attrs, base)
    }
}
