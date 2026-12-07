# Test Strategy

**Status:** Initial strategy

## 1. Testing layers

### Unit tests

Use unit tests for deterministic logic that does not require a real window or GPU, including:

- Event translation and key mapping.
- Configuration parsing.
- Resource and asset metadata validation.
- Math and transform behavior once implemented.

### Integration tests

Use integration tests for subsystem boundaries, including:

- Rust-to-C ABI calls.
- Win32 window creation and event delivery.
- Vulkan instance and device initialization.
- Surface and swapchain creation.
- Resource creation and destruction sequences.

### Manual hardware tests

Manual tests are required where behavior depends on the Windows desktop, GPU driver, or presentation path:

- Window lifecycle, focus, resize, minimize, and restore.
- GPU selection on hybrid-graphics systems.
- Actual Win32 surface presentation.
- Vulkan validation-layer output.

## 2. Milestone gates

- **M0:** Toolchain and workspace checks.
- **M1:** Native window and event handling.
- **M2:** Vulkan instance and diagnostics.
- **M3:** Surface creation and physical-device selection.
- **M4:** Deterministic clear-frame presentation.
- **M5:** Triangle, cube, and basic mesh rendering.

A milestone is accepted only when its acceptance criteria are satisfied and evidence is recorded in the milestone log.

## 3. Regression baseline

Maintain a minimal deterministic renderer test scene. As the renderer grows, preserve the ability to run the simple clear-frame path independently of advanced rendering features.

## 4. Failure handling

- Log enough context to identify the failing subsystem and API result.
- Avoid silently falling back to a different graphics API.
- Distinguish unsupported hardware/driver capability from an engine bug.
- Keep unresolved items in [Known Issues](../development/KNOWN_ISSUES.md).
- Record exact test commands, environment, and relevant output.

## 5. Current verification boundary

The environment inventory and basic Win32 C compile/link probe have been reported. The engine's own window lifecycle, FFI integration, Vulkan surface compatibility, swapchain creation, and frame presentation remain unverified. Do not treat environment checks as renderer acceptance evidence.
