# Platform Backend

**Status:** ABI foundation specified; Win32 runtime implementation not started.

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
- Rust receives an opaque `PlatformWindow` handle through the future safe `engine-platform` wrapper.
- The owner of the opaque handle is responsible for destroying it exactly once.
- Window creation, message pumping, native-handle access, and destruction must occur on the creating thread.
- Native handles returned for Vulkan surface creation are borrowed; they do not transfer ownership to Rust or Vulkan.
- Do not pass Rust-owned strings, vectors, or complex objects across the C ABI.

## 4. ABI v1 contract

The raw declarations and native header live in:

- `crates/engine-platform-sys/src/lib.rs`
- `native/platform/win32/platform_win32.h`
- `native/platform/win32/platform_win32.c`

The ABI uses `extern "C"` / `__cdecl`, fixed-width integer values, and an opaque window pointer. The ABI version is currently `1`.

### Status and errors

| Value | Status |
|---:|---|
| 0 | `PLATFORM_STATUS_OK` |
| 1 | `PLATFORM_STATUS_INVALID_ARGUMENT` |
| 2 | `PLATFORM_STATUS_OUT_OF_MEMORY` |
| 3 | `PLATFORM_STATUS_WIN32_ERROR` |
| 4 | `PLATFORM_STATUS_WRONG_THREAD` |
| 5 | `PLATFORM_STATUS_UNSUPPORTED` |

Every fallible function returns a status. An optional `PlatformError*` output receives the same status and the native Win32 error code when applicable. A null error-output pointer is permitted.

### Shared structures

All shared structures begin with `struct_size` where versioned input/output growth is expected.

| Structure | Windows x64 size | Alignment |
|---|---:|---:|
| `PlatformError` | 8 bytes | 4 bytes |
| `PlatformWindowDesc` | 32 bytes | 8 bytes |
| `PlatformEvent` | 40 bytes | 4 bytes |

The C translation unit contains compile-time layout assertions. Rust tests check the corresponding `#[repr(C)]` sizes and alignments. The initial build target is Windows x64 only.

### Window creation

- `PlatformWindowDesc.width` and `height` request client-area dimensions in pixels.
- `title_utf8` points to UTF-8 bytes; `title_length` is the byte count. A terminating NUL is not required.
- The title buffer is borrowed only during `platform_window_create`; the C backend must not retain the pointer.
- `struct_size` must equal the caller's structure size.
- `out_window` is required and is initialized to null before creation begins.
- `PLATFORM_WINDOW_FLAG_RESIZABLE` enables a resizable window. Unknown flag bits are rejected in ABI v1.

The process DPI-awareness policy and the exact conversion between requested pixel dimensions and Win32 DPI behavior remain open and must be decided before the window implementation is accepted.

### Event polling

`platform_window_poll_event` is non-blocking and returns at most one translated event per call. The implementation pumps native messages until it finds one event represented by the ABI or the OS message queue is empty. It does not add a second fixed-capacity event ring, so there is no engine-side queue-overflow policy in ABI v1.

The event payload uses these conventions:

| Event | Payload |
|---|---|
| Close requested | `event_type` only; the window remains alive |
| Resized | `width` and `height` are the client-area dimensions |
| Focus changed | `value` is 1 for focused and 0 for unfocused |
| Key down/up | `code` is the Win32 virtual-key code; `flags` carries repeat state |
| Mouse moved | `x` and `y` are client-area coordinates |
| Mouse button down/up | `code` identifies the button; `x` and `y` are client coordinates |
| Mouse wheel | `value` is the signed wheel delta |

`out_has_event` is an integer boolean (0 or 1). A close request is sticky and can also be queried through `platform_window_should_close`; polling the event does not clear the close state. The caller decides when to destroy the window.

Keyboard mapping, mouse-button numbering, modifier bits, and repeat-flag masks must be documented alongside their implementation before input events are considered complete.

### Native handles

`platform_window_get_native_handles` returns borrowed `HWND` and `HINSTANCE` values as opaque pointers. They remain valid until the window is destroyed and are intended for the Vulkan Win32 surface creation path only.

### Thread and lifetime rules

- A window is created, polled, queried, and destroyed on the same OS thread.
- The opaque handle is owned by exactly one Rust wrapper.
- The safe wrapper must not implement `Send` or `Sync`.
- A successful destroy invalidates the native pointer; it must never be used or destroyed again.
- Null handling is explicit: required pointers produce `PLATFORM_STATUS_INVALID_ARGUMENT`; `out_error` may be null.

## 5. Rust integration

The workspace now contains the low-level `engine-platform-sys` crate for FFI declarations and native C compilation. The safe `engine-platform` wrapper remains a later M1 task; its existing placeholder manifest is intentionally not part of the workspace yet.

The safe layer will own the opaque handle, expose Rust error/event types, and prevent cross-thread movement. Gameplay and renderer code must not call Win32 functions directly.

## 6. Build approach

Compile native C from `crates/engine-platform-sys/build.rs` using the `cc` crate. The build script currently restricts this initial backend to Windows x86_64 and compiles the ABI translation unit.

The first C translation unit only validates the ABI version and shared structure layout. Win32 API calls and the `user32` link dependency will be added with window creation in the next implementation step.

Verify that Cargo invokes the intended MSYS2 UCRT64 GCC using verbose build output. The compiler selection is not yet verified.

## 7. Testing

M1 platform verification will include:

- C/Rust ABI version and structure-layout agreement.
- Window creation and destruction.
- Event delivery for close, resize, focus, keyboard, and mouse.
- Correct behavior when the OS message queue contains multiple events.
- Minimize/restore and zero-sized client-area handling.
- Thread-affinity and shutdown behavior.

A visible native window and repeatable event behavior must be verified on Windows before M1 is accepted.

## 8. Future platforms

Linux is a future target. Add it through a separate platform backend while preserving the engine-facing interface where practical. Do not add speculative cross-platform abstractions before the Win32 backend establishes the actual requirements.
