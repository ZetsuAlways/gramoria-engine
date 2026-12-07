# Engine Core

**Status:** Design outline; implementation not started.

## 1. Purpose

The engine core coordinates application startup, subsystem ownership, and the main loop. It provides the Rust-side foundation that connects the platform backend and renderer without exposing their low-level details to game code.

The initial implementation should remain a modular monolith. Separate crates or processes only when a concrete boundary justifies the added complexity.

## 2. Responsibilities

The engine core is expected to own or coordinate:

- Application configuration and lifecycle.
- Startup and orderly shutdown of engine subsystems.
- Main-loop orchestration and frame pacing policy.
- High-level platform and renderer interfaces.
- Shared engine diagnostics and error propagation.
- The initial scene/application handoff.

## 3. Boundaries

- Rust owns the engine runtime and high-level subsystem orchestration.
- Win32 calls remain inside the C platform backend and its low-level Rust FFI wrapper.
- Vulkan calls and GPU resource ownership remain inside the renderer boundary.
- Game-specific rules belong to the game layer, not the platform or renderer.
- Standalone C++ tools are build-time/development tools, not part of the runtime loop.

The core must not expose raw `HWND`, Vulkan handles, or native pointers to gameplay-facing APIs.

## 4. Lifecycle outline

The intended high-level lifecycle is:

1. Read configuration and initialize diagnostics.
2. Initialize the platform backend and create the native window.
3. Initialize Vulkan and connect it to the platform surface.
4. Select a compatible physical device and queues.
5. Create the swapchain and renderer frame resources.
6. Enter the main loop only after required startup stages succeed.
7. Process platform events and coordinate frame work.
8. Stop new work, wait for required GPU work to finish, and destroy resources in dependency order.
9. Destroy the native window and release platform resources.

This is a target sequence, not implemented behavior. Exact shutdown ownership and frame scheduling remain to be specified during implementation.

## 5. Error handling

Subsystem boundaries should return typed errors with enough context to identify the failing stage. Initialization must fail clearly rather than silently switching to a different graphics API or hiding unsupported hardware requirements.

## 6. Testing

The core should eventually have tests for:

- Configuration and startup-state logic that does not require a GPU.
- Subsystem initialization failure propagation.
- Main-loop exit behavior.
- Deterministic shutdown ordering where it can be tested independently.

## 7. Open design questions

- Exact application configuration format.
- Logging/tracing setup and ownership.
- Main-loop timing and fixed/variable update policy.
- Whether the initial engine crate remains the long-term facade or is split after M1/M2.

Do not resolve these questions by introducing abstractions before a concrete implementation need exists.
