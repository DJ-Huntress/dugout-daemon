//! Golden corpus: committed byte fixtures for the replay encoder — the
//! TESTING-CI §3 byte wall in its encoder-scoped form. `cargo test` only
//! COMPARES; goldens are regenerated with `SIM_BLESS_GOLDEN=1 cargo test -p
//! sim --test replay_golden -- --nocapture` — a deliberate, loud act: every
//! bless prints old/new content per fixture (`--nocapture` keeps it visible),
//! and CI never sets the variable, so a regression must be blessed by a human
//! with a justification line and lands as a reviewable golden diff.
//!
//! The four committed fixtures were carried from the reviewed second-attempt
//! archive unchanged: this repo's encoder reproduces the ancestor's bytes,
//! so the corpus entered with ZERO re-blesses (the port check itself).

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

use sim::replay::{self, ReplayFixture, StreamSpec};

/// FNV-1a 64: test-only content id for bless/mismatch messages. The bytes
/// themselves are the contract; this just makes drift legible in logs.
fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn describe(bytes: &[u8]) -> String {
    format!("{:016x}/{}B", fnv1a64(bytes), bytes.len())
}

fn corpus(name: &str) -> ReplayFixture {
    let streams = |v: &[(u64, u32, u32)]| {
        v.iter()
            .map(|&(stream_id, u64_draws, f64_draws)| StreamSpec {
                stream_id,
                u64_draws,
                f64_draws,
            })
            .collect()
    };
    match name {
        "zero_seed_u64" => ReplayFixture {
            seed: 0,
            streams: streams(&[(0, 64, 0)]),
        },
        "max_seed_mixed" => ReplayFixture {
            seed: u64::MAX,
            streams: streams(&[(1, 8, 8), (2, 0, 16), (3, 16, 0)]),
        },
        "inning_tree" => ReplayFixture {
            seed: 0xADDAB105_F00DCAFE,
            // models per-inning consumer stream ids derived downstream
            streams: streams(&[
                (0x1001, 4, 2),
                (0x1002, 4, 2),
                (0x1003, 4, 2),
                (0x1004, 4, 2),
                (0x1005, 4, 2),
                (0x1006, 4, 2),
            ]),
        },
        "empty_streams" => ReplayFixture {
            seed: 42,
            streams: Vec::new(),
        },
        other => panic!("unknown corpus fixture: {other}"),
    }
}

fn golden_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("golden")
        .join(name)
        .with_extension("replay")
}

fn check_or_bless(name: &str) {
    let bytes = replay::replay(&corpus(name));
    let path = golden_path(name);
    if env::var_os("SIM_BLESS_GOLDEN").is_some() {
        let old = fs::read(&path).ok();
        if let Err(e) = fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))
            .and_then(|()| fs::write(&path, &bytes))
        {
            panic!("bless could not write {}: {e}", path.display());
        }
        let old_desc = old.as_deref().map_or_else(
            || "absent".to_string(),
            |b| {
                if b == bytes {
                    "unchanged".to_string()
                } else {
                    describe(b)
                }
            },
        );
        eprintln!("BLESS {name}: {old_desc} -> {}", describe(&bytes));
        return;
    }
    let expected = match fs::read(&path) {
        Ok(b) => b,
        Err(e) => panic!(
            "missing golden {} — run SIM_BLESS_GOLDEN=1 cargo test -p sim \
             --test replay_golden -- --nocapture (deliberate act, review the diff): {e}",
            path.display()
        ),
    };
    assert_eq!(
        expected,
        bytes,
        "golden drift for {name}: committed {} vs produced {} — if intentional, \
         re-bless with SIM_BLESS_GOLDEN=1 and review",
        describe(&expected),
        describe(&bytes)
    );
}

#[test]
fn golden_zero_seed_u64() {
    check_or_bless("zero_seed_u64");
}

#[test]
fn golden_max_seed_mixed() {
    check_or_bless("max_seed_mixed");
}

#[test]
fn golden_inning_tree() {
    check_or_bless("inning_tree");
}

#[test]
fn golden_empty_streams() {
    check_or_bless("empty_streams");
}
