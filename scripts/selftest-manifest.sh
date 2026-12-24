#!/usr/bin/env bash
# F1 self-test for scripts/check-manifest.sh (M1 exit review F1, maintainer
# ruling 2026-12-22: the gate's own regression protection must be mechanical,
# not prose — gates-untested-are-no-gates).
#
# Mechanically re-runs the negative battery preserved in HISTORY
# 2026-12-22 (tamper, delete, sneak-in, unknown kind, no header, too-new
# schema, bad hex, duplicate, manifest-absent), plus one added negative
# (malformed record) and a positive control. The gate is invoked VERBATIM
# as a subprocess against a disposable scratch mini-repo per case.
#
# Schema v2 (T-010, gamewall kind) extends the battery, it does not
# soften it: the too-new-schema sentinel moved 2->3 (schema 2 is now
# legitimate law), and four gamewall cases guard the new kind — CLOSED
# refusal under schema 1, a v2 positive control, v2 tamper, v2 sneak-in.
#
# Verdict discipline (mirrors the gate family's fail-closed doctrine):
# a case passes only when the verifier refuses AND prints the expected
# verdict substring — a bare non-zero exit is not a pass, because a broken
# verifier also exits non-zero. The positive control (untouched corpus must
# pass) is the control case that catches a self-test which only knows how
# to be red.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v sha256sum >/dev/null 2>&1 || { echo "FAIL: sha256sum missing — no degraded verification"; exit 1; }
verifier="scripts/check-manifest.sh"
test -f "$verifier" || { echo "FAIL: $verifier missing — nothing to self-test"; exit 1; }

mkdir -p target
root=$(mktemp -d "target/manifest-selftest.XXXXXX")
trap 'rm -rf "$root"' EXIT

# fresh_repo <name> [schema]: a scratch mini-repo the gate accepts — one
# replay golden under the requested schema. Every case mutates its own
# copy, so cases stay isolated.
fresh_repo() {
  local r="$root/$1"
  local schema="${2:-1}"
  mkdir -p "$r/scripts" "$r/target" "$r/crates/x/tests/golden"
  cp "$verifier" "$r/scripts/check-manifest.sh"
  printf 'golden-bytes\n' > "$r/crates/x/tests/golden/ok.replay"
  {
    printf '#schema=%s\n' "$schema"
    printf 'replay ok %s\n' "$(sha256sum "$r/crates/x/tests/golden/ok.replay" | cut -d' ' -f1)"
  } > "$r/crates/x/tests/golden/MANIFEST.sha256"
  printf '%s' "$r"
}

# add_gamewall <repo>: a manifested gamewall the verifier will accept
# (repo must already declare schema 2).
add_gamewall() {
  local r="$1"
  printf 'wall-text\n' > "$r/crates/x/tests/golden/wall.gamewall"
  printf 'gamewall wall %s\n' "$(sha256sum "$r/crates/x/tests/golden/wall.gamewall" | cut -d' ' -f1)" \
    >> "$r/crates/x/tests/golden/MANIFEST.sha256"
}

# expect_fail <case> <expected-verdict-substring> <repo>
expect_fail() {
  local case="$1" want="$2" repo="$3" out
  if out=$(bash "$repo/scripts/check-manifest.sh" 2>&1); then
    echo "FAIL [$case]: verifier passed an input it must refuse"
    printf '  output: %s\n' "$out"
    exit 1
  fi
  if ! grep -qF -- "$want" <<<"$out"; then
    echo "FAIL [$case]: refused, but not with the expected verdict (want: $want)"
    printf '  output: %s\n' "$out"
    exit 1
  fi
  echo "  ok: $case"
}

echo "manifest self-test:"

# Positive control first: if the gate cannot pass a valid corpus, every
# negative verdict below would be meaningless.
repo=$(fresh_repo control)
if out=$(bash "$repo/scripts/check-manifest.sh" 2>&1) && grep -qF 'manifest: ok' <<<"$out"; then
  echo "  ok: control (untouched corpus passes)"
else
  echo "FAIL [control]: verifier will not pass a valid corpus — scratch setup"
  echo "      broken, or the verifier regressed; the battery cannot proceed."
  printf '  output: %s\n' "$out"
  exit 1
fi

# 1 tamper: golden bytes changed after blessing.
repo=$(fresh_repo tamper)
printf 'tampered\n' >> "$repo/crates/x/tests/golden/ok.replay"
expect_fail "tamper" "manifest drift" "$repo"

# 2 delete: a listed golden vanishes.
repo=$(fresh_repo delete)
rm "$repo/crates/x/tests/golden/ok.replay"
expect_fail "delete" "is listed but the file is missing" "$repo"

# 3 sneak-in: an unlisted golden appears on disk (wall gap).
repo=$(fresh_repo sneak)
printf 'sneak\n' > "$repo/crates/x/tests/golden/extra.replay"
expect_fail "sneak-in" "NOT in the manifest (wall gap)" "$repo"

# 4 unknown kind: a v1 verifier must never pass a kind it cannot hash-check.
repo=$(fresh_repo kind)
printf 'checkpoint cp0 %064d\n' 0 >> "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "unknown-kind" "unknown kind" "$repo"

# 5 no header: schema-less manifest is ambiguous law.
repo=$(fresh_repo noheader)
grep -v '^#schema=' "$repo/crates/x/tests/golden/MANIFEST.sha256" \
  > "$repo/crates/x/tests/golden/m.tmp" &&
  mv "$repo/crates/x/tests/golden/m.tmp" "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "no-header" "has no '#schema=N' header" "$repo"

# 6 too-new schema: newer schema must fail CLOSED, never silently
# trusted. (The sentinel was schema=2 until T-010 made that schema real;
# it now guards at 3, exactly one ahead of the verifier's own law.)
repo=$(fresh_repo schema3)
sed -i 's/^#schema=1/#schema=3/' "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "too-new-schema" "declares schema=3" "$repo"

# 7 bad hex: digest that is not 64 lowercase hex.
repo=$(fresh_repo badhex)
printf '#schema=1\nreplay ok ABC\n' > "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "bad-hex" "not 64 lowercase hex" "$repo"

# 8 duplicate: the same golden listed twice — two digests claiming one file.
repo=$(fresh_repo dup)
dup_line=$(grep '^replay ' "$repo/crates/x/tests/golden/MANIFEST.sha256")
printf '%s\n' "$dup_line" >> "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "duplicate" "same golden twice" "$repo"

# 9 manifest absent: a golden corpus without its manifest is not a byte wall.
repo=$(fresh_repo nomanifest)
rm "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "manifest-absent" "no golden manifest found" "$repo"

# 10 malformed record (added beyond the prose battery): missing digest field.
repo=$(fresh_repo malformed)
printf '#schema=1\nreplay onlyname\n' > "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "malformed-record" "malformed record" "$repo"

# 11 gamewall under schema 1: a kind that schema cannot record refuses
# CLOSED with the unknown-kind verdict (v2 is opt-in per corpus).
repo=$(fresh_repo gwv1)
printf 'gamewall wall %064d\n' 0 >> "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "gamewall-under-v1" "unknown kind" "$repo"

# 12 v2 positive control: replay + gamewall under schema 2 must PASS —
# negatives alone cannot tell a v2-literate verifier from a broken one.
repo=$(fresh_repo v2control 2)
add_gamewall "$repo"
if out=$(bash "$repo/scripts/check-manifest.sh" 2>&1) && grep -qF 'manifest: ok' <<<"$out"; then
  echo "  ok: v2-control (replay+gamewall corpus passes)"
else
  echo "FAIL [v2-control]: verifier will not pass a valid schema-2 corpus"
  printf '  output: %s\n' "$out"
  exit 1
fi

# 13 v2 tamper: the new kind is drift-checked like the old one.
repo=$(fresh_repo v2tamper 2)
add_gamewall "$repo"
printf 'tampered\n' >> "$repo/crates/x/tests/golden/wall.gamewall"
expect_fail "v2-gamewall-tamper" "manifest drift" "$repo"

# 14 v2 sneak-in: an unlisted gamewall is a wall gap, same law as replay.
repo=$(fresh_repo v2sneak 2)
add_gamewall "$repo"
printf 'sneak\n' > "$repo/crates/x/tests/golden/extra.gamewall"
expect_fail "v2-gamewall-sneak" "NOT in the manifest (wall gap)" "$repo"

echo "manifest self-test: ok (14 negatives + 2 positive controls)"
