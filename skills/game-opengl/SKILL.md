---
name: game-opengl
description: "Reconstruct OpenGL draw state and program interfaces. Use when a pass goes blank, a shader fails or rendering depends on the order of unrelated draws."
metadata:
  domain: "game"
  triggers: "opengl|open gl|glsl|opengl es|vao|framebuffer object|gldrawelements|glbindvertexarray|opengl renderer|gl shader"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Reconstruct the state consumed by one OpenGL draw

1. Capture the context version, profile, thread and available extensions. Match the specification to desktop GL or ES. Record compile and link diagnostics before investigating pixel output.
2. Check the active target, attachment completeness, draw buffers, viewport, scissor and write masks. Clear to a known color and verify the correct target reaches the display.
3. Draw known clip-space geometry with constant color. If absent, inspect vertex array state, index type and byte offset, attribute formats, winding, depth and stencil. Verify the bindings actually used by the active program.
4. Restore uniforms, transforms, textures and samplers one dependency at a time. For output that changes with pass order, diff state immediately before the draw and assign each changed value to its owning pass.
5. Reorder independent passes, resize and recreate resources. Require identical intended pixels and clean diagnostics. Prefer a documented pass entry contract over resetting every state value globally after each draw.

[Worked example and verification](references/guide.md)
