---
name: game-shaders
description: "Verify shader inputs, material math and CPU-to-GPU layouts. Use when shading changes across backends, uniforms appear scrambled or lighting looks incorrect."
metadata:
  domain: "game"
  triggers: "shader|shaders|shader debugging|hlsl|spir-v|spirv|shader compiler|uniform buffer|material shader|normal mapping|pbr|lighting shader"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Isolate a shader defect with observable intermediates

1. Capture the exact compiled variant, target backend, compiler options and bound inputs. Work on one pixel or vertex in a controlled scene. Establish the expected coordinate space, unit, color encoding and numerical range for each intermediate.
2. Replace the final output with a constant. If that fails, inspect pipeline and target state first. Otherwise expose progressively later quantities such as UV, normal, material value, direct contribution and tone-mapped result.
3. Compare reflected bindings, member offsets, array strides, matrix orientation and storage layout with host writes. Use unmistakably different sentinel values. Check the enabled layout features before relying on a tighter packing rule.
4. Test zero-length vectors, roughness extremes, mirrored UVs, nonuniform scale and out-of-range sampling. Correct the violated precondition at its source before adding clamps that hide invalid data.
5. Restore the intended program. Compare linear-space reference values with documented tolerances across required backends. Profile the optimized production variant separately from diagnostic instrumentation.

[Worked example and verification](references/guide.md)
