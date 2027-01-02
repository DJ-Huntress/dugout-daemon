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
- **No crash-to-desktop (2027-01-01 review ruling):** library and
  game-adjacent code returns errors; it does not panic. `panic!` is
  for test failure reports only — static gates enforce
  (`clippy::panic`/`unreachable` denied outside tests at every crate
  root); "can't fail" values are built infallible by declaration
  (see `ContentId::error_placeholder`), never validated-then-panicked.
  When an API could fail, it is fallible even if today's inputs say
  it won't.
- **No un-linted panics (2027-01-01 review ruling):** `catch_unwind`
  is not a substitute for fixing panics — it hides the crash, and
  under `panic=abort` it is a false sense of security. If a panic
  path can't be caught by the static clippy deny (`clippy::panic`/
  `unreachable` are denied outside tests per crate root; `unwrap_used`/
  `expect_used`/`todo`/`unimplemented` are denied everywhere), surface
  it for review rather than wrapping the call site.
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

## Active state (2027-01-02)
- **M0 ✓ M1 ✓** (exit reviews PASS 2026-12-20 / 2026-12-22; branch
  protection = all nine contexts required; spec 001 P1 closed.
  Milestone detail + full merge ledger: HISTORY 2026-12-31
  "Active-state demotion").
- **Now working: M2 first playable (headless-complete)** — build order
  RULED 2026-12-22 (phase table: HISTORY "M2 build order ruled").
  M2-0 → M2-3 and **T-008/T-140/T-009/T-010/T-011/T-012 all ✓ MERGED**
  (per-task record: spec 001 task ledger + dated HISTORY; merge shas:
  HISTORY ledger line above). Unwitnessed posture holds per ADR-0033:
  the sim reads no attrs/curves — wiring, hash slots, first taste ride
  T-016. **T-013 ✓ MERGED 2027-01-01** (`0ccc2e5`) · **T-014 ✓ MERGED
  2027-01-02** (`a0ca7ad`; #46 + three review rounds, 14 comments —
  grill + per-task record: spec 001 ledger; round laws of record:
  HISTORY "T-014 review round") → **Next: T-015** (real numbers: the
  preset payload + CI green ride it, per the T-014 grill ledger) →
  **T-016 = THE witness event** (ADR-0033
  co-motion: slot fill + bump + re-bless, one loud commit; manifest
  single-schema ruling rides its bless grill — IDEAS). Then M2-5 P5 →
  M2-6 feed/seats/tapes (T-165 tag at first schema).
- **Carry-ins:** league JSON (ADR-0030); rusqlite deferred (files
  interim, DB is the user-facing single-file goal; sandbox C-headers
  — probe note JIT); reuse queue ports review-first (prior-art tree:
  read its README first); two-way players QUEUED in ROADMAP rules-arc
  kickoff corpus.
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
- **GitHub review rounds (maintainer ruling 2027-01-02, first full
  use T-014 #46 — keep using them):** review = line comments in a
  SUBMITTED review; fetch ALL of `pulls/{n}/comments` first (rounds
  are answered as a batch — comments accumulate). Answer threaded via
  `pulls/{n}/comments/{root}/replies` (field `body`). Agent conduct:
  reviewer right → code change; reviewer wrong → push back with the
  reasoning; unsure → ask in-thread, never assume. A thread may take
  several replies to converge. **The maintainer resolves threads —
  the agent never resolves.** Merge stays human-only. Transport
  gotcha: an unsubmitted ("pending") review is invisible to every
  API — if the UI shows comments and the API shows none, ask for
  Submit before acting.
- **Privacy gate:** nothing from the gitignored local-notes directories
  may enter tracked files — check diffs before commit; a leaked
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
- **Milestone closure = demotion event (2026-12-31):** when a milestone
  or task merges, move its Active-state prose to HISTORY the SAME DAY
  — this file keeps a one-line cursor (DONE / NEXT / must-not-miss)
  plus the merge sha. Active state is a cursor, not a log;
  completed-task narrative belongs in the spec task ledger + HISTORY.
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
  tiers, CI matrix, flake/fuzz policy, M4 release gate).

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
  top — several PRs open at once is the normal state; each PR's diff
  is then exactly its own commits. **Collapse by merging DOWN
  (maintainer practice, 2027-01-01, replaces bottom-up):** merge the
  top PR into its next-lower branch (that PR closes as its commits
  fold in), repeat until one branch remains, then merge that to main
  ONCE — the stack NEVER needs rebase/force-push, because a lower PR
  merging never orphans the branches above it (rebasing stays the
  accepted tool for down-branch changes when they're warranted, per
  the exception above). Merge commits keep every commit's attribution
  either way. Branching in parallel off stale bases
  (guaranteed HISTORY-top clashes) is what this replaces. Collision
  resolution is delegated to agents: rebase the affected open stack
  member(s) per the exception above. Verified side effects of this
  era: merged PRs auto-delete their branches on origin; prune merged
  local copies on sight.
