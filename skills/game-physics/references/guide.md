# A projectile crosses a thin wall

A projectile moves at 24 meters per second. At 60 simulation steps per second its center advances 0.4 meters per step. A wall is 0.12 meters thick. With a sufficiently small projectile, endpoint overlap tests can miss the crossing entirely.

## Pick the least expensive correct query

Record both poses and verify that the collision layers permit contact. Sweep the projectile shape along the displacement in a diagnostic world. A ray is cheaper for an intentionally point-like projectile but can miss a grazing hit that depends on radius. For a bouncing projectile with several possible impacts, use the engine's documented continuous contact behavior or explicitly resolve the remaining time with a bounded impact loop.

If contacts are already generated but the projectile passes through, inspect sensor flags, response settings and subsequent pose writes. More detection work cannot repair disabled response.

## Exercise boundary cases

Vary the starting offset across one full step, then repeat at glancing angles and near adjacent walls. Count expected intersections, actual first hits, duplicate damage events and maximum physics step duration. Require the intended nearest valid hit and one gameplay effect per resolved impact.

## Bound the experiment

Holding the timestep constant while shrinking the collider distinguishes geometry error from cadence sensitivity. Holding the geometry constant while varying substeps tests the integration hypothesis. Changing both together can produce an apparent fix without revealing which condition protected against crossing.

[Box2D simulation guidance](https://box2d.org/documentation/md_simulation.html)
