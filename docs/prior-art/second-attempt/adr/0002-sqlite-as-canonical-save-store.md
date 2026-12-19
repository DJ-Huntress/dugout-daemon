# SQLite as the canonical save store

Saves must be one understandable, copyable artifact for a non-technical user, and League-layer data (players, contracts, transactions, seasons) is relational from its first day. We store each save/league as a single `.sqlite` file, with the schema versioned via `PRAGMA user_version` and migrations from day one; rosters and Rulebooks exist only as text *interchange* (export/import for authoring, sharing, diffing), never as a second source of truth.

Consequences: journal mode stays the default rollback journal (or WAL checkpointed on close) so the file really is single on disk; the `sim` crate never opens the database — the persistence adapter loads inputs and writes Game Records.

Verified by: copy-one-file → fresh checkout → Broadcast replays the game (acceptance criterion of the wedge design).
