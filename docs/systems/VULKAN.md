# Vulkan Runtime

**Status:** M2.1 loader discovery, M2.2 instance lifecycle, and M3.1 Win32 surface creation/teardown are verified on Windows x64. M3.2 inventory has been run; M3.3 selection policy is implemented and awaiting full workspace verification.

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
- `VulkanInstance<'loader>` stores an actual borrow of its originating loader, preventing the loader from being dropped first and providing the same live `ash::Entry` to child dispatch objects.
- `VulkanInstance` owns the `ash::Instance`, optional debug-utils dispatch object, and optional debug messenger.
- Its `Drop` implementation destroys the debug messenger first and the instance second. The loader remains alive until the instance owner is dropped.
- Ash Vulkan calls are unsafe at the API boundary; each unsafe block must document why its loader entry point and arguments are valid.
- No physical device, logical device, surface, or swapchain is created in M2.2. Those objects will receive explicit owners in their respective milestones.

## 6. Verification

Run the commands in [Build and Test](../BUILD_AND_TEST.md). The loader diagnostics example reports global loader support. The instance diagnostics example attempts actual instance creation and reports which optional diagnostics were enabled.

Successful instance creation still does not prove that a physical device supports `VK_KHR_swapchain`, that a queue can present to the engine's actual Win32 surface, or that a swapchain can be created. Those are M3/M4 acceptance requirements.

## 7. M3.1 — Win32 surface ownership

The engine now depends on the local `engine-platform` crate so the Vulkan backend can accept a safe `&Window` rather than caller-supplied raw handles.

`VulkanInstance` stores a real borrow of `VulkanLoader`, not only a lifetime marker. This lets child dispatch objects use the same live `ash::Entry` that loaded the instance.

`VulkanSurface<'instance, 'window, 'loader>` owns the `vk::SurfaceKHR` and the `VK_KHR_surface` dispatch object. It borrows both the originating `VulkanInstance` and the native `Window`. These borrows prevent either parent from being destroyed while the surface exists. Its `Drop` implementation destroys the surface before those borrows end.

Creation obtains borrowed `HWND` and `HINSTANCE` values through `Window::native_handles()`, then calls `vkCreateWin32SurfaceKHR` through ash's `VK_KHR_win32_surface` dispatch. Native handles are not stored or transferred to Vulkan as owned resources.

The `vulkan_surface_diagnostics` example creates a window, Vulkan instance, and surface, then explicitly destroys them in dependency order. Run it on the Windows x64 target:

```powershell
cargo run -p engine --example vulkan_surface_diagnostics
```

The developer verified this path on Windows x64. `cargo fmt --all -- --check`, `cargo check --workspace`, `cargo test --workspace` (9 passed, 0 failed), and `cargo clippy --workspace --all-targets -- -D warnings` all completed successfully. The diagnostics example reported successful surface creation, surface destruction, and instance/loader teardown. Its window is intentionally short-lived because the example does not run an event loop. Physical-device inventory and queue-family selection are handled by M3.2/M3.3. This example still does not create a logical device or present a frame.


## 8. M3.2 — Physical-device and surface inventory

`VulkanDeviceInventory::query(&VulkanSurface)` enumerates the physical devices exposed by the live instance and creates a diagnostic snapshot for each one.

For each device, the snapshot records:

- Physical-device name, type, vendor ID, device ID, API version, and raw driver-version value.
- Device extension list and whether `VK_KHR_swapchain` is advertised.
- Vulkan 1.0 core features, printed as a complete structure and a smaller set of commonly inspected renderer features.
- Vulkan 1.1 core features, queried through `vkGetPhysicalDeviceFeatures2` with `PhysicalDeviceVulkan11Features` only when the physical device reports API 1.1 or newer. Devices below 1.1 report this feature set as unavailable.
- Every queue family's queue count, queue flags, timestamp-valid bits, minimum image-transfer granularity, and result of `vkGetPhysicalDeviceSurfaceSupportKHR` for this exact surface.
- Surface capabilities, supported formats, and present modes.

The raw driver-version value is retained without decoding because its representation is vendor-specific. The inventory is a snapshot and does not enable features or create a device. Its physical-device handles are non-owning and tied to the lifetime of the originating Vulkan instance.

Run:

```powershell
cargo run -p engine --example vulkan_device_inventory
```

The developer ran this diagnostic on Windows x64. The observed adapters were:

- NVIDIA GeForce MX130: API 1.4.312, `VK_KHR_swapchain` available, graphics and present support available on queue family 0, and nonempty surface format/present-mode lists.
- Intel UHD Graphics 620: API 1.0.50, `VK_KHR_swapchain` available, graphics and present support available on queue family 0, and nonempty surface format/present-mode lists. Its reported API version is below the engine's Vulkan 1.1 baseline and therefore it is not eligible for selection.

The inventory run is recorded, while the full workspace format/check/test/Clippy verification for the repaired M3.2 source remains pending. No logical device or swapchain is created in M3.2.

## 9. M3.3 — Physical-device and queue selection

`VulkanDeviceInventory::select_device()` evaluates every inventory entry and returns a `DeviceSelectionReport`. Each `DeviceEvaluation` preserves eligibility, selected state, proposed queue-family indices, and all rejection reasons.

The mandatory eligibility rules are:

1. Physical-device API version is Vulkan 1.1 or newer.
2. `VK_KHR_swapchain` is advertised by the physical device.
3. At least one queue family has a nonzero queue count and the graphics capability.
4. At least one queue family has a nonzero queue count and supports presentation to the exact inventory surface.
5. Surface format and present-mode lists are both nonempty.

A combined graphics/present queue family is preferred. Separate queue families are accepted when no combined family exists. Automatic adapter ranking prefers a combined queue family first, then uses physical-device type as a tie-breaker (discrete, integrated, virtual, CPU, other). Enumeration order is the final stable tie-breaker. Vendor ID, model name, and driver version are not preference criteria.

For debugging, `select_device_by_index(index)` selects only the requested inventory index. It never silently falls back to another adapter; a missing or ineligible requested index produces no selection while retaining the full evaluation report.

The selection policy only evaluates capabilities and returns borrowed references/indices. It does not create a logical device, request queues, enable device features, create a swapchain, or present a frame.

Run the combined inventory and selection diagnostic:

```powershell
cargo run -p engine --example vulkan_device_inventory
```

To force an inventory index for diagnostics:

```powershell
cargo run -p engine --example vulkan_device_inventory -- 0
```

The index is the zero-based order printed by that run; it is not a persistent adapter identifier.
