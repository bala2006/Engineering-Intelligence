# Explain a blocked build

Consider targets A requiring B, B requiring C, C requiring B and D independent. A scheduler that stops after D may report all three remaining targets as cyclic. A is blocked by a cycle but is not part of it. That distinction directs the maintainer to the correct edit.

Normalize repeated declarations once. Build outgoing adjacency from prerequisite to dependent and count each dependent's prerequisites. Drain zero-count targets in deterministic order. A simple queue costs linear time in vertices and edges. A min-heap adds ordering cost but makes parallel planning output stable.

For leftovers, find strongly connected components. A component with multiple members or a self-loop is cyclic. Produce an actual edge path returning to its start within a component. List downstream blocked targets separately. If all work must be atomic, validate the entire plan before invoking any build step.

Test the four targets, then remove C's dependency on B and check that C precedes B precedes A. Permute declaration order and repeat with an empty graph and a chain longer than the runtime call stack.
