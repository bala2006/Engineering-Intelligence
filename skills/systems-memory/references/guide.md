# Compress many images

A service accepts 4 MiB compressed inputs. A decoded 4096 by 4096 four-channel byte image occupies 64 MiB before padding. Two full intermediate buffers and the original can hold 192 MiB per task. Eight concurrent jobs may consume 1.5 GiB before allocator overhead.

Sketch buffer lifetimes on one line per phase. If resizing reads the original while producing a smaller destination, release the original once the reader finishes. If the codec supports incremental rows, compare tiled processing with the complexity of edge overlap and filter support. Count encoder queues and accelerator staging too.

Admit work by estimated decoded size, with explicit maximum dimensions and a safety margin. A fixed job count protects uniform batches but does little when image dimensions vary. If reusing buffers, discard exceptional oversized allocations after finishing.

Alternate a peak batch with thumbnails and cancelled work. Compare the live allocation histogram, resident high-water mark, idle retention and output checksums to the baseline. When checksums differ because of a changed filter order, evaluate image-error tolerances explicitly before accepting the saving.
