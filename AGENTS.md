# Persistent notes (AGENTS.md)

Read me first. This file is AUTO-LOADED every session — it holds only active
state, standing policy, and pointers. Full dated narrative lives in
`docs/HISTORY.md` (never auto-loaded; grep freely). Keep it that way.

## Era: agent-driven development (2026-12-19)

This repo is the single authoritative home for the code AND the design suite.
Agents write the code; the maintainer reviews.

## Division of labor
- **Agents write the code** — workspace setup, CI drafts, implementation,
  docs. **The maintainer reviews and provides design input**: diff review,
  grill rounds, ADR rulings, milestone gates. Every change to `main` lands
  by human merge.
- Flow: work on `agent/*` branches → PR → maintainer reviews/labels → human
  merge (merge commits, not squash — authorship is load-bearing). **Never
  push `main`; never rewrite pushed history.**
- **WIP PRs are the norm, not an escalation (maintainer ruling 2026-12-22):**
  a red gate (e.g. `cargo vet` awaiting a trust record) never justifies
  holding work local — push and open the PR **draft**, say what's red and
  why; branch protection is the merge gate, CI is information. Provenance
  records land on the branch that adds the dependency (all one story).
- **Accompanying work ⇒ stay draft until it lands (same ruling):** when a
  PR needs companion changes to be complete — a gated-file delivery (the
  agent proposes a patch; the maintainer lands it), a follow-up commit on
  the same branch, anything outside the agent's write permission — the PR
  is marked DRAFT until every piece exists, and companions are proposed
  INTO the same PR/branch whenever the trust model allows, not split into
  a second PR. Draft is the "don't merge me yet" signal that keeps one
  story reviewable end to end (lesson of the #28→#29 split: the CI steps
  belonged inside the doctrine PR's draft, not carried as separate work).
- Agent commits carry the project GitHub App's bot identity and the
  maintainer's `Co-authored-by:` trailer. That split IS the attribution
  record — do not fake, drop, or "clean up" either identity.
- Before requesting review, an agent self-reviews its own non-trivial diff
  (correctness vs spec-compliance axes; Rust security checklist for
  memory/unsafe/concurrency-shaped changes). Determinism quarantine
  (ADR-0029: sim-tree allowlist `{sim, content, libm, std}`) is CI-enforced
  from M1.
- Decision flow: agents propose, maintainer rules; every decision gets a
  dated `docs/HISTORY.md` entry (and an ADR when it clears the ADR bar).
  "Implement X" means implement X — with tests per `docs/TESTING-CI.md`
  tiers and a diff summary for review.

## Ground rules (guards, not preferences)
- **Never put infrastructure detail in this repository**: tokens, hostnames/
  IPs, local absolute paths, credential or sandbox mechanics, personal
  contact detail. CI scans for it; local hooks mirror the scan. If a note
  is about the machine rather than the game, it does not go in a tracked
  file.
- Machine-local posture (environment notes, security audits, tooling
  manifests) lives in gitignored local directories. Referencing that such
  notes exist is fine; quoting their content into public files is not.
- **Sandbox cargo home:** the agent sandbox cannot write to the home-dir
  cargo root; the project cargo home lives at `private/cargo-home`
  (gitignored; fully network-re-derivable, so never a backup obligation).
  `CARGO_HOME` is set there sandbox-wide — it also gives cargo-deny a
  writable advisory-db. Rationale + verification: HISTORY 2026-12-20.
- **Workflow YAML is human-delivered** (the platform refuses agent-app
  workflow writes by design). Propose workflow changes in chat/PR text; the
  maintainer lands them. **Gated-content proposals ship as reviewable file
  copies under `private/ci-proposals/`** (gitignored) — the maintainer looks
  for the file before the PR body (convention 2026-12-20). **Proposal
  artifacts are directly-applicable `.patch` files or whole modified
  files — never diffs embedded in markdown to copy out** (paste silently
  eats blank context lines; maintainer ruling 2026-12-22, HISTORY
  "proposal artifacts"). Files defining the checks or the trust record
  (`.github/workflows/**`, `supply-chain/**`, `Cargo.toml`,
  `rust-toolchain.toml`, `deny.toml`, `.gitignore`) are maintainer-gated —
  propose, don't land.
- **Never edit the README disclaimer block** (between its markers) or any
  prose that claims what a human did. Propose wording in chat.
- `cargo vet` green means **a current provenance decision is recorded** —
  audit or dated publisher-acceptance — never "proven safe" (ADR-0029). Red
  = an unprovenanced crate arrived or a window lapsed: stop and surface it.
  Never record stanzas/exemptions yourself — trust entries are maintainer-
  recorded; agents propose rationale + exact command.
- This repo uses the **SHA-256 git object format**: object ids are 64 hex
  characters. Never assume the 40-char SHA-1 shape in tooling, regexes, or
  comparisons; CI actions pins require checkout >= 6.0.3 accordingly.
- If a permission is denied — push rejected, 403, gate red — that is a
  guard working. Stop and report it; do not route around it with another
  tool, account, or transport.

## Active state (2026-12-31)
- **M0 COMPLETE** (2026-12-20): workspace spine merged (`4e357b2`), green
  5-cell spine on `main`, branch protection = all nine contexts required.
- **M1 COMPLETE** (2026-12-22 exit review, PASS): spec 001 P1 closed —
  T-004 ✓ (checkpoint-hash deferral to P2 reaffirmed), T-005 ✓, replay
  encoder ✓ zero-bless, manifest verifier ✓, double-run ✓ permanent CI
  gate, T-006 ✓ (witness `c35ce1a6…638f6e16`). Exit criterion verified on
  `71364ba`: 10/10 local gates + 9/9 CI contexts + 32/32 tests, both sides.
- **Now working: M2 first playable (headless-complete)** — build order
  RULED 2026-12-22 (full phase table: HISTORY "M2 build order ruled"):
  M2-0 ✓ → M2-1 ✓ (`08ae1fc`) → M2-2 ✓ (merged `ae75885`: `sim::game`
  T-007 machine, `BSIMCHK1` checkpoints — T-004 CLOSED; knob flip +
  ADR-0031 rename `designated_hitter`; vendored-rng property harness;
  golden digest `e1099f3e…`; four review rounds, rulebook corrections)
  → M2-3 rules pass ✓ (2026-12-24: OBR coverage matrix merged —
  `docs/specs/001-rules-appendix.md`; copyright gate held; new doors
  registered in IDEAS, others routed to existing tasks/knobs) →
  **T-008 + T-140 ✓ MERGED (PR #34, `5ae5179`)** → **T-009 ✓ MERGED
  (PR #35, `5142efb`: `sim::play` step-5 resolver — typed hits/errors/FC,
  force + go-around DP, nullification by non-emission, sac flies,
  tag-ups, steals/CS, WP/PB attribution, dropped-K composition, tip
  jeopardy; `PLAY_TYPE` verdict family + event causes = deviation 4;
  scorer family recorded ADR-0032)** → **T-010 ✓ MERGED (PR #36,
  `97ee018`: extras-until-winner + `sim::headless::play_game`
  (zero-decision AI-default), golden game walls (`DUGWALL1` test-local,
  manifest schema 2), game-channel double-run; ADR-0032; tie/auto_runner
  **ride T-157**)** → **T-011 ✓ MERGED (PR #37, `13e8abf`: `content::attr` §7 model v1 + `content::curves` (clamped
  multilinear, closed seam-mirroring slot registry, canonical
  `CURVE_TABLES` bytes); review round 2026-12-30 made the hitting block
  universal and deleted `fielding (mound)` (ADR-0033 addendum) —
  **unwitnessed** per ADR-0033: hash slots,
wiring, and first taste all ride T-016** → **T-012 ✓ MERGED
(PR #38, `fd6c9bf`: 2026-12-30 grill-RULED + review round — player
  entries inline-complete, `hitting` schema-mandatory,
  `pitching` elective; the 2026-12-22
  "separate object pinned alongside" clause SUPERSEDED in review, join
  law retired into structure; pitchers-only demo blocks, speed-club vs
  power-club identity, bands 25–85; ADR-0030 addendum — v1 in place;
  zero re-bless)** → M2-4 P3+P4 → M2-5 P5 → M2-6 feed/seats/tapes
  (T-165 tag at first schema). League format: JSON (ADR-0030, merged).
  rusqlite stays deferred
  (maintainer: files interim, DB is the user-facing single-file goal;
  sandbox lacks C headers — probe note JIT). Carry-in reuse queue (HISTORY 2026-12-19)
  ports review-first; two-way players QUEUED in ROADMAP rules-arc
  kickoff corpus.
- **Reuse note (M1):** the second attempt (`DJ-Huntress` archive repo, kept
  private) already built a vendored xoroshiro128++/splitmix64 RNG and a
  golden-replay bless harness (T-004-adjacent). Port reviewed, don't
  blind-copy; its design docs are archived under `docs/prior-art/`.
- **Working title: Dugout Daemon** (final name + trademark/domain check due
  before release #1 at M4; naming pool + kill list: HISTORY "Naming rounds
  2–5").
- **W-ART (artist convocations / Asset Contract):** external calendar;
  zero code dependency (ADR-0016 mannequin-first). Contract must carry:
  face-bone clause, UMPIRE role, palette placeholder, font/glyph coverage
  (ADR-0028). Start trigger: maintainer green-light.
- **Counters: task IDs from T-169; ADRs from 0034.**
- **Idea flow:** new ideas → triage via `docs/IDEAS.md` (litmus: touches a
  protocol surface AND late would be expensive → grill now; else park with
  home+trigger). Grill queues live in ROADMAP's trigger table.

## Reversibility ledger — what actually becomes one-way (2026-12-17)
Standing answer to "do current decisions cut off future ideas?": **nothing
in the stack is one-way until a ratchet crosses.** Every ADR/stance is
revisitable via superseding ADR. Exactly FOUR future ratchets: ① public
release + MIT (ROADMAP M4 = release #1 at observer league — scheduled,
deliberate, small; NOTE 2026-12-19: the DESIGN DOCS are public now, but the
MIT ratchet means SHIPPED CODE + named release — ledger unchanged);
② tapes/saves in users' hands; ③ commissioned art; ④ external platforms.
Until a ratchet is crossed, any "this forecloses X" must be a NAMED,
unlockable door, never a silent wall.

**Cost is information, never a disqualifier (maintainer ruling,
2026-12-30):** the ledger tracks EXTERNAL ratchets only. Internal cost —
re-blesses, witness moves, thawing a thaw, re-survey — must NEVER veto
the better product: the test wall (gates, goldens, double-run) exists
precisely so changing frozen things late fails loud, never quiet, and
zero external users hold anything pre-ratchet. "That gets expensive
after T-016" may decide *when/how*, never *whether* — if superseding a
freeze makes the game better, the ruling is DO IT.

## Standing policies
- **No-degradation rule (2026-12-20, maintainer ruling):** an agent must
  NEVER degrade or skip a verification gate because the sandbox can't run it
  — missing tool, blocked exec/linker, unreachable service. Surface the
  limitation to the maintainer, who rules on how to proceed. Local mirrors
  of CI gates must hard-fail on missing prerequisites, never substitute a
  weaker check. Degraded testing is useless testing.
- **Grilling/interviews = question-tool rounds:** ≤4 questions per call;
  frontier >4 → stack calls until every frontier question is asked, then
  STOP, summarize, re-plan; a queued round's contract is ALL questions
  before anything else; recommended option first with "(Recommended)" +
  reasoning in descriptions; open-ended questions stay in chat.
- **Skill/tooling gaps:** notice an uncovered task area → name it, research
  options, apply the local review bar (provenance, scripts scanned, exact
  pins — the pinned-copy manifest lives in the gitignored tooling notes),
  get maintainer approval before installing anything.
- Persistence: rusqlite, not sqlx (ADR-0008). Dependencies per
  `docs/DEPENDENCIES.md` — a dependency without a ledger row is a review
  violation.
- **Privacy gate:** nothing from the gitignored local-notes directories may
  enter tracked files — check diffs before commit; a leaked
  credential-posture detail is a security incident, not a typo.
- **Prose cleanliness / typos (2026-12-22, maintainer ruling):** surface
  typos findings rather than leaving files dirty — fix real misspellings,
  and fix checker false positives at their mechanism (shape/region rules or
  evidenced exact identifiers) with a provenance comment, never broad
  exclusions or word-list entries. `docs/HISTORY.md` carries the doctrine;
  `_typos.toml` is the policy of record and is not a gated file.

## Context hygiene (ratified 2026-12-18 — budgets for a 262k local context)
- **This file ≤ ~16KB / 4k tokens.** Session narratives go to
  `docs/HISTORY.md` the day they happen; only promote a line into Active
  state if a cold session NEEDS it.
- **NEVER full-read `docs/prior-art/OLD_SPEC.md`** (~137k tokens = 52% of
  window). Grep + slice reads only; its distilled value already lives in
  IDEAS/ADRs. Same caution for the whole prior-art tree; handling notes:
  `docs/prior-art/README.md`.
- On-demand watch-thresholds (split/trim when crossed): IDEAS ~65KB,
  GLOSSARY ~40KB, any spec ~30KB. Prefer grep-first reads over splitting
  healthy files.
- Working docs map: `docs/ROADMAP.md` (order+triggers) → `docs/specs/NNN-*`
  (what) → `docs/adr/` (why) → `GLOSSARY.md` (words) → `docs/IDEAS.md`
  (parked+triggers) → `docs/HISTORY.md` (narrative) → `docs/DEPENDENCIES.md`
  (+ deny.toml / supply-chain/, ADR-0029) → `docs/TESTING-CI.md` (test
  tiers, CI matrix, flake/fuzz policy, M4 release gate, M0 checklist §9).

## Conventions for future sessions
- Durable NEW facts: promote to this file only if they change Active state
  or standing policy; otherwise they belong in HISTORY.md (dated), ADRs,
  IDEAS, or spec amendments.
- Commit in small coherent steps; message = one-line summary + dated
  rationale when a decision rides along. Append-only history is the
  archaeology tool — `main` and merged history are NEVER rewritten.
  Exception (maintainer ruling 2026-12-31, stacking policy below):
  an OPEN `agent/*` PR branch may be rebased + force-pushed onto its
  updated stack base when a lower PR's commits were amended in review
  — the rewrite is only ever of still-open, unmerged agent work.
- **Stacked branches are the norm for tangent work (maintainer ruling
  2026-12-31; supersedes the 2026-12-20 "merge first, then branch
  from updated main" procedure):** when a tangent spawns while a PR
  is open (review finding, adjacent docs, unrelated small change),
  cut the new branch from the OPEN PR's tip and open its own PR on
  top — several PRs open at once is the normal state, and the
  maintainer merges sequentially bottom-up; each PR's diff is then
  exactly its own commits. Branching in parallel off stale bases
  (guaranteed HISTORY-top clashes) is what this replaces. Collision
  resolution is delegated to agents: rebase the affected open stack
  member(s) per the exception above. Verified side effects of this
  era: merged PRs auto-delete their branches on origin; prune merged
  local copies on sight.
