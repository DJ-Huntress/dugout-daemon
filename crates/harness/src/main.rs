// Landed: manifest verifier + bless flow (script-first ruling — see
// scripts/{check,bless}-manifest.sh), in-cell double-run emitter below.
// Remaining M1 intent: Tuning Hash builder (T-006).
// TESTING-CI §5: pedantic deny on sim/content/harness; allow needs justification.
#![deny(clippy::pedantic)]
// Float gate levels (clippy.toml lists); sim-tree scope (ADR-0002/T-005).
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]
// No crash-to-desktop on shipped code (maintainer ruling 2027-01-01):
// panic!/unreachable! in non-test code fail the build; test modules
// keep panic-as-report (cfg(not(test)) is exactly that line).
#![cfg_attr(not(test), deny(clippy::panic, clippy::unreachable))]

//! `harness dump-replay` — the in-cell double-run emitter (TESTING-CI §3,
//! permanent M1 exit criterion): canonical replay bytes for a fixed,
//! harness-owned fixture set, written to stdout and nowhere else. The gate
//! runs this binary as TWO separate processes in the same cell and
//! byte-compares; process-level nondeterminism (environment, locale,
//! hash-seed or allocator-order leaks into output) cannot survive two
//! executions, while a single run could hide all of it.
//!
//! `harness pool <seed> [clubs]` / `harness matchup <seed> [clubs]` — the
//! T-013 generator surface: league JSON and one deterministic pairing,
//! both pure functions of the seed (clubs clamps to the spec §8 charter
//! range 10–30, default 20 — a harness convenience; the league format
//! itself never caps team count).
//!
//! `harness batch <seed> [clubs] [games] [--preset <file>]` — the T-014
//! batch harness: N headless games from one pool seed (per-game derived
//! matchup + seed), each round-tripping through its game-record bytes
//! before the §9 aggregates are computed from the decoded records.
//! Exit code reflects the Calibration Preset verdict; without
//! `--preset` the dev-placeholder bands run honestly RED until T-015
//! ships real numbers (HISTORY "T-014 grill").
//!
//! Authority split: the BYTE WALL is `sim`'s golden corpus + manifest
//! (sha256 law); this fixture set is the double-run's own contract — small,
//! fixed, deterministic, covering `u64` + `f64` draws, empty fixtures and
//! multi-stream ordering. Drift between the two sets is fine by design;
//! neither validates the other.
//!
//! Zero dependencies beyond `sim` + std: argument handling is one `match`,
//! stdout writes go through [`std::io::Write`] (never the print macros —
//! stdout here is a byte channel, and the `print_stdout` lint ban catches
//! anyone turning it into a log).

use content::library::ValidationError;
use sim::replay::{self, ReplayFixture, StreamSpec};
use std::io::Write;
use std::process::ExitCode;

mod batch;
mod stats;
mod wire;

// ---- T-013 pool/matchup knobs (harness-side charter convenience) ----

/// Default club count (middle of the spec 001 §8 charter range).
const DEFAULT_CLUBS: usize = 20;
/// Charter floor (spec 001 §8: "pool of 10–30 fictional clubs").
const MIN_CLUBS: usize = 10;
/// Charter ceiling.
const MAX_CLUBS: usize = 30;

/// The harness-owned double-run corpus: fixed forever-or-called-out-in-a-
/// ruling; any change is a tooling contract change, reviewable as such.
fn corpus() -> Vec<ReplayFixture> {
    let streams = |v: &[(u64, u32, u32)]| {
        v.iter()
            .map(|&(stream_id, u64_draws, f64_draws)| StreamSpec {
                stream_id,
                u64_draws,
                f64_draws,
            })
            .collect()
    };
    vec![
        ReplayFixture {
            seed: 0,
            streams: streams(&[(0, 64, 0)]),
        },
        ReplayFixture {
            seed: u64::MAX,
            streams: streams(&[(1, 8, 8), (2, 0, 16), (3, 16, 0)]),
        },
        ReplayFixture {
            seed: 0xADDA_B105_F00D_CAFE,
            streams: streams(&[(0x1001, 4, 2), (0x1002, 4, 2)]),
        },
        ReplayFixture {
            seed: 42,
            streams: Vec::new(),
        },
    ]
}

/// Emit the corpus bytes to stdout. Errors go to stderr; stdout stays pure
/// bytes — a caller hashes exactly what the encoder produced.
fn dump_replay() -> std::io::Result<()> {
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for fixture in corpus() {
        out.write_all(&replay::replay(&fixture))?;
    }
    out.flush()
}

/// The harness-owned game corpus for the game-scale double-run (T-010;
/// M2 build order: "game-scale double-run becomes the wall here").
/// Seeds are this emitter's own contract — deliberately NOT the sim
/// wall seeds (same authority split as the replay corpus: drift between
/// the two sets is fine by design; this gate witnesses determinism,
/// the manifest witnesses identity).
fn dump_games() -> std::io::Result<()> {
    use sim::game::{FinalResult, GameSetup, PlayerRef, StateCheckpoint, Status, TeamSetup};
    use sim::headless;
    let team = |base: u16| {
        let p = |i: u16| PlayerRef(base + i);
        TeamSetup {
            game_day: (0..12).map(p).collect(),
            batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
            defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
        }
    };
    let setup = GameSetup {
        regulation_innings: 9,
        designated_hitter: false,
        away: team(0),
        home: team(100),
    };
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for seed in [7u64, 25, 42] {
        // A stopped driver is a broken sim: fail the emitter loudly,
        // never emit a short line the byte-compare could hash happily.
        let g = headless::play_game(&setup, seed, 500_000)
            .map_err(|e| std::io::Error::other(format!("seed {seed}: {e}")))?;
        let winner = match g.status {
            Status::Live => "LIVE",
            Status::Final {
                result: FinalResult::Away,
            } => "AWAY",
            Status::Final {
                result: FinalResult::Home,
            } => "HOME",
            Status::Final {
                result: FinalResult::Tie,
            } => "TIE",
        };
        let last_cp = g
            .checkpoints
            .last()
            .map_or_else(|| "-".to_owned(), StateCheckpoint::digest_hex);
        writeln!(
            out,
            "GAME seed={seed} winner={winner} inning={} pitches={} away={} home={} checkpoints={} last_cp={last_cp}",
            g.inning,
            g.pitches,
            g.away_runs,
            g.home_runs,
            g.checkpoints.len()
        )?;
    }
    out.flush()
}

/// Render collect-all validation errors for the CLI's stderr.
pub(crate) fn render_errs(errs: &[ValidationError]) -> String {
    errs.iter()
        .map(|e| format!("{}: {}", e.path, e.message))
        .collect::<Vec<_>>()
        .join("; ")
}

/// Charter size with clamp (out-of-range values coerce, never
/// silently invent a different run type; non-numeric is a usage
/// error). `None` input is the default.
fn parse_clubs(raw: Option<std::ffi::OsString>) -> Option<usize> {
    match raw {
        None => Some(DEFAULT_CLUBS),
        Some(arg) => arg
            .into_string()
            .ok()?
            .parse::<usize>()
            .ok()
            .map(|n| n.clamp(MIN_CLUBS, MAX_CLUBS)),
    }
}

fn usage() -> ! {
    eprintln!(
        "usage: harness dump-replay | dump-games | pool <seed> [clubs 10-30, default 20] | matchup <seed> [clubs] | batch <seed> [clubs] [games 1-20000, default 200] [--preset <file>]\n\
         (canonical bytes / game witness lines / league JSON / matchup line / batch report -> stdout)"
    );
    std::process::exit(2)
}

/// The `pool`/`matchup` verbs: build the pool ONCE, then per-verb
/// write. The picker's own `Option<(away, home)>` is matched where
/// the meaning is — absence is a real outcome (degenerate pool), not
/// a boolean flag and not an error; the `Option<()>` adapter that
/// hid this retired in review (2027-01-01). Errors go to stderr as
/// reports; every failure path exits nonzero with a message, never
/// a crash.
fn run_pool_verb(is_pool: bool, seed: u64, clubs: usize) -> ExitCode {
    let pool = match content::generator::generate_pool(seed, clubs) {
        Ok(pool) => pool,
        Err(e) => {
            eprintln!("harness: pool generation refused: {}", render_errs(&e));
            return ExitCode::FAILURE;
        }
    };
    let outcome: std::io::Result<()> = if is_pool {
        let json = match persist::library::league_to_json(&pool) {
            Ok(json) => json,
            Err(e) => {
                eprintln!("harness: serialization refused: {}", render_errs(&e));
                return ExitCode::FAILURE;
            }
        };
        let stdout = std::io::stdout();
        let mut out = stdout.lock();
        out.write_all(json.as_bytes())
            .and_then(|()| out.write_all(b"\n"))
    } else {
        // Pick only — running the game is the T-014 batch
        // harness's verb (T-013 grill).
        if let Some((away, home)) = content::generator::pick_matchup(&pool, seed) {
            let stdout = std::io::stdout();
            let mut out = stdout.lock();
            writeln!(
                out,
                "MATCHUP seed={seed} away={} home={}",
                pool.teams[away].name, pool.teams[home].name
            )
        } else {
            eprintln!("harness: pool of {clubs} clubs cannot pair (need >= 2)");
            return ExitCode::FAILURE;
        }
    };
    match outcome {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("harness: stdout write failed (EPIPE? a pipe closed early): {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    // args_os, not args(): the plain args iterator PANICS on a
    // non-UTF-8 argument (iterator-side, message names the byte
    // index, not the argument). Paths never round-trip through text:
    // the --preset value reaches the filesystem as OsString (Linux
    // filenames may carry non-UTF-8 bytes; Windows may carry unpaired
    // surrogates — a lossy conversion silently retargets a real path
    // at a file that does not exist; review 5121205850). Text-only
    // slots (verb, integers, the flag) decode STRICTLY: undecodable
    // bytes are never a verb or a number, so they refuse cleanly
    // where the refusal is the true answer. No lossy anywhere.
    let mut args = std::env::args_os().skip(1);
    let verb = args.next().and_then(|a| a.into_string().ok());
    if verb.as_deref() == Some("dump-replay") && args.next().is_none() {
        match dump_replay() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("harness: stdout write failed (EPIPE? a pipe closed early): {e}");
                ExitCode::FAILURE
            }
        }
    } else if verb.as_deref() == Some("dump-games") && args.next().is_none() {
        match dump_games() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("harness: game dump failed (broken sim or EPIPE): {e}");
                ExitCode::FAILURE
            }
        }
    } else if matches!(verb.as_deref(), Some("pool" | "matchup")) {
        let is_pool = verb.as_deref() == Some("pool");
        let Some(seed_arg) = args.next() else { usage() };
        let Some(seed_text) = seed_arg.to_str() else {
            eprintln!(
                "harness: seed must be an integer (u64), got {}",
                seed_arg.to_string_lossy()
            );
            std::process::exit(2);
        };
        let Ok(seed) = seed_text.parse::<u64>() else {
            eprintln!("harness: seed must be an integer (u64), got {seed_text:?}");
            std::process::exit(2);
        };
        let Some(clubs) = parse_clubs(args.next()) else {
            eprintln!("harness: club count must be an integer when given");
            std::process::exit(2);
        };
        if args.next().is_some() {
            usage();
        }
        run_pool_verb(is_pool, seed, clubs)
    } else if verb.as_deref() == Some("batch") {
        let Some(seed_arg) = args.next() else { usage() };
        let Some(seed_text) = seed_arg.to_str() else {
            eprintln!(
                "harness: seed must be an integer (u64), got {}",
                seed_arg.to_string_lossy()
            );
            std::process::exit(2);
        };
        let Ok(seed) = seed_text.parse::<u64>() else {
            eprintln!("harness: seed must be an integer (u64), got {seed_text:?}");
            std::process::exit(2);
        };
        let Some(clubs) = parse_clubs(args.next()) else {
            eprintln!("harness: club count must be an integer when given");
            std::process::exit(2);
        };
        // Games: positional after clubs, clamped to the tool ceiling
        // (a batch is a run, not a service; 0 refuses).
        let games = match args.next() {
            None => Some(batch::DEFAULT_GAMES),
            Some(arg) => match arg.into_string().ok().and_then(|t| t.parse::<usize>().ok()) {
                Some(n) if (1..=batch::MAX_GAMES).contains(&n) => Some(n),
                _ => None,
            },
        };
        let Some(games) = games else {
            eprintln!(
                "harness: game count must be an integer in 1..={}, when given",
                batch::MAX_GAMES
            );
            std::process::exit(2);
        };
        // Optional trailing --preset <file>: the path is OsString to
        // the filesystem, never a decoded string (see main's argv
        // law above).
        let preset = match args.next() {
            None => None,
            Some(flag) if flag == std::ffi::OsStr::new("--preset") => match args.next() {
                Some(path) => Some(path),
                None => usage(),
            },
            Some(other) => {
                eprintln!(
                    "harness: unexpected argument {} (try --preset <file>)",
                    other.to_string_lossy()
                );
                std::process::exit(2);
            }
        };
        if args.next().is_some() {
            usage();
        }
        batch::batch_verb(
            seed,
            clubs,
            games,
            preset.as_deref().map(std::path::Path::new),
        )
    } else {
        usage();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build pool bytes or report the failure (a `panic!` here is a
    /// TEST failure report — the sanctioned kind; the library
    /// surface itself is fallible, not failable).
    fn pool_json(seed: u64, clubs: usize) -> String {
        let built = match content::generator::generate_pool(seed, clubs) {
            Ok(p) => p,
            Err(e) => panic!("pool build failed: {}", render_errs(&e)),
        };
        match persist::library::league_to_json(&built) {
            Ok(json) => json,
            Err(e) => panic!("pool serialize failed: {}", render_errs(&e)),
        }
    }

    #[test]
    fn pool_json_is_byte_identical_in_process() {
        // Fast smoke of the double-run property for the new emitter
        // (the two-process gate contract stays dump-replay's).
        let once = pool_json(9, 10);
        let twice = pool_json(9, 10);
        assert_eq!(once, twice);
        assert!(once.contains("\"kind\": \"league\""), "league envelope");
    }

    #[test]
    fn matchup_pick_is_deterministic() {
        let pool = match content::generator::generate_pool(5, 12) {
            Ok(p) => p,
            Err(e) => panic!("generator self-refused: {e:?}"),
        };
        assert_eq!(
            content::generator::pick_matchup(&pool, 77),
            content::generator::pick_matchup(&pool, 77)
        );
    }

    #[test]
    fn club_size_knobs_clamp_and_default() {
        assert_eq!(parse_clubs(None), Some(DEFAULT_CLUBS));
        assert_eq!(parse_clubs(Some("25".into())), Some(25));
        assert_eq!(parse_clubs(Some("3".into())), Some(MIN_CLUBS));
        assert_eq!(parse_clubs(Some("900".into())), Some(MAX_CLUBS));
        assert_eq!(parse_clubs(Some("lots".into())), None);
    }

    #[test]
    fn corpus_dump_is_byte_identical_across_independent_builds() {
        // In-process echo of the real gate (which compares TWO PROCESSES
        // via scripts/double-run.sh — the script is the criterion; this is
        // the fast T1 smoke that the corpus itself is function-pure).
        let once: Vec<u8> = corpus().iter().flat_map(replay::replay).collect();
        let twice: Vec<u8> = corpus().iter().flat_map(replay::replay).collect();
        assert_eq!(once, twice);
        assert!(once.len() > 1000, "corpus must exercise real payload");
        assert_eq!(&once[..8], b"BSIMRPY1", "corpus starts on a format magic");
    }
}
