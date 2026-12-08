# Architecture Decision Records

**Status:** Initial decision index\
**Date:** 2026-12-07

This file is the concise decision register. Significant changes should
receive a dedicated ADR document or a dated entry with context,
decision, consequences, and status.

## Accepted decisions

### ADR-001 --- Rust as the primary runtime language

**Status:** Accepted

Rust owns the engine runtime, renderer orchestration, scene/runtime
systems, asset runtime, and gameplay. This keeps the primary runtime
ownership coherent.

### ADR-002 --- Direct Vulkan instead of `wgpu`

**Status:** Accepted

Use Vulkan directly because the project intentionally targets explicit
low-level graphics programming. Do not introduce `wgpu`.

### ADR-003 --- `ash` for Rust Vulkan bindings

**Status:** Accepted

Use `ash` as the Rust binding layer. It is not a game engine and does
not replace the project's renderer architecture.

### ADR-004 --- Native Win32 backend in C

**Status:** Accepted

The initial Windows window and event backend uses Win32 APIs in C. Do
not use SDL3 or GLFW for the initial backend. Expose a narrow C ABI to
Rust.

### ADR-005 --- C++ only for standalone native tools

**Status:** Accepted

C++ is used for standalone tools such as the planned `assetc`. It must
not enter the per-frame runtime path without a separate ADR.

### ADR-006 --- Vulkan 1.1 initial baseline

**Status:** Proposed; validate with prototype

Vulkan 1.1 is the proposed minimum runtime baseline. The installed SDK
version does not prove device support. Query actual physical-device API
versions, extensions, features, queues, and surface support.

### ADR-007 --- Modular monolith first

**Status:** Accepted

Keep the initial engine as a modular monolith. Split crates or processes
only when a concrete boundary justifies the added complexity.

### ADR-008 --- Configurable GPU selection

**Status:** Accepted

Do not assume the first enumerated GPU is preferred. Use a configurable
selection policy and allow explicit adapter selection for hybrid-GPU
debugging.

### ADR-009 --- Defer general-purpose GPU allocator

**Status:** Accepted

Start with explicit allocations and correct resource lifetime. Add
suballocation only when profiling demonstrates a need.

### ADR-010 --- Keep C++ out of runtime frame path

**Status:** Accepted

Standalone C++ tools communicate through files or explicitly designed
interfaces; they are not called as part of each rendered frame.

### ADR-011 --- Modular engine and data-driven game content

**Status:** Accepted

Keep the engine as a modular monolith with cohesive modules and
explicit interfaces. Do not create additional crates, processes, or
plugin systems without a concrete ownership, testing, build, or
deployment justification.

Keep engine capabilities independent of RPG-specific game rules and
schemas. The game layer may depend on engine APIs, but the engine must
not depend on game content or semantics.

Represent RPG content and tunable rules as versioned, validated data
where practical. Reusable runtime behavior remains implemented in Rust;
game-specific definitions and schemas remain in the game layer. Separate
editable source data from cooked/runtime data and use stable identifiers
and explicit references.

The initial game-definition data format is intentionally undecided.
Evaluate formats only after authoring, validation, versioning,
migration, and runtime requirements are understood. Data-driven design
does not require every behavior to be configuration; complex behavior
may remain code behind clear interfaces.

### ADR-012 --- Dynamically load the Vulkan loader

**Status:** Accepted

Use Ash's `loaded` feature and `Entry::load()` for the initial runtime.
A machine without a usable Vulkan loader must receive a normal,
actionable initialization error rather than failing at the operating
system's loader-link stage.

This avoids requiring the Vulkan SDK import library for the initial
Windows GNU link. The trade-off is that loader availability is
discovered at runtime and the `Entry` owner must outlive every instance
and dispatch object created from it. Compile-time linkage through
`Entry::linked()` remains a possible future choice if deployment
requirements justify it.

## Decision change process

1.  State the problem and constraints.
2.  List realistic alternatives.
3.  Explain trade-offs and platform/build implications.
4.  Record the chosen option and consequences.
5.  Mark the previous decision as superseded rather than silently
    deleting history.
