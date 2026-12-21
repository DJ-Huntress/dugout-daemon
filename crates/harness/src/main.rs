// Landed: manifest verifier + bless flow (script-first ruling — see
// scripts/{check,bless}-manifest.sh), in-cell double-run emitter below.
// Remaining M1 intent: Tuning Hash builder (T-006).
// TESTING-CI §5: pedantic deny on sim/content/harness; allow needs justification.
#![deny(clippy::pedantic)]
// Float gate levels (clippy.toml lists); sim-tree scope (ADR-0002/T-005).
#![deny(clippy::disallowed_methods, clippy::disallowed_types)]

//! `harness dump-replay` — the in-cell double-run emitter (TESTING-CI §3,
//! permanent M1 exit criterion): canonical replay bytes for a fixed,
//! harness-owned fixture set, written to stdout and nowhere else. The gate
//! runs this binary as TWO separate processes in the same cell and
//! byte-compares; process-level nondeterminism (environment, locale,
//! hash-seed or allocator-order leaks into output) cannot survive two
//! executions, while a single run could hide all of it.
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

use sim::replay::{self, ReplayFixture, StreamSpec};
use std::io::Write;
use std::process::ExitCode;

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

fn main() -> ExitCode {
    let mut args = std::env::args().skip(1);
    let first = args.next();
    if first.as_deref() == Some("dump-replay") && args.next().is_none() {
        match dump_replay() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("harness: stdout write failed (EPIPE? a pipe closed early): {e}");
                ExitCode::FAILURE
            }
        }
    } else {
        eprintln!("usage: harness dump-replay   (canonical replay bytes -> stdout)");
        std::process::exit(2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
