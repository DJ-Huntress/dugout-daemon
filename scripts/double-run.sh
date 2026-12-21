#!/usr/bin/env bash
# In-cell double-run (TESTING-CI §3): the PERMANENT M1 exit criterion —
# same cell, same seed, same binary, run TWICE as separate processes,
# byte-compare. Two process executions are the point: env, locale,
# hash-seed or allocator-order contamination that a single run cannot
# reveal has to produce the same bytes twice to pass. No degrade: missing
# prereq = FAIL, never a skipped green.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v sha256sum >/dev/null 2>&1 || { echo "FAIL: sha256sum missing — no degraded verification"; exit 1; }

f1=$(mktemp "target/double-run-a.XXXXXX")
f2=$(mktemp "target/double-run-b.XXXXXX")
trap 'rm -f "$f1" "$f2"' EXIT

cargo build -p harness --locked
cargo run -p harness --locked --quiet -- dump-replay >"$f1"
cargo run -p harness --locked --quiet -- dump-replay >"$f2"

h1=$(sha256sum "$f1" | cut -d' ' -f1)
h2=$(sha256sum "$f2" | cut -d' ' -f1)
size=$(wc -c <"$f1" | tr -d ' ')

if [ "$h1" != "$h2" ]; then
  echo "FAIL: in-cell double-run divergence (TESTING-CI §3 exit criterion):"
  echo "  run 1: $h1"
  echo "  run 2: $h2"
  echo "  Same cell, same seed, same binary produced DIFFERENT bytes —"
  echo "  nondeterminism entered the sim tree or the emitter. Bisect via"
  echo "  env (LC_ALL, TZ), then sim::rng / replay layout."
  exit 1
fi
if [ "$size" -lt 1000 ]; then
  echo "FAIL: emitter produced only $size bytes — corpus shrank below the"
  echo "      exercise floor (1000); a stubbed emitter is not a gate."
  exit 1
fi
echo "double-run: ok ($size bytes, 2 process runs, identical: $h1)"
