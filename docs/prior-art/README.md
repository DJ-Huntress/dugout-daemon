# prior-art/ — archived predecessor work (NOT the spec)

Reference material only; the live suite is `docs/specs/`, `docs/adr/`,
`docs/ROADMAP.md`. Nothing here is authoritative.

## Handling warnings (context hygiene, 2026-12-18)

- **`OLD_SPEC.md`: ~547 KB ≈ 137k tokens — over half a 262k context window.
  NEVER read it wholesale.** Grep for section anchors (`## `, `D<N>`, `OQ-`)
  and slice with offset/limit. Its useful content was already distilled into
  `docs/IDEAS.md` (mining batches 2026-12-17/18) and the ADR trail — start
  there, not at the source.
- `second-attempt/` is small (~35 KB total) but still archive-grade: see
  `second-attempt/README.md` for the salvage verdict map before reading
  individual files. Its executed spike evidence (adr/0005) and rulebook
  model are the two load-bearing docs.

Nothing here may be edited except added banners; prior art stays verbatim.

Exception on record (2026-12-19, maintainer ruling for the public import):
two decision-log lines in `OLD_SPEC.md` (2026-11-14 License & publishing;
2026-11-19 Project re-import) had the maintainer's name/email/GPG key-id
redacted to "maintainer". No other content changed.
