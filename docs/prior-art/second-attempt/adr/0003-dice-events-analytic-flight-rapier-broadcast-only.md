# Dice decide events; analytic flight in the Sim; Rapier only in the Broadcast

The Sim resolves each baseball event with seeded RNG over Attributes and the Rulebook, then computes ball flight with a deterministic fixed-step analytic model (Magnus + drag) recorded into the Game Record; the Broadcast re-plays that record and uses Rapier only where determinism is irrelevant (contact staging, flourishes). Chosen because the failure criterion is *distribution sanity* — dice calibrate directly against Statcast-shaped targets, and the determinism spine stays light.

Considered Options: **Rapier inside the Sim** — richer emergent contact, bit-exact determinism supported (`enhanced-determinism`), but a solver becomes load-bearing for every replay ever made, bulk-sim throughput suffers, and Rapier rides into any browser replay client. Kept open behind the identical Game Record contract; revisit triggers (Broadcast staging around the record instead of obeying it; emergent contact wanted as gameplay; bulk-sim throughput questions) and a distinct later spike are in `docs/design/2026-12-12-watchable-game-wedge.md`. **Full emergent physics** — rejected: outcome distributions would be emergent and uncalibratable, fighting the anti-goal head-on.

Verified by: the wedge spike (identical seeded conditions through both paths — bit-reproducibility, cost, feel) before scaffolding hardens.
