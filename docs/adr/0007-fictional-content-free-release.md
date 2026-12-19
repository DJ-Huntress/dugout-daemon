# Fictional rosters by default; free public release; no MLB data or marks

This ships publicly (free, GitHub/itch) with no revenue, so there is no path
to an MLB license and no legal budget to argue about one: real team and
player names would be trademark exposure with zero upside. We decided all
shipping content is fictional (two **Demo Teams** plus a generated **Roster
Pool**), with the attribute schema and importer seam designed so users may
later map real-world data in for personal/offline use at their own risk.

## Consequences
- The **attribute model** must stay import-friendly (documented mapping to
  common stat-source shapes) even though the importer itself is deferred.
- Fictional names must be generated/chosen to avoid resembling real players
  or franchises; the generator gets a denylist as a requirement, not a
  nicety.
