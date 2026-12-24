#!/usr/bin/env bash
# Recompute MANIFEST.sha256 records from the golden files currently on disk.
# LOUD by design — every entry prints unchanged / old->NEW / +new / -dropped,
# then the manifest is rewritten (comments and '#schema=' header preserved,
# records sorted for deterministic diffs).
#
# The bless FLOW is two deliberate steps (TESTING-CI §3 — CI never blesses):
#   1. SIM_BLESS_GOLDEN=1 cargo test -p sim --test replay_golden -- --nocapture
#      and/or: SIM_BLESS_GOLDEN=1 cargo test -p sim --test game_golden -- --nocapture
#      (regenerates the golden BYTES; prints old/new per fixture)
#   2. scripts/bless-manifest.sh
#      (re-hashes every kind its schema knows; prints the per-entry diff)
# A bless commit must carry a justification line; the combined diff is the
# human review artifact. Never bless to make a check go green — bless only
# what an intentional, ruled change produced.
set -euo pipefail
cd "$(dirname "$0")/.."

command -v sha256sum >/dev/null 2>&1 || { echo "FAIL: sha256sum missing — no degraded verification"; exit 1; }

manifests=$(find crates -path '*/tests/golden/MANIFEST.sha256' | LC_ALL=C sort)
if [ -z "$manifests" ]; then
  echo "FAIL: no manifest found — v1 bless only re-hashes existing manifests"
  echo "      (creating a new corpus+manifest pair is a reviewed change, not a bless)"
  exit 1
fi

for manifest in $manifests; do
  dir=$(dirname "$manifest")

  # Blessing knows exactly the schemas the verifier knows (fail closed
  # on schema drift in EITHER direction — a bless that quietly learns a
  # new kind is how a byte wall stops being law).
  schema=$(grep -m1 '^#schema=' "$manifest" | sed 's/^#schema=//' || true)
  if [ -z "$schema" ]; then
    echo "FAIL: $manifest has no '#schema=N' header — refusing to bless ambiguous law"
    exit 1
  fi
  case "$schema" in
    1) kinds="replay" ;;
    2) kinds="replay gamewall" ;;
    *)
      echo "FAIL: $manifest declares schema=$schema — bless validates schema 1 or 2 only (upgrade verifier AND bless together, deliberately)"
      exit 1
      ;;
  esac

  tmp=$(mktemp "target/bless-manifest.XXXXXX")

  # Preserve the comment/header block exactly as written.
  grep '^#' "$manifest" >"$tmp" || true

  # Records go to the records file; verdict lines stay on stdout (LOUD).
  : >"$tmp.records"
  for kind in $kinds; do
    {
      find "$dir" -maxdepth 1 -name "*.$kind" -printf '%f\n' \
        | sed "s/\.$kind\$//" | LC_ALL=C sort
      # Detect drops: manifested goldens of this kind whose file no longer exists.
      grep -v '^#' "$manifest" | awk -v k="$kind" '$1 == k {print $2}' | LC_ALL=C sort
    } | LC_ALL=C sort -u | while IFS= read -r name; do
      [ -z "$name" ] && continue
      file="$dir/$name.$kind"
      old=$(grep "^$kind $name " "$manifest" | head -n1 | awk '{print $3}' || true)
      if [ ! -f "$file" ]; then
        echo "  -dropped  $kind/$name (file gone; manifest record removed) was ${old:-<none>}"
        continue
      fi
      new=$(sha256sum "$file" | cut -d' ' -f1)
      if [ -z "$old" ]; then
        echo "  +new      $kind/$name $new"
      elif [ "$old" = "$new" ]; then
        echo "  unchanged $kind/$name $new"
      else
        echo "  CHANGED   $kind/$name"
        echo "            old $old"
        echo "            new $new"
      fi
      printf '%s %s %s\n' "$kind" "$name" "$new" >>"$tmp.records"
    done
  done

  LC_ALL=C sort "$tmp.records" >>"$tmp"
  rm -f "$tmp.records"

  mv "$tmp" "$manifest"
  echo "rewritten: $manifest"
done

echo "manifest bless done — review 'git diff' before committing; justification line REQUIRED."
