---
name: software-graphs
description: "Use when resolving graph dependencies, ordering builds, detecting cycles or choosing a shortest path algorithm."
metadata:
  domain: "software"
  triggers: "graph traversal|dependency graph|topological|shortest path|dijkstra|breadth first|depth first|cycle detection|pathfinding"
  requires: "software-algorithms"
  version: "1.0.0"
  reviewed: "2026-12-24"
---

# Choose a traversal and defend its assumptions

1. Define vertex identity, edge direction, cost domain and whether the graph changes during traversal. Draw a three-node example to verify whether an edge means requires or precedes.
2. Use a queue for minimum hop count with equal costs. Use a priority queue with relaxation for nonnegative weighted paths. Negative costs invalidate greedy finalization. Choose an algorithm with explicit negative-cycle handling if walks can repeat.
3. For prerequisites track unsatisfied counts or use ordered depth-first completion with separate visiting and completed states. Keep a parent or stack witness for unexpected cycles. Avoid recursion on unbounded depth.
4. Check isolated vertices, duplicate edges, self-loops, disconnected regions and equal-cost choices. Verify each edge against the produced order or reconstruct a path and recompute its cost independently.

[Worked decision and verification](references/guide.md)
