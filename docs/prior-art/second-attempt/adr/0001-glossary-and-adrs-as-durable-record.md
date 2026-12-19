# Adopt GLOSSARY.md + docs/adr/ as the durable decision record

The project needs a durable home for domain terminology and design decisions; the alternatives were a single append-only `docs/decisions.md` log and a tool-imposed `docs/superpowers/specs/` path. We decided on a root `GLOSSARY.md` for vocabulary plus sequentially numbered ADRs in `docs/adr/NNNN-*.md`, because our design workflow automates this layout, it keeps terminology separate from decision rationale, and an ADR per decision keeps each one falsifiable (supersede or delete without rewriting history).

Consequence: earlier references to `docs/decisions.md` are superseded. Design-session documents will live under `docs/` at a path agreed when the first design doc is written, not the tool default.
