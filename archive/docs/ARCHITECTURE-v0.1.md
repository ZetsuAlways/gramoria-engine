# Custom 3D Engine & Action RPG — Architecture v0.1

**Status:** Initial architecture baseline  
**Date:** 2026-12-07  
**Initial target:** Windows x64  
**Languages:** Rust, C, C++  
**Graphics API:** Vulkan directly through `ash`

## 1. Project goal

Build a custom 3D game engine and develop an Action RPG on top of it. The project will not use a ready-made game engine. Low-level APIs and focused libraries are allowed where they provide OS, GPU, file-format, or tooling access rather than a complete engine.

The engine is a modular monolith initially. Split into separate processes or plugins only when a concrete technical need appears.

## 2. Architecture decisions

| ID | Decision | Status | Reason |
|---|---|---|---|
| ADR-001 | Rust is the primary runtime language | Accepted | Engine orchestration, systems, asset runtime, scene, and gameplay have one primary implementation language. |
| ADR-002 | Use Vulkan directly | Accepted | Explicit graphics API and direct control of GPU resources and synchronization. |
| ADR-003 | Use `ash` as Rust Vulkan bindings | Accepted | Thin Rust interface to Vulkan; it does not provide a renderer or game engine. |
| ADR-004 | Implement the initial Windows platform backend in C using Win32 | Accepted | Learn and control the native window/event boundary without SDL. |
| ADR-005 | Use C++ for standalone native development tools | Accepted | Asset compiler and inspection/packaging utilities can use C++ without putting a second runtime architecture in the game. |
| ADR-006 | Vulkan 1.1 is the runtime baseline | Proposed | Conservative feature baseline; 1.2/1.3/1.4 capabilities are optional and queried at runtime. |
| ADR-007 | Use a modular monolith | Accepted | Keeps compile, debugging, and ownership manageable while engine modules are still changing. |
| ADR-008 | Use an engine-owned packaged asset format after the first importer works | Proposed | Separate source asset formats from runtime loading and packaging. |
| ADR-009 | Do not create a custom general-purpose allocator before profiling | Accepted | Avoid premature complexity; first implement correct Vulkan resource lifetime and basic allocations. |

## 3. Language responsibilities

### Rust — engine runtime

- Engine lifecycle and main loop.
- Safe platform wrapper over the C ABI.
- Vulkan renderer using `ash`.
- GPU resource ownership wrappers and renderer orchestration.
- Scene transforms, camera, entity/component systems, and resource handles.
- Runtime asset loading and caching.
- Animation, collision/physics orchestration, audio orchestration, and gameplay.

### C — native platform backend

Initial Windows implementation uses Win32 directly:

- Window creation and destruction.
- Win32 message pump.
- Window resize/close/focus events.
- Initial keyboard and mouse events.
- Export `HWND` and `HINSTANCE` as opaque handles for Rust to create a Vulkan Win32 surface.

The C API is deliberately narrow. Rust owns the high-level lifetime and exposes safe methods to the rest of the engine. No gameplay module calls Win32 directly.

### C++ — standalone development tools

Initial responsibility is `assetc`, a command-line asset compiler/validator/packer. It is not a second game runtime and is not called every frame. C++ runtime integrations may be added later only for a demonstrated need and must cross a documented C ABI boundary.

## 4. System boundaries

```text
Game layer (Rust)
  Character / Combat / Skills / Items / Quests / World / UI
                  |
Engine runtime (Rust)
  Core / Scene / ECS / Assets / Animation / Physics / Audio
                  |
       +----------+-----------+
       |                      |
Platform wrapper (Rust)   Vulkan renderer (Rust + ash)
       |                      |
Native platform (C)       Vulkan loader + GPU driver
  Win32 / HWND / events   Vulkan device / queues / images

Offline tools (C++): assetc -> validates, converts and packages assets
```

## 5. Initial repository layout

```text
custom-engine-rpg/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── README.md
├── .gitignore
├── crates/
│   ├── engine-core/
│   ├── engine-platform-sys/
│   │   ├── build.rs
│   │   └── src/
│   ├── engine-platform/
│   ├── engine-render-vulkan/
│   │   └── src/
│   │       ├── instance/
│   │       ├── device/
│   │       ├── surface/
│   │       ├── swapchain/
│   │       ├── memory/
│   │       ├── resources/
│   │       ├── pipeline/
│   │       ├── commands/
│   │       ├── sync/
│   │       └── frame/
│   ├── engine-assets/
│   ├── engine-scene/
│   └── game/
├── native/
│   └── platform/
│       └── win32/
│           ├── platform_win32.c
│           └── platform_win32.h
├── tools/
│   └── assetc/
│       ├── CMakeLists.txt
│       └── src/
├── shaders/
│   ├── source/
│   └── generated/       # generated SPIR-V; normally gitignored
├── assets/
│   ├── source/
│   └── cooked/           # generated engine-ready assets
└── docs/
    ├── PROJECT_BRIEF.md
    ├── ARCHITECTURE.md
    ├── ROADMAP.md
    ├── DECISIONS.md
    └── BUILD_AND_TEST.md
```

The initial package layout can be adjusted after the first compiling workspace. Do not create empty crates solely to make the tree look complete.

## 6. Platform and FFI design

The initial platform API should be small and opaque. Proposed C functions:

```c
typedef struct PlatformWindow PlatformWindow;

PlatformWindow* platform_window_create(uint32_t width,
                                       uint32_t height,
                                       const char* title);
uint32_t platform_poll_events(PlatformWindow* window,
                              PlatformEvent* events,
                              uint32_t capacity);
void* platform_get_hwnd(PlatformWindow* window);
void* platform_get_hinstance(PlatformWindow* window);
void platform_window_destroy(PlatformWindow* window);
```

This is an interface sketch, not final ABI. Before implementation, define:

- `PlatformEvent` with `#[repr(C)]`-compatible fixed-width fields.
- UTF-8/UTF-16 title conversion and error reporting.
- Event queue overflow behavior.
- Thread ownership of the window and message pump.
- Clear ownership: the C side owns its internal window state; Rust owns the opaque handle lifetime.
- Null checks and explicit error codes.

Compile the C source from `engine-platform-sys/build.rs` with the Rust `cc` build dependency. Keep C++ `assetc` as a standalone CMake target. Do not add C++ FFI to the frame loop.

## 7. Vulkan renderer baseline

### Runtime API policy

- Request Vulkan 1.1 as the initial engine baseline.
- Query the loader version and every physical device's API version.
- Query required features and extensions before selecting a device.
- Treat Vulkan 1.2/1.3/1.4 functionality as optional capabilities.
- Do not assume support for dynamic rendering, synchronization2, timeline semaphores, descriptor indexing, or ray tracing.
- If no physical device can render and present to the initial surface, show a clear diagnostic and stop. No silent fallback to another graphics API in v0.1.

### Initial extensions and layers

- Instance/platform: `VK_KHR_surface`, `VK_KHR_win32_surface`.
- Development diagnostics: `VK_EXT_debug_utils` and `VK_LAYER_KHRONOS_validation` when available.
- Device presentation: `VK_KHR_swapchain`.

Validation layers are development diagnostics, not a shipping performance dependency. Log all validation messages with severity and object information where available.

### Physical device selection

For every physical device, collect:

- Name, vendor/device IDs, device type, driver version, and Vulkan API version.
- Queue families and graphics/presentation support.
- Required device extensions, especially swapchain.
- Required core features and optional capabilities.
- Surface formats, present modes, and surface capabilities.
- Device-local and host-visible memory heap information.

Reject devices that fail mandatory requirements. Rank remaining devices by configurable preference, but allow explicit selection for hybrid-GPU laptops. Never assume the first enumerated device is the best one.

### Initialization sequence

1. Load Vulkan loader dynamically through `ash`.
2. Query loader/API version.
3. Create Vulkan instance with required platform extensions.
4. Enable debug utils and validation layer in development builds when installed.
5. Create the Win32 surface from the native window handles.
6. Enumerate and evaluate physical devices.
7. Create logical device and required queues.
8. Create swapchain and image views.
9. Create depth resources and the first render pass/framebuffer path.
10. Create shader modules, pipeline layout, and graphics pipeline.
11. Create command pool/buffers and synchronization objects.
12. Render and present frames.

### First renderer path

Use a deliberately simple rasterization pipeline:

- Vertex buffer and index buffer.
- Vertex shader and fragment shader.
- One graphics pipeline.
- One color attachment and depth attachment.
- One swapchain.
- Two frames in flight after the one-frame path works.
- Basic image layout transitions and explicit synchronization.

Start with a clear-only frame, then a triangle, then a depth-tested cube, then a textured mesh. Do not start with PBR, cascaded shadows, deferred rendering, render graphs, or asynchronous compute.

### Swapchain and frame safety

- Handle resize, minimized windows, `OUT_OF_DATE`, and `SUBOPTIMAL` results.
- Do not create a swapchain with zero width or height.
- Track frame-in-flight index separately from acquired swapchain-image index.
- Reuse synchronization objects only after their previous GPU/presentation use is complete.
- Keep the Win32 message pump responsive on the window-owning thread.
- Destroy swapchain-dependent resources before destroying the swapchain; destroy the Vulkan surface before destroying the native window; destroy device resources before the logical device and instance.

## 8. Shader and asset pipeline

### Shaders

- Author shaders in GLSL.
- Compile to SPIR-V with `glslc` or an equivalent compiler from the installed Vulkan SDK.
- Validate generated SPIR-V during development.
- Store shader source in `shaders/source`; treat `shaders/generated` as build output.
- Target the chosen Vulkan baseline, not the newest SDK version by default.

### Assets

Initial source formats:

- 3D models/scenes: glTF 2.0 / GLB.
- Textures: PNG initially; expand formats after profiling and pipeline needs.
- Audio: WAV for initial tests; choose compressed runtime formats later.

Proposed pipeline:

```text
Source assets -> assetc (C++) -> validation/conversion -> cooked assets -> Rust runtime loader
```

Do not design a complicated proprietary format before the first model loads. Start by importing one GLB and its referenced textures. Then define an engine-owned cooked format with explicit versioning, alignment, endianness, and validation rules.

## 9. Runtime module responsibilities

- `engine-core`: application lifecycle, time, diagnostics, IDs, shared types.
- `engine-platform-sys`: minimal C ABI and compiled native platform code.
- `engine-platform`: safe Rust platform interface and event translation.
- `engine-render-vulkan`: Vulkan instance/device/resources/pipelines/frame execution.
- `engine-assets`: source import at development time, cooked asset loading and cache at runtime.
- `engine-scene`: transforms, cameras, scene hierarchy and renderable references.
- `game`: actual RPG rules and content; must not own Vulkan handles directly.

Potential later modules: `engine-ecs`, `engine-animation`, `engine-physics`, `engine-audio`, `engine-ui`, `engine-editor`. Add them when the first working application needs them.

## 10. Dependency policy

Initial candidates:

| Dependency | Purpose | Policy |
|---|---|---|
| `ash` | Direct Vulkan bindings | Required for Vulkan renderer |
| `cc` | Compile native C during Cargo build | Build dependency of platform sys crate |
| `glam` | Vector/matrix/quaternion math | Hide behind engine math-facing APIs where practical |
| `tracing` | Structured diagnostics | Use consistently |
| `thiserror` | Typed library errors | Use in engine crates |
| `bytemuck` | Explicitly safe byte representation for GPU data | Use only for types satisfying its guarantees |
| `gltf` | Initial glTF parsing/import | Evaluate at asset milestone |
| `image` | Initial texture decoding | Evaluate at asset milestone |
| CMake | Build standalone C++ tools | Toolchain dependency, not runtime dependency |

Every additional dependency needs a short record of purpose, license, platform support, build implications, and whether it introduces an engine-level abstraction.

## 11. Memory and resource lifetime strategy

- First milestone: correctness before allocator sophistication.
- Start with explicit Vulkan allocations for a very small number of buffers/images.
- Centralize GPU resource creation/destruction behind typed Rust wrappers.
- Track which queue submissions use each resource.
- Add suballocation after real resource counts and allocation costs are measurable.
- Do not write a custom global CPU allocator before profiling shows a need.
- Never free/destroy a resource while submitted GPU work may still reference it.

## 12. Testing and diagnostics

Development build:

- Enable `VK_LAYER_KHRONOS_validation` when installed.
- Enable `VK_EXT_debug_utils` when available.
- Treat validation errors as blockers for milestone acceptance.
- Log selected GPU, driver/API versions, queue families, required extensions, and surface capabilities.
- Unit-test platform event translation and asset metadata parsing.
- Keep a deterministic triangle/cube scene for renderer regression tests.

Initial GPU compatibility gate:

1. Vulkan loader can be loaded.
2. At least one physical device is enumerated.
3. A device meets the minimum API and feature requirements.
4. Graphics and presentation queues are available.
5. Required swapchain extension and surface formats/present modes are available.
6. Surface and swapchain creation succeed.
7. Clear-only rendering and triangle presentation succeed.
8. No validation errors occur in the test path.

## 13. Milestones and acceptance criteria

### M0 — Toolchain and repository

- Cargo workspace compiles.
- MSVC x64 C/C++ toolchain and CMake are available.
- Vulkan SDK and `vulkaninfo` are available for development diagnostics.
- Documentation and Git baseline are committed.

### M1 — Native window

- C Win32 backend creates and destroys a window.
- Rust receives close, resize, keyboard, and mouse events.
- No Vulkan code is required yet.

### M2 — Vulkan loader and instance

- Rust loads the Vulkan loader through `ash`.
- Instance creation succeeds on a compatible system.
- Debug messages are visible in development.

### M3 — Surface and device selection

- Win32 surface creation succeeds.
- GPU inventory is printed.
- Queue and swapchain support are validated.
- Explicit GPU selection works where multiple devices exist.

### M4 — First presentation

- Logical device, swapchain, command buffers, and synchronization work.
- The application can clear the screen and present frames.
- Resize/minimize/restore is handled.

### M5 — First 3D scene

- Triangle, then depth-tested cube, then a textured mesh.
- Camera and transforms work.
- Shader compilation and diagnostics are repeatable.

### M6 — Asset and scene foundations

- One GLB imports through the asset pipeline.
- Scene hierarchy and resource lifetime are explicit.
- Asset compiler produces a versioned cooked asset.

### M7 — Gameplay foundation

- Basic player controller, camera, collision, animation hooks, and interaction loop.
- Game code uses engine interfaces and does not reach directly into Vulkan.

### M8 — RPG vertical slice

- One compact area, player character, one enemy archetype, one interaction/quest path, basic UI, audio, and save/load.
- Performance and stability measured on target hardware.

## 14. Main risks and mitigations

| Risk | Mitigation |
|---|---|
| Vulkan API and synchronization complexity | Build one validated feature at a time; keep the triangle test permanently available. |
| Legacy GPU/driver compatibility | Run the GPU compatibility gate before renderer work expands; query devices and features at runtime. |
| Rust/C/C++ boundary complexity | Keep C ABI narrow; no C++ calls from the per-frame hot path. |
| Premature engine architecture | Create modules only when a milestone needs them. |
| Asset format complexity | Import glTF first; define a cooked format only after a working importer. |
| Resource lifetime bugs | Centralize Vulkan ownership and use validation layers in development. |

## 15. Immediate next tasks

1. Confirm the exact Windows compiler/toolchain installation.
2. Install the current Vulkan SDK for development tools and run `vulkaninfo --summary`.
3. Record every Vulkan-capable physical device and its reported API/driver versions.
4. Create the Cargo workspace with only `engine-core`, `engine-platform-sys`, `engine-platform`, `engine-render-vulkan`, and `game` initially.
5. Implement M1: native window + event loop, without Vulkan.
6. Implement M2/M3: Vulkan loader, instance, surface, device enumeration, and diagnostics.

**Rule:** do not begin RPG gameplay implementation until the renderer can create a surface, select a compatible GPU, and present a deterministic test frame.

## 16. Official technical references

- Vulkan SDK release notes: https://vulkan.lunarg.com/doc/view/latest/windows/release_notes.html
- Vulkan SDK getting started: https://vulkan.lunarg.com/doc/view/latest/windows/getting_started.html
- Vulkan specification and guide: https://docs.vulkan.org/guide/latest/
- Vulkan Win32 surface creation reference: https://docs.vulkan.org/refpages/latest/refpages/source/VkWin32SurfaceCreateInfoKHR.html
- Vulkan swapchain tutorial: https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/01_Presentation/01_Swap_chain.html
- Khronos validation layer: https://github.com/KhronosGroup/Vulkan-ValidationLayers
- `ash` Rust Vulkan bindings: https://github.com/ash-rs/ash
- AMD Radeon R5 M330 driver support page: https://www.amd.com/en/support/downloads/drivers.html/graphics/radeon-r9-r7-r5/radeon-r5-300-series/amd-radeon-r5-m330.html
