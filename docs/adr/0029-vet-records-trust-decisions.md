# cargo vet records trust decisions; the record is the gate

Date: 2026-12-22
Status: Accepted (supersedes ADR-0020 — restated here in full; Git keeps the old text)
Specs: ledger owner (`docs/DEPENDENCIES.md`); quarantine enforced by `scripts/check.sh`;
evidence-completeness gate `scripts/check-provenance.sh`

## Context

ADR-0020 made `cargo vet` an untrusted-by-default hard gate assuming imported
peer audits would carry standard crates. The serde tree (spec 001 T-164,
2026-12-22) falsified that assumption at our scale: Mozilla's and ISRG's
publisher-trust entries for the serde authors had almost entirely lapsed,
their audit lists are scattering delta-chains without bases, and the honest
self-audit backlog measured 161k lines. Continuing to gate "green" on
assurance would have pressured us into importing lapsed hopes — manufacturing
exactly the dishonest record a trust record exists to prevent. Maintainer
ruling 2026-12-22, after a recorded design debate: keep the hard gate, fix
what green *means*.

## Decision

1. **The gate stays; its meaning is now stated.** *vet green* means:
   every crate in the dependency graph has a **current, recorded provenance
   decision** — an audit (ours or an imported peer's) or a publisher-trust
   acceptance we recorded ourselves, inside its validity window. It has
   never meant "the code was proven safe," and no future reader should
   read it that way. `cargo vet` analyzes no code; it is a ledger with a
   graph, and we use it as one: an evidence and blast-radius tool, hard on
   *missing* provenance, silent about (never claiming) certainty.

2. **Evidence requirements are tiered, matching the ledger that always
   aspired to be tiered.**
   - **Tier 1 — the determinism quarantine** (`{sim, content}` tree ⊆
     allowlist `{sim, content, libm, std}`; unchanged from ADR-0020):
     audit-grade evidence only. Publisher-trust acceptance is **not
     sufficient** here — a subtly wrong parse in the sim tree diverges
     every tape forever, and this tree is tiny by design, so prove-it is
     an affordable bar. Mechanically guarded (see 5): a Tier-1 crate
     satisfied by a `[[trusted]]` stanza is red.
   - **Tier 2 — app trees** (`persist`, `app`, `harness`): maintainer-
     recorded **dated, expiring acceptance** per crate/publisher plus a
     ledger rationale row. This records a risk position — *"as of this
     date, given our threat surface and resources, this publisher's
     crates are far more likely than not to be fine"* — never an eternal
     safety claim. Expiry windows force periodic re-touch; exact pins
     mean nothing new can arrive without a human event, and bump-time
     diffs are the manageable audit unit. The trust graph doubles as the
     incident blast-radius map (one query answers "what did we accept on
     this identity's word, under what windows").
   - **Tier 3 — build-time-only tools**: unchanged ADR-0020 posture
     (exempt from runtime license rules; dev-dep review rule stands).

3. **Recording is human-only.** Agents propose acceptances (rationale +
   exact `cargo vet trust` command); the maintainer records them —
   `supply-chain/**` was and stays maintainer-gated, so no agent can
   grease the gate. Standing stop rule, reworded: *`cargo vet` red means
   an unprovenanced crate arrived or a window lapsed — stop and surface
   it; never record the fix yourself, never add exemptions.*

4. **Restated unchanged from ADR-0020** (their law continues; only its
   vet clause is replaced): committed `Cargo.lock`, `--locked` CI from the
   first commit, pinned toolchain; the determinism quarantine with
   exact pins and the bump ritual (calibration CI + golden replays +
   intentional Tuning-Hash bump); dependencies arrive at their spec's
   phase and never before; license posture (MIT/Apache/BSD/ISC/ZLib-class
   runtime, GPL/AGPL/LGPL refused via `deny.toml`, external-process ffmpeg
   stance); `cargo deny` advisories remain a hard, fact-based gate.

5. **Provenance-completeness gate** (`scripts/check-provenance.sh`,
   negative-batteried per F1 doctrine; in `check.sh`, CI steps proposed
   2026-12-22 pending maintainer merge): (A) every crate named by a
   `[[trusted]]` acceptance stanza must carry a DEPENDENCIES.md rationale
   row — the vet stanza is the machine shadow, the ledger carries the
   *why*; (B) no Tier-1 crate may appear in `[[trusted]]` stanzas
   (audit-only, negative form — today verifiable; a native
   cargo-vet-policy formulation is a named future upgrade if the tool
   supports it cleanly).

6. **Age floor: no third-party crate version enters `Cargo.lock` younger
   than 7 days** (maintainer ruling 2026-12-22). The control that makes
   the ecosystem's incident response work *for* us: a compromised or
   collusive release is most dangerous on day 0 and least likely to carry
   an advisory yet; seven quiet days in the wild is cheap insurance that
   the first attack wave has usually already died elsewhere. Publish
   dates come from the crates.io **index mirror** (rust-lang/crates.io-
   index via raw.githubusercontent: every version line carries
   `pubtime`, one fetch covers a whole crate, no 1 req/s etiquette) with
   the crates.io API as fallback for lines predating `pubtime` —
   immutable facts, so fetched values cache forever. Versions from
   non-crates.io sources have no verifiable age story and simply refuse
   (uniform with the floor's no-exemptions stance). Gate:
   `scripts/check-crate-age.sh`, twelve-case battery
   `scripts/selftest-crate-age.sh`. The floor value lives in the script
   as review material, not config; changing it is a dated decision.

## Considered Options

- **ADR-0020 flat regime continued** (import peer audits or self-audit):
  rejected 2026-12-22 — at the serde tree it demands either a 161k-line
  weekend audit (theater) or importing lapsed trust nobody stands behind
  (dishonest record). We did this from 2026-12-17 and dropped it because
  the gate began demanding statements we did not believe.
- **Vet demoted to advisory; prose convention for ledger rows**: rejected —
  prose gates rot under agent momentum, and dependency arrival is exactly
  the event agents must not be able to miss; the mechanical check survives,
  moved down to the decidable property (provenance present & tier-correct).
- **Abandon cargo vet entirely**: rejected — forfeits the blast-radius
  graph, the arrival ritual's teeth, and an honest machine-readable record.

## Consequences

- ADR-0020 deleted; everything still true in it is restated in 4. Pointers
  in AGENTS.md, TESTING-CI.md, DEPENDENCIES.md renumbered to 0029.
- First acceptance under this regime: the serde tree (serde/serde_core/
  serde_derive/serde_json + proc-macro2/quote/syn/unicode-ident/itoa/ryu/
  zmij; memchr — dtolnay & BurntSushi, none reach the Tier-1 tree).
  Rationale row drafted in DEPENDENCIES.md; **stanzas recorded by the
  maintainer** (`cargo vet trust --all dtolnay && cargo vet trust memchr`).
  Until recorded, `cargo vet` stays honestly red on the T-164 branch —
  that is the gate, working.
- The "what if trust turns out misplaced" worry is **bounded, not
  abolished**: pinned versions (no silent exposure), the 7-day age floor
  (no day-0 exposure), expiring windows (forced re-verification), deny
  (fast channel for *known* facts), and a record that answers blast-radius
  questions in one query. The residual is
  the residual everyone carries; ours is written down.
