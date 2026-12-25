//! Tuning Hash (spec 001 §3; ADR-0006; T-006) — the trust witness that
//! gates replays: every game records it, and a replay whose recomputed
//! witness differs refuses with a clear error (T-026 consumes this).
//!
//! Rulings baked in (2026-12-21 grill rounds, HISTORY same date):
//! - **Kind-keyed, schema-versioned input set.** The preimage is a
//!   registry-ordered list of named kinds; a kind with no data yet hashes
//!   as *name + named-empty marker*, so populating a kind changes the
//!   witness at the moment it becomes real. Unregistered kinds cannot be
//!   expressed ([`Kind`] is the whole registry) — fail CLOSED, mirroring
//!   the golden-manifest doctrine.
//! - **`TUNING_MAGIC` is the recipe identity** (replay-style): it rides at
//!   the head of the *preimage*, so a recipe bump turns old-tape
//!   recomputation into a legible format mismatch instead of an opaque
//!   hash disagreement. The digest itself stays the witness.
//! - **Attribute-model version exists before any model does**: pinned
//!   constant `0` = reserved "no model yet"; P3 lands v1+ and MUST bump it
//!   (the shape of that slot never changes — see [`Kind::AttrModel`]).
//! - **Replay encoding doctrine verbatim**: documented byte table below,
//!   strict little-endian ints, length-prefixed byte blobs, fixed-ASCII
//!   tags, order-sensitive. Digesting goes through the `sim::hash` sole
//!   door (vendored SHA-256); the witness is the full 32-byte digest,
//!   rendered 64 lowercase hex — one digest family with the manifests.
//!
//! # Preimage byte table (schema v1 — recipe `BSIMTUN1`)
//!
//! | offset | bytes | field                                        |
//! |--------|-------|----------------------------------------------|
//! | 0      | 8     | [`TUNING_MAGIC`] (`BSIMTUN` + schema digit)  |
//! | 8      | 4     | kind count (`u32` LE) = registry length      |
//! | 12+    | var   | per kind, in [`Kind::REGISTRY_V1`] order:    |
//!
//! per-kind record:
//!
//! | bytes | field                                              |
//! |-------|----------------------------------------------------|
//! | 4     | tag length (`u32` LE)                              |
//! | n     | tag bytes (fixed ASCII, e.g. `RULES_PROFILE`)      |
//! | 1     | presence: `0x00` named-empty / `0x01` payload      |
//! | 4     | payload length (`u32` LE) — only if `0x01`         |
//! | n     | payload bytes — only if `0x01`                     |
//!
//! # Examples
//!
//! ```
//! use content::tuning::{TuningInputs, tuning_hash};
//! let witness = tuning_hash(&TuningInputs::v1_baseline());
//! let hex = format!("{witness}");
//! assert_eq!(hex.len(), 64); // full SHA-256, lowercase hex
//! assert!(hex.chars().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()));
//! ```

use std::borrow::Cow;
use std::fmt;

use sim::hash::sha256;

/// Recipe identity: `BSIMTUN` + schema digit — the Tuning-Hash analogue
/// of [`sim::replay::FORMAT_MAGIC`]. Bump the digit (and the byte table)
/// on any layout change; readers dispatch on it, goldens are keyed to it.
pub const TUNING_MAGIC: &[u8; 8] = b"BSIMTUN1";

/// The attribute-model version input, before any attribute model exists
/// (spec 001 §3 input; the model *shape* landed with T-011 as
/// `content::attr` — v1 = spec 001 §7). `0` is RESERVED to mean "no
/// model *shaping games* yet" — the T-011 ruling (ADR-0033): the
/// constant bumps to 1 at the curve-live moment (T-016), together with
/// the `CurveTables` slot fill, so one re-bless moves every witness
/// once, loudly, when digests start meaning something. The bump changes
/// every witness built before it; that is the point.
pub const ATTRIBUTE_MODEL_VERSION: u32 = 0;

/// The v1 input registry: exactly the spec 001 §3 set in spec order.
/// This enum IS the schema — a future kind enters via a schema bump
/// (magic digit), never silently. A v1 verifier cannot consume a v2 set,
/// and cannot skip a kind it doesn't know: fail CLOSED by construction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Canonical rules-profile bytes (ADR-0006). Named-empty until the
    /// profile is data (P2+).
    RulesProfile,
    /// Probability-curve table bytes. Named-empty until curves *feed
    /// draws* (ADR-0033): the v1 format and machinery land unwitnessed
    /// at T-011; the slot fills at the curve-live moment (T-016) so a
    /// witness keeps meaning "what shaped this game".
    CurveTables,
    /// Attribute-model version, always present as a 4-byte LE `u32` —
    /// the slot shape never changes ([`ATTRIBUTE_MODEL_VERSION`]).
    AttrModel,
    /// The sim engine's semver ([`sim::SEMVER`]), as ASCII bytes.
    SimSemver,
}

impl Kind {
    /// Registry order is part of the witness (order-sensitivity, replay
    /// doctrine). Never reorder without a schema bump.
    pub const REGISTRY_V1: [Kind; 4] = [
        Kind::RulesProfile,
        Kind::CurveTables,
        Kind::AttrModel,
        Kind::SimSemver,
    ];

    /// Fixed ASCII tag, hashed length-prefixed. Stable across releases.
    #[must_use]
    pub const fn tag(self) -> &'static str {
        match self {
            Kind::RulesProfile => "RULES_PROFILE",
            Kind::CurveTables => "CURVE_TABLES",
            Kind::AttrModel => "ATTR_MODEL",
            Kind::SimSemver => "SIM_SEMVER",
        }
    }
}

/// The full input set for one witness. Public fields: a game assembles
/// these from its immutable config snapshot (spec 001 §11). `None` is the
/// named-empty marker — distinct from `Some(vec![])`, an *empty payload*,
/// and the two hash differently (presence byte).
#[derive(Debug, Clone)]
pub struct TuningInputs {
    /// Canonical profile bytes, or named-empty.
    pub rules_profile: Option<Vec<u8>>,
    /// Canonical curve-table bytes, or named-empty.
    pub curve_tables: Option<Vec<u8>>,
    /// Always present; 0 = no model yet ([`ATTRIBUTE_MODEL_VERSION`]).
    pub attr_model_version: u32,
    /// Always present; the engine version the game ran under.
    pub sim_semver: String,
}

impl TuningInputs {
    /// The current baseline input set: profile and tables named-empty,
    /// model version the reserved 0, engine version from `sim` itself.
    /// Tests and pre-P3 callers build witnesses with this.
    #[must_use]
    pub fn v1_baseline() -> Self {
        Self {
            rules_profile: None,
            curve_tables: None,
            attr_model_version: ATTRIBUTE_MODEL_VERSION,
            sim_semver: sim::SEMVER.to_string(),
        }
    }

    fn payload(&self, kind: Kind) -> Option<Cow<'_, [u8]>> {
        match kind {
            Kind::RulesProfile => self.rules_profile.as_deref().map(Cow::Borrowed),
            Kind::CurveTables => self.curve_tables.as_deref().map(Cow::Borrowed),
            Kind::AttrModel => Some(Cow::Owned(self.attr_model_version.to_le_bytes().to_vec())),
            Kind::SimSemver => Some(Cow::Borrowed(self.sim_semver.as_bytes())),
        }
    }
}

/// The canonical preimage bytes for `inputs` (see the byte table above).
/// Exposed for contract tests and future tape diagnostics; the witness
/// itself is [`tuning_hash`].
///
/// Tag/payload lengths are far below 4 GiB by construction, so the
/// `usize → u32` casts below cannot truncate.
#[must_use]
#[allow(clippy::cast_possible_truncation)] // lengths « 2^32; see note
pub fn tuning_preimage(inputs: &TuningInputs) -> Vec<u8> {
    let mut out = Vec::new();
    out.extend_from_slice(TUNING_MAGIC);
    #[allow(clippy::cast_possible_truncation)] // registry len is 4
    out.extend_from_slice(&(Kind::REGISTRY_V1.len() as u32).to_le_bytes());
    for &kind in &Kind::REGISTRY_V1 {
        let tag = kind.tag();
        #[allow(clippy::cast_possible_truncation)] // fixed tags « 2^32
        out.extend_from_slice(&(tag.len() as u32).to_le_bytes());
        out.extend_from_slice(tag.as_bytes());
        match inputs.payload(kind) {
            None => out.push(0x00),
            Some(payload) => {
                out.push(0x01);
                #[allow(clippy::cast_possible_truncation)] // payloads are
                // config-sized (tables/profiles), « 2^32 by the same
                // argument as replay's stream-count cast.
                out.extend_from_slice(&(payload.len() as u32).to_le_bytes());
                out.extend_from_slice(&payload);
            }
        }
    }
    out
}

/// A Tuning Hash witness: the full 32-byte SHA-256 digest of the v1
/// preimage ([`tuning_preimage`]) — never truncated (a 64-bit witness
/// would put the replay gate inside a 2³² birthday budget).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TuningHash([u8; 32]);

impl TuningHash {
    /// Raw witness bytes, big-endian per SHA-256 (`sha256sum` order).
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

/// 64 lowercase hex — the same rendering as the golden manifests and the
/// repo's 64-hex git-object convention.
impl fmt::Display for TuningHash {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in &self.0 {
            write!(f, "{byte:02x}")?;
        }
        Ok(())
    }
}

/// The witness for one game's tuning inputs: `SHA-256(preimage)`.
/// Same inputs → same witness, always (pure integers end to end).
#[must_use]
pub fn tuning_hash(inputs: &TuningInputs) -> TuningHash {
    TuningHash(sha256(&tuning_preimage(inputs)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attribute_model_version_is_reserved_zero_until_p3() {
        // P3 bump duty (ruling 2026-12-21): landing the attribute model
        // MUST change this constant to 1+. This test fails the moment
        // someone bumps it without doing the witness-legend work.
        assert_eq!(ATTRIBUTE_MODEL_VERSION, 0);
    }

    #[test]
    fn registry_v1_is_the_spec_set_in_spec_order() {
        let tags: Vec<&str> = Kind::REGISTRY_V1.iter().map(|k| k.tag()).collect();
        assert_eq!(
            tags,
            ["RULES_PROFILE", "CURVE_TABLES", "ATTR_MODEL", "SIM_SEMVER"]
        );
        let mut sorted = tags.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), tags.len(), "tags must be unique");
    }
}
