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
g1=$(mktemp "target/double-run-games-a.XXXXXX")
g2=$(mktemp "target/double-run-games-b.XXXXXX")
trap 'rm -f "$f1" "$f2" "$g1" "$g2"' EXIT

cargo build -p harness --locked
cargo run -p harness --locked --quiet -- dump-replay >"$f1"
cargo run -p harness --locked --quiet -- dump-replay >"$f2"
cargo run -p harness --locked --quiet -- dump-games >"$g1"
cargo run -p harness --locked --quiet -- dump-games >"$g2"

compare_channel() {
  local label="$1" fa="$2" fb="$3" floor="$4"
  local ha hb size
  ha=$(sha256sum "$fa" | cut -d' ' -f1)
  hb=$(sha256sum "$fb" | cut -d' ' -f1)
  size=$(wc -c <"$fa" | tr -d ' ')
  if [ "$ha" != "$hb" ]; then
    echo "FAIL: in-cell double-run divergence on channel '$label' (TESTING-CI §3 exit criterion):"
    echo "  run 1: $ha"
    echo "  run 2: $hb"
    echo "  Same cell, same seed, same binary produced DIFFERENT bytes —"
    echo "  nondeterminism entered the sim tree or the emitter. Bisect via"
    echo "  env (LC_ALL, TZ), then sim::rng / replay layout / headless::play_game."
    exit 1
  fi
  if [ "$size" -lt "$floor" ]; then
    echo "FAIL: emitter channel '$label' produced only $size bytes — corpus shrank below"
    echo "      its exercise floor ($floor); a stubbed emitter is not a gate."
    exit 1
  fi
  echo "double-run $label: ok ($size bytes, 2 process runs, identical: $ha)"
}

compare_channel replay "$f1" "$f2" 1000
# Game channel (T-010): three full headless games through
# sim::headless::play_game — extras-until-winner included; two process
# runs must agree byte for byte, floors keep a stubbed emitter red.
compare_channel games "$g1" "$g2" 200
