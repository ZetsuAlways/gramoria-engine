# Gramoria --- Project Brief

**Document status:** Initial baseline\
**Date:** 2026-12-07\
**Project type:** Custom 3D engine and Action RPG

## 1. Vision

Build a custom 3D game engine and develop an Action RPG on top of it.
The engine is the primary engineering product; the RPG is its first
substantial application.

The project must not depend on an existing game engine such as Unity,
Unreal Engine, Godot, Bevy, or Fyrox. Focused libraries,
operating-system APIs, graphics APIs, and asset-format libraries are
allowed.

## 2. Technical direction

-   **Runtime and game logic:** Rust.
-   **Graphics:** Vulkan directly through Rust `ash` bindings.
-   **Initial platform backend:** Native Win32 API implemented in C.
-   **Native development tools:** Standalone C++ applications, beginning
    with `assetc`.
-   **Shader language:** GLSL compiled to SPIR-V.
-   **Build systems:** Cargo for the Rust workspace, Cargo `cc` build
    dependency for native C, CMake for standalone C++ tools.
-   **Initial target:** Windows x64 using the currently selected
    GNU/UCRT64 toolchain.
-   **Graphics baseline:** Vulkan 1.1 is the proposed initial minimum;
    actual device and surface support must be queried.

## 3. Non-goals for the initial engine foundation

-   No existing game engine.
-   No `wgpu` renderer.
-   No SDL3/GLFW in the initial Win32 backend.
-   No C++ runtime in the per-frame engine path.
-   No premature custom GPU allocator, render graph, deferred renderer,
    ray tracing, or proprietary asset format.
-   No RPG gameplay implementation before the renderer can create a
    Win32 surface, select a compatible GPU, and present a deterministic
    frame.

## 4. Initial success condition

The first major engine foundation is considered stable when the
application can create a native window, process input/events, initialize
Vulkan, select a compatible physical device and graphics/presentation
queues, create a swapchain, and present a deterministic clear frame with
no Vulkan validation errors in the test path.

## 5. Working principles

1.  Implement in small, compilable milestones.
2.  Keep Rust/C/C++ ownership boundaries explicit.
3.  Inspect actual hardware and driver capabilities; never infer support
    from the installed SDK.
4.  Document decisions and evidence.
5.  Prefer correctness and testability over premature optimization.
6.  Treat the Git repository and its documentation as the project source
    of truth.
