# spec3/ — third design lineage (verbatim archive)

`old_spec_3.md` is a maintainer-supplied design-generation prompt from an
old work dir (≈7 KB, ASCII). It was **never turned into a spec** and is
**unrelated to the two mined lineages** (`OLD_SPEC.md`, `second-attempt/`)
— maintainer statement 2026-12-22.

**Handling:** small file, safe to read wholesale (unlike the rest of this
tree — see `../README.md`). Nothing here is authoritative; archive stays
verbatim, banners-only.

## Audit verdict (full narrative: docs/HISTORY.md 2026-12-22)

Audited line-by-line against the trunk 2026-12-22. Result: ≈90% already
provisioned by specs 001–007 / ADRs / IDEAS — several items already
existed **verbatim** as the maintainer-idea parking-lot entries of
2026-12-18 (customizable ball parameters, count-shaped strike zone,
mid-game weather drift, Retro Radio night, condensed pacing modes).

| Outcome | Items |
|---|---|
| Covered by decisions of record | core posture, determinism, persistence, display modes, rulebook, rules knobs, league/draft/FA/trades/minors, tournaments (incl. elimination-ties), manager commands, hosting guides, ballpark data, umpires, no-default-content, humanoids, broadcast set, clips, analytics, radio, what-ifs, versioning, GM ratings, calibration |
| Maintainer rulings 2026-12-22 | physics realism → reaffirm ADR-0003/0015 + ladder; web manager client → trunk sequence, axum deferred (IDEAS, home 003); `serde-sqlite-jsonb` → encoding decision parked to T-025 (IDEAS); two-way players → grilled at rules-arc kickoff (ROADMAP); ML AI → IDEAS §B, hard determinism gates; stadium free-walk → IDEAS §B, post-asset-pipeline trigger |
| Folded in | awards candidate roster (IDEAS); T-165 tournament-tag mapping note (001); rival series = schedule weight profile (002); progression application timing (002); ballpark facts editor named (006); README hosting-guide trio (003 — port-forwarding appendix itself already existed); ghost mode extended to stat-substitution (IDEAS) |
| Rejected by existing decisions | `baseball-*` crate naming (M4 naming gate; workspace names shipped); `docs/SPEC.md` single-doc shape (superseded by the suite) |
