# Vulkan Runtime

**Status:** M2.1 loader discovery is verified on Windows x64; M2.2 instance creation is implemented and awaiting target-machine verification.

## 1. Scope

The renderer uses Vulkan directly through the Rust `ash` bindings. The initial runtime baseline remains Vulkan 1.1. The installed Vulkan SDK version is not evidence that a particular loader, physical device, driver, extension, or feature supports that baseline.

This document tracks the Vulkan boundary and its ownership rules. The implementation is part of the existing `engine` crate; no additional runtime crate is introduced at this stage.

## 2. Dependency

- `ash 0.38` provides generated Vulkan bindings and explicit dispatch objects.
- The `loaded` feature is enabled and the `linked` feature is not. The engine loads the system Vulkan loader at runtime instead of requiring a Vulkan import library at link time.
- Ash is licensed MIT OR Apache-2.0. Its default runtime-loading path uses the optional `libloading` dependency.
- Trade-off: loader absence becomes a normal initialization error, while the application does not need to link against the Vulkan loader during the initial Windows GNU build.
- Alternative: `Entry::linked()` gives compile-time loader linkage but requires the Vulkan loader import library at build/link time and makes missing-loader startup less graceful. It is not selected for the initial prototype.

The dependency is intentionally limited to `ash`; no window adapter, allocator, renderer framework, or validation-layer package is introduced.

## 3. M2.1 — Loader discovery

`engine::renderer::vulkan::VulkanLoader` owns the ash `Entry` and a snapshot of global loader capabilities.

Loading performs these operations:

1. Dynamically load the system Vulkan loader.
2. Query the loader's instance API version. If `vkEnumerateInstanceVersion` is unavailable, treat the loader as Vulkan 1.0 as specified by Vulkan.
3. Enumerate global instance extensions.
4. Enumerate instance layers.
5. Preserve the `Entry` owner so later instance and dispatch objects cannot outlive the loaded library by accident.

The capability snapshot reports whether the loader advertises:

- `VK_KHR_surface` and `VK_KHR_win32_surface`.
- `VK_EXT_debug_utils`.
- `VK_LAYER_KHRONOS_validation`.
- Vulkan 1.1 or newer loader API support.

The developer verified on Windows x64 that `cargo clippy --workspace --all-targets -- -D warnings` passed, `cargo test --workspace` passed (9 tests), and `vulkan_diagnostics` reported loader API 1.4.363 with the required Win32 extension pair, debug-utils, and Khronos validation layer available.

The diagnostics example does not create a Vulkan instance, surface, physical device, logical device, or swapchain. Global extension availability does not prove that a physical device supports a device extension or can present to a particular surface.

## 4. M2.2 — Instance and development diagnostics

`VulkanInstance::create(&VulkanLoader)` now:

1. Rejects loaders below the Vulkan 1.1 baseline.
2. Requires both `VK_KHR_surface` and `VK_KHR_win32_surface`; it returns a typed error if either is unavailable.
3. Requests Vulkan 1.1 and supplies Gramoria application/engine metadata.
4. Enables `VK_LAYER_KHRONOS_validation` only when the loader advertises it.
5. Enables `VK_EXT_debug_utils` and creates a warning/error debug messenger only when the extension is advertised.
6. Returns typed initialization errors for Vulkan API failures.

Validation and debug-utils are optional and checked independently. Missing optional development support does not prevent instance creation. The debug messenger is created after the instance, so it does not receive messages emitted during the `vkCreateInstance` call itself.

## 5. Ownership and unsafe boundary

- `VulkanLoader` owns `ash::Entry`.
- `VulkanInstance<'loader>` carries a borrow marker tied to its originating loader, preventing the loader from being dropped first.
- `VulkanInstance` owns the `ash::Instance`, optional debug-utils dispatch object, and optional debug messenger.
- Its `Drop` implementation destroys the debug messenger first and the instance second. The loader remains alive until the instance owner is dropped.
- Ash Vulkan calls are unsafe at the API boundary; each unsafe block must document why its loader entry point and arguments are valid.
- No physical device, logical device, surface, or swapchain is created in M2.2. Those objects will receive explicit owners in their respective milestones.

## 6. Verification

Run the commands in [Build and Test](../BUILD_AND_TEST.md). The loader diagnostics example reports global loader support. The instance diagnostics example attempts actual instance creation and reports which optional diagnostics were enabled.

Successful instance creation still does not prove that a physical device supports `VK_KHR_swapchain`, that a queue can present to the engine's actual Win32 surface, or that a swapchain can be created. Those are M3/M4 acceptance requirements.
