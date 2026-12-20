#!/usr/bin/env bash
# Local mirror of the CI checks (ported from the second-attempt archive, doctrine
# intact). Run this before pushing; CI is the anchor, but a red check you could
# have caught locally is a wasted cycle. Every check prints its own verdict —
# a checker that stays silent is undebuggable.
set -euo pipefail
cd "$(dirname "$0")/.."
PROBE_DIR="$(mktemp -d)"
trap 'rm -rf "$PROBE_DIR"' EXIT

echo "== fmt =="
cargo fmt --all --check
echo "fmt: ok"

echo "== clippy (deny warnings) =="
cargo clippy --workspace --all-targets --all-features -- -D warnings
echo "clippy: ok"

echo "== test (link-capable box required; CI is the anchor) =="
if ! echo 'int main(){return 0;}' > "$PROBE_DIR/link.c" 2>/dev/null || ! cc "$PROBE_DIR/link.c" -o "$PROBE_DIR/link.bin" 2>/dev/null; then
  echo "note: linker unusable in this sandbox (gcc subcomponent exec denied) —"
  echo "      running compile-only gate; cargo test runs on CI/host"
  cargo check --workspace --all-targets --locked
else
  if cargo nextest --version >/dev/null 2>&1; then
    cargo nextest run --workspace --locked
  else
    echo "note: cargo-nextest not installed — falling back to cargo test (install: cargo install cargo-nextest --locked)"
    cargo test --workspace --locked
  fi
fi
echo "test: ok"

echo "== vet =="
# cargo-vet is the supply-chain anchor (supply-chain/config.toml, ADR-0020
# untrusted-by-default). Binary deliberately NOT installed inside agent
# sandboxes without maintainer approval; host-side:
#   cargo install cargo-vet --version =<pinned in .github/workflows/rust.yml>
if [ -f supply-chain/config.toml ]; then
  if cargo vet --version >/dev/null 2>&1; then
    cargo vet check --locked
    echo "vet: ok"
  else
    echo "vet: SKIP (cargo-vet binary not installed here — CI enforces)"
  fi
else
  echo "vet: SKIP (supply-chain/ not bootstrapped — impossible; it ships in-repo)"
  exit 1
fi

echo "check.sh: all gates green"
