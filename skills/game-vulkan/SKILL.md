---
name: game-vulkan
description: "Trace Vulkan synchronization, layout transitions and presentation lifetimes. Use when images flicker, validation flags hazards or swapchain recreation stalls."
metadata:
  domain: "game"
  triggers: "vulkan|vkqueuepresentkhr|vulkan validation|vulkan synchronization|swapchain|swap chain|image layout|vkcmddraw|timeline semaphore|vkqueuesubmit|vulkan renderer"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Prove each Vulkan resource dependency

1. Record the API version, enabled features, queue families, sharing mode and validation configuration. Choose a single failing image subresource or buffer range. List each producer and consumer with stage, access, layout and submission.
2. Classify the hazard. A read following a write needs the written values made available and visible. A write following a read needs execution ordering. Handle layout changes and exclusive queue-family ownership separately where required.
3. For a single queue, locate the precise dependency and appropriate barrier scope. Across queues, verify signal and wait ordering, stage coverage and any ownership transfer. Match examples to the synchronization API enabled in the application.
4. Separate frame-slot reuse from swapchain-image reuse. Prove the last use of each command pool, descriptor, temporary allocation and presentation semaphore. Audit early returns during acquisition and resize.
5. Run synchronization validation where supported, then repeat on hardware without diagnostic serialization. Compare image contents, warnings, blocked time and frame cadence. Remove broad waits after isolating the missing dependency.

[Worked example and verification](references/guide.md)
