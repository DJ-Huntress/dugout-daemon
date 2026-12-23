#!/usr/bin/env bash
# Crate-age floor gate (ADR-0029 decision 6): no third-party crate version
# enters Cargo.lock younger than MIN_AGE_DAYS. Age is the control that
# lets the ecosystem's incident response work for us: a compromised or
# collusive release is most dangerous on day 0 and least likely to carry
# an advisory yet; seven quiet days in the wild is cheap insurance the
# first attack wave already died.
#
# Source of truth: the crates.io index (rust-lang/crates.io-index via
# raw.githubusercontent) — every version line carries `pubtime`, one
# fetch covers all versions of a crate, and GitHub raw has no crates.io
# 1 req/s etiquette. The crates.io API is the fallback for index lines
# predating pubtime. Publish dates are immutable facts — fetched values
# cache forever.
#
# Fail-closed: unreachable sources (with no cache hit), a version with no
# date from either source, or a non-crates.io registry source all refuse.
# Missing tools refuse. No exemptions list, ever — the floor is the floor
# (the constant is review material, not config).
#
# Seams for the negative battery (scripts/selftest-crate-age.sh ONLY):
#   CRATE_AGE_INDEX_DIR=DIR  read per-crate index files ({name}) instead
#                            of raw.githubusercontent
#   CRATE_AGE_API_DIR=DIR    read {name}-{version}.json fixtures instead
#                            of the crates.io API fallback
#   CRATE_AGE_CACHE=PATH     date cache (default private/crate-age-cache.json
#                            when that dir exists, else no caching)
#   CRATE_AGE_MIN_DAYS=N     override the floor (battery boundary tests)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v python3 >/dev/null || { echo "check-crate-age: python3 missing (fail-closed)" >&2; exit 1; }
[[ -f "$ROOT/Cargo.lock" ]] || { echo "check-crate-age: Cargo.lock missing (fail-closed)" >&2; exit 1; }

export CRATE_AGE_ROOT="$ROOT"
python3 - <<'PY'
import json, os, sys, tomllib, urllib.error, urllib.request
from datetime import datetime, timezone

root = os.environ["CRATE_AGE_ROOT"]
min_days = int(os.environ.get("CRATE_AGE_MIN_DAYS", "7"))
index_dir = os.environ.get("CRATE_AGE_INDEX_DIR", "")
api_dir = os.environ.get("CRATE_AGE_API_DIR", "")
cache_path = os.environ.get("CRATE_AGE_CACHE", "")
if not cache_path:
    cand = os.path.join(root, "private", "crate-age-cache.json")
    cache_path = cand if os.path.isdir(os.path.dirname(cand)) else ""

UA = {"User-Agent": "dugout-daemon-crate-age-check/1.0 (https://github.com/DJ-Huntress/dugout-daemon)"}
INDEX = "https://raw.githubusercontent.com/rust-lang/crates.io-index/master"

cache = {}
if cache_path and os.path.exists(cache_path):
    try:
        cache = json.load(open(cache_path))
    except Exception:
        print(f"check-crate-age: cache {cache_path} unreadable — ignoring, not trusting (fail-closed)", file=sys.stderr)
        cache = {}

def die(msg):
    print(f"check-crate-age: {msg}", file=sys.stderr)
    sys.exit(1)

def shard(name):
    if len(name) == 1:
        return f"1/{name}"
    if len(name) == 2:
        return f"2/{name}"
    if len(name) == 3:
        return f"3/{name[0]}/{name}"
    return f"{name[0:2]}/{name[2:4]}/{name}"

def norm_date(raw):
    # pubtime appears as ISO-8601 strings and numeric epochs; both mean UTC.
    if isinstance(raw, str):
        return raw[:10]
    return datetime.fromtimestamp(int(raw), timezone.utc).date().isoformat()

def from_index(name, version):
    try:
        if index_dir:
            f = os.path.join(index_dir, name)
            if not os.path.exists(f):
                return None, f"index fixture missing for {name}"
            body = open(f, "rb").read()
        else:
            body = urllib.request.urlopen(urllib.request.Request(f"{INDEX}/{shard(name)}", headers=UA), timeout=30).read()
        for line in body.decode("utf-8").splitlines():
            if not line.strip():
                continue
            row = json.loads(line)
            if row.get("vers") == version:
                if "pubtime" in row:
                    return norm_date(row["pubtime"]), None
                return None, "index line has no pubtime"
        return None, f"version {version} not in {name}'s index file (fail-closed)"
    except Exception as e:
        return None, f"index fetch failed ({e})"

def from_api(name, version):
    try:
        if api_dir:
            f = os.path.join(api_dir, f"{name}-{version}.json")
            if not os.path.exists(f):
                return None, "api fixture missing"
            body = json.load(open(f))
        else:
            req = urllib.request.Request(f"https://crates.io/api/v1/crates/{name}/{version}", headers=UA)
            body = json.load(urllib.request.urlopen(req, timeout=30))
        return body["version"]["created_at"][:10], None
    except Exception as e:
        return None, f"api fetch failed ({e})"

try:
    lock = tomllib.load(open(os.path.join(root, "Cargo.lock"), "rb"))
except Exception as e:
    die(f"Cargo.lock unparsable: {e}")

pkgs, foreign = [], []
for p in lock.get("package", []):
    src = p.get("source", "")
    if not src:
        continue  # workspace-local crate
    if src.startswith("registry+https://github.com/rust-lang/crates.io-index"):
        pkgs.append((p["name"], p["version"]))
    else:
        foreign.append(f"{p['name']}@{p['version']} ({src.split('+')[0]})")

if foreign:
    die("non-crates.io registry/git sources have no verifiable publish date "
        f"(fail-closed; the age floor has no exemptions): {', '.join(sorted(foreign))}")

now = datetime.now(timezone.utc).date()
too_new, fetched, notes = [], 0, []
for name, version in sorted(pkgs):
    key = f"{name}/{version}"
    if key in cache:
        created_s = cache[key]
    else:
        created_s, why = from_index(name, version)
        if created_s is None:
            created_s, why_api = from_api(name, version)
            if created_s is None:
                die(f"{key}: no publish date from index ({why}) or API ({why_api}) — age unverifiable (fail-closed)")
            notes.append(f"{key}: index lacked pubtime, API fallback used")
        fetched += 1
        cache[key] = created_s
    age = (now - datetime.strptime(created_s, "%Y-%m-%d").date()).days
    if age < min_days:
        too_new.append(f"{name}@{version}: published {created_s} — {age}d old, floor is {min_days}d")

if cache_path and fetched:
    tmp = cache_path + ".tmp"
    os.makedirs(os.path.dirname(cache_path), exist_ok=True)
    json.dump(cache, open(tmp, "w"), indent=0, sort_keys=True)
    os.replace(tmp, cache_path)  # atomic; published dates never go stale

for n in notes:
    print(f"check-crate-age: note: {n}")

if too_new:
    print("check-crate-age: REFUSING pins younger than the floor:", file=sys.stderr)
    for line in too_new:
        print(f"  {line}", file=sys.stderr)
    sys.exit(1)

print(f"check-crate-age: {len(pkgs)} third-party pins, all >= {min_days}d old "
      f"({fetched} fetched, {len(cache) - fetched} from cache)")
PY
