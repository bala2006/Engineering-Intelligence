# The scene vanishes after a thumbnail pass

A thumbnail renderer draws into a small offscreen framebuffer. The following main pass produces a tiny patch of valid scene color in one corner.

## Identify which state leaked

Read the active framebuffer, target dimensions, viewport, scissor enable and scissor rectangle immediately before the main draw. Compare a run without thumbnails. A correct full-size attachment with a thumbnail-sized viewport suggests incorrect viewport setup. A restricted clear region can instead implicate scissor or write masks. Change one value at a time to separate these cases.

Inspect whether a renderer state cache still believes the main viewport is active after a helper issued direct GL calls. Route mutations through the same owner or invalidate the affected cached entries. Set the viewport from the actual drawable pixel extent, accounting for a high-density window whose logical size differs.

## Compare repairs

Saving and restoring all touched state can contain an isolated third-party helper. An explicit pass setup is easier to audit for internal rendering with known requirements. Choose one ownership rule for this boundary.

Alternate thumbnail sizes and resize the main window. Check visible coverage at all corners, expected clipping within the thumbnail and identical output when the optional pass is skipped.

[OpenGL 4.6 core specification](https://registry.khronos.org/OpenGL/specs/gl/glspec46.core.pdf) · [Khronos vertex specification](https://www.khronos.org/opengl/wiki/Vertex_Specification)
