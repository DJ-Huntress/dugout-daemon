#!/usr/bin/env bash
# Negative battery for scripts/check-crate-age.sh (F1 doctrine). All
# fixtures are offline (CRATE_AGE_API_DIR seam; crates.io is never hit —
# the production path itself is smoke-tested separately by check.sh runs
# with a warm/cold cache). Dates are relative to "today" so the battery
# cannot rot.
set -euo pipefail

GATE_SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-crate-age.sh"
[[ -f "$GATE_SRC" ]] || { echo "selftest-crate-age: gate missing" >&2; exit 2; }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
pass=0 fail=0

days_ago() { date -u -d "-$1 days" +%Y-%m-%d; }

mk_fixture() { # $1 name -> prints root dir; caller writes Cargo.lock + api/
	local dir="$WORK/$1"
	mkdir -p "$dir/scripts" "$dir/api"
	cp "$GATE_SRC" "$dir/scripts/check-crate-age.sh"
	printf '%s\n' "$dir"
}

fixture_lock() { # $1 root; one local pkg + one registry pkg (oldcrate@1.0.0)
	cat > "$1/Cargo.lock" <<'LOCK'
version = 4

[[package]]
name = "demo"
version = "0.1.0"

[[package]]
name = "oldcrate"
version = "1.0.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0000000000000000000000000000000000000000000000000000000000000000"
LOCK
}

fixture_date() { printf '{"version":{"created_at":"%sT00:00:00Z"}}\n' "$2" > "$1/api/oldcrate-1.0.0.json"; }

run_gate() { # $1 root [$2 extra env as VAR=val…]
	local dir="$1"; shift
	( cd "$dir" && env CRATE_AGE_API_DIR="$dir/api" CRATE_AGE_CACHE="$dir/cache.json" "$@" bash "$dir/scripts/check-crate-age.sh" ) 2>&1
}

expect_pass() {
	if out="$(run_gate "$2" ${3:-})"; then echo "ok   $1"; pass=$((pass + 1));
	else echo "FAIL $1 — expected pass: $out"; fail=$((fail + 1)); fi
}
expect_fail() {
	local out rc=0
	out="$(run_gate "$2" ${4:-})" || rc=$?
	if [[ $rc -eq 0 ]]; then echo "FAIL $1 — gate ACCEPTED: $out"; fail=$((fail + 1))
	elif ! grep -q -- "$3" <<< "$out"; then echo "FAIL $1 — wrong verdict '$out'"; fail=$((fail + 1))
	else echo "ok   $1 (refused: $3)"; pass=$((pass + 1)); fi
}

# Positive: comfortably old.
d="$(mk_fixture pos_old)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 30)"
expect_pass "pos_old: 30-day crate" "$d"

# Boundary pair: floor is ">= 7 days".
d="$(mk_fixture pos_edge7)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 7)"
expect_pass "pos_edge7: exactly 7 days passes" "$d"
d="$(mk_fixture neg_edge6)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 6)"
expect_fail "neg_edge6: 6 days refused" "$d" "floor is 7d"

# Core negative: day-2 release (the attack-window shape).
d="$(mk_fixture neg_fresh)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 2)"
expect_fail "neg_fresh: 2-day crate refused" "$d" "2d old"

# Fail-closed: referenced version has no known publish date.
d="$(mk_fixture neg_unknown)"; fixture_lock "$d"
expect_fail "neg_unknown: unverifiable age refuses" "$d" "fixture missing"

# Fail-closed: non-crates.io source has no age story.
d="$(mk_fixture neg_foreign)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 30)"
printf '%s\n' '[[package]]' 'name = "weird"' 'version = "0.1.0"' 'source = "git+https://example.invalid/x"' >> "$d/Cargo.lock"
expect_fail "neg_foreign: git source refuses" "$d" "no verifiable publish date"

# Fail-closed: unparsable lock.
d="$(mk_fixture neg_badlock)"; printf 'not toml at all [[[\n' > "$d/Cargo.lock"
expect_fail "neg_badlock: garbage lock refuses" "$d" "unparsable"

# Cache honors immutable facts: warm cache passes with the API gone.
d="$(mk_fixture pos_cache)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 30)"
run_gate "$d" >/dev/null
rm -rf "$d/api"
if out="$( cd "$d" && env CRATE_AGE_CACHE="$d/cache.json" bash "$d/scripts/check-crate-age.sh" )" ; then
	echo "ok   pos_cache: warm cache passes offline"; pass=$((pass + 1))
else
	echo "FAIL pos_cache: warm cache did not serve immutable facts: $out"; fail=$((fail + 1))
fi

# Mutation proof: disable the age comparison and the fresh crate passes —
# proof the comparison (not fixture luck) is what refuses it.
d="$(mk_fixture mutation)"; fixture_lock "$d"; fixture_date "$d" "$(days_ago 2)"
sed -i.bak 's/if age < min_days:/if False and age < min_days:/' "$d/scripts/check-crate-age.sh"
rm -f "$d/scripts/check-crate-age.sh.bak"
if out="$(run_gate "$d")"; then
	echo "ok   mutation: excising the comparison flips the verdict — it is load-bearing"; pass=$((pass + 1))
else
	echo "FAIL mutation: neutered gate still refuses (sed missed?): $out"; fail=$((fail + 1))
fi

echo "selftest-crate-age: $pass passed, $fail failed"
[[ $fail -eq 0 ]]
