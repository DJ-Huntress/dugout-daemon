# Exposure via documented tunnels, never integrated ones

Host-and-play means friends must reach a home machine. One-click hosting
(shelling out to `cloudflared`/`tailscale`, or embedding a tunnel) is the
obvious feature — and a support surface a free hobby project shouldn't own:
tunnel-binary version/OS quirks would land in our tracker, and provider
free-tier policy drift would become release-blocking bugs. We decided the
game serves localhost WebSocket and **documents** exposure instead:
Cloudflare Tunnel quickstart (full WebSocket support, outbound-only, free —
verified against Cloudflare docs 2026-12-17), optional Cloudflare Access
gating (free ≤50 users), and a Tailscale note for persistent friend-group
rooms (embeddable `tsnet` is Go-only, so in-process Tailscale is off the
Rust roadmap by fact, not by taste).

## Consequences
- Provider policy changes cost a documentation update, never a rewrite.
- Joining is a URL; anything scarier than a URL is out of scope for 003.
- If the Twitch/relay future (spec 004+) ever forces operated
  infrastructure, it re-decides this with revenue-shaped eyes.
