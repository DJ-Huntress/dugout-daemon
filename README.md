# Dugout Daemon

*(DEE-mun if you're from Unix; DAY-mohn if you're from Socrates — both
readings are load-bearing.)*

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

This project was designed and built with LLM assistance as a project to experiment with them, and to get something done I would probably never have gotten to.

All model inference was done with a [local model](https://huggingface.co/jesdga/Qwen3.8-Flash-Next-Basalt) on my hardware, nothing has touched any cloud-based models.

Agent-produced code is committed as a separate GitHub App, and I review and merge as part of the PR process, and there are tests and guards built in to the environment, and no AI art or music is or will ever be used as part of this. I am human, so no doubt bugs will get past me at some point.

No other projects that I've worked on I have used LLM assistance for unless stated in their respective README.

<!-- agent-disclaimer:end -->

