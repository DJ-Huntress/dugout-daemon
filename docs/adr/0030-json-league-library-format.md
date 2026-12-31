# ADR-0030: League library format — JSON v1, directory-of-objects, strict envelope

- **Status:** Accepted (2026-12-22, T-164 slice)
- **Narrows:** spec 006 §4 ("JSON/TOML-class" → JSON, for shipped files)
- **Depends on:** ADR-0017 (library-first), ADR-0024 (two-tier rosters),
  ADR-0025 (honest-superset profiles), ADR-0002 (determinism)

## Context

The M2 interim store was ruled to be loose files (maintainer 2026-12-22):
the user-facing end state is the single-file SQLite DB, but files are
the seed, the interchange, and the library's human-editable face until
rusqlite arrives. The format question was deliberately deferred from
M2 planning to *this* slice — the moment bytes exist on disk, an example
league is checked in, and future pack/export (T-121) and DB import will
consume the same bytes. That is the point where the choice stops being
cheap to revisit.

## Decision

**JSON, `format_version: 1`, directory-of-objects per league.**

- **Files:** `league.json` (required, self-contained — profile and team
  rosters pinned BY VALUE per ADR-0017), `profile.json` and
  `team.<slug>.json` (optional standalone library objects). Anything
  else in the directory (READMEs, editor scratch) is ignored.
- **Envelope:** every file carries `format_version` (exactly the value
  this build reads — v2 files must refuse here forever; a bump means a
  new reader path, never a relaxed old one) and `kind`
  (`league` | `team` | `profile`).
- **Strictness:** unknown fields refuse (`deny_unknown_fields`). A
  format that silently swallows new keys lies to old readers. Constrain
  carried into the DTOs: no `#[serde(flatten)]` (serde forbids the
  combination — profiles nest instead).
- **Tokens:** enums travel as stable snake_case strings (`right`,
  `switch`, `shortstop`, `canonical`…). Names on the wire are frozen
  independently of Rust variant renames.
- **Ids:** the `ContentId` charset `[A-Za-z0-9._-]`, authored (no
  loader-generated ids), filename-safe by construction.
- **Loader posture:** collect-all errors with author-rooted dot-paths;
  directory reads sorted so file order never becomes content luck.

## Considered Options

- **TOML** — nice comments for hand-editing, but comments die on every
  round-trip, nesting gets verbose for rosters, and JSON round-trips the
  full data model exactly (this was the 006 §4 narrowing rationale).
  TOML may return strictly as an import-time editor front-end; that
  would not change what lands on disk.
- **Single bundled file per league** — bundles are the DB's job (the
  end-state single file); loose objects keep library semantics (one
  file = one object = one diff = one pin).
- **Binary (pack v0) now** — density is irrelevant at library scale;
  text diffs in review are worth more. `T-121` packs may compress or
  binary-encode later, reading these bytes at the boundary.

## Consequences

- `crates/persist/tests/data/example-league/` is **law corpus**: its
  shape is the format spec in practice; changing bytes without a format
  decision is a spec violation, and the loader's negative battery is
  the enforcement.
- The rusqlite import path consumes loader *output*, not file paths —
  the DB's arrival will not touch this format, and pack/export (T-121)
  will emit/ingest through the same DTO seam.
- Fictional-content rule (ADR-0007) applies to fixtures: example
  people, teams, and leagues are invented; a real name in fixture bytes
  is a review reject.

## Addendum (2026-12-30, T-012 review ruling): attrs joined in place at v1

The T-012 demo teams put attributes on the wire **inside the player
entry**: each `players[]` element carries `hitting` (required — the
universality ruling is schema law) and optional `pitching`, in both
`team.<slug>.json` and the league's pinned copy. The grill's original
sibling-list shape and the 2026-12-22 "separate object pinned
alongside" ruling were **superseded the same day, in review**: a
player is one object; the pair-split only bought a join law
(coverage/duplicates/orphans) that inline makes structural.

This remains a v1 in-place evolution, **not** a `format_version` bump:
the bump doctrine protects external readers, and no build outside this
repo has ever read or written these bytes. The doctrines it touches
keep their full force: unknown fields still refuse (including inside
the inline blocks), the envelope is unchanged, and the kind registry
stays closed — attributes travel inside team objects, where rosters
already live.

Load law (T-012 grill + review ruling): hitting is schema-mandatory
per player (absence is a serde refusal naming the file); value law is
`content::attr`'s (0–100, off-scale refuses, never clamps); role
sanity — `primary: pitcher` requires a pitching block — reports
above structure, collect-all, at the owning player's path. The
negative battery is the enforcement, as ever.
