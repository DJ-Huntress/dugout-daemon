# Bevy as the Broadcast platform

The Broadcast needs a 3D engine that iterates fast on *motion feel* and shares one language and build with the headless Sim. We chose Bevy (MIT, pure-Rust ECS) over engine bridges (Godot, Unity) and renderer libraries; `bevy_rapier3d` gives the Broadcast-side Rapier staging without the Sim ever depending on either.

Consequences: the Sim crate must stay free of Bevy/physics dependencies — the Game Record is the only channel between them; Bevy's fast-moving releases get pinned per the supply-chain policy rather than tracked.

Verified by: eyes-on watch sign-off (wedge acceptance criterion); Sim crate dependency audit in CI once scaffolding exists.
