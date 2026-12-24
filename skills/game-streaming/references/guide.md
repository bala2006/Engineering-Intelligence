# A vehicle arrives before the road is ready

A test vehicle travels at 40 meters per second. The measured 99th-percentile time from cell request to usable collision is 1.8 seconds. At that speed the vehicle can cover 72 meters before the cell becomes ready. This gives an initial planning distance and leaves tail risk beyond the measured percentile.

## Separate lead time from pressure

Trace a missed cell. A late request suggests the prediction horizon is too short. An early request stalled behind distant texture uploads suggests a scheduling issue. An already loaded cell with absent collision suggests the readiness condition is wrong. Increasing every radius can worsen all three by saturating staging memory.

Test a forward-biased preload region with a smaller safety ring covering sudden reversals. Maintain a lightweight road proxy until the detailed mesh and required collision are ready. Use a deliberate loading transition for a teleport when prediction cannot provide sufficient lead.

## Measure the trade

Compare a straight route, a U-turn and rapid movement back and forth across a cell boundary. Track missed collision deadlines, proxy duration, request cancellations, peak simultaneous residency and total bytes read. Require a traversable surface throughout supported movement and bounded recovery for exceptional requests.

[Unreal Engine world partition](https://dev.epicgames.com/documentation/en-us/unreal-engine/world-partition-in-unreal-engine)
