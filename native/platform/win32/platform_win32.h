#ifndef GRAMORIA_PLATFORM_WIN32_H
#define GRAMORIA_PLATFORM_WIN32_H

#include <stdint.h>

#if defined(_WIN32)
    #define PLATFORM_CALL __cdecl
#else
    #error "The initial platform backend is Windows-only."
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define PLATFORM_ABI_VERSION 1u

typedef struct PlatformWindow PlatformWindow;
typedef int32_t PlatformStatus;

enum {
    PLATFORM_STATUS_OK = 0,
    PLATFORM_STATUS_INVALID_ARGUMENT = 1,
    PLATFORM_STATUS_OUT_OF_MEMORY = 2,
    PLATFORM_STATUS_WIN32_ERROR = 3,
    PLATFORM_STATUS_WRONG_THREAD = 4,
    PLATFORM_STATUS_UNSUPPORTED = 5
};

enum {
    PLATFORM_WINDOW_FLAG_RESIZABLE = 1u << 0
};

enum {
    PLATFORM_EVENT_NONE = 0,
    PLATFORM_EVENT_CLOSE_REQUESTED = 1,
    PLATFORM_EVENT_RESIZED = 2,
    PLATFORM_EVENT_FOCUS_CHANGED = 3,
    PLATFORM_EVENT_KEY_DOWN = 4,
    PLATFORM_EVENT_KEY_UP = 5,
    PLATFORM_EVENT_MOUSE_MOVED = 6,
    PLATFORM_EVENT_MOUSE_BUTTON_DOWN = 7,
    PLATFORM_EVENT_MOUSE_BUTTON_UP = 8,
    PLATFORM_EVENT_MOUSE_WHEEL = 9
};

enum {
    PLATFORM_EVENT_FLAG_KEY_REPEAT = 1u << 0,
    PLATFORM_EVENT_FLAG_MOUSE_HORIZONTAL_WHEEL = 1u << 1
};

enum {
    PLATFORM_MODIFIER_SHIFT = 1u << 0,
    PLATFORM_MODIFIER_CONTROL = 1u << 1,
    PLATFORM_MODIFIER_ALT = 1u << 2
};

enum {
    PLATFORM_MOUSE_BUTTON_LEFT = 1,
    PLATFORM_MOUSE_BUTTON_RIGHT = 2,
    PLATFORM_MOUSE_BUTTON_MIDDLE = 3,
    PLATFORM_MOUSE_BUTTON_X1 = 4,
    PLATFORM_MOUSE_BUTTON_X2 = 5
};

typedef struct PlatformError {
    int32_t status;
    uint32_t native_code;
} PlatformError;

typedef struct PlatformWindowDesc {
    uint32_t struct_size;
    uint32_t width;
    uint32_t height;
    const char* title_utf8;
    uint32_t title_length;
    uint32_t flags;
} PlatformWindowDesc;

typedef struct PlatformEvent {
    uint32_t struct_size;
    uint32_t event_type;
    uint32_t flags;
    int32_t x;
    int32_t y;
    uint32_t width;
    uint32_t height;
    uint32_t code;
    uint32_t modifiers;
    int32_t value;
} PlatformEvent;

/* The returned version is checked by the Rust sys-crate test. */
uint32_t PLATFORM_CALL platform_abi_version(void);

/*
 * All window functions are thread-affine: call them from the thread that
 * created the window. out_error may be NULL. The title buffer is borrowed
 * only for the duration of platform_window_create.
 */
PlatformStatus PLATFORM_CALL platform_window_create(
    const PlatformWindowDesc* desc,
    PlatformWindow** out_window,
    PlatformError* out_error
);

PlatformStatus PLATFORM_CALL platform_window_poll_event(
    PlatformWindow* window,
    PlatformEvent* out_event,
    int32_t* out_has_event,
    PlatformError* out_error
);

PlatformStatus PLATFORM_CALL platform_window_should_close(
    PlatformWindow* window,
    int32_t* out_should_close,
    PlatformError* out_error
);

/* Returned HWND/HINSTANCE values are borrowed and valid until destroy. */
PlatformStatus PLATFORM_CALL platform_window_get_native_handles(
    PlatformWindow* window,
    void** out_hwnd,
    void** out_hinstance,
    PlatformError* out_error
);

PlatformStatus PLATFORM_CALL platform_window_destroy(
    PlatformWindow* window,
    PlatformError* out_error
);

#ifdef __cplusplus
} /* extern "C" */
#endif

#endif /* GRAMORIA_PLATFORM_WIN32_H */
