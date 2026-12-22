#!/usr/bin/env bash
# cargo-vet provenance gate (ADR-0029). The record is the gate: check that
# every recorded trust decision has its rationale in the ledger, and that
# nothing in the Tier-1 determinism quarantine rides publisher trust
# (audit-grade evidence only there).
#
# This gate never asserts code is safe; it asserts the record is complete
# and tier-correct. Fail-closed: missing files, unparsable stanzas, or a
# failed sim-tree query are gate failures, not skips.
#
# `--root DIR` evaluates the layout at DIR instead of this repo — used
# ONLY by scripts/selftest-provenance.sh (negative battery, F1 doctrine).
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
if [[ "${1:-}" == "--root" ]]; then
	[[ $# -eq 2 && -d "$2" ]] || { echo "check-provenance: --root needs one existing directory" >&2; exit 2; }
	ROOT="$2"
fi

SUPPLY="$ROOT/supply-chain"
LEDGER="$ROOT/docs/DEPENDENCIES.md"
for f in "$SUPPLY/audits.toml" "$SUPPLY/config.toml" "$LEDGER"; do
	[[ -f "$f" ]] || { echo "check-provenance: missing $f — record incomplete (fail-closed)" >&2; exit 1; }
done

# Normalize crate names for matching: lowercase, hyphens as underscores
# (cargo's own canonical form; stanzas and ledger rows drift on - vs _).
norm() { tr '[:upper:]' '[:lower:]' | tr '-' '_'; }

trusted_crates() {
	# Crate names from [[trusted.<crate>]] stanzas across both record files.
	grep -hE '^\[\[trusted\.[A-Za-z0-9_-]+\]\]' "$SUPPLY/audits.toml" "$SUPPLY/config.toml" 2>/dev/null \
		| sed -E 's/^\[\[trusted\.([A-Za-z0-9_-]+)\]\].*/\1/' | sort -u || true
}

fail=0

# Rule A (rationale coverage): every acceptance stanza names a ledger row.
while IFS= read -r crate; do
	[[ -n "$crate" ]] || continue
	if ! grep -iq -- "\`${crate//-/_}\`\|\`${crate//_/-}\`" "$LEDGER"; then
		echo "check-provenance: [[trusted.$crate]] has no rationale row in docs/DEPENDENCIES.md — the stanza is the shadow; the row carries the why (ADR-0029)" >&2
		fail=1
	fi
done < <(trusted_crates)

# Rule B (Tier-1 audit-only): no quarantine-tree crate may be satisfied by
# publisher trust. Negative form, deliberately: it is verifiable with the
# record alone, today, and catches the exact regression it exists for —
# someone "fixing" Tier-1 vet pressure by trusting a publisher into the
# sim tree. Native cargo-vet-policy formulation: named future upgrade.
if [[ "${PROVENANCE_SIM_TREE:-}" == "" ]]; then
	# Production: derive the sim tree's external crates (same technique as
	# the quarantine gate in check.sh; its failure fails this gate).
	cargo tree -p sim --locked -e normal --prefix none \
		| awk '{print $1}' | grep -v '^$' | grep -vE '^(sim|content)$' | sort -u \
		> "$ROOT/.tmp-sim-tree" || { rm -f "$ROOT/.tmp-sim-tree"; echo "check-provenance: cargo tree -p sim failed (fail-closed)" >&2; exit 1; }
	SIM_TREE="$ROOT/.tmp-sim-tree"
	TRAP_CLEAN=1
else
	SIM_TREE="$ROOT/.env-sim-tree"
	printf '%s\n' "$PROVENANCE_SIM_TREE" > "$SIM_TREE"
	TRAP_CLEAN=1
fi
trap '[[ -n "${TRAP_CLEAN:-}" ]] && rm -f "${SIM_TREE:-}" "$ROOT/.tmp-sim-tree"' EXIT

TRUSTED_NORM="$(trusted_crates | norm)"
while IFS= read -r crate; do
	[[ -n "$crate" ]] || continue
	if grep -qx -- "$(printf '%s' "$crate" | norm)" <<< "$TRUSTED_NORM"; then
		echo "check-provenance: Tier-1 crate '$crate' is covered by a [[trusted]] stanza — quarantine is audit-grade only (ADR-0029 decision 2)" >&2
		fail=1
	fi
done < "$SIM_TREE"

if [[ "$fail" -ne 0 ]]; then
	echo "check-provenance: FAIL" >&2
	exit 1
fi
echo "check-provenance: provenance record complete and tier-correct (ADR-0029)"
