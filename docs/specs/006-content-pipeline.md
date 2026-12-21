# 006 — Content Pipeline: Library, Editor, Packs

- **Status:** Draft for implementation (design grilled to closure 2026-12-17)
- **Builds on:** spec 001 (attribute model, generator, Tuning Hash),
  ADR-0006 (rules/curves as data), ADR-0009 (by-value config snapshots —
  promoted to league scale here), ADR-0007 (fictional posture; denylist).
  New ADRs: 0017 (library-first content, no base content), 0018
  (in-game editor first; spreadsheet phase deferred; exportable-by-construction).
- **User decisions of record:** modding is first-class; **in-game editor
  FIRST** (external spreadsheet workflow deferred but designed-for);
  **no base content** — the user's library is the content universe;
  nothing overwrites anything.

## 1. Statement

The game ships with zero base content. Users author and import everything
into a **Content Library** of objects — teams, rosters, leagues, rules
profiles, calibration presets, text templates, name lists, curve sets —
limited only by disk. "Packs" are the import/export format for library
objects, never overlays. The in-game editor is the primary authoring
surface; comfortable bulk editing outside the game (spreadsheets) is a
named later phase that the data model must already support.

## 2. Content Library architecture (ADR-0017)

- **Library objects:** stable opaque ID + mutable display name; pure data,
  **zero editor-only state** (exportable-by-construction — an automated
  round-trip test proves every object serializes losslessly through the
  pack format, forever).
- **Nothing overwrites anything:** unlimited instances; install collisions
  keep both (rename affordances); duplicate-to-variant is a first-class
  verb.
- **Tiny immutable core** (outside the library, not content):
  fictional-name **denylist** (generator post-filters; never moddable —
  real-names packs are an author's legal posture per ADR-0007, never our
  shipped content), event/params schema keys (text templates bind to them),
  and built-in **calibration presets** — copyable into the library,
  originals fixed so the CI harness keeps one yardstick.
- **Pin-by-value + adopt:** leagues snapshot referenced objects by value at
  creation (ADR-0009 pattern, league scale). Editing a library object never
  changes an existing league; an explicit **"adopt current version"**
  action opts in. Networked games are content-agnostic automatically:
  joiners receive the host's snapshot regardless of their own library.
- **Cold boot:** league wizard (name/size/vibe → generated content) plus a
  deterministic, checked-in **example league** — deletable library content
  that doubles as the CI boot smoke test. The wizard gains a **roster priming
  step**: Generate (default) | **Fantasy Draft** (playable; engine in 002 S-C,
  tasks T-141/T-142).

## 3. The editor (006's main product surface; ADR-0018)

Full CRUD, all authorable groups:

- **Roster grid:** table-style team/roster/attribute editing (spreadsheet-
  adjacent UX in-game; also proves the future export format).
- **Leagues & rules:** schedule/league wizard as an editor surface;
  rules-profile designer over ADR-0006's toggles ("invent your own ruleset").
- **Ballpark:** park-facts editor — walls incl. foul-ground position and
  height, elevation, surface zones, roof, ground-rule lines, default
  weather/wind (park factors per IDEAS 'bespoke parks'); geometry and
  textures stay the 005 art lane (old_spec_3 editor ask, 2026-12-22).
- **Text & names:** play-by-play/broadcast label template editor with live
  preview (templates bind schema keys — early gift to future i18n);
  name-generator list editor; denylist shown read-only.
- **Curves (advanced tier):** probability/tuning table editor gated behind
  an explicit advanced flag, with an automatic **calibration probe** on
  save: harness-lite (≈200 headless games) report — "your league averages
  11.2 runs/game; the modern preset band is 4.0–5.2" — warns, never
  blocks.

**Mid-season edits route as league-ops commands:** legality-checked,
League-Tape-logged, deterministic. The editor doubles as manual
trades/roster-surgery ahead of 002's franchise transactions. Editor UX
floor: per-object undo, autosave, validation panel with human-readable
errors.

## 4. Packs (distribution format)

- **Format:** folder or zip + required manifest `{id, name, version,
  format_version, author, license, provenance, contents[]}`; plain-vanilla
  serialization of library objects (human-readable JSON/TOML-class; NOT yet
  spreadsheet-optimized).
- **Import:** schema-validated before load; size caps; **data-only
  forever** — no executable logic, ever (determinism + safety); collision
  policy keep-both; actionable error report.
- **Export (ships v1):** any library object(s) → pack file — distribution
  without a hosting service. Sharing = send the file; we host nothing.
- **Integrity:** pack `id+version+content-hash` participates in the
  **Tuning Hash** — a modded league's tapes refuse replay under swapped
  packs, same discipline as engine version bumps (ADR-0002/0005 lineage).

## 5. Amendments to prior specs (recorded)

- **spec 001 / T-012:** the two hand-tuned demo teams become harness
  fixtures and the example-league's seed content, not shipped base content.
- **spec 002:** "custom league creation beyond presets" is now OWNED here
  (league wizard + editor), no future home needed.
- **spec 005:** art assets (parks, textures) remain the one deferred
  moddable surface; when they arrive, art packs live behind the Asset
  Contract, and rendering a game whose snapshot references missing art
  degrades to mannequin materials.
- **spec 003:** unchanged; content ships with the game via snapshots.

## 6. Deferred (named)

Spreadsheet round-trip **workflow** (CSV/XLSX templates, lossless
round-trip, diff-preview imports, Excel-hostile-ID-proofing beyond stable
IDs) — next phase, data model already ready for it; community index
browser; workshop-style hosted distribution; art packs (005 gate); i18n
tooling (community text packs already enable translation-by-file; tooling
deferred); logic/script mods (**never**, unless a future trunk revision
re-opens it — determinism + safety line).

## 7. Testing

- Round-trip property test (T-126): every library object ⇄ pack format,
  byte-stable semantics; guards exportable-by-construction forever.
- Content e2e (T-127): editor → create league → sim season → mid-season
  editor surgery → tape/records integrity + league-ops log assertions.
- Example-league CI boot smoke test (T-112) every build.
- Calibration probe determinism (fixed seeds; report golden).
- Pack import negative tests: schema violations, size caps, collisions,
  manifest provenance required.

## 8. Worklist (continues from 005's T-108)

### A — Library core
- [ ] T-109 Library object model: types, opaque IDs + display names, serialization; exportable-by-construction rule enforced by test
- [ ] T-110 Immutable core: denylist + schema keys + built-in calibration presets; copy-to-library actions
- [ ] T-111 League snapshots: pin-by-value + 'adopt current version' flow + drift indicator UI
- [ ] T-112 First-boot league wizard + checked-in example league + CI boot smoke test
- [ ] T-113 Content crate refactor: ALL game content loads from the library (demo teams → fixtures/example per §5)

### B — Editor
- [ ] T-114 Editor framework: CRUD, per-object undo, autosave, validation panel
- [ ] T-115 Roster grid editor (table-style)
- [ ] T-116 League editor: schedule wizard surface + schedule-spec designer
- [ ] T-117 Rules-profile designer (toggles as data; profile fork/clone)
- [ ] T-118 Text-template editor (live preview) + name-list editor (denylist read-only)
- [ ] T-119 Curves editor (advanced gate) + calibration probe report (harness-lite, warn-only)
- [ ] T-120 Mid-season edits → league-ops commands (legality, League Tape log, determinism test)

### C — Packs
- [ ] T-121 Pack format + manifest schema (folder/zip; required fields incl. license/provenance)
- [ ] T-122 Pack import: validation, size caps, data-only enforcement, keep-both collisions, error reports
- [ ] T-123 Pack export: library objects → shareable pack files
- [ ] T-124 Tuning Hash participation: pack id+version+hash in hash; mismatch guards on load/replay
- [ ] T-125 Pack manager UI: install, list, remove, provenance display

### D — Verification & docs
- [ ] T-126 Round-trip property tests (library ⇄ pack)
- [ ] T-127 E2E: editor league → season → mid-season surgery → integrity assertions
- [ ] T-128 Pack-author docs: format guide, denylist/legal posture note, calibration-probe reading
