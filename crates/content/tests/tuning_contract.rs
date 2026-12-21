//! Tuning Hash contract tests (T-006).
//!
//! Two independent axes, replay_contract doctrine:
//! 1. The preimage bytes are RE-DERIVED HERE from the documented byte
//!    table (module docs of `content::tuning`) — hand-written kinds,
//!    tags, order and payloads, never routed through the production
//!    registry. An encoder bug shows up as a byte disagreement.
//! 2. The final witness is pinned from an EXTERNAL oracle: the expected
//!    digest was produced by two independent implementations (GNU
//!    coreutils `sha256sum` and Python `hashlib`) agreeing on the exact
//!    94-byte preimage before being committed. Re-derive it yourself:
//!
//!    ```text
//!    printf 'BSIMTUN1' > p \
//!      && printf '\x04\x00\x00\x00' >> p \
//!      && printf '\x0d\x00\x00\x00RULES_PROFILE\x00' >> p \
//!      && printf '\x0c\x00\x00\x00CURVE_TABLES\x00' >> p \
//!      && printf '\x0a\x00\x00\x00ATTR_MODEL\x01\x04\x00\x00\x00\x00\x00\x00\x00' >> p \
//!      && printf '\x0a\x00\x00\x00SIM_SEMVER\x01\x05\x00\x00\x000.1.0' >> p \
//!      && sha256sum p
//!    ```

use content::tuning::{
    ATTRIBUTE_MODEL_VERSION, Kind, TuningHash, TuningInputs, tuning_hash, tuning_preimage,
};

/// Hand-derived per-kind record from the documented table (this helper
/// mirrors the STANDARD, not the implementation — its inputs below are
/// literals transcribed from the module docs).
fn record(tag: &str, payload: Option<&[u8]>) -> Vec<u8> {
    let mut r = Vec::new();
    r.extend_from_slice(&(tag.len() as u32).to_le_bytes());
    r.extend_from_slice(tag.as_bytes());
    match payload {
        None => r.push(0x00),
        Some(p) => {
            r.push(0x01);
            r.extend_from_slice(&(p.len() as u32).to_le_bytes());
            r.extend_from_slice(p);
        }
    }
    r
}

/// The v1 baseline preimage, re-derived by hand from the byte table:
/// magic, count 4, RULES_PROFILE named-empty, CURVE_TABLES named-empty,
/// ATTR_MODEL = 0u32 LE present, SIM_SEMVER = "0.1.0".
fn v1_preimage_expected() -> Vec<u8> {
    let mut v = Vec::new();
    v.extend_from_slice(b"BSIMTUN1");
    v.extend_from_slice(&4u32.to_le_bytes());
    v.extend(record("RULES_PROFILE", None));
    v.extend(record("CURVE_TABLES", None));
    v.extend(record(
        "ATTR_MODEL",
        Some(&ATTRIBUTE_MODEL_VERSION.to_le_bytes()),
    ));
    v.extend(record("SIM_SEMVER", Some(b"0.1.0")));
    v
}

#[test]
fn v1_preimage_matches_the_documented_byte_table() {
    let got = tuning_preimage(&TuningInputs::v1_baseline());
    assert_eq!(got, v1_preimage_expected());
    assert_eq!(&got[..8], b"BSIMTUN1", "magic pins the recipe");
    assert_eq!(got.len(), 94, "total width per the byte table");
    // One fully-literal record: ATTR_MODEL at its table offset.
    assert_eq!(
        &got[47..70],
        [
            10, 0, 0, 0, b'A', b'T', b'T', b'R', b'_', b'M', b'O', b'D', b'E', b'L', 1, 4, 0, 0, 0,
            0, 0, 0, 0,
        ]
    );
}

#[test]
fn v1_witness_matches_the_external_oracle() {
    // See the module docs for the one-command re-derivation. This test is
    // keyed to sim::SEMVER == "0.1.0": an engine version bump MUST change
    // this witness (SIM_SEMVER is a spec §3 input) — re-bless through a
    // reviewed diff, never by editing this line to "make it pass".
    assert_eq!(
        sim::SEMVER,
        "0.1.0",
        "engine version moved: the v1 witness MUST be re-blessed (spec 001 §3 makes sim semver a tuning input)"
    );
    let witness = tuning_hash(&TuningInputs::v1_baseline());
    assert_eq!(
        format!("{witness}"),
        "c35ce1a616d0b7d8261f25a6a6e04ec21a118f0af7ba75edb3b377d5638f6e16"
    );
}

#[test]
fn witness_is_full_width_lowercase_hex() {
    let text = format!("{}", tuning_hash(&TuningInputs::v1_baseline()));
    assert_eq!(text.len(), 64, "full SHA-256, never truncated");
    assert!(
        text.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "64 lowercase hex, manifest style"
    );
    assert_eq!(
        tuning_hash(&TuningInputs::v1_baseline()).as_bytes().len(),
        32
    );
}

#[test]
fn named_empty_is_not_an_empty_payload() {
    // The named-empty marker must be a DISTINCT witness state, or the
    // day a kind populates with zero bytes silently "was always there".
    let named_empty = TuningInputs::v1_baseline();
    let mut empty_payload = TuningInputs::v1_baseline();
    empty_payload.rules_profile = Some(Vec::new());
    assert_ne!(
        tuning_hash(&named_empty),
        tuning_hash(&empty_payload),
        "presence byte missing or ignored"
    );
}

#[test]
fn every_input_slot_moves_the_witness() {
    let base = tuning_hash(&TuningInputs::v1_baseline());
    let mut seen = vec![base];

    let mut i = TuningInputs::v1_baseline();
    i.rules_profile = Some(b"profile-v1".to_vec());
    seen.push(tuning_hash(&i));

    let mut i = TuningInputs::v1_baseline();
    i.curve_tables = Some(b"tables-v1".to_vec());
    seen.push(tuning_hash(&i));

    let mut i = TuningInputs::v1_baseline();
    i.attr_model_version = 1; // the P3 bump must move every witness
    seen.push(tuning_hash(&i));

    let mut i = TuningInputs::v1_baseline();
    i.sim_semver = "9.9.9".to_string();
    seen.push(tuning_hash(&i));

    for (x, a) in seen.iter().enumerate() {
        for b in seen.iter().skip(x + 1) {
            assert_ne!(a, b, "input slots collided: {a} == {b}");
        }
    }
}

#[test]
fn length_prefixing_makes_boundaries_unambiguous() {
    // Concatenation would collide; length-prefixed records must not:
    // ("AB", "C") vs ("A", "BC") hash to the same bytes unprefixed.
    let mut x = TuningInputs::v1_baseline();
    x.rules_profile = Some(b"AB".to_vec());
    x.curve_tables = Some(b"C".to_vec());
    let mut y = TuningInputs::v1_baseline();
    y.rules_profile = Some(b"A".to_vec());
    y.curve_tables = Some(b"BC".to_vec());
    assert_ne!(tuning_hash(&x), tuning_hash(&y));
}

#[test]
fn registry_tags_are_stable_literals() {
    // Pins the exact tag strings a future verifier must reproduce.
    let tags: Vec<&str> = Kind::REGISTRY_V1.iter().map(|&kind| kind.tag()).collect();
    assert_eq!(
        tags,
        ["RULES_PROFILE", "CURVE_TABLES", "ATTR_MODEL", "SIM_SEMVER"]
    );
}

// Sanity: TuningHash is a value type (game rows copy and compare it).
#[test]
fn witness_is_copy_and_compares_by_value() {
    let a = tuning_hash(&TuningInputs::v1_baseline());
    let b: TuningHash = a; // Copy
    assert_eq!(a, b);
}
