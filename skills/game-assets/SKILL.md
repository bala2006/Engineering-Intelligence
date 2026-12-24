---
name: game-assets
description: "Validate a 3D asset from authoring to runtime. Use when geometry, skinning, materials, textures, coordinate conversion or level-of-detail imports differ from the source."
metadata:
  domain: "game"
  triggers: "3d pipeline|3d assets|asset pipeline|gltf|glb|fbx|blender|mesh import|3d model|texture import|mesh optimization|lod|skinning"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Prove each transformation in a 3D pipeline

1. Record source ownership, units, orientation, handedness, rest pose, transforms, material conventions and required extensions. Preserve an original asset and pin exporter, converter and importer versions.
2. Export a calibration mesh with asymmetric landmarks, known scale, UV orientation and contrasting material channels. Inspect it in an independent viewer and the target runtime. Locate the first transformation where the two disagree.
3. Convert coordinates at a documented boundary. Check winding, normals, tangent orientation, joint transforms and inverse bind matrices together. Decode color and data textures according to their channel semantics.
4. Validate indices, attribute counts, finite values, bounds, normalized influences and animation sampling. Compare the unoptimized asset before enabling compression, decimation, batching or generated levels of detail.
5. Reimport from a clean cache. Compare silhouettes and pose extremes, contact scale, material response, resident memory and upload time. Disable only the first faulty conversion and keep a regression asset small enough to inspect by hand.

[Worked example and verification](references/guide.md)
