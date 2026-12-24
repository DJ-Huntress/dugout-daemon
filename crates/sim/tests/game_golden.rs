//! Golden GAME walls (T-010; M2 build order: "Golden replays +
//! game-scale double-run become the wall here").
//!
//! What a wall pins: a full headless game (real 9-inning shape, inline
//! fixtures — the grill ruling 2026-12-24 keeps league content out of
//! the byte wall) rendered to a self-describing text witness. The
//! witness carries the boundary digests (BSIMCHK1 law), the final
//! facts, and the per-pitch decision trail (`Verdict::as_str` tokens,
//! truth=call pairs — canonical writes them equal, non-canonical modes
//! would not, so the format never needs a rewrite when that day comes).
//!
//! The format (`DUGWALL1`) is TEST-LOCAL wall scaffolding, not a wire
//! format: the tape encoding is T-026's decision, and a wall must not
//! pre-freeze it. What the wall freezes is BEHAVIOR — every pitch of
//! every pinned game — so P3's real curves can only move these bytes
//! through a loud, deliberate re-bless (M2 ruling: walls freeze
//! behavior *before* tuning moves probabilities).
//!
//! Bless flow is the replay corpus's, unchanged (CI never blesses):
//!
//! 1. `SIM_BLESS_GOLDEN=1 cargo test -p sim --test game_golden -- --nocapture`
//!    (regenerates the witness bytes; prints old/new per fixture)
//! 2. `scripts/bless-manifest.sh` (re-hashes; prints the per-entry diff)
//!
//! Committed fixtures ride the manifest as `gamewall` records (schema v2
//! of the byte-wall manifest; kind `gamewall` -> `<name>.gamewall`).
//!
//! Seed set (pinned by the survey below — capture-only, like the libm
//! witness): one walk-off finish (proves mid-play truncation inside a
//! full game), one ordinary finish, one extras game (proves the extras
//! arm at real innings). Seeds are behavior-shapes under the current
//! placeholder tables; re-pin via `--ignored --nocapture` when they
//! drift out of their roles.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use sim::game::{FinalResult, GameSetup, PlayerRef, Status, TeamSetup};
use sim::headless::{self, GameResult};

/// Wall fixture shape: real regulation distance, the established
/// inline test rosters (ref bases 0 / 100, 12-man game day).
fn wall_setup() -> GameSetup {
    let team = |base: u16| {
        let p = |i: u16| PlayerRef(base + i);
        TeamSetup {
            game_day: (0..12).map(p).collect(),
            batting: [p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8), p(0)],
            defense: [p(0), p(1), p(2), p(3), p(4), p(5), p(6), p(7), p(8)],
        }
    };
    GameSetup {
        regulation_innings: 9,
        designated_hitter: false,
        away: team(0),
        home: team(100),
    }
}

/// One pinned wall game: fixture name, seed, and the role the seed was
/// chosen for (asserted live, so a silent drift out of role is red —
/// the wall cannot quietly stop proving what it claims).
struct Wall {
    name: &'static str,
    seed: u64,
    role: Role,
}

enum Role {
    /// Home team wins mid-bottom-half: a truncated pitch is in the trail.
    Walkoff,
    /// Game ends at a half-inning boundary (no mid-play truncation).
    Finish,
    /// Innings exceed regulation: the extras arm ran at real distance.
    Extras,
}

const WALLS: [Wall; 3] = [
    Wall {
        name: "walkoff",
        seed: 30,
        role: Role::Walkoff,
    },
    Wall {
        name: "away_finish",
        seed: 0,
        role: Role::Finish,
    },
    Wall {
        name: "extras",
        seed: 4,
        role: Role::Extras,
    },
];

/// Run a wall game (single run — the double-run test owns "twice").
fn play(w: &Wall) -> GameResult {
    headless::play_game(&wall_setup(), w.seed, 500_000)
        .unwrap_or_else(|e| panic!("wall {}: {e}", w.name))
}

/// Render the DUGWALL1 witness. Fixed field order, lowercase tokens,
/// 64-hex digests — the repo digest rendering. Every line is one fact.
fn render(w: &Wall, g: &GameResult) -> String {
    let mut out = String::new();
    out.push_str("DUGWALL1\n");
    out.push_str(&format!("seed {}\n", w.seed));
    out.push_str("setup reg=9 dh=0 away_base=0 home_base=100\n");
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
    out.push_str(&format!(
        "result {winner} inning={} pitches={} away_runs={} home_runs={}\n",
        g.inning, g.pitches, g.away_runs, g.home_runs
    ));
    for cp in &g.checkpoints {
        out.push_str(&format!(
            "checkpoint {} {} {}\n",
            cp.inning,
            match cp.half_ended {
                sim::game::Half::Top => "top",
                sim::game::Half::Bottom => "bottom",
            },
            cp.digest_hex()
        ));
    }
    for (i, pitch) in g.trail.iter().enumerate() {
        out.push_str(&format!("pitch {i}"));
        for adj in &pitch.adjudications {
            out.push_str(&format!(" {}={}", adj.truth.as_str(), adj.call.as_str()));
        }
        if pitch.truncated {
            out.push_str(" truncated");
        }
        out.push('\n');
    }
    out
}

fn golden_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
}

fn fixture_path(name: &str) -> PathBuf {
    golden_dir().join(format!("{name}.gamewall"))
}

#[test]
fn wall_games_match_committed_fixtures() {
    let bless = env::var("SIM_BLESS_GOLDEN").is_ok();
    for w in &WALLS {
        let g = play(w);
        // The wall keeps proving what it claims to prove, every run.
        match w.role {
            Role::Walkoff => {
                assert!(
                    matches!(
                        g.status,
                        Status::Final {
                            result: FinalResult::Home
                        }
                    ),
                    "walkoff wall must finish with a home win (seed {})",
                    w.seed
                );
                assert!(
                    g.trail.iter().any(|p| p.truncated),
                    "walkoff wall must contain a truncated pitch (seed {})",
                    w.seed
                );
            }
            Role::Finish => {
                assert!(
                    !g.trail.iter().any(|p| p.truncated),
                    "finish wall must be truncation-free — if it truncates it belongs in the walkoff role (seed {})",
                    w.seed
                );
            }
            Role::Extras => {
                assert!(
                    g.inning > 9,
                    "extras wall must pass regulation (seed {})",
                    w.seed
                );
            }
        }
        let text = render(w, &g);
        let path = fixture_path(w.name);
        if bless {
            let old = fs::read_to_string(&path).unwrap_or_default();
            if old == text {
                eprintln!("  unchanged {}", path.display());
            } else {
                eprintln!(
                    "  BLESSED   {} ({} -> {} bytes)",
                    path.display(),
                    old.len(),
                    text.len()
                );
                fs::write(&path, &text)
                    .unwrap_or_else(|e| panic!("bless could not write {}: {e}", path.display()));
            }
            continue;
        }
        let committed = fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "missing committed wall {}: {e} — walls are compared, never \
                 silently written (see bless flow in the module doc)",
                path.display()
            )
        });
        assert_eq!(committed, text, "wall drift: {}", w.name);
    }
}

#[test]
fn game_scale_double_run_is_byte_identical() {
    // The in-process half of the game-scale double-run (the two-process
    // half rides the harness emitter via scripts/double-run.sh): same
    // seed twice, witnesses byte-equal.
    for w in &WALLS {
        let a = render(w, &play(w));
        let b = render(w, &play(w));
        assert_eq!(a, b, "seed {}: nondeterminism at game scale", w.seed);
    }
}

#[test]
#[ignore = "seed survey: capture-only (like the libm witness). Run with \
             --ignored --nocapture when wall seeds drift out of role."]
fn wall_seed_survey() {
    // Survey the seed space for the three roles at real innings.
    let setup = wall_setup();
    let mut found = std::collections::BTreeMap::new();
    for seed in 0..3000u64 {
        let Ok(g) = headless::play_game(&setup, seed, 500_000) else {
            continue;
        };
        let home_win = matches!(
            g.status,
            Status::Final {
                result: FinalResult::Home
            }
        );
        let truncated = g.trail.iter().any(|p| p.truncated);
        let role = if g.inning > 9 {
            "extras"
        } else if home_win && truncated {
            "walkoff"
        } else {
            "finish"
        };
        let entry: &mut Vec<(u64, u32, u32)> = found.entry(role).or_default();
        if entry.len() < 6 {
            entry.push((seed, g.inning, g.pitches));
        }
        if found.values().all(|v| v.len() >= 6) {
            break;
        }
    }
    for (role, seeds) in &found {
        eprintln!("ROLE {role}:");
        for (seed, inning, pitches) in seeds {
            eprintln!("  seed {seed}  inning {inning}  pitches {pitches}");
        }
    }
    assert!(
        !found.is_empty(),
        "survey produced nothing — driver broken?"
    );
}
