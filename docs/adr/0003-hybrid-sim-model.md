# Hybrid sim model: decision agents + probability resolution

Baseball at full physics fidelity (real ballflight, steering fielders,
frame-by-frame swing timing) is the dream, but it's brutal to tune to
realistic league aggregates and makes player ratings hard to interpret; a
pure outcome-roll engine ("dice vs dice") starves the pitch-level
spectator, strike-zone, and manager-interrupt experiences we've promised.
We decided on a hybrid: discrete AI decisions per pitch (pitch call with
type + intended location on the **Zone Grid**, batter swing/take from plate
discipline) resolved by attribute-vs-attribute probability into outcomes,
with the renderer interpolating trajectories from resolved data.

## Considered Options
- Full physics/agent simulation — deferred to a timeboxed **Physics Phase**
  spike (spec T-029) with an explicit go/no-go, rather than rejected; MVP
  keeps it possible (locations are first-class in events) but bets nothing
  on it.
- Pure stat/at-bat engine — rejected: incompatible with what makes this
  project watchable and manageable.
