# Known Issues and Unverified Items

**Last reviewed:** 2026-12-07

This file tracks unresolved technical questions and behaviors that have not yet been verified on the target environment. An item is resolved only when its stated evidence is recorded.

## Open / unverified

| ID | Item | Impact | Next action |
|---|---|---|---|
| KI-001 | Cargo `cc` build-script compiler selection is not verified. | Native C compilation may use an unintended compiler. | When the platform sys crate/build script is introduced, inspect verbose Cargo output and confirm UCRT64 GCC selection. |
| KI-002 | Device-level `VK_KHR_swapchain` support is unverified. | A selected device may not support presentation. | Query device extensions in the Vulkan prototype. |
| KI-003 | Win32 surface presentation support is unverified. | No queue may be able to present to the created surface on a selected adapter. | Create the surface and query queue-family presentation support. |
| KI-004 | Swapchain creation and clear-frame presentation are unverified. | The M4 acceptance gate is not met. | Complete M3, then implement and test M4. |
| KI-005 | Runtime behavior of the minimal Win32 probe is not separately recorded. | Compile/link success does not prove visible window behavior. | Confirm the probe window appears and closes normally, if this was not already observed. |
| KI-006 | Initial window sizing uses system DPI rather than the eventual window monitor DPI. | Client-area dimensions may be inaccurate when the initial window is placed on a monitor with a different scale factor. | Verify on mixed-DPI monitors and revise creation/placement sizing before claiming DPI correctness. |
| KI-007 | WM_QUIT is consumed by the first window polled on its thread. | A future multi-window application could notify only one window of thread shutdown. | Move thread-quit handling to an application/thread-level platform pump before multi-window support. |
| KI-008 | The safe engine-platform wrapper has been added but has not been compiled or tested. | Type/API or FFI integration issues may remain. | Run cargo fmt --all -- --check, cargo check --workspace, and cargo test --workspace on Windows x64 GNU. |
| KI-009 | Cargo.lock does not yet include the platform crates and resolved cc dependency graph. | Reproducible workspace builds are not fully captured by the committed lockfile. | Run cargo check --workspace, review the generated lockfile, and commit it. |

## Resolved / observed

- The Git repository has an initial commit and subsequent documentation commits on `main`.
- The Rust toolchain file was corrected to use the stable channel.
- `cargo check --workspace` succeeded (reported during environment setup).
- UCRT64 GCC and G++ executables were found.
- G++ version `16.2.0` was reported.
- The minimal Win32 C probe compiled and linked against `user32`.
- Vulkan loader summary enumerated NVIDIA GeForce MX130 and Intel UHD Graphics 620.
- The Vulkan summary listed `VK_KHR_surface`, `VK_KHR_win32_surface`, `VK_EXT_debug_utils`, and the Khronos validation layer.

## Issue policy

Do not close an issue merely because code was written or a prerequisite was observed. Close it only after the relevant behavior has been tested and the evidence is recorded. If an item is deferred, retain it and document the reason.
