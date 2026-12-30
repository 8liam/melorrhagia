// Not in Blood's ui. Linux has no menu bar of the system: the program draws its own. Files dropped
// on the window (XDND, wl_data_device) and X11 windows for plugins are declared, not written.
#include "native.h"
#include <stddef.h>

uint64_t blood_ui_menu_bar(uint64_t host, const uint8_t *wire, uint64_t length) {
    (void)host; (void)wire; (void)length;
    return 0;
}
uint64_t blood_ui_menu_press(uint64_t host, uint32_t key, uint32_t mods) {
    (void)host; (void)key; (void)mods;
    return 0;
}
uint64_t blood_ui_accept_files(uint64_t host, uint64_t on) {
    (void)host; (void)on;
    return 0;
}
uint64_t blood_ui_dropped_file(uint64_t host, uint64_t index, uint8_t *out, uint64_t room) {
    (void)host; (void)index; (void)out; (void)room;
    return 0;
}
uint64_t blood_ui_drop_press(uint64_t host, const uint8_t *path, uint64_t length, float x, float y) {
    (void)host; (void)path; (void)length; (void)x; (void)y;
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
