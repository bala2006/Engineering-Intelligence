---
name: game-physics
description: "Diagnose collision detection, contact resolution and unstable integration. Use when rigid bodies tunnel, stacks jitter, characters stick or behavior depends on frame rate."
metadata:
  domain: "game"
  triggers: "physics|collision detection|rigid body|rigidbody|physics engine|tunneling|tunnelling|physics simulation|contact solver|collider|collision response|continuous collision"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Locate the first incorrect physics decision

1. Build a minimal world with stated units, gravity, body shape, mass properties, starting pose, velocity and timestep. Draw collision geometry over the rendered mesh. Verify transforms and center of mass before tuning the solver.
2. Follow the interaction through broad-phase candidates, collision filtering, contact generation, constraint response and gameplay callbacks. Record the first missing or incorrect result. A visible overlap alone cannot identify the failing stage.
3. Compare displacement per step with the smallest relevant feature. Consider a swept query or continuous detection for sparse fast bodies. Use smaller substeps for broader integration errors and more solver work for unresolved constraints after contacts exist.
4. Give motion one authority. Check whether animation or gameplay overwrites the solved pose. Apply continuous forces and one-time impulses according to the engine's integration contract.
5. Reproduce at multiple render rates using equivalent simulation inputs. Measure missed crossings, penetration, resting drift and CPU cost. Restore ordinary scene settings after isolating the defect.

[Worked example and verification](references/guide.md)
