//! The procedural generator (spec 001 §8, T-013 grill 2026-12-31):
//! name pools + position-adequate attribute distributions → a pool of
//! fictional clubs, assembled as ordinary [`League`] content.
//!
//! Postures that are load-bearing, not style:
//!
//! * **Generated content is authored content.** The pool is a `League`
//!   of regular [`Team`] values — it enters every consumer through the
//!   same T-164 loader gauntlet as the demo corpus (persist owns the
//!   write path; the byte round-trip test lives there). No second
//!   content pipeline, no generator-shaped bypass.
//! * **One seed, byte-identical pool.** Every draw runs through the
//!   vendored [`Rng`]/[`derive_seed`] with fixed stream ids, and every
//!   table here is integer-only — no float door, no system entropy,
//!   no `HashMap` (the determinism quarantine, ADR-0020, plus the
//!   same-seed-is-the-same-league property the picker and any future
//!   bisect depend on).
//! * **Flavor, not physics.** Nothing here pretends to be calibrated:
//!   the bands and tendency tables below are *plausibility* authored
//!   to sit inside the demo corpus's 25–85 readability band (no 99s,
//!   no single digits). Realism is T-016's curve tuning, and per the
//!   T-011 review ruling synthesis is the generator's job, not the
//!   curve's.
//! * **Fictional names only** (ADR-0007): every name composes from
//!   the curated pools in [`names`](self::names) — no real player is
//!   reachable, and the pools are prose content a human can audit by
//!   eyeball.

mod names;

use sim::rng::{Rng, derive_seed};

use crate::attr::{ArsenalEntry, HitterAttrs, PitchType, PitchingAttrs, PlayerAttrs};
use crate::library::ValidationError;
use crate::library::ids::ContentId;
use crate::library::league::League;
use crate::library::profile::default_profile;
use crate::library::roster::{Bats, Player, Position, Roster, Throws};
use crate::library::team::Team;

/// Stream-id base for the per-club streams: club *i* draws from
/// `derive_seed(pool_seed, CLUB_STREAM_BASE + i)`. Fixed forever —
/// renumbering these would silently re-roll every pool ever pinned.
const CLUB_STREAM_BASE: u64 = 1_000;
/// Stream id for matchup picks. `pick_matchup` takes its own seed
/// argument, so this only namespaces within that seed.
const PICK_STREAM: u64 = 1;

/// Readability band mirroring the demo corpus (its README: "no 99s,
/// no single digits"). Generated values never leave it.
const BAND_MIN: u8 = 25;
const BAND_MAX: u8 = 85;

/// One roster slot of the fixed club template. The shape mirrors the
/// demo clubs (T-013 grill: "fixed demo-mirror template") — 13
/// players under any degenerate 26/26 profile: two catchers, a corner
/// crew, a middle-infield pair, three outfielders, and a two-man
/// staff. Utilities carry the secondary the demo entries model.
///
/// This is the SHIPPED club shape, not a test fixture: the grill
/// ruled one template and no knobs (size/mix knobs would be a new
/// ruling with a consumer that asks for them).
struct Slot {
    /// Id slug: `p.c07.c1` reads as club 7, catcher 1.
    slug: &'static str,
    primary: Position,
    secondary: Option<Position>,
}

const ROSTER_TEMPLATE: [Slot; 13] = [
    Slot {
        slug: "c1",
        primary: Position::Catcher,
        secondary: None,
    },
    Slot {
        slug: "c2",
        primary: Position::Catcher,
        secondary: None,
    },
    Slot {
        slug: "i1",
        primary: Position::FirstBase,
        secondary: None,
    },
    Slot {
        slug: "i2",
        primary: Position::FirstBase,
        secondary: Some(Position::ThirdBase),
    },
    Slot {
        slug: "2b1",
        primary: Position::SecondBase,
        secondary: None,
    },
    Slot {
        slug: "2b2",
        primary: Position::SecondBase,
        secondary: Some(Position::Shortstop),
    },
    Slot {
        slug: "3b1",
        primary: Position::ThirdBase,
        secondary: None,
    },
    Slot {
        slug: "ss",
        primary: Position::Shortstop,
        secondary: Some(Position::SecondBase),
    },
    Slot {
        slug: "lf",
        primary: Position::LeftField,
        secondary: None,
    },
    Slot {
        slug: "cf",
        primary: Position::CenterField,
        secondary: None,
    },
    Slot {
        slug: "rf",
        primary: Position::RightField,
        secondary: None,
    },
    Slot {
        slug: "p1",
        primary: Position::Pitcher,
        secondary: None,
    },
    Slot {
        slug: "p2",
        primary: Position::Pitcher,
        secondary: None,
    },
];

/// Position-group hitting biases over the hitter base band
/// `40..=74` (before club offset and clamp). Authored, tiny, and
/// deliberately coarse — "position-adequate" is the charter clause;
/// per-scout precision is nobody's job until an importer exists.
struct Bias {
    contact: i16,
    power: i16,
    eye: i16,
    discipline: i16,
    speed: i16,
    baserunning: i16,
    fielding: i16,
    arm: i16,
}

const BIAS_CATCHER: Bias = Bias {
    contact: 2,
    power: 4,
    eye: 4,
    discipline: 6,
    speed: -8,
    baserunning: -6,
    fielding: 8,
    arm: 8,
};
const BIAS_FIRST_BASE: Bias = Bias {
    contact: 2,
    power: 10,
    eye: 0,
    discipline: 0,
    speed: -6,
    baserunning: -4,
    fielding: 2,
    arm: -2,
};
const BIAS_SECOND_BASE: Bias = Bias {
    contact: 6,
    power: -4,
    eye: 6,
    discipline: 6,
    speed: 4,
    baserunning: 6,
    fielding: 6,
    arm: 2,
};
const BIAS_THIRD_BASE: Bias = Bias {
    contact: 0,
    power: 8,
    eye: 0,
    discipline: 0,
    speed: 0,
    baserunning: 0,
    fielding: 4,
    arm: 8,
};
const BIAS_SHORTSTOP: Bias = Bias {
    contact: 2,
    power: -8,
    eye: 2,
    discipline: 2,
    speed: 8,
    baserunning: 8,
    fielding: 8,
    arm: 6,
};
const BIAS_OUTFIELD: Bias = Bias {
    contact: 2,
    power: 2,
    eye: 2,
    discipline: 0,
    speed: 6,
    baserunning: 6,
    fielding: 4,
    arm: 6,
};

/// The never-read arm of [`bias_for`] as DATA, not comment: pitchers
/// draw from their own low hitting band upstream, so no bias value
/// ever reaches them — the zeroed body says so in a form that
/// outlives the comment (PR #43 review, 2027-01-01).
const BIAS_UNUSED: Bias = Bias {
    contact: 0,
    power: 0,
    eye: 0,
    discipline: 0,
    speed: 0,
    baserunning: 0,
    fielding: 0,
    arm: 0,
};

fn bias_for(primary: Position) -> &'static Bias {
    match primary {
        Position::Catcher => &BIAS_CATCHER,
        Position::FirstBase => &BIAS_FIRST_BASE,
        Position::SecondBase => &BIAS_SECOND_BASE,
        Position::ThirdBase => &BIAS_THIRD_BASE,
        Position::Shortstop => &BIAS_SHORTSTOP,
        Position::LeftField | Position::CenterField | Position::RightField => &BIAS_OUTFIELD,
        Position::Pitcher => &BIAS_UNUSED,
    }
}

/// Velo deltas over the pitcher's arm baseline (the T-013 grill's
/// per-variant tendency table). Order tracks the variant enum.
fn velo_delta(kind: PitchType) -> i16 {
    match kind {
        PitchType::FourSeam => 8,
        PitchType::TwoSeam => 4,
        PitchType::Slider => -5,
        PitchType::Curve => -11,
        PitchType::Changeup => -9,
    }
}

/// Movement bands per family (derived grouping — the taxonomy stays
/// variant-level; families are exactly this kind of lens).
fn movement_band(kind: PitchType) -> (u8, u8) {
    match kind.family() {
        sim::pitch::PitchFamily::Fastball => (44, 62),
        sim::pitch::PitchFamily::Breaking => (58, 80),
        sim::pitch::PitchFamily::Offspeed => (44, 64),
    }
}

/// Percent gate for authored hands tendencies. Modulo draws are
/// deterministic flavor gates, not statistical claims — the whole
/// module is plausibility, and the seed is the only distribution
/// anyone downstream depends on.
fn pct(rng: &mut Rng, p: u64) -> bool {
    rng.next_u64() % 100 < p
}

/// Uniform integer draw in `lo..=hi` (inclusive band). Saturating
/// arithmetic makes a mistyped band (lo > hi) a clamped draw instead
/// of an arithmetic panic — table edits fail soft, never loud-by-
/// accident (PR #43 panic-pass micro-guard, 2027-01-01).
fn band(rng: &mut Rng, lo: u8, hi: u8) -> u8 {
    let span = u64::from(hi.saturating_sub(lo)) + 1;
    let off = u8::try_from(rng.next_u64() % span).unwrap_or(BAND_MIN);
    lo.saturating_add(off)
}

/// Draw + shift, clamped to the readability band — the only place
/// values leave the band's arithmetic.
fn drawn(rng: &mut Rng, lo: u8, hi: u8, shift: i16) -> u8 {
    offset_band(band(rng, lo, hi), shift)
}

/// `value + delta` in i16 space, clamped to the readability band.
fn offset_band(value: u8, delta: i16) -> u8 {
    let shifted = i16::from(value) + delta;
    let shifted = u8::try_from(shifted.max(0)).unwrap_or(u8::MAX);
    clamp_band(shifted)
}

fn clamp_band(v: u8) -> u8 {
    v.clamp(BAND_MIN, BAND_MAX)
}

/// Symmetric jitter `-(n)..=n`.
fn jitter(rng: &mut Rng, n: u64) -> i16 {
    let raw = rng.next_u64() % (2 * n + 1);
    i16::try_from(raw).unwrap_or(0) - i16::try_from(n).unwrap_or(0)
}

/// Generate a pool league of `club_count` fictional clubs from
/// `pool_seed`. Same seed + count ⇒ byte-identical pool, forever
/// (stream ids above are frozen law).
///
/// `club_count` is unrestricted here on purpose: the league *format*
/// never caps team count, and tests want tiny pools. The charter's
/// 10–30 range is a `harness pool` CLI convenience (T-013 grill —
/// harness-side only), not a content law. Values below 2 produce a
/// pool no matchup can use; [`pick_matchup`] reports that honestly.
///
/// # Errors
///
/// Collect-all [`ValidationError`]s if the generator produces content
/// violating its own id invariants — a generator bug, never an
/// input-driven path. Errors are returned, not panicked: game-adjacent
/// code does not crash to desktop (PR #43 review ruling, 2027-01-01).
pub fn generate_pool(pool_seed: u64, club_count: usize) -> Result<League, Vec<ValidationError>> {
    // Bounded reserve: the club_count API is open-ended (tests build
    // tiny pools; the CLI clamps to 30), but a wild capacity is a
    // std panic we can't lint — reserve sensibly, let grow handle
    // the rest (panic-pass inventory, 2027-01-01).
    let mut teams = Vec::with_capacity(club_count.min(4096));
    let mut errs = Vec::new();
    let mut used_players: Vec<String> = Vec::new();
    let mut used_clubs: Vec<String> = Vec::new();
    for i in 0..club_count {
        let mut rng = Rng::new(derive_seed(
            pool_seed,
            CLUB_STREAM_BASE + u64::try_from(i).unwrap_or(0),
        ));
        teams.push(generate_club(
            &mut rng,
            i,
            &mut used_players,
            &mut used_clubs,
            &mut errs,
        ));
    }
    // Readable generated ids: the id scheme is generator behavior
    // (ids.rs, maintainer close 2026-12-22), and readable is
    // self-documenting for the artifacts a human inspects.
    let id = cid_at("lg.gen.pool", "league.id", &mut errs);
    if errs.is_empty() {
        Ok(League {
            id,
            name: "Generated Pool League".to_owned(),
            profile: default_profile(),
            teams,
        })
    } else {
        Err(errs)
    }
}

/// Deterministically pick `(away, home)` from a pool, or `None` if it
/// has fewer than two teams. Same `(pool, pick_seed)` ⇒ same pairing;
/// the pair is always two distinct clubs (the offset trick never
/// revisits `away`).
///
/// This IS the shipped random-matchup picker (spec §8's charter verb,
/// exposed as `harness matchup`). A season SCHEDULE is league-ops —
/// league state with its own legality (balance, rest, venues),
/// tape-logged like every league command (ADR-0009) — and would be a
/// separate consumer of pools, not a successor to this function.
#[must_use]
pub fn pick_matchup(pool: &League, pick_seed: u64) -> Option<(usize, usize)> {
    let n = u64::try_from(pool.teams.len()).unwrap_or(0);
    if n < 2 {
        return None;
    }
    let mut rng = Rng::new(derive_seed(pick_seed, PICK_STREAM));
    let away = usize::try_from(rng.next_u64() % n).unwrap_or(0);
    // +1 + (n-1)-wide draw: home is never away, and every other club
    // stays reachable — no reroll loop, no modulo bias asymmetry.
    let home =
        usize::try_from((u64::try_from(away).unwrap_or(0) + 1 + rng.next_u64() % (n - 1)) % n)
            .unwrap_or(0);
    Some((away, home))
}

fn generate_club(
    rng: &mut Rng,
    index: usize,
    used_players: &mut Vec<String>,
    used_clubs: &mut Vec<String>,
    errs: &mut Vec<ValidationError>,
) -> Team {
    // Club identity comes first so name order never shifts player
    // draws (the stream is positional like every tape).
    let club_name = names::pick_club_name(rng, used_clubs);
    // One strength offset per club: whole roster rides it, so clubs
    // feel like clubs — stacked or thin, never evenly gray.
    let club_offset = jitter(rng, 8);
    let mut players = Vec::with_capacity(ROSTER_TEMPLATE.len());
    for slot in &ROSTER_TEMPLATE {
        players.push(generate_player(
            rng,
            index,
            slot,
            club_offset,
            used_players,
            errs,
        ));
    }
    Team {
        id: cid_at(
            &format!("t.c{index:02}"),
            &format!("teams[{index}].id"),
            errs,
        ),
        name: club_name,
        roster: Roster { players },
    }
}

fn generate_player(
    rng: &mut Rng,
    club: usize,
    slot: &Slot,
    club_offset: i16,
    used_players: &mut Vec<String>,
    errs: &mut Vec<ValidationError>,
) -> Player {
    let is_pitcher = slot.primary == Position::Pitcher;
    let (bats, throws) = draw_hands(rng, slot.primary);
    let hitting = if is_pitcher {
        // The universal block, pitched low because the player is a
        // pitcher (demo README doctrine: honest numbers, not filler —
        // the no-DH game must find a drawable bat).
        HitterAttrs {
            contact: drawn(rng, 30, 58, club_offset / 2),
            power: drawn(rng, 25, 50, club_offset / 2),
            eye: drawn(rng, 28, 55, club_offset / 2),
            discipline: drawn(rng, 30, 55, club_offset / 2),
            speed: drawn(rng, 30, 55, club_offset / 2),
            baserunning: drawn(rng, 30, 55, club_offset / 2),
            fielding: drawn(rng, 35, 60, club_offset / 2),
            arm: drawn(rng, 40, 65, club_offset / 2),
        }
    } else {
        let b = bias_for(slot.primary);
        HitterAttrs {
            contact: drawn(rng, 40, 74, b.contact + club_offset),
            power: drawn(rng, 40, 74, b.power + club_offset),
            eye: drawn(rng, 40, 74, b.eye + club_offset),
            discipline: drawn(rng, 40, 74, b.discipline + club_offset),
            speed: drawn(rng, 40, 74, b.speed + club_offset),
            baserunning: drawn(rng, 40, 74, b.baserunning + club_offset),
            fielding: drawn(rng, 40, 74, b.fielding + club_offset),
            arm: drawn(rng, 40, 74, b.arm + club_offset),
        }
    };
    Player {
        id: cid_at(
            &format!("p.c{club:02}.{}", slot.slug),
            &format!("teams[{club}].players.{}", slot.slug),
            errs,
        ),
        name: names::pick_player_name(rng, used_players),
        bats,
        throws,
        primary: slot.primary,
        secondary: slot.secondary,
        attrs: PlayerAttrs {
            hitting,
            pitching: is_pitcher.then(|| generate_pitching(rng, club_offset)),
        },
    }
}

fn generate_pitching(rng: &mut Rng, club_offset: i16) -> PitchingAttrs {
    let command = drawn(rng, 42, 78, club_offset);
    let stamina = band(rng, 40, 78);
    let pickoff = band(rng, 35, 70);
    // One entry per family, the variant rolled within family (T-013
    // grill): the §7 default order, taxonomy edition. An offspeed
    // slot has one candidate today — the roll is here so appending a
    // changeup sibling never requires code here to change.
    let fb = if pct(rng, 50) {
        PitchType::FourSeam
    } else {
        PitchType::TwoSeam
    };
    let br = if pct(rng, 50) {
        PitchType::Slider
    } else {
        PitchType::Curve
    };
    let os = PitchType::Changeup;
    let velo_base = band(rng, 46, 70);
    let mut entries = Vec::with_capacity(3);
    for kind in [fb, br, os] {
        let (mlo, mhi) = movement_band(kind);
        entries.push(ArsenalEntry {
            kind,
            velo: offset_band(velo_base, velo_delta(kind)),
            movement: band(rng, mlo, mhi),
            command: offset_band(command, jitter(rng, 8)),
        });
    }
    PitchingAttrs {
        command,
        stamina,
        pickoff,
        arsenal: entries,
    }
}

/// Authored hands tendencies (the T-013 grill's per-position table,
/// loose real-baseball shares rounded for flavor).
fn draw_hands(rng: &mut Rng, primary: Position) -> (Bats, Throws) {
    let switch_pct = match primary {
        Position::Catcher => 1,
        Position::Pitcher => 0,
        _ => 8,
    };
    let left_bat_pct = match primary {
        Position::Catcher => 18,
        Position::Pitcher => 22,
        _ => 26,
    };
    let roll = rng.next_u64() % 100;
    let bats = if roll < switch_pct {
        Bats::Switch
    } else if roll < switch_pct + left_bat_pct {
        Bats::Left
    } else {
        Bats::Right
    };
    let left_throw_pct = match primary {
        Position::Pitcher => 28,
        Position::Catcher => 8,
        Position::Shortstop => 14,
        _ => 12,
    };
    let throws = if pct(rng, left_throw_pct) {
        Throws::Left
    } else {
        Throws::Right
    };
    (bats, throws)
}

/// [`ContentId`] for a generator-built string, collect-all style: an
/// illegal id is a generator bug (the strings come from static
/// template slugs), and it gets REPORTED like every other violation —
/// plus the declaration-legal placeholder (ids.rs owns the rules), so
/// collection continues with no panic on the library surface
/// (PR #43 review ruling, 2027-01-01).
fn cid_at(raw: &str, path: &str, errs: &mut Vec<ValidationError>) -> ContentId {
    match ContentId::new(raw) {
        Ok(id) => id,
        Err(e) => {
            errs.push(ValidationError::new(
                path.to_owned(),
                format!("generated id {raw:?} is not legal: {}", e.message),
            ));
            ContentId::error_placeholder()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::pitch::PitchFamily;

    /// Test helper: the generator may never self-refuse; if it does,
    /// the errors are the failure report.
    fn pool(seed: u64, clubs: usize) -> League {
        match generate_pool(seed, clubs) {
            Ok(p) => p,
            Err(e) => panic!("generator self-refused (seed {seed}, {clubs} clubs): {e:?}"),
        }
    }

    #[test]
    fn same_seed_same_pool_forever() {
        // The property the picker, the batch harness, and every
        // future bisect stand on.
        assert_eq!(
            pool(0xBEEF, 12),
            pool(0xBEEF, 12),
            "same seed must rebuild the identical pool"
        );
        assert_ne!(
            pool(0xBEEF, 12).teams[0],
            pool(0xCAFE, 12).teams[0],
            "different seeds must not replay the same club"
        );
    }

    #[test]
    fn pool_validates_through_the_model_gauntlet() {
        for count in [2, 12] {
            match generate_pool(7, count) {
                Ok(pool) => assert_eq!(pool.validate(), Vec::new(), "seed 7 count {count}"),
                Err(e) => panic!("seed 7 count {count} self-refused: {e:?}"),
            }
        }
    }

    #[test]
    fn template_shape_holds_for_every_club() {
        let pool = pool(42, 6);
        assert_eq!(pool.teams.len(), 6);
        for team in &pool.teams {
            assert_eq!(team.roster.players.len(), 13, "{}", team.name);
            let count = |pos: Position| {
                team.roster
                    .players
                    .iter()
                    .filter(|p| p.primary == pos)
                    .count()
            };
            assert_eq!(count(Position::Catcher), 2);
            assert_eq!(count(Position::FirstBase), 2);
            assert_eq!(count(Position::SecondBase), 2);
            assert_eq!(count(Position::ThirdBase), 1);
            assert_eq!(count(Position::Shortstop), 1);
            assert_eq!(count(Position::LeftField), 1);
            assert_eq!(count(Position::CenterField), 1);
            assert_eq!(count(Position::RightField), 1);
            assert_eq!(count(Position::Pitcher), 2);
            // Pitchers-only, demo-ruling mirror: blocks exactly on the staff.
            for p in &team.roster.players {
                assert_eq!(
                    p.attrs.pitching.is_some(),
                    p.primary == Position::Pitcher,
                    "{}: pitching honesty",
                    p.name
                );
            }
        }
    }

    #[test]
    fn arsenals_obey_variant_law() {
        let pool = pool(99, 10);
        let mut saw_four_seam = false;
        let mut saw_two_seam = false;
        let mut saw_slider = false;
        let mut saw_curve = false;
        for team in &pool.teams {
            for p in &team.roster.players {
                let Some(pitching) = &p.attrs.pitching else {
                    continue;
                };
                assert_eq!(pitching.arsenal.len(), 3);
                let mut fams: Vec<PitchFamily> =
                    pitching.arsenal.iter().map(|e| e.kind.family()).collect();
                fams.sort_by_key(|f| format!("{f:?}"));
                assert_eq!(
                    fams,
                    [
                        PitchFamily::Breaking,
                        PitchFamily::Fastball,
                        PitchFamily::Offspeed
                    ],
                    "one entry per family, never two of one kind"
                );
                // The dup law holds by construction across all clubs.
                assert_eq!(pitching.validate("p.pitching"), Vec::new());
                for e in &pitching.arsenal {
                    match e.kind {
                        PitchType::FourSeam => saw_four_seam = true,
                        PitchType::TwoSeam => saw_two_seam = true,
                        PitchType::Slider => saw_slider = true,
                        PitchType::Curve => saw_curve = true,
                        PitchType::Changeup => {}
                    }
                    assert!((BAND_MIN..=BAND_MAX).contains(&e.velo), "velo {}", e.velo);
                    assert!((BAND_MIN..=BAND_MAX).contains(&e.movement));
                    assert!((BAND_MIN..=BAND_MAX).contains(&e.command));
                }
            }
        }
        // The within-family roll actually rolls (10 staffs × 2 rolls).
        assert!(
            saw_four_seam && saw_two_seam,
            "fastball family never varied"
        );
        assert!(saw_slider && saw_curve, "breaking family never varied");
    }

    #[test]
    fn every_generated_value_sits_in_the_readability_band() {
        let pool = pool(5, 8);
        for team in &pool.teams {
            for p in &team.roster.players {
                let h = &p.attrs.hitting;
                for v in [
                    h.contact,
                    h.power,
                    h.eye,
                    h.discipline,
                    h.speed,
                    h.baserunning,
                    h.fielding,
                    h.arm,
                ] {
                    assert!((BAND_MIN..=BAND_MAX).contains(&v), "{}: {v}", p.name);
                }
                if let Some(pi) = &p.attrs.pitching {
                    for v in [pi.command, pi.stamina, pi.pickoff] {
                        assert!((BAND_MIN..=BAND_MAX).contains(&v), "{}: {v}", p.name);
                    }
                }
            }
        }
    }

    #[test]
    fn names_are_unique_pool_wide() {
        let pool = pool(31, 30); // charter max: 390 players
        let mut seen: Vec<&str> = Vec::new();
        for team in &pool.teams {
            assert!(
                !seen.contains(&team.name.as_str()),
                "club name reused: {}",
                team.name
            );
            seen.push(&team.name);
            for p in &team.roster.players {
                assert!(
                    p.name.chars().any(|c| !c.is_whitespace()),
                    "blank generated name"
                );
                assert!(!seen.contains(&p.name.as_str()), "name reused: {}", p.name);
                seen.push(&p.name);
            }
        }
    }

    #[test]
    fn pick_matchup_is_deterministic_legal_and_symmetric() {
        let pool = pool(1234, 12);
        let once = pick_matchup(&pool, 77);
        assert_eq!(
            once,
            pick_matchup(&pool, 77),
            "same pick seed, same matchup"
        );
        let Some((a, h)) = once else {
            panic!("12-team pool must pair")
        };
        assert_ne!(a, h);
        let mut saw_ahead_12 = false;
        for seed in 0..40 {
            let Some((a, h)) = pick_matchup(&pool, seed) else {
                panic!("seed {seed} must pair")
            };
            assert_ne!(a, h, "seed {seed}");
            assert!(a < 12 && h < 12);
            if a > h {
                saw_ahead_12 = true;
            }
        }
        assert!(saw_ahead_12, "away/home must actually vary across seeds");
        assert_eq!(pick_matchup(&pool, 77), once, "sweep changed nothing");
    }

    #[test]
    fn pick_matchup_refuses_unpairable_pools() {
        assert_eq!(pick_matchup(&pool(1, 1), 2), None);
        assert_eq!(pick_matchup(&pool(1, 0), 2), None);
    }

    #[test]
    fn band_and_jitter_helpers_stay_honest() {
        let mut rng = Rng::new(0);
        for _ in 0..500 {
            let v = band(&mut rng, 40, 74);
            assert!((40..=74).contains(&v));
            let j = jitter(&mut rng, 8);
            assert!((-8..=8).contains(&j));
        }
    }
}
