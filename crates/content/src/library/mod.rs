//! Content Library object model (spec 006 §2, ADR-0017) — the pure,
//! dependency-free half of the T-164 library-seed slice.
//!
//! Storage and serialization live in `persist` (the persistence crate,
//! the C/serde boundary); this module owns **what a valid library object
//! is**: ids, the Rules Profile v1 honest superset (ADR-0025 / T-156),
//! two-tier rosters (ADR-0024 / T-153) and leagues that pin content by
//! value (ADR-0009 at league scale). Validation is collect-all: a loader
//! that reports one error at a time hides evidence (the checker-that-
//! stays-silent doctrine, inverted — here it's the checker that stops
//! early).

pub mod attrs;
pub mod ids;
pub mod league;
pub mod profile;
pub mod roster;
pub mod team;

use std::fmt;

/// One validation finding: a human-readable object path plus the reason.
/// Paths are dot-joined (`league.teams[3].roster[2].primary`) so a loader
/// can point an editor or a CI log at the exact offending field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    /// Dot-joined path to the offending field, e.g. `profile.gameday_roster_size`.
    pub path: String,
    /// Why this value is not accepted, phrased for an author, not a log.
    pub message: String,
}

impl ValidationError {
    #[must_use]
    pub fn new(path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            message: message.into(),
        }
    }

    /// Re-home an error under a different path, message unchanged —
    /// the loader remaps model-level paths onto the file paths an
    /// author sees; `ContentId::record` re-homes construction
    /// failures onto the field they came from (2027-01-01 review
    /// round).
    #[must_use]
    pub fn with_path(mut self, path: impl Into<String>) -> Self {
        self.path = path.into();
        self
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.message)
    }
}

/// Accumulates findings across an object graph (collect-all, never
/// fail-first).
#[derive(Debug, Default)]
pub struct ErrorSink {
    errors: Vec<ValidationError>,
}

impl ErrorSink {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, error: ValidationError) {
        self.errors.push(error);
    }

    /// Convenience: push only when a condition is violated.
    pub fn reject_if(&mut self, violated: bool, error: impl FnOnce() -> ValidationError) {
        if violated {
            self.errors.push(error());
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    #[must_use]
    pub fn errors(&self) -> &[ValidationError] {
        &self.errors
    }

    /// Consume into the found errors (loader boundary).
    #[must_use]
    pub fn into_errors(self) -> Vec<ValidationError> {
        self.errors
    }
}
