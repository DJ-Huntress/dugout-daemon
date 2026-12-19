# Rules, probability curves, and calibration targets are data

We intend several ways to play (Modern MLB default with universal DH/26-man;
old-school run environments; possibly eras) on one engine, and we want
tuning changes to be reviewable diffs with CI gates. We decided rules
toggles live in named **Rules Profile**s, probability mappings in versioned
curve tables, and league realism targets in named **Calibration Preset**s —
all data, hashed into the **Tuning Hash** — rather than being compiled
constants sprinkled through the rules engine.

## Consequences
- The engine implements a rule *language* (toggles + profiles), not an era;
  a new historical mode is a new profile + curve preset, not a fork. The
  engine code itself is still code — "Rules Profile data" means the knobs,
  not arbitrary rule logic (no modding DSL in MVP scope).
- Every tuning change is a table diff + hash bump; the batch harness in CI
  is the arbiter of whether a curve change is "realistic enough".
