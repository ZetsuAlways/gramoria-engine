//! Raw FFI boundary for Gramoria's native Windows platform backend.
//!
//! This crate intentionally exposes C-compatible types and unsafe function
//! declarations only. Safe ownership and event conversion belong in the
//! higher-level `engine-platform` crate, which will be added to the workspace
//! when that wrapper is implemented.

use core::ffi::{c_char, c_void};

pub const PLATFORM_ABI_VERSION: u32 = 1;

// Status values are integers rather than Rust enums so unknown future values
// remain representable across the FFI boundary.
pub type PlatformStatus = i32;

pub const PLATFORM_STATUS_OK: PlatformStatus = 0;
pub const PLATFORM_STATUS_INVALID_ARGUMENT: PlatformStatus = 1;
pub const PLATFORM_STATUS_OUT_OF_MEMORY: PlatformStatus = 2;
pub const PLATFORM_STATUS_WIN32_ERROR: PlatformStatus = 3;
pub const PLATFORM_STATUS_WRONG_THREAD: PlatformStatus = 4;
pub const PLATFORM_STATUS_UNSUPPORTED: PlatformStatus = 5;

pub const PLATFORM_WINDOW_FLAG_RESIZABLE: u32 = 1 << 0;

pub const PLATFORM_EVENT_NONE: u32 = 0;
pub const PLATFORM_EVENT_CLOSE_REQUESTED: u32 = 1;
pub const PLATFORM_EVENT_RESIZED: u32 = 2;
pub const PLATFORM_EVENT_FOCUS_CHANGED: u32 = 3;
pub const PLATFORM_EVENT_KEY_DOWN: u32 = 4;
pub const PLATFORM_EVENT_KEY_UP: u32 = 5;
pub const PLATFORM_EVENT_MOUSE_MOVED: u32 = 6;
pub const PLATFORM_EVENT_MOUSE_BUTTON_DOWN: u32 = 7;
pub const PLATFORM_EVENT_MOUSE_BUTTON_UP: u32 = 8;
pub const PLATFORM_EVENT_MOUSE_WHEEL: u32 = 9;

pub const PLATFORM_EVENT_FLAG_KEY_REPEAT: u32 = 1 << 0;
pub const PLATFORM_EVENT_FLAG_MOUSE_HORIZONTAL_WHEEL: u32 = 1 << 1;

pub const PLATFORM_MODIFIER_SHIFT: u32 = 1 << 0;
pub const PLATFORM_MODIFIER_CONTROL: u32 = 1 << 1;
pub const PLATFORM_MODIFIER_ALT: u32 = 1 << 2;

pub const PLATFORM_MOUSE_BUTTON_LEFT: u32 = 1;
pub const PLATFORM_MOUSE_BUTTON_RIGHT: u32 = 2;
pub const PLATFORM_MOUSE_BUTTON_MIDDLE: u32 = 3;
pub const PLATFORM_MOUSE_BUTTON_X1: u32 = 4;
pub const PLATFORM_MOUSE_BUTTON_X2: u32 = 5;

/// Opaque native window. Its fields are owned and defined by the C backend.
#[repr(C)]
pub struct PlatformWindow {
    _private: [u8; 0],
}

/// Error details returned by the native backend.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformError {
    /// Duplicate of the function's returned status code.
    pub status: PlatformStatus,
    /// Native Win32 error code, or zero when not applicable.
    pub native_code: u32,
}

/// Window creation parameters. The title pointer is borrowed for the call only.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct PlatformWindowDesc {
    /// Must be set to `size_of::<PlatformWindowDesc>()`.
    pub struct_size: u32,
    /// Requested client-area width in pixels.
    pub width: u32,
    /// Requested client-area height in pixels.
    pub height: u32,
    /// UTF-8 title bytes; not required to be NUL-terminated.
    pub title_utf8: *const c_char,
    /// Number of bytes at `title_utf8`.
    pub title_length: u32,
    /// Bitmask of PLATFORM_WINDOW_FLAG_* values.
    pub flags: u32,
}

/// Flat event payload shared with the C backend.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformEvent {
    /// Must be set to `size_of::<PlatformEvent>()` by the caller.
    pub struct_size: u32,
    /// One of the PLATFORM_EVENT_* constants.
    pub event_type: u32,
    /// Event-specific bit flags.
    pub flags: u32,
    /// Client-space X coordinate or event-specific signed value.
    pub x: i32,
    /// Client-space Y coordinate.
    pub y: i32,
    /// Client-area width for resize events.
    pub width: u32,
    /// Client-area height for resize events.
    pub height: u32,
    /// Virtual-key code or mouse-button identifier.
    pub code: u32,
    /// Modifier-key bitmask.
    pub modifiers: u32,
    /// Signed value, used for wheel delta and focus state where applicable.
    pub value: i32,
}

unsafe extern "C" {
    /// Returns the ABI version compiled into the native C library.
    pub fn platform_abi_version() -> u32;

    /// Creates a window and writes its owned opaque handle to `out_window`.
    ///
    /// # Safety
    /// `desc` and `out_window` must be valid for reads/writes respectively;
    /// `desc` must describe a valid UTF-8 title buffer for the duration of
    /// this call. `out_error` may be null.
    pub fn platform_window_create(
        desc: *const PlatformWindowDesc,
        out_window: *mut *mut PlatformWindow,
        out_error: *mut PlatformError,
    ) -> PlatformStatus;

    /// Pumps native messages and returns at most one translated event.
    ///
    /// # Safety
    /// `window`, `out_event`, and `out_has_event` must be valid; `window`
    /// must be a live handle created on the calling thread. `out_error`
    /// may be null.
    pub fn platform_window_poll_event(
        window: *mut PlatformWindow,
        out_event: *mut PlatformEvent,
        out_has_event: *mut i32,
        out_error: *mut PlatformError,
    ) -> PlatformStatus;

    /// Reads the sticky close-request state without consuming it.
    ///
    /// # Safety
    /// `window` must be a live handle created on the calling thread and
    /// `out_should_close` must be valid for writes. `out_error` may be null.
    pub fn platform_window_should_close(
        window: *mut PlatformWindow,
        out_should_close: *mut i32,
        out_error: *mut PlatformError,
    ) -> PlatformStatus;

    /// Returns borrowed HWND and HINSTANCE values for Vulkan surface creation.
    ///
    /// # Safety
    /// `window` must be a live handle created on the calling thread;
    /// both output pointers must be valid for writes. Returned handles remain
    /// valid only until the window is destroyed. `out_error` may be null.
    pub fn platform_window_get_native_handles(
        window: *mut PlatformWindow,
        out_hwnd: *mut *mut c_void,
        out_hinstance: *mut *mut c_void,
        out_error: *mut PlatformError,
    ) -> PlatformStatus;

    /// Destroys the window. The opaque handle becomes invalid after success.
    ///
    /// # Safety
    /// `window` must be a live handle created on the calling thread and must
    /// not be used or destroyed again after this call succeeds.
    pub fn platform_window_destroy(
        window: *mut PlatformWindow,
        out_error: *mut PlatformError,
    ) -> PlatformStatus;
}

/// Safe, side-effect-free access to the native ABI version.
pub fn abi_version() -> u32 {
    // SAFETY: This function takes no pointers and has no preconditions.
    unsafe { platform_abi_version() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::mem::{align_of, size_of};

    #[test]
    fn native_abi_version_matches() {
        assert_eq!(abi_version(), PLATFORM_ABI_VERSION);
    }

    #[test]
    fn shared_struct_layout_matches_windows_x64_contract() {
        assert_eq!(size_of::<PlatformError>(), 8);
        assert_eq!(align_of::<PlatformError>(), 4);

        assert_eq!(size_of::<PlatformWindowDesc>(), 32);
        assert_eq!(align_of::<PlatformWindowDesc>(), 8);

        assert_eq!(size_of::<PlatformEvent>(), 40);
        assert_eq!(align_of::<PlatformEvent>(), 4);
    }
}
