# In-game editor first; external editing deferred — but the data model is exportable by construction

The spreadsheet-workflow motivation could have produced an external-files
product with a thin in-game viewer. We decided the reverse: **the in-game
editor is the first-class, v1 authoring surface** — roster grids, league
and rules designers, text/name editors, advanced curves editor with a
calibration probe — and the comfortable-outside-editing phase (lossless
CSV/XLSX round-trip, diff-preview imports) arrives *after*, as an extension.
To make "later" cheap instead of "re-architecture," the data model is
**exportable by construction**: library objects are pure data with stable
opaque IDs and zero editor-only state, and a permanent round-trip property
test (library ⇄ pack format) guards losslessness every CI run. Mid-season
edits route through league-ops commands (checked, tape-logged), so the
editor is also the manual transaction tool ahead of franchise mode.

## Considered Options
- External-first (files + validator, editor later) — rejected despite being
  the cheapest route: the stated ideal is "everything doable in-game," and
  an in-game table editor doubles as the living proof of the export format.
- Both phases in one spec — rejected: the spreadsheet *workflow* UX
  (Excel failure-mode defense, diff previews) is a product surface of its
  own; parking it keeps 006 honest.

## Consequences
- 006 is the largest UI build in the stack; scope cuts must come from
  depth within editor groups, never by removing a group (every surface
  left out silently becomes "edit a JSON by hand," betraying the ideal).
- The deferred spreadsheet phase may NOT change storage semantics — if it
  needs to, that's a spec-006 bug surfaced late, not a license to drift.
