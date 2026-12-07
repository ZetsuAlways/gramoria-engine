# Test Strategy

**Status:** Initial strategy

## 1. Testing layers

### Unit tests

Use for deterministic logic that does not require a real window or
GPU: - Event translation and key mapping. - Configuration parsing. -
Resource metadata and asset metadata validation. - Math and transform
behavior once implemented.

### Integration tests

Use for subsystem boundaries: - Rust-to-C ABI calls. - Win32 window
creation and event delivery. - Vulkan instance/device initialization. -
Surface and swapchain creation. - Resource creation/destruction
sequences.

### Manual hardware tests

Required where behavior depends on the real Windows desktop, GPU driver,
or presentation path: - Window lifecycle, focus, resize, minimize,
restore. - GPU selection on hybrid graphics systems. - Actual surface
presentation. - Validation-layer output.

## 2. Milestone gates

-   M0: toolchain and workspace checks.
-   M1: native window and event handling.
-   M2: Vulkan instance and diagnostics.
-   M3: surface and device selection.
-   M4: deterministic clear-frame presentation.
-   M5: triangle/cube/mesh rendering.

A milestone is accepted only when its acceptance criteria are satisfied
and evidence is recorded.

## 3. Regression baseline

Maintain a minimal deterministic renderer test scene. As the renderer
grows, preserve the ability to run the simple clear-frame path
independently of advanced rendering features.

## 4. Failure handling

-   Log enough context to identify the failing subsystem and API result.
-   Avoid silently falling back to a different graphics API.
-   Distinguish unsupported hardware/driver capability from an engine
    bug.
-   Keep known issues in `KNOWN_ISSUES.md`.
