#define WIN32_LEAN_AND_MEAN
#define UNICODE
#define _UNICODE
#ifndef WINVER
#define WINVER 0x0A00
#endif
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#endif

#include <windows.h>
#include <windowsx.h>

#include <limits.h>
#include <stdint.h>
#include <string.h>

#include "platform_win32.h"

#define PLATFORM_PENDING_EVENT_CAPACITY 32u

struct PlatformWindow {
    HWND hwnd;
    HINSTANCE instance;
    DWORD owner_thread_id;
    BOOL close_requested;

    PlatformEvent pending_events[PLATFORM_PENDING_EVENT_CAPACITY];
    uint32_t pending_event_count;
    uint64_t pending_event_dropped_count;
    BOOL pending_close_event;
};

#if defined(__STDC_VERSION__) && __STDC_VERSION__ >= 201112L
_Static_assert(sizeof(PlatformError) == 8, "PlatformError ABI size mismatch");
_Static_assert(sizeof(PlatformWindowDesc) == 32, "PlatformWindowDesc ABI size mismatch");
_Static_assert(sizeof(PlatformEvent) == 40, "PlatformEvent ABI size mismatch");
#endif

static LRESULT CALLBACK platform_window_proc(HWND hwnd, UINT message, WPARAM w_param, LPARAM l_param);

static const wchar_t PLATFORM_WINDOW_CLASS_NAME[] = L"GramoriaEngineWindowClassV1";
static INIT_ONCE g_window_class_once = INIT_ONCE_STATIC_INIT;

static PlatformStatus platform_set_error(
    PlatformError* out_error,
    PlatformStatus status,
    DWORD native_code
)
{
    if (out_error != NULL) {
        out_error->status = status;
        out_error->native_code = (uint32_t)native_code;
    }
    return status;
}

static void platform_clear_error(PlatformError* out_error)
{
    if (out_error != NULL) {
        out_error->status = PLATFORM_STATUS_OK;
        out_error->native_code = 0;
    }
}

static BOOL platform_is_owner_thread(const PlatformWindow* window)
{
    return window != NULL && window->owner_thread_id == GetCurrentThreadId();
}

static PlatformStatus platform_enable_dpi_awareness(PlatformError* out_error)
{
    if (SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) {
        return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
    }

    {
        const DWORD native_code = GetLastError();

        /*
         * The process may already have selected its DPI mode through an
         * application manifest or an earlier startup call. Accept that case
         * only when the current thread is already Per-Monitor V2.
         */
        if (native_code == ERROR_ACCESS_DENIED) {
            const DPI_AWARENESS_CONTEXT current_context = GetThreadDpiAwarenessContext();
            if (AreDpiAwarenessContextsEqual(
                    current_context,
                    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2)) {
                return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
            }
        }

        return platform_set_error(out_error, PLATFORM_STATUS_UNSUPPORTED, native_code);
    }
}

static BOOL CALLBACK platform_register_window_class(
    PINIT_ONCE init_once,
    PVOID parameter,
    PVOID* context
)
{
    WNDCLASSEXW window_class;
    HINSTANCE instance;
    ATOM atom;

    (void)init_once;
    (void)parameter;
    (void)context;

    instance = GetModuleHandleW(NULL);
    if (instance == NULL) {
        return FALSE;
    }

    ZeroMemory(&window_class, sizeof(window_class));
    window_class.cbSize = sizeof(window_class);
    window_class.style = CS_HREDRAW | CS_VREDRAW;
    window_class.lpfnWndProc = platform_window_proc;
    window_class.hInstance = instance;
    window_class.hCursor = LoadCursorW(NULL, MAKEINTRESOURCEW(32512));
    window_class.lpszClassName = PLATFORM_WINDOW_CLASS_NAME;

    atom = RegisterClassExW(&window_class);
    if (atom == 0) {
        const DWORD native_code = GetLastError();
        if (native_code != ERROR_CLASS_ALREADY_EXISTS) {
            SetLastError(native_code);
            return FALSE;
        }

        /*
         * A class with this process-local name may already exist if another
         * window was created before this backend initialized. Verify that it
         * is the class we expect before reusing it.
         */
        if (!GetClassInfoExW(instance, PLATFORM_WINDOW_CLASS_NAME, &window_class)) {
            return FALSE;
        }
        if (window_class.lpfnWndProc != platform_window_proc) {
            SetLastError(ERROR_CLASS_ALREADY_EXISTS);
            return FALSE;
        }
    }

    return TRUE;
}

static wchar_t* platform_copy_utf8_title(
    const char* title_utf8,
    uint32_t title_length,
    int* out_wide_length
)
{
    int wide_length;
    wchar_t* wide_title;
    SIZE_T allocation_size;

    if (out_wide_length == NULL || title_length > (uint32_t)INT_MAX) {
        SetLastError(ERROR_INVALID_PARAMETER);
        return NULL;
    }

    if (title_length == 0) {
        wide_title = (wchar_t*)HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(wchar_t));
        if (wide_title == NULL) {
            SetLastError(ERROR_NOT_ENOUGH_MEMORY);
            return NULL;
        }
        *out_wide_length = 0;
        return wide_title;
    }

    if (title_utf8 == NULL || memchr(title_utf8, '\0', title_length) != NULL) {
        SetLastError(ERROR_INVALID_PARAMETER);
        return NULL;
    }

    wide_length = MultiByteToWideChar(
        CP_UTF8,
        MB_ERR_INVALID_CHARS,
        title_utf8,
        (int)title_length,
        NULL,
        0
    );
    if (wide_length <= 0) {
        return NULL;
    }

    allocation_size = ((SIZE_T)wide_length + 1u) * sizeof(wchar_t);
    wide_title = (wchar_t*)HeapAlloc(GetProcessHeap(), 0, allocation_size);
    if (wide_title == NULL) {
        SetLastError(ERROR_NOT_ENOUGH_MEMORY);
        return NULL;
    }

    if (MultiByteToWideChar(
            CP_UTF8,
            MB_ERR_INVALID_CHARS,
            title_utf8,
            (int)title_length,
            wide_title,
            wide_length) != wide_length) {
        const DWORD native_code = GetLastError();
        HeapFree(GetProcessHeap(), 0, wide_title);
        SetLastError(native_code);
        return NULL;
    }

    wide_title[wide_length] = L'\0';
    *out_wide_length = wide_length;
    return wide_title;
}

static uint32_t platform_get_modifiers(void)
{
    uint32_t modifiers = 0;

    if ((GetKeyState(VK_SHIFT) & 0x8000) != 0) {
        modifiers |= PLATFORM_MODIFIER_SHIFT;
    }
    if ((GetKeyState(VK_CONTROL) & 0x8000) != 0) {
        modifiers |= PLATFORM_MODIFIER_CONTROL;
    }
    if ((GetKeyState(VK_MENU) & 0x8000) != 0) {
        modifiers |= PLATFORM_MODIFIER_ALT;
    }

    return modifiers;
}

static void platform_initialize_event(PlatformEvent* event, uint32_t event_type)
{
    ZeroMemory(event, sizeof(*event));
    event->struct_size = (uint32_t)sizeof(*event);
    event->event_type = event_type;
}


static void platform_remove_pending_event(PlatformWindow* window, uint32_t index)
{
    if (index >= window->pending_event_count) {
        return;
    }

    if (index + 1u < window->pending_event_count) {
        memmove(
            &window->pending_events[index],
            &window->pending_events[index + 1u],
            (size_t)(window->pending_event_count - index - 1u) * sizeof(PlatformEvent)
        );
    }

    window->pending_event_count--;
}

static void platform_queue_pending_event(
    PlatformWindow* window,
    const PlatformEvent* event
)
{
    uint32_t i;
    uint32_t remove_index;

    /* Keep only the newest pending resize because it represents current state. */
    if (event->event_type == PLATFORM_EVENT_RESIZED) {
        for (i = 0; i < window->pending_event_count; ++i) {
            if (window->pending_events[i].event_type == PLATFORM_EVENT_RESIZED) {
                platform_remove_pending_event(window, i);
                break;
            }
        }
    }

    if (window->pending_event_count >= PLATFORM_PENDING_EVENT_CAPACITY) {
        remove_index = PLATFORM_PENDING_EVENT_CAPACITY;

        /* Prefer dropping a stale resize over input or focus transitions. */
        for (i = 0; i < window->pending_event_count; ++i) {
            if (window->pending_events[i].event_type == PLATFORM_EVENT_RESIZED) {
                remove_index = i;
                break;
            }
        }

        /* If there is no resize to discard, drop the oldest pending event. */
        if (remove_index == PLATFORM_PENDING_EVENT_CAPACITY) {
            remove_index = 0;
        }

        platform_remove_pending_event(window, remove_index);
        window->pending_event_dropped_count++;
    }

    window->pending_events[window->pending_event_count++] = *event;
}

static BOOL platform_pop_pending_event(PlatformWindow* window, PlatformEvent* out_event)
{
    if (window->pending_event_count > 0) {
        *out_event = window->pending_events[0];
        platform_remove_pending_event(window, 0);
        return TRUE;
    }

    /* Keep close notification outside the bounded queue so overflow cannot lose it. */
    if (window->pending_close_event) {
        window->pending_close_event = FALSE;
        platform_initialize_event(out_event, PLATFORM_EVENT_CLOSE_REQUESTED);
        return TRUE;
    }

    return FALSE;
}

static BOOL platform_translate_message(
    PlatformWindow* window,
    const MSG* message,
    PlatformEvent* out_event
)
{
    uint32_t button_code;

    switch (message->message) {
        case WM_KEYDOWN:
        case WM_SYSKEYDOWN:
            platform_initialize_event(out_event, PLATFORM_EVENT_KEY_DOWN);
            out_event->code = (uint32_t)message->wParam;
            out_event->modifiers = platform_get_modifiers();
            if (((uintptr_t)message->lParam & ((uintptr_t)1u << 30u)) != 0) {
                out_event->flags |= PLATFORM_EVENT_FLAG_KEY_REPEAT;
            }
            return TRUE;

        case WM_KEYUP:
        case WM_SYSKEYUP:
            platform_initialize_event(out_event, PLATFORM_EVENT_KEY_UP);
            out_event->code = (uint32_t)message->wParam;
            out_event->modifiers = platform_get_modifiers();
            return TRUE;

        case WM_MOUSEMOVE:
            platform_initialize_event(out_event, PLATFORM_EVENT_MOUSE_MOVED);
            out_event->x = GET_X_LPARAM(message->lParam);
            out_event->y = GET_Y_LPARAM(message->lParam);
            out_event->modifiers = platform_get_modifiers();
            return TRUE;

        case WM_LBUTTONDOWN:
        case WM_LBUTTONUP:
            button_code = PLATFORM_MOUSE_BUTTON_LEFT;
            break;

        case WM_RBUTTONDOWN:
        case WM_RBUTTONUP:
            button_code = PLATFORM_MOUSE_BUTTON_RIGHT;
            break;

        case WM_MBUTTONDOWN:
        case WM_MBUTTONUP:
            button_code = PLATFORM_MOUSE_BUTTON_MIDDLE;
            break;

        case WM_XBUTTONDOWN:
        case WM_XBUTTONUP:
            button_code = GET_XBUTTON_WPARAM(message->wParam) == XBUTTON1
                ? PLATFORM_MOUSE_BUTTON_X1
                : PLATFORM_MOUSE_BUTTON_X2;
            break;

        case WM_MOUSEWHEEL:
        case WM_MOUSEHWHEEL: {
            POINT point;
            platform_initialize_event(out_event, PLATFORM_EVENT_MOUSE_WHEEL);
            point.x = GET_X_LPARAM(message->lParam);
            point.y = GET_Y_LPARAM(message->lParam);
            if (ScreenToClient(window->hwnd, &point)) {
                out_event->x = point.x;
                out_event->y = point.y;
            }
            out_event->value = (int32_t)GET_WHEEL_DELTA_WPARAM(message->wParam);
            out_event->modifiers = platform_get_modifiers();
            if (message->message == WM_MOUSEHWHEEL) {
                out_event->flags |= PLATFORM_EVENT_FLAG_MOUSE_HORIZONTAL_WHEEL;
            }
            return TRUE;
        }

        default:
            return FALSE;
    }

    if (message->message == WM_LBUTTONDOWN ||
        message->message == WM_RBUTTONDOWN ||
        message->message == WM_MBUTTONDOWN ||
        message->message == WM_XBUTTONDOWN) {
        platform_initialize_event(out_event, PLATFORM_EVENT_MOUSE_BUTTON_DOWN);
    } else {
        platform_initialize_event(out_event, PLATFORM_EVENT_MOUSE_BUTTON_UP);
    }

    out_event->code = button_code;
    out_event->x = GET_X_LPARAM(message->lParam);
    out_event->y = GET_Y_LPARAM(message->lParam);
    out_event->modifiers = platform_get_modifiers();
    return TRUE;
}

static LRESULT CALLBACK platform_window_proc(
    HWND hwnd,
    UINT message,
    WPARAM w_param,
    LPARAM l_param
)
{
    PlatformEvent event;
    PlatformWindow* window = (PlatformWindow*)GetWindowLongPtrW(hwnd, GWLP_USERDATA);

    if (message == WM_NCCREATE) {
        const CREATESTRUCTW* create_info = (const CREATESTRUCTW*)l_param;
        window = (PlatformWindow*)create_info->lpCreateParams;
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (LONG_PTR)window);
        if (window != NULL) {
            window->hwnd = hwnd;
        }
    }

    switch (message) {
        case WM_CLOSE:
            if (window != NULL) {
                window->close_requested = TRUE;
                window->pending_close_event = TRUE;
            }
            return 0;

        case WM_SIZE:
            if (window != NULL) {
                RECT client_rect;
                platform_initialize_event(&event, PLATFORM_EVENT_RESIZED);
                if (GetClientRect(hwnd, &client_rect)) {
                    event.width = (uint32_t)(client_rect.right - client_rect.left);
                    event.height = (uint32_t)(client_rect.bottom - client_rect.top);
                } else {
                    event.width = (uint32_t)LOWORD(l_param);
                    event.height = (uint32_t)HIWORD(l_param);
                }
                platform_queue_pending_event(window, &event);
            }
            break;

        case WM_SETFOCUS:
        case WM_KILLFOCUS:
            if (window != NULL) {
                platform_initialize_event(&event, PLATFORM_EVENT_FOCUS_CHANGED);
                event.value = (message == WM_SETFOCUS) ? 1 : 0;
                platform_queue_pending_event(window, &event);
            }
            break;

        case WM_DPICHANGED: {
            const RECT* suggested_rect = (const RECT*)l_param;
            SetWindowPos(
                hwnd,
                NULL,
                suggested_rect->left,
                suggested_rect->top,
                suggested_rect->right - suggested_rect->left,
                suggested_rect->bottom - suggested_rect->top,
                SWP_NOZORDER | SWP_NOACTIVATE
            );
            return 0;
        }

        case WM_NCDESTROY:
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
            if (window != NULL) {
                window->hwnd = NULL;
            }
            break;

        default:
            break;
    }

    return DefWindowProcW(hwnd, message, w_param, l_param);
}

uint32_t PLATFORM_CALL platform_abi_version(void)
{
    return PLATFORM_ABI_VERSION;
}

PlatformStatus PLATFORM_CALL platform_window_create(
    const PlatformWindowDesc* desc,
    PlatformWindow** out_window,
    PlatformError* out_error
)
{
    PlatformWindow* window;
    wchar_t* wide_title;
    int wide_title_length = 0;
    DWORD style;
    RECT window_rect;
    UINT dpi;
    BOOL initialized;

    platform_clear_error(out_error);

    if (out_window == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }
    *out_window = NULL;

    if (desc == NULL ||
        desc->struct_size != (uint32_t)sizeof(*desc) ||
        desc->width == 0 ||
        desc->height == 0 ||
        desc->width > (uint32_t)INT_MAX ||
        desc->height > (uint32_t)INT_MAX ||
        (desc->flags & ~PLATFORM_WINDOW_FLAG_RESIZABLE) != 0 ||
        (desc->title_length != 0 && desc->title_utf8 == NULL)) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }

    if (platform_enable_dpi_awareness(out_error) != PLATFORM_STATUS_OK) {
        return out_error != NULL ? out_error->status : PLATFORM_STATUS_UNSUPPORTED;
    }

    SetLastError(ERROR_SUCCESS);
    wide_title = platform_copy_utf8_title(desc->title_utf8, desc->title_length, &wide_title_length);
    if (wide_title == NULL) {
        const DWORD native_code = GetLastError();
        const PlatformStatus status = native_code == ERROR_NOT_ENOUGH_MEMORY
            ? PLATFORM_STATUS_OUT_OF_MEMORY
            : PLATFORM_STATUS_INVALID_ARGUMENT;
        return platform_set_error(out_error, status, native_code);
    }

    initialized = InitOnceExecuteOnce(
        &g_window_class_once,
        platform_register_window_class,
        NULL,
        NULL
    );
    if (!initialized) {
        const DWORD native_code = GetLastError();
        HeapFree(GetProcessHeap(), 0, wide_title);
        return platform_set_error(out_error, PLATFORM_STATUS_WIN32_ERROR, native_code);
    }

    window = (PlatformWindow*)HeapAlloc(
        GetProcessHeap(),
        HEAP_ZERO_MEMORY,
        sizeof(PlatformWindow)
    );
    if (window == NULL) {
        HeapFree(GetProcessHeap(), 0, wide_title);
        return platform_set_error(out_error, PLATFORM_STATUS_OUT_OF_MEMORY, ERROR_NOT_ENOUGH_MEMORY);
    }

    window->instance = GetModuleHandleW(NULL);
    window->owner_thread_id = GetCurrentThreadId();

    style = WS_OVERLAPPEDWINDOW;
    if ((desc->flags & PLATFORM_WINDOW_FLAG_RESIZABLE) == 0) {
        style &= ~(WS_THICKFRAME | WS_MAXIMIZEBOX);
    }

    window_rect.left = 0;
    window_rect.top = 0;
    window_rect.right = (LONG)desc->width;
    window_rect.bottom = (LONG)desc->height;

    dpi = GetDpiForSystem();
    if (dpi == 0) {
        dpi = 96;
    }

    if (!AdjustWindowRectExForDpi(&window_rect, style, FALSE, 0, dpi)) {
        const DWORD native_code = GetLastError();
        HeapFree(GetProcessHeap(), 0, window);
        HeapFree(GetProcessHeap(), 0, wide_title);
        return platform_set_error(out_error, PLATFORM_STATUS_WIN32_ERROR, native_code);
    }

    window->hwnd = CreateWindowExW(
        0,
        PLATFORM_WINDOW_CLASS_NAME,
        wide_title,
        style,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        window_rect.right - window_rect.left,
        window_rect.bottom - window_rect.top,
        NULL,
        NULL,
        window->instance,
        window
    );

    HeapFree(GetProcessHeap(), 0, wide_title);
    (void)wide_title_length;

    if (window->hwnd == NULL) {
        const DWORD native_code = GetLastError();
        HeapFree(GetProcessHeap(), 0, window);
        return platform_set_error(out_error, PLATFORM_STATUS_WIN32_ERROR, native_code);
    }

    ShowWindow(window->hwnd, SW_SHOW);
    UpdateWindow(window->hwnd);

    *out_window = window;
    return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
}

PlatformStatus PLATFORM_CALL platform_window_poll_event(
    PlatformWindow* window,
    PlatformEvent* out_event,
    int32_t* out_has_event,
    PlatformError* out_error
)
{
    MSG message;

    platform_clear_error(out_error);

    if (window == NULL || out_event == NULL || out_has_event == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }

    *out_has_event = 0;
    platform_initialize_event(out_event, PLATFORM_EVENT_NONE);

    if (!platform_is_owner_thread(window)) {
        return platform_set_error(out_error, PLATFORM_STATUS_WRONG_THREAD, ERROR_INVALID_THREAD_ID);
    }

    if (window->hwnd == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_WINDOW_HANDLE);
    }

    if (PeekMessageW(&message, NULL, WM_QUIT, WM_QUIT, PM_REMOVE)) {
        window->close_requested = TRUE;
        platform_initialize_event(out_event, PLATFORM_EVENT_CLOSE_REQUESTED);
        *out_has_event = 1;
        return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
    }

    /* PeekMessage dispatches sent messages; collect any events they queued. */
    if (platform_pop_pending_event(window, out_event)) {
        *out_has_event = 1;
        return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
    }

    while (PeekMessageW(&message, window->hwnd, 0, 0, PM_REMOVE)) {
        TranslateMessage(&message);

        if (platform_translate_message(window, &message, out_event)) {
            DispatchMessageW(&message);
            *out_has_event = 1;
            return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
        }

        DispatchMessageW(&message);

        if (platform_pop_pending_event(window, out_event)) {
            *out_has_event = 1;
            return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
        }
    }

    return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
}

PlatformStatus PLATFORM_CALL platform_window_should_close(
    PlatformWindow* window,
    int32_t* out_should_close,
    PlatformError* out_error
)
{
    platform_clear_error(out_error);

    if (window == NULL || out_should_close == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }

    if (!platform_is_owner_thread(window)) {
        return platform_set_error(out_error, PLATFORM_STATUS_WRONG_THREAD, ERROR_INVALID_THREAD_ID);
    }

    *out_should_close = window->close_requested ? 1 : 0;
    return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
}

PlatformStatus PLATFORM_CALL platform_window_get_native_handles(
    PlatformWindow* window,
    void** out_hwnd,
    void** out_hinstance,
    PlatformError* out_error
)
{
    platform_clear_error(out_error);

    if (window == NULL || out_hwnd == NULL || out_hinstance == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }

    *out_hwnd = NULL;
    *out_hinstance = NULL;

    if (!platform_is_owner_thread(window)) {
        return platform_set_error(out_error, PLATFORM_STATUS_WRONG_THREAD, ERROR_INVALID_THREAD_ID);
    }

    if (window->hwnd == NULL || window->instance == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_WINDOW_HANDLE);
    }

    *out_hwnd = (void*)window->hwnd;
    *out_hinstance = (void*)window->instance;
    return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
}

PlatformStatus PLATFORM_CALL platform_window_destroy(
    PlatformWindow* window,
    PlatformError* out_error
)
{
    platform_clear_error(out_error);

    if (window == NULL) {
        return platform_set_error(out_error, PLATFORM_STATUS_INVALID_ARGUMENT, ERROR_INVALID_PARAMETER);
    }

    if (!platform_is_owner_thread(window)) {
        return platform_set_error(out_error, PLATFORM_STATUS_WRONG_THREAD, ERROR_INVALID_THREAD_ID);
    }

    if (window->hwnd != NULL && !DestroyWindow(window->hwnd)) {
        const DWORD native_code = GetLastError();
        return platform_set_error(out_error, PLATFORM_STATUS_WIN32_ERROR, native_code);
    }

    HeapFree(GetProcessHeap(), 0, window);
    return platform_set_error(out_error, PLATFORM_STATUS_OK, ERROR_SUCCESS);
}
