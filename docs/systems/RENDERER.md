# Vulkan Renderer

**Status:** Design outline; implementation not started.

## 1. Purpose

The renderer owns graphics initialization, device selection, GPU resources, frame submission, and presentation. The implementation uses Vulkan directly through Rust's `ash` bindings.

Do not use `wgpu` or silently fall back to another graphics API.

## 2. Initial baseline

- Vulkan 1.1 is the proposed minimum runtime baseline and remains subject to prototype validation.
- Query the loader version, physical-device API version, driver, extensions, features, queues, memory properties, and surface capabilities.
- Treat newer Vulkan features as optional and enable them only after checking support.
- Use `VK_KHR_surface` and `VK_KHR_win32_surface` for the initial Win32 surface path.
- Verify device-level `VK_KHR_swapchain` support before logical-device creation.
- Use `VK_EXT_debug_utils` and `VK_LAYER_KHRONOS_validation` in development when available.

The installed Vulkan SDK version is not evidence that a physical device supports a feature.

## 3. Responsibilities

The renderer is expected to own:

- Vulkan loader and instance initialization.
- Debug messenger setup and diagnostic collection.
- Win32 surface creation using native handles provided by the platform boundary.
- Physical-device and queue-family evaluation.
- Logical-device and queue creation.
- Swapchain and swapchain-dependent resources.
- Command pools/buffers and synchronization objects.
- Graphics pipelines, shader modules, buffers, images, and resource lifetimes.
- Frame submission and presentation.

Scene/gameplay code should interact through renderer-facing abstractions rather than raw Vulkan handles.

## 4. Initialization sequence

1. Load Vulkan through `ash` and query loader support.
2. Enumerate instance extensions and layers.
3. Create the instance with the required surface extensions.
4. Enable validation/debug utilities when available in development.
5. Create the Win32 surface after the native window exists.
6. Enumerate physical devices and query required properties, extensions, features, and queues.
7. Find a device and queue configuration that supports both graphics and presentation to the actual surface.
8. Query surface capabilities, formats, and present modes.
9. Create the logical device and swapchain.
10. Create image views, command resources, and synchronization objects.
11. Present a deterministic clear-only frame.

## 5. Resource lifetime and synchronization

- Keep ownership and destruction order explicit.
- Do not destroy resources while submitted GPU work may still reference them.
- Track acquired swapchain image indices separately from frame-in-flight indices.
- Reuse fences only after the work they track has completed.
- Handle out-of-date and suboptimal swapchains, resize, minimize/restore, and zero-sized framebuffer conditions.
- Destroy swapchain-dependent resources before the swapchain; destroy the surface before the native window; release device resources before the logical device and instance.
- Start with a simple one-frame path. Add multiple frames in flight only after the initial path is validated.

## 6. First rendering progression

1. Deterministic clear-only frame.
2. Triangle.
3. Depth-tested cube.
4. Textured mesh.
5. Camera and transforms.

Use GLSL compiled to SPIR-V. Defer advanced rendering features until the basic presentation path is stable.

## 7. GPU selection policy

Do not select the first enumerated physical device by assumption. Evaluate the actual requirements and provide a way to identify or explicitly select an adapter for hybrid-GPU debugging.

The NVIDIA GeForce MX130 is the current development candidate based on its reported API version, but it is not considered presentation-capable until the actual Win32 surface and swapchain path succeeds.

## 8. Testing and acceptance

The renderer's first major gate requires:

- A compatible physical device and graphics/presentation queue selection.
- Successful Win32 surface and swapchain creation.
- A deterministic clear-only frame presented to the window.
- Correct resize and shutdown behavior.
- No unresolved Vulkan validation errors in the milestone test path.

Device-level swapchain support, surface compatibility, and frame presentation remain unverified.
