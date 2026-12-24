# An upload ring wraps before the last draw finishes

A frame uploads matrices into a ring and submits several command lists. Under load, the CPU wraps to the beginning while an older draw still reads those bytes. The debug view shows plausible matrices belonging to another object.

## Separate synchronization from capacity

Attach an allocation ID, byte range and intended object to each upload. Log queue submissions and the fence value that follows the final consumer. When the allocator wants to reuse a range, check for intersection with outstanding ranges. Reclaim only completed ranges. If no contiguous range fits, wait for the earliest relevant completion or allocate bounded overflow storage.

Increasing ring size delays the failure when reuse lacks a completion proof. Waiting after every draw removes useful overlap. Size the ring from measured high-water use and retain a defined backpressure rule for unusual frames.

## Challenge the repaired allocator

Shrink the test ring, insert a slow GPU workload and alternate small and large allocations. Confirm zero live-range overlap, exact object-to-matrix identity and bounded memory. If corruption persists with distinct bytes, inspect descriptor reuse and root bindings separately. A correct buffer lifetime cannot repair a descriptor overwritten before execution.

## Record a retirement proof

For a range consumed on a copy queue and then reused by a graphics pass, determine exactly which resource each queue reads. A staging range used only by the copy can retire at copy completion. The destination buffer must remain available through the graphics read. Waiting for graphics on both may inflate staging pressure unnecessarily.

[D3D12 resource barriers](https://learn.microsoft.com/en-us/windows/win32/direct3d12/using-resource-barriers-to-synchronize-resource-states-in-direct3d-12) · [Fence-based resource management](https://learn.microsoft.com/en-us/windows/win32/direct3d12/fence-based-resource-management)
