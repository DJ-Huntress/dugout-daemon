# Live mode shot clocks override spec-001's indefinite pause

Spec 001's soul is "a human pause waits indefinitely" — perfect hot-seat,
disaster over a network where a manager's cat unplugs the router mid-inning
while spectators watch a spinner. We decided networked games run in an
explicitly-entered **Live Mode**: each occupied remote seat gets a decision
window (default 60s, host-configurable), expiry executes that seat's
assistant/AI fallback decision onto the tape, drops hand the seat to
assistant coverage immediately, and rejoin is allowed anytime in-game.
Local/hot-seat play keeps indefinite pauses untouched.

## Consequences
- The fallback decision is a real, recorded decision (tape equality holds:
  a networked game's tape is indistinguishable in shape from a local one).
- "No shot clock" is not available for remote seats; hosts wanting
  unconstrained deliberation extend the window, not the mode — this is
  deliberate and should not be "fixed" per-seat.
