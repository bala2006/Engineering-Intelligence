# A late snapshot causes a second jump

The client has simulated commands 100 through 106. A snapshot confirms processing through 103 and includes the accepted jump from command 103. The client replays 103 through 106 and applies the jump twice.

## Inspect the acknowledgment convention

First confirm that the protocol uses an inclusive acknowledgment for contiguous processed commands. Under that rule, restore the full state after 103, remove commands through 103 and replay 104 through 106. Discard an older snapshot only when protocol ordering and world identity establish that it is obsolete. Handle sequence wrap using the project's documented comparison rule.

Even correct replay can duplicate particles, notifications or achievement changes. Link transient effects to an action identity. Reserve irreversible outcomes for authoritative confirmation. A brief position correction may be smoothed for presentation while the simulation uses the corrected state immediately.

## Rehearse history exhaustion

Duplicate the snapshot, reorder two acknowledgments and delay the next one beyond the client's retained history. Require one jump event, convergence to server position after outstanding input settles and a clearly recorded resynchronization when history is insufficient. Compare the cost of longer history against recovery frequency under the intended network conditions.

[Unreal Engine networked movement](https://dev.epicgames.com/documentation/en-us/unreal-engine/understanding-networked-movement-in-the-character-movement-component-for-unreal-engine)
