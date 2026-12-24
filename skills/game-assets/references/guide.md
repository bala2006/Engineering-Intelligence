# A mirrored prop loses its normal-map detail

A workshop scene contains a left bracket and a mirrored right bracket. Both silhouettes match the authoring tool, yet the right side appears dented where the left has a raised ridge.

## Test coordinate conversion independently

Use a calibration prop with one offset bolt and a labeled UV corner. Render geometric normals first. If the mirrored surface disappears under back-face culling, inspect winding and the determinant of the applied transform. If geometric lighting is correct, render tangent, bitangent and normal directions as colors and inspect the mirrored seam.

A handedness change can require a matching tangent-frame correction. Check the importer and shader contract before flipping an entire texture channel. A global channel inversion can repair half the scene while breaking the original bracket.

## Choose the correction boundary

Baking a reflection into vertices simplifies runtime transforms but may duplicate mesh data. Retaining instancing preserves memory when the renderer handles orientation consistently. Decide using actual instance counts and material behavior.

Validate both orientations with a rotating light, a flat normal texture and the original texture. Check silhouettes, face visibility, highlight direction and instance memory after an uncached import.

[Khronos glTF specification](https://registry.khronos.org/glTF/specs/2.0/glTF-2.0.html)
