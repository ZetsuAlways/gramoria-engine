# Known Issues and Unverified Items

**Last reviewed:** 2026-12-08

This file tracks unresolved technical questions and behaviors that have not yet been verified on the target environment. An item is resolved only when its stated evidence is recorded.

## Open / unverified

| ID | Item | Impact | Next action |
|---|---|---|---|
| KI-002 | Device-level `VK_KHR_swapchain` support is unverified. | A selected device may not support presentation. | Query device extensions in the Vulkan prototype. |
| KI-003 | Win32 surface presentation support is unverified. | No queue may be able to present to a created surface on a selected adapter. | Create the surface and query queue-family presentation support. |
| KI-004 | Swapchain creation and clear-frame presentation are unverified. | The M4 acceptance gate is not met. | Complete M3, then implement and test M4. |
| KI-005 | Runtime behavior of the minimal Win32 probe is not separately recorded. | Compile/link success does not prove visible window behavior. | Confirm the probe window appears and closes normally, if this was not already observed. |
| KI-006 | Initial window sizing uses system DPI rather than the eventual window monitor DPI. | Client-area dimensions may be inaccurate when the initial window is placed on a monitor with a different scale factor. | Verify on mixed-DPI monitors and revise creation/placement sizing before claiming DPI correctness. |
| KI-007 | WM_QUIT is consumed by the first window polled on its thread. | A future multi-window application could notify only one window of thread shutdown. | Move thread-quit handling to an application/thread-level platform pump before multi-window support. |
| KI-008 | End-to-end event, thread-affinity, and DPI behavior of the safe platform wrapper is not fully evidenced. | Individual lifecycle or input events may still be missing or incorrectly translated. | Run the documented Win32 smoke test and record the observed event sequence on Windows x64 GNU. |\n| KI-010 | M3.2 physical-device inventory implementation has not yet been built and run on the target Windows machine. | Ash API usage or actual device/surface queries may still expose compile-time or runtime issues. | Run the documented `vulkan_device_inventory` example and record its full output. |



## Resolved / observed

- M3.1 Win32 Vulkan surface creation and teardown were verified on Windows x64. The developer ran formatting check, workspace check, all workspace tests (9 passed, 0 failed), Clippy with warnings denied, and `vulkan_surface_diagnostics`; output confirmed successful surface creation/destruction and instance/loader teardown. The diagnostic window is intentionally short-lived. This does not yet verify physical-device presentation support or frame presentation.

- M2.2 Vulkan instance lifecycle was verified on Windows x64: the diagnostics example created the instance, reported Vulkan API 1.1.0, reported the Khronos validation layer and debug-utils as enabled, and completed instance/debug-messenger teardown. No validation messages appeared in the supplied output.

- Cargo `cc` build-script compiler selection was verified in verbose build output; the developer confirmed the UCRT64 toolchain directory is on `PATH`.
- The committed `Cargo.lock` includes both platform crates and the resolved `cc` build dependency graph.
- The Git repository has an initial commit and subsequent documentation commits on `main`.
- The Rust toolchain file was corrected to use the stable channel.
- `cargo check --workspace` succeeded (reported during environment setup).
- UCRT64 GCC and G++ executables were found.
- G++ version `16.2.0` was reported.
- The minimal Win32 C probe compiled and linked against `user32`.
- Vulkan loader summary enumerated NVIDIA GeForce MX130 and Intel UHD Graphics 620.
- M2.1 Vulkan loader discovery was built and run on Windows x64; `cargo clippy --workspace --all-targets -- -D warnings` passed, workspace tests passed (9 passed, 0 failed), and the diagnostics example reported Vulkan loader 1.4.363 with Win32 surface extensions, debug-utils, and Khronos validation available.
- The Vulkan summary listed `VK_KHR_surface`, `VK_KHR_win32_surface`, `VK_EXT_debug_utils`, and the Khronos validation layer.

## Issue policy

Do not close an issue merely because code was written or a prerequisite was observed. Close it only after the relevant behavior has been tested and the evidence is recorded. If an item is deferred, retain it and document the reason.
