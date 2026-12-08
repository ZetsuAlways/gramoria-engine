# Roadmap

**Status:** Initial plan. Actual progress and evidence are recorded in [Milestone Log](development/MILESTONE_LOG.md).

A milestone is complete only when its acceptance criteria have been met and evidence is recorded. A checked environment prerequisite does not imply that a later runtime behavior is verified.

## M0 — Development environment

**Goal:** Establish the Windows x64 development environment and a compiling Rust workspace.

Acceptance criteria:

- [x] Rust workspace exists and `cargo check --workspace` has been reported successful.
- [x] Active Rust target is `x86_64-pc-windows-gnu`.
- [x] UCRT64 GCC is available.
- [x] UCRT64 G++ is available and its version is recorded.
- [x] CMake and Git are available.
- [x] Vulkan SDK tools can enumerate the installed adapters.
- [x] A minimal Win32 C probe compiles and links with GCC.
- [x] Git repository and initial commit exist.
- [ ] Verify the Cargo `cc` build script selects the intended UCRT64 compiler.
- [ ] Verify device-level `VK_KHR_swapchain` and Win32 surface presentation support.
- [ ] Confirm runtime behavior of the minimal Win32 probe if not already visually observed.

**Status:** In progress. The remaining items are required before M0 can be accepted.

## M1 — Native Win32 platform

**Goal:** Create and control a Win32 window from Rust through a narrow C ABI.

Acceptance criteria:

- [ ] C backend creates and destroys a window.
- [ ] Rust safely owns an opaque platform-window handle.
- [ ] Message pump handles close, resize, focus, keyboard, and mouse events needed by the prototype.
- [ ] Event structure layout is verified across C and Rust.
- [ ] Main-thread and window lifetime rules are documented and enforced.
- [ ] Resize, minimize, and restore behavior is tested.
- [ ] No SDL3 or GLFW dependency is introduced.

## M2 — Vulkan instance and diagnostics

**Goal:** Initialize Vulkan through `ash`.

Implementation slices:

- **M2.1 — Loader discovery:** load the system Vulkan loader, enumerate its API version, global instance extensions, and layers, and report availability without creating an instance.
- **M2.2 — Instance and diagnostics:** create the Vulkan instance, enable required platform extensions, conditionally enable validation/debug-utils, and establish explicit destruction order.

Acceptance criteria:

- [x] Loader version and instance extensions/layers are enumerated (verified on Windows x64).
- [x] Required Win32 surface extensions are required and enabled during instance creation.
- [x] Validation layer and debug utils are enabled when available in development.
- [ ] Initialization failures produce useful diagnostics.
- [x] Instance and debug messenger lifetimes are explicit and teardown was verified on Windows x64.

## M3 — Surface and physical-device selection

**Status:** In progress. M3.1 is verified. M3.2 inventory has been run on the target machine; full workspace verification remains pending. M3.3 selection policy is implemented; source verification remains pending.

**Goal:** Connect the native window to Vulkan and select a device that can render and present.

Implementation slices:

- **M3.1 — Win32 surface:** create and own a Win32 surface from the safe platform window wrapper; enforce instance/window lifetime ordering.
- **M3.2 — Physical-device inventory:** enumerate device properties, driver/API versions, extensions, core features, queue families, and support for the concrete Win32 surface. The diagnostic was run on the target Windows machine.
- **M3.3 — Selection policy:** require Vulkan 1.1+, swapchain, graphics, present, and nonempty surface format/present-mode lists; prefer a shared graphics/present queue; expose deterministic automatic selection and explicit inventory-index selection for diagnostics.

Acceptance criteria:

- [x] Win32 surface creation succeeds (verified on Windows x64).
- [x] Physical devices and their API/driver versions are logged (M3.2 diagnostic run on Windows x64).
- [x] Required device extensions and core features are queried.
- [x] Graphics and surface-presentation queue support is verified for the reported adapters.
- [x] Surface formats, capabilities, and present modes are enumerated.
- [ ] Device-selection policy supports explicit adapter selection for debugging.

## M4 — Swapchain and deterministic presentation

**Goal:** Present a clear-only frame reliably.

Acceptance criteria:

- [ ] Logical device and queues are created.
- [ ] Swapchain and image views are created.
- [ ] Command resources and synchronization are correct.
- [ ] A deterministic clear-only frame is presented.
- [ ] Resize, minimize/restore, `VK_ERROR_OUT_OF_DATE_KHR`, and `VK_SUBOPTIMAL_KHR` are handled.
- [ ] The milestone test path has no unresolved Vulkan validation errors.

## M5 — Basic 3D renderer

**Order:** Triangle → depth-tested cube → textured mesh → camera and transforms.

Acceptance criteria:

- [ ] GLSL compiles to SPIR-V.
- [ ] A deterministic test scene renders.
- [ ] Depth testing and basic resource cleanup work.
- [ ] Renderer regression test or repeatable manual test is documented.

## M6 — Asset and scene foundation

**Goal:** Establish reliable asset identity, loading, validation, and scene ownership.

- [ ] Load one glTF 2.0/GLB model.
- [ ] Load its referenced textures.
- [ ] Define basic scene and resource ownership.
- [ ] Define stable asset identifiers and explicit asset references.
- [ ] Separate editable source assets from cooked/runtime assets.
- [ ] Add deterministic validation with actionable errors for malformed assets and missing references.
- [ ] Evaluate a game-definition data format only after authoring, schema, validation, and versioning needs are documented.
- [ ] Add asset validation/conversion tooling only when requirements are clear.

## M7 — Gameplay foundation

**Blocked until M4 is accepted.**

**Goal:** Build reusable gameplay systems that consume game-owned data definitions.

- [ ] Character movement.
- [ ] Camera control.
- [ ] Collision/physics integration.
- [ ] Interaction foundation.
- [ ] Establish game-side data schemas for an initial small set of definitions (for example item or enemy archetypes).
- [ ] Validate schema versions, required fields, value ranges, identifiers, and references before runtime use.
- [ ] Keep content values and tuning data out of engine-specific hard-coded branches.
- [ ] Keep complex behavior in Rust systems behind clear interfaces; use data to configure and compose those systems.

## M8 — RPG vertical slice

Build one compact playable segment to validate the engine architecture. Scope and acceptance criteria will be defined after M7.

## Change policy

Milestones may be split into smaller tasks. Do not mark a milestone complete merely because code exists; record the acceptance evidence and any remaining limitations.
