---
name: software-cpp
description: "Define C++ value semantics, resource ownership and exception guarantees. Use when moves, copies, views, templates or automatic cleanup affect a public interface."
metadata:
  domain: "software"
  triggers: "c++|cpp|cxx|std::string_view|std::unique_ptr|raii|move semantics|rule of five|rule of zero|copy constructor|move constructor|exception safety|c++ templates|c++ lifetime"
  requires: ""
  version: "1.1.0"
  reviewed: "2026-12-24"
---

# Make C++ object invariants survive every operation

1. Identify the language standard, compiler flags, library boundaries and intended ownership. Write the object invariant before inspecting constructors. Mark which members own resources and which pointers, references, iterators or views borrow them.
2. Prefer member types whose default construction, transfer and cleanup already express the invariant. For unique resources, disable copying or define an explicit independent copy. Check whether memberwise move leaves internal references pointing to the original object.
3. Document the validity period of every borrowed result. Check temporary arguments, mutation, container relocation and destruction. Return an owned result when callers must retain it independently.
4. Choose the failure guarantee per operation. For an unchanged-on-failure promise, prepare replacement state before a verified nonthrowing commit. Acquire each resource into an automatic owner before the next operation can fail. Mark moves nonthrowing only when supported by all required operations.
5. Test copies, moves, reassignment, relocation and injected construction failures. Run the project's diagnostic and optimized configurations. Use lifetime diagnostics where available and verify values explicitly because invalid ownership can still reference live memory.

For a throwing non-delegating constructor, trace completed subobjects in reverse construction order. The incomplete object's destructor cannot perform cleanup.

[Worked example and verification](references/guide.md)
