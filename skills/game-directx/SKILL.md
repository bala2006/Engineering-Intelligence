---
name: game-directx
description: "Manage Direct3D 12 resource states and queue retirement. Use when DirectX rendering corrupts uploaded data, resource transitions disagree or CPU and GPU work contend."
metadata:
  domain: "game"
  triggers: "directx|directx 12|direct3d|direct3d 12|d3d12|dx12|resource barrier|descriptor heap|command allocator|d3d12 fence|directx renderer"
  requires: ""
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Trace a Direct3D 12 submission

1. Identify the Direct3D version, resource creation flags, queue types and barrier model. Use the matching API rules. For legacy D3D12 barriers, record state per affected subresource in actual execution order, including any valid promotion and decay.
2. Distinguish a usage transition, ordering of dependent unordered access and reuse of overlapping heap memory. Choose the matching barrier and check whether a separate queue dependency is required.
3. Follow CPU-visible resources independently. Associate upload ranges, dynamic descriptors and command allocators with completion values covering their last consumers. Recording or closing a command list alone cannot authorize reuse.
4. If multiple queues contribute, signal and wait on the correct timeline. Never compare unrelated fence values as if they belonged to a single sequence. Check queue-specific restrictions on transitions.
5. Enable the debug layer in a diagnostic run. Stress deferred completion, resizing and descriptor turnover. Inspect the first inconsistent resource history and rerun with normal scheduling after correction.

[Worked example and verification](references/guide.md)
