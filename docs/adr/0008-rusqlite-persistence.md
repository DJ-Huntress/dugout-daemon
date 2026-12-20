# rusqlite from the MVP; persistence is boxscores + tapes, not save-states

We picked rusqlite (embedded, transactional, queryable history) over
JSON/flat files for the MVP so box-score history, game metadata, and **Tape**
storage land in one store that seasons/franchise later extend with
schedule/standings tables instead of replacing the layer. Per ADR-0005, what
gets *stored* is deliberately narrow: teams/roster configs, games, tapes,
boxscores — mid-game progress stays derived by re-simulation, never persisted
as state blobs.

**File topology (maintainer ruling, 2026-12-18):** ALL save data — the whole
Content Library and every league — lives in ONE SQLite file: a single
copyable, backup-able artifact. NOT one file per save or per league.
Extracting a specific league/team/game is the sanctioned import/export
system's job (spec 006 packs are its cousin), never raw-file surgery.
`PRAGMA user_version` migrations from day one; the `sim` crate never opens
the database (persistence adapter loads inputs, writes records). Acceptance
test adopted from prior art: copy the one file to a fresh checkout → replays
and leagues work.

## Considered Options
- JSON files now, DB when seasons arrive — rejected: box-score + tape
  formats would be designed twice, and relational queries over archives are
  core to "watch many games" being more than a toy.
- Postgres/other server DBs — rejected: a desktop game shouldn't require
  infrastructure.

## Conventions
WAL + `busy_timeout` at open, `BEGIN IMMEDIATE` for write transactions,
`prepare_cached`; DB access confined to the `persist` crate behind a plain
(sync) API — the sim core must not know SQLite exists. A `rusqlite-conventions`
project skill is drafted when P8 starts (known upstream skill gap, per
AGENTS.md). rusqlite is a libsqlite3-sys FFI wrapper — it is the first
target for ToB rust-review passes (unsafe-boundary/concurrency footguns).
