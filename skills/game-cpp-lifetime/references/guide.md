# The render queue borrows an actor transform

A worker appends actors to a contiguous container. A render command stores a pointer to a transform inside it. Growing the container can relocate elements before the renderer reads the transform, even when the actor is still logically alive.

## Compare two repairs

A snapshot copies the transform into frame-owned command memory. This costs bandwidth but precisely represents the pose selected for that frame. A generation-checked handle can resolve the latest transform later. It requires synchronized lookup, a defined missing-actor policy and a guarantee that the resolved object stays alive through use. Reserving more capacity only changes when relocation occurs.

Choose the snapshot when rendering a committed world view. Ensure the command arena survives the consumer. If GPU work reads from its storage, tie recycling to a completion signal covering that final read.

## Make lifetime errors observable

Pause the consumer, enqueue commands, force repeated growth, remove the original actor and reuse its slot. Resume the consumer. Compare the captured matrix with the intended frame pose and inspect lifetime diagnostics. Repeat world loads until the deferred retirement queue drains. A stable peak with a growing post-drain live count warrants a separate leak investigation.

[C++ draft on object lifetime](https://eel.is/c++draft/basic.life)
