# Staging is interpretation of the tape — event-driven director, never emergent staging

Presentation must reconstruct a game the sim already decided. The tempting
alternative — actually launching the ball and steering fielder agents to
intercept, animations reacting to proximity — feels alive and then, in its
last 10% (the dive that almost works, the throw that whiffs), *visually
contradicts the tape*, which is the one thing a viewer can never forgive a
sim. We decided: a **Broadcast Director** deterministically choreographs
every play from event data (outcomes, vectors, timings), so live playback
and replay are literally the same tape interpreted twice and provably agree;
animation (glTF clips on `AnimationGraph`s with transitions/masks, cue
events via `AnimationEvent` observers) is garnish on director-driven
movement, never the source of position truth.

## Considered Options
- Emergent physics staging — rejected: presentation contradicting record is
  unforgivable; see above.
- Canned per-outcome sequences — rejected: outcome×fielder×bases
  combinatorics mean every rare play looks "unhandled".

## Consequences
- Every staging behavior is a deterministic function of (events, seed,
  presentation settings) — unit-testable with scripted event lists and
  golden-render checked, no live play needed to debug a play.
- New play types are director features (data + choreography), which keeps
  the 100-play watchlist and golden tests as the honest completeness net.
