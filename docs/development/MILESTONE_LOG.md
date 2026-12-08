# Milestone Log

This log records verified progress. Planned work belongs in [Roadmap](../ROADMAP.md); unresolved verification belongs in [Known Issues](KNOWN_ISSUES.md).

## M0 — Environment and workspace

**Status:** In progress

### Evidence recorded

- [x] Rust workspace created with the `engine` library and `game` binary crates.
- [x] `cargo check --workspace` succeeded during environment setup (reported by the developer).
- [x] Rust stable toolchain version `1.100.1` and target `x86_64-pc-windows-gnu` reported.
- [x] UCRT64 GCC path found.
- [x] GCC target triple reported as `x86_64-w64-mingw32`.
- [x] UCRT64 G++ path found; version `16.2.0` reported.
- [x] CMake `4.5.1` and Git `2.56.1.windows.1` reported.
- [x] Vulkan SDK/loader summary completed; NVIDIA MX130 and Intel UHD 620 enumerated.
- [x] Minimal Win32 C probe compiled with GCC and linked against `user32`.
- [x] Git repository initialized and commits exist on `main`.

### Remaining

- [x] Verbose Cargo build output showed `cc` invoking `gcc.exe` for the Windows x64 GNU target; the developer confirmed the UCRT64 toolchain directory is on `PATH`.
- [ ] Verify device-level swapchain support and Win32 surface presentation.
- [ ] Confirm runtime behavior of the minimal Win32 probe if not already visually confirmed.

### Exit decision

M0 remains in progress until the remaining environment and hardware checks are completed or explicitly deferred with a recorded reason.

## M1 — Native Win32 platform

**Status:** In progress on `work/m1.1-platform-ffi-foundation`. M1.1 FFI/build foundation and M1.2 native compilation/link path are verified; visible window and event runtime behavior remain unverified.

### M1.1 — FFI and native build foundation

- ABI v1 declarations added to `crates/engine-platform-sys/src/lib.rs`.
- Matching C declarations and compile-time structure-size assertions added under `native/platform/win32/`.
- The low-level sys crate is registered in the Cargo workspace and uses the `cc` build dependency.
- [x] `cargo check -p engine-platform-sys` succeeded on Windows x64 GNU after a clean rebuild.
- [x] Verbose build output confirmed the C translation unit was compiled and archived by the `cc` build script.
- [x] `cargo test -p engine-platform-sys`: 2 passed, 0 failed (ABI version and C/Rust structure layout).
- [x] The committed `Cargo.lock` includes both platform crates and the resolved `cc` build dependency graph.

### M1.2 — Win32 window implementation

- Win32 window creation/destruction, UTF-8 title conversion, message pumping, and event translation have been added to `native/platform/win32/platform_win32.c`.
- The ABI header and Rust FFI declarations now share input event, modifier, mouse-button, and repeat-flag constants.
- The build script now links `user32`.
- [x] Developer ran `cargo check -p engine-platform-sys -vv`; Cargo finished successfully for Windows x64 GNU and emitted the `user32` and static backend link directives.
- [x] Developer ran `cargo test -p engine-platform-sys`: 2 passed, 0 failed. The test executable linked successfully; tests cover ABI version and shared-structure layout, not interactive window behavior.
- [ ] Verify visible window creation, close request, resize, focus, keyboard, mouse, minimize/restore, and destruction.
- [ ] Verify Per-Monitor V2 behavior on the supported Windows version and multi-monitor DPI transitions.

### M1.3 — Safe wrapper lifecycle hardening

- The safe wrapper now checks its owned handle before polling, querying close state, or borrowing native handles.
- Calling those methods after explicit destruction returns a typed platform error instead of panicking.
- A deterministic regression test covers the destroyed-window state.
- [ ] Run the new regression test on Windows x64 GNU.
- [ ] Run the complete workspace format, check, and test commands after pulling this change.

### Remaining M1 work

- [x] Add the safe Rust `engine-platform` wrapper, with typed events/errors, thread-affine ownership, borrowed native handles, and explicit destruction.
- [ ] Verify event delivery, thread affinity, resize/minimize/restore, and shutdown behavior end-to-end.
- [ ] Verify Per-Monitor V2 behavior on the supported Windows version and multi-monitor DPI transitions.

M1 is not accepted until its full roadmap acceptance criteria have been verified on Windows.

## Architecture direction update — 2026-12-08

- [x] Recorded modular-monolith principles and explicit engine/game dependency direction.
- [x] Recorded data-driven RPG content direction, including validated definitions, stable identifiers, explicit references, and source/cooked separation.
- [x] Kept the game-definition data format undecided; no serialization dependency or custom format has been selected.
- [ ] These are architecture requirements for later asset/gameplay milestones, not evidence that a data pipeline or gameplay system has been implemented.

## M2 — Vulkan instance and diagnostics

### M2.1 — Loader discovery (verified on Windows x64)

- Added `ash 0.38` to the existing `engine` crate with runtime loader support; no new engine crate or Vulkan link-library dependency was introduced.
- Added a loader owner and immutable capability snapshot for loader API version, global instance extensions, and layers.
- Added pure tests for Vulkan 1.1 baseline comparison and extension/layer availability logic.
- Added the `vulkan_diagnostics` example and documented its scope and command.
- [ ] Run `cargo fmt --all -- --check` on Windows x64 GNU.
- [ ] Run `cargo check --workspace` independently against the M2.1 revision.
- [x] Developer ran `cargo test --workspace`: 9 passed, 0 failed across engine, platform, and platform-sys crates.
- [x] Developer ran `cargo clippy --workspace --all-targets -- -D warnings`: completed successfully.
- [x] Developer ran `cargo run -p engine --example vulkan_diagnostics`: loader API 1.4.363; `VK_KHR_surface`, `VK_KHR_win32_surface`, `VK_EXT_debug_utils`, and `VK_LAYER_KHRONOS_validation` reported available.
- [ ] Compare the engine's global loader report with a fresh `vulkaninfo --summary` capture; this is a cross-check, not proof of physical-device presentation support.

The M2.1 diagnostics path creates no Vulkan instance, debug messenger, surface, physical device, or swapchain.

### M2.2 — Instance and diagnostics (instance lifecycle verified on Windows x64)

- Added `VulkanInstance<'loader>`, which ties its lifetime to `VulkanLoader` and owns the ash instance.
- Requests Vulkan 1.1, requires the two Win32 surface instance extensions, and conditionally enables the Khronos validation layer and debug-utils.
- Added a debug callback and explicit teardown order: debug messenger, instance, then loader.
- Added the `vulkan_instance_diagnostics` example and documented its verification procedure.
- [x] Developer ran `cargo fmt --all -- --check` on Windows x64 GNU after applying `cargo fmt --all`; formatting check passed.
- [x] Developer ran `git diff --check`; no whitespace errors were reported.
- [x] Developer ran `cargo check --workspace`; completed successfully.
- [x] Developer ran `cargo test --workspace`: 9 passed, 0 failed across engine, platform, and platform-sys crates.
- [x] Developer ran `cargo clippy --workspace --all-targets -- -D warnings`; completed successfully.
- [x] Developer ran `cargo run -p engine --example vulkan_instance_diagnostics` on Windows x64; output confirmed successful instance creation and destruction.
- [x] The supplied diagnostic output reported validation layer and debug-utils as enabled; no validation messages appeared in the captured output.

M2.2 does not create a surface or query physical devices; those belong to M3.

## M3 — Surface and physical-device selection

### M3.1 — Win32 surface ownership (verified on Windows x64)

- Added the local `engine-platform` dependency to the engine so surface creation consumes a safe `&Window`.
- Changed `VulkanInstance` to retain its actual `VulkanLoader` borrow, ensuring child dispatch uses the same live Vulkan entry.
- Added `VulkanSurface`, which owns `vk::SurfaceKHR` and borrows both the Vulkan instance and native window. Its destructor destroys the surface before either parent can be destroyed.
- Added `vulkan_surface_diagnostics` to exercise window, instance, and surface creation/destruction on Windows.
- [x] Developer ran `cargo fmt --all` followed by `cargo fmt --all -- --check` on Windows x64 GNU; formatting check passed.
- [x] Developer ran `cargo check --workspace`; completed successfully.
- [x] Developer ran `cargo test --workspace`: 9 passed, 0 failed (engine 4, engine-platform 3, engine-platform-sys 2).
- [x] Developer ran `cargo clippy --workspace --all-targets -- -D warnings`; completed successfully.
- [x] Developer ran `cargo run -p engine --example vulkan_surface_diagnostics`; output confirmed Win32 Vulkan surface creation, surface destruction, and instance/loader teardown.

M3.1 is verified on the developer's Windows x64 machine. The diagnostic creates a short-lived window by design; it does not run an event loop or present a frame. M3.2 inventory and M3.3 selection policy have since been implemented; M4 still owns logical-device creation and frame presentation.

### M3.2 — Physical-device inventory (runtime diagnostic run; full workspace verification pending)

- Added `VulkanDeviceInventory::query`, which enumerates physical devices from the live Vulkan instance and snapshots their reported properties.
- Added device extension enumeration, including an explicit `VK_KHR_swapchain` availability flag.
- Added a complete Vulkan 1.0 core feature snapshot and a concise feature summary for renderer-relevant capabilities. Querying support does not enable any feature.
- Added conditional Vulkan 1.1 core feature querying through the Vulkan 1.1 feature structure only for devices reporting API 1.1 or newer.
- Added queue-family inventory, including queue count, capability flags, timestamp bits, transfer granularity, and per-family presentation support for the actual Win32 surface.
- Added surface capability, format, and present-mode queries for each enumerated device.
- Added `vulkan_device_inventory` diagnostic example and documented its output and limitations.
- The inventory stores non-owning physical-device handles tied to the Vulkan instance lifetime. It does not create a logical device or swapchain and does not choose an adapter.
- [x] Developer ran `cargo run -p engine --example vulkan_device_inventory` on Windows x64 and supplied the complete diagnostic output.
- [x] Output reported NVIDIA GeForce MX130 (API 1.4.312) with `VK_KHR_swapchain`, graphics/present support, and nonempty surface lists.
- [x] Output reported Intel UHD Graphics 620 (API 1.0.50) with `VK_KHR_swapchain`, graphics/present support, and nonempty surface lists. Its API version is below the required Vulkan 1.1 baseline.
- [ ] Run `cargo fmt --all` and `cargo fmt --all -- --check` on Windows x64 GNU against the current M3.3 branch.
- [ ] Run `cargo check --workspace` on Windows x64 GNU against the current M3.3 branch.
- [ ] Run `cargo test --workspace` on Windows x64 GNU against the current M3.3 branch.
- [ ] Run `cargo clippy --workspace --all-targets -- -D warnings` on Windows x64 GNU against the current M3.3 branch.

The M3.2 diagnostic run is recorded. The full workspace verification items remain open because they have not yet been reported against the current branch sources.

### M3.3 — Device and queue-family selection policy (implementation added; verification pending)

- Added `VulkanDeviceInventory::select_device()` for deterministic automatic selection.
- Added `select_device_by_index(index)` for explicit adapter debugging. An unavailable or ineligible index does not silently fall back.
- Added per-device evaluation records with eligibility, selected state, queue-family indices, and typed rejection reasons.
- Required Vulkan 1.1+, `VK_KHR_swapchain`, nonzero graphics and present queues, and nonempty surface format and present-mode lists.
- Prefers a single queue family that supports both graphics and presentation; accepts separate families otherwise.
- Automatic ranking prefers a shared graphics/present family, then device type; enumeration order is the final stable tie-breaker. Vendor/model/driver identity is not a preference.
- Added ten pure policy unit tests covering the Vulkan 1.1 baseline, swapchain requirement, graphics/present queue requirements, surface lists, combined/separate queues, zero-count queues, and deterministic ranking preferences.
- Extended `vulkan_device_inventory` to print the selection report and accept an optional zero-based inventory index.
- [ ] Run `cargo fmt --all -- --check` on Windows x64 GNU.
- [ ] Run `cargo check --workspace` on Windows x64 GNU.
- [ ] Run `cargo test --workspace` on Windows x64 GNU; confirm the new selection tests pass.
- [ ] Run `cargo clippy --workspace --all-targets -- -D warnings` on Windows x64 GNU.
- [ ] Run the diagnostic in automatic mode and with an explicit index; verify NVIDIA is eligible and Intel is rejected for its reported API version.

M3.3 does not create a logical device, enable device features, create a swapchain, or present a frame.

## M2 and later

Use [Roadmap](../ROADMAP.md) for future acceptance criteria. Do not mark future milestones complete until tested.
