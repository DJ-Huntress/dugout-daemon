//! rusqlite persistence (ADR-0008): boxscores, tapes, configs; canonical
//! league state (ADR-0009). The sole crate where `unsafe` may appear
//! (FFI boundary), and query text lands behind the build-time
//! prepare-check convention (HISTORY 2026-12-20).
//!
//! M2 interim (maintainer ruling 2026-12-22): the user-facing store is
//! the SQLite DB — one file a player backs up and moves — but files are
//! the interim store until rusqlite arrives. This crate owns that whole
//! seam: [`library`] reads JSON library bytes today; the same bytes will
//! feed the DB import tomorrow, unchanged (ADR-0030).

pub mod library;
