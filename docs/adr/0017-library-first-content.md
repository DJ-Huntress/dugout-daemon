# Library-first content: the game ships no base content, and leagues pin content by value

Every sim before us ships an official league and lets mods layer over it.
We decided the opposite, because the game is an authoring tool as much as a
player: the user's **Content Library** is the entire content universe
(teams, leagues, rules profiles, presets, text, name lists, curves —
unlimited, nothing overwrites anything), and a "pack" is just the
import/export format for library objects — never an overlay on sacred base
data. Only a tiny **immutable core** stays outside: the fictional-name
denylist, schema keys, and built-in calibration presets (copyable; originals
fixed so CI keeps a yardstick). Leagues snapshot their content **by value**
at creation (promoting ADR-0009's per-game pattern to league scale), so
library edits can never mutate an existing league, save, or tape; updating a
league is an explicit "adopt current version" action.

## Considered Options
- Base league + overlay mods — rejected: the base/overlay distinction is
  exactly where save corruption, collision rules, and "which version is
  real" ambiguity breed.
- Layered overrides from day one — rejected: spreadsheet-hostile, and
  merge semantics is a second product.

## Consequences
- Zero-content cold boot is a UX obligation: league wizard + a deleteable,
  deterministic example league (also our CI boot smoke test).
- Network joins need no content negotiation — snapshots travel with games;
  missing art degrades to mannequins.
- Everything content-shaped in later specs (franchise transactions, art
  packs, spreadsheet workflows) is a feature *of the library*, not a new
  architecture.
