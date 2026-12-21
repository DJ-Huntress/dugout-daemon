//! Replay-harness contract tests: the expected bytes are recomputed
//! INDEPENDENTLY here — hand-built layout plus direct `rng` walks — so these
//! tests validate the encoder itself, not just its self-consistency. The
//! golden corpus (`replay_golden.rs`) freezes bytes for regression; this file
//! is the oracle (same discipline as the `rand_xoshiro` cross-check in
//! `rng.rs`).

use sim::replay::{self, FORMAT_MAGIC, ReplayFixture, StreamSpec};

fn expect_header(seed: u64, stream_count: u32) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"BSIMRPY1");
    assert_eq!(FORMAT_MAGIC, b"BSIMRPY1", "magic drift is a format change");
    v.extend_from_slice(&seed.to_le_bytes());
    v.extend_from_slice(&stream_count.to_le_bytes());
    v
}

fn expect_stream(seed: u64, spec: &StreamSpec) -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(&spec.stream_id.to_le_bytes());
    v.extend_from_slice(&spec.u64_draws.to_le_bytes());
    v.extend_from_slice(&spec.f64_draws.to_le_bytes());
    let mut rng = sim::rng::Rng::new(sim::rng::derive_seed(seed, spec.stream_id));
    for _ in 0..spec.u64_draws {
        v.extend_from_slice(&rng.next_u64().to_le_bytes());
    }
    for _ in 0..spec.f64_draws {
        // f64s ride as IEEE-754 bit patterns, never as platform floats.
        v.extend_from_slice(&rng.next_f64().to_bits().to_le_bytes());
    }
    v
}

fn expect_full(fixture: &ReplayFixture) -> Vec<u8> {
    let mut v = expect_header(fixture.seed, fixture.streams.len() as u32);
    for spec in &fixture.streams {
        v.extend(expect_stream(fixture.seed, spec));
    }
    v
}

#[test]
fn empty_fixture_is_header_only() {
    let fixture = ReplayFixture {
        seed: 42,
        streams: Vec::new(),
    };
    let bytes = replay::replay(&fixture);
    assert_eq!(bytes.len(), 20);
    assert_eq!(bytes, expect_header(42, 0));
}

#[test]
fn stream_payload_matches_independently_walked_rng() {
    let streams = vec![
        StreamSpec {
            stream_id: 0x10,
            u64_draws: 5,
            f64_draws: 3,
        },
        StreamSpec {
            stream_id: 0xFF,
            u64_draws: 0,
            f64_draws: 7,
        },
        StreamSpec {
            stream_id: 0x0,
            u64_draws: 9,
            f64_draws: 0,
        },
    ];
    let fixture = ReplayFixture {
        seed: 0xC0FFEE,
        streams: streams.clone(),
    };
    assert_eq!(replay::replay(&fixture), expect_full(&fixture));
}

#[test]
fn replay_is_deterministic_per_call() {
    let fixture = ReplayFixture {
        seed: 0xADDAB105F00DCAFE,
        streams: vec![StreamSpec {
            stream_id: 1,
            u64_draws: 32,
            f64_draws: 32,
        }],
    };
    assert_eq!(replay::replay(&fixture), replay::replay(&fixture));
}

#[test]
fn seed_is_load_bearing() {
    let spec = StreamSpec {
        stream_id: 1,
        u64_draws: 8,
        f64_draws: 0,
    };
    let a = replay::replay(&ReplayFixture {
        seed: 1,
        streams: vec![spec],
    });
    let b = replay::replay(&ReplayFixture {
        seed: 2,
        streams: vec![spec],
    });
    assert_ne!(a, b, "a seed change must move replay bytes");
}

#[test]
fn stream_id_is_load_bearing() {
    let fixture_a = ReplayFixture {
        seed: 7,
        streams: vec![StreamSpec {
            stream_id: 1,
            u64_draws: 4,
            f64_draws: 0,
        }],
    };
    let fixture_b = ReplayFixture {
        seed: 7,
        streams: vec![StreamSpec {
            stream_id: 2,
            u64_draws: 4,
            f64_draws: 0,
        }],
    };
    assert_ne!(
        replay::replay(&fixture_a),
        replay::replay(&fixture_b),
        "stream ids feed derive_seed and must change the bytes"
    );
}

#[test]
fn stream_order_is_load_bearing() {
    let lo = StreamSpec {
        stream_id: 1,
        u64_draws: 2,
        f64_draws: 0,
    };
    let hi = StreamSpec {
        stream_id: 2,
        u64_draws: 2,
        f64_draws: 0,
    };
    let a = replay::replay(&ReplayFixture {
        seed: 7,
        streams: vec![lo, hi],
    });
    let b = replay::replay(&ReplayFixture {
        seed: 7,
        streams: vec![hi, lo],
    });
    assert_ne!(
        a, b,
        "construction order is part of replay identity (ADR-0005)"
    );
}
