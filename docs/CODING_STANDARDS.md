# Coding Standards

**Status:** Language-specific implementation guidance

Repository-wide mandatory rules, naming conventions, directory layout, formatting defaults, testing policy, and Git workflow are defined in the root [RULES.md](../RULES.md). This document provides additional language-specific guidance and should be read together with those rules.

## 1. General

-   Prefer readable, explicit code over clever abstractions.
-   Keep changes small and buildable.
-   Use English for identifiers, comments, and technical API names.
-   Use Indonesian or English in explanatory documentation consistently;
    project-facing technical identifiers remain English.
-   Document invariants, ownership, safety requirements, and non-obvious
    trade-offs.
-   Do not add dependencies without a written rationale and
    license/platform review.

## 2. Rust

-   Use `rustfmt` formatting.
-   Avoid unnecessary `unsafe`; isolate unavoidable unsafe operations in
    small modules.
-   Every unsafe block should have a nearby `// SAFETY:` explanation
    describing the invariant that makes it valid.
-   Use typed errors at subsystem boundaries.
-   Avoid exposing raw Win32 or Vulkan handles to gameplay-facing code.
-   Keep FFI declarations in a low-level platform sys boundary.
-   Prefer explicit ownership and lifetimes for GPU resources.
-   Do not introduce an ECS or broad framework before a real requirement
    exists.

## 3. C and FFI

-   Keep the C ABI narrow and stable.
-   Use fixed-width integer types in shared structures.
-   Match C structures with Rust `#[repr(C)]` definitions.
-   Define ownership, null behavior, error reporting, and thread
    requirements for every exported function.
-   Avoid passing Rust-owned strings, vectors, or complex objects
    directly across the ABI.
-   Keep Win32-specific types inside the native platform boundary.

## 4. C++

-   C++ is for standalone development tools.
-   Do not call C++ code in the per-frame runtime path.
-   Prefer clear command-line interfaces and deterministic outputs for
    tools.
-   Use CMake for standalone tool builds.

## 5. Vulkan

-   Query capabilities before enabling extensions or features.
-   Check every Vulkan result that can fail.
-   Keep instance, device, surface, swapchain, command, and
    synchronization lifetimes explicit.
-   Never destroy a resource while submitted GPU work may still
    reference it.
-   Track acquired swapchain image index separately from frame-in-flight
    index.
-   Treat validation-layer errors in milestone tests as blockers until
    understood and resolved.

## 6. Git

-   Commit coherent, tested changes.
-   Do not commit generated build output, temporary probes, or generated
    SPIR-V unless a deliberate repository policy says otherwise.
-   Record architectural changes in `DECISIONS.md`.
