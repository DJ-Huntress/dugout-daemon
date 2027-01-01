//! Stable opaque library ids (spec 006 §2: "stable opaque ID + mutable
//! display name"). Ids are authored explicitly in content files — never
//! derived from names, never generated from wall-clock or randomness
//! (determinism: the same bytes must load to the same ids on every
//! platform, forever).
//!
//! Why authored instead of UUID (settled after maintainer pushback,
//! 2026-12-22 — earlier passes here overclaimed and are corrected in
//! place): id format is an **implementation detail with constraints**
//! — never generate at load (byte wall), stable once shipped in the
//! bytes, charset-safe. A create-time UUID satisfies every constraint.
//! Diff- and log-legibility claims were retired in review — names sit
//! adjacent in every object, and users don't read our logs; the
//! hand-authored-reference ground went the same way (users don't
//! hand-write trade records, schedules, or manifests — tools generate
//! them).
//!
//! The DEFAULT GENERATION SCHEME (readable vs UUID) is therefore
//! deliberately unruled (maintainer close, 2026-12-22): it is
//! generator behavior (editor/exporter), not wire format. UUIDs
//! already fit the charset; old readable ids remain valid strings; a
//! flipped default migrates nothing. The one-way door is user saves
//! (reversibility ledger ratchet ②, M2-6) — not this decision, which
//! rides with the editor arc (T-018) where accept-screen friction is
//! measurable; note that friction cuts against legibility: ids nobody
//! should have to police should not pose as readable. Test fixtures
//! stay readable as self-documenting TEST assets — explicitly not a
//! product claim.
//!
//! Collision policy: the LOADER refuses duplicate ids — a parser
//! doesn't arbitrate authoring intent. What a duplicate may MEAN is
//! the product's decision, and the ruled answer is two verbs, never a
//! default (editor/import arc, T-018 family): **update-same-id** (the
//! export → edit → re-import round-trip: same identity ⇒ stats keep
//! flowing, pin-by-value means no already-pinned season is rewritten,
//! confirm on a shown diff) and **duplicate-as-new** (variant
//! iteration: fresh auto-derived readable ids, e.g. `t.rustbirds.2027`
//! — which readable format serves *better* than UUIDs here). Both are
//! explicit author intent; silent regenerate-on-import stays banned,
//! because box-score history (T-121) keys careers to ids and a silent
//! rewrite splits a shared player's career invisibly. Note the
//! round-trip case collides identically under UUIDs — it always was
//! policy, never format.

use super::ValidationError;

/// A stable, opaque, human-authorable library id.
///
/// Shape: 1..=64 bytes from `[A-Za-z0-9._-]`, first byte alphanumeric.
/// The character set is deliberately filename-safe: interim file storage
/// maps ids onto path components without encoding, and pack formats (006
/// §4) embed ids in manifests.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ContentId(String);

impl ContentId {
    /// Max length in bytes (UTF-8 count for this charset = char count).
    pub const MAX_LEN: usize = 64;

    /// Charset-legal placeholder for collect-all builders that keep
    /// assembling AFTER recording an error (loader/generator): the
    /// value carrying it is discarded whenever errors exist, so this
    /// id is never observed — it only keeps a struct constructible.
    /// Infallible by declaration: the literal is legal by the rules
    /// of THIS module, which owns them (a panic here would mean the
    /// rules broke for their own author). Pinned by test.
    #[must_use]
    pub fn error_placeholder() -> Self {
        Self("err.placeholder".to_owned())
    }

    /// The collect-all RECORDING sink — not a constructor: the
    /// construction is the caller's (`raw.parse()` / `new`), this
    /// hands back the id or records the failure (re-pathed onto the
    /// field it came from) and yields the discarded-path
    /// placeholder. Generator and loader share one recording
    /// vocabulary (2027-01-01 review round: `cid_at`/`cid_field`
    /// retired into this method + `FromStr`).
    #[must_use]
    pub fn record(
        res: Result<Self, ValidationError>,
        path: impl Into<String>,
        errs: &mut Vec<ValidationError>,
    ) -> Self {
        res.unwrap_or_else(|e| {
            errs.push(e.with_path(path));
            Self::error_placeholder()
        })
    }

    /// Validate and construct.
    ///
    /// # Errors
    ///
    /// [`ValidationError`] with path `id` when `raw` is empty, exceeds
    /// [`ContentId::MAX_LEN`], starts outside `[A-Za-z0-9]`, or contains
    /// characters outside `[A-Za-z0-9._-]`.
    pub fn new(raw: &str) -> Result<Self, ValidationError> {
        if raw.is_empty() {
            return Err(ValidationError::new(
                "id",
                "id is empty; ids are authored, never inferred",
            ));
        }
        if raw.len() > Self::MAX_LEN {
            return Err(ValidationError::new(
                "id",
                format!("id is {} bytes; max is {}", raw.len(), Self::MAX_LEN),
            ));
        }
        let first_ok = raw
            .as_bytes()
            .first()
            .is_some_and(u8::is_ascii_alphanumeric);
        if !first_ok {
            return Err(ValidationError::new(
                "id",
                format!("id {raw:?} must start with an ASCII letter or digit"),
            ));
        }
        if !raw
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
        {
            return Err(ValidationError::new(
                "id",
                format!(
                    "id {raw:?} uses characters outside [A-Za-z0-9._-] \
                     (charset is filename-safe for storage and packs)"
                ),
            ));
        }
        Ok(Self(raw.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Construction attaches to the struct (2027-01-01 review round):
/// `str::parse::<ContentId>()` is the idiomatic spelling of the one
/// legality law, delegating to [`ContentId::new`] so there is a
/// single source of truth — `new` stays canonical for documented
/// `# Errors` and readable concrete call sites.
impl std::str::FromStr for ContentId {
    type Err = ValidationError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::new(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_str_and_new_agree() {
        // One law, two spellings.
        assert_eq!(
            "lg.demo".parse::<ContentId>().ok(),
            ContentId::new("lg.demo").ok()
        );
        assert!("BAD ID!".parse::<ContentId>().is_err());
    }

    #[test]
    fn error_placeholder_is_legal_under_its_own_rules() {
        // The placeholder must satisfy the rules this module writes.
        let ph = ContentId::error_placeholder();
        assert!(
            ContentId::new(ph.as_str()).is_ok(),
            "placeholder must be a legal id"
        );
    }

    #[test]
    fn accepts_the_documented_charset() {
        for raw in ["lg.demo", "t.rustbirds-2", "p.s_swan", "MixedCase42"] {
            assert!(ContentId::new(raw).is_ok(), "{raw} must be legal");
        }
    }

    #[test]
    fn rejects_empty_leading_punct_and_foreign_chars() {
        for raw in ["", "-lead", ".lead", "has space", "has/slash", "unié"] {
            assert!(ContentId::new(raw).is_err(), "{raw:?} must be rejected");
        }
    }

    #[test]
    fn length_cap_is_enforced() {
        let ok = "a".repeat(ContentId::MAX_LEN);
        assert!(ContentId::new(&ok).is_ok());
        assert!(ContentId::new(&format!("{ok}x")).is_err());
    }
}
