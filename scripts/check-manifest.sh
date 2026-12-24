#!/usr/bin/env bash
# Golden manifest verifier (TESTING-CI §3: the committed sha256 manifest is
# law; CI verifies, humans bless). Mirrors the check.sh gate family: every
# check prints its verdict, and NOTHING degrades — a missing tool, missing
# manifest, or unknown schema fails CLOSED, never "checked-as-absent".
#
# Manifest schema law (v2, T-010):
#   - comments start with '#'; blank lines ignored
#   - exactly one header record: '#schema=N' — this verifier knows N=1 and
#     N=2; a newer schema must fail CLOSED (its kinds are invisible to us)
#   - records: '<kind> <name> <sha256lowercase64>'
#     kinds(v1): replay -> sibling file '<name>.replay'
#     kinds(v2): + gamewall -> sibling file '<name>.gamewall' (T-010
#       golden game walls; schema 1 refuses the kind CLOSED)
#   - unknown kinds fail CLOSED: a kind this verifier cannot hash-check must
#     never pass unchecked
#   - coverage: every '*.replay' and every '*.gamewall' file in a manifest's
#     directory must appear in that manifest (no silent gaps in the byte
#     wall); an unrecordable gamewall under schema 1 is itself a gap
set -euo pipefail
cd "$(dirname "$0")/.."

command -v sha256sum >/dev/null 2>&1 || { echo "FAIL: sha256sum missing — no degraded verification"; exit 1; }

manifests=$(find crates -path '*/tests/golden/MANIFEST.sha256' | LC_ALL=C sort)
if [ -z "$manifests" ]; then
  echo "FAIL: no golden manifest found under crates/*/tests/golden/"
  echo "      (a golden corpus without its manifest is not a byte wall)"
  exit 1
fi

for manifest in $manifests; do
  dir=$(dirname "$manifest")

  schema=$(grep -m1 '^#schema=' "$manifest" | sed 's/^#schema=//' || true)
  if [ -z "$schema" ]; then
    echo "FAIL: $manifest has no '#schema=N' header"
    exit 1
  fi
  if [ "$schema" != "1" ] && [ "$schema" != "2" ]; then
    echo "FAIL: $manifest declares schema=$schema — this verifier validates schema 1 or 2 only (fail closed; upgrade the verifier, never the trust)"
    exit 1
  fi

  seen_file=$(mktemp "target/manifest-seen.XXXXXX")
  trap 'rm -f "$seen_file"' EXIT

  lineno=0
  while IFS= read -r line; do
    lineno=$((lineno + 1))
    [ -z "$line" ] && continue
    case "$line" in \#*) continue ;; esac

    read -r kind name digest <<<"$line"
    if [ -z "${kind:-}" ] || [ -z "${name:-}" ] || [ -z "${digest:-}" ]; then
      echo "FAIL: $manifest:$lineno malformed record (want: '<kind> <name> <sha256>'): $line"
      exit 1
    fi
    if ! printf '%s' "$digest" | grep -qxE '[0-9a-f]{64}'; then
      echo "FAIL: $manifest:$lineno digest is not 64 lowercase hex: $digest"
      exit 1
    fi
    case "$kind:$schema" in
      replay:1 | replay:2 | gamewall:2) ;;
      *)
        echo "FAIL: $manifest:$lineno unknown kind '$kind' for schema $schema — this verifier cannot validate it; refusing to pass it unchecked"
        exit 1
        ;;
    esac
    case "$kind" in
      replay) target="$dir/$name.replay" ;;
      gamewall) target="$dir/$name.gamewall" ;;
      *) target="" ;; # unreachable past the CLOSED guard above
    esac
    if [ ! -f "$target" ]; then
      echo "FAIL: $manifest:$lineno golden '$name' is listed but the file is missing: $target"
      exit 1
    fi
    actual=$(sha256sum "$target" | cut -d' ' -f1)
    if [ "$actual" != "$digest" ]; then
      echo "FAIL: manifest drift for $kind/$name:"
      echo "        manifest: $digest"
      echo "        actual:   $actual"
      echo "      If intentional: run the two-step bless (see manifest header)"
      echo "      and land the re-hash with a justification line."
      exit 1
    fi
    printf '%s %s\n' "$kind" "$name" >>"$seen_file"
  done <"$manifest"

  # Duplicates would make two digests claim one golden — ambiguous law.
  dups=$(LC_ALL=C sort "$seen_file" | uniq -d || true)
  if [ -n "$dups" ]; then
    echo "FAIL: $manifest lists the same golden twice:"
    printf '%s\n' "$dups" | sed 's/^/  /'
    exit 1
  fi

  # Coverage: every replay golden on disk must be manifested.
  for f in $(find "$dir" -maxdepth 1 -name '*.replay' | LC_ALL=C sort); do
    name=$(basename "$f" .replay)
    if ! grep -qx "replay $name" "$seen_file"; then
      echo "FAIL: golden on disk is NOT in the manifest (wall gap): $f"
      echo "      Add it via scripts/bless-manifest.sh — never by hand-editing trust."
      exit 1
    fi
  done
  # Game walls ride the same law (T-010). Under schema 1 an on-disk
  # gamewall cannot even be recorded — still a gap, still CLOSED; the
  # corpus schema must rise with its contents, never below them.
  for f in $(find "$dir" -maxdepth 1 -name '*.gamewall' | LC_ALL=C sort); do
    name=$(basename "$f" .gamewall)
    if ! grep -qx "gamewall $name" "$seen_file"; then
      echo "FAIL: golden on disk is NOT in the manifest (wall gap): $f"
      echo "      Add it via scripts/bless-manifest.sh (schema 2) — never by hand-editing trust."
      exit 1
    fi
  done

  echo "$(printf '%s' "$(wc -l <"$seen_file")") goldens verified: $manifest"
done

echo "manifest: ok"
