# Platform Backend

**Status:** ABI v1 is implemented and tested at the FFI/layout level. The safe Rust wrapper is part of the workspace, and the developer reported successful workspace checks and tests before the latest M1.3 lifecycle-guard change. End-to-end event delivery, thread-affinity, and DPI behavior still require recorded verification.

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
- Rust's safe `engine-platform` wrapper uniquely owns the opaque `PlatformWindow` handle.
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

The initial backend selects **Per-Monitor V2** process DPI awareness before creating its first window. This requires Windows 10 version 1703 or later. If the host process has already selected a different DPI-awareness mode (for example, through its application manifest), window creation reports `PLATFORM_STATUS_UNSUPPORTED` rather than silently changing coordinate behavior. The process-wide policy must eventually move to the game executable's application manifest when the executable packaging is established.

Requested width and height describe the client area in physical pixels. The backend adjusts the outer window rectangle for the active system DPI and responds to `WM_DPICHANGED` by applying Windows' suggested outer rectangle. Runtime verification on a multi-monitor setup remains outstanding.

### Event polling

`platform_window_poll_event` is non-blocking and returns at most one translated event per call. It first checks the thread's `WM_QUIT` message, then returns one pending lifecycle event if available, then processes posted messages for the window.

Win32 sends some lifecycle messages synchronously while the message pump is running. The window procedure stores resize and focus notifications in a bounded pending-event array with a capacity of 32. Consecutive pending resize notifications are coalesced so only the newest client size remains. If the queue is full, the backend drops an older resize notification first; if none exists, it drops the oldest pending event. The dropped-event counter is currently internal and is not exposed through ABI v1.

Close requests use a separate sticky flag rather than the bounded queue, so queue overflow cannot discard the close notification. Keyboard and mouse messages are translated and returned directly from the message pump. Minimize may report a zero-sized client area; renderer code must defer swapchain creation/recreation until the client area is non-zero.

The current `WM_QUIT` handling is per-window polling even though `WM_QUIT` belongs to a thread queue. This is acceptable for the current single-window smoke test but is a known multi-window limitation (see the known-issues log).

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

Keyboard codes are Win32 virtual-key values. Mouse button codes are left=1, right=2, middle=3, X1=4, and X2=5. Modifier bits are Shift=bit 0, Control=bit 1, and Alt=bit 2. Event flag bit 0 indicates a repeated key-down; bit 1 indicates a horizontal wheel event. Wheel values are signed Win32 wheel deltas (normally multiples of `WHEEL_DELTA`); the backend does not convert them into abstract lines or pixels.

### Native handles

`platform_window_get_native_handles` returns borrowed `HWND` and `HINSTANCE` values as opaque pointers. They remain valid until the window is destroyed and are intended for the Vulkan Win32 surface creation path only.

### Thread and lifetime rules

- A window is created, polled, queried, and destroyed on the same OS thread.
- The opaque handle is owned by exactly one Rust wrapper.
- The safe wrapper must not implement `Send` or `Sync`.
- A successful destroy invalidates the native pointer; it must never be used or destroyed again.
- Null handling is explicit: required pointers produce `PLATFORM_STATUS_INVALID_ARGUMENT`; `out_error` may be null.

## 5. Rust integration

The workspace contains `engine-platform-sys` for raw FFI declarations/native C compilation and `engine-platform` for the safe Rust interface. The safe wrapper owns the opaque handle, exposes typed window events and errors, and is intentionally neither `Send` nor `Sync`. Native handles are exposed through a borrowed wrapper for the Vulkan Win32 surface path. The developer reported successful workspace compilation and tests before the M1.3 lifecycle-guard change; the new destroyed-window regression test and full runtime behavior still require verification.

The safe layer owns the opaque handle, exposes Rust error/event types, and prevents cross-thread movement. Gameplay and renderer code must not call Win32 functions directly.

## 6. Build approach

Compile native C from `crates/engine-platform-sys/build.rs` using the `cc` crate. The build script currently restricts this initial backend to Windows x86_64 and compiles the ABI translation unit.

The C translation unit implements the Win32 window lifecycle and message translation. The build script links `user32` and compiles the backend through the `cc` crate. The implementation uses Win32 APIs directly and introduces no SDL3 or GLFW dependency.

The developer ran `cargo check -p engine-platform-sys -vv` successfully and `cargo test -p engine-platform-sys` with 2 passing tests. Cargo reported the `user32` and static backend link directives, and the test executable linked successfully. These checks verify compilation/link integration and ABI/layout tests, not actual window creation, message delivery, or DPI behavior. Runtime verification on Windows remains required.

## 7. Testing

M1 platform verification will include:

- C/Rust ABI version and structure-layout agreement (M1.1 tests reported passing on Windows x64 GNU).
- Safe wrapper construction, event decoding, explicit destruction, and drop behavior.
- Window creation and destruction.
- Event delivery for close, resize, focus, keyboard, and mouse.
- Correct behavior when the OS message queue contains multiple events.
- Minimize/restore and zero-sized client-area handling.
- Thread-affinity and shutdown behavior.

A visible native window and repeatable event behavior must be verified on Windows before M1 is accepted.

## 8. Future platforms

Linux is a future target. Add it through a separate platform backend while preserving the engine-facing interface where practical. Do not add speculative cross-platform abstractions before the Win32 backend establishes the actual requirements.
