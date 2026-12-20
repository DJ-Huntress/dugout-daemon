//! rusqlite persistence (ADR-0008): boxscores, tapes, configs; canonical
//! league state (ADR-0009). The sole crate where `unsafe` may appear
//! (FFI boundary), and query text lands behind the build-time
//! prepare-check convention (HISTORY 2026-12-20).
