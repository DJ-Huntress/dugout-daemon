//! Stable opaque library ids (spec 006 §2: "stable opaque ID + mutable
//! display name"). Ids are authored explicitly in content files — never
//! derived from names, never generated from wall-clock or randomness
//! (determinism: the same bytes must load to the same ids on every
//! platform, forever).
//!
//! Why authored instead of UUID (maintainer question, 2026-12-22
//! review): identity here is **content identity** — the byte wall
//! hashes objects, so an id that regenerates per export (random UUID)
//! would split one team into many identities across saves; UUIDs also
//! make review diffs opaque and force a side-car name map anyway. The
//! in-game editor (T-018) auto-proposes ids from display names, so
//! "authored" never means "hand-typed at a keyboard".
//!
//! Collision policy (the duplicate-import question): two files bearing
//! one object id in the same library **refuse** (cross-file check in
//! the loader); 006's "nothing overwrites anything" rules out silent
//! rename-on-conflict. Resolution is an author action — edit one id or
//! export one object elsewhere — never a loader decision.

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

#[cfg(test)]
mod tests {
    use super::*;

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
