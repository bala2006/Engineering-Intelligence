# Every second instance has the wrong tint

A scene uploads a per-instance array containing position, a scalar and a color. The first object renders correctly. Later objects alternate between plausible colors and unexpectedly bright values.

## Distinguish bad indexing from bad packing

First output the instance index using a known palette. If the palette repeats incorrectly, inspect instance offsets and the draw's starting instance. If the index is correct, write a distinct color for each record and expose it without lighting or tone mapping. Read the actual buffer bytes and compare reflected record stride with the host serializer.

For an illustrative mismatch, a shader expecting a 32-byte stride reads record 3 at byte 96. A host using 28 bytes writes it at byte 84. Padding the entire buffer tail cannot correct the 12-byte offset difference. Serialize individual records using explicit validated offsets or generate both layouts from one definition.

## Guard the boundary

Verify the first, second and final elements for several array lengths. Include a neighboring field with an unrelated sentinel to expose overlap. Assert offsets and stride during builds when reflection data is available. Compare all supported shader permutations before trading portability for tighter packing.

[Vulkan shader memory layout](https://docs.vulkan.org/guide/latest/shader_memory_layout.html)
