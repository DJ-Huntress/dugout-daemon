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
# --no-tests pass: ONLY sanctioned while the spine is empty (M0). M1/T-004
# lands the first real tests — REMOVE THIS FLAG THEN so "zero tests ran"
# fails loudly again forever.
cargo nextest run --workspace --locked --no-tests pass
echo "test: ok"

echo "== vet (supply-chain anchor: supply-chain/, ADR-0020 untrusted-by-default) =="
test -f supply-chain/config.toml || { echo "FAIL: supply-chain/ missing — impossible in-repo"; exit 1; }
cargo vet check --locked
echo "vet: ok"

echo "== deny (advisories/licenses/bans) =="
cargo deny check
echo "deny: ok"

echo "check.sh: all gates green"
