---
name: ai-inference
description: "Use when deploying a model, tuning inference latency, batching, quantization or memory-constrained serving."
metadata:
  domain: "ai"
  triggers: "ai inference|inference|model serving|quantization|onnx|llm|kv cache|batching|model deployment|time to first token"
  requires: "performance-profiling"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Optimize inference under a quality constraint

1. Pin model revision, tokenizer, input transformation, runtime, device placement, precision and decoding parameters. Establish a representative quality set with rare and long inputs. Validate outputs before comparing speed.
2. Measure load, queue delay, preprocessing, device copies, compute and postprocessing. For generation separate first output from subsequent token throughput. Record cache length, concurrency and peak reserved and live memory.
3. Compare smaller batches, shape grouping, lower precision and resident execution. Reject changes that violate quality or tail latency. Verify actual operator placement and conversion overhead in the deployed runtime using its [optimization guidance](https://onnxruntime.ai/docs/performance/model-optimizations/quantization.html).
4. Replay mixed sizes, cancellation and memory pressure. Keep a known-good artifact and preprocessing pair. If output changes, compare intermediate boundaries and restore precision selectively before replacing the model.

[Worked decision and verification](references/guide.md)
