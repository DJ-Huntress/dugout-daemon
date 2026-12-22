#!/usr/bin/env bash
# F1 self-test for scripts/check-manifest.sh (M1 exit review F1, maintainer
# ruling 2026-12-22: the gate's own regression protection must be mechanical,
# not prose — gates-untested-are-no-gates).
#
# Mechanically re-runs the ×9 negative battery preserved in HISTORY
# 2026-12-22 (tamper, delete, sneak-in, unknown kind, no header, schema=2,
# bad hex, duplicate, manifest-absent), plus one added negative (malformed
# record) and a positive control. The gate is invoked VERBATIM as a
# subprocess against a disposable scratch mini-repo per case.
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

# fresh_repo <name>: a scratch mini-repo the gate accepts — schema v1, one
# replay golden. Every case mutates its own copy, so cases stay isolated.
fresh_repo() {
  local r="$root/$1"
  mkdir -p "$r/scripts" "$r/target" "$r/crates/x/tests/golden"
  cp "$verifier" "$r/scripts/check-manifest.sh"
  printf 'golden-bytes\n' > "$r/crates/x/tests/golden/ok.replay"
  {
    printf '#schema=1\n'
    printf 'replay ok %s\n' "$(sha256sum "$r/crates/x/tests/golden/ok.replay" | cut -d' ' -f1)"
  } > "$r/crates/x/tests/golden/MANIFEST.sha256"
  printf '%s' "$r"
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

# 6 schema=2: newer schema must fail CLOSED, never silently trusted.
repo=$(fresh_repo schema2)
sed -i 's/^#schema=1/#schema=2/' "$repo/crates/x/tests/golden/MANIFEST.sha256"
expect_fail "schema-2" "declares schema=2" "$repo"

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

echo "manifest self-test: ok (10 negatives + positive control)"
