# An import queue keeps a name after the input buffer is reused

A parser reads records into a reusable string buffer. Most names need only whitespace trimming. A few contain escapes that require a new string. An immediate validator examines every name, while a background writer retains only accepted records.

## Compare three ownership boundaries

| Representation | Appropriate use | Cost or constraint |
| --- | --- | --- |
| Borrowed string slice | Unchanged input consumed immediately | Depends on the source buffer |
| Owned string | Independent queue item | May allocate for rejected records |
| `Cow<'a, str>` | Borrow unchanged names and own transformed names | Adds a lifetime to the parser interface |

For a hot parser with many rejected records, validate the borrowed-or-owned value first. Call `into_owned()` only when enqueuing an accepted name. This moves an already owned string and copies a borrowed value when independence is required. If nearly every record enters the queue, returning an owned string directly can be simpler.

## Check the rejected alternative

Changing the return lifetime to `'static` cannot make a reused buffer permanent. Demonstrate the boundary with a consumer that clears the input immediately after successful enqueue. Read the queued name after processing a much larger record. Verify exact contents, malformed escape errors and no queued item for rejected input. Compare allocation counts across realistic acceptance rates before retaining the extra interface complexity.

[Rust lifetime relationships](https://doc.rust-lang.org/book/ch10-03-lifetime-syntax.html) · [Rust clone-on-write semantics](https://doc.rust-lang.org/std/borrow/enum.Cow.html)
