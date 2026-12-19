# Text is content, and content must render everywhere

Date: 2026-12-18
Status: Accepted
Specs: 006 (text/names group), 005 (HUD/broadcast text, font atlas), 001 (tape box text)

## Context

Nothing in the suite has ruled where player-facing strings live. Two futures
make late decision expensive: localization (the `es-fluent` integration
pattern exists and a skill for it sits installed but unloved), and the
fictional-international-roster reality — fictional players with non-Latin
names are core content, and Bevy text needs a planned glyph/font-atlas story
or 005 discovers it at HUD-build time. Meanwhile the content doctrine
(ADR-0017) creates a subtle trap: user-authored names must **not** be
treated as translatable strings, or the editor starts "localizing" people's
fictional players.

## Decision

1. **Two string classes, one rule each.** *System strings* — UI labels,
   announcer templates, box-score headers, messages — are locale-keyed from
   day one (fluent-style `.ftl` resources; fallback locale always resolves).
   *Content strings* — library object display names, custom ruleset names,
   user text — are **literals, always**: they are the user's fiction, never
   translated, never keyed. (Optional per-object locale aliases may exist
   later as separate content fields; nothing derives.)
2. **Unicode end-to-end.** Names, box text, tape text, HUD, and the web
   spectate page accept arbitrary scripts; user content is stored UTF-8 as
   always (serde JSON tapes included — already true, now stated).
3. **Font atlas planning is an Asset Contract item.** 005's HUD/broadcast
   text must define a glyph-coverage policy (at minimum: Latin ext., Cyrillic,
   Greek, CJK-agnostic fallback strategy, tabular numerals for scorebugs)
   before skin work starts; W-ART carries the one-line requirement.
4. **Announcer templates speak slots, not names.** TTS/announcer strings
   reference content by object id + case-declining hooks deferred; a name is
   filled, never embedded, so one template serves every language.

## Consequences

- Localization becomes additive content (new `.ftl` files), never a schema
  or content migration — a translator can contribute without touching code.
- 006's editor shows the line literally: the editor's own chrome is keyed,
  the user's fields are not.
- The tape's stored strings (box text, audit records) stay in the authoring
  locale — replay fidelity over prettiness; rendering localizes at display.
- CJK name authoring works on day one even if CJK *UI* ships much later:
  content was never the blocker.
