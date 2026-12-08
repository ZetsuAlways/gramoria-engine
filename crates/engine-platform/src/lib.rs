//! Safe, thread-affine wrapper around Gramoria's native platform backend.

use core::ffi::c_void;
use core::marker::PhantomData;
use core::ptr::NonNull;
use std::rc::Rc;

use engine_platform_sys as sys;

/// Modifier bits shared with the native input backend.
pub const MODIFIER_SHIFT: u32 = 1 << 0;
pub const MODIFIER_CONTROL: u32 = 1 << 1;
pub const MODIFIER_ALT: u32 = 1 << 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowConfig {
    pub title: String,
    pub width: u32,
    pub height: u32,
    pub resizable: bool,
}

impl WindowConfig {
    pub fn new(title: impl Into<String>, width: u32, height: u32) -> Self {
        Self {
            title: title.into(),
            width,
            height,
            resizable: true,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PlatformError {
    pub status: i32,
    pub native_code: u32,
}

impl PlatformError {
    fn from_native(status: i32, error: sys::PlatformError) -> Self {
        Self {
            status: if status == sys::PLATFORM_STATUS_OK {
                error.status
            } else {
                status
            },
            native_code: error.native_code,
        }
    }

    fn invalid_argument() -> Self {
        Self {
            status: sys::PLATFORM_STATUS_INVALID_ARGUMENT,
            native_code: 87,
        }
    }

    fn destroyed_window() -> Self {
        Self {
            status: sys::PLATFORM_STATUS_INVALID_ARGUMENT,
            native_code: 0,
        }
    }

    fn malformed_abi() -> Self {
        Self {
            status: sys::PLATFORM_STATUS_WIN32_ERROR,
            native_code: 0,
        }
    }

    pub fn status_name(self) -> &'static str {
        match self.status {
            sys::PLATFORM_STATUS_OK => "ok",
            sys::PLATFORM_STATUS_INVALID_ARGUMENT => "invalid argument",
            sys::PLATFORM_STATUS_OUT_OF_MEMORY => "out of memory",
            sys::PLATFORM_STATUS_WIN32_ERROR => "Win32 error",
            sys::PLATFORM_STATUS_WRONG_THREAD => "wrong thread",
            sys::PLATFORM_STATUS_UNSUPPORTED => "unsupported",
            _ => "unknown platform error",
        }
    }
}

impl core::fmt::Display for PlatformError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "{} (status {}, native code {})",
            self.status_name(),
            self.status,
            self.native_code
        )
    }
}

impl std::error::Error for PlatformError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    X1,
    X2,
    Unknown(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowEvent {
    CloseRequested,
    Resized {
        width: u32,
        height: u32,
    },
    FocusChanged {
        focused: bool,
    },
    KeyDown {
        virtual_key: u32,
        modifiers: u32,
        repeat: bool,
    },
    KeyUp {
        virtual_key: u32,
        modifiers: u32,
    },
    MouseMoved {
        x: i32,
        y: i32,
        modifiers: u32,
    },
    MouseButton {
        button: MouseButton,
        pressed: bool,
        x: i32,
        y: i32,
        modifiers: u32,
    },
    MouseWheel {
        x: i32,
        y: i32,
        delta: i32,
        horizontal: bool,
        modifiers: u32,
    },
    Unknown(sys::PlatformEvent),
}

/// Borrowed Win32 handles. Their validity is bounded by the originating Window.
pub struct NativeWindowHandles<'window> {
    hwnd: NonNull<c_void>,
    hinstance: NonNull<c_void>,
    _window: PhantomData<&'window Window>,
}

impl NativeWindowHandles<'_> {
    pub fn hwnd(&self) -> *mut c_void {
        self.hwnd.as_ptr()
    }
    pub fn hinstance(&self) -> *mut c_void {
        self.hinstance.as_ptr()
    }
}

/// Owned native window. Rc phantom data makes this type neither Send nor Sync.
pub struct Window {
    handle: Option<NonNull<sys::PlatformWindow>>,
    _thread_affinity: PhantomData<Rc<()>>,
}

impl Window {
    pub fn new(config: WindowConfig) -> Result<Self, PlatformError> {
        if config.width == 0 || config.height == 0 || config.title.as_bytes().contains(&0) {
            return Err(PlatformError::invalid_argument());
        }
        let title_length =
            u32::try_from(config.title.len()).map_err(|_| PlatformError::invalid_argument())?;
        let desc = sys::PlatformWindowDesc {
            struct_size: core::mem::size_of::<sys::PlatformWindowDesc>() as u32,
            width: config.width,
            height: config.height,
            title_utf8: config.title.as_ptr().cast(),
            title_length,
            flags: if config.resizable {
                sys::PLATFORM_WINDOW_FLAG_RESIZABLE
            } else {
                0
            },
        };
        let mut raw_window = core::ptr::null_mut();
        let mut native_error = sys::PlatformError::default();

        // SAFETY: desc and title bytes remain valid for the duration of this call.
        let status =
            unsafe { sys::platform_window_create(&desc, &mut raw_window, &mut native_error) };
        if status != sys::PLATFORM_STATUS_OK {
            return Err(PlatformError::from_native(status, native_error));
        }
        let handle = NonNull::new(raw_window).ok_or_else(PlatformError::malformed_abi)?;
        Ok(Self {
            handle: Some(handle),
            _thread_affinity: PhantomData,
        })
    }

    fn live_handle(&self) -> Result<NonNull<sys::PlatformWindow>, PlatformError> {
        self.handle.ok_or_else(PlatformError::destroyed_window)
    }

    /// Returns an error if this window has already been destroyed.
    pub fn poll_event(&mut self) -> Result<Option<WindowEvent>, PlatformError> {
        let mut raw_event = sys::PlatformEvent::default();
        let mut has_event = 0;
        let mut native_error = sys::PlatformError::default();

        // SAFETY: The owned handle is live and this type cannot cross threads.
        let status = unsafe {
            sys::platform_window_poll_event(
                self.live_handle()?.as_ptr(),
                &mut raw_event,
                &mut has_event,
                &mut native_error,
            )
        };
        if status != sys::PLATFORM_STATUS_OK {
            return Err(PlatformError::from_native(status, native_error));
        }
        if has_event == 0 {
            return Ok(None);
        }
        if has_event != 1
            || raw_event.struct_size as usize != core::mem::size_of::<sys::PlatformEvent>()
        {
            return Err(PlatformError::malformed_abi());
        }
        Ok(Some(decode_event(raw_event)))
    }

    /// Returns an error if this window has already been destroyed.
    pub fn should_close(&self) -> Result<bool, PlatformError> {
        let mut value = 0;
        let mut native_error = sys::PlatformError::default();

        // SAFETY: The owned handle is live and this type cannot cross threads.
        let status = unsafe {
            sys::platform_window_should_close(
                self.live_handle()?.as_ptr(),
                &mut value,
                &mut native_error,
            )
        };
        if status != sys::PLATFORM_STATUS_OK {
            return Err(PlatformError::from_native(status, native_error));
        }
        if value != 0 && value != 1 {
            return Err(PlatformError::malformed_abi());
        }
        Ok(value == 1)
    }

    /// Returns an error if this window has already been destroyed.
    pub fn native_handles(&self) -> Result<NativeWindowHandles<'_>, PlatformError> {
        let mut hwnd = core::ptr::null_mut();
        let mut hinstance = core::ptr::null_mut();
        let mut native_error = sys::PlatformError::default();

        // SAFETY: The owned handle is live and output pointers refer to locals.
        let status = unsafe {
            sys::platform_window_get_native_handles(
                self.live_handle()?.as_ptr(),
                &mut hwnd,
                &mut hinstance,
                &mut native_error,
            )
        };
        if status != sys::PLATFORM_STATUS_OK {
            return Err(PlatformError::from_native(status, native_error));
        }
        Ok(NativeWindowHandles {
            hwnd: NonNull::new(hwnd).ok_or_else(PlatformError::malformed_abi)?,
            hinstance: NonNull::new(hinstance).ok_or_else(PlatformError::malformed_abi)?,
            _window: PhantomData,
        })
    }

    /// Destroys the window explicitly and returns any native destruction error.
    pub fn destroy(&mut self) -> Result<(), PlatformError> {
        let Some(handle) = self.handle else {
            return Ok(());
        };
        let mut native_error = sys::PlatformError::default();

        // SAFETY: This value uniquely owns a live handle and is thread-affine.
        let status = unsafe { sys::platform_window_destroy(handle.as_ptr(), &mut native_error) };
        if status != sys::PLATFORM_STATUS_OK {
            return Err(PlatformError::from_native(status, native_error));
        }
        self.handle = None;
        Ok(())
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        if let Some(handle) = self.handle {
            // SAFETY: Window is !Send/!Sync and uniquely owns the native handle.
            let _ = unsafe { sys::platform_window_destroy(handle.as_ptr(), core::ptr::null_mut()) };
            self.handle = None;
        }
    }
}

fn decode_event(event: sys::PlatformEvent) -> WindowEvent {
    match event.event_type {
        sys::PLATFORM_EVENT_CLOSE_REQUESTED => WindowEvent::CloseRequested,
        sys::PLATFORM_EVENT_RESIZED => WindowEvent::Resized {
            width: event.width,
            height: event.height,
        },
        sys::PLATFORM_EVENT_FOCUS_CHANGED => WindowEvent::FocusChanged {
            focused: event.value != 0,
        },
        sys::PLATFORM_EVENT_KEY_DOWN => WindowEvent::KeyDown {
            virtual_key: event.code,
            modifiers: event.modifiers,
            repeat: event.flags & sys::PLATFORM_EVENT_FLAG_KEY_REPEAT != 0,
        },
        sys::PLATFORM_EVENT_KEY_UP => WindowEvent::KeyUp {
            virtual_key: event.code,
            modifiers: event.modifiers,
        },
        sys::PLATFORM_EVENT_MOUSE_MOVED => WindowEvent::MouseMoved {
            x: event.x,
            y: event.y,
            modifiers: event.modifiers,
        },
        sys::PLATFORM_EVENT_MOUSE_BUTTON_DOWN | sys::PLATFORM_EVENT_MOUSE_BUTTON_UP => {
            let button = match event.code {
                sys::PLATFORM_MOUSE_BUTTON_LEFT => MouseButton::Left,
                sys::PLATFORM_MOUSE_BUTTON_RIGHT => MouseButton::Right,
                sys::PLATFORM_MOUSE_BUTTON_MIDDLE => MouseButton::Middle,
                sys::PLATFORM_MOUSE_BUTTON_X1 => MouseButton::X1,
                sys::PLATFORM_MOUSE_BUTTON_X2 => MouseButton::X2,
                other => MouseButton::Unknown(other),
            };
            WindowEvent::MouseButton {
                button,
                pressed: event.event_type == sys::PLATFORM_EVENT_MOUSE_BUTTON_DOWN,
                x: event.x,
                y: event.y,
                modifiers: event.modifiers,
            }
        }
        sys::PLATFORM_EVENT_MOUSE_WHEEL => WindowEvent::MouseWheel {
            x: event.x,
            y: event.y,
            delta: event.value,
            horizontal: event.flags & sys::PLATFORM_EVENT_FLAG_MOUSE_HORIZONTAL_WHEEL != 0,
            modifiers: event.modifiers,
        },
        _ => WindowEvent::Unknown(event),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroyed_window_methods_return_errors_without_panicking() {
        let mut window = Window {
            handle: None,
            _thread_affinity: PhantomData,
        };
        let expected = PlatformError::destroyed_window();

        assert_eq!(window.poll_event(), Err(expected));
        assert_eq!(window.should_close(), Err(expected));
        assert!(matches!(
            window.native_handles(),
            Err(error) if error == expected
        ));
        assert_eq!(window.destroy(), Ok(()));
    }

    #[test]
    fn unknown_events_are_preserved() {
        let raw = sys::PlatformEvent {
            event_type: 0xFFFF,
            ..Default::default()
        };
        assert_eq!(decode_event(raw), WindowEvent::Unknown(raw));
    }

    #[test]
    fn key_repeat_flag_is_decoded() {
        let raw = sys::PlatformEvent {
            event_type: sys::PLATFORM_EVENT_KEY_DOWN,
            flags: sys::PLATFORM_EVENT_FLAG_KEY_REPEAT,
            code: 0x41,
            ..Default::default()
        };
        assert_eq!(
            decode_event(raw),
            WindowEvent::KeyDown {
                virtual_key: 0x41,
                modifiers: 0,
                repeat: true,
            }
        );
    }
}
