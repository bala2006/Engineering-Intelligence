# Walking blends smoothly but planted feet slide

A walk clip advances 1.2 meters per complete stride in 0.8 seconds, implying a nominal speed of 1.5 meters per second. The movement controller drives the character at 2.1 meters per second. Playing the clip at its original rate leaves the feet behind.

## Diagnose by interval

Measure each foot in world space from heel strike to toe-off on level ground. If drift accumulates through the entire contact, compare stride speed with actual controller displacement. If drift spikes only during transitions, inspect which leg each clip has planted during the blend. If it appears only on slopes, inspect target projection and pelvis compensation.

For this clip, a playback multiplier of 1.4 matches the simple speed ratio. Inspect the resulting cadence before adopting it. A faster locomotion clip may preserve a more natural rhythm. A foot lock can hide residual drift over short intervals but excessive correction stretches the leg.

## Recheck gameplay

Repeat at low, nominal and fast speeds. Interrupt with an immediate stop and a blocked move. Record maximum planted displacement, event counts and time from input to direction change. Confirm procedural correction never moves the collision body independently.

[Godot animation tree guidance](https://docs.godotengine.org/en/stable/tutorials/animation/animation_tree.html)
