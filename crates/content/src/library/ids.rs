//! Stable opaque library ids (spec 006 §2: "stable opaque ID + mutable
//! display name"). Ids are authored explicitly in content files — never
//! derived from names, never generated from wall-clock or randomness
//! (determinism: the same bytes must load to the same ids on every
//! platform, forever).
//!
//! Why authored instead of UUID (maintainer question, 2026-12-22
//! review, second pass — the first answer here overstated): identity
//! is a **stable reference**, not identity metaphysics. A create-time
//! UUID would satisfy determinism (the true rule is *never generate ids
//! at load*; generating once at creation and shipping it in the bytes
//! is equally legal). Authored-but-readable ids won on ergonomics:
//! diffs, logs, and hand-authored files stay legible, and the in-game
//! editor (T-018) auto-proposes ids from display names, so "authored"
//! never means "hand-typed at a keyboard".
//!
//! The stability that matters lives in what references the id
//! *downstream*: box-score history and tapes (T-121) key stats by id,
//! so a player's career survives being imported between saves. That is
//! also why collision resolution is refuse-then-authored, never silent
//! regenerate-on-import: rewriting ids on conflict would split one
//! shared player's career across two identities invisibly. The
//! friction that creates — iterating variants of a team means new ids
//! per copy — is real, and the answer ruled here is a VERB, not a
//! policy flip: "duplicate as new" in the editor (fresh ids
//! auto-generated) and an explicit import copy-mode ("these are mine
//! now"). Regeneration belongs to author intent, recorded as such.
//!
//! Collision policy (the duplicate-import question): two files bearing
//! one object id in the same library **refuse** (cross-file check in
//! the loader); 006's "nothing overwrites anything" rules out silent
//! rename-on-conflict. Resolution is an author action — the duplicate
//! verb, editing one id, or exporting one object elsewhere — never a
//! loader decision.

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
