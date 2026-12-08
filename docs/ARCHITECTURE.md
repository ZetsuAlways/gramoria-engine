# Custom 3D Engine & Action RPG --- Architecture v0.2

**Status:** Current working architecture baseline\
**Date:** 2026-12-07\
**Initial target:** Windows x64\
**Primary language:** Rust\
**Native languages:** C and C++\
**Graphics API:** Vulkan directly through `ash`\
**Supersedes:** `ARCHITECTURE-v0.1.md` for current decisions; v0.1
should be retained as historical snapshot.

> This document records the decisions and environment evidence available
> on 2026-12-07. Items marked **TBD** or **Proposed** are not verified
> or final.

## 1. Project goal

Build a custom 3D game engine and an Action RPG on top of it. Do not use
a ready-made game engine (for example Unity, Unreal Engine, Godot, Bevy,
or Fyrox). Focused libraries and low-level APIs are allowed for
operating-system, GPU, file-format, audio, and tooling access.

The initial engine is a **modular monolith**. Do not split it into
processes, plugins, or many tiny crates before a concrete technical need
exists.

## 2. Accepted architecture decisions

```txt
  -----------------------------------------------------------------------
  ID                Decision          Status            Reason
  ----------------- ----------------- ----------------- -----------------
  ADR-001           Rust is the       Accepted          One primary
                    primary                             implementation
                    engine-runtime                      language keeps
                    and gameplay                        runtime ownership
                    language                            coherent.

  ADR-002           Use Vulkan        Accepted          The project
                    directly; do not                    intentionally
                    use `wgpu`                          targets explicit,
                                                        low-level
                                                        graphics
                                                        programming.

  ADR-003           Use Rust `ash`    Accepted          `ash` exposes
                    bindings for                        Vulkan without
                    Vulkan                              providing a game
                                                        engine or
                                                        high-level
                                                        renderer.

  ADR-004           Implement the     Accepted          Direct control
                    first Windows                       and learning of
                    platform backend                    the native
                    with Win32 API in                   window/event
                    C                                   boundary; no
                                                        SDL/GLFW in the
                                                        first backend.

  ADR-005           Use C++ for       Accepted          Tools such as an
                    standalone native                   asset compiler
                    development tools                   can use C++
                                                        without creating
                                                        a second game
                                                        runtime.

  ADR-006           Use Vulkan 1.1 as Proposed;         NVIDIA device
                    the initial       validate with     reports Vulkan
                    minimum runtime   prototype         1.4.312; Intel
                    baseline                            device reports
                                                        1.0.50 and
                                                        therefore does
                                                        not meet this
                                                        proposed
                                                        baseline.

  ADR-007           Use a modular     Accepted          Keeps ownership,
                    monolith                            compilation, and
                    initially                           debugging
                                                        manageable while
                                                        the design
                                                        changes.

  ADR-008           Prefer a          Accepted          The development
                    configurable                        laptop enumerates
                    GPU-selection                       both NVIDIA and
                    policy, with                        Intel adapters;
                    explicit                            never assume the
                    selection                           first enumerated
                    available                           device is
                                                        preferred.

  ADR-009           Do not write a    Accepted          Correct resource
                    general-purpose                     lifetime comes
                    custom allocator                    first; allocator
                    before profiling                    complexity must
                                                        be justified by
                                                        measurements.

  ADR-010           Keep C++ tools    Accepted          Avoid unnecessary
                    out of the                          C++ ABI,
                    per-frame runtime                   lifetime, and
                    path                                debugging
                                                        complexity in the
                                                        engine loop.
  -----------------------------------------------------------------------
```

### Current Vulkan policy

-   Request Vulkan 1.1 as the proposed initial runtime baseline.
-   Query the loader version, physical-device API version, extensions,
    features, queues, and surface capabilities at runtime.
-   Treat newer Vulkan features as optional capabilities; do not enable
    them merely because the installed SDK is newer.
-   Do not silently fall back to another graphics API in the first
    Vulkan prototype.
-   If no adapter can both render and present to the window, report the
    precise reason and stop cleanly.

## 3. Language responsibilities and boundaries

### Rust --- engine runtime

-   Application lifecycle and main-loop orchestration.
-   Safe wrapper around the native platform ABI.
-   Vulkan renderer through `ash`.
-   GPU resource ownership wrappers and renderer orchestration.
-   Scene, transforms, camera, ECS when needed, resource handles, and
    runtime asset loading.
-   Animation, collision/physics orchestration, audio orchestration, and
    gameplay.

### C --- initial Windows platform backend

Use Win32 APIs directly for:

-   Window creation/destruction and lifecycle.
-   Message pump and close/resize/focus events.
-   Initial keyboard and mouse event translation.
-   Exposing opaque `HWND` and `HINSTANCE` handles for Vulkan Win32
    surface creation.

Keep the C ABI narrow. Rust owns the high-level lifetime and provides
safe interfaces to other engine modules. Gameplay and renderer code must
not call Win32 functions directly.

### C++ --- standalone development tools

Initial candidate: `assetc`, a command-line asset
validation/conversion/packaging tool. Build it separately with CMake. It
is not called every frame and is not a second game runtime. Any future
C++ runtime component requires a separate ADR and a narrow documented C
ABI.

## 4. Current developer environment (observed)

The following values were reported by the developer's Windows PowerShell
session:

```txt
  --------------------------------------------------------------------------------------------
  Component               Observed value                               Status
  ----------------------- -------------------------------------------- -----------------------
  OS target               Windows x64                                  Initial target

  Rust toolchain          `stable-x86_64-pc-windows-gnu`               Installed/active

  Rust version            `1.100.1` from `rustup update stable` output Observed

  Rust target             `x86_64-pc-windows-gnu`                      Installed

  Additional Rust target  `wasm32-unknown-unknown`                     Installed; not an
                                                                       initial engine target

  GCC                     `D:\Tools\msys64\ucrt64\bin\gcc.exe`         Found

  G++                     `D:\\Tools\\msys64\\ucrt64\\bin\\g++.exe`,   Found/reported
                          version `16.2.0`                             

  MSVC `cl.exe`           `where.exe cl` found no file                 Not installed/on PATH

  CMake                   `4.5.1`                                      Found

  Git                     `2.56.1.windows.1`                           Found

  Cargo workspace check   `cargo check --workspace` succeeded          Passed

  Repository              `git init` succeeded                         Initialized; initial commit
                                                                       and documentation commits
                                                                       exist on `main`
  --------------------------------------------------------------------------------------------
```

### Toolchain decision

Keep the current **GNU/UCRT64** direction for the initial Windows x64
prototype rather than switching toolchains mid-setup.

-   Rust target: `x86_64-pc-windows-gnu`.
-   C compiler: GCC from MSYS2 UCRT64.
-   C++ compiler: G++ from the same UCRT64 environment; `where.exe g++`
    and `g++ --version` reported the UCRT64 executable and version
    `16.2.0`.
-   Rust native C compilation: use Cargo build scripts with the `cc`
    crate, confirming that it invokes the intended UCRT64 GCC.
-   Standalone C++ tools: CMake + UCRT64 G++.
-   Keep C++ tools as separate executables initially; do not link C++
    runtime code into the Rust frame loop.

Do not introduce MSVC-only dependencies in the initial native code.
Revisit MSVC only if a concrete library/platform requirement makes it
necessary.

### Rust version pinning

The repository currently uses a `rust-toolchain.toml` override and the
active channel is stable. For reproducible builds, pin the verified
toolchain version `1.100.1` once the project baseline is ready, rather
than leaving `stable` floating indefinitely. If the toolchain file is
changed, keep the target triple consistent with `x86_64-pc-windows-gnu`.

## 5. Vulkan SDK and GPU findings (observed)

```txt
`vulkaninfo --summary` reported:

  -----------------------------------------------------------------------
  Item                                Observed result
  ----------------------------------- -----------------------------------
  Vulkan SDK/loader instance version  `1.4.363`

  `VK_KHR_surface`                    Listed

  `VK_KHR_win32_surface`              Listed

  `VK_EXT_debug_utils`                Listed

  `VK_LAYER_KHRONOS_validation`       Listed

  NVIDIA GeForce MX130                Physical device; Vulkan API
                                      `1.4.312`; NVIDIA driver `582.78`

  Intel UHD Graphics 620              Physical device; Vulkan API
                                      `1.0.50`
  -----------------------------------------------------------------------
```

A loader warning referencing the Intel driver was printed, but Vulkan
instance information and both physical devices were still enumerated.
Treat the warning as diagnostic information, not as proof that Vulkan
initialization failed.

**Not yet verified:** device-level `VK_KHR_swapchain` support,
graphics/presentation queue compatibility for the created Win32 surface,
surface formats/present modes, successful swapchain creation, and
successful frame presentation.

The NVIDIA MX130 is the current preferred development adapter because
its reported Vulkan API version exceeds the proposed 1.1 baseline. This
preference must still be validated by a surface-and-presentation test.
The Intel adapter does not meet the proposed 1.1 API baseline based on
the reported `1.0.50` version.

### Vulkan SDK component choice

The installer selection was kept minimal: Vulkan SDK Core only. Optional
GLM, SDL, Volk, shader debug symbols, Vulkan Memory Allocator, and ARM64
components were not selected. This matches the current decisions to use
`glam` in Rust, Win32 rather than SDL, `ash` rather than Volk, and
Windows x64 as the first target. Re-evaluate optional components only
when a concrete tool or dependency requires them.

## 6. Repository state and staged structure

### Bootstrap workspace currently created

The current workspace was created with:

``` text
custom-engine-rpg/
├── Cargo.toml              # workspace root
├── Cargo.lock              # generated/maintained by Cargo
├── rust-toolchain.toml
├── crates/
│   ├── engine/             # existing library crate
│   └── game/               # existing binary crate
└── .git/
```

The following command succeeded:

``` powershell
cargo check --workspace
```

Do not rename or split the existing `engine` crate immediately. Keep the
small compiling bootstrap as the starting point. Introduce more crates
only when M1/M2 implementation makes their boundaries useful.

### Intended growth path

``` text
custom-engine-rpg/
├── Cargo.toml
├── Cargo.lock
├── rust-toolchain.toml
├── crates/
│   ├── engine/                 # initial facade/orchestration; split only when justified
│   ├── game/
│   ├── engine-platform-sys/    # raw FFI and native C build
│   ├── engine-platform/        # safe Rust platform wrapper and events
│   └── engine-render-vulkan/   # Vulkan renderer using ash
├── native/
│   └── platform/win32/
│       ├── platform_win32.c
│       └── platform_win32.h
├── tools/
│   └── assetc/                 # standalone C++ + CMake, later milestone
├── shaders/
│   ├── source/
│   └── generated/              # generated SPIR-V; normally gitignored
├── assets/
│   ├── source/
│   └── cooked/                 # generated engine-ready assets
└── docs/
    ├── PROJECT_BRIEF.md
    ├── ARCHITECTURE.md
    ├── ROADMAP.md
    ├── DECISIONS.md
    └── BUILD_AND_TEST.md
```

This is a staged target, not a claim that every directory or crate
already exists.

## 7. Platform and FFI design

Initial native API sketch (not a final ABI):

``` c
#pragma once
#include <stdint.h>

typedef struct PlatformWindow PlatformWindow;

typedef struct {
    uint32_t type;
    int32_t x;
    int32_t y;
    uint32_t key;
} PlatformEvent;

PlatformWindow* platform_window_create(
    uint32_t width,
    uint32_t height,
    const char* title
);

uint32_t platform_poll_events(
    PlatformWindow* window,
    PlatformEvent* events,
    uint32_t capacity
);

void* platform_get_hwnd(PlatformWindow* window);
void* platform_get_hinstance(PlatformWindow* window);
void platform_window_destroy(PlatformWindow* window);
```

Before implementation, specify:

-   Exact `PlatformEvent` layout compatible with `#[repr(C)]`.
-   UTF-8 to UTF-16 title conversion and error reporting.
-   Event queue overflow behavior.
-   Main-thread/window-thread ownership and message-pump rules.
-   Clear ownership of the opaque C handle and null/error behavior.
-   DPI awareness, resize/minimize/restore handling, and keyboard repeat
    semantics.

Compile C from `engine-platform-sys/build.rs` using the `cc` crate.
Verify the build log/toolchain so Cargo calls the intended UCRT64
compiler. Do not expose arbitrary native pointers to gameplay code.

## 8. Vulkan renderer design

### Modules (create as implementation requires)

-   `instance`: loader, instance, extensions, debug messenger.
-   `surface`: Win32 surface and presentation support.
-   `device`: physical/logical device, queue-family selection,
    capability queries.
-   `swapchain`: swapchain lifecycle and image views.
-   `memory`: explicit allocations first; suballocation later if
    justified.
-   `resources`: buffers, images, samplers, and resource lifetime.
-   `pipeline`: shader modules, layouts, graphics pipelines.
-   `commands`: command pools and buffers.
-   `sync`: fences, semaphores, and barriers.
-   `frame`: frame scheduling and render orchestration.

### Initial Vulkan requirements

-   Instance/platform extensions: `VK_KHR_surface`,
    `VK_KHR_win32_surface`.
-   Development diagnostics: `VK_EXT_debug_utils` and
    `VK_LAYER_KHRONOS_validation` when available.
-   Device presentation: verify `VK_KHR_swapchain` on the selected
    physical device.
-   Query loader/API versions and all physical-device requirements
    before device creation.
-   Query graphics queues and presentation support against the actual
    surface.
-   Enumerate surface capabilities, formats, and present modes before
    swapchain creation.
-   Enable optional features only after explicit capability checks.

### Initialization sequence

1.  Load the Vulkan loader through `ash`.
2.  Query loader version and instance extensions/layers.
3.  Create the Vulkan instance with required Win32 and surface
    extensions.
4.  Enable debug utils and validation in development when available.
5.  Create the native Win32 window and Vulkan surface (the window must
    exist before surface creation).
6.  Enumerate physical devices and collect API, driver, queue,
    extension, feature, and memory information.
7.  Select a device that meets both graphics and presentation
    requirements; allow explicit adapter choice for hybrid-GPU
    debugging.
8.  Create the logical device and required queues.
9.  Create swapchain and image views.
10. Create command resources and synchronization objects.
11. Present a clear-only frame before adding shaders and scene
    rendering.

### First render milestones

1.  Clear-only frame.
2.  Triangle.
3.  Depth-tested cube.
4.  Textured mesh.
5.  Camera and transform.

Use GLSL compiled to SPIR-V. Start with one color attachment and one
depth attachment. Do not start with PBR, deferred rendering, render
graphs, ray tracing, cascaded shadows, or asynchronous compute.

### Synchronization and resize rules

-   Track frame-in-flight index separately from acquired swapchain-image
    index.
-   Reuse a fence only after the previous work it tracks has completed.
-   Correctly handle `VK_ERROR_OUT_OF_DATE_KHR`, `VK_SUBOPTIMAL_KHR`,
    minimize/restore, and zero-sized framebuffer conditions.
-   Keep the Win32 message pump responsive on the window-owning thread.
-   Destroy swapchain-dependent resources before destroying the
    swapchain; destroy the Vulkan surface before destroying the native
    window; destroy device resources before the logical device and
    instance.
-   Start with a simple one-frame path; introduce two frames in flight
    only after the first path is validated.

## 9. Assets, shaders, and native tools

### Shaders

-   Author GLSL in `shaders/source`.
-   Compile GLSL to SPIR-V with a Vulkan SDK shader compiler such as
    `glslc`.
-   Validate generated SPIR-V in development.
-   Keep generated output out of source control unless a specific
    release/build policy requires it.

### Assets

-   Initial model/scene source format: glTF 2.0 / GLB.
-   Initial texture source format: PNG.
-   Initial audio test format: WAV; choose runtime compression later.
-   First prove that one GLB and its textures can be loaded before
    designing a proprietary cooked format.

### C++ asset tool

Build `assetc` as a standalone executable with CMake and UCRT64 G++.
Start with validation and deterministic packaging. Any custom cooked
format must have explicit versioning, alignment, endianness, and
validation rules.

## 10. Modular and data-driven game architecture

The engine and the RPG must remain separate architectural concerns. The
engine provides reusable runtime capabilities; the game defines its own
content, rules, progression, encounters, and presentation through data
and game-side code.

### Modularity and dependency direction

- Keep the engine as a modular monolith while its boundaries are still
  evolving. Modularity means cohesive modules with explicit ownership
  and interfaces, not automatically creating many crates or services.
- Keep engine modules independent of Gramoria-specific RPG concepts.
  Game code may depend on engine APIs; engine code must not depend on
  game-specific types, content identifiers, or rules.
- Separate platform, renderer, asset runtime, scene/runtime, tools, and
  game responsibilities. Keep native platform details behind the
  platform interface and Vulkan details behind renderer interfaces.
- Prefer explicit data flow and narrow interfaces over global mutable
  state, hidden registries, circular dependencies, or premature plugin
  systems.
- Split a module or crate when its responsibility, ownership, build
  boundary, or test strategy justifies the split. Do not split solely
  to make the directory tree look scalable.

### Data-driven RPG direction

- Game content and tunable rules should be represented as versioned
  data wherever practical: item definitions, equipment, abilities,
  enemy archetypes, NPC definitions, quests, dialogue, loot tables,
  progression curves, encounter setups, and gameplay tuning.
- Runtime systems should implement reusable behavior and consume
  validated definitions. Avoid embedding individual item stats, enemy
  values, quest content, or progression tables as hard-coded branches
  in engine systems.
- Keep game-specific schemas and interpretation in the game layer or
  a dedicated game-data module. The engine may provide generic loading,
  validation hooks, resource handles, and serialization infrastructure,
  but it must not own RPG-specific schemas.
- Separate editable source data from validated/cooked runtime data.
  Preserve stable identifiers and explicit references between assets.
- Validate required fields, value ranges, duplicate identifiers,
  missing references, unsupported versions, and dependency cycles
  where applicable before content reaches runtime.
- Version data schemas and cooked formats. Define compatibility and
  migration behavior before shipping content that must survive updates.
- Keep content loading deterministic and report actionable errors that
  identify the asset and field involved.
- Data-driven does not mean every behavior must be expressible as data.
  Complex or novel behavior may use Rust code behind clear interfaces;
  data should configure and compose that behavior without becoming an
  opaque general-purpose scripting framework.

### Data format policy

The initial source candidates remain glTF 2.0/GLB for models and PNG
for textures. The format for game definitions and configuration is
**TBD**; do not adopt JSON, TOML, YAML, a scripting language, or a
custom binary format until concrete schema, authoring, validation,
versioning, and runtime requirements have been evaluated. A future
cooked format must be versioned and validated, and should be introduced
only after the source-data workflow is proven.

## 11. Dependency policy

```txt
  --------------------------------------------------------------------------
  Dependency/tool         Purpose                    Policy
  ----------------------- -------------------------- -----------------------
  `ash`                   Direct Vulkan bindings     Required for Vulkan
                                                     renderer

  `cc`                    Compile native C in Cargo  Build dependency of
                          build                      platform sys crate

  `glam`                  Vector/matrix/quaternion   Candidate for engine
                          math                       math

  `tracing`               Structured diagnostics     Adopt when logging
                                                     layer is introduced

  `thiserror`             Typed library errors       Use where structured
                                                     crate errors are useful

  `bytemuck`              Byte representation for    Use only when type
                          explicitly compatible GPU  guarantees are
                          data                       satisfied

  `gltf`                  glTF parsing/import        Evaluate at asset
                                                     milestone

  `image`                 Texture decoding           Evaluate at asset
                                                     milestone

  CMake                   Standalone C++ tools       Development/build tool,
                                                     not runtime dependency
  --------------------------------------------------------------------------
```

Every new dependency needs a short rationale, license check,
platform/build implications, and alternatives. Do not add an abstraction
that hides Vulkan operations we intentionally want to learn.

## 11. Memory and resource lifetime

-   Prioritize correctness and explicit ownership before allocator
    sophistication.
-   Start with a small number of explicit Vulkan allocations.
-   Centralize GPU resource creation/destruction behind typed Rust
    wrappers.
-   Track which submitted GPU work may still reference each resource.
-   Add suballocation only after resource counts and allocation costs
    are measured.
-   Never destroy a resource while submitted GPU work may still
    reference it.

## 12. Testing and diagnostics

Development builds should:

-   Enable `VK_LAYER_KHRONOS_validation` and `VK_EXT_debug_utils` when
    available.
-   Log selected GPU, API/driver versions, queues, extensions, and
    surface capabilities.
-   Treat validation errors in the milestone test path as blockers.
-   Unit-test event translation and resource/asset metadata parsing.
-   Preserve a deterministic clear/triangle scene as a renderer
    regression test.

### GPU compatibility gate

1.  Vulkan loader can be loaded.
2.  Physical devices can be enumerated.
3.  At least one device meets the minimum API and required features.
4.  A graphics queue and a queue capable of presentation to the actual
    Win32 surface are found.
5.  Required swapchain extension and surface formats/present modes are
    available.
6.  Surface and swapchain creation succeed.
7.  Clear-only rendering and presentation succeed.
8.  The test path has no Vulkan validation errors.

## 13. Milestones and current progress

```txt
  -----------------------------------------------------------------------
  Milestone               Scope                   Current status
  ----------------------- ----------------------- -----------------------
  M0 --- Environment      Toolchain, workspace,   In progress; workspace
                          Vulkan inventory, Git   check and device
                          baseline                inventory passed

  M1 --- Native window    Win32 window and event  Not started
                          pump in C; Rust wrapper 

  M2 --- Vulkan instance  `ash` loader, instance, Not started
                          debug diagnostics       

  M3 --- Surface/device   Win32 surface,          Not started
                          physical-device and     
                          queue selection         

  M4 --- Presentation     Swapchain, clear-only   Not started
                          frame, resize handling  

  M5 --- 3D renderer      Triangle, cube, mesh,   Not started
                          camera, transforms      

  M6 --- Assets/scenes    GLB import, textures,   Not started
                          scene/resource handling 

  M7 --- Gameplay         Character movement,     Not started
  foundation              camera, collision,      
                          interaction             

  M8 --- RPG vertical     One compact playable    Not started
  slice                   game segment            
  -----------------------------------------------------------------------
```

### M0 evidence checklist

-   [x] `cargo check --workspace` succeeded.
-   [x] Rust stable toolchain updated to version `1.100.1`; GNU Windows
    target is active.
-   [x] GCC executable found at the MSYS2 UCRT64 path.
-   [x] CMake and Git versions reported.
-   [x] Vulkan SDK tools are callable and `vulkaninfo --summary`
    completed.
-   [x] NVIDIA MX130 and Intel UHD 620 were enumerated.
-   [x] Vulkan validation layer and Win32 surface instance extension
    were listed.
-   [x] Verify G++ is installed at the UCRT64 path and report its
    version (`16.2.0`).
-   [x] Compile a minimal C Win32 program with GCC and link against
    `user32` (runtime popup visibility should be confirmed if not
    already observed).
-   [x] Record `gcc -dumpmachine`: `x86_64-w64-mingw32`.
-   [ ] Confirm initial Git commit exists.
-   [ ] Verify device-level swapchain and actual Win32 presentation
    support.

## 14. Risks and mitigations

```txt
  -----------------------------------------------------------------------
  Risk                                Mitigation
  ----------------------------------- -----------------------------------
  Vulkan synchronization/lifetime     Add one validated capability at a
  complexity                          time; keep deterministic renderer
                                      tests.

  Hybrid/legacy GPU compatibility     Query every adapter; test surface
                                      presentation; allow explicit GPU
                                      selection.

  GNU/Windows native build mismatches Keep Rust/GCC/G++ on x86_64
                                      GNU/UCRT64 and inspect Cargo
                                      build-script compiler selection.

  Rust/C ABI errors                   Narrow C ABI, fixed-width types,
                                      `#[repr(C)]`, explicit ownership
                                      and thread rules.

  C++ ABI complexity                  Keep C++ tools standalone; do not
                                      put C++ calls in the frame loop.

  Premature modularization            Retain the compiling `engine` crate
                                      until a real module boundary is
                                      needed.

  Premature proprietary               Import a GLB and use simple
  assets/allocator                    allocations first; optimize only
                                      with evidence.
  -----------------------------------------------------------------------
```

## 15. Immediate next tasks

1.  Finish M0 compiler checks: `where.exe g++`, `g++ --version`, and
    `gcc -dumpmachine`.
2.  Compile and run a minimal C Win32 test using the UCRT64 GCC.
3.  Record the exact build environment in `docs/BUILD_AND_TEST.md`.
4.  Make the initial Git commit if it has not been created.
5.  Begin M1: implement the Win32 window/event backend in C and a narrow
    Rust FFI wrapper.
6.  Only after M1 works, begin M2/M3 Vulkan instance, surface, and
    device-selection code.

**Project rule:** Do not start RPG gameplay until the native window
exists and the Vulkan renderer can create a surface, select a compatible
GPU, and present a deterministic test frame.

## 16. References

-   Vulkan SDK release notes:
    https://vulkan.lunarg.com/doc/view/latest/windows/release_notes.html
-   Vulkan SDK getting started:
    https://vulkan.lunarg.com/doc/view/latest/windows/getting_started.html
-   Vulkan specification and guide:
    https://docs.vulkan.org/guide/latest/
-   Vulkan Win32 surface reference:
    https://docs.vulkan.org/refpages/latest/refpages/source/VkWin32SurfaceCreateInfoKHR.html
-   Vulkan swapchain tutorial:
    https://docs.vulkan.org/tutorial/latest/03_Drawing_a_triangle/01_Presentation/01_Swap_chain.html
-   Khronos validation layers:
    https://github.com/KhronosGroup/Vulkan-ValidationLayers
-   `ash` Rust Vulkan bindings: https://github.com/ash-rs/ash
