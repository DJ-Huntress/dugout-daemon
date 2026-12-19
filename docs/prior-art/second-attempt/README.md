# second-attempt archive (docs/prior-art/second-attempt/) — NOT the current spec

A prior attempt at this project (Dec 2026, pre-dating `docs/specs/001–007`).
Archived 2026-12-18 for reference. Nothing here is authoritative; the live
spec suite lives in `docs/`. `archive/OLD_SPEC.md` is the *first* attempt;
this is the second, smaller one — but its ADRs record real spike evidence and
sharper framings than their size suggests.

Salvage triage 2026-12-18 (details promoted into `docs/IDEAS.md` §
"second-attempt mining"; AGENTS.md carries the dated entry):

| file | verdict | why |
|---|---|---|
| adr/0003 + 0005 (dice decide, analytic flight, "A decides, B stages") | **SALVAGE — evidence** | Executed 280-play spike: determinism incl. thread-invariance, 10 ms vs 200 ms/game, 6 cm mean divergence, Rapier discipline list. Prior art for our physics-ladder Door 3 / T-029 spike |
| adr/0007 + design/rulebook-model (variant menus, ten hooks, "not yet, never no") | **SALVAGE — structure** | Adjudication-variant architecture for our rules arc; Rules Profile has knobs, nothing has hooks |
| adr/0008 + design/calibration-baselines | **SALVAGE — checks** | No-orphans audit, no-silent-constants, baselines-are-checks-not-causes, provenance blocks, coefficient-perturbation negative test |
| adr/0006 (capped attributes) | **SALVAGE — hygiene** | No outcome-stat attributes (calibration tautology), no matchup-split sets (one dial + platoon knob), ≤3 condition-gated Traits — editor guardrails for 006 |
| adr/0009 + design/at-bat-atom (pitch loop + replaceable contact draw, draft0 versioning) | **SALVAGE — pattern** | Exactly our physics Door 2 seam stated as code architecture; draft0 discipline for pre-calibration coefficients |
| adr/0002 (single-file save, PRAGMA user_version, sim never opens DB) | **SALVAGE — UX** | One save = one copyable artifact; adapter pattern matches our sim/persist split |
| design/watchable-game-wedge, replay-harness-skeleton | mine lightly | Golden-gate-before-decisions sequencing; eyes-on sign-off acceptance style |
| adr/0001, adr/0004, GLOSSARY.md | discard-to-archive | Practices already ours (glossary+ADRs; Bevy; their vocabulary) |

Do not import wholesale: their physics spine as default (ADR-0003 hybrid
stands), their vocabulary, their baseline data versions.
