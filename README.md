# Dugout Daemon

**Working title.** The final name (plus trademark/domain check) is decided
before release #1 — see the naming ledger in `docs/HISTORY.md`.

A self-playing 3D baseball simulation with a deterministic core: AI managers
and AI players play full, real-rules games out of the box, and you can step
into any dugout mid-pitch, run a franchise through the offseason churn,
host network matches where one person's machine is the referee, or let a
Twitch chat manage the team. Same simulation, same Game Records, whether a
human, a stream, or no one at all is watching.

- Status: **design complete, code not yet started** — the full decision
  baseline (specs, ADRs, glossary, roadmap, decision log) is in-repo from
  the first commit. Start with `docs/ROADMAP.md`; working rules for humans
  and agents are in `AGENTS.md`.
- License: **MIT** (code). Art/audio, when they land, ship under separate
  commissioned terms (ADR-0016).

<!-- agent-disclaimer:start -->
## Disclaimer

This project is designed and built with heavy LLM assistance by coding
agents under my review: agents write the code, docs, and design proposals,
and every change is merged by me as a human. Agent commits are authored by a
separate GitHub App identity with me recorded as co-author, and there are
tests and content guards built into the environment.

All model inference runs on a [local model](https://huggingface.co/unsloth/Qwen3.8-Flash-Next)
on my hardware; nothing has touched cloud-hosted models. No AI-generated art
or music is or will ever be part of this project — presentation assets are
commissioned or human-made (ADR-0016).

I am human, so no doubt bugs will get past me at some point.
<!-- agent-disclaimer:end -->
