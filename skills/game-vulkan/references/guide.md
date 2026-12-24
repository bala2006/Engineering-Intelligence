# Presentation occasionally reuses a busy semaphore

A renderer has two frame slots and three swapchain images. It indexes the render-finished semaphore by frame slot. The CPU waits for that slot's rendering fence before reusing it. The fence proves rendering completion but can leave presentation's wait on that semaphore outstanding.

## Follow a single primitive

Log the acquired image index, frame slot, render submission, signaled binary semaphore and presentation request. Look for a second signal before the previous presentation wait has been consumed. Resize and variable presentation delays help expose incorrect assumptions about image order.

One established scheme associates a render-finished semaphore with each swapchain image. Reacquire the same image and honor acquisition synchronization before signaling its semaphore again. Rebuild the mapping for a replacement swapchain and retire prior objects only when their users have finished. Where available, explicit presentation completion mechanisms can support other lifetime strategies.

## Confirm the fix

Vary frame-slot count independently of image count. Repeatedly resize, minimize and restore. Verify that skipped submissions cannot leave a reset fence permanently unsignaled. Require no semaphore reuse diagnostics and no stalled frame slots. A queue-wide idle wait may mask the symptom while damaging throughput.

## Distinguish reuse from visibility

Semaphore validation can be clean while a sampled image still contains stale data. Inspect the producing write, image layout, consuming stage and access masks for that subresource separately. Reassigning a presentation semaphore cannot fix an incomplete dependency between a compute write and a fragment read.

[Vulkan synchronization examples](https://docs.vulkan.org/guide/latest/synchronization_examples.html) · [Khronos swapchain semaphore reuse](https://docs.vulkan.org/guide/latest/swapchain_semaphore_reuse.html)
