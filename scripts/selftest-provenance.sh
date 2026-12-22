#!/usr/bin/env bash
# Negative battery for scripts/check-provenance.sh (F1 doctrine: a gate
# that is never seen to refuse is a gate that lies). Each fixture asserts
# the gate REFUSES with the right verdict, and a positive control asserts
# it accepts a complete record. A mutation check proves the battery itself
# catches a neutered gate.
set -euo pipefail

GATE_SRC="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/check-provenance.sh"
[[ -f "$GATE_SRC" ]] || { echo "selftest-provenance: gate script missing" >&2; exit 2; }

WORK="$(mktemp -d)"
trap 'rm -rf "$WORK"' EXIT
pass=0 fail=0

mk_fixture() { # $1 name; then files are written by the caller under $WORK/$1
	local dir="$WORK/$1"
	mkdir -p "$dir/supply-chain" "$dir/docs" "$dir/scripts"
	cp "$GATE_SRC" "$dir/scripts/check-provenance.sh"
	printf '# audits\n[audits]\n' > "$dir/supply-chain/audits.toml"
	printf '# config\n[cargo-vet]\nversion = "0.10"\n' > "$dir/supply-chain/config.toml"
	printf '# DEPENDENCIES.md\n\n(policy text)\n' > "$dir/docs/DEPENDENCIES.md"
	printf '%s\n' "$dir"
}

run_gate() { # $1 root; asserts via caller; sim tree = libm (prod shape)
	PROVENANCE_SIM_TREE="libm" bash "$1/scripts/check-provenance.sh" --root "$1" 2>&1
}

expect_pass() { # $1 name $2 root
	local out
	if out="$(run_gate "$2")"; then
		echo "ok   $1 (accepted)"; pass=$((pass + 1))
	else
		echo "FAIL $1 — expected pass, got: $out"; fail=$((fail + 1))
	fi
}

expect_fail() { # $1 name $2 root $3 substring
	local out rc=0
	out="$(run_gate "$2")" || rc=$?
	if [[ $rc -eq 0 ]]; then
		echo "FAIL $1 — gate ACCEPTED a bad record"; fail=$((fail + 1))
	elif ! grep -q -- "$3" <<< "$out"; then
		echo "FAIL $1 — refused without expected verdict '$3': $out"; fail=$((fail + 1))
	else
		echo "ok   $1 (refused: $3)"; pass=$((pass + 1))
	fi
}

# pos_full: every stanza has its rationale row.
d="$(mk_fixture pos_full)"
printf '\n[[trusted.serde_json]]\ncriteria = "safe-to-deploy"\nuser-id = 3618\n' >> "$d/supply-chain/audits.toml"
printf '\n| `serde_json` | acceptance row | here |\n' >> "$d/docs/DEPENDENCIES.md"
expect_pass "pos_full: stanza with rationale row" "$d"

# pos_vacuous: no stanzas yet (pre-acceptance record) is legitimately green.
d="$(mk_fixture pos_vacuous)"
expect_pass "pos_vacuous: empty acceptance record" "$d"

# pos_hyphen: -/_ normalization across the stanza/ledger seam.
d="$(mk_fixture pos_hyphen)"
printf '\n[[trusted.proc-macro2]]\ncriteria = "safe-to-deploy"\nuser-id = 3618\n' >> "$d/supply-chain/audits.toml"
printf '\n| `proc-macro2` | acceptance row | here |\n' >> "$d/docs/DEPENDENCIES.md"
expect_pass "pos_hyphen: hyphen/underscore drift tolerated" "$d"

# neg_no_rationale: a shadow without its why.
d="$(mk_fixture neg_no_rationale)"
printf '\n[[trusted.serde_json]]\ncriteria = "safe-to-deploy"\nuser-id = 3618\n' >> "$d/supply-chain/audits.toml"
expect_fail "neg_no_rationale: stanza missing ledger row" "$d" "serde_json"

# neg_tier1_trusted: publisher trust reaching into the quarantine.
d="$(mk_fixture neg_tier1_trusted)"
printf '\n[[trusted.libm]]\ncriteria = "safe-to-deploy"\nuser-id = 9999\n' >> "$d/supply-chain/audits.toml"
printf '\n| `libm` | acceptance row | here |\n' >> "$d/docs/DEPENDENCIES.md"
expect_fail "neg_tier1_trusted: Tier-1 rides a trusted stanza" "$d" "audit-grade"

# neg_missing_record: fail-closed on a missing trust record.
d="$(mk_fixture neg_missing_record)"
rm "$d/supply-chain/audits.toml"
expect_fail "neg_missing_record: missing supply-chain record" "$d" "fail-closed"

# neg_missing_ledger: rationale home must exist.
d="$(mk_fixture neg_missing_ledger)"
rm "$d/docs/DEPENDENCIES.md"
expect_fail "neg_missing_ledger: missing ledger" "$d" "fail-closed"

# Mutation proof: with Rule A excised, the no-rationale record must flip
# to ACCEPTED — proof that Rule A (not fixture luck) is what refuses it in
# the real battery. If the neutered gate STILL refuses, the sed missed and
# the battery is decoration.
d="$(mk_fixture mutation)"
printf '\n[[trusted.serde_json]]\ncriteria = "safe-to-deploy"\nuser-id = 3618\n' >> "$d/supply-chain/audits.toml"
sed -i.bak '/Rule A/,/^done < <(trusted_crates)$/d' "$d/scripts/check-provenance.sh"
rm -f "$d/scripts/check-provenance.sh.bak"
if out="$(run_gate "$d")"; then
	echo "ok   mutation: excising Rule A flips the verdict — the rule is load-bearing"; pass=$((pass + 1))
else
	echo "FAIL mutation: neutered gate still refuses (sed did not excise Rule A?): $out"; fail=$((fail + 1))
fi

echo "selftest-provenance: $pass passed, $fail failed"
[[ $fail -eq 0 ]]
