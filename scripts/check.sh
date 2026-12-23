#!/usr/bin/env bash
# Local mirror of the CI checks. Run this before pushing; CI is the anchor, but
# a red check you could have caught locally is a wasted cycle. Every check
# prints its own verdict — a checker that stays silent is undebuggable.
#
# STANDING RULE (maintainer ruling 2026-12-20): NEVER degrade around a missing
# tool or a blocked capability. A gate that silently skips, or substitutes a
# weaker check "because the sandbox can't", is a gate that lies. Prerequisites
# are required here; if one is unavailable, FIX THE ENVIRONMENT (maintainer
# decision) — do not proceed on degraded testing.
set -euo pipefail
cd "$(dirname "$0")/.."
mkdir -p target
PROBE_DIR="$(mktemp -d target/check.XXXXXX)"
trap 'rm -rf "$PROBE_DIR"' EXIT

echo "== prerequisites (all required; no skips) =="
command -v cargo >/dev/null 2>&1 || { echo "FAIL: cargo missing — rustup pinned toolchain (rust-toolchain.toml)"; exit 1; }
command -v cargo-vet >/dev/null 2>&1 || { echo "FAIL: cargo-vet missing — install pinned version (see rust.yml CARGO_VET_VERSION)"; exit 1; }
command -v cargo-deny >/dev/null 2>&1 || { echo "FAIL: cargo-deny missing — install pinned version (see rust.yml)"; exit 1; }
cargo nextest --version >/dev/null 2>&1 || { echo "FAIL: cargo-nextest missing — cargo install cargo-nextest --locked (test policy: nextest, zero retries)"; exit 1; }
# Capability probe = RUST LINKING (what cargo test/run actually need): rustc
# compiles and cc runs as linker driver. Note: compiling a .c file here would
# instead probe C headers (/usr/include) — a DIFFERENT capability, deferred
# JIT by maintainer ruling 2026-12-20 (needed at libsqlite3-sys, P8).
if ! printf 'fn main(){}' > "$PROBE_DIR/probe.rs" || ! rustc "$PROBE_DIR/probe.rs" -o "$PROBE_DIR/probe" 2>/dev/null || ! "$PROBE_DIR/probe"; then
  echo "FAIL: Rust link/run unusable (linker driver or exec policy?)."
  echo "      Do NOT substitute 'cargo check' — fix the sandbox or run this on a"
  echo "      link-capable host. Degraded testing is useless testing."
  exit 1
fi
echo "prerequisites: ok"

echo "== fmt =="
cargo fmt --all --check
echo "fmt: ok"

echo "== clippy (deny warnings) =="
cargo clippy --workspace --all-targets --all-features -- -D warnings
echo "clippy: ok"

echo "== test (nextest; zero retries is the default — keep it) =="
# --no-tests pass flag retired 2026-12-20 by T-004 (first real tests).
# The strict default now stands forever: zero tests ran = red.
cargo nextest run --workspace --locked
echo "test: ok"

echo "== vet (supply-chain anchor: supply-chain/, ADR-0020 untrusted-by-default) =="
test -f supply-chain/config.toml || { echo "FAIL: supply-chain/ missing — impossible in-repo"; exit 1; }
cargo vet check --locked
echo "vet: ok"

echo "== deny (advisories/licenses/bans) =="
cargo deny check
echo "deny: ok"

echo "== determinism quarantine (ADR-0020: sim-tree dep allowlist) =="
# Allowlist {sim, content, libm, std}: std never appears in cargo tree;
# anything else under sim/content is a determinism leak or a quarantine
# breach — either way it stops here, not in a divergent tape.
for pkg in sim content; do
  stray=$(cargo tree -p "$pkg" --locked -e normal --prefix none 2>/dev/null \
          | awk '{print $1}' | sort -u | grep -vE '^(sim|content|libm)$' || true)
  if [ -n "$stray" ]; then
    echo "FAIL: $pkg depends on crate(s) outside the allowlist {sim, content, libm, std}:"
    echo "$stray" | sed 's/^/  /'
    echo "      A dependency without a DEPENDENCIES.md ledger row is a review violation."
    exit 1
  fi
done
echo "quarantine: ok"

echo "== float gate grep net (TESTING-CI §5: catches allow-abuse) =="
# Primary enforcement is clippy disallowed-{methods,types} via clippy.toml.
# This net catches going AROUND it: allow/expect of the gate lints, or
# reaching for libm directly instead of through the sim::math sole door.
if grep -rnE '#!?\[(allow|expect)\(([^]]*clippy::(disallowed_(methods|types)|float_arith))' \
     crates/sim crates/content crates/harness; then
  echo "FAIL: float-gate lint suppression found — every allow needs a dated"
  echo "      maintainer-ruled justification; grep net is zero-tolerance."
  exit 1
fi
if grep -rn 'libm::' crates/sim crates/content crates/harness | grep -v 'crates/sim/src/math.rs'; then
  echo "FAIL: libm outside the sole door (crates/sim/src/math.rs) — ADR-0002."
  exit 1
fi
echo "float-gate grep net: ok"

echo "== golden manifest (TESTING-CI §3: committed sha256 is law; humans bless) =="
# The byte wall above the byte wall: goldens may only change through the
# two-step bless flow, and the manifest may never bless itself silently.
scripts/check-manifest.sh

echo "== manifest self-test (M1 exit F1: the gate re-runs its own negative battery) =="
# gates-untested-are-no-gates: every fail-closed refusal of the verifier is
# re-verified mechanically each run (10 negatives + positive control).
scripts/selftest-manifest.sh

echo "== provenance record gate (ADR-0029: green = recorded, not safe) =="
# Every [[trusted]] acceptance names its rationale row here; no Tier-1
# (sim-tree) crate rides publisher trust. Fail-closed on missing record.
scripts/check-provenance.sh

echo "== provenance self-test (F1 doctrine: the gate re-runs its battery) =="
scripts/selftest-provenance.sh

echo "== crate-age floor (ADR-0029 decision 6: seven quiet days in the wild) =="
# No third-party pin younger than 7 days: day-0 releases carry no
# ecosystem mileage and no advisories. Fail-closed; no exemptions.
scripts/check-crate-age.sh

echo "== crate-age self-test (F1 doctrine: the gate re-runs its battery) =="
scripts/selftest-crate-age.sh

echo "== in-cell double-run (TESTING-CI §3: permanent M1 exit criterion) =="
# Same cell, same seed, TWO process runs of the emitter, byte-compared.
scripts/double-run.sh

echo "check.sh: all gates green"
