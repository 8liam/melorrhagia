// Not in Blood's ui. What native.blood calls and each host implements; see that file.
#pragma once
#include <stdint.h>

// The event that carries all of it, EV_MENU of ui, and what `mods` says it is.
#define UI_NATIVE_EV        9u
#define UI_NATIVE_MENU      0u  // a: the number of the chosen item.
#define UI_NATIVE_DRAG      1u  // a, b: where files hover, in 1/16 points.
#define UI_NATIVE_DRAG_LEFT 2u
#define UI_NATIVE_DROP      3u  // a, b: where they fell.
#define UI_POINT_UNITS       16.0

// What `blood_ui_child_native` returns.
#define UI_CHILD_NONE   0u
#define UI_CHILD_NSVIEW 1u
#define UI_CHILD_HWND   2u
#define UI_CHILD_X11    3u

uint64_t blood_ui_menu_bar(uint64_t host, const uint8_t *wire, uint64_t length);
uint64_t blood_ui_menu_press(uint64_t host, uint32_t key, uint32_t mods);
uint64_t blood_ui_accept_files(uint64_t host, uint64_t on);
uint64_t blood_ui_dropped_file(uint64_t host, uint64_t index, uint8_t *out, uint64_t room);
uint64_t blood_ui_drop_press(uint64_t host, const uint8_t *path, uint64_t length, float x, float y);
uint64_t blood_ui_child_open(uint64_t host);
uint64_t blood_ui_child_place(uint64_t child, float x, float y, float w, float h);
uint64_t blood_ui_child_native(uint64_t child, uint32_t *kind);
uint64_t blood_ui_child_close(uint64_t child);
// The bytes may change to anything. The caller frees them next and never reads them again.
uint64_t blood_ui_give_up(const uint8_t *memory, uint64_t length);
