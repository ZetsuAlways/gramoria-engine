# Platform Backend

**Status:** Design outline; implementation not started.

## 1. Purpose

The platform backend provides the operating-system boundary required by the engine. The first backend targets Windows x64 and uses native Win32 APIs implemented in C.

Rust owns the high-level platform interface. C owns the Win32-specific implementation behind a narrow C ABI.

## 2. Initial responsibilities

The Win32 backend is expected to provide:

- Native window creation and destruction.
- A message pump on the window-owning thread.
- Close, resize, focus, keyboard, and mouse event translation.
- Access to opaque native handles needed by Vulkan surface creation.
- Basic window dimensions and lifecycle state.

Do not introduce SDL3 or GLFW into the initial Windows backend.

## 3. Boundary and ownership

- Win32 types such as `HWND` and `HINSTANCE` remain inside the native C implementation or the low-level FFI boundary.
- The C ABI uses fixed-width integer types and explicitly documented structure layouts.
- Rust receives an opaque platform-window handle through a safe wrapper.
- The owner of the opaque handle is responsible for destroying it exactly once.
- Window creation, message pumping, and destruction are expected to follow Win32 thread-affinity rules. Exact API enforcement remains to be designed.
- Do not pass Rust-owned strings, vectors, or complex objects across the C ABI.

## 4. ABI contract to define before implementation

The first ABI must document:

- Function calling convention and symbol visibility.
- Structure size, alignment, field widths, and versioning policy.
- UTF-8 title conversion and failure reporting.
- Null-pointer behavior and ownership of returned handles.
- Event queue capacity and overflow behavior.
- Whether polling is non-blocking and how the message pump is serviced.
- Main-thread/window-thread requirements.
- Resize, minimize, restore, DPI, and keyboard-repeat semantics.

The API sketch in the architecture document is illustrative only; it is not yet a finalized ABI.

## 5. Rust integration

The planned Rust boundary has two conceptual layers:

- A low-level platform sys layer for FFI declarations and native C compilation.
- A safe platform layer that owns the opaque handle and translates native events into Rust types.

The corresponding directories exist in the repository history/working tree plan, but their manifests and implementation must be inspected before they are added to the workspace or used.

## 6. Build approach

Compile native C from a Cargo build script using the `cc` crate. Verify that Cargo invokes the intended MSYS2 UCRT64 GCC. Link the required Windows system libraries explicitly.

The standalone compiler probe only verifies basic compiler/linker availability. It does not verify the engine ABI or runtime window behavior.

## 7. Testing

Required platform tests include:

- C/Rust ABI layout agreement.
- Window creation and destruction.
- Event delivery for close, resize, focus, keyboard, and mouse.
- Correct behavior when the event buffer is full.
- Minimize/restore and zero-sized client area handling.
- Thread-affinity and shutdown behavior.

A visible native window and repeatable event behavior must be verified on Windows before M1 is accepted.

## 8. Future platforms

Linux is a future target. Add it through a separate platform backend while preserving the engine-facing interface where practical. Do not add speculative cross-platform abstractions before the Win32 backend establishes the actual requirements.
