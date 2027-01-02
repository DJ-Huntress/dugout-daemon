# Decision log (rotated from AGENTS.md)

Full dated narrative of every decision & finding — the session record.
AGENTS.md keeps only active state and standing policy (context-hygiene split,
2026-12-18). Newest first. Nothing here is auto-loaded; grep freely.

## 2027-01-02 — T-014 MERGED `a0ca7ad` (#46); GitHub review workflow ratified standing policy

T-014 landed as a merge commit: 13 commits (4 task + 9 review-round).
Cursor moves to T-015 (real numbers: the preset payload + CI green
ride it, per the grill ledger). The task's review history doubles as
the workflow's first full exercise: three rounds, 14 line comments —
three reviewer corrections adopted outright (foul-tip fixture,
lossy-path retargeting, flag-as-text), two pushes-back accepted
(wrongly-anchored dropped-K comment, foul-fly-vs-tip precision), two
deferrals parked with named triggers (IDEAS).

**Ratified (maintainer, 2027-01-02): "using github review comments
worked quite well… keep them."** The workflow promotes to AGENTS
standing policy — batched fetch, threaded replies (`body` field),
change/push-back/ask conduct, maintainer resolves threads (agent
never), merge human-only, and the pending-review API-blindspot
lesson. Per-round laws stay in the entry above.

## 2027-01-02 — T-014 review round: table-of-record law, machine-faithful
fixtures, loud-if-reachable doctrine, argv path law

PR #46's review arrived as thirteen line comments — the repo's first
multi-thread review round conducted entirely through threaded API
replies (transport lesson recorded locally: an UNSUBMITTED review is
invisible to every API; pending ≠ sent). The maintainer's eyes
caught real defects; the rulings that came out of the exchanges:

- **Table-of-record law (wire codes).** A wire value is *born* in
  `persist::game_record::codes`; maps and encoders only ever NAME
  constants — never hold a literal. The pre-round state
  (`BASE_HOME` named, neighbors literal) was the live drift risk the
  review predicted; the table is now complete (bases, advance
  causes, out causes, winner byte) and every map is literal-free.
  The fixed-width readers unified the same issue's other way: all
  lengths fill `[u8; N]` via `copy_from_slice`, whose length panic is
  unfired by construction (`take(n)` returns exactly n bytes).
- **House `ALL` pattern, extended.** Domain iteration stays
  zero-dependency: `ALL` const arrays (pattern precedents:
  `PitchType`, `Field`, `TeamIndex`, `Metric`) added for `Verdict`,
  `CallKind`, `Base`, `AdvanceCause`, `OutCause`; the wire domain
  test iterates every family in full instead of six probes. strum
  parked (IDEAS) with its promote trigger.
- **Machine-faithful fixtures.** A caught foul tip is a
  SwingAndMiss strike — `machine_event` law, not reviewer opinion;
  the review caught a fixture encoding a pitch the machine cannot
  emit. The fold's `TipK` arm was deleted with it: the consumer may
  not believe out-of-law encodings. The round also surfaced the
  coverage gap behind it (dropped-third-strike fold untested) — now
  covered, including the rules note that a CALLED third strike is
  equally droppable (5.05(a)(2)). Precision kept: a caught foul
  FLY retires the batter; it is the foul TIP that never does.
- **Loud-if-reachable doctrine.** For structurally-impossible
  branches the ruling landed as: unreachable by design, and if it
  ever becomes reachable it must fail LOUD. Silent substitutes
  (`unwrap_or` defaults, fill-loop fallbacks) rejected outright —
  named `map_err` refusals that propagate (batch stops naming the
  game; preset refuses as a validation finding).
- **argv path law.** Paths cross to the filesystem as `OsString` —
  never lossily decoded (Linux filenames may carry non-UTF-8 bytes;
  Windows unpaired surrogates; a lossy conversion would confidently
  retarget a real path). Text-only slots decode STRICTLY (invalid
  bytes refuse as what they are: not a verb, not a number). This
  replaced the same-day `args()` → `args_os`+lossy first fix — the
  reviewer's counterexample earned the better design.

Reviewer-side retraction recorded with credit: the "dropped third
strike" comment anchored on the wrong fixture, but the instinct
behind it (fixtures should be plays) found the real missing cover.

## 2027-01-01 — T-014 grill: game bytes born — slot identity, lossless records, batch mechanism

T-013 merged (`0ccc2e5` — PRs #43/#44/#45 as one landed story) and the
cursor's next event ran the same session: three question-tool rounds,
fifteen rulings, frontier closed. The load-bearing event: **the pitch
SLOT-identity clause is MET at its deadline** — game bytes are born
carrying the slot (IDEAS "Pitch splits" joint 2 CLOSED; ratchet ② can
no longer freeze a slot-less pitch record).

- **Artifact:** T-014 births a **pitch-granular game record** — per
  game, canonical LE bytes. The replay command-log stays a separate
  concern riding T-026. Each pitch record is **lossless**: batter id,
  pitcher id, arsenal **slot** + variant (both inline — self-describing
  bytes; the pair is one arsenal read, so it cannot disagree), intended
  + actual cells, full adjudications, applied event stream. One
  artifact feeds splits (pitch×result join), box-score reconstruction
  (T-027), and the T-165 feed — no second record format ever needed.
  The pitcher id rides because a slot points at nothing without a
  pitcher.
- **Slot semantics:** the index into **whatever arsenal selection
  consumed** — the placeholder trio today, content arsenals at T-016,
  same field, same law. ADR-0033's unwitnessed posture untouched: the
  sim still reads no content attrs; placeholder-era records just say
  "which of three".
- **Format:** hand-rolled canonical little-endian (every witness-
  adjacent encoding here speaks it), **DTO-style in `persist`** — sim
  stays format-free (determinism quarantine), harness maps outcomes at
  the boundary (its exhaustive match is the compile gate for sim-
  alphabet changes), T-025/T-026 consume the same codec. Magic + u32
  schema version from the first byte (BSIM-family law); the header
  self-describes: seed, team ids, Tuning Hash, innings, final score
  (the §11 `games`-row precedent). Pre-ratchet churn stays legal —
  these bytes are unwitnessed until ratchet ②.
- **Batch:** `harness batch <pool-seed> [clubs] [games]` — pool seed
  drives all: generator → loader bytes (round-trip loss proof on the
  path) → per-game derived matchup + game seed (`derive_seed`, fixed
  stream ids — the established law) → N headless games. Per game:
  **encode → decode → aggregate** with `decode(encode(x)) == x`
  asserted — the codec sits INSIDE the wall; a byte bug fails
  calibration loudly, not a unit test nobody runs. Bytes discarded
  after (storage is T-025's).
- **Calibration split:** mechanism in T-014, data in T-015 — but the
  mechanism IS the real Calibration Preset schema (named bands, the
  full §9 metric set, JSON, clearly-labelled placeholder numbers).
  No throwaway tolerance table; T-015 lands modern-MLB numbers and CI
  green touching data only (the T-011/T-012 precedent).
- **Walls:** double-run byte-identity per game seed + codec round-trip
  + the existing pool/matchup goldens. **No golden aggregate vectors:**
  T-016 deliberately moves every aggregate; pinning them now would
  bless placeholder absurdism and demand its own re-bless. Slim
  reduced batch runs in the normal nextest pass; full batches are
  CLI/nightly; nightly CI wiring ships as a proposal artifact
  (workflow YAML stays human-delivered).
- **Witness audit (verified, not asserted):** `PitchPlan`/`PitchTrail`
  reach no digest — checkpoint preimages digest state integers only,
  and the DUGWALL1 renderer prints verdict tokens — so trail
  enrichment is wall-neutral; goldens byte-identical, **zero
  re-bless**. The trail today drops `plan` and consumes applied
  events; T-014 widens it (slot, variant, cells, batter/pitcher refs,
  applied events) because the lossless record needs the material the
  wall never read.

## 2027-01-01 — Stack collapse convention: merge DOWN, land once

Maintainer practice correction while landing the #43/#44 stack: a
stack collapses top-down — merge the top PR into its next-lower
branch (that PR closes as its commits fold in), repeat until one
branch remains, then merge that to main ONCE. The saved pain is
REBASE/FORCE-PUSH churn: bottom-up merging orphans every open PR
above a merged-and-deleted branch, forcing a rebase + force-push
per remaining stack member; merging down never orphans anything.
Rebasing stays accepted practice when a down-branch change is
warranted (existing exception). Attribution rides merge commits
either way (the ledger's premise is untouched). CI re-runs are
cheap — they were never the reason. First live use: #44 → #43's
branch at `8237f4e`. Policy rewritten in AGENTS stacking bullet;
agents propose stacks, the maintainer picks the collapse direction.

## 2027-01-01 — Construction attaches to the struct (PR #44 design round)

Maintainer review of #43 asked: could `cid_at` just return `Result`
(check where the value is used), ideally via `FromStr` rather than a
bespoke helper? Agreed — a function whose sole job is building a
`ContentId` belongs on `ContentId` — with the recording duty kept
separate, so the helper can't masquerade as a constructor:

- `impl FromStr for ContentId` delegates to `new` (one legality law,
  two spellings; `new` stays canonical for its documented `# Errors`;
  test pins the agreement).
- `ContentId::record(res, path, errs)` — the collect-all RECORDING
  sink: pass construction through (callers write `raw.parse()`),
  record failures re-pathed via the new `ValidationError::with_path`,
  yield the discarded-path placeholder. Both bespoke helpers
  (`generator::cid_at`, `persist::cid_field` — five loader sites)
  retired into `record` + `FromStr`; loader/generator now share one
  recording vocabulary and every call site shows its own construction.
- **Harness CLI:** `Result<Option<()>, String>` retired — the
  maintainer's "Option over unit feels logically strange" was exactly
  right (and `bool` would be worse: a flag where main needs the
  pair). `run_pool_verb` builds the pool ONCE and matches the
  picker's own `Option<(away, home)>` where the meaning lives;
  writers are plain io; every failure path prints a message and
  exits nonzero (review also surfaced a stale-binary `101` red
  herring — fresh binary verified: bad input → exit 2 + message).

## 2027-01-01 — T-013 panic pass: zero explicit panics on the shipped surface

Maintainer posture, ruled while reviewing PR #43: a shipped program
shows the user a message, never a silent crash-to-desktop; panics stay
acceptable IN TESTS only (their report UX is the point there).
The pass ran as stacked PR #44 on #43.

- **Audit result (whole workspace, non-test code):** exactly two
  explicit panics existed — `persist::cid_field` and the generator's
  `cid_at`, both the same shape: a collect-all builder that continues
  after recording an error needs *some* `ContentId`, and building its
  placeholder re-ran a validator that "can't fail". Everything else
  flagged (index arithmetic in state/play, hash padding, curves
  corner-sum, checkpoint slicing) proved bounded by constructors
  (`[PlayerRef; 9]`, `Base::slot() -> Some(0..=2)`, two-variant team
  index), constant branches (`pad_blocks ∈ {64,128}`), or
  validate-before-index defense (curves checks knots and the
  `values.len() == ∏knots` product before any corner reads).
- **The fix is constructor-shaped, not skip-shaped:** the first
  design (return `Option`, skip broken items) would have DEGRADED
  the league-level `validate()` collect-all pass — League needs an
  id to exist. Instead `ContentId::error_placeholder()` is infallible
  BY DECLARATION: the literal is legal by the rules of the module
  that owns them (a panic there would mean the rules broke for their
  own author), pinned by test. Both sites now use it; the workspace's
  non-test `panic!` count reaches zero.
- **Micro-guards:** `band()` saturating arithmetic (a mistyped
  lo>hi band clamps instead of debug-panicking); name-pool `combos`
  `.max(1)` (emptied pool = degenerate names, not divide-by-zero);
  `with_capacity(club_count.min(4096))` (a wild library-API count was
  a std capacity-overflow panic clippy cannot see).
- **Static gate:** `#![cfg_attr(not(test), deny(clippy::panic,
  clippy::unreachable))]` at all four crate roots — new panic sites
  fail CI; test modules keep panic-as-report (`not(test)` is exactly
  the line the maintainer drew). Un-linted classes inventoried for
  review instead of wrapped: `assert!` in lib (zero today; policy:
  asserts live in tests), dynamic slices (audited, none unproven),
  overflow/div-zero (constants, guards, saturating, debug-profile
  tests), std-internal panics (`with_capacity` fixed; allocation
  failure is abort by design).
- **`catch_unwind` declined (maintainer ruling):** the std docs call
  it not-a-general-try/catch, and under a future `panic=abort` it
  would be a false sense of security — the policy is to SURFACE
  un-lintable panic sites for review, recorded in AGENTS. Formal
  verification (Kani) parked in IDEAS with promote triggers — right
  tool for small provable cores, not yet earning CI rent.
- **Review-transport note:** PR conversation replies post via
  `POST /pulls/{n}/reviews` (`event: COMMENT`) — the `issues/*/comments`
  route stays unrouted by design (local wiring notes updated).

## 2026-12-31

### T-013 grill: the pitch taxonomy went variant-level, and the generator eats loader bytes
- **Grill (question-tool rounds, maintainer; frontier closed in three
  rounds):** the generator/pool/picker story rode together with the
  arsenal rulings parked by the T-012 review round, exactly as parked
  (ONE story). The grill re-ruled one deferred policy — the taxonomy,
  below — and every other ruling built on it.
- **Taxonomy ruling (maintainer counter-proposal, ratified): the
  pitch-type split lands now — `PitchType` becomes a variant enum.**
  `Fastball/Breaking/Offspeed` are renamed **in place** to
  `FourSeam/Slider/Changeup` (discriminants 0/1/2 kept in order) and
  `TwoSeam(3)`/`Curve(4)` append; growth is append-only from here.
  The three families survive as a derived `PitchFamily` grouping
  (`family()`) for display and future curve-input context. The
  label-per-entry plan from the T-012 era is **retired unwritten**:
  the variant IS the label, one identity concept, no conditional
  law. Starter set five; exotica (slurve, knucklecurve, knuckle,
  spitter…) appends when an era profile or content consumer asks.
- **Why the rename is witness-free (verified, not asserted):** the
  checkpoint preimage digests integers only — scores, counts,
  base-runners, pools; no pitch identity reaches any witness byte
  (walls record pitch *counts*; game bytes are T-014, not yet
  born; nothing in the sim branches on the variant). The placeholder
  arsenal keeps drawing `% 3` over discriminants 0/1/2 under the
  renamed trio, so every golden tree is byte-identical: **zero
  re-bless, ADR-0033's one-loud-commit posture intact.** The
  cost-ruling (expensive ≠ forbidden) never had to be invoked —
  this one was better product at zero cost.
- **The duplicate law RETAINS, with its why.** The cost-veto audit
  flagged the no-duplicate-kind rule as a constraint with no
  recorded rationale; at variant level it earns one: *a pitcher
  doesn't carry the same pitch twice.* Slider+curve arsenals become
  legal content through **distinct variants** — the parked unlock's
  product goal achieved by taxonomy instead of deletion. T-014's
  pitch SLOT-identity clause (IDEAS "Pitch splits") is unchanged
  and still REQUIRED: slot identity survives every taxonomy.
- **Generator rulings (question-tool):** generated clubs are
  first-class **league bytes through the T-164 loader** — generated
  content is authored content, one gauntlet, one pipeline (persist
  gains the Serialize write path to emit them). One pool seed →
  vendored `sim::rng` + `derive_seed` per club: same seed ⇒
  byte-identical pool (bisectable, regenerable). Fixed 13-player
  demo-mirror template (2C, 2×1B, 2×2B, 3B, SS, 3×OF, 2P).
  Attributes: position-band integer draws + a per-club strength
  offset + authored tendency tables (per-variant velo/movement/
  command offsets, position hands tendencies) — pure integer math,
  no float door. Pitching blocks **pitchers-only** (mirrors the
  demo ruling; the desperation-mound door stays T-016's), one
  arsenal entry per family, the variant picked randomly within
  family — extensible later by table edits, not law changes.
  Names: authored fictional word-pool combinatorics (first×last;
  place×mascot), deterministic, unique within a pool (ADR-0007).
- **Picker rulings:** harness subcommands, hand-rolled argv (no clap
  dependency): `harness pool <seed> [size]` → league JSON on
  stdout; `harness matchup <seed> [size]` → a deterministic pairing
  from the same seed's pool — **pick only**, running games is
  T-014's batch-harness verb. `[size]` clamps to the charter's
  10–30, default 20 — a harness convenience only: the league
  format stays team-count-unrestricted, and the app crate takes no
  CLI scope until T-020+.
- **Retoken:** example-league corpus, pinned-value README, and the
  tamper battery move to the variant tokens (`four_seam`, `slider`,
  `changeup`); retired `fastball` becomes the battery's
  unknown-token exemplar — vocabulary the loader now refuses while
  naming the five knowns.
- **PR #43 review round (2027-01-01):** *no crash-to-desktop in
  game-adjacent code* (maintainer position, adopted as standing
  policy): the generator's and writer's invariant `panic!`s retire —
  `generate_pool` and `league_to_json` now return collect-all
  validation errors like every other refusal (the placeholder-id
  trick mirrors the loader's `cid_field`). `pick_unique` loses its
  re-roll loop for a deterministic numeric-suffix exit (total,
  termination obvious); the never-read pitcher bias becomes
  `BIAS_UNUSED` so unreachability reads as data, not comment.
  Clarified in docs where review asked: `pick_matchup` IS the
  shipped random-matchup picker (a season schedule is league-ops —
  a separate consumer of pools, never this function's successor),
  and the roster template is the shipped club shape, not a test
  fixture. Name lists live in `generator/names.rs` alone —
  maintainer list edits (copyright pass) land on this branch.

### Active-state demotion: AGENTS.md slimmed to a cursor (maintainer request)
- **Audit (context hygiene):** AGENTS.md is auto-loaded every session
  and had grown to ~15KB, mostly completed-milestone prose — M0/M1
  exit detail and the full M2-0→T-012 merge chain with per-task
  recaps. Ruling: demote history to this file; AGENTS keeps only the
  cursor (done / next / must-not-miss). Standing policy sections
  (division of labor, ground rules, reversibility ledger, standing
  policies) untouched — they are load-bearing, not narrative.
- **Sole-record merge shas rescued here — they existed ONLY in
  AGENTS.md:** M2-1 `08ae1fc`; M2-2 `ae75885` (`sim::game` T-007
  machine merge — T-004 CLOSED; knob flip + ADR-0031 rename
  `designated_hitter`); T-008+T-140 PR #34 `5ae5179`; T-009 PR #35
  `5142efb`. Re-recorded for one-stop archaeology (also elsewhere):
  M0 spine `4e357b2`; M1 exit verify `71364ba`, witness
  `c35ce1a6…638f6e16`; T-010 PR #36 `97ee018`; T-011 PR #37 `13e8abf`;
  T-012 PR #38 `fd6c9bf`. Per-task narrative: spec 001 task ledger +
  the dated entries above.
- **New standing rule** (written into AGENTS Context hygiene):
  milestone closure = same-day demotion; Active state is a cursor,
  not a log.

### Stacked branches are the norm (maintainer ruling — supersedes 2026-12-20 PR-collision procedure)
- **Session evidence:** this session's tangents (manifest dead-arm
  docs, T-168 registration) were stacked off PR #38's head, giving
  each PR a one-commit diff with zero rebase work; the maintainer
  reviewed the pattern live and generalized it.
- **Ruling:** when work spawns while a PR is open, cut the new branch
  from the OPEN PR's tip and open a PR on top. Multiple PRs open at
  once is the normal state; the maintainer reviews in any order and
  merges sequentially bottom-up. This supersedes the 2026-12-20
  "prompt merge, branch from updated main" procedure — that procedure
  existed to prevent parallel PRs clashing on shared regions (HISTORY
  top); stacking eliminates the clash by construction instead of
  avoiding it by serialization.
- **Collision duty delegated to agents:** if a lower PR's commits get
  amended during review, agents rebase the affected open stack
  member(s) and force-push — with a matching narrow carve-out in
  AGENTS conventions: `main` and merged history remain NEVER-
  rewritten; only still-open, unmerged `agent/*` branches may be
  rewritten, and only to follow a stack base. Maintainer may veto the
  carve-out in review; without it, review fixes could only ever be
  appended as new commits.
- **This ruling demonstrates itself:** it rides the third stacked
  docs branch of the session (#38 → manifest-arm → t168 → this).

### Rulebook round 2: T-168 rule-switch inventory approved (same-day follow-on)
- **Triggering finding (PR #38 review conversation):** the position-
  player mound gate — a pitcher-designation overlay embedded inside
  rule 4.03(c): date-based designation caps, the two-way-player
  exemption, and appear-as-pitcher exceptions (extra innings past 9 /
  ≥8-run deficit / ≥10-run 9th-inning lead) — has **no row in the
  coverage matrix**: the 4.02/4.03 ✅ covers order + defense-present +
  containment at area granularity, and the overlay rode along under
  it. Maintainer ruling in the moment: still no matrix row — the
  rules-arc kickoff corpus (already carrying two-way players +
  positional anarchy) gets there from its own side — but the *class*
  of miss justified a systematic audit.
- **Maintainer question + ruling:** a detailed re-pass of the
  rulebook? **Approved, registered as T-168, to run BEFORE rules-arc
  kickoff** — the switch inventory is the variant-menu grill's raw
  feed, so it lands warm, not urgent. The cost ruling (same day,
  AGENTS ledger) governs: re-doing finished work is scheduling
  information, never a veto.
- **Charter (six points; full text on the task row):** unit = the
  SWITCH not the area (every alphanumeric sub-clause of 1.00–7.00 +
  Definitions; FULL 9.00 + appendices — the 2026-12-24 pass was
  area-granular, boundary-only at 9.00); every entry terminates at
  exactly one of matrix row / door / Rules Profile knob / ✂️ reason /
  NEW switch candidate; overlay sweep — every embedded cross-
  reference and rule-bearing Comment block gets its own ledger line
  (the 4.03(c) species; 19 such references in our corpus);
  era-sensitivity flags feed the Vol 2/Vol 3 variant corpus;
  reconciliation of every 🔜 M2-3 verdict against shipped behavior
  before T-016's witness event; ledger is private scratch, harvest is
  distilled own-words prose — **no OBR text in tracked files, ever**
  (copyright gate; a rulebook-reading session is exactly where that
  temptation lives).

### Version-surface audit: the manifest `#schema` digit carries a dead arm (PR #38 review conversation; ruling → T-016)
- **Question (review conversation):** T-012 kept the library files at
  `format_version: 1` because no external reader exists — *has any
  version ever been bumped without an external reader?* Audit: exactly
  once in the repo's life — the T-010 manifest bump `#schema=1→2`
  (new kind `gamewall`). Every other versioned surface still carries
  its born digit (`BSIMRPY1`, `BSIMCHK1`, `BSIMTUN1`, `BSIMCTB1`,
  `DUGWALL1`); the in-place precedents (profile honest-superset
  2026-12-22, ADR-0030 addendum 2026-12-30) already match the doctrine.
- **Reachability follow-up (same conversation):** does the manifest's
  vocabulary selector guard anything? Half. The **rejection-side law is
  real and stands**: unknown/too-new/missing digit fails CLOSED, kinds
  fail CLOSED, and coverage law is digit-independent — together they
  defend the reachable failure modes (hand-edit, corruption, merge
  skew, and the downgrade dodge: flipping the digit back to freeze a
  manifest against re-bless while hiding entries). The **acceptance arm
  is not**: with one in-tree manifest blessed atomically, a schema-1
  corpus cannot exist in-repo (bless preserves an existing header;
  hand-writing one is the forbidden hand-edit-trust move the gate
  exists to catch) and can never exist outside — the manifest is test
  scaffolding that crosses the repo boundary in no era. So `replay:1`
  acceptance, the `gamewall-under-v1` battery case, and the battery's
  schema-1 default mini-repo test a state that could not have
  occurred — and each future bump befriends one more such dead arm.
  (An earlier framing — the digit as law-identity, old corpora
  adjudicated under old vocabularies — did not survive the code read:
  coverage law is already digit-independent and no old corpus exists.)
- **Ruling (maintainer):** collapse to **single-schema law** —
  verifier and bless accept exactly the digit they were built for;
  retired and too-new digits fail CLOSED alike, so the forced re-bless
  *is* the opt-in, louder than today's silent coexistence.
  **Deferred to the T-016 bless-flow grill** (schema concern
  concentrates there with the ADR-0033 witness event; if a vocabulary 3
  is ever needed it lands under the new law). Parked in IDEAS
  "Manifest schema digit: retire the dead-vocabulary arm"; registered
  in ROADMAP's trigger table. Test-side scripts only — zero golden
  bytes, zero re-bless, zero witness impact either way.
- **Branch provenance (maintainer ruling, same conversation):** this
  finding rides its own branch, not PR #38 — it is unrelated to the
  T-012 changeset — cut from #38's head `d64031e` so it needs no
  rebase; its PR opens **after #38 merges**, when the diff against
  `main` is exactly this commit.

## 2026-12-30

### T-012 review round: a player is one object (2026-12-22 freeze superseded)
- **Maintainer review question:** with today's cost-ruling in hand,
  the sibling-`attrs`-array shape was re-examined — it had been chosen
  *to honor* the 2026-12-22 entry freeze, not because the split was
  better. Review ruling: **attributes move inline onto the player
  entry** (`hitting` required, `pitching` elective); the grill-era
  join law (coverage / duplicates / orphans) retires into structure —
  a player can no longer be half-written. What the format still
  enforces above structure: value law (0–100, collect-all), role
  sanity (primary pitcher ⇒ pitching block), strict unknown-field
  refusal; a missing `hitting` is now schema refusal naming the file.
- **Why the freeze yielded cleanly:** it protected P2 sequencing while
  attributes were unbuilt — that job finished at T-011/T-012, and the
  supersession happened at the freeze's cheapest-ever moment: zero
  external readers, no consumers of the sibling shape yet (T-013 was
  next in line), zero re-bless (goldens never embedded these bytes).
  The cost-ruling made the *product* argument decisive: cohesion wins,
  machinery shrinks (a whole validation family deleted), the
  player-as-library-object door gets cheaper (a player now copies as
  one object), and the generator emits one struct per player.
- **Landed:** `Player.attrs` (model), inline DTO law (loader), corpus
  reshaped to one object per player (pinned copies re-verified
  equal), test battery retargeted (join-law tests replaced by schema-
  law + cross-player collect-all tests), ADR-0030 addendum rewritten,
  GLOSSARY "Attrs Entry" term retired (a player is one term now),
  spec/AGENTS lines amended. The same PR carries the story: grill
  ruling → review supersession, both dated here.

### PR #37 verified merged (`13e8abf`); T-012 tuned demo teams through the T-164 loader; ADR-0030 addendum
- **Merge verification (session hygiene):** the handoff recorded PR #37
  as open/awaiting; re-verification found it MERGED
  (`merged_at 06:16:51Z`, merge commit `13e8abf…db38d`, head `021d824`
  — merge not squash, as ruled) with CI closed **9/9 green** (the
  third-round `macos-latest` cell finally won the capacity lottery —
  rescue-proposal evidence keeps accumulating). `main` fast-forwarded,
  branch pruned. Lesson repeated because it keeps mattering: always
  re-verify remote state before acting on a handoff.
- **T-012 grill (question-tool rounds, maintainer, all
  recommendations adopted):** five frontier rulings — (1) attrs ride
  the wire as a **sibling `attrs` array inside the team object**,
  joined by player id and pinned alongside the frozen roster entries
  — not a new file kind, not inline on the entry (the 2026-12-22
  freeze ruling holds intact); (2) **full coverage is load law** —
  exactly one entry per roster player, orphans and duplicates refuse,
  `primary: pitcher` ⇒ pitching block present; (3) **v1 evolves in
  place** — no `format_version` bump where no external reader exists
  to protect (ADR-0030 addendum records the doctrine nuance); (4) the
  demo pitching scope is **pitchers only** — the desperation-mound
  question stays a NAMED door in IDEAS, not a silent wall; (5)
  "tuned" at T-012 means **identity + plausible spread** (Rustbirds
  the speed/contact club, Dockyard the power/arms club, bands 25–85,
  pitchers' hitting low because they are pitchers) — true calibration
  still rides T-016, which tunes curves, not players.
- **What landed:** `content::library::attrs` (`AttrsEntry` + the join
  law, collect-all); `Team.attrs`; the persist DTO seam strict through
  attrs (unknown pitch kinds refuse with the known list;
  `deny_unknown_fields` extends into hitting/pitching/arsenal; a
  wholly absent `attrs` array reports per-player coverage findings
  instead of one serde abort); the example-league corpus now carries
  hand-tuned attrs for all 26 players with the README as the
  authoring record; 16 new tests (5 model join-law units + 11 loader
  contracts: coverage, demo shape, identity sums, pinned spot values,
  and a tamper battery — scale, pitch-kind token, orphan, duplicate,
  unknown field, pitcher-role, bare team). `PitchType` is re-exported
  through `content::attr` so the persistence seam never needs a `sim`
  dependency. Zero re-bless anywhere: the sim still reads no attrs
  (ADR-0033 stands — wiring, hash slots, and first taste ride T-016).
- **Review questions (post-PR, same day):** two design probes. (1)
  *Players as their own object layer* → registered as a named door in
  IDEAS: team-owned values stay today; the door (a `player` kind,
  pin-by-value source, editor copies from it) is additive and notably
  does NOT get expensive at T-016. (2) *Pitch-type granularity*: found
  the no-duplicate-kind arsenal law is model-level, not spec law — the
  sim never reads content arsenals and treats them as ordered lists,
  so multiple same-family pitches (slider+curve, four-seam+two-seam)
  are a single-rule unlock with zero shape/witness cost, unlike an enum
  split. Ruling on both parked to the T-013/T-016 grills (generator and
  curve inputs decide); the taxonomy split stays explicitly deferred by
  the maintainer.
- **Pitch-splits requirement (maintainer, same thread):** pitch-type
  splits (batting average vs slider / vs four-seamer) plus tendency-driven pitch
  sequencing parked in IDEAS with its deadline made explicit —
  `PitchPlan.pitch` is family-only, so the T-014 game-bytes encoding
  must carry arsenal-SLOT-granular pitch identity or tape-era pitch
  splits stay forever unrecoverable (ratchet ②). The content-side
  companions (same-family arsenal unlock, per-entry labels) ride the
  T-013 grill as one story. Nothing shipped blocks the feature.
- **Policy ruling (maintainer, review conversation):** cost arguments
  never disqualify. The ledger counts EXTERNAL ratchet crossings only;
  the gate/golden wall is the guarantee that changing frozen things
  later fails loud, not quiet, and no external party holds anything
  pre-ratchet. Expensive ≠ forbidden: cost schedules, product decides
  (distilled into the AGENTS reversibility ledger). This reframes —
  not deletes — the "gets expensive after T-016" notes in IDEAS:
  they are scheduling information, never vetoes.
- **Cost-veto audit (asked same session):** searched every recorded
  rejection for cost-as-decider. No confirmed wrong decision found —
  most cost language ran the productive way (seam-rides-early bought
  forward-compat work; ADR-0017 rejected the CHEAPER option outright).
  Flags for re-decision under the new ruling, not inheritance:
  (1) *matching rights* (free-agency grill) rejected on
  "second-protocol cost" alone — re-decide at the franchise grill
  (a genuine product argument exists — it undercuts "players choose"
  — but it is not what the record says); (2) "era presets…never new
  fields" reads as a prohibition — now a mechanism preference only;
  (3) the arsenal no-duplicate rule carried NO recorded rationale
  (unlock already parked at T-013) — lesson applied: constraints
  ship with their why. Caveat kept honest: the audit sees rejected
  ideas that were written down; silence was always the real risk,
  which is what the ruling targets.

## 2026-12-25

### PR #36 verified merged (`97ee018`); T-011 attribute model + curve tables (M2-4); ADR-0033
- **Merge verification (session hygiene):** PR #36 confirmed merged
  (`merged_at 03:54:03Z`, merge commit `97ee018`, head `291aa37` an
  ancestor — merge, not squash, as ruled); `main` fast-forwarded; T-010
  branch pruned; final-attempt CI was 9/9 (the queued `macos-latest`
  cell eventually got capacity — capacity-cancel evidence keeps
  accumulating for the rescue proposal).
- **T-011 grill (question-tool rounds, maintainer, all
  recommendations adopted):** the rulings that needed recording —
  scope (data + evaluator, zero draw-site change), **witness timing**
  (hash slots fill when curves shape games, not when tables exist —
  this overrode the T-006 comment's literal "bump at P3" reading and
  became ADR-0033), piecewise-multilinear + flat clamp (knot-exactness
  law; evaluator touches no float door because it needs no
  transcendental), closed slot registry mirroring the seam's eight
  rate fields with append-only wire ids, `u8` 0–100 attributes, raw
  f64-LE canonical bytes behind a magic digit, no product tables
  ("P4's bands, not taste"), five earned GLOSSARY terms, `PitchType`
  reuse over a content-level tag, content-types/persist-DTOs split
  with zero dependency movement. Ruling 8's quiet dividend: hands and
  position eligibility needed no new types — the frozen roster entry
  already owns them, so `content::attr` carries only the numbers.
- **Unwitnessed posture (ADR-0033):** between now and T-016 the curve
  machinery is honest code with no product input; T-016's tuning commit
  will carry exactly one witness-moving event (slot fill + version
  bump + wall re-bless/re-survey, together, loudly). Wall seeds pinned
  under placeholder draws are expected to re-shape then, not before.

## 2026-12-30

### T-011 review round (PR #37): throw-accuracy door parked; model shape amended (ADR-0033 addendum)
- **Throwing accuracy (maintainer call — record the door):** no v1
  attribute carries throw accuracy — `arm` is velocity/carry,
  `fielding` is range/hands; error chance is ruled a *curve output*
  over (arm, fielding, context) first. Maintainer's review argument
  for eventual v2: attribution, not just fit — the cannon-arm/wildly-
  inaccurate outfielder vs weak-arm/pinpoint second baseman pair says
  accuracy is an independent input dimension; situation and fielding
  still belong in the outcome (ruled). Parked in IDEAS with the
  archetype argument; promote trigger T-016 (or importer/fog need).
- **Model shape amended (ruling, question-tool round):** hitting block
  **universal** (the team-is-its-own-layer consequence: rules-agnostic
  content meets any ruleset — non-DH trades, arbitrary-exhibition
  profiles; on-demand generation forbidden; and no real-data source
  exists for a modern pitcher's hitting anyway — synthesis is the
  generator's job, T-013); `fielding (mound)` **deleted** — the mound
  is a Position like any other, one fielding value per player, and
  position context (primary/secondary/elsewhere) rides as T-016
  curve-input tuning data. The review's asymmetry argument: special-
  casing mound defense while no other position gets its own number is
  unprincipled. Named doors kept unlockable: per-position fielding
  maps; throwing-accuracy v2 (IDEAS). Spec §7 amended in the same
  commit — "v1 = §7 verbatim" stays true; what moved is the spec. All
  free pre-witness: the ADR-0033 window paying for itself the first
  time it was needed.
- **Dating correction:** the session's earlier work (PR #36 merge
  verification, T-011 implementation, PR #37 opening) ran on
  2026-12-25 and stays dated there; this review round lands
  2026-12-30 — a long-lived session clock had drifted; maintainer
  confirmed the current host date authoritative. Entries re-dated
  accordingly before push.
- **Checker posture (maintainer ruling):** the T-010 entry's
  hyphenated coinage for a scoring misrecord tripped the typos gate
  (the hyphen splitter treats the prefix as a standalone word and
  suggests miss/mist); an allowlist attempt proved inert
  (whole-identifier key) and a shape rule ill-scoped, so per
  maintainer the word becomes **`misscore`** — one word,
  checker-clean, allowlist untouched. A merged HISTORY line is edited
  by a normal follow-up commit; the log stays append-only in the git
  sense.

## 2026-12-24

### T-010 headless games + golden game walls (M2-3); ADR-0032 records the scorer family; manifest schema 2
- **Grill rulings (question-tool round, maintainer, all
  recommendations adopted):** (1) T-010's scope is what its title says —
  extras-until-winner proven end-to-end + full headless game + walls;
  **tie_after_innings/auto_runner consumption rides T-157** (S-A),
  rejecting the merged T-009 code comment's claim that "T-010 adds the
  formats" — the comment was corrected in-branch and the task ledger
  keeps semantics ownership; `FinalResult::Tie` stays declared-honest;
  (2) the one-call entry point is a thin `sim::headless` module
  (play_game → GameResult) wrapping the existing `pitch::drive` seam —
  no loop duplication, no walk-off-law re-implementation; (3) walls are
  bless-flow committed witnesses (manifest law), rosters are inline sim
  fixtures — league content stays out of the byte wall (the
  league→GameSetup bridge waits for the consumer that needs it,
  M2-4/M2-6); (4) AI-default = **zero in-game decisions** (starter
  pitches the complete game; steals occur only where the placeholder
  draw emits them; Manager AI is T-018, no "default strategy"
  pre-emption).
- **ADR-0032 (new):** records the scorer-family ruling — `PLAY_TYPE`
  is the seventh adjudication family, expressly not an umpiring one;
  the six ADR-0021 families stand; the triple doctrine applies, with
  scorer-layer `call := truth` an **identity, not a deferral** — the
  sim *is* the scorer, a misscore is a bug (wrong truth), never a
  divergence (wording corrected same day in the ADR review: the first
  draft's "worth a wrong call" framing wrongly implied a possible
  scorer-error mode; a seat-side scoring regime remains the named
  future door, its own ADR); the family/cause boundary is durable:
  "what play was it" is a family, "what carried this runner" is an
  event-borne cause. GLOSSARY "Call Kind" roster → seven tokens,
  scorer family marked.
- **drive() trail (T-010):** `DriveReport.trail` carries each pitch's
  full verdict set plus a `truncated` flag — the producer's story and
  the apply seam's story per pitch (tape is truth; the record is the
  machine). The walk-off pitch counts once. Trail is the wall payload;
  the wall therefore witnesses truncation as a first-class fact.
- **DUGWALL1 wall format is TEST-LOCAL scaffolding, not wire:** the
  tape encoding stays T-026's decision; walls freeze behavior (every
  pitch of every pinned game) before P3 moves probabilities — exactly
  the M2 ruling's intent. Seeds pinned by a capture-only survey (the
  libm-witness pattern): walk-off 30, away finish 0, extras 4 — the
  extras game ends on a bottom-of-the-tenth walk-off, so the trail's
  truncated flag rides a real extras wall too. Role assertions run
  every test pass: a seed that drifts out of role fails loudly before
  any bless.
- **Gate family (reviewed as a unit, all ungated files):** manifest
  schema 2 adds kind `gamewall` (schema-1 corpora refuse it CLOSED;
  the too-new sentinel moved 2→3); selftest battery 10→14 negatives +
  2 positive controls (v2 control included — negatives alone cannot
  tell a v2-literate verifier from a broken one); bless flow re-hashes
  every kind its schema knows; `double-run.sh` byte-compares TWO
  channels now — `dump-replay` (floor 1000) and the new `dump-games`
  (three full headless games, floor 200). Encoder goldens: zero
  re-blesses, unchanged bytes, the schema bump is additive law.
- **Workspace-lint learnings (all pre-existing law, newly touched):**
  expect/unwrap/print_stdout are denied workspace-wide INCLUDING tests
  — the unreachable pipeline refusal became a value
  (`HeadlessError::Mode`, ModeRefused), bless noise moved to stderr
  (the replay_golden precedent), and the assert_is_empty × len_zero ×
  needless_first squeeze lands on clippy's own
  `assert_ne!(v, [] as [T; 0])` shape.
- **Gates:** check.sh all green (both double-run channels identical,
  7 goldens verified, 14+2 battery green); nextest 132 run / 132 pass
  / 2 skipped (survey + libm witness ignored by design).

### T-009 play resolver (M2-3) — step 5 lands; deviation 4 becomes fact-level typing
- **Four seam rulings adopted via question-tool round (maintainer,
  same day, all recommendations):** (1) scorer typing rides the facts
  — `RunnerAdvance`/`RunnerPutOut` gain attribution causes
  (`OnHit/OnThrow/OnError/OnCatch/Steal/WildPitch/PassedBall`;
  `Force/Tag/CaughtStealing`) and a seventh adjudication family
  `PLAY_TYPE` (HIT_*/ERROR/FIELDERS_CHOICE/SAC_FLY/SAC_BUNT-declared/
  DROPPED_THIRD_STRIKE) joins the verdict roster — maximally honest
  under deviation 4, zero wire cost (Game Events have no byte
  encoding yet; Game Records will carry the typed form from day one,
  the T-140 seam-rides-early doctrine repeated); rejected: verdict-
  only adjacency typing (re-derivation by tape order — what deviation
  4 forbids) and per-cause variant spelling (spelling explosion for
  one legality rule); (2) the dropped K is **resolver composition**:
  the third strike that drops never emits a machine count event —
  the K and the drop are tape truth, the machine sees only play facts
  (BatterSafe/BatterPutOut + WP/PB advances); the machine's terminal
  K stands untouched for every held pitch (round-2 ruling honored to
  the letter); rejected: teaching the machine a non-terminal third
  strike (new machine law for zero state benefit — the K is a
  verdict, the T-027 row already says "box-score data, not state");
  (3) one branch, WIP-first (one coherent draw-ledger story; split
  would re-touch the ledger twice); (4) module name `sim::play`.
- **`adjudication.rs` moved `pitch/` → top level** (play produces
  verdicts; the substrate is tape-wide), `pitch` keeps its facade
  re-export — public paths T-008 shipped on never churned.
  `PLAY_TYPE` truth-bearing → the reveal inventory grows 6→7 (the
  scored-wrong hit-vs-error is a truth worth a wrong call). **Review
  question flagged for the merge:** the family extends the ADR-0021
  six-kind umpiring roster with a scorer family — does an addendum
  ADR ride, or does the HISTORY ruling suffice?
  *(Dated correction 2026-12-24, ADR-0032 review — two repairs to
  this record, the text above kept verbatim as archaeology: (a) the
  "worth a wrong call" rationale is wrong at the scorer layer — call
  IS truth there (identity, not deferral); the tag rides for tape
  uniformity and reveals as a no-op; (b) the flagged question was
  never actually raised — PR #35 merged with an empty body — and the
  addendum ADR landed as ADR-0032 on PR #36.)*
- **`sim::play` laws (module docs carry the full text):** lead-runner-
  first walks over an occupancy snapshot (legality by construction);
  **third-out discipline** — a `Resolution` counts the outs its play
  lands and emits nothing after the third, so an unfinished at-bat
  continues next half exactly as the machine's unmoved `batter_ptr`
  already encodes; **nullification by non-emission** — force third-
  out runs (5.08(a) Exceptions), go-around jeopardy, and two-out sac
  timing resolve to never emitting the dead home advance; the machine
  stays nullification-agnostic (its T-009 door closed without machine
  change); deviation 4 typing on every fact.
- **Scorer laws encoded:** 9.12 attempt-with-no-putout = hit; force =
  the batter's entitlement chain (first always forced; further bases
  only while the chain holds; the plate chase read Tag — the
  run-safe reading, the force-at-the-plate micro-law stays the
  nullification family's); 9.07 causes ARE the credit law; 9.13 gift
  re-routes to `OnThrow` once an out precedes the advances; 9.08 sac
  ships, sac-bunt classification waits for a bunt act (SAC_BUNT
  declared-not-produced, the Interference precedent).
- **Placeholder doctrine extended cleanly:** fielding physics rates
  moved into a sibling `PlayTables` (the injectable-tables ruling's
  honest seam split — `fly/line/ground` caught-rates were never
  pitch-phase); every judgment branch is a uniform coin inline, the
  P3 curve sites documented. Draw ledger (incl. data-dependence laws:
  steal draws only into open ground, live-pitch arms only with a
  runner aboard) documented in the module header.
- **Named simplifications (doors, not walls):** no steal draws on the
  third strike / dead balls / fourth ball (the caught-stealing-on-K
  interaction rides the pickoff door — the machine can't order two
  outs at one instant and neither placeholder pretends it can); no
  loaded-DP runner compression (one-runner-per-base law); no
  inside-the-park grounder; caught liners retire without a tag dance.
- **Development findings (the corpus earning its keep — three real
  producer bugs caught before review):** FC could target an empty
  first when the lead stood on second (target is now the lead-most
  occupied base; force/tag read from the chain); the dropped-K safe
  limb emitted its reach after a CS had already closed the half
  (third-out law now guards every emission); a trailing runner's
  over-advance no-op'd into the base his lead had just taken and
  left him standing **on the base the batter was arriving at** —
  the over-advance coin now evaluates against the ordinary ride and
  falls back to it (the coin never cancels the ride itself).
- **Dev-order note (sandbox hygiene):** this session mixed `write`
  and `edit` on one file across a batch once and produced a stray
  corrupted identifier — caught by the compiler, fixed in one edit;
  the 2026-12-24 `sed` lesson generalizes: one write path per file
  per step.
- **Gates:** `check.sh` all green on-branch (fmt, clippy pedantic -D
  whole workspace incl. tests, nextest 127 workspace tests +10,
  vet 12/12 unmoved — zero new dependencies, deny, manifests,
  provenance, crate-age, double-run identical). Checkpoint goldens
  byte-identical by construction: the machine's diff is two enum
  fields and their pass-through patterns; `replay_golden` passes
  unblessed. Integration corpus (24 seeds × both DH modes) adds:
  every BatterSafe is typed; nothing trails the third out; the whole
  cause/classification vocabulary occurs across the corpus and every
  emission applies legally.
- **Review-round-1 self-check note:** `Pipeline::pitch` complexity
  grew (18→24) with the live-arm routing — flagged for the review
  pass; splitting step-3/4 decision order from the resolver's ledger
  is a candidate follow-up if the maintainer wants the fn slimmed.

### Review round 1 (T-008, maintainer) — the ride fix and the ABS question
- **`vacate_chain` was wrong baseball; replaced by the uniform
  mechanical ride.** The first in-play arm vacated only the occupied
  run starting at the batter's destination (legality-first design).
  Maintainer review caught what it implied: a triple scored only the
  runner from third; **a double left a runner standing on first**.
  Legal occupancy, wrong baseball — a placeholder may defer judgment,
  not semantics. Now: every runner rides exactly the batter's base
  count, capped at home, lead-runner-first; the unit test names the
  triple case explicitly.
- **The covering test was circular** — it reconstructed its
  expectation from the producer's own emitted run, so it could not
  catch a wrong ride. Replaced by an oracle computed test-side from
  the captured pre-pitch base state (replay driver), asserting the
  full per-pitch advance mapping. Lesson recorded: a property test
  that reads its expected value out of the production is a tautology
  with an assert in it.
- **The fix surfaced a genuine latent bug** (the old corpus never hit
  it): a walk-off run scoring on a ride advance ends the game
  **mid-pitch**, and the pitch's later `BatterSafe` then meets
  rejection purity and refuses. Correct seam answer: the machine
  stands (baseball truth — the record ends at the winning run); the
  **driver** stops applying the pitch's remaining calls
  (`drive` + a shared test helper; documented as truncation-at-the-
  apply-seam). Rejected alternative: producer-side list trimming —
  that duplicates the walk-off law upstream of the machine.
- **ABS ≠ canonical, clarified in code docs** (maintainer question):
  canonical has no call generator (`call := truth`, zero variance by
  construction); ABS generates the call from a *noisy measurement* of
  truth — tracking precision and zone-edge margin make near-pitch
  divergence possible, error smaller than `human` but nonzero; ball/
  strike-kind-scoped with challenge-window economics tied to
  `challenge_play`. Error functions + calibration bands stay a future
  grill's (spec §4 step 6 unchanged).
- Gates: 72 sim tests + workspace suite green on-branch; clippy
  pedantic clean; goldens untouched.

### T-008 pitch pipeline + T-140 adjudication seam (M2-3, seam-rides-early)
- **Four seam rulings adopted via question-tool round (maintainer, same
  day):** (1) the `(truth, call, call_kind)` triple lives in an
  `Adjudicated` **wrapper at the producer seam** — the machine keeps
  consuming bare atomic `GameEvent`s, so the checkpoint golden
  `e1099f3e…` survives untouched (canonical mode = zero bytes at the
  state layer, the seam-rides-early doctrine earning its keep on
  demand); (2) T-008 ships a **placeholder in-play arm** — uniform
  batter results with mechanical runner rides (final form after
  review round 1, below), so whole games run end to end before
  T-009 replaces the arm with the real resolver; (3) placeholder
  probabilities are **injectable tables, not a trait** — plain data at
  the constructor, P3 swaps in curves without a speculative API; the
  Tuning Hash stays untouched (sim semver witnesses code-level
  probability change; `ATTR_MODEL` stays pinned-empty until P3);
  (4) the **full T-140 ticket rides this one branch** (one story).
- **`sim::pitch`**: §4 steps 1–5 as a fixed decision tree — uniform
  Selection over the three-pitch default arsenal × 7×7 Zone Grid
  (3×3 zone core), identity Execution scatter (control error is P3;
  intended/actual fields exist now so the format never churns),
  uniform Decision coin, tree-resolved Contact & outcome. The draw
  ledger is documented order (stream position is tape identity, the
  ADR-0005 mirror). Rates are **uniform indifference (all 0.5 /
  n-way uniform)** — deliberately: placeholder league aggregates are
  farcical by design, P4's calibration bands own realism, and no
  invented baseball flavor rides the goldens.
- **Appendix deviations honored:** (1) K truth — `SWINGING_STRIKE` /
  `CALLED_STRIKE` verdicts carry the K type, `BUNT_FOUL` maps to the
  strike arm so the two-strike bunt foul IS the third-strike out
  (5.09(a)(4), K credit per 9.15 — the machine mapping is exactly
  right at every count); (2) the foul family is **five** distinct
  verdicts, not one `Foul`: dead foul, caught foul fly (an out,
  5.09(a)(1)), foul tip caught (live strike via the strike arm),
  foul tip uncaught (count foul; dropped-K live limb waits for T-009),
  bunt foul — `machine_event()` is the single collapse point and each
  collapse carries its deferral note;
  (3–4) typed contact survives on the tape as verdicts for T-009 to
  consume; advances never discretionary.
- **T-140 tail:** sim-side `UmpireMode` mirror (profile knob already
  declared; non-canonical refuses at the `Pipeline` constructor,
  "not in this build"), `Adjudicated::canonical` as the ONLY
  constructor (divergence unrepresentable in canonical builds),
  `challenge_play` reserved in the new `sim::command` registry with
  the "not in this mode" reject-path test, audience truth-tag
  inventory (`TRUTH_BEARING_V1` = whole kind vocabulary) and Reveal
  Policy stub (default `AfterNextPitch`; seats never, host always)
  in `pitch::reveal`.
- **Gates:** `check.sh` all green on-branch; 117 workspace tests (+23:
  15 unit, 8 integration over a 24-seed corpus — legality, canonical
  non-divergence, vocabulary-arm coverage, same-seed determinism,
  mechanical-advance property, replay-to-final equality); zero new
  dependencies (vet 12/12 unmoved); goldens untouched by construction
  (additive module — the checkpoint golden never sees the pipeline).
- Interference kind is declared, never produced (spec §6 named
  deferral); integration tests assert it stays unproduced.

### M2-3: OBR rules-PDF distillation pass — the coverage matrix lands
- Maintainer supplied the 2026 Official Baseball Rules (192 pp, sha256
  `f85860f3…b997859`); full read of rules 1.00–7.00 + Definitions, and a
  BOUNDARY pass over 9.00 (maintainer ruling at session start: matrix
  primary in a spec appendix, slim §6 pointer, doors → IDEAS; Rule 9
  distilled only where it binds sim adjudication output, scorer
  bookkeeping deferred to the stats arc). The PDF stays machine-local
  (`private/`): MLB owns the text; tracked files carry distilled facts
  and rule-number citations only (copyright gate held — zero prose).
- **New doc `docs/specs/001-rules-appendix.md`**: every rule area →
  ✅ implemented (machine, M2-2) / 🔜 M2-3 planned (spec §6 MVP via
  T-008/009/010) / 🚪 named door (task, declared knob, or arc) / ✂️
  deliberately omitted WITH reason. Verdicts verified against code, not
  memory. Two "by construction" classes made explicit as safety
  properties: discrete ordered base-running (no missed bases, no passing
  — hence no appeals referent, no three-foot-lane physics) and
  machine-driven batting order (batting-out-of-turn inexpressible).
- **The pass paid for itself in T-008 findings** (appendix "cross-cutting
  deviations"): (1) third strike must become a count fact with an
  OPTIONAL live-ball aftermath (OBR 5.05(a)(2)/5.09(a)(3) — dropped
  third strike; machine's terminal K was a fine M2-2 simplification,
  T-140 `call_kind` carries the split); (2) `Foul` silently fuses three
  OBR call kinds — dead foul (fine), FOUL TIP (live strike, runners at
  jeopardy), and two-strike bunt foul (AN OUT, 5.09(a)(4)) — the pitch
  pipeline must distinguish all three; (3) hit/error/FC/sac/WP-vs-PB are
  typed adjudication outputs, not later derivations from raw advances.
- **Doors registered** (none invented silently — every one routes to a
  task/knob/arc): NEW IDEAS entries — mound-visit budgets (5.10(l,m)),
  interference/obstruction ONE-family grill (6.01(a–j), absorbing the
  spec's scattered deferrals), rare-physical family, scorer-bookkeeping/
  stat-qualifications family (9.06/9.09–9.11/9.16–9.23). Existing homes
  confirmed for: balks, IFR, appeals, auto-IBB, three-batter min,
  two-way/5.11(b) starter-as-own-DH, walk-off truncation, pickoffs +
  force nullification + WP/PB advances (T-009), sub timing (T-017),
  `auto_runner`/`shift_restriction` (declared knobs), weather/suspended
  games (IDEAS + M4 grill). Protests (7.04): none exist — nothing to build.
- Open question carried to review: handoff named a door "APAL" that
  appears in no tracked doc — maintainer to name its meaning or drop it.
- Counters unchanged (no new T-IDs, no ADR — shape was a maintainer
  ruling, not a new stance). AGENTS active state bumped; ROADMAP
  rules-arc grill row now points at the matrix.

## 2026-12-23

### Review round 4 — the scoring-force invariant moved to its source
- `force_to_first` no longer returns "a run scored" for callers to act
  on; it checks `maybe_walk_off` itself when the full-house chain
  scores. The only callers used the bool for exactly that, and an
  invariant carried as a return value is one every future caller
  (catcher's interference, T-009 award paths) must remember — placed
  at the site that establishes it, like `apply_home_run` already does,
  it becomes un-forgettable. Behavior identical; golden untouched.

### ADR-0031: `universal_dh` renamed `designated_hitter` (review round 3)
- Maintainer naming review: with per-conference profile mapping
  (ADR-0025 §4 — the mechanism that makes AL/NL-era mixed DH pure
  data), profile-scoped pairs of `universal_dh: true|false` would
  self-contradict in any league export: "universal DH" is a
  cross-league claim, and one conference's profile cannot honestly
  make it while its neighbor denies it. Renamed across schema v1,
  loader DTO, example league, fixtures, engine mirror
  (`GameSetup`/`GameState`), specs, and ADR-0025 (annotated, not
  rewritten). Semantics unchanged: true = both clubs bat a DH, false
  = pitchers bat; any split lives at the league layer, never in this
  knob.
- **Freeze doctrine amended, not broken** (ADR-0031): the one
  admissible rename — no user profile, save, or league file exists
  (reversibility ledger ratchet ② uncrossed); post-ratchet the answer
  is alias-and-version, never rename. Format stays v1: no v1 bytes
  exist in the wild to distinguish from. The name had reached `main`
  with the T-164 seed, so the rename rides this branch across the
  whole surface in one story.
- **Byte-wall proof by accident**: the `BSIMCHK1` preimage hashes the
  boolean *value*, never the name — the golden checkpoint digest
  `e1099f3e…` survived the rename untouched, demonstrating the wall
  sits below vocabulary. Format-change-sensitive sinks (schema, DTO,
  strict-envelope loader) are the ones that moved, together.
- **Adjacent question closed**: fixture home designation is
  structural — `TeamIndex` is literally Home/Away, so a no-home game
  is unrepresentable and needs no resolution rule; neutral-venue
  fixtures pick a governing side as pure data (maintainer ruling).
- Cleanup caught by the grep: `profile.rs` still documented the knob
  as "declared until the lineup engine ships" — round 1's flip missed
  the field comment; rewritten to implemented reality with the
  era-mapping pointer.

### M2-2 review round 1 (maintainer re-read) — rule fixes + naming rulings
- **Force rule corrected to OBR 5.06(b)(3)(B)**: a walk/HBP forces
  *the chain that starts at first* — first-base runner always vacates,
  further runners only while the chain behind them holds (runner on
  third with empty second stays put). My earlier model (loaded-or-
  reject) was wrong: the cascade is total, so `force_to_first` is now
  infallible and `ApplyError::ForceConflict` is deleted — the rejected
  case it refused is *legal baseball*. Rejection purity stands as an
  invariant elsewhere (advance/substitution refusals still proven pure;
  the property harness still probes purity every step). The invalidated
  `walk_with_runner_aboard_not_loaded_is_a_contradictory_tape` test is
  replaced by two chain tests (chain-of-one-with-runner-holding-third,
  chain-of-two).
- **The force fix surfaced a real hole**: full-house walks score, so
  they can score the winning run — the **walk-off walk** now ends the
  game (`maybe_walk_off` armed from the force path; test added).
- **Home team with a lead does not bat the final frame** (maintainer
  catch): game ends after the top of the last regulation inning when
  home leads. The old bottom-edge check's home-win arm was unreachable
  (walk-off or this rule fires first) and is removed; bottom edge now
  ends games only on an away lead.
- **Nits landed**: `0..8` → `0..=8` doc fixes (both batting fields);
  `Field::PITCHER_INDEX` folded into `Field::Pitcher.index()` (one
  spelling of the index); `finish_at_bat` uses `(ptr + 1) % 9`.
- **Naming kept with rationale (pushback accepted)**:
  `universal_dh` mirrors the Rules Profile **wire knob name** —
  ADR-0025 says profile serialization never churns, so engine field,
  loader knob, and format share one spelling; "universal DH" is
  moreover the baseball term of art for *both teams* using the DH
  (post-2022 rule), and the doc now says so. `Base::OCCUPIABLE` stays:
  it answers "enumerate the occupiable bases" (used by the property
  harness), `slot()` answers "which array slot is this base" —
  complementary questions.
- **Round-2 terminology correction (maintainer, second pass)**: my
  `universal_dh` defense claimed "universal DH" is the term for both
  *teams* using the DH — wrong. It is league-scoped: both MLB
  *leagues* (AL since 1973; NL adopted via the 2022–26 CBA; a
  one-season exception in 2020 — verified against the MLB glossary
  entry before rewriting the doc comment). The naming decision stands
  on its remaining ground: the wire-knob mirror (ADR-0025). Side
  benefit of rereading the glossary: that entry carries the DH
  forfeiture/re-entry mechanics we deferred to the rules arc — it is a
  corpus seed worth citing when that grill convenes.
- **Checkpoint purpose restated (was implicit)**: the trail is the
  spec §3 drift witness — replay (T-026) and the batch harness assert
  per-half digests so divergence pinpoints a half-inning instead of a
  whole-game diff; it is an assertion output, never an input — saves
  remain tape-plus-restart by replay (ADR-0005), no checkpoint is ever
  fed back into the machine.
- **Rules-PDF pass AGREED for the M2-3 kickoff** (maintainer offer):
  read the current OBR through, produce an *implemented / deferred /
  deliberately-omitted* matrix against spec §6, cite rule numbers as
  references only — the rulebook's text is MLB's, we distill facts,
  never copy prose, into the spec appendix and the rules-arc corpus.

### M2-2: T-007 state machine + half-inning checkpoint (T-004 closes)
- Slice: `sim::game` — innings/counts/outs/bases/lineups/subs legality
  driven by **atomic explicit events**; `BSIMCHK1` preimage (replay-
  encoder discipline: LE ints, magic-is-version, fixed-order pools,
  no floats anywhere) hashed by the vendored SHA-256 once per completed
  half-inning. T-004's P2 deferral (HISTORY 2026-12-21) **closes**: the
  digest is the state as the next half *begins* (bases empty, count
  clean, order carried); a walk-off's last checkpoint is the last fully
  played half — the tape's tail carries the final frame.
- Three rulings (question-tool round, maintainer picked all three
  recommendations): **(1) T2 engine = vendored-rng harness** — property
  games drive `sim::rng` over 48 fixed seeds; proptest stays parked
  (its vet tree would demand trust stanzas for zero benefit in a
  float-free rules layer; no regressions files because no floating
  draws). **(2) Event seam = atomic physical facts** — T-008 becomes
  the pitch-event *producer*, T-009's resolver emits advance/out
  sequences in lead-runner-first order; event order is tape identity
  (ADR-0005). Count flow is the machine's own (spec §6 "full count/
  pitch flow"): the 4th ball IS a walk, the 3rd strike IS an out, foul
  never ends an at-bat; the loaded-bases force is the one implicit
  advance (fully deterministic). **(3) Both DH modes now** —
  `universal_dh` flips Implemented with true AND false enforced at
  setup legality (DH: pitcher out of the order, ten bodies;
  no-DH: pitcher is the ninth batter).
- **Knob flip** (ADR-0025 machinery earning its keep): `regulation_
  innings`, `universal_dh`, `active_roster_size`, `gameday_roster_size`
  → Implemented; "flipping a status never touches bytes" verified —
  format, DTO, schema untouched. The two dual-axis tests migrated
  honestly (roster 27/28 cases now expect the rule finding ONLY; an
  implemented knob must stop refusing off-default values — new test
  proves the flip load-bearing in both directions); `umpire_mode`
  keeps the declared-knob reject-path demonstration. `knob_status`
  lost `const` (str equality isn't const-stable); no const callers,
  noted at the fn.
- **Substitution model = slot inheritance**: `in` takes `out`'s batting
  slot, defensive post, and base (if aboard). That single rule yields
  relief pitching (DH mode: defense-only; no-DH: order slot too),
  pinch hits, and pinch runs. Named deferred doors, none silent: DH
  forfeiture/re-entry topologies (rules arc), force-play run
  nullification + pickoffs + WP/PB advances (T-009), *timing* legality
  of subs (T-017 validates when a manager may act; the machine accepts
  a legal sub at any moment), `auto_runner`/`tie_after_innings` (T-157
  knobs stay declared) — extras run until a winner per spec §6.
- **Rejection purity is an invariant, not a hope**: every refusal path
  returns before its first mutation; the property harness probes one
  always-illegal fact per step and asserts the state digest is
  byte-identical after. The 48-seed harness checks conservation
  (independent run accounting), bounds (outs/count can never sit at
  three), containment (ADR-0024 through substitutions), boundary-trail
  equality (the third out is exactly a checkpoint), and same-seed
  replay determinism.
- **Golden seeded**: top-of-first checkpoint of the canonical
  three-up-three-down game pinned `e1099f3e…6851363` in
  `sim/tests/game_rules.rs` — re-blessing it requires a `CHECKPOINT_
  MAGIC` bump and a HISTORY entry, never a silent test edit.
- Gates: 15/15 local green on-branch (91 tests, +26; `cargo vet` 12/12
  — zero new dependencies arrived; double-run witness unmoved).

## 2026-12-22

### Review round on the T-164 code (maintainer read-through, pre-merge)
- Seven review questions; five ratified by reasoning, two became fixes.
  **Ratified:** authored ids over UUIDs (content identity must survive
  byte round-trips — the byte wall hashes objects; a random id would
  split one team into many identities across saves, and UUIDs would
  force side-car name maps anyway; the editor auto-proposes ids, so
  authored ≠ hand-typed. Duplicate-import policy: refuse, never
  auto-rename — 006). **Fixed:** (1) `Team` was defined in `league.rs`
  while the loader loaded team objects standalone — the module graph
  contradicted the domain; teams are first-class (`team.rs`), a league
  is a bundle of pins, not an owner. (2) `DesignatedHitter` was in the
  roster `Position` enum — positions are defensive capability; the DH
  is a lineup slot under `universal_dh` (M2-3 lineup builder), never a
  roster fact; corpus players repositioned while v1 is unmerged — the
  format freeze absorbs it for free, exactly what deferring it bought.
  (3) roster floors: active AND game-day ≥ 9 (nine field a defense;
  the DH never lowers the bar) — replacing a placeholder "≥ 1".
- **Factual corrections logged:** the baseline profile is *not* "modern
  MLB" — modern MLB runs the extra-innings designated runner (2023), a
  pitch timer (15/20s, revised 2024), 26-man in-season active (40-man
  is the offseason/off-options **tier**, not our active cap), and the
  universal DH. Defaults stay off (unimplemented knobs must never
  pretend on); "Modern MLB" becomes a *content profile* when the knobs
  implement, with auto-runner as a mode (`off | extra-innings |
  always`) — richer knob semantics parked for the rules arc. Fixture
  and doc naming de-claimed to match.
- **Id rationale, second pass (same review thread — the first answer
  was rhetoric, not engineering):** "ids are facts about the content"
  overstated. The real rules: never *generate* ids at load (byte wall);
  keep them stable because *downstream references* key on them —
  box-score history and tapes (T-121) attach careers to ids. A
  create-time UUID satisfies the determinism rule fine; authored-but-
  readable won on legibility of diffs/logs/hand-authored files, with
  the editor auto-proposing ids. The maintainer's export-iteration
  friction is real and was ruled a GAP, not a refutation: the answer is
  an explicit duplicate/derive VERB (editor "duplicate as new" with
  auto-generated fresh ids; import copy-mode "these are mine now"),
  never silent regenerate-on-collision — the latter splits a shared
  player's career across two identities invisibly, the worst failure
  mode of the stats layer. Loader collision policy stays refuse; verb
  lands with the editor arc (T-018 family).
- **Id debate closed (third pass — maintainer dismantled the diff/log
  arguments correctly):** stable ids never appear in diffs (names sit
  adjacent; users don't read logs), and the export → edit → re-import
  round-trip collides identically under UUIDs — the friction was always
  POLICY, never format. Final doctrine: format is an implementation
  detail under three constraints (never generate at load; stable once
  shipped; charset-safe); readable wins only where hand-authored
  *references* genuinely bite. Verb family gains its second member:
  **update-same-id** (round-trip edit: identity preserved ⇒ stats
  flow; pin-by-value protects already-pinned seasons; confirm on a
  shown diff), beside duplicate-as-new — which readable format serves
  better (derived readable variant ids). Docstrings corrected in place
  rather than left overclaiming.
- **Id debate final close — default scheme DEFERRED, not decided**
  (maintainer, 2026-12-22): hand-authored references lost their last
  realistic ground (users don't hand-write trade records/schedules/
  manifests — tools generate them), and accept-screen friction argues
  ids nobody should police shouldn't pose as readable. Reversibility
  verified: the loader never validates generation scheme — UUID fits
  the current charset today; old readable ids stay valid strings;
  mixed-scheme libraries are legal by construction; the only one-way
  door is user saves (ledger ratchet ②, M2-6). Default scheme ships
  with the editor arc (T-018) where confirm-screen friction is
  measurable; test fixtures stay readable as self-documenting
  test assets, explicitly not a product claim.

### cargo-vet doctrine: the record is the gate (ADR-0029 supersedes ADR-0020)
- **Trigger:** T-164's serde import turned `cargo vet` red — 11 crates,
  ~161k-line self-audit backlog. Maintainer investigation found the
  imported-audit premise hollow at our scale: Mozilla/ISRG publisher-trust
  entries for the serde authors had largely lapsed and their lists are
  delta-chains without bases. Gating on imported assurance would have
  pressured us into recording beliefs we don't hold.
- **Doctrine (maintainer ruling, after recorded design debate):** the
  hard gate stays; **green is redefined** — *a current, recorded
  provenance decision exists* (audit or dated publisher-acceptance),
  never "proven safe". Evidence tiers match the ledger's own tiers:
  Tier 1 (sim-tree quarantine) audit-grade only — publisher trust may
  not satisfy it (a wrong parse there diverges every tape silently);
  Tier 2 (app trees) maintainer-recorded dated acceptance = a risk
  position ("far more likely than not to be fine, given our threat
  surface and resources") backed by named controls: exact pins (arrival = human
  event), bump-time diffs, expiry windows (forced re-touch), and the
  trust graph as incident blast-radius map. Recording stays human-only
  (`supply-chain/**` gated); agents propose rationale + command, never
  record. Stop rule reworded in AGENTS.
- **Mechanics:** `scripts/check-provenance.sh` (rationale-coverage +
  Tier-1-audit-only, both negative-form where positive-form wasn't
  verifiable) + `scripts/selftest-provenance.sh` (8-case battery incl.
  mutation proof that Rule A is load-bearing). check.sh now 13 gates,
  green. CI steps proposed (`provenance-gate-steps.patch`, verified
  applicable on main; template-free steps — no new zizmor surface).
  ADR-0020 deleted (surviving clauses restated in 0029); pointers
  renumbered across AGENTS/TESTING-CI/DEPENDENCIES. First acceptance
  under the new regime: **serde tree, rationale drafted in
  DEPENDENCIES.md, stanzas pending maintainer `cargo vet trust`** —
  vet stays honestly red on the T-164 branch until recorded. That is
  the gate, working.
- **Tooling lessons (same session):** (1) `cargo vet suggest/check`
  refresh `imports.lock` as normal gate operation — expected, and the
  committed cache updates when the maintainer commits after a gate run;
  (2) never blanket-revert a gated path mid-session: an agent-revert
  (`git checkout -- supply-chain/`) briefly clobbered the maintainer's
  in-flight trust work — check for concurrent work before restoring
  gated trees; (3) an agent-side `sed` mutation assertion was inverted
  and the battery caught the confusion — mutation proofs assert the
  *verdict flips*, not that it stays refused.

- **Age floor (same ruling, folded into ADR-0029 decision 6):** no
  third-party crate version may be pinned younger than **7 days** — the
  control that turns the Rust security teams' fast incident turnaround
  into protection instead of exposure (day-0 releases have no mileage
  and no advisories yet; most supply-chain incidents die in the first
  wave elsewhere). Dates from the crates.io API (immutable ⇒ cached
  forever); non-crates.io sources refuse (no age story, no exemptions).
  `scripts/check-crate-age.sh` + 9-case battery (boundary pair 6d/7d,
  attack-window negative, cache-serves-offline, mutation proof). check.sh
  now **15 gates, green**. Real-data validation same day: the T-164
  serde tree's 12 pins all pass on their own merit (newest: serde 14d,
  memchr 16d) — the rule vetoes nothing we chose, which is what a good
  floor looks like.
- **Source switch (same day, maintainer suggestion):** publish dates now
  come from the **crates.io index mirror** on GitHub — the `pubtime`
  field (verified live: full coverage across old/new crates, values
  matching the API exactly) lets one raw.githubusercontent fetch per
  crate cover all its versions with no crates.io rate etiquette; the API
  demotes to fallback for pre-`pubtime` lines, and "no date from either
  source" stays fail-closed. Battery grew to **12 cases** (epoch-form
  parsing, fallback-rescue positive, both-sources-silent negative); live
  cold run 0.4s, pacing gone.

### T-164 slice 2: the loader, the example league, and the format freeze (ADR-0030)
- **Landed on `agent/m2-1-library-seed` (unpushed — vet honestly red on
  serde until the maintainer records acceptance, exactly the designed
  posture):** `persist::library` — the JSON DTO seam (exact field lists,
  `deny_unknown_fields`, stable snake_case wire tokens, ContentId
  charset) and the directory loader: `league.json` required,
  `profile.json`/`team.*.json` optional objects, cross-file id
  collisions refuse (006: nothing overwrites anything), collect-all
  errors with author-rooted dot-paths, sorted directory reads so file
  order never becomes content luck.
- **Example league checked in as law corpus:** `lg.tidewater` — two
  fictional teams (ADR-0007), degenerate 26/26 modern profile, 13-man
  rosters under the cap (caps are not quotas, ADR-0024), plus a
  `README.md` in the directory on purpose: the loader ignoring
  non-library files is tested behavior. **16 loader tests** — 3
  positives + 13 negatives (envelope, tokens, charset, collisions,
  collect-all-pairs-two-defects-together). Workspace: **64 tests, all
  green**; every local gate green except vet-by-design.
- **ADR-0030 (JSON league format v1) ships with the slice** — the
  deferral ruling said the ADR belongs where reversal gets expensive,
  and checked-in bytes + future pack/DB-import consumers are that
  moment. Envelope (`format_version` refuses anything but what the
  build reads; `kind`), no `flatten` (serde forbids it with strictness
  — profiles nest), TOML demoted to possible import-time front-end,
  binary packs deferred to T-121 reading through the same DTO seam.
- **Acceptance recorded (2026-12-22, on-branch, per the WIP ruling):**
  maintainer `cargo vet trust` output — `[[trusted]]` stanzas for all 11
  crates (dtolnay ×10, BurntSushi `memchr`), window to 2027-12-23, in
  `audits.toml` (valid in either record file). `zmij` confirmed
  dtolnay-published. **First live fire of provenance Rule A caught real
  drift:** the drafted rationale row named only the tree's headline
  crates in backticks, so the gate refused until every stanza's crate
  was ledger-named — the row now enumerates the full tree and marks
  `ryu` as departed the resolution (`zmij` replaced it; any return
  re-gates). vet: 12/12 fully vetted. The license gate then caught what
  no one had noticed: `unicode-ident` relicensed
  `(MIT OR Apache-2.0) AND Unicode-3.0` — the allow-list knew
  Unicode-DFS-2016, not Unicode-3.0. Companion proposed for the branch
  (deny.toml is gated): one-word addition, OSI-approved license,
  rationale in the row. Gates exist to be surprised once, then write it
  down.
- **Small truths found building:** serde's `deny_unknown_fields`
  collides with `#[serde(flatten)]` at compile time (the nested
  `profile` object is that constraint, not style); the workspace
  `HashSet` ban reaches every crate — the loader's membership checks
  use the house `Vec` pattern, correctly; and the typos runner flagged
  a fictional surname (`Vell`) in fixture bytes — renamed at source
  (`Vale`) rather than word-listed, per the prose-cleanliness ruling.
  Fixture renames of law corpus happened *before* first commit, while
  it was still free.

### M2-1 T-164 design rulings + content-model slice
- **Maintainer rulings:** the user-facing store is **the SQLite DB**
  (single backup/move file — 006/ADR-0009 endgame), but loose files are
  the **interim** store for M2; JSON becomes the frozen interchange +
  seed format (future DB imports the same bytes; pack format T-121
  reuses it). Layout: directory-of-objects per league with
  pin-by-value (ADR-0017); roster entries frozen at
  **identity + hands + position** (attributes arrive as a separate
  pinned object at T-011); example league lives in `tests/data` during
  M2, relocating to product content later without format change.
  rusqlite deferred out of M2-1 (and the sandbox cannot compile C — no
  `/usr/include` — the deferred-capability note from M1 now has a
  date-trigger: rusqlite's arrival needs a maintainer profile decision).
- **Landed (branch `agent/m2-1-library-seed`, unpushed — serde gate
  honestly red until acceptance recorded):** `content::library` pure
  model — `ContentId` (authored, filename-safe charset), `RulesProfile`
  v1 carrying the full 10-knob honest superset with implemented/declared
  status living in code (declared knobs reject off-default: "not in this
  build"), two-tier rosters, leagues pinning by value; validation
  collect-all with dot-paths. 26 tests + clippy-pedantic clean.

### Proposal artifacts: ship as directly-applicable patches, not markdown diffs
- **Maintainer ruling (2026-12-22):** gated-file proposals under
  `private/ci-proposals/` ship as directly-applicable `.patch` files
  (generated by `git diff` itself, `git apply --check`-verified against
  the exact base tree) or whole modified-file copies the maintainer can
  diff inside git. No diffs embedded in markdown for manual extraction.
- Mechanism of the failure that taught it: in a unified diff, blank
  context lines are a single leading space and whitespace deletions are
  whitespace-only lines — copy/paste strips exactly those, so
  `git apply` miscounts hunk lengths and reports "corrupt patch at
  line <EOF>". The failure is silent per-line and total; no careful-
  pasting protocol fixes the class, so the artifact shape changed.
- Practice this retroactively requires: proposal diffs are verified with
  the REAL consumer (`git apply` / `git apply --check` in a scratch
  worktree at the stated base), not by programmatic re-application that
  would paper over exactly this packaging bug (the first workflow-polish
  proposal passed such a fake verification, then failed the maintainer's).
  Verification must run through the tool the human will use — same
  doctrine as mutation-checking the manifest self-test, one level up.

### F1 closed (M2-0): manifest verifier's negative battery is now mechanical
- M1 exit review F1 honored: the ×9 battery that survived only as prose
  (tamper, delete, sneak-in, unknown kind, no header, schema=2, bad hex,
  duplicate, manifest-absent) now re-runs on every local gate run as
  `scripts/selftest-manifest.sh`, wired into `check.sh` immediately after
  the golden-manifest gate — 11 local gates from this change.
- Shape decisions: script-first home (same doctrine as the verifier
  itself — no Rust test harness for a shell gate); the verifier runs
  VERBATIM as a subprocess per case against a disposable scratch
  mini-repo under `target/`; a case passes only on refusal **plus** the
  expected verdict string (a bare non-zero exit is not a pass — a broken
  verifier also exits non-zero). Added beyond the prose battery: a 10th
  negative (malformed record) and a **positive control** — the
  control-case method from the typos canary doctrine: a battery that
  only knows how to be red proves nothing.
- The self-test itself was mutation-checked: neutering a refusal path in
  a copy of the verifier makes the battery fail with a precise
  diagnostic — the gate protects itself.
- `bless-manifest.sh` verdict pipeline stays M1-verified-only; a battery
  for it is a named follow-up candidate if the maintainer wants
  symmetry. CI step proposed in `private/ci-proposals/
  manifest-selftest-step.md` (workflow YAML is human-delivered); lands
  inside the existing `gates` job, so branch protection is unchanged.

### M2 build order ruled: seams ride early, JSON league format
- **Maintainer ruling (2026-12-22)**, from an agent-proposed phase plan
  (question-tool round; both recommendations adopted). Dependency-ordered;
  each task lands as its own branch → PR → human merge:
  - **M2-0** F1 `check-manifest` negative-battery self-test (M1 exit F1,
    "rides early"); gates-untested-are-no-gates.
  - **M2-1** T-164 library storage + league loader + example-league
    format + load-time validation, with negative tests.
    **Rides: T-156 Rules Profile schema v1 + T-153 two-tier roster
    fields** (MVP = degenerate full-active).
  - **M2-2** T-007 state machine + half-inning checkpoint hash (T-004
    deferral closes here); conservation/legality property tests.
  - **M2-3** T-008 pitch pipeline, placeholder uniform probabilities
    (**rides: T-140** `(truth, call, call_kind)` on every adjudication
    event, canonical mode default) → T-009 base-running/fielding →
    T-010 extra innings + full headless game, AI-default both sides.
    Golden replays + game-scale double-run become the wall here.
  - **M2-4** P3 (T-011 attributes/curves; T-012 demo teams as league
    content through the loader; T-013 generator + club pool) → P4
    (T-014 harness, T-015 preset CI-green, T-016 first tuning).
    Goldens re-bless when real curves replace placeholders — deliberate:
    golden walls freeze behavior before tuning moves probabilities.
  - **M2-5** P5: T-017 command protocol, T-018 Manager AI, T-161
    personality substrate, T-019 instruction threading.
  - **M2-6** headless P6/P7/P8: play-by-play text feed; T-023/T-024
    seats + pause-to-manage hot-seat; T-025 rusqlite store with **T-165
    competition tag at first schema**; T-026 tape round-trip + mid-game
    resume; T-027 box-score queries. M2 exit lives here.
- **Seam ruling rationale (T-140/T-153/T-156 ride early):** each carries
  a day-one clause in the 001 worklist ("events carry both fields
  always" / "game-day roster present in setup + tape from day one" /
  "profile serialization frozen from first commit"). Retrofitting after
  goldens bless would force tape re-blesses and frozen-format rework —
  the exact cost the clauses exist to prevent. Rejected alternative:
  lean core-loop-first.
- **Format ruling: example-league serialization = JSON**, narrowing 006
  §4's "JSON/TOML-class". Reason: serde-JSON round-trips the full data
  model exactly; TOML's serde blind spots (enums, absent-vs-null options)
  would force format workarounds before round-trip and hash discipline
  can be trusted. A TOML human-authoring front-end stays open as a 006
  import-time convenience; loader normalizes. The choice becomes a true
  one-way door only when the T-164 format schema hardens — **ADR filed
  with the T-164 slice, not before** (domain-modeling bar: not yet hard
  to reverse).
- New dependencies arriving in M2 (serde-class) run the full ADR-0020
  ritual — vet anchor, deny, `docs/DEPENDENCIES.md` row — in the PR that
  imports them.

### Prose cleanliness policy: surface typos, exclude by mechanism (never by breadth)
- **Maintainer ruling:** files should read clean. Agents surface typos
  findings and dispose of each one — fix the misspelling, or fix the
  checker's false positive at its **mechanism**, never widen exclusions to
  buy silence. Broad rules and word-list entries are disqualifying: they
  convert a lint into a blind spot.
- Doctrine learned the hard way the same day (`_typos.toml` PR chain,
  maintainer-approved process notes):
  1. An `extend-identifiers` entry can be **silently inert** — whole-
     identifier keys match alpha ids, but hex ids split at the digit→letter
     boundary (key `71364ba` did nothing). Verify against a live runner.
  2. `extend-ignore-re` takes an **array of regex strings**; a table form
     passes TOML parsing, fails typos' schema, and the runner **silently
     falls back to bundled defaults** — a degraded-verification trap in
     tooling clothing. Caught because a known-good allowlist entry
     re-flagged (same diagnostic trick as a canary in a CI gate).
  3. Mechanism of the recurring false positive: typos word-splits only at
     digit/case/underscore boundaries, so every substring finding inside a
     hex id **requires** a digit→letter split. The rule now targets exactly
     that class (digit-bearing lowercase-hex token), which is also the
     short-hash heuristic upstream cites (crate-ci/typos#415/#484).
  4. A probe can disprove your own comment: the "defaced would be excused"
     trade-off never existed — all-alpha tokens are looked up whole and
     yield no substring findings. Corrected in-file, with the mechanism.
- **Method that worked, worth reusing:** discriminate a live config from a
  silent fallback with a control case in one probe (`71364ba` silent =
  exclusion working; the flagged two-letter token = word not whitelisted;
  `UPnP` suppression intact = config loading at all). The maintainer
  authorised killing/respawning the typos helper for exactly this purpose;
  low-risk — worst case is a session reload.

### Third design lineage (old_spec_3) audited and triaged
- **What:** maintainer-supplied design-generation prompt from the old
  work dirs (~7 KB; never specced; unrelated to the two mined lineages —
  maintainer statement). Archived verbatim under `docs/prior-art/spec3/`
  with a verdict-map README (second-attempt convention). Privacy-scanned
  clean pre-import.
- **Verdict:** ≈90% already provisioned by the trunk; several items were
  already parked VERBATIM as the 2026-12-18 maintainer-idea entries
  (ball parameters, count-shaped zone, mid-game weather drift, Retro
  Radio night, condensed pacing). The doc's odd league constraint (equal
  innings across conferences) already exists as an ADR-0025 validation.
- **Rulings (maintainer, 2026-12-22):** physics "as accurate as
  feasible" → hybrid + ladder REAFFIRMED (ADR-0003/0015 unchanged; T-029
  stays the named door); web manager client → trunk sequence stands, axum
  deferred to the 003 stack grill (IDEAS, home 003); `serde-sqlite-jsonb`
  → encoding decision parked to T-025, no crate, benchmark rides along
  (IDEAS); **two-way players → grill at rules-arc kickoff** (ROADMAP
  corpus, Roster family) — the audit's one genuinely-new RULE idea; ML AI
  → IDEAS §B with hard gates (inference-only, sole-door determinism,
  weights in Tuning Hash, opt-in flag); stadium free-walk → IDEAS §B,
  post-asset-pipeline trigger.
- **Fold-ins:** awards candidate roster (IDEAS); T-165 tournament-tag
  mapping decided at schema freeze (001); rival series = weight profile
  (002); progression application timing, day-cursor hook (002);
  ballpark facts editor named in the 006 group list; README hosting-guide
  trio tied to T-166 (003 — the port-forwarding appendix itself already
  existed; audit near-miss, hyphen); ghost mode extended to
  stat-substitution (IDEAS).
- **Rejected by existing decisions, no action:** `baseball-*` crate
  naming (would pre-empt the M4 naming gate; workspace names shipped);
  `docs/SPEC.md` single-doc shape (superseded by the suite). The doc's
  tail instructions (v1/v2/v3 build order, generate-and-ask) are
  generator-era meta, not product content.

### M1 exit review: PASS — milestone closed, M2 opens
- **Both-sides evidence at `71364ba`.** Local: `check.sh` 10/10 gates
  (nextest 32/32; the 1 skip is the intentional capture-only libm-baseline
  test in `math.rs`, documented at its site). CI: 8 success +
  `sensitive-paths` skipped — verified PR-only job, so skipped-on-push is
  the correct green. Double-run: 1168 bytes, two separate process runs,
  byte-identical (`5a82ee17…292c6361`).
- **P1 walked to closure.** T-004 ✓ with checkpoint-hash deferral to P2
  reaffirmed (lands with the T-007 state machine); T-005 ✓; replay
  encoder ✓ — no decision module exists yet, so golden-gate-before-
  decisions held structurally, not just procedurally; manifest verifier ✓;
  double-run ✓ permanent; T-006 ✓ (pinned witness matches
  `c35ce1a6…638f6e16` verbatim in `tuning_contract.rs`).
- **Gate inventory, bidirectional:** ten local gates ↔ `gates` job + five
  build-test cells ↔ TESTING-CI §2–§5; the guardrails trio maps to AGENTS
  ground rules. Only `sensitive-paths` lacks a local mirror, by design
  (PR-label state is server-side — the skip IS the mechanism).
- **Finding F1 (maintainer ruling: P2 queue item, 2026-12-22):** the
  manifest verifier's ×9 negative battery survives only as this prose —
  no in-repo artifact re-runs it (the fail-closed logic itself ships and
  gates every run). Queue a `check-manifest` self-test early in M2 so the
  gate's own regression protection is mechanical, honoring
  gates-untested-are-no-gates.
- **Finding F2 (cosmetic):** spec 001 worklist checkboxes were never
  ticked — including M0-era T-001/T-002. Corrected in this change with
  dated notes; precedent for the flow: ticks carry closure context, never
  bare x's.
- **Wording:** AGENTS active state M1 COMPLETE → M2 opens. ROADMAP table
  convention deliberately unchanged (no status column; status lives in
  AGENTS — M0 precedent held).

## 2026-12-21

### Vendored-vs-crate question: CLOSED by maintainer, criterion named
- Live experiments measured both swap candidates (uncommitted, then
  discarded): rand_xoshiro 0.8.2 = single 5,001-line audit (rand_core
  0.10.1 free via a complete ISRG+Mozilla delta chain); sha2-0.10 tree
  ≈ 9.5k residual lines after trust ops + network imports.
- **Ruling: question closed, current approach stands.** The vet bar was
  never the constraint on crate adoption — libm proves we pay the wall
  when a crate is the better tool; the vendored list is two files and
  has never caused an issue. Maintainer independently reviewed
  `hash.rs` AND `rng.rs` (personally + with other LLMs): fully correct
  on all fronts.
- **The named criterion for any future vendoring (maintainer):** a
  public algorithm/standard reference implementation MUST exist to
  check against — FIPS 180-4 (hash), Blackman–Vigna reference C (rng).
  That layer is the point of reassurance; SHA-256 was chosen for it.
- Explicitly NOT doing: no dependency-first ADR, no swap queue, no
  doc amendments from that thread. The swap pricing survives only as
  reference data for the P8 audit season (plus the January 2027
  re-check of the crates.io decision-model scanner landscape), not as
  a pending decision.

### Tuning Hash builder (M1 queue 4 / T-006): the replay-gating witness lands
- **Maintainer grill rulings (two rounds, same date):** ① kind-keyed,
  schema-versioned input set mirroring the manifest doctrine — absent
  kinds hash as *name + named-empty marker*, unregistered kinds
  unrepresentable (fail CLOSED by construction); ② `ATTRIBUTE_MODEL_VERSION`
  = reserved 0 until the P3 model (bump duty test-pinned); ③ `TUNING_MAGIC`
  (`BSIMTUN1`) rides the head of the PREIMAGE — recipe identity, so a
  layout bump reads as a format mismatch, never an opaque hash disagree;
  the digest stays the witness; ④ replay encoding doctrine verbatim
  (documented byte table, LE ints, length-prefixed blobs, order-sensitive,
  independent-oracle contract tests); ⑤ vendored SHA-256; ⑥ split home
  `sim::hash` (sole door) + `content::tuning` (input contract, ADR-0006);
  first `content→sim` edge, version-pinned; ⑦ full 32-byte witness,
  64 lowercase hex — one digest family with the manifests (truncation to
  u64 rejected: a 2³² birthday budget on a refusal gate is no gate).
- **Vendoring under hesitancy (maintainer condition: “a reference
  implementation I can verify against”):** `sim::hash` is transcribed from
  FIPS 180-4 §4/§5/§6.2 (the standard IS the reference); every pinned
  digest is re-derivable with one `sha256sum` pipe — the tool the manifest
  gate already trusts. No new dependency: vet/deny untouched by design.
- **The byte wall earned its keep immediately:** the first hand-written
  schedule carried an extra bare-x term in σ1 (the spec has none) — every
  NIST and dual-oracle (coreutils + hashlib) vector failed loudly; fixed
  against the standard. KAT corpus: 4 FIPS examples + 19-length
  padding-boundary sweep, both oracles agreeing pre-pin; a hand-derived
  preimage test and a negative suite ride in
  `content/tests/tuning_contract.rs`.
- v1 baseline witness (sim 0.1.0, model 0, profile/tables named-empty):
  `c35ce1a6…638f6e16` — external-oracle-pinned; an engine-version bump
  re-keys it through review ON PURPOSE (SIM_SEMVER is a §3 input).
- Gates: all ten local green (12 new tests; 32 total). No workflow touched.
- M1 remaining: **exit review** (double-run CI gate + items 1–4 all landed).

### In-cell double-run gate (M1 queue 3): two processes or it didn't happen
- **Maintainer ruling: option A** — give `harness` a real subcommand and
  byte-compare TWO process executions, over re-running the golden suite
  twice (indirect). §3's permanent M1 exit criterion now has a direct
  instrument: `harness dump-replay` emits canonical replay bytes for a
  fixed, HARNESS-OWNED fixture set (authority split documented: the byte
  wall is sim's golden corpus + manifest; the double-run set is the
  tool's own contract, drift between the sets is by design).
- `scripts/double-run.sh` = gate 10 of check.sh + ci-proposals step for
  the gates job (PROPOSED; maintainer lands per #17 precedent — until
  landed the gate is local + negative-tested, CI can't show it).
- **Negative-tested at both levels**: time-varying byte injected into the
  emitter → gate exits 1 on digest divergence; removed → exits 0. Usage
  errors exit 2; stdout is a pure byte channel (Write, never the print
  macros — print_stdout ban enforced by design, not coincidence).
- Deny's wildcard-ban caught the new `harness→sim` path edge (no version)
  — fixed with an explicit version pin, deny.toml untouched (gated file,
  compliant fix beats config relaxation). Root Cargo.toml untouched too
  (the `^Cargo.toml$` guardrail anchor is path-start, so crate manifests
  are ordinary files — verified against #17's CI evidence).
- M1 remaining: **T-006 Tuning Hash builder** (queue 4), then the M1 exit
  review (double-run green in CI = the last line of the milestone).

### Golden manifest verifier (M1 queue 2): script-first, fail-closed, negative-tested ×9
- **Maintainer rulings:** script-first home (no `sha2` dep / vet ritual for
  a checksum; the harness bin gets manifest logic when semantic digests
  need the engine) + **kind-keyed extensible schema** (target set = §3's
  checkpoint/event-stream/boxscore; `replay` is the only kind that exists
  today). Landed: `crates/sim/tests/golden/MANIFEST.sha256` (schema v1),
  `scripts/check-manifest.sh` (gate 9 of check.sh), `scripts/bless-manifest.sh`.
- **Fail-closed doctrine baked in:** unknown kind, unknown/newer schema,
  missing schema header, malformed digest, duplicate records, listed-file
  missing, unlisted golden on disk (wall gap), no manifest at all — all
  refuse. A manifest carrying a kind this verifier can't hash-check must
  never pass it unchecked.
- **Bless flow** (TESTING-CI §3, CI never blesses): two-step + loud —
  `SIM_BLESS_GOLDEN=1 cargo test …` regenerates bytes; `bless-manifest.sh`
  re-hashes printing unchanged/+new/CHANGED/-dropped. Bless commit carries
  a justification line. First population is **zero-bless again**: manifest
  digests equal the ancestor corpus hashes, goldens untouched.
- **Negative tests ×9 green BEFORE the gate shipped** (gates-untested-are-
  no-gates): tamper, delete, sneak-in, unknown kind, no header, schema=2,
  bad hex, duplicate, manifest-absent. Battery caught a real bless-script
  bug (per-entry verdicts swallowed into the records pipeline — silent
  bless violated the loud rule); fixed, re-verified.
- **CI enforcement is PROPOSED, not yet live** (workflow YAML is
  human-delivered): `private/ci-proposals/golden-manifest-step.md` carries
  the exact `gates`-job step + branch-protection note. The gate is fully
  live in `scripts/check.sh` meanwhile — maintainer lands the step per the
  T-005 precedent (maintainer commit into the PR branch).
- M1 queue after this: **in-cell double-run exit gate** (permanent, §3),
  then T-006 Tuning Hash builder.

### Replay encoder ported (M1 reuse queue item 1): byte wall up, zero blesses
- Reviewed-and-ported the second-attempt `replay.rs` plus its independent-
  oracle contract tests, bless harness, and 4-fixture golden corpus into
  `sim::replay` (spec 001 P1 spine: replay encoding lands BEFORE any
  decision module).
- **Prior-art layout and `FORMAT_MAGIC` (`BSIMRPY1`) kept byte-identical**
  (ruling in the PR, for review): the magic IS the format version, and
  byte-identity with the reviewed ancestor makes the port itself a test —
  the ancestor corpus replays bit-for-bit through the new encoder, so
  bytes re-blessed on entry are ZERO. A neutral magic rename can land
  later via the documented magic-bump door; port-check > branding now.
- Deliberate deviations from the ancestor: doc re-anchoring to spec 001
  §3 / ADR-0005 / TESTING-CI §3 (old-repo "B.9"/design-doc refs dropped);
  capacity arithmetic made saturation-only so the pure-promise encoder
  can't turn an absurd fixture into a debug-only overflow panic
  (correctness never depends on the hint); clippy-pedantic-clean casts
  with justified allow.
- **T-004 checkpoint hash per half-inning: deferral reaffirmed.** A
  checkpoint hashes *game state*, which does not exist until the P2 rule
  engine; the seed+encoder spine had to exist first, and now it does.
  Lands with the state machine; replays assert checkpoints then.
- This byte wall is encoder-scoped. The §3 manifest verifier over
  checkpoint/event-stream/boxscore digests stays the next queue item
  (corpus harness), then in-cell double-run, then T-006.

### libm bump-value analysis (0.2.6 → 0.2.16): no benefit; pin kept
- Maintainer question: does upgrading libm buy us ANYTHING? Survey,
  source-verified from both cached tarballs:
  - **f64 API delta is five functions**: `fminimum`/`fminimum_num`/
    `fmaximum`/`fmaximum_num` (C23 NaN-ordered min/max, added 0.2.12) +
    `roundeven`. Everything else added is f16/f128 variants; nothing
    removed. Everything else we could plausibly want — `sincos`, `fma`,
    `exp10`, `expm1`, `fmin`/`fmax` — is ALREADY in 0.2.6 (those become
    new door entries, zero version change; note FMA is sim-tree banned
    regardless).
  - Perf work (asm paths, x86 runtime fma CPU-detection, fmod
    worst-case) lives behind `arch` — default-ON from 0.2.12, and we
    would disable it. Determinism note: releases ≤0.2.11 default to
    pure software; ≥0.2.12 default to arch. Newer versions make our
    doctrine HARDER, never easier — 0.2.6 sits squarely in the
    software-default era AND is the network-audited version.
  - Accuracy work (musl sync, CORE-MATH `cbrt` port 0.2.12) is a COST
    under bit-freeze doctrine, not a benefit — we freeze bits, we don't
    chase ulp.
- Re-bless risk MEASURED (offline probe, 0.2.16 `default-features =
  false`): all 24 wall vectors AND 20 adversarial edge vectors at the
  changelog's rewrite zones (cbrt(2), denormal cbrt, expm1(±tiny),
  fmod extremes, sin(1e4+), tan(1e15), denormal hypot, sub-ulp log)
  are bit-identical: 44/44 unchanged. Low re-bless risk within probe
  coverage — not a proof of global bit-equality.
- Ruled: **no bump; no consumer trigger exists.** The audit bill still
  dominates any bump: Mozilla coverage is the single-version 0.2.6
  entry — no network delta chain to newer — so a bump remains the
  ~10k-line local `cargo vet diff` ritual. First genuine trigger on
  record: a real need for C23 NaN-ordered min/max or `roundeven` —
  this probe then lightens the re-bless half of the ritual.

### powi forensics: no libm version has it, and a bump never delivers it
- Maintainer question: do later libm versions provide `powi`; is a
  bump/audit worth it? Answer, source-verified: **no version has it**.
  0.2.16 (newest, released 2025-12-07) exposes only `pow`/`powf` in the
  pow family (crate source grepped); the merged
  rust-lang/compiler-builtins tree — where libm development continues —
  likewise has only `pow.rs`/`powf.rs` under `libm/src/math/`. Doctrine
  reason: libm is a MUSL port and C has no `powi`; std's `powi` is the
  `llvm.powif64` INTRINSIC, whose binary-exponentiation implementation in
  compiler-builtins (`src/float/pow.rs`) is a compiler-rt runtime export,
  not libm API. Related: rust-lang/rust#73920 — std `powi` itself is
  toolchain-inconsistent (LLVM codegen), so std would never have been a
  determinism door anyway.
- Empirical probe of the current shim (`pow(x, n as f64)`, offline
  against pinned `=0.2.6`): 152 cases, x ∈ {0.9, 0.99, 1.07, 1.1, 1.5,
  2.5, 3.7, 7.0} × n ∈ 2..20 — 56 differ from repeated multiplication,
  max 2 ulp; integral anchors exact (`pow(7,13)` = 96889010407). The
  shim is NOT bit-identical to std powi and never claimed to be; it is
  bit-STABLE across targets, which is the requirement — and its output
  is frozen in the bit wall (`powi_7_13`).
- Ruled: **no bump for `powi`, ever** — the named trigger is semantics,
  not versions: if a feature needs exact exponentiation-by-squaring, we
  add a ~8-line door-local binary-exponentiation helper (plain f64
  mults; vendored-PRNG doctrine: "not a dependency; the point").
  `math.rs` comment corrected: "reintroduce natively if a bump provides
  it" was a door that can never open upstream.

### Session hygiene: long-context artifacts → handoff protocol
- This session exhibited long-run artifacts: a fabricated research detour
  (question nobody asked) and a phantom inbound claiming merges that had
  not happened. Both were caught the same way: verify against origin/API
  before recording or acting. Durable rule for every session, new
  included: claimed events are not facts until the remote agrees; idle
  turns are stop-signs, not task generators.
- Handoff written to gitignored `private/handoff/2026-12-21-t005.md`;
  AGENTS.md Active state (on PR #13) already reflects M1 position.

### libm `arch` follow-up (maintainer check before locking in)
- Maintainer caught that MODERN libm defaults `arch` on ("architecture-
  specific features such as SIMD or assembly routines"). Verified against
  the registry index: `arch` is in default features from **0.2.12** up;
  our `=0.2.6` pin predates the feature entirely (`default = []`). The
  arch-conditional code that does exist in 0.2.6 is confined to
  IEEE-exact ops — `sqrt` (wasm-intrinsic + SSE2 hardware paths,
  correctly rounded), `ceil`/`trunc`/`roundf` (wasm-intrinsic + an x87
  excess-precision workaround), and a test-only powerpc64 exclusion —
  so all paths are bit-identical by contract; and none of these
  functions is exposed through `sim::math`, hence unreachable from the
  sim tree. (Corrected during pre-merge self-review: an earlier draft
  of this entry said "only sqrt" — ceil/trunc/roundf also branch.)
  Ledger now records the bump MUST:
  `default-features = false` + re-bless for any ≥0.2.12 target.
- `softfloat-pure` (HarryR) evaluated: Berkeley SoftFloat 3e in pure Rust
  — BASIC operations only (add/sub/mul/div/sqrt/fma, rounding modes,
  flags), NO transcendentals, so it cannot supply the math door; git-first
  distribution, no network audits. **Declined**, named trigger: if a
  feature ever needs bit-reproducible BASIC arithmetic on a non-conforming
  host (emulation/ZKP-class), revisit this crate family / rustc_apfloat.
- Correction to this morning's claim: `libsqlite3-sys` on the network is
  a DELTA-audit chain (0.25.2→0.35.0), not full coverage — "pre-cleared"
  overstated it. P8 still owes a base-version audit; deltas reduce the
  chain's upper-range work only.

### T-005 float discipline; first dependency inducted via network audit
- Maintainer imported the mozilla cargo-vet network (branch `libm-audit`).
  First dependency inducted with ZERO local audit work: `libm =0.2.6` is
  covered by the network (safe-to-deploy, Makoto Kato, firefox→mozilla
  aggregation). Bonus: `libsqlite3-sys` is network-audited too — P8's
  scariest item pre-cleared.
- Ruled: pin 0.2.6 over 0.2.16 — doctrine-maximal (never unaudited), zero
  ritual debt; bump ritual written into the ledger (~10k-line diff audit +
  calibration + goldens + intentional Tuning-Hash bump).
- Two self-corrections, banked: (1) "no network audits libm" was WRONG —
  my grep used `name = "libm"` against the `[[audits.libm]]` entry format;
  verify the query, not just the result. (2) `check` vs `suggest`
  contradiction was a stale imports.lock in --locked mode, not vet lying.
- Landed: sole-door `crates/sim/src/math.rs` (grep-net-enforced: `libm::`
  forbidden elsewhere); repo `clippy.toml` float/clock/map ban lists with
  per-crate deny levels (sim/content/harness on; app/persist off); value-
  stability wall = 24 frozen bit patterns incl. exact anchors (ln(e),
  hypot(3,4)); 0.2.6 API gaps handled honestly (no `powi`/base-`log` —
  absence documented, not faked).
- Gates 6→8: determinism quarantine (`cargo tree` ⊆ allowlist) + float-gate
  grep net (suppression-abuse + sole-door probes). All three new probes
  negative-tested: they can fail, which is the only property that makes a
  gate a gate.

### RNG sizing ruling: xoroshiro128++ kept (named revisit trigger)
- Maintainer question: would 256-bit be better? (Naming note: there is no
  xoroshiro256++ — 256-bit variants are **xoshiro**256+/++; xoroshiro is the
  two-word family, max 128 bits.)
- Ruling: **keep 128++**. Authors' "mild parallelism" caveat targets
  state-space splitting via jump polynomials; our stream independence comes
  from the derive_seed tree (splitmix64 per parent^stream_id) with
  deliberately short streams (≤ ~10⁶ draws vs period 2¹²⁸−1). Seed-space
  birthday risk ≈ N²/2⁶⁴ — ~5×10⁻⁸ even at a million parallel calibration
  games. Quality is a tie (both pass full BigCrush/PractRand); `next_f64`
  takes upper bits, so ++ low-bit trivia reaches nothing. wasm32 favors
  128 (2 vs 4 state words); x86 favors 256 by ~0.1 ns nobody will see.
  Decisive: 128++ arrives corpus-validated (published C vectors,
  rand_xoshiro cross-check, independent Python repro, golden freeze);
  switching would rebuild that chain for ~26 orders of surplus headroom.
- **Revisit trigger (named):** a feature needing billions of concurrently
  live streams forked from one run (beyond fan-out) → xoshiro256++ as a
  format-version bump under T-006 model versioning, golden corpus
  regenerated in the same commit.

### M1 opened: T-004 PRNG ported (review-first, byte-identical)
- Tagline merged (`37f6da3`); branch protection: all nine contexts required
  (renaming workflow jobs must update protection — names are the coupling).
- `crates/sim/src/rng.rs` ported from the second-attempt archive per the
  M1 reuse queue: xoroshiro128++ + splitmix64 seeder, translated from
  Blackman & Vigna reference C; reference-vector tests (published
  constants), cross-check history (rand_xoshiro 0.8.2 + independent
  Python impl), and golden-stream byte freeze all carried over. Arithmetic
  frozen BY OBLIGATION — any stream change is a format break.
- Flag retirement day: T-004's tests let `--no-tests pass` die from
  `check.sh` (CI proposal file updated in `private/ci-proposals/`); the
  strict zero-tests-red default now stands forever.
- Tooling root-cause (matches rust-lang/rust-analyzer#22514): rust-analyzer
  fabricates E0608 on valid array indexing when the `rust-src` component is
  absent — core `Index` impls unresolvable, so the "error" is deterministic,
  not stale-state. rustc stayed correct throughout (it is ground truth).
  Fix: `rustup component add rust-src` host-side (sandbox cannot write the
  rustup home) + proposal to declare rust-src (and drift-correct
  rust-analyzer) in rust-toolchain.toml. Interim FP dispositions stand as
  record; fresh analysis after the component should be clean unaided.
- Lesson banked (mine, from M0): crate inner attributes (`#![...]`) must
  precede items — a `pub mod` inserted above them is a syntax error.

## 2026-12-20

### M0 merged; pronunciation tagline recovered and landed
- PR #10 merged (`4e357b2`): 9/9 checks, green 5-cell spine = TESTING-CI §9
  step 8 satisfied. **M0 complete.** Branch protection: all nine contexts
  required (maintainer-set; workflow/job renames must update protection —
  names are the coupling).
- Session archaeology (~/.pi/agent/sessions) recovered the 2026-12-18
  two-reading pronunciation joke verbatim; agent wording chosen over the
  maintainer's paraphrase (DEE-mun/DAY-mohn dodges the moon/demon traps;
  "both readings are load-bearing" carries the ADR-0027 daimonion half).
  Landed under the README title.

### Final pre-merge CI review: two real breakers caught in landed YAML
- Maintainer landed `rust.yml` + normalized `deny.toml` on the bootstrap
  branch (first use of the review-file convention, now banked in AGENTS.md:
  gated proposals ship as copies under `private/ci-proposals/`).
- Review found, with sources: **`macos-13` was retired Dec 2025** (jobs would
  never get a runner) → **`macos-15-intel`** — which is the LAST x86_64
  GitHub image, sunsetting **Aug 2027**: §2's Intel cell needs a story
  before then. **`get.nexte.st/latest/linux` is pinned to x86_64** — the
  ARM cell would `exec format error` → arch-detecting `install.sh`.
  Hygiene: cargo-deny pinned `=0.22.3` (matches the locally-verified tool);
  landed deny.toml header still said "proposal copy" → fixed wording.
- Corrected files live in `private/ci-proposals/` (YAML-validated +
  assertion-checked + cargo-deny-run against them). `check.sh`: **fully
  green locally** — prerequisites, fmt, clippy, nextest (real run), vet,
  deny with live advisory db. No degradation anywhere; M0 awaits only the
  merge + the workflow firing on GitHub.

### Cargo home relocated to gitignored `private/` (maintainer middle-ground)
- Finding: the agent sandbox denies ALL writes to the home-dir cargo root
  (probe files, mkdirs, and a real uncached fetch all fail; `test -w` lies
  via access()). Builds had worked ONLY because the instance carries a
  maintainer-seeded warm cache (~851 crates); the first uncached version
  would hard-fail. Answered empirically, not assumed.
- **Ruling:** `CARGO_HOME` → repo-internal gitignored `private/cargo-home`
  — self-contained, never visible to git, survives scratch wipes, content
  fully re-derivable from network (zero backup obligation). Seeded from
  the instance's warm cache (one cp gotcha fixed: fallback copied INTO
  the half-made dir, nesting registry/registry; cleaned).
- **Verified:** `--offline` build resolves purely from the snapshot
  (integrity proof) and an uncached-version fetch downloads+builds into
  the new home (exit 0). The cargo-deny advisory-db denial resolves under
  the same root (db now lives under the new home).
- Absolute path shared in chat only, per the no-infra-detail rule.

### No-degradation rule (maintainer standing ruling)
- **Rule:** agents must never degrade or skip verification gates because the
  sandbox can't run them; limitations are surfaced to the maintainer, who
  rules on how to proceed. Degraded testing is useless testing. Promoted to
  AGENTS.md standing policy (it governs every future session).
- **Applied same-day:** `scripts/check.sh` rebuilt from honest-degrade
  (the behavior the rule bans) to strict — all prerequisites required, hard
  fail with the fix, no substitutions, and a `cargo deny` gate added. The
  sandbox's current environment inventory (missing tools + blocked linker
  exec) was reported in chat for the maintainer's fix round; per policy the
  list itself stays out of tracked files.
- Scratch convention: the session's writable scratch directory is used for
  probe/backup files (repo `target/` for check.sh probes, gitignored).

### M0 bootstrap: workspace spine, local gate mirror, vet store normalized
- Maintainer green-light after PR #9. Old-repo assets (the private
  second-attempt archive) reviewed for carry-forward.
- **Workspace (spec 001 §3 names):** `crates/{sim,content,persist,app,
  harness}` — empty spine, zero dependencies. `app` documented as the only
  Bevy-permitted crate; `persist` as the only `unsafe` site.
- **Gate lives in Cargo.toml (ported + extended from the archive):**
  workspace lints = `unsafe_code` forbid + `unused_crate_dependencies` deny
  (§5 quarantine tripwire) + the archive's clippy deny set (unwrap/expect/
  dbg/todo/unimplemented/print_stdout). Pedantic-deny on sim/content/
  harness via additive `#![deny(clippy::pedantic)]` crate attributes —
  **cargo forbids mixing `[lints] workspace = true` with local overrides**
  (compiler-caught, not doc-guessed); `persist` spells the full table out,
  diffing only `unsafe_code = deny`. Enforcement proven by live probe
  (`must_use_candidate` fired under the deny; restored).
- **Dependency-arrival reading (banked):** DEPENDENCIES' "P0 … +
  bevy/rusqlite/serde" = *arrival-authorized*, not pre-pull — under
  untrusted-by-default vet with zero audits, pre-pulling guarantees
  stop-and-ask. Deps enter when first imported, each through the ritual.
- **`Cargo.lock` committed from first code commit** (--locked doctrine).
  `scripts/check.sh` = honest local mirror: fmt, clippy, test, vet —
  degrades to compile-only where the sandbox denies gcc subcomponent exec
  (posix_spawn guard; not routed around) and falls back to `cargo test`
  when nextest is absent.
- **supply-chain/:** imported 0.4-era comment-stubs normalized to
  cargo-vet 0.10.5 format (`cargo vet init`; stub comment pre-authorized).
  Zero audits/peers by design; `vet check` green by vacuity. Peer streams
  via `cargo vet suggest` at first dependency.
- **Archive reuse:** lint doctrine + check.sh philosophy + vet/version-pin
  discipline ported; NOT ported: single-cell `cargo test` CI (superseded
  by §2's 5-cell matrix + nextest), old crate names (spec wins),
  channel=stable toolchain (superseded by exact pin 2026-12-20).
  **M1 queue (reviewed, port-with-tests, no blind copy):** vendored
  xoroshiro128++/splitmix64 rng with cross-check, replay encoder, the
  independent-oracle contract test, golden-corpus harness.
- **CI `rust.yml`:** proposed complete in the workspace PR body (workflow
  YAML is maintainer-landed); includes the artipacked fix, vet 0.10.5 pin,
  5-cell matrix, nextest. Sandbox tool gaps logged for the maintainer
  install round: `cargo-nextest`, `cargo-deny`, `rust-analyzer`, linker
  exec for local test runs.

### Persistence re-validated: rusqlite stands; compile-time query checking solved in-house (2026-12-20)
- Maintainer pre-M0 question: evaluate `sqlitex` (github.com/Nareshix/
  sqlitex) against rusqlite (ADR-0008) and sqlx, plus whether `lemon-rs`
  (gwenn) could give rusqlite compile-time query checking — a nice-to-have
  that removes a failure point.
- **Evaluation (repo cloned + crates.io/GitHub API facts):**
  - **sqlitex** — sole contributor; crates.io birth 2026-04-30; ~10
    releases; **569 total downloads**; breaking redesign live on main with
    README docs describing the old API; direct `libsqlite3-sys` FFI wrapper
    (~85 unsafe-adjacent sites) with a **hand-rolled custom SQL parser +
    type-inference engine** as the source of its compile-time guarantees
    (author concedes complex-query false positives, escape-hatch provided);
    auto-applied PRAGMAs + hidden statement caching = silent state
    decisions this project's doctrine keeps explicit. Zero audit history.
    **Rejected** — the exact profile ADR-0020 exists to stop, adopted
    whole-stack to buy one feature.
  - **sqlx** — already ruled out by ADR-0008 (2026-12-17); its `query!`
    verification would need a superseding ADR plus async/pool integration
    and offline-metadata reproducibility handling. Not worth overturning
    for a nice-to-have this cheap to replicate.
  - **lemon-rs / `sqlite3-parser`** — trustworthy provenance (tokio-
    postgres maintainer; SQLite's own lexer+grammar ported, synced 2026-
    04), but **syntax-only**: valid-per-SQLite-grammar, no schema or type
    awareness. Component, not verifier. Parked in IDEAS for future
    AST-level tooling.
- **Ruling (question tool, recommendation accepted):** **rusqlite stands**
  (no ADR change; this entry is the evaluation record). Query checking via
  a **build-time prepare-check**: `build.rs`/check-binary opens the
  bundled SQLite (the same lockfile-pinned engine as runtime), applies the
  checked-in schema, and runs PREPARE on every stored query — syntax,
  names, and parameter arity become compile failures. Honest boundary: SQLite dynamic
  typing means result-column Rust types aren't prepare-inferable; that
  residual stays with rusqlite typed `Row::get` under T1/T2, with the
  league DB single-crate-owned and schema checked in. **Skills queue**:
  rusqlite-conventions gains prepare-check pattern + PRAGMA governance
  checklist sections.
- Counters unchanged: task IDs from T-168; ADRs from 0029.
- Full-tree sweep via the pi-lens typos runner (71 tracked files, batched
  probes; LICENSE/.gitignore/.gitattributes have no language server and were
  eyeballed). Maintainer directive: exception-by-default is dead — ask
  unless objectively-not-typo; `deletable` is the preferred spelling.
- **Fixed (6):** four occurrences of the "-e-able" misspelling of
  `deletable` (GLOSSARY, HISTORY, ADR-0017, spec-006 — all the example-league
  phrase) and ADR-0026's prefix-hyphenated spelling of `mistuned` reworded
  to the closed form (maintainer-ruled wording).
- **Objectively-not-typo (ruled no-fix):** `ALS` (HISTORY naming entry = the
  disease-foundation charity walk), `LOD` ×3 = Level of Detail (ADR-0016,
  spec-005 ×2), and four hits in OLD_SPEC that are the case-split artifact
  of **UPnP**.
- **New: repo-owned `_typos.toml`** allowlisting exactly those three
  identifier families with provenance comments — pi-lens injects its
  bundled default only when no project config exists (any project config
  wins outright), so the repo now owns the exception policy. Caveat at
  commit time: the long-lived in-session checker still serves its
  startup-time config (verified: flags persisted post-addition); effect
  lands at checker restart. Maintainer ruled **no typos-cli install** —
  verification by design: next session's fresh checker loads the project
  config, and any surviving flag re-surfaces as an advisory to act on.
  **VERIFIED (2026-12-20, post-restart):** the first restart confirmed
  config loading (ALS/LOD died) and exposed the one wrong key granularity —
  extend-identifiers matches WHOLE identifiers, so the key is `UPnP`, not
  the two-letter fragment split out of it; corrected, and the second restart came back
  **0 findings across all 11 previously-flagged files**. Design worked as
  intended: surviving flags surfaced and got fixed.
- Also from the sweep: zizmor `artipacked` ×3 on guardrails.yml checkouts
  (not a typo; security hygiene) — YAML hardening proposed in chat,
  maintainer-landed file. Prior-art archive stays verbatim: allowlist
  instead of edit.
- Counters unchanged: task IDs from T-168; ADRs from 0029.

### Standing policy: no clashing PR stacks — merge-open-first (2026-12-20)
- Friction post-mortem: #5 and #6 both edited the HISTORY top and clashed
  (trivial but avoidable rebase + a header/body mispair during resolution
  that structure-checks caught pre-push — self-reviewed in the #6 thread).
- **Maintainer policy:** before opening a PR whose diff touches a region an
  already-open PR touches, prompt the maintainer to merge the open PR
  first, then branch from updated `main`. Promoted to AGENTS.md
  Conventions (policy changes agent behavior; cold sessions need it).
- Same-sitting verifications: pinned toolchain live on the box — repo
  resolves to 1.100.1 via `rust-toolchain.toml`, clippy+rustfmt installed
  with it (maintainer installed versioned toolchain after the sandbox
  write-permission note). Branch auto-delete on merge CONFIRMED on origin
  (all merged agent/* branches gone); merged local copies pruned.
  `delete_branch_on_merge` settings flag unreadable from this token
  (flaky endpoint) — behavior is the evidence.
- Counters unchanged: task IDs from T-168; ADRs from 0029.

### Toolchain pin posture: current-stable; 1.97.1 → 1.100.1 bump ruled into M0 (2026-12-19)
- Maintainer asked what specifically favors the pinned 1.97.1 over current
  stable. On-record reason for the original pick: it is **Bevy 0.20.1's
  MSRV** — the right day-zero choice at zero code (most conservative floor
  the pinned stack supports). But ADR-0020 ratified the **pin + ritual**
  (`--locked` CI, `rust-toolchain.toml`, bumps via dependency-policy, never
  ad hoc); the channel *number* was incident, not doctrine. Determinism
  rides the libm allowlist + manifest verifier (ADR-0002), so channel
  choice is ritual-reversible; staying at MSRV meant living at the
  least-tested end of Bevy's window (upstream tests current stable), 3
  releases of rustc fixes behind, and every agent coding a 3-generation-old
  compiler.
- **Ruling (question tool, recommendation accepted):** pin moves to current
  stable **1.100.1** (box-verified; re-verify at land time) as part of M0 —
  the one moment a compiler move is free: no code, no goldens, no tapes.
  The empty-spine matrix build on the pinned channel IS the validation.
  1.97.1 remains in DEPENDENCIES.md as Bevy's documented MSRV row.
  **`rust-toolchain.toml` is maintainer-landed** (trust-record file — agent
  proposed the exact content; this ruling is the dated record).
- Future bumps: ritual-gated (nightly lane green + matrix + manifest
  verifier in one PR); cadence need-triggered or per-stable, maintainer's
  call at each gate. TESTING-CI §9 step 3 amended per its discipline.
- Counters unchanged: task IDs from T-168; ADRs from 0029.

### Commit-signing stance: unsigned agent commits + verified human merge; signing surface = M4 release tags (2026-12-19)
- Raised by the maintainer after #3 merged and #4's re-merge made all
  maintainer commits show Verified. Question: sign the agent's commits too?
- **Mechanism research (GitHub docs + platform behavior):** App bot accounts
  cannot hold GPG/SSH keys at all. The only ways a bot commit shows Verified
  are (a) commits **created via the API** (`createCommitOnBranch`/git-data
  REST), which GitHub auto-signs with its web-flow key — but that flow
  re-derives commits, drops the maintainer-committer pattern, fights rebase/
  force-push iteration (this very session exercised both), and gets painful
  on multi-file diffs; or (b) a **repository verification key**, rejected
  outright: it puts the private key in agent hands, inverting the trust
  model whose whole point is that the human is the only signer.
- **Stance (maintainer picked “bank note, leave flow”):** the trust boundary
  is the **verified human merge** — everything on `main` passed a signature-
  bearing push by the maintainer; agent commits below that boundary carry
  the platform audit record (App-token identity, PR review history). Badging
  the weaker link adds nothing. **Signing where it counts: signed release
  TAGS at M4, maintainer key** — the moment a stranger needs to verify an
  artifact traces to a repo state. Existing attribution split (bot author +
  `Co-authored-by` trailer) unchanged; the unsigned maintainer-**committer**
  field on agent commits was noticed and knowingly kept (convention
  unchanged by this note).
- **Revisit trigger:** enabling a “require signed commits” branch protection
  — agent branches could not be pushed until the pipeline moved to
  API-created commits (or the rule scoped to `main` merges only).
- Counters unchanged: task IDs from T-168; ADRs from 0029.

### Import gap found & repaired: docs/TESTING-CI.md reconstructed (2026-12-19)
- **Observed fact:** `docs/TESTING-CI.md` was referenced by AGENTS.md (incl.
  “M0 bootstrap per §9”) and ROADMAP (“SETTLED 2026-12-18 → docs/TESTING-CI.md”)
  but existed on **no ref in this repo’s history** (`git log --all` empty) —
  the 2026-12-19 T-003 import missed it. The doctrine itself was never in
  doubt: the full 2026-12-18 grill record survives verbatim in this file.
- **Repair (maintainer picked this from the post-review option set, ahead of
  M0/W-ART green-light):** file reconstructed from that grill record + the
  settled cross-references (blocker 8 twice-amended text, blocker 9 pre-draft,
  §9 anchor + step-1 working-title ruling). Honest gaps are marked
  **[wording lost]** in the file itself: original M4 blockers 1–7, the
  pre-amendment preamble, and §9’s original step wording; §9’s checklist is
  re-derived line-by-line from the ROADMAP M0 row. Ratification status is
  unchanged (2026-12-18); the reconstruction banner records provenance.
- Follow-on flag for M4 (T-166): blockers 1–7 must be **re-derived and
  re-ratified** during M4 polish — the ratification stands but the list text
  is gone. Counters unchanged: task IDs from T-168; ADRs from 0029.

### Public import + full review of prior directories (2026-12-19)
- **In-depth review of every predecessor directory** (the prior private
  spec repo, the first-attempt spec, the second-attempt repo incl. its CI +
  ~430 lines of early code, and the private machine-notes repo) followed by
  a three-round maintainer grill. The design suite imports into this repo
  via branch → PR (re-satisfying spec-001 T-003 — see correction below).
- **Repo-state correction (observed fact):** the public repo was recreated
  by the maintainer AFTER the "First push landed" entry below — origin
  carries only a fresh README+LICENSE seed; commit `3981c1e` (old baseline)
  is not in the remote's history. That entry is rewritten; the import PR is
  the baseline commit of record now.
- **Rulings (question tool, all recorded):**
  1. **Sanitize-then-publish** for AGENTS.md and this file: game decisions
     stay public verbatim; machine/credential/wiring detail was stripped
     from the public copies and lives in out-of-band local tooling notes
     (gitignored). The 2026-12-19 wiring entries below are replaced by
     pointers; nothing was deleted from the local record.
  2. **prior-art ships public**, with two decision-log lines in
     `OLD_SPEC.md` redacted of maintainer name/email/GPG id (banner-logged
     in `docs/prior-art/README.md` — the only edit ever made to that file).
  3. **Hardening stack adopted from the second-attempt repo:**
     `agent/*` branch → PR → human-merge flow; CI content gates (an
     infra-detail scanner, a sensitive-paths label gate, and a hash-pinned
     README disclaimer); a local pre-commit mirror hook. Workflow YAML is
     landed by the maintainer (GitHub itself refuses App-pushed workflow
     files; the gates themselves require it).
  4. **Identity standardized:** LICENSE carries the maintainer's full name;
     every agent commit keeps the `Co-authored-by:` trailer.
  5. **Second-attempt repo** stays private as an archive; its vendored
     xoroshiro128++/splitmix64 RNG + golden-replay bless discipline are
     REUSE targets for M1 (reviewed port, not blind copy). **Brainstorm
     repo** stays private, history NOT grafted. **Agent tooling**
     (`.agents/skills/` + local notes) stays local/gitignored — verified
     current and re-copied for continuity, not published.
  6. **README** becomes the M0 stub: title "Dugout Daemon" marked working
     title, disclaimer block (hash-pinned), no third-party product
     comparison — consistent with ADR-0007's trademark posture.
- **Same-day follow-up review (skills/extensions readiness + path scrub):**
  skill stack verified complete for M0–M2 (49 dirs, hash-drift green; open
  items rusqlite-conventions + bolero confirmed as deliberate M4/M5 queue,
  not gaps — maintainer re-confirmed own-skill-at-M4 over third-party
  options). Tracked-file path scrub: local repo-directory references removed
  from this file's topology entries; tool-name narrative (pi-lens, skill
  pins) and the single-inference-slot rationale ruled KEEP-public — the
  privacy gate's line is machine mechanics, not tool names.
- **Session end state:** no M0 / W-ART green-light (maintainer calls the
  next shot). Counters unchanged: task IDs from T-168; ADRs from 0029.

### Era shift: agent-driven development, repo relocated, design suite public (2026-12-19)
- **Maintainer ruling (question round, 4 decisions, all recommendations
  accepted) — supersedes three 2026-12-18 rulings:**
  1. **Division of labor reversed.** Agents now write the code (workspace,
     CI files, implementation, docs); the maintainer reviews diffs and
     supplies design input (grill rounds, ADR rulings, milestone gates).
     The 2026-12-18 “maintainer writes all code himself” ruling is retired.
     CI gates stay the referee; agent diffs face the same review bar
     (code-review skill + ToB rust-review checklist mode) before asking
     for maintainer review.
  2. **Repo relocated.** This repo (origin
     github.com/DJ-Huntress/dugout-daemon) is the single authoritative
     home for code AND this design suite. The prior private spec repo
     stays archived off-repo, untouched, as archaeology; its 12-commit
     brainstorm history is NOT grafted (fresh-import decision of this
     ruling, re-ratified 2026-12-19) — a baseline import commit satisfies
     spec-001 T-003 (decision baseline in repo).
  3. **Docs public.** The “brainstorm docs never ship / public docs are
     hand-written crystallization” policy (ROADMAP, 2026-12-18) is
     superseded: the suite lives beside the code and goes public with it.
     T-166 shrinks to the M4 release-bundle polish (real README,
     SECURITY.md, CONTRIBUTING + condensed compatibility laws); T-167
     (ARCHITECTURE/INVARIANTS for variant authors) stands, now an in-repo
     distillation of public ADRs. ROADMAP section rewritten in place.
  4. **Linux box authoritative** for dev (agents edit + run cargo + commit
     here; rustup fetches the pinned 1.97.1; box cargo 1.100.1 advisory).
     Supersedes the 2026-12-18 “Windows host authoritative / the
     review-copy checkout is read-only” topology. `.gitattributes` `* text=auto
     eol=lf` lands now (the banked Windows-hygiene flag); cross-platform
     truth remains the CI 5-cell matrix.
- **Privacy carve-out (the one exception to “docs public”):** local
  security/environment/tooling posture moves to `private/` (gitignored):
  the pi-web-access audit (this file’s copy replaced by a pointer stub —
  it names credential stores and egress posture), the pi-extension
  catalog (was `research/extensions-and-skills.md`), and a fresh
  `private/environment.md` machine-posture note. `.agents/` (pinned
  third-party skills + INSTALLED manifest) is likewise gitignored local
  tooling, copied into the new repo so skill work continues unchanged.
  Standing rule: new security/env notes go to `private/`, leave a pointer
  here; never quote private/ material in public files, commits, or PRs.
- **Scope ruling:** setup-only this session — doc import + policy rewrite
  + LICENSE (early T-001 half) + baseline commit; M0 bootstrap awaits an
  explicit maintainer green-light. TESTING-CI preamble + M4 blocker 8 and
  the ROADMAP public-docs section amended accordingly (dated, reviewed —
  the doc’s own amendment discipline).
- **Counters unchanged: task IDs from T-168; ADRs from 0029** (policy
  reversal is recorded here + ROADMAP, same bar as the 2026-12-18
  public-docs ruling it replaces).

### First push landed — repo public at `DJ-Huntress/dugout-daemon` (2026-12-19)
- The design-suite baseline was pushed to `main` through the App
  (`huntiebot[bot]` author+committer; maintainer co-author trailer
  verified). **Rewritten 2026-12-19:** the maintainer subsequently
  recreated the public repo (origin reset to a fresh README+LICENSE seed),
  so that push is not in the current history; append-only discipline is
  live on the recreated repo from its initial commit, and the suite
  re-lands via the import PR (see the review entry above).
- PR workflow is live: agent branches (`agent/*`) → PR → maintainer merge;
  `main` protected by repo ruleset. Delivery/credential mechanics and
  failure signatures live in out-of-band local tooling notes — never in
  tracked files (standing policy).

### Agent-coding toolchain alignment: skills trim, pi-lens, ponytail (2026-12-19)
- **Skill-set re-review under the reversed division of labor** (agents now
  WRITE code): nothing becomes obsolete — the review-heavy stack (ToB
  rust-review, leonardomso rust-skills, lang-rust workflow suite, code-review)
  was built FOR code review and serves the pre-review self-review duty.
  Trim: removed 6 niche Bevy skills (voxel ×3, fluent, capture, porting) —
  genre-irrelevant, ~600–800 session tokens; re-copyable from pin #1.
  46 → 41 skill dirs; INSTALLED.md + hashes updated, drift check green.
- **Adopted (maintainer-approved):** **pi-lens 4.6.2** — pinned exact,
  never float (same discipline as pi-web-access). Review bar: tarball
  inspected (hash + notes in the gitignored local tooling notes); no
  install hooks, zero eval/`new Function` in dist, URL surface =
  per-language tool installers we don't trigger (rust-analyzer already
  present via rustup, no download path). Gains: LSP+clippy+rustfmt
  feedback on every agent edit. **ponytail ladder** (anti-overengineering
  "lazy senior dev") copied as a local skill from pinned commit
  `4b36f09c` (v5.4.0, MIT, markdown only) — its former skip rationale
  ("user writes the code") was voided by the era shift; description merged
  with upstream trigger words (INSTALLED.md row 6).
- **Declined — durable rationale:** **pi-subagents** stays skipped even
  though code-review/ToB fan-out designs assume it: the local model has
  ONE inference slot, so parallel subagents would clog the pipeline in
  unpredictable ways; sequential fallback is *known* behavior. Do not
  re-propose while the local single-slot model is primary. @plannotator
  trigger refined: first real maintainer diff-review session.
  @narumitw/pi-plan-mode dropped (we want agents write-enabled).
- **Prior-directory review** (second-attempt repo with early CI + the
  private machine-notes repo): requested 2026-12-19, completed same day —
  verdicts in the review entry at the top of this file.

- **Skill-gap pass 2 (same day, maintainer-prompted):** first pass had
  mostly re-confirmed old verdicts; re-reading the FULL catalog + ToB pin
  found real misses. Installed 8: `tdd` (was in pin #3's source all along —
  our 4-subset had skipped it; seam discipline fits sim-crate-as-seam /
  byte-replay-as-oracle), `systematic-debugging` (obra/superpowers
  `522986d`, new pin row 7 — iron-law root-cause before fixes, M1
  determinism-hunt habit), and six from the ToB pin's
  `testing-handbook-skills` plugin the original catalog never enumerated:
  `cargo-fuzz`, `harness-writing`, `fuzzing-obstacles`, `coverage-analysis`,
  `property-based-testing`, `spec-to-code-compliance`. Keyword gaps the
  Dec-17 survey had never searched: fuzz/bolero/cargo-vet — fuzz now
  covered cargo-fuzz-side; **bolero is still a verified gap** (custom-skill
  queue updated); cargo-vet ecosystem has nothing credible (ToB
  supply-chain-risk-auditor rejected: npm/PyPI/Go only). Rejected fan-out
  designs (second-opinion, parallel-debugging) — same single-slot rationale
  as pi-subagents. Hashes regenerated, 49 dirs, drift green.

### GitHub App commit identity (2026-12-19, maintainer ruling)
- **Commit identity:** agent commits are authored AND committed by the
  project's GitHub App bot identity (repo-local git identity); every commit
  carries the maintainer's `Co-authored-by:` trailer as the deliberate
  human-attribution record (2026-12-19 review round: attribution
  standardized — LICENSE names the maintainer's full name, the trailer
  stays on every commit).
- **No tokens in the sandbox, ever.** Delivery runs through host-side
  brokered credentials. Mechanics, endpoint wiring, and failure signatures
  live in out-of-band local tooling notes — never in tracked files, commit
  messages, or PR text (standing privacy gate; the guardrails CI gate
  enforces it).

### Public-docs policy: brainstorm stays private (2026-12-18, same-day refinement)
- Maintainer ruling, replacing the topology entry's M4 gate item (“publish
  the decisions”): this repo’s docs are LLM-assisted design brainstorm —
  **never published, never copy-pasted into the code repo**. Public docu-
  mentation is hand-written by the maintainer at relevance moments.
- Banked as ROADMAP “Public-docs policy”: **T-166** (M4 release bundle:
  hand-written README/SECURITY/CONTRIBUTING + condensed compatibility-laws
  section; satisfies TESTING-CI blocker 8, which gained the hand-written
  note) and **T-167** (ARCHITECTURE/INVARIANTS doc at rules-arc kickoff or
  first variant PR; distilled from whichever ADRs the maintainer vouches
  for). Player-facing docs already live as normal tasks (T-128 etc.).
- Side benefit banked: re-deriving laws in own prose at M4 = final design
  audit. Side effect accepted: the public repo will not carry the design
  minutes; archaeology lives in this private history.
- Counters moved: T-166/T-167 assigned; **next task ID T-168**. ADRs un-
  changed (0029).

### Code-repo topology: Windows host authoritative (2026-12-18)
- Maintainer codes on the Windows host (IDEs; all cargo runs there).
  Linux env receives rsync'd copies for review only; plan: a
  maintainer-created review checkout (topology since superseded 2026-12-19,
  era-shift entry above). The transient nested code-repo copy inside
  the prior private spec repo was not a commit target; its outer
  .gitignore permanently guarded the review-checkout paths against
  embedded-gitlink accidents.
- **Docs/specs stay OUT of the code repo for now** (maintainer: pure
  reference while solo-coding). Banked consequence: at M4 (repo public,
  contributor story live) the decisions must become public somewhere —
  graft docs in, publish the spec repo, or a Pages site. M4 blocker 8
  (CONTRIBUTING fork-and-PR story) assumes readable ADRs. T-003 “decision
  baseline in repo” is satisfied by THIS repo's history.
- Windows-host hygiene flags for the code repo: add `.gitattributes`
  (`* text=auto eol=lf`) BEFORE the first cargo run (rustfmt/CI vs CRLF);
  enable long paths (`git config core.longpaths true` + Win32 long paths
  — Bevy target trees); cargo exists in the Linux env but stays advisory
  — CI + maintainer's cargo are the feedback loop.

### Naming rounds 2–5 — baseball × tech direction (2026-12-18)
- Maintainer pivoted the open question toward **baseball × technology** names
  (pennant demoted — backed by history: Diamond Mind Baseball, the genre
  boss since 1987, was originally “Pursue the Pennant”). Working title stays
  **The Numbers Game** for M0 README; final pick + trademark/domain check at
  M4. Maintainer kept tracks: retro-electric + full-cyber; dropped: math-
  is-the-point + diamond-adjacent.
- **Current front-runner: FIRMWARE NINE — checked clean 2026-12-18** (no
  game/band/brand hits). Architecturally true: sim = hardware (deterministic
  laws), human seats = application layer, Manager AI = the firmware. Ruling:
  Rust puns rejected as a class — generic-word marks (Rust Belt league,
  Lifetime Baseball facilities, Left/Right Field Line blogs all collide).
- Machine-axis additions (UNCHECKED): Base Address, Base State, State
  Machine, Clockwork Nine, Interrupt Nine. Retro-electric keeps: Slide Rule
  (generic-mark caveat), Analytical Nine, Firmware Nine. Full-cyber keeps:
  Neon Nine, Static Nine, Dead Spin.
- **Killed by collision check (don’t revive):** Diamond Matrix (live 2025
  USPTO filing + Diamond Mind/Diamond Dynasty crowding + WB Matrix), Neural
  Nine (GitHub game-AI project + dev-YouTube creator NeuralNine + engine
  isn’t neural — fails honesty doctrine), Hashmark (fantasy platform w/
  baseball + itch sim), Nine Volt (Nintendo’s WarioWare 9-Volt), Tape League
  (tape-ball cricket subculture), Rust Belt, Lifetime Average, Right Field
  Line, Night Shift (1990 Lucasfilm game + active VN), Intentional Walk
  (ALS charity walks), Robot Umpire/RoboUmp (generic ABS term), **Ghost
  Runner (Ghostrunner — registered 2022, ACTIVE game franchise; the
  heartbreak kill)**, Handshake (Handshake.com + Handshake Bets + game
  studios).
- Round 4 (machine-inside-the-diamond deepened): **Electric Nine checked
  ~clean** (adjacent name: band Evil Nine). Unchecked pool: Dugout Daemon
  (Unix daemon + Socratic daimonion), Clockwork Nine, Base Address, Base
  State, Interrupt Nine, Hot Seat. **Structural finding:** real baseball
  idioms die on collision (too beloved to survive unbranded); coined
  machine-word + “Nine” compounds keep surviving — “Nine” carries baseball
  so the machine half can be weirder.
- Cargo Cleats: maintainer ruled **unbanked** (canary bot stays unnamed).
- Round 5 convergence (maintainer ruling): **[x] Nine derivatives rejected**
  (nothing hit like Firmware Nine). **Firmware Nine = front-runner**; **Dugout
  Daemon = maintainer-loved runner-up** (concern “overemphasises management”
  answered: management IS the game’s verb; dugout is the seat both human and
  AI occupy; daemon = the process + the Socratic daimonion of ADR-0027’s
  named voices). Checked 2026-12-18: exact phrase unclaimed (only a Steam
  forum username — add handles to the M4 acquisition list); neighbor risk:
  DAEMON X MACHINA (Marvelous, reg. 9/41, active, Nintendo-published) —
  distinguishable compound, needs counsel at M4. Electric Nine → pool.
  Naming lane parked; final call at the M4 trademark/domain ritual.
- **Same-day reversal (maintainer ruling):** Dugout Daemon promoted to
  **front-runner**, Firmware Nine to runner-up — preference stated, caveats
  accepted (Daemon X Machina screen stays on the M4 counsel list, worth
  starting early; pre-M4 rename cost is trivial — GitHub redirects old repo
  names, while early use quietly builds common-law priority). Handles
  (GitHub/itch/socials) go on the M4 acquisition list. **Dugout Daemon
  also promoted to M0 working title** — README stub + TESTING-CI checklist
  step 1 updated; The Numbers Game retired to the pool.
- Counters unchanged: T-166 / ADR-0029.

### Tests & CI doctrine grilled → docs/TESTING-CI.md (2026-12-18) — first grill of the code era
- P0-kickoff grill, 2 rounds / 11 decisions via question tool. Settled:
  - **Matrix:** full 5-cell (ubuntu x86_64 + arm64, windows x86_64, macOS
    arm64, macos-15-intel) on EVERY PR and merge — maintainer ruling:
    thoroughness over runner cost (public-repo minutes unmetered; 6 h job cap
    managed via nextest partitioning). Windows-arm64 joins only when a
    product artifact ships there. Facts banked: arm64 GH runners GA/free for
    public repos (2025-08); macos-13 retired 2025-12; Intel macOS =
    macos-15/26-intel **sunset Aug 2027** → x86_64-macOS determinism becomes
    release-time local attestation after that (M4 item 9 pre-drafted).
  - **Byte identity:** committed sha256 MANIFEST (checkpoint + event-stream
    digest + boxscore); CI verifies, humans bless (justification line +
    intentional Tuning-Hash bump; patch-notes idea hooks here); in-cell
    double-run = permanent M1 exit.
  - **Tiers:** unit / property (proptest test-crate-only, fixed CI seeds,
    committed .proptest-regressions) / golden (**T3a byte wall = manifest
    verifier, NOT insta**; T3b human-readable = insta, INSTA_UPDATE=always
    banned) / integration.
  - **Strictness:** workspace lints deny-warnings; clippy pedantic deny on
    sim/content/harness (allow needs justification); #![forbid(unsafe_code)]
    everywhere but persist; unused_crate_dependencies deny = quarantine
    tripwire; rustfmt default; fuzz/ subworkspace gets its own nightly pin.
  - **Flakes:** zero retries workspace-wide (a flake on a deterministic
    engine is a bug); #[ignore] quarantines carry issue + expiry; expired
    quarantine = CI red; 003-era retry overrides need dated justification.
  - **Fuzz:** bolero stable lane (corpus replay + bounded random as ordinary
    nextest tests, every cell, corpora in-repo) + nightly cargo-fuzz
    libFuzzer/ASan scoped to fuzz/ subworkspace (Linux legs only — cargo-fuzz
    has no Windows), 2 h/target start; crash → seed → Lane-1 fixture.
    **Hard parser limits (size/depth/count) from each parser's day one**, caps
    are compatibility-visible.
  - **Nightly:** full calibration table + 1000-game soak + fuzz + canary
    (arms day S-A lands); PR gets path-filtered small-N calibration smoke;
    nightly red auto-issues, non-blocking — but canary/calibration red blocks
    release; triage ≤ 3 working days. Float gate = clippy disallowed-methods
    primary + grep net for allow-abuse.
  - **M4 release gate ratified as drafted:** 9 blockers + advisories.
- **Working title: The Numbers Game** (custom answer; final naming +
  trademark/domain check before release #1). M0 README stub uses it.
- No new ADR (doctrine doc is the record); counters unchanged T-166/ADR-0029.
  AGENTS Active state + ROADMAP trigger row updated.

### Rules corpus Vol 3 + shootout + extension story + vanilla wall (2026-12-18)
- Ratified (ROADMAP grill row + IDEAS): **counts** (strikes-per-K,
  balls-per-WW, foul-state family incl. third-foul-is-out, zone-position
  era), **geometry** (mound-distance — 'the' run-environment era knob;
  base-distance), **endurance** (Iron Man, three-batter minimum, auto-IBB,
  mercy, **21 aces** = the 1845 win condition), **roster** (Rover 10-man,
  FXL/DH variants, steal-legality), **adjudication** (appeal plays,
  plugging, balk-penalty ladder + balkless era, discretion trio). Era-shaped
  knobs cross-linked into the era-preset entry with calibration duty.
- **HR shootout** (maintainer's): 3 batters × 1 BP pitch, HRs score, sudden
  death — **prior art confirmed**: second-attempt rulebook model already
  parameterized it (hook 8b, params identical). Corpus poster child.
- **Extension story (open source)** banked in ROADMAP: variants are engine
  code; the extension path is fork-and-PR under **CI contribution gates**
  (golden walls, additivity/tombstones, tape discipline, deny/vet,
  determinism quarantine), shipped as GitHub Actions **as soon as M0–M2
  base lands**. Data-only pack wall for user content untouched; framework
  over exhaustive options stated.
- **Progressive rules disclosure (vanilla wall)** — IDEAS: knob presentation
  metadata `essential | advanced | chaos`, UI-only (never serialized/sim),
  defaults essential. Chaos wing unlocked on demand; both tiers replay
  identically.
- Also parked (IDEAS): streamer program feed (Director channel, not
  screenshot mode), league share codes (tape doctrine pointed at sharing),
  watch-party sync (tape + start-time), season yearbook, the presser
  (quotes from ADR-0026 audit records — honest flavor), real scoreboard
  output (JSON-lines/UDP for garage modders).
- **Counters unchanged: T-166 / ADR-0029 next.**

### "Roll with it" batch ratified (2026-12-18): ADR-0028 + T-165 + 18 parked entries
- All 22 assistant/maintainer ideas accepted by maintainer. Banked now:
  **ADR-0028** (text is content: system strings locale-keyed, CONTENT
  strings are literals ALWAYS — user fiction never translated; Unicode
  end-to-end; font-atlas glyph policy = Asset Contract line; announcer
  templates take slots not names) and **T-165** (competition tag at game
  birth: spring|regular|postseason|exhibition; 001 P8 + 002 T-032 +
  GLOSSARY 'Competition Tag').
- Parked (IDEAS §A batch): protests/suspended games (**the tape can
  rewind** — checkpoint re-resolution, truth-arc era), forward-sim
  probability panel (parallel runner's first consumer), **Pressure Index**
  (maintainer's: leverage from tape state = the honest heart-rate), HR
  Derby weekend, spring-training preset, tie last-resort ladder, walk-up
  music/theme nights (user-supplied audio only), Time Machine mode (era ×
  era, governing-profile demo — mini-grill when two era presets exist),
  Legends mode (fictional IP-safe by doctrine), positional anarchy knobs,
  pitch arsenal spectrum, broadcast skin packs (Retro Radio = accessibility
  cross-link; fireworks), announcer personalities (0027 pattern → booth),
  **Umpire Seat** (seventh seat; human/chat IS the calls; seat-Table
  protocol touch → 004 kickoff design), chat-as-crowd, explain channel,
  challenge leagues, franchise encyclopedia. Fantasy-rule corpus (no foul
  territory, 3-2 league, quarter-innings, no-gloves, sudden death, anarchy
  minimums, count zone, underhand) appended to the ROADMAP rules-arc grill
  row as Test Corpus Vol 2.
- Honesty law re-affirmed: broadcast shows only tape-derived values — the
  fake-data veto stands; derived-from-state (Pressure Index) is the pattern
  for 'emotional telemetry' forever.
- **Counters: task IDs from T-166; ADRs from 0029.**

### Maintainer idea batch triaged (2026-12-18): 18 items, zero grills earned
- Already incorporated: series-length-by-stage (grammar field, ADR-0019);
  player/ruleset/league editors (006 + wizard; added surface clarifications:
  0–100 editable, 20-80 read-only derived, outcome-stat inputs refused,
  declared-knob reject-paths as "not in this build" UI); full MLB reviews +
  challenge counts + ejections (rules-arc entries, challenge count named as
  a Rules Profile field); player ABS challenges (**already reserved
  end-to-end: `challenge_play` × `umpire_mode: abs` — parameterization of
  ADR-0021's seam**); traits (formalized from second-attempt salvage: ≤3,
  condition-gated bounded deltas, closed condition set, no-orphans).
- New IDEAS entries: **Strike zone model** (stance-matched height = truth-
  function personalization, 001 truth arc; count-shaped zone = variant-menu
  test case #1 for the rules-arc kickoff grill); **Format author UI** (006
  editor sibling over §6A grammar); **Character creator** (W-ART lane —
  levers are whatever Asset Contract v1 defines; face bones = pre-built
  Freeze-lift door).
- Additions to existing entries: mid-game weather drift (same rules-side
  promotion as rainouts — engine state + seeded transitions); umpire editor
  = editor family when pool promotes; ball parameters (hybrid: era curve
  presets; physical ball@ver = physics-ladder Door 2/3 asset, build only
  when a door needs it).
- No spec/ADR changes; **counters unchanged (T-165 / ADR-0028 next).**

### Integration roadmap grilled → docs/ROADMAP.md (2026-12-18)
- Four forks, all recommendations: **first playable = headless-complete**
  (seed→9 innings→text feed→golden replay→pause-to-manage→tape round-trip,
  no window; window = M3 internal); **library-seed slice into P2** — T-164
  minimal 006 subset (library storage + league loader + example-league
  format), demo teams ship AS example-league content (T-012 amended; P2's
  stale "hardcoded rosters" title fixed — ADR-0017 from game one); **Watch
  first, manage later** ladder: M0 bootstrap → M1 determinism → M2 headless
  → M3 MVP-internal → **M4 observer league = PUBLIC RELEASE #1 (MIT ratchet
  crossed, deliberately small)** → M5 manage+content (006∥007∥S-B/S-C) → M6
  network (003 + sealed-from-humans invariants) → M7 Twitch+broadcast depth;
  **W-ART starts NOW in parallel** (Asset Contract drafting needs no code;
  skeleton+face-bones/UMPIRE/palette-placeholder clauses carried).
- ROADMAP owns cross-spec order; specs own intra-spec order + task IDs. Grill
  trigger queue inside ROADMAP (weather@M4 kickoff; variant-menu rulebook@
  rules-arc kickoff; economy@pre-S-C; accessibility@005b; expansion@ask;
  ghost@post-P4; 004@first-stream).
- **Counters: T-164 consumed (library-seed slice); next T-165; ADRs from
  0028** (roadmap judged below ADR bar — it's an index of decisions, each
  already in an ADR or this entry; ROADMAP.md is the standing correction
  target if a ladder change is ever ratified).

### GLOSSARY loss + recovery; archives; second-attempt mining (2026-12-18)
- **Incident:** user copied old/'s glossary over root GLOSSARY.md and moved
  the tainted file (our copy destroyed; the old 57-line glossary now rests at
  old/GLOSSARY.md). **Fully reconstructed** by replaying every successful
  write/edit op against GLOSSARY.md from the local pi session logs
  (gitignored, out-of-band): 1 write + 15 edits, zero
  misses, 636 lines, no contamination; verified vs known session state.
  Recovery recipe kept out-of-band (parse toolCall blocks {name,arguments}, skip
  ops whose toolResult isError, apply in order). Added a standalone
  **Selection** glossary entry (was avoid-list-only). No git existed →
  **recommend `git init` + commit the suite NOW, and at P0 make committing
  reflexive.** Lost-work insurance is protocol now.
- **Archives:** prior art consolidated under `docs/prior-art/` (2026-12-18): `OLD_SPEC.md` (first attempt) + `second-attempt/` (second
  attempt: 9 ADRs, 6 design docs, their glossary) — referenced-only, not
  live. All live docs' OLD_SPEC.md paths updated to docs/prior-art/. Second attempt
  is NOT discard: mined into `docs/IDEAS.md` §"SECOND-ATTEMPT MINING" —
  headline finds: executed dual-integrator spike evidence (T-029 prior art),
  variant-menu/hook rulebook architecture (rules-arc grill candidate),
  no-orphans/no-silent-constants calibration checks, outcome-stat-attribute
  tautology rule (006 editor), draft0 coefficient discipline, single-file
  saves. Verdict map: `docs/prior-art/second-attempt/README.md`. Root kept clean per maintainer policy (2026-12-18); nothing irrelevant found to delete.
- **Counters unchanged: T-164 / ADR-0028 next.**

### Manager personalities + difficulty grilled → ADR-0027 (2026-12-17)
- Four questions, all recommendations accepted: personality = **bounded
  bias-vector over the named Manager-Layer channels**, archetypes are preset
  vectors (data); managers are **generated individuals with career ledgers**
  (from season one, S-A; hiring/firing/ejections = named doors); difficulty =
  **competence scalar, declared** (1.0 realistic the only live tier, non-1.0
  rejects per ADR-0025 doctrine; orthogonal to personality); **Instructions
  override** (seat holder IS the manager; DecisionRecord names the decider;
  personality governs AI seats/Assistant/fallbacks). Three dials, three
  homes: personality (HOW) / competence (HOW WELL) / front-office Q (WAR
  ROOM) — glossary enforce. Guardrail: channel ranges + harness SAMPLES the
  personality space, bands green across vectors.
- Patched: 001 Manager Layer bullet + **T-161** (P5, next to T-018); 002 S-A
  **T-162/T-163** (individuals+ledger, rollout test); ADR-0027; GLOSSARY
  'Dugout' section; IDEAS entry CLOSED.
- **Counters: task IDs from T-164; ADRs from 0028.**

### FA market deep-grill → ADR-0026 (2026-12-17)
- Four questions, all recommendations accepted: **sealed simultaneous best
  offers**, one deterministic marquee-first pass (no-first-mover property is
  TEST-ENFORCED: permuted filing order → identical outcomes); **competitive
  premium** = valuation × (1 + k·suitor-count); **players choose** via
  per-player preference utility (money/winning/term/loyalty + seeded taste —
  mercenary vs cup-chaser; highest bid can lose); **penalty-soft budgets**
  (above-comfort legal: steep AI utility penalty, loud human warnings — no
  hard blocks; premium must be able to fire near the cap); **loyalty uplift
  only** (incumbent re-signs through the SAME market, utility-side nudge
  sized in League Config; matching rights REJECTED — second-protocol cost).
- Recording: every signing = League Tape event + audit record w/ winner's
  utility breakdown; offers read 007 card_view (the market is the Fog's
  exam); human GM offers pinned, Assistant proposes AI default; fantasy
  day-0 market = the cold-start fix mechanism; pipeline order rollover →
  expiries → MARKET → draft. Auction (D56) stays parked as a mode OF this
  market; sign-and-trade stays a rules-composition (IDEAS/S-D).
- Patched: 002 §4 (Transactions wording + new FA Market bullet), T-048 line
  re-pointed, new S-C block **T-158…T-160**; ADR-0026; GLOSSARY 'Free agency'
  section (Penalty-Soft Budget avoid: not a "salary cap"); IDEAS sealed-
  market entry CLOSED, auction entry re-homed to ADR-0026.
- **Counters: task IDs from T-161; ADRs from 0027.**

### Rules knobs + pitch clock grilled → ADR-0025 (2026-12-17)
- Four questions, all recommendations accepted: **profile schema v1 = honest
  superset** — full harvested knob list adopted in one schema step with
  **implemented-vs-declared status**; declared knobs validate + reject
  non-default ("not in this build", the challenge_play trick); serialization
  frozen from first commit (profile format IS tape format). **Two clocks, two
  homes:** pitch clock declared (MVP on-screen clock = 005 pacing display,
  penalties ship with the rules arc); shot clock stays 003's seat pacing —
  words never interchangeable. **Ties + auto_runner land with S-A formats**
  (T-157): T records, W/(W+L+T), chain consumes head-to-head ties, elimination
  stages reject tie-enabled profiles at setup, `seven_inning` preset rides.
  **Home governs**: effective profile = home team's, RESOLVED snapshot in tape
  (never re-derived), league-wide shared `regulation_innings` (mixed game
  lengths = statistics lie). Doctrine generalized: *declare early, reject
  loudly, implement when calibrated*.
- Patched: 001 §6 (2 bullets) + **T-156**; 002 §6A (chain ≠ tie game) +
  **T-157** (S-A additions block); ADR-0025; GLOSSARY 'Rules Profile' section
  (Declared Knob, Effective Profile, Auto Runner — avoid 'ghost mode'!, Tie
  Game, Pitch Clock — avoid shot-clock conflation); IDEAS harvest entry CLOSED
  (named schedule profiles stay data presets for S-A generator).
- **Counters: task IDs from T-158; ADRs from 0026.**

### Two-tier rosters grilled → ADR-0024 (2026-12-17)
- Four questions, all recommendations accepted: sizes as **Rules Profile
  fields** (`active_roster_size`/`gameday_roster_size`, era profiles inherit —
  1870s = 10-man for free; 002's League-Config 'roster caps' wording corrected);
  game-day roster **in the tape from MVP, degenerate** (= full active roster —
  format ships now so no tape/save format ever changes at S-C); composition =
  **AI engine step (seeded, decision-logged, IL-aware) + LockLineup's optional
  game-day payload** (lineup ⊆ game-day ⊆ active; no new command vocabulary;
  live-mode phase rides the shot-clock regime); **strict containment** — in-game
  subs draw only from the game-day set (position-player-catcher edge is a
  feature the 27th-man drama earns).
- Patched: 001 §6 + **T-153**; 002 §2 wording + **T-154/T-155** (composer +
  test matrix); ADR-0024 (game-day roster = locked bytes, D26/ADR-0005 line);
  GLOSSARY (Active Roster, Game-Day Roster — avoid 'lineup'/'starting roster');
  IDEAS mining entry CLOSED. Deferred: per-game size variation (27th-man knob).
- **Counters: task IDs from T-156; ADRs from 0025.**

### Scouting Fog grilled → SPEC 007 + ADRs 0022/0023 (2026-12-17)
- Six-question grill, ALL recommendations accepted: **visibility axis** (full_info |
  range) at league creation with **RANGE DEFAULT** (full_info = opt-out + byte-
  identical regression guard); **20-80 subskill layer uplinked** as part of Fog —
  9 subskills + Composite C derived pure over 0–100 sim attributes (bands/display/
  valuation all speak subskills; '55 hit tool' vocabulary law); seam = ALL
  front-office valuation reads `card_view(org, player)`, broadcast may read PUBLIC
  perception (soundbites follow the fiction — ADR-0015 honesty), **sim/Player-Agents
  immune** (same lineup card → identical baseball); posterior v1 = clamped recency
  blend (inverse-expectation machinery deferred with eternal); human GM seat
  FOGGED + true-card toggle (user-only, default off, never recorded); **Q ships
  v1**, seeded per org, user-org settable, reputation-visible to audiences only,
  improvement behind the economy door.
- Asymmetry law: **GM-vs-reality, never GM-vs-GM-data** (bands/public perception
  identical for all; orgs differ only in interpretation). Audience classes:
  true card=technical; public=all; posterior=own seats+technical (003 regime).
- New: `docs/specs/007-scouting-fog.md` (T-144…T-152, ◇ tasks pre-sequence S-C),
  ADR-0022 (fog seam; twin of 0021), ADR-0023 (derived subskills; N(50,10)
  invariant; WAR-anchor = calibration data). 002 §4 gained the integration
  note (T-048/T-049/T-054/T-143 consume the seam). IDEAS: Fog + 20-80 entries
  CLOSED; eternal updated (rides 007 §9's named slot). GLOSSARY 'Scouting Fog'
  section (True Card avoid-list: no 'OVR').
- **Counters: task IDs from T-153; ADRs from 0024.** Spec suite = 001–007.

### OLD_SPEC.md (now docs/prior-art/OLD_SPEC.md) mined — 17 features distilled to IDEAS.md (2026-12-17)
- Read all 2,142 lines of the user's prior-attempt spec (decision log D1–D60).
  Same toolchain/Bevy pin, same determinism religion, MIT/fictional content —
  the two specs are cousins with different spines: theirs PHYSICS-FIRST (analytic
  ballflight, 240 Hz substeps, card fields feed physics), ours hybrid-curves
  (ADR-0003). Spine, openh264 default, and no-network posture NOT imported.
- Confirmed already-in-our-stack (no action): fantasy draft (= T-141/142, arrived
  the same DAY as their D36 creation draft), rookie draft (D46/D52 ≈ T-049),
  expansion draft (D38 = the reallocation engine we banked yesterday — their D49
  'expansion-then-rookie' ordering is a good seed detail), trades D54 (S-D),
  FA market D53 (S-C), minors D44 (S-E), formats D21/OQ-16 (S-F grammar supersets
  theirs), manager seats/web console (001/003), ballpark editor + custom rosters
  (005/006), review OQ-13 (IDEAS), umpire cards (ADR-0021 seam + parked pool),
  content store/snapshots (ADR-0009), god mode (002 S-B), MP4 (stance v2 supersedes).
- NEW distilled into IDEAS §A: two-tier rosters (D39, PROTOCOL — grill pre-S-C),
  Rules-Profile knob harvest (auto_runner/ties/pitch clock/shift/per-conference/
  schedule profiles/7-inning — incl. rules we never had), 20-80 scouting grades
  (D60 display layer), Scouting Fog + front-office quality Q (D58/D59/D40 — the
  BIG one: banded cards, public perception, bust/bargain engine; grill BEFORE
  S-C's valuation work), FA sealed market + preference utility (design material
  for T-048), FA auction mode (D56), sign-and-trade-as-eligibility (D57),
  condensed-game pacing (005), highlight flags+marks+two-pass manifest (maps 1:1
  onto clip-export stance v2), parallel season runner (D45), backup/restore +
  tagged zstd envelope (D30/D32 — ratchet-aligned), weather gameplay seeds (D19).
- NEW distilled into IDEAS §B: GHOST MODE (counterfactual tape forks — nearly
  free on our checkpoint+command-log substrate; first candidate post-P4) and
  Eternal league mode (D58 — rides on Fog machinery, strict sequencing).
- Consult-as-prior-art notes: §9.8 calibration band table (001 harness), D53–D59
  market machinery (S-C grilling), D18 umpire params (human mode), per-name RNG
  stream conventions. OLD_SPEC.md (archived; now at docs/prior-art/OLD_SPEC.md as of 2026-12-18) stays in-repo as prior art (delete decision
  deferred; it is append-only history otherwise).
- **Counters unchanged: T-144 / ADR-0022 were next AT mining time; see the
  Fog entry above for current counters.** No spec amended by the mining itself —
  IDEAS entries + cross-links only.

### Drafts triaged: rookie draft already specced; fantasy draft promoted (2026-12-17)
- ANNUAL ROOKIE DRAFT: **already in the trunk** — 002 S-C (Draft Class generation,
  10-round config, reverse standings) + T-049/T-050/T-051. No action.
- FANTASY DRAFT = promoted & amended into 002 §4 + tasks **T-141…T-143**: it is
  parameterization #1 of a general **Reallocation Procedure engine** (snake/coin-flip/
  reverse order, eligibility/protection, position-cap legality w/ deterministic
  re-pick, pace regime, leftovers→FA Pool = S-C cold-start fix). USER decisions:
  **fresh one-year contracts** (no inherited dead money); **playable + auto fallback**
  (first interactive front-office surface; AI drafts via T-048's ranked-value engine
  + value table). 006 wizard gains roster-priming step (generate | fantasy draft).
  One-wall-three-doors note: expansion draft (IDEAS updated) and Rule 5 (rulebook
  entry updated) share the engine — house pattern per ADR-0019 (one engine, variants
  as data). No ADR (borderline; recorded in amendment + here). Glossary 'Roster
  acquisition' terms; IDEAS cross-links done.
- **Counters: task IDs from T-144; ADRs still from 0022.**

### Umpire SEAM grilled — calls vs truth (2026-12-17) — ADR 0021
- USER decisions (all 4 seam questions, recommendations accepted): events ALWAYS carry
  **(truth, call, call_kind)** (no schema fork ever; canonical mode emits them equal);
  split GENERALIZED to all adjudications (BALL_STRIKE, SAFE_OUT, CATCH_NO_CATCH,
  FAIR_FOUL, HR_BOUNDARY, INTERFERENCE) — MLB's real review set, not a pitch special
  case; **tiered truth** (seats NEVER live-truth — challenge integrity; spectators
  Reveal Policy default after-next-pitch; technical/tape always; lives in 003's
  audience regime); **`challenge_play` reserved** in command registry (reject-path
  test 'not in this mode').
- **The game advances on the CALL, never truth.** Umpire Mode = Rules Profile field
  (canonical|human|abs|hybrid; default canonical = zero calibration impact). Era
  presets inherit 'the 1970s zone' as a data knob by construction.
- **TERMINOLOGY LAW:** 001 resolution step 1 renamed Call → **Selection**; 'Call'
  now exclusively means adjudication (glossary avoid-list updated). Patched: 001
  (+§4 step 6 Adjudication, +T-140 appended), 003 (truth policy bullet), 002
  deferred (umpire pool, design parked in IDEAS), ADR-0021, GLOSSARY
  'Adjudication' section, IDEAS.md (5 parked umpire features with homes: pool 002,
  review 001-arc, ejections, chat challenge-poll 004, presentation 005 + Asset
  Contract 'UMPIRE role' one-liner).
- **Counters: task IDs from T-141; ADRs from 0022.**

### Dependency policy adopted + banked (2026-12-17) — ADR 0020
- USER DECISIONS: full policy banked today; **cargo vet untrusted-by-default from
  T-001** (stricter than my 'vet at 003' rec — supply-chain posture matches the
  pi-web-access audit culture of this dir).
- Four clocks: (0) engine/toolchain already pinned (bevy 0.20.1, rusqlite, libm,
  vendored PRNG); (1) committed Cargo.lock + --locked CI + rust-toolchain.toml from
  first commit; (2) P1 **determinism quarantine**: sim crate deps = CI-enforced
  allowlist {sim, content, libm, std}, libm EXACT-pinned, bump ritual = calibration CI
  + golden replays + intentional Tuning-Hash bump; (3) **growth mirrors the spec
  roadmap** — tokio/WS at 003, rav1e/matroska at clip-export promotion, Opus at clip
  audio, xlsx crates never before the spreadsheet phase. Parked ideas = zero deps.
- Licenses: runtime = permissive allow-list (deny.toml); GPL/AGPL/LGPL refused;
  external-process template (the ffmpeg stance) is the only exception path;
  build-time tools exempt. MPL-2.0 tolerated, flagged for revisit.
- Files banked: `docs/adr/0020-dependency-policy.md`, `docs/DEPENDENCIES.md` (the
  ledger — a dep without a row is a review violation), `rust-toolchain.toml`
  (channel 1.97.1), `deny.toml`, `supply-chain/{config,audits,imports}.toml` stubs
  (all marked: wire into CI at T-001; cargo-vet seeds normalize on `cargo vet init`).
- **ADRs consumed through 0020.**

### Formats & tournaments grilled + grafted onto spec 002 (2026-12-17)
- **Spec 002 amended**: new **§6A / phase S-F 'Formats & Tournaments'** + tasks **T-129…T-139**
  (grammar tasks T-130/T-131/T-133 sequence INTO S-A). ADR **0019**.
- USER decisions: staged-pipeline grammar (RoundRobin|SingleElim|DoubleElim + Cut +
  best-of-N + reseed|fixed) committed **conditional on extensibility** — made structural:
  stage types are seeded-table→seeded-table plugins, `format_version` on configs, formats
  stored by value ⇒ Swiss/DAG later is additive; old saves/tapes replay by value.
  **Postseason = tournament preset #1** (WC3→LDS5→LCS5→WS7, reseed, 2-2-1-1-1) — bespoke
  October logic explicitly forbidden (rewrite trap named in ADR).
- Tiebreaks = data-driven **criteria chain** (h2h %, run differential, records, PRNG coin
  flip, one-game playoff; default = legacy behavior). MLB real tiebreakers deferred AS
  CHAIN CUSTOMIZATION. Standalone scope taken: exhibition series (also the playoff-sim
  toy) + cups (transactions frozen). Named deferred: Swiss, mid-season invitationals,
  composite-team cups, stage DAGs, bracket reset.
- Consequences banked: League Tape gains series_clinched/bracket_advance/
  tiebreak_game_scheduled; champion-determinism-from-tape = tested property; 006
  schedule-spec designer + wizard gain Format authoring (editor-first). Sections of 002
  renumbered (Determinism now §8); 'custom league creation' deferred item now points
  at spec 006.
- **Counters: future task IDs from T-140; ADRs from 0020.**

### Clip/video export — STANCE v2 (2026-12-17; supersedes same-day v1)
- User research surfaced: Cisco OpenH264 is **Constrained Baseline only** (README:
  CBP up to L5.2 — verified 2026-12-17; no CABAC/B-frames ⇒ ~20–40% worse than
  x264-High, itself ~30–45% behind AV1; worst on synthetic/game content). v1's
  Cisco-binary H.264 path deleted (patent-clean but a CBP quality dead-end).
- **v2 (user-adopted):** ① primary = two-step **batch** export: offscreen render →
  **rav1e AV1** (pure Rust, BSD-2 + AOM patent grant; batch absorbs encode time —
  rav1e wins constant-quality bitrate) → **WebM** via `rust-av/matroska` (recheck
  `webm-muxer` as it matures); YouTube accepts/prepares AV1+WebM uploads; ② floor =
  instant frame-sequence + sidecar JSON; ③ H.264 escape hatch = **auto-detected system
  ffmpeg, never bundled** (their binary, their codecs — zero GPL/media-parser shipped);
  ④ audio = **Opus** (WebM-native) — whole shipped chain royalty-free end-to-end.
  Details in docs/IDEAS.md clip entry.

### Content pipeline spec grilled + written (2026-12-17) — spec 006
- **`docs/specs/006-content-pipeline.md`**: USER DECISIONS overrode two of my
  recommendations: (1) **in-game editor FIRST** (external/spreadsheet workflow
  deferred, but exportable-by-construction enforced — pure-data objects, opaque IDs,
  zero editor-only state, permanent round-trip property test); (2) **NO BASE CONTENT
  AT ALL** — Content Library is the whole content universe, unlimited objects,
  nothing overwrites anything, packs are mere import/export formats (ADR-0017).
- Tiny **immutable core**: name denylist, schema keys, built-in calibration presets
  (copyable, originals = CI yardstick). **Pin-by-value + adopt** (ADR-0009 promoted
  to league scale → network joins need no content negotiation; missing art → mannequins).
- First boot = league wizard + deletable deterministic **example league** (CI smoke
  test). Mid-season edits route as **league-ops commands** (tape-logged; editor doubles
  as pre-franchise manual trades tool). Editor v1 = full four groups incl. advanced
  curves tier + **calibration probe** (warn-only harness-lite).
- Packs: manifest-required (license/provenance), schema-validated, data-only FOREVER
  (no executable logic — determinism/safety line), keep-both collisions, pack hash joins
  Tuning Hash. V1 ships pack import + plain export; spreadsheet WORKFLOW deferred.
- ADRs **0017** (library-first; base/overlay rejected — 'base/overlay is where save
  corruption breeds'), **0018** (editor-first w/ exportable-by-construction; external-
  first rejected despite being cheaper). Amendments recorded: 001/T-012 demo teams →
  fixtures/example seed; 002 custom-league → owned here; art packs → 005 Asset Contract.
- Worklist T-109…T-128. IDEAS.md: editor+modding entries closed out; clip-export stance
  recorded earlier this session (frames-first + H.264-via-Cisco-binary; audio lane
  Opus→ALAC, AAC forbidden — see IDEAS.md).

### Idea parking lot created (2026-12-17)
- **`docs/IDEAS.md`**: triage file for feature ideas pre-grill. Class A = promotions with
  a home spec (rulebook ends, rainouts→weather-unban, deep injuries, awards, service time
  [fields reserved], economy, morale [schema reserved], expansion, AI personalities, eras,
  park factors, real-data importer [ADR-0007 direction], text chat, persistent host, clip
  export [upstream-blocked], Face Freeze lift — with a NOW-note: ask artists to keep face
  bones in the Asset Contract skeleton). Class B = new-spec candidates (editor, modding,
  deep analytics, **accessibility pass — flagged to promote at the 005b HUD gate**, gamepad,
  achievements, Discord/YouTube adapters, the four 004 cuttings). Class C = deliberately
  never-unless-trunk-re-decides (emergent staging, replication netcode, weather-before-rule,
  MLB marks). Routing rules + the protocol-surface litmus at bottom; IDs: specs 006+, ADRs
  0017+, T-counter continues globally. New user ideas get triaged into A/B/C, then grilled
  only if they pass the litmus.

### Broadcast presentation spec grilled + written (2026-12-17)
- **`docs/specs/005-broadcast-presentation.md`**: USER DECISION = **realism pursuit**
  (stylized alternative explicitly rejected). Governing idea (ADR-0015): staging is
  **interpretation of the tape** — event-driven Broadcast Director (deterministic in
  events+seed+presentation settings), no emergent physics staging (it contradicts tape),
  no canned sequences (combinatorics); Bevy 0.20 animation patterns pinned from
  bevy-animation skill (AnimationGraph/Transitions/Masks + AnimationEvent cues; verified).
- Two tracks: systems now vs art via commissions. Artist convocations → **Asset
  Contract** FIRST (skeleton, Clip List mapped to director state machine, material/LOD
  budgets, **redistribution rights non-negotiable**, provenance, drop-in acceptance);
  all 005a–d work builds on a rigged **Mannequin** built to that contract (ADR-0016).
  Motion = licensed mocap + artist cleanup (custom shoots deferred).
- Realism budget v1 strictly: motion ▸ stadium ▸ uniforms. **Face Freeze** — faces/facial
  animation excluded, named later phase. No weather visuals (rules don't model rainouts —
  presenting rain would lie about the rules). Single **Neutral Park** + day/night looks.
- Scope shipped: director+staging, HUD skin + Statcast-style viz (BROADCAST-audience
  events only), instant replays (tape playback; leverage-gated auto + hotkey; live/replay
  agreement = tested property), camera set, mix groups + SFX + dynamic crowd, art
  integration, TTS announcer **LAST** (offline engine, no cloud dep). 005 phases a–f.
- Facts verified 2026-12-17: `bevy_capture` 0.6.0 still pins bevy ^0.19 and is
  headless-only → clip/video export deferred by name (upstream blocked; ffmpeg-CLI
  workaround adds runtime dep). Update the installed bevy-capture skill if 0.20 lands.
- Deferred by name: clip export, Face Freeze items, park rosters, weather visuals,
  custom mocap shoots, console/Steam Deck, HRTF audio, web-client anything (stays flat
  HTML). Verification: choreography golden renders + 100-play watchlist + ASSETS.md
  provenance CI audit gate. Worklist T-089…T-108. W-ART (artist convocations) starts
  NOW in parallel with spec-001 P0.

### Twitch Plays Baseball spec grilled + written (2026-12-17)
- **`docs/specs/004-twitch-plays-baseball.md`**: Chat Game = Live Mode exhibition with
  Seat Table role `chat`; native Twitch polls via **broadcaster's own user grant**
  (channel:manage:polls; broadcaster_id must match token — per-channel bridge, no
  verification queue); PollOrchestrator behind a CommunityAdapter interface (Twitch =
  only impl); **Decision Templates** respect the 2–5 choice ceiling (+ "AI's choice"
  and "stick" always); **Leverage Gate** (new seeded sim metric; profiles Rare/Normal/
  Frequent ≈ 3–5/8–12/15–20 polls/game) + Ask Chat manual override; majority→Command,
  **tie→seeded AI picks among tied**, silence/expiry→Fallback Decision, poll-create
  failure→retry once→Fallback (window NEVER extends; tape equality always holds).
- **Chat sovereignty** (ADR-0014): legal-but-terrible executes as voted; no veto/advisory;
  streamer lever = kill switch only. HARD RULE: aggregate-only vote records, never
  attribute calls to individual voters (anti-harassment).
- Packaging shipped: Channel Club identity (channel-derived, seeded, persistent per
  channel), Chat Record + Notoriety Board (tape/boxscore queries), in-app Overlay Card
  on BROADCAST-audience events (web spectate page gains it free). Token: OS keyring,
  documented 0600 file fallback for BSD/headless. Facts verified vs Twitch docs
  2026-12-17 (polls: 2–5 choices, 1 concurrent, per-poll duration, points multiplier
  optional; EventSub poll events; polls need Monetized Streamer Agreement, no longer
  Affiliate-gated; EventSub-for-chat is the going-forward path).
- **Deferred by name:** chat season seat (Sunday fixture games), manager-of-the-night,
  flavor polls, pre-game instruction vote, non-Twitch adapters, predictions API,
  text-vote counting, clip export. Worklist T-074…T-088.

### Networked matches spec grilled + written (2026-12-17)
- **`docs/specs/003-networked-matches.md`**: host-and-play (host = authoritative sim
  server); WebSocket + serde JSON domain-event streaming (no replication/rollback
  netcode); **audience-filtered events** as protocol invariant (BROADCAST / HOME_DUGOUT /
  AWAY_DUGOUT / HOST; pitch data visible at delivery, dugout state never leaks) with
  fairness differential tests; host **Invite Tokens** (spectator / Seat Token bound per
  game, revocable, no accounts); **Live Mode** = per-seat shot clock (default 60s,
  15–600s) + **Fallback Decision** on tape + drop→assistant + anytime rejoin — local
  hot-seat keeps 001's indefinite pause (ADR-0012 override is networked-only).
- Clients: native app joins by link (spectate/seat); web add-on = pure HTML/CSS/JS
  **Spectate Page** + hard-minimal **Manager Console** (phone-manage; spec-004 on-ramp).
- **Deferred by name:** Twitch chat-managed games → **spec 004**; persistent league
  host; relay/lobby service; in-game text chat; spectator speed override.
- Tunnel facts (verified 2026-12-17 vs vendor docs): Cloudflare Tunnel = full WebSocket
  support, outbound-only, free; Access free ≤50 users; Tailscale tsnet = Go-only (no
  Rust embed). Decision: document exposure, never integrate (ADR-0013). Worklist T-061…T-073.
- ADRs **0011** (server-authoritative event streaming; strict audience filtering because
  modified clients are assumed), **0012** (Live Mode shot clocks override indefinite
  pause; fallback decisions are real tape events), **0013** (documented tunnels only).

### Seasons/franchise spec grilled + written (2026-12-17)
- **`docs/specs/002-seasons-franchise.md`**: phase ladder S-A League Shell
  (observer season; config-driven league + MLB-mirror/quick presets, day-step +
  sim-to-offday, simple IL stints, recovery fatigue, SQL-derived season stats/
  leaderboards/logs, AI scouting reports, postseason per config) → S-B Seats
  (per-club **Seat Table** AI/local-human/reserved-remote, in-season Manager Seat,
  opt-in Assistant, god-mode = hand-off/pick-up toggle, All-Star flag) → S-C
  Franchise core (contracts + Soft Budgets, Waivers v1 → FA Pool, AI front office,
  Draft of generated Draft Class, abstracted Farm Level dev, dynasty rollover, HoF;
  roster legality = caps+contracts only, service-time fields reserved, morale
  schema-ready) → S-D Trades (value logic then negotiation UX) → S-E Simmed
  Minors (per-level `simulated` config toggle, default OFF, same engine, CPU-gated).
- Role roadmap user-stated: observer → one club (+god mode) → network-controlled
  teams (transport still deferred w/ 001 netcode; Seat Table is the hook).
- **ADRs 0009** (league state canonical in rusqlite; determinism via derived game
  seeds + League Tape + per-game tapes; autosave checkpoints; schema bugs = sim bugs)
  and **0010** (simmed minors optional config mode on the same engine; abstracted dev
  is the base; never fork a second minors path). Worklist continues at T-030…T-060.
- GLOSSARY.md gained a Seasons & franchise section (League Shell/Config, Seat Table,
  Assistant, Scouting Report, IL Stint, Recovery Fatigue, Contract, Soft Budget,
  Waivers, FA Pool, Draft Class, Farm Level, Simmed Minors, Dynasty, League Tape).
- Deferred by decision (not oversight): full injuries, deep endurance/slumps, awards
  screen, service time/arbitration/options, revenue engine, morale systems, remote-seat
  transport, expansion/relocation, custom-league creator, historical-era leagues.

### Baseball sim MVP spec — grilling session complete (2026-12-17)
- Full design tree grilled to closure and written down: **`docs/specs/001-baseball-sim.md`** (MVP
  spec + stable-ID worklist T-001…, deferred list, risks), **`GLOSSARY.md`** (canonical vocabulary:
  Sim Core, Tape, Tuning Hash, Command vs Instruction vs Sign, Manager Seat/Layer, Player-Agent
  Layer, Zone Grid, Rules Profile, Calibration Preset, Batch Harness, Physics Phase…), **ADRs
  `docs/adr/0001–0008`** (headless core; f64+libm strict determinism; hybrid sim model; two-layer
  decisions w/ shared command vocabulary; tape replays = seed+commands+hash; rules/curves/targets
  as data; fictional content + free public release; rusqlite scope).
- Headline answers to repeat-questions: game-first MVP, one neutral park, 2 demo teams +
  procedural 10–30 club pool; desktop native only (Win/Mac/Linux, BSD bonus); network-READY
  design (serializable events/commands) but local build — Twitch/viewer-managing + any web
  manager (may be non-Rust) are deferred, spec'd as never-precluded; MVP 3D = geometric
  (capsules/trail/broadcast+orbit cams), broadcast presentation is the later arc; MVP rules =
  core ruleset, Modern-MLB Rules Profile (DH, 26-man) default, full rulebook deferred phases.
- Determinism rules of thumb for any code written here: plain f64 operators + `libm` only (no
  `std` float methods like `sin`/`powf`), vendored PRNG, no HashMap order in sim paths,
  half-inning checkpoint hashes, Tuning Hash gates replays.
- License decided (2026-12-17, T-001): **MIT for code**; assets get separate
  CC-style license at release time if/when they land.
- rusqlite-conventions skill (queued gap) now has a trigger: spec P8/T-025 starts SQLite work.

### pi-web-access security audit (2026-12-17) — CLEAN, pinned to 0.49.0
Audited https://github.com/nicobailon/pi-web-access (Pi extension, web
search/fetch); verdict clean, exact pin `pi-web-access@0.49.0`, never float.
**Full audit text lives in `private/pi-web-access-audit.md` (gitignored)** —
it contains local credential/egress posture detail that stays out of the
public repo (era shift, 2026-12-19; standing rule: security posture →
`private/`, pointer here). The re-verification-before-bump method lives with
the audit file.
### Skills installed (2026-12-17) — 46 skills, project scope, manual pinned copies
- Installed into `.agents/skills/` (project scope) by review-first manual copy: chrisgliddon/bevy-skills @475ed42, leonardomso/rust-skills @0e94a9e, mattpocock subset (grilling/code-review/codebase-design/domain-modeling) @61703f8, trailofbits rust-review @c8b8821, pi-lang-rust 0.14.0 (npm tarball sha512, lang-rust-persistence excluded — rusqlite not sqlx).
- **Provenance manifest + integrity file: `.agents/skills/INSTALLED.md` + `INSTALLED.sha256`** — read for pinned hashes, review findings, update procedure. Run `sha256sum -c` there to verify drift.
- ToB rust-review on Pi = CHECKLIST MODE only (no Claude-Code subagent orchestration) — walk prompts/ sequentially; noted in manifest.
- Full candidate catalog & deferred list: now `private/extensions-and-skills.md`
  (was `research/extensions-and-skills.md`; moved private 2026-12-19 era shift).

### Extension/skill research for this dir (2026-12-17) — catalog complete
- Goal: pick skills/extensions for spec planning/design discussion + review of human-written Rust (Bevy) + SQLite. User wants to approve anything before install.
- Key verified facts: Bevy stable = 0.20.1 (MSRV 1.97.1). `npx skills` CLI supports Pi (`-a pi` → `.agents/skills/` / `~/.agents/skills/`). skills.sh JSON search API: `https://www.skills.sh/api/search?q=…`. pi.dev gallery `?q=` does not filter; use npm `keywords:pi-package` search instead.
- Top candidates: chrisgliddon/bevy-skills (Bevy 0.20, compile-checked), npm `@srobroek/pi-lang-rust` (skills-only, 0 deps, incl. sqlx), mattpocock/skills subset (grilling/to-spec/to-tickets/code-review/domain-modeling/codebase-design), trailofbits rust-review.
- Decision (2026-12-17): persistence = **rusqlite** (not sqlx).

### Standing instruction (2026-12-17)
- **Skill-gap watch**: while working (spec discussions, Rust/Bevy/SQLite reviews), actively notice task
  areas no installed skill covers. Procedure: (1) name the gap concretely; (2) search —
  `https://www.skills.sh/api/search?q=…`, npm `keywords:pi-package`, GitHub; apply the same review bar
  as INSTALLED.md (scripts scanned, frontmatter sane, provenance, no injection phrasing); (3) if nothing
  credible (low-install dotfile-grade does not count), propose **writing our own** local skill; (4) get
  user approval before installing; (5) log in `.agents/skills/INSTALLED.md` under “Local skills”
  (origin=ours) or upstream pin section.
- Known gap already queued: **rusqlite conventions** skill (none exists upstream; draft when SQLite work starts — see research doc “rusqlite, not sqlx”).

### Skill adaptation: grilling & interrogation flows use the question tool (2026-12-17)
- When running `grilling` (or any interview-style skill), deliver question rounds through the
  `ask_user_question` tool instead of a plain-chat dump. **The installed grilling/SKILL.md is
  locally PATCHED to enforce this at the round template (see INSTALLED.md "Local adaptations");
  this section is the general policy for all interview-style skills.** Mapping rules:
  - Batch up to 4 questions per tool call (harness max).
  - Frontier > 4 questions: stack multiple `ask_user_question` calls back-to-back until every
    frontier question has been asked. (User preference 2026-12-17: completeness beats batching —
    this deliberately overrides the harness's "don't stack calls" default guidance.)
  - Stacked calls = ONE round of exactly ceil(n/4) calls. After the last call's results return:
    STOP asking — summarize settled decisions in text, recompute the frontier, then start the
    next round fresh. Never emit a question call with an empty/omitted question list (2026-12-17
    incident: grilling session glitched a third, empty call after answering 4+4 and hung).
  - Queue contract: a round announced as Q1…Qn must have EVERY Q asked before anything else is
    done. A tool result ends one CALL, not the round — the next action after each result is the
    next call with exactly the remaining questions (no prose/other tools in between). A "continue
    with the user's answers" result cue never excuses dropping queued questions (2026-12-17
    incident: 6-question round stopped at 4 and drifted). If the host blocks a call, put the
    remaining questions in chat beneath it — same turn, not a later round.
  - Recommended answer = FIRST option labelled "…(Recommended)" — mirrors the skill's own
    recommended-answer convention; put the reasoning in each option's description.
  - multiSelect for non-exclusive answers; let option `preview` carry code/config/layout comparisons when useful.
  - Genuinely open-ended questions (no clean 2–4 options) stay in chat; don't force fake options.
  - Keep upstream's design-tree/round discipline otherwise: settle prerequisites before dependents, one round at a time.

