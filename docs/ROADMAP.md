# Roadmap

**Status:** Initial plan; milestone status is recorded in
`MILESTONE_LOG.md`.

## M0 --- Development environment

**Goal:** Establish a reproducible Windows x64 development environment
and a compiling Rust workspace.

Acceptance criteria: 
- [x] Rust workspace exists and `cargo check --workspace` succeeds. 
- [x] Active Rust target is `x86_64-pc-windows-gnu`. 
- [x] UCRT64 GCC is available. 
- [x] CMake and Git are available. 
- [x] Vulkan SDK tools can enumerate the installed adapters. 
- [x] UCRT64 G++ is available and its version is recorded. 
- [x] A minimal Win32 C probe compiles with GCC. 
- [ ]Confirm initial Git commit exists. 
- [ ] Verify the Cargo `cc` build script selects the intended UCRT64 compiler. 
- [ ] Verify Vulkan device-level swapchain and Win32 presentation support.

## M1 --- Native Win32 platform

**Goal:** Create and control a Win32 window from Rust through a narrow C
ABI.

Acceptance criteria: - \[ \] C backend creates and destroys a window. -
\[ \] Rust can own/use an opaque platform-window handle safely. - \[ \]
Message pump handles close, resize, focus, keyboard, and mouse events
needed by the first prototype. - \[ \] Event structure layout is
verified across C and Rust. - \[ \] Main-thread and window lifetime
rules are documented. - \[ \] Window resize/minimize/restore behavior is
tested. - \[ \] No SDL3 or GLFW dependency is introduced.

## M2 --- Vulkan instance and diagnostics

**Goal:** Initialize Vulkan through `ash`.

Acceptance criteria: - \[ \] Loader version and instance
extensions/layers are enumerated. - \[ \] Required Win32 surface
extensions are enabled. - \[ \] Validation layer and debug utils are
enabled when available in development. - \[ \] Initialization failures
produce useful diagnostics. - \[ \] Instance and debug messenger
lifetimes are explicit.

## M3 --- Surface and physical-device selection

**Goal:** Connect the native window to Vulkan and select a device that
can render and present.

Acceptance criteria: - \[ \] Win32 surface creation succeeds. - \[ \]
Physical devices and their API/driver versions are logged. - \[ \]
Required device extensions and features are queried. - \[ \] Graphics
and surface-presentation queue support is verified. - \[ \] Surface
formats, capabilities, and present modes are enumerated. - \[ \]
Device-selection policy supports explicit adapter selection for
debugging.

## M4 --- Swapchain and deterministic presentation

**Goal:** Present a clear-only frame reliably.

Acceptance criteria: - \[ \] Logical device and queues are created. - \[
\] Swapchain and image views are created. - \[ \] Command resources and
synchronization are correct. - \[ \] Clear-only frame is presented. - \[
\] Resize, minimize/restore, `VK_ERROR_OUT_OF_DATE_KHR`, and
`VK_SUBOPTIMAL_KHR` are handled. - \[ \] Validation errors are treated
as blockers for the milestone test path.

## M5 --- Basic 3D renderer

Order: 1. Triangle. 2. Depth-tested cube. 3. Textured mesh. 4. Camera
and transforms.

Acceptance criteria: - \[ \] GLSL compiles to SPIR-V. - \[ \] A
deterministic test scene renders. - \[ \] Depth testing and basic
resource cleanup work. - \[ \] Renderer regression test or repeatable
manual test is documented.

## M6 --- Asset and scene foundation

-   [ ] Load one glTF 2.0/GLB model.
-   [ ] Load its textures.
-   [ ] Define basic scene/resource ownership.
-   [ ] Add asset validation and conversion tooling only when
    requirements are clear.

## M7 --- Gameplay foundation

Blocked until M4 is accepted.

-   [ ] Character movement.
-   [ ] Camera control.
-   [ ] Collision/physics integration.
-   [ ] Interaction foundation.

## M8 --- RPG vertical slice

Build one compact playable segment to validate the engine architecture.
Scope and acceptance criteria will be defined after M7.

## Change policy

A milestone may be split into smaller tasks. A milestone is not complete
merely because code exists; its acceptance criteria and test evidence
must be recorded.
