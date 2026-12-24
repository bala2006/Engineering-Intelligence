# A single jump fires twice after a hitch

The simulation runs at 60 ticks per second. A 50 millisecond display interval can contain three simulation steps. Reading the same frame-level jump flag in every step may apply the impulse three times.

## Establish the schedule

Buffer input transitions with sequence numbers. For each step, consume pending edges assigned to that tick and maintain separate held-button state. If several frames render before the next step, retain the edges. Define an explicit rule for a press and release arriving together.

Keep the previous and current committed poses. When caught up, interpolate presentation using the remaining fraction of a tick. This smooths motion at the cost of some latency. A predicted local pose may reduce that latency but needs correction when prediction diverges. Keep cosmetic poses out of authoritative collision tests.

## Collect a deterministic comparison

Inject a jump before a zero-step frame and another before a three-step frame. Replay at 30, 60 and 144 render frames per second. Record consumed command IDs, grounded state, vertical impulse and tick time. Require one decision per edge and matching gameplay state at equivalent ticks. If ticks agree but the character jumps visually, inspect snapshot order and interpolation reset.

## Define the overloaded case

When backlog exceeds a per-frame step cap, the remaining accumulator may span multiple ticks. Using that raw ratio as an interpolation factor can extrapolate past the latest pose. Choose a defined presentation fallback until the simulation catches up, and expose backlog separately in diagnostics.

[Godot processing phases](https://docs.godotengine.org/en/stable/tutorials/scripting/idle_and_physics_processing.html)
