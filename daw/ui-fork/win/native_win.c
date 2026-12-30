// Not in Blood's ui. Windows has no menu bar outside the window: the program draws its own. Files
// dropped on the window arrive here. Windows (HWND) for plugins are declared, not written.
#include <windows.h>
#include <commctrl.h>
#include <shellapi.h>
#include <stddef.h>
#include "ui_host_abi.h"
#include "native.h"

extern void *blood_win_hwnd_for_host(uint64_t host);

enum { SUBCLASS = 0x4D4C, MAX_PATH_WIDE = 32768 };

typedef struct {
    uint64_t host;
    HDROP    files; // The last drop, kept until the next one or the end of the window.
} DropState;

static void free_drop(DropState *state) {
    if (state->files) DragFinish(state->files);
    state->files = NULL;
}

static LRESULT CALLBACK drop_proc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp, UINT_PTR id, DWORD_PTR data) {
    DropState *state = (DropState *)data;
    if (msg == WM_DROPFILES) {
        free_drop(state);
        state->files = (HDROP)wp;
        POINT at = { 0 };
        DragQueryPoint(state->files, &at);
        double scale = (double)GetDpiForWindow(hwnd) / USER_DEFAULT_SCREEN_DPI;
        (void)blood_ui_post_event(state->host, UI_NATIVE_EV, UI_NATIVE_DROP,
            (int64_t)(at.x / scale * UI_POINT_UNITS), (int64_t)(at.y / scale * UI_POINT_UNITS));
        return 0;
    }
    if (msg == WM_NCDESTROY) {
        RemoveWindowSubclass(hwnd, drop_proc, id);
        free_drop(state);
        HeapFree(GetProcessHeap(), 0, state);
    }
    return DefSubclassProc(hwnd, msg, wp, lp);
}

static DropState *drop_state(uint64_t host) {
    DWORD_PTR data = 0;
    HWND hwnd = (HWND)blood_win_hwnd_for_host(host);
    if (!hwnd || !GetWindowSubclass(hwnd, drop_proc, SUBCLASS, &data)) return NULL;
    return (DropState *)data;
}

uint64_t blood_ui_accept_files(uint64_t host, uint64_t on) {
    HWND hwnd = (HWND)blood_win_hwnd_for_host(host);
    if (!hwnd) return 0;
    if (on && !drop_state(host)) {
        DropState *state = HeapAlloc(GetProcessHeap(), HEAP_ZERO_MEMORY, sizeof(*state));
        if (!state) return 0;
        state->host = host;
        if (!SetWindowSubclass(hwnd, drop_proc, SUBCLASS, (DWORD_PTR)state)) {
            HeapFree(GetProcessHeap(), 0, state);
            return 0;
        }
    }
    DragAcceptFiles(hwnd, on != 0);
    return 1;
}

uint64_t blood_ui_dropped_file(uint64_t host, uint64_t index, uint8_t *out, uint64_t room) {
    DropState *state = drop_state(host);
    if (!state || !state->files || index >= DragQueryFileW(state->files, 0xFFFFFFFFu, NULL, 0)) return 0;
    UINT wide_length = DragQueryFileW(state->files, (UINT)index, NULL, 0);
    if (wide_length == 0 || wide_length >= MAX_PATH_WIDE) return 0;
    wchar_t *wide = HeapAlloc(GetProcessHeap(), 0, (wide_length + 1u) * sizeof(wchar_t));
    if (!wide) return 0;
    int length = 0;
    if (DragQueryFileW(state->files, (UINT)index, wide, wide_length + 1u) == wide_length) {
        length = WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, (int)wide_length, NULL, 0, NULL, NULL);
        if (length > 0 && (uint64_t)length <= room && out) {
            (void)WideCharToMultiByte(CP_UTF8, WC_ERR_INVALID_CHARS, wide, (int)wide_length, (char *)out, length, NULL, NULL);
        }
    }
    HeapFree(GetProcessHeap(), 0, wide);
    return length > 0 ? (uint64_t)length : 0;
}

uint64_t blood_ui_drop_press(uint64_t host, const uint8_t *path, uint64_t length, float x, float y) {
    (void)host; (void)path; (void)length; (void)x; (void)y;
    return 0;
}
uint64_t blood_ui_menu_bar(uint64_t host, const uint8_t *wire, uint64_t length) {
    (void)host; (void)wire; (void)length;
    return 0;
}
uint64_t blood_ui_menu_press(uint64_t host, uint32_t key, uint32_t mods) {
    (void)host; (void)key; (void)mods;
    return 0;
}
uint64_t blood_ui_child_open(uint64_t host) {
    (void)host;
    return 0;
}
uint64_t blood_ui_child_place(uint64_t child, float x, float y, float w, float h) {
    (void)child; (void)x; (void)y; (void)w; (void)h;
    return 0;
}
uint64_t blood_ui_child_native(uint64_t child, uint32_t *kind) {
    (void)child;
    if (kind != NULL) *kind = UI_CHILD_NONE;
    return 0;
}
uint64_t blood_ui_child_close(uint64_t child) {
    (void)child;
    return 0;
}

uint64_t blood_ui_give_up(const uint8_t *memory, uint64_t length) {
    (void)memory;
    (void)length;
    return 0;
}
