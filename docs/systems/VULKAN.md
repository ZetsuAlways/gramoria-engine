# Vulkan Runtime

**Status:** M2.1 loader discovery is implemented; Windows build and runtime verification are pending.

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

## 3. Current loader discovery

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

The diagnostics example does not create a Vulkan instance, surface, physical device, logical device, or swapchain. Global extension availability does not prove that a physical device supports a device extension or can present to a particular surface.

## 4. Ownership and unsafe boundary

- `VulkanLoader` owns `ash::Entry`.
- `Entry` must outlive every `ash::Instance` and dispatch object created from it.
- Ash Vulkan calls are unsafe at the API boundary; each unsafe block must document why its loader entry point and arguments are valid.
- The loader and capability snapshot are immutable after construction. Re-enumeration can be added later if a concrete runtime requirement appears.
- Instance and debug messenger ownership will be introduced in the next M2 slice. Do not store raw Vulkan handles without an explicit owner and destruction path.

## 5. Next M2 slice

The next implementation step creates an instance with application/engine metadata and a Vulkan 1.1 requested API version, enables the required Win32 surface extensions only when advertised, and conditionally enables validation/debug-utils support. The debug messenger must be destroyed before the instance, and the instance before the loader.

## 6. Verification

Run the commands in [Build and Test](../BUILD_AND_TEST.md). The pure capability tests do not require a Vulkan driver; the diagnostics example does require a loadable system Vulkan loader. Record the actual output from the target Windows machine before marking loader enumeration verified.
