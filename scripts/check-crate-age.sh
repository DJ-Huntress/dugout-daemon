#!/usr/bin/env bash
# Crate-age floor gate (ADR-0029 decision 6): no third-party crate version
# enters Cargo.lock younger than MIN_AGE_DAYS. Age is the control that
# lets the ecosystem's incident response work for us: a compromised or
# collusive release is most dangerous on day 0 and least likely to carry
# an advisory yet; seven quiet days in the wild is cheap insurance the
# first attack wave already died. Publish dates are immutable facts —
# the fetched ones cache forever.
#
# Fail-closed: unreachable API (with no cache hit), unknown version, or a
# non-crates.io registry source all refuse. Missing tools refuse. No
# exemptions list, ever — the floor is the floor (the constant is review
# material, not config).
#
# Seam for the negative battery (scripts/selftest-crate-age.sh ONLY):
#   CRATE_AGE_API_DIR=DIR   read {name}-{version}.json fixtures instead
#                           of HTTP (fixture shape: crates.io
#                           /api/v1/crates/{name}/{version} response)
#   CRATE_AGE_CACHE=PATH    date cache (immutable facts; default
#                           private/crate-age-cache.json when that dir
#                           exists, else no caching)
#   CRATE_AGE_MIN_DAYS=N    override the floor (battery boundary tests)
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v python3 >/dev/null || { echo "check-crate-age: python3 missing (fail-closed)" >&2; exit 1; }
[[ -f "$ROOT/Cargo.lock" ]] || { echo "check-crate-age: Cargo.lock missing (fail-closed)" >&2; exit 1; }

export CRATE_AGE_ROOT="$ROOT"
python3 - <<'PY'
import json, os, sys, time, tomllib, urllib.error, urllib.request
from datetime import datetime, timezone

root = os.environ["CRATE_AGE_ROOT"]
min_days = int(os.environ.get("CRATE_AGE_MIN_DAYS", "7"))
api_dir = os.environ.get("CRATE_AGE_API_DIR", "")
cache_path = os.environ.get("CRATE_AGE_CACHE", "")
if not cache_path:
    cand = os.path.join(root, "private", "crate-age-cache.json")
    cache_path = cand if os.path.isdir(os.path.dirname(cand)) else ""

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

def pubdate(name, version):
    key = f"{name}/{version}"
    if key in cache:
        return cache[key]
    if api_dir:
        f = os.path.join(api_dir, f"{name}-{version}.json")
        if not os.path.exists(f):
            die(f"fixture missing for {key} — age unverifiable (fail-closed)")
        body = json.load(open(f))
    else:
        req = urllib.request.Request(
            f"https://crates.io/api/v1/crates/{name}/{version}",
            headers={"User-Agent": "dugout-daemon-crate-age-check/1.0 (https://github.com/DJ-Huntress/dugout-daemon)"},
        )
        try:
            time.sleep(1)  # crates.io policy: <=1 req/s; only cache misses get here
            body = json.load(urllib.request.urlopen(req, timeout=30))
        except urllib.error.HTTPError as e:
            if e.code == 404:
                die(f"{key}: not on crates.io — cannot verify age (fail-closed)")
            die(f"{key}: crates.io HTTP {e.code} — age unverifiable (fail-closed)")
        except Exception as e:
            die(f"{key}: crates.io unreachable ({e}) and no cache hit (fail-closed)")
    created = body["version"]["created_at"][:10]
    cache[key] = created
    return created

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
too_new, fetched = [], 0
for name, version in sorted(pkgs):
    hit = f"{name}/{version}" in cache
    created = datetime.strptime(pubdate(name, version), "%Y-%m-%d").date()
    if not hit and not api_dir:
        fetched += 1
    age = (now - created).days
    if age < min_days:
        too_new.append(f"{name}@{version}: published {created} — {age}d old, floor is {min_days}d")

if cache_path and (fetched or api_dir):
    tmp = cache_path + ".tmp"
    os.makedirs(os.path.dirname(cache_path), exist_ok=True)
    json.dump(cache, open(tmp, "w"), indent=0, sort_keys=True)
    os.replace(tmp, cache_path)  # atomic; published dates never go stale

if too_new:
    print("check-crate-age: REFUSING pins younger than the floor:", file=sys.stderr)
    for line in too_new:
        print(f"  {line}", file=sys.stderr)
    sys.exit(1)

print(f"check-crate-age: {len(pkgs)} third-party pins, all >= {min_days}d old "
      f"({fetched} fetched, {len(cache) - fetched} from cache)")
PY
