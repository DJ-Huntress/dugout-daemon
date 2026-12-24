//! Game setup: the locked lineup contract a game is born from (spec 001
//! §6, ADR-0024: game-day roster is first-class in game setup and the
//! tape from day one).
//!
//! Identity note: players are [`PlayerRef`]s — opaque `u16` handles
//! assigned by the caller. The sim never sees library ids: `content`
//! depends on `sim` (the Tuning Hash), so the dependency arrow must stay
//! one-way (the determinism quarantine, ADR-0029, also forbids pulling
//! serde-flavored content types into the sim tree). An adapter on the
//! content side maps `ContentId -> PlayerRef` when the harness wires a
//! league to a game; that seam is T-012/T-014 era, not here.
//!
//! # Substitution model: slot inheritance
//!
//! A substitution moves one player's *slots* to a fresh game-day player:
//! batting slot and/or defensive post they held. This single rule yields
//! relief pitching (DH mode: defense only; no-DH: batting slot too),
//! pinch hits, and pinch runs (a runner on base may be replaced — the
//! substitute takes the base as well). Richer DH bookkeeping
//! (forfeiture, re-entry, DH-to-field) is out of contract and simply
//! unrepresentable here — the rules arc's door, not a silent wall.

use super::state::Field;

/// Opaque player handle within one game. The caller owns the mapping to
/// library ids; the byte wall only ever hashes these numbers, so wire
/// churn in the content crate can never move a checkpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct PlayerRef(pub u16);

/// One team's locked setup: who is available, the nine in batting order,
/// and the nine on defense.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamSetup {
    /// Game-day roster: every player who may take the field or a batting
    /// slot at any point of the game (ADR-0024 strict containment).
    pub game_day: Vec<PlayerRef>,
    /// Batting order, slots 0..=8.
    pub batting: [PlayerRef; 9],
    /// Defense, indexed by [`Field::index`] — complete by construction.
    pub defense: [PlayerRef; 9],
}

/// The whole matchup, validated against itself. Rules-level legality
/// (roster-size caps, declared knobs) is the profile's job at library
/// load; the machine re-checks only what it *consumes*: the DH/pitcher
/// relationship, containment, and that regulation innings is playable.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameSetup {
    /// Innings before extras (implemented knob — this machine reads it).
    pub regulation_innings: u8,
    /// Designated-hitter ruleset (implemented knob — this machine
    /// reads it; naming per ADR-0031, T-007 legality).
    pub designated_hitter: bool,
    /// Visitor.
    pub away: TeamSetup,
    /// Host.
    pub home: TeamSetup,
}

/// One setup-legality finding: author-facing path + message, the same
/// collect-all shape the content loader uses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetupProblem {
    /// Location rooted at the side, e.g. `away.batting[3]`.
    pub path: String,
    /// What is wrong and which rule says so.
    pub message: String,
}

impl SetupProblem {
    fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }
}

impl GameSetup {
    /// Collect **every** legality problem, never just the first (loader
    /// doctrine: authors deserve the full picture in one pass).
    #[must_use]
    pub fn validate(&self) -> Vec<SetupProblem> {
        let mut out = Vec::new();
        if self.regulation_innings == 0 {
            out.push(SetupProblem::new(
                "regulation_innings",
                "a game needs at least one regulation inning; zero is not a game",
            ));
        }
        self.validate_side(TeamIndexLite::Away, &self.away, &mut out);
        self.validate_side(TeamIndexLite::Home, &self.home, &mut out);
        out
    }

    fn validate_side(&self, side: TeamIndexLite, t: &TeamSetup, out: &mut Vec<SetupProblem>) {
        let who = side.as_str();
        // Game-day roster: non-empty, unique.
        if t.game_day.is_empty() {
            out.push(SetupProblem::new(
                format!("{who}.game_day"),
                "a game-day roster cannot be empty; nine players must field a defense",
            ));
        }
        let mut seen: Vec<PlayerRef> = Vec::with_capacity(t.game_day.len());
        for (i, p) in t.game_day.iter().copied().enumerate() {
            if seen.contains(&p) {
                out.push(SetupProblem::new(
                    format!("{who}.game_day[{i}]"),
                    format!("player {} repeats in the game-day roster", p.0),
                ));
            }
            seen.push(p);
        }
        // Batting order: nine distinct players.
        for (i, p) in t.batting.iter().copied().enumerate() {
            if t.batting[..i].contains(&p) {
                out.push(SetupProblem::new(
                    format!("{who}.batting[{i}]"),
                    format!("player {} bats twice; the nine must be distinct", p.0),
                ));
            }
        }
        // Defense: nine distinct players (array is position-complete).
        for (i, p) in t.defense.iter().copied().enumerate() {
            if t.defense[..i].contains(&p) {
                out.push(SetupProblem::new(
                    format!("{who}.defense[{}]", Field::ALL[i].as_str()),
                    format!(
                        "player {} fields two positions; defense must be nine distinct",
                        p.0
                    ),
                ));
            }
        }
        // Containment: both units draw only from the game-day roster.
        for (i, p) in t.batting.iter().copied().enumerate() {
            if !t.game_day.contains(&p) {
                out.push(SetupProblem::new(
                    format!("{who}.batting[{i}]"),
                    format!(
                        "player {} is not on the game-day roster; strict containment (ADR-0024)",
                        p.0
                    ),
                ));
            }
        }
        for (i, p) in t.defense.iter().copied().enumerate() {
            if !t.game_day.contains(&p) {
                out.push(SetupProblem::new(
                    format!("{who}.defense[{}]", Field::ALL[i].as_str()),
                    format!(
                        "player {} is not on the game-day roster; strict containment (ADR-0024)",
                        p.0
                    ),
                ));
            }
        }
        // The DH/pitcher relationship (implemented knob semantics).
        let pitcher = t.defense[Field::Pitcher.index()];
        let pitcher_bats = t.batting.contains(&pitcher);
        if self.designated_hitter {
            if pitcher_bats {
                out.push(SetupProblem::new(
                    format!("{who}.batting"),
                    format!(
                        "pitcher {} appears in the batting order while designated_hitter is on; \
                         the DH bats in the pitcher's place",
                        pitcher.0
                    ),
                ));
            }
            if t.game_day.len() < 10 {
                out.push(SetupProblem::new(
                    format!("{who}.game_day"),
                    format!(
                        "universal DH needs ten bodies on game day (nine on defense, the DH \
                         batting for the pitcher); roster has {}",
                        t.game_day.len()
                    ),
                ));
            }
        } else if !pitcher_bats {
            out.push(SetupProblem::new(
                format!("{who}.batting"),
                format!(
                    "pitcher {} is absent from the batting order while designated_hitter is off; \
                     without a DH the pitcher is the ninth batter",
                    pitcher.0
                ),
            ));
        }
    }
}

/// Internal side tag for building author-facing paths before a
/// [`GameState`] exists.
#[derive(Debug, Clone, Copy)]
enum TeamIndexLite {
    Away,
    Home,
}

impl TeamIndexLite {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Away => "away",
            Self::Home => "home",
        }
    }
}
