//! The batch verb (T-014): `harness batch <pool-seed> [clubs] [games]
//! [--preset <file>]`. One number reproduces a whole batch: the pool
//! seed generates clubs, picks each game's matchup, and derives each
//! game's own seed (`derive_seed` — the established stream law;
//! HISTORY "T-014 grill").
//!
//! The wall law, restated so the code cannot drift from it: every
//! game round-trips through its bytes — `encode → decode → compare →
//! aggregate-from-decoded` — and the bytes are then discarded
//! (storage is T-025's). Aggregates from undecoded memory would let a
//! codec bug reach the box-score era unopposed.

use crate::render_errs;
use crate::stats::{Tally, fold_game};
use crate::wire;
use content::library::profile::RulesProfile;
use content::library::roster::Position;
use content::library::team::Team;
use content::tuning::{TuningInputs, tuning_hash};
use persist::game_record::{GameRecord, Winner, decode, encode};
use persist::preset::{Band, CalibrationPreset, Metric};
use sim::game::{GameSetup, PlayerRef, Status, TeamSetup};
use sim::headless;
use sim::rng::derive_seed;
use std::io::Write;

/// Stream-id base for batch game seeds (a numeric echo of T-014,
/// distinct from every other consumer's ids, per the seed law).
pub const BATCH_GAME_STREAM_BASE: u64 = 0x0140;
/// Default game count (a real batch; the CLI is where size lives).
pub const DEFAULT_GAMES: usize = 200;
/// Hard ceiling — a batch is a tool run, not a service (refuse, with
/// a message, rather than launch an unbounded loop).
pub const MAX_GAMES: usize = 20_000;
/// Runaway guard handed to the driver, per game.
const MAX_PITCHES_PER_GAME: u32 = 2_000_000;
/// Ref base for the home side (the batch's own lineup law; away
/// refs start at 0 — mirrors the established fixture spacing).
const HOME_REF_BASE: u16 = 100;

/// Why a batch stopped. Every stop is a report, never a crash.
#[derive(Debug)]
pub struct BatchFailure(pub String);

/// Lowercase hex nibbles (digest rendering without `format!`).
const HEX: &[u8; 16] = b"0123456789abcdef";

/// Run N games from one pool seed into `out` (stdout at the CLI, a
/// sink in tests) and return the aggregate tally. A codec
/// round-trip mismatch or a non-final game is a hard stop.
///
/// # Errors
///
/// [`BatchFailure`] naming the game and reason (degenerate pool,
/// setup refusal, driver stop, round-trip mismatch).
pub fn run_batch<W: Write>(
    out: &mut W,
    pool_seed: u64,
    clubs: usize,
    games: usize,
    preset: &CalibrationPreset,
    placeholder_preset: bool,
) -> Result<Tally, BatchFailure> {
    let report = |s: &str| BatchFailure(s.to_owned());
    let pool = content::generator::generate_pool(pool_seed, clubs)
        .map_err(|e| report(&format!("pool generation refused: {e:?}")))?;
    // Generated content is authored content: the bytes go through
    // the SAME loader the app will use (T-013 doctrine — one
    // gauntlet; a round-trip loss here stops the batch).
    let json = persist::library::league_to_json(&pool)
        .map_err(|e| report(&format!("pool serialize refused: {e:?}")))?;
    let league = persist::library::load_league_text(&json)
        .map_err(|e| report(&format!("pool bytes refused by the loader: {e:?}")))?;
    if league.teams.len() < 2 {
        return Err(report("degenerate pool: fewer than two clubs"));
    }
    let tuning = tuning_hash(&TuningInputs::v1_baseline());
    let mut tuning_bytes = [0u8; 32];
    tuning_bytes.copy_from_slice(tuning.as_bytes());

    writeln!(
        out,
        "BATCH pool_seed={pool_seed} clubs={} games={games} preset={}{}",
        league.teams.len(),
        preset.name,
        if placeholder_preset {
            " (PLACEHOLDER bands — red until T-015)"
        } else {
            ""
        }
    )
    .map_err(|e| report(&format!("stdout write failed: {e}")))?;

    let mut tally = Tally::default();
    for g in 0..games {
        let game_seed = derive_seed(pool_seed, BATCH_GAME_STREAM_BASE + g as u64);
        let (away_i, home_i) = content::generator::pick_matchup(&league, game_seed)
            .ok_or_else(|| report(&format!("game {g}: pool cannot pair")))?;
        let setup = lineup_law(
            &league.teams[away_i],
            &league.teams[home_i],
            &league.profile,
        )
        .map_err(|why| report(&format!("game {g}: {why}")))?;
        let game = headless::play_game(&setup, game_seed, MAX_PITCHES_PER_GAME)
            .map_err(|e| report(&format!("game {g}: {e}")))?;
        let winner = match game.status {
            Status::Final { result } => wire::winner(result),
            Status::Live => {
                return Err(report(&format!(
                    "game {g}: driver returned a live game (producer bug)"
                )));
            }
        };
        let record = GameRecord {
            seed: game_seed,
            tuning_hash: tuning_bytes,
            away_id: league.teams[away_i].id.clone(),
            home_id: league.teams[home_i].id.clone(),
            regulation_innings: league.profile.regulation_innings,
            final_inning: game.inning,
            away_runs: game.away_runs,
            home_runs: game.home_runs,
            winner,
            pitches: game.trail.iter().map(wire::pitch_record).collect(),
        };
        // The wall: bytes out, bytes in, identity proven, aggregates
        // from the decoded side only.
        let bytes = encode(&record).map_err(|e| report(&format!("game {g}: encode: {e}")))?;
        let decoded = decode(&bytes).map_err(|e| report(&format!("game {g}: decode: {e}")))?;
        if decoded != record {
            return Err(report(&format!(
                "game {g}: codec round-trip divergence (decode(encode(x)) != x)"
            )));
        }
        let digest = sim::hash::sha256(&bytes);
        let digest_hex: String = digest
            .iter()
            .flat_map(|b| [HEX[usize::from(b >> 4)], HEX[usize::from(b & 0x0F)]])
            .map(char::from)
            .collect();
        fold_game(&decoded, &mut tally);
        let winner_tag = match winner {
            Winner::Away => "AWAY",
            Winner::Home => "HOME",
            Winner::Tie => "TIE",
        };
        writeln!(
            out,
            "GAME g={g} seed={game_seed} away={} home={} winner={winner_tag} inning={} pitches={} runs={}-{} tape={digest_hex}",
            league.teams[away_i].name,
            league.teams[home_i].name,
            game.inning,
            game.pitches,
            game.away_runs,
            game.home_runs,
        )
        .map_err(|e| report(&format!("stdout write failed: {e}")))?;
    }
    write_summary(out, &tally, preset).map_err(|e| report(&format!("stdout write failed: {e}")))?;
    Ok(tally)
}

/// Print the §9 aggregates and the preset verdict; returns whether
/// every band held (the CLI's exit-code source).
///
/// # Errors
///
/// I/O failure from the sink.
pub fn write_summary<W: Write>(
    out: &mut W,
    tally: &Tally,
    preset: &CalibrationPreset,
) -> std::io::Result<bool> {
    for m in Metric::ALL {
        writeln!(out, "AGG {}={:.6}", m.key(), tally.metric(m))?;
    }
    let mut green = true;
    for m in Metric::ALL {
        let v = tally.metric(m);
        let band = preset.band(m);
        let held = band.contains(v);
        green &= held;
        writeln!(
            out,
            "CHECK {} actual={:.6} band=[{:.6}, {:.6}] {}",
            m.key(),
            v,
            band.lo,
            band.hi,
            if held { "PASS" } else { "RED" }
        )?;
    }
    writeln!(out, "RESULT {}", if green { "GREEN" } else { "RED" })?;
    Ok(green)
}

/// The batch's lineup law (harness-side until Manager AI owns
/// lineups, T-018): refs are roster indices, home offset by
/// [`HOME_REF_BASE`]; the first `Position::Pitcher` primary takes the
/// mound; batters are the first eight non-pitchers, with the pitcher
/// batting ninth when the profile has no DH (the T-010 fixture
/// spacing, generalized). A club the generator can produce always
/// satisfies this; a hand-authored club that cannot is a refusal,
/// never an invented lineup.
fn lineup_law(away: &Team, home: &Team, profile: &RulesProfile) -> Result<GameSetup, String> {
    let side = |team: &Team, base: u16| -> Result<TeamSetup, String> {
        let idx = |i: usize| {
            u16::try_from(i)
                .ok()
                .and_then(|n| base.checked_add(n))
                .map(PlayerRef)
                .ok_or_else(|| format!("player index {i} exceeds ref space"))
        };
        let n = team.roster.players.len();
        let pitcher = team
            .roster
            .players
            .iter()
            .position(|p| p.primary == Position::Pitcher)
            .ok_or_else(|| format!("club {:?} fields no pitcher", team.name))?;
        let nonp: Vec<usize> = (0..n)
            .filter(|&i| i != pitcher)
            .filter(|&i| team.roster.players[i].primary != Position::Pitcher)
            .collect();
        if nonp.len() < 9 {
            return Err(format!(
                "club {:?} has {} non-pitchers; the batch lineup law needs 9",
                team.name,
                nonp.len()
            ));
        }
        let batting: Vec<PlayerRef> = if profile.designated_hitter {
            nonp[..9]
                .iter()
                .map(|&i| idx(i))
                .collect::<Result<_, _>>()?
        } else {
            let mut b: Vec<PlayerRef> = nonp[..8]
                .iter()
                .map(|&i| idx(i))
                .collect::<Result<_, _>>()?;
            b.push(idx(pitcher)?);
            b
        };
        let mut defense: Vec<PlayerRef> = nonp[..8]
            .iter()
            .map(|&i| idx(i))
            .collect::<Result<_, _>>()?;
        defense.insert(0, idx(pitcher)?); // Field::Pitcher is index 0
        // Length is structural (built from the two fixed slices
        // above). If that law ever drifts it must fail LOUD, naming
        // itself, and stop the batch — a reported refusal, never a
        // silent substitute and never a panic (review ruling
        // 2027-01-02: unreachable by design, loud if reachable).
        let batting: [PlayerRef; 9] = batting
            .try_into()
            .map_err(|_| "internal drift: batting order built to != 9".to_owned())?;
        let defense: [PlayerRef; 9] = defense
            .try_into()
            .map_err(|_| "internal drift: defensive alignment built to != 9".to_owned())?;
        let game_day = (0..n).map(idx).collect::<Result<Vec<_>, _>>()?;
        Ok(TeamSetup {
            game_day,
            batting,
            defense,
        })
    };
    Ok(GameSetup {
        regulation_innings: profile.regulation_innings,
        designated_hitter: profile.designated_hitter,
        away: side(away, 0)?,
        home: side(home, HOME_REF_BASE)?,
    })
}

/// The dev-placeholder preset (T-014 ships the mechanism; T-015
/// supplies modern-MLB numbers — the runs band is deliberately
/// impossible, so RED is the honest default until the data lands,
/// and every batch run says so out loud).
#[must_use]
pub fn placeholder_preset() -> CalibrationPreset {
    // Hand-built (not JSON-parsed) so the binary carries no parse at
    // startup; the shape is exactly the data path T-015 will ship
    // (pinned by test — schema agreement, not two dialects).
    CalibrationPreset {
        name: "dev-placeholder".to_owned(),
        bands: [
            Band { lo: 0.0, hi: 0.0 },
            Band { lo: 0.1, hi: 0.2 },
            Band { lo: 0.1, hi: 0.2 },
            Band { lo: 0.1, hi: 0.2 },
            Band { lo: 0.0, hi: 1.0 },
            Band { lo: 0.0, hi: 1.0 },
            Band { lo: 0.0, hi: 1.0 },
            Band { lo: 0.0, hi: 1.0 },
        ],
    }
}

/// The `batch` verb body (main.rs owns argv; this owns the run).
/// The preset path is `&Path` end to end — the filesystem never
/// sees a lossily-decoded string (main's argv law; review
/// 5121205850).
pub fn batch_verb(
    seed: u64,
    clubs: usize,
    games: usize,
    preset_path: Option<&std::path::Path>,
) -> std::process::ExitCode {
    use std::process::ExitCode;
    let (preset, is_placeholder) = match preset_path {
        None => (placeholder_preset(), true),
        Some(path) => match std::fs::read_to_string(path) {
            Err(e) => {
                eprintln!("harness: preset file {} unreadable: {e}", path.display());
                return ExitCode::FAILURE;
            }
            Ok(text) => match persist::preset::preset_from_json(&text) {
                Ok(p) => (p, false),
                Err(errs) => {
                    eprintln!("harness: preset refused: {}", render_errs(&errs));
                    return ExitCode::FAILURE;
                }
            },
        },
    };
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    match run_batch(&mut out, seed, clubs, games, &preset, is_placeholder) {
        Ok(tally) => {
            let _ = tally;
            // Exit reflects the preset verdict, printed by
            // write_summary; re-derive green here to keep the exit
            // code and the report from ever disagreeing.
            let green = Metric::ALL
                .iter()
                .all(|m| preset.band(*m).contains(tally.metric(*m)));
            if green {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Err(f) => {
            eprintln!("harness: batch refused: {}", f.0);
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The slim CI wall (T-014 grill): a reduced fixed batch runs in
    /// the normal nextest pass — every game Final, codec round-trip
    /// asserted inside `run_batch`, and the WHOLE report byte-
    /// identical across two in-process runs (the tape digests in the
    /// lines make this a real determinism witness; the nightly
    /// proposal extends it across processes).
    #[test]
    fn slim_batch_is_deterministic_and_round_trips() {
        let preset = placeholder_preset();
        let mut a: Vec<u8> = Vec::new();
        let mut b: Vec<u8> = Vec::new();
        let ta = run_batch(&mut a, 7, 10, 8, &preset, true)
            .unwrap_or_else(|e| panic!("slim batch refused: {}", e.0));
        let tb = run_batch(&mut b, 7, 10, 8, &preset, true)
            .unwrap_or_else(|e| panic!("slim batch refused: {}", e.0));
        assert_eq!(a, b, "batch report diverged across runs");
        assert_eq!(ta, tb);
        assert_eq!(ta.games, 8);
        let report = String::from_utf8(a).unwrap_or_else(|_| panic!("report is UTF-8"));
        assert_eq!(report.matches("\nGAME ").count(), 8, "one line per game");
        for m in Metric::ALL {
            let v = ta.metric(m);
            assert!(v.is_finite(), "{} not finite", m.key());
        }
        assert!(ta.pa > 0, "eight games produce plate appearances");
        assert!(
            report.contains("RESULT RED"),
            "placeholder bands are honestly red"
        );
    }

    #[test]
    fn game_seed_law_is_stable_and_distinct() {
        let seeds: Vec<u64> = (0..5)
            .map(|g| derive_seed(99, BATCH_GAME_STREAM_BASE + g))
            .collect();
        let mut seen = seeds.clone();
        seen.sort_unstable();
        seen.dedup();
        assert_eq!(seen.len(), 5, "one seed per game, no collisions");
        assert_eq!(
            seeds[0],
            derive_seed(99, BATCH_GAME_STREAM_BASE),
            "the law is a pure function"
        );
    }

    #[test]
    fn placeholder_preset_is_parseable_shape() {
        // Whatever the batch hand-builds must survive the data path
        // T-015 will use (schema agreement, not two dialects).
        let p = placeholder_preset();
        let json = persist::preset::preset_to_json(&p).unwrap_or_else(|e| panic!("{e:?}"));
        let back = persist::preset::preset_from_json(&json).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(back.bands[..], p.bands[..]);
        assert_eq!(back.name, p.name);
    }

    #[test]
    fn lineup_law_refuses_a_pitcherless_club() {
        let mut team = content::generator::generate_pool(3, 10)
            .unwrap_or_else(|e| panic!("pool: {e:?}"))
            .teams
            .remove(0);
        for p in &mut team.roster.players {
            p.primary = Position::Catcher;
        }
        let other = team.clone();
        let profile = content::library::profile::default_profile();
        let e = lineup_law(&team, &other, &profile)
            .err()
            .unwrap_or_else(|| panic!("must refuse"));
        assert!(e.contains("no pitcher"), "refusal names the law: {e}");
    }
}
