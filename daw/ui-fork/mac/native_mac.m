// Not in Blood's ui: the program's own menu bar, files dropped from Finder and views for plugins.
// Everything here runs on the main thread. native.blood holds the Blood side.
#import <AppKit/AppKit.h>
#include <stdint.h>
#include <string.h>
#include <sys/mman.h>
#include <unistd.h>
#include "../ui_host_abi.h"
#include "../native.h"

extern void *blood_mac_nswindow(uint64_t host);

static NSWindow *window_of(uint64_t host) {
    return NSThread.isMainThread ? (__bridge NSWindow *)blood_mac_nswindow(host) : nil;
}

static void post(uint64_t host, uint32_t what, int64_t a, int64_t b) {
    (void)blood_ui_post_event(host, UI_NATIVE_EV, what, a, b);
}

// Menu bar --------------------------------------------------------------------------------------

// A shortcut with Command and a printed character acts from the menu. Every other one is only
// shown: "L" or "Delete" must reach a focused text field, so the program handles it as a key.
@interface UiNativeMenu : NSMenu
@end

@implementation UiNativeMenu
- (BOOL)performKeyEquivalent:(NSEvent *)event {
    if ((event.modifierFlags & NSEventModifierFlagCommand) == 0) return NO;
    NSString *typed = event.charactersIgnoringModifiers;
    unichar first = typed.length ? [typed characterAtIndex:0] : 0;
    bool printed = first > ' ' && first < NSDeleteCharacter;
    return printed && [super performKeyEquivalent:event];
}
@end

@interface UiNativeMenus : NSObject
@property uint64_t host;
@end

@implementation UiNativeMenus
- (void)choose:(NSMenuItem *)item { post(self.host, UI_NATIVE_MENU, item.tag, 0); }
@end

static UiNativeMenus *g_menus;
static NSMutableArray<NSMenuItem *> *g_menu_items; // What the last call put into the system's bar.

typedef struct {
    const uint8_t *at;
    const uint8_t *end;
    bool ok;
} Wire;

static uint32_t take(Wire *w, size_t bytes) {
    if ((size_t)(w->end - w->at) < bytes) { w->ok = false; return 0; }
    uint32_t value = 0;
    for (size_t i = 0; i < bytes; i++) value |= (uint32_t)w->at[i] << (8 * i);
    w->at += bytes;
    return value;
}

static NSString *take_text(Wire *w) {
    size_t length = take(w, 2);
    if ((size_t)(w->end - w->at) < length) { w->ok = false; return @""; }
    NSString *text = [[NSString alloc] initWithBytes:w->at length:length encoding:NSUTF8StringEncoding];
    w->at += length;
    if (!text) w->ok = false;
    return text ?: @"";
}

// ui.tokens.KEY_* as the character AppKit draws and matches.
static NSString *key_text(uint32_t code) {
    enum { FIRST_F = 57364, LAST_F = FIRST_F + 34 };
    unichar key = 0;
    switch (code) {
        case 127:   key = NSBackspaceCharacter; break;
        case 57348: key = NSInsertFunctionKey; break;
        case 57349: key = NSDeleteFunctionKey; break;
        case 57350: key = NSLeftArrowFunctionKey; break;
        case 57351: key = NSRightArrowFunctionKey; break;
        case 57352: key = NSUpArrowFunctionKey; break;
        case 57353: key = NSDownArrowFunctionKey; break;
        case 57354: key = NSPageUpFunctionKey; break;
        case 57355: key = NSPageDownFunctionKey; break;
        case 57356: key = NSHomeFunctionKey; break;
        case 57357: key = NSEndFunctionKey; break;
        default:
            if (code >= FIRST_F && code <= LAST_F) key = (unichar)(NSF1FunctionKey + (code - FIRST_F));
            else if (code < 0xE000) key = (unichar)code;
    }
    return key ? [NSString stringWithCharacters:&key length:1] : @"";
}

static NSEventModifierFlags key_flags(uint32_t mods) {
    return ((mods & 1u) ? NSEventModifierFlagShift : 0) | ((mods & 2u) ? NSEventModifierFlagOption : 0)
        | ((mods & 4u) ? NSEventModifierFlagControl : 0) | ((mods & 8u) ? NSEventModifierFlagCommand : 0);
}

static NSMenuItem *take_item(Wire *w) {
    enum { ENABLED = 1, CHECKED = 2, HAS_KEY = 4 };
    uint32_t flags = take(w, 1);
    uint32_t number = take(w, 4);
    NSMenuItem *item = [[NSMenuItem alloc] initWithTitle:take_text(w) action:@selector(choose:) keyEquivalent:@""];
    item.target = g_menus;
    item.tag = number;
    item.enabled = (flags & ENABLED) != 0;
    item.state = (flags & CHECKED) ? NSControlStateValueOn : NSControlStateValueOff;
    if (flags & HAS_KEY) {
        item.keyEquivalent = key_text(take(w, 4));
        item.keyEquivalentModifierMask = key_flags(take(w, 2));
    }
    return item;
}

static NSMenuItem *take_menu(Wire *w, int depth) {
    enum { ITEM = 1, LINE = 2, OPEN = 3, CLOSE = 4, MAX_DEPTH = 8 };
    NSString *title = take_text(w);
    NSMenuItem *top = [[NSMenuItem alloc] initWithTitle:title action:nil keyEquivalent:@""];
    top.submenu = [[UiNativeMenu alloc] initWithTitle:title];
    top.submenu.autoenablesItems = NO;
    if (depth >= MAX_DEPTH) w->ok = false;
    while (w->ok) {
        switch (take(w, 1)) {
            case ITEM:  [top.submenu addItem:take_item(w)]; break;
            case LINE:  [top.submenu addItem:[NSMenuItem separatorItem]]; break;
            case OPEN:  [top.submenu addItem:take_menu(w, depth + 1)]; break;
            case CLOSE: return top;
            default:    w->ok = false;
        }
    }
    return top;
}

static NSMenuItem *titled(NSMenu *menu, NSString *title) {
    for (NSMenuItem *item in menu.itemArray) {
        NSString *own = item.submenu && menu == NSApp.mainMenu ? item.submenu.title : item.title;
        if ([own isEqualToString:title]) return item;
    }
    return nil;
}

static void add_at(NSMenu *menu, NSMenuItem *item, NSInteger at) {
    [menu insertItem:item atIndex:at];
    [g_menu_items addObject:item];
}

// The bar already has Edit, View and Window, which text fields and full screen need. Menus of those
// names get the program's items on top. An item the system's menu has too, such as Undo, stays the
// system's: ui hands its shortcut to the program as a key.
static void merge_menu(NSMenu *into, NSMenu *from) {
    NSInteger at = 0;
    while (from.numberOfItems > 0) {
        NSMenuItem *item = [from itemAtIndex:0];
        [from removeItemAtIndex:0];
        if (!item.isSeparatorItem && titled(into, item.title)) continue;
        add_at(into, item, at++);
    }
    if (at > 0) add_at(into, [NSMenuItem separatorItem], at);
}

uint64_t blood_ui_menu_bar(uint64_t host, const uint8_t *wire, uint64_t length) {
    enum { VERSION = 1, OPEN = 3, SYSTEM_END = 1 };
    if (!window_of(host) || !NSApp.mainMenu || !wire) return 0;
    if (!g_menus) {
        g_menus = [UiNativeMenus new];
        g_menu_items = [NSMutableArray new];
    }
    Wire w = { wire, wire + length, true };
    if (take(&w, 1) != VERSION) return 0;
    NSMutableArray<NSMenuItem *> *tops = [NSMutableArray new];
    while (w.ok && w.at < w.end) {
        if (take(&w, 1) != OPEN) return 0;
        [tops addObject:take_menu(&w, 0)];
    }
    if (!w.ok) return 0;

    for (NSMenuItem *old in g_menu_items) [old.menu removeItem:old];
    [g_menu_items removeAllObjects];
    g_menus.host = host;
    NSInteger at = 1; // After the program's own menu.
    for (NSMenuItem *top in tops) {
        NSMenuItem *own = titled(NSApp.mainMenu, top.submenu.title);
        if (own) {
            merge_menu(own.submenu, top.submenu);
            at = [NSApp.mainMenu indexOfItem:own] + 1;
        } else {
            add_at(NSApp.mainMenu, top, at++);
        }
    }
    return 1;
}

uint64_t blood_ui_menu_press(uint64_t host, uint32_t key, uint32_t mods) {
    NSWindow *window = window_of(host);
    NSString *typed = key_text(key);
    if (!window || typed.length == 0) return 0;
    NSEvent *event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:key_flags(mods)
                                     timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:window.windowNumber
                                       context:nil characters:typed charactersIgnoringModifiers:typed isARepeat:NO keyCode:0];
    for (NSMenuItem *top in NSApp.mainMenu.itemArray) {
        if ([top.submenu performKeyEquivalent:event]) return 1;
    }
    return 0;
}

// Views over the canvas ------------------------------------------------------------------------

// Popups are drawn in ui's overlay view, which has to stay above everything placed here.
static void add_below_overlay(NSView *content, NSView *view) {
    for (NSView *other in content.subviews) {
        if ([other isKindOfClass:NSClassFromString(@"UiOverlayMetalView")]) {
            [content addSubview:view positioned:NSWindowBelow relativeTo:other];
            return;
        }
    }
    [content addSubview:view];
}

// Files from Finder ------------------------------------------------------------------------------

@interface UiDropView : NSView
@property uint64_t host;
@property NSPoint last;
@property (copy) NSArray<NSURL *> *files;
@end

@implementation UiDropView
// The pointer goes through to the window below. Drags still arrive.
- (NSView *)hitTest:(NSPoint)point { (void)point; return nil; }

- (void)tell:(uint32_t)what at:(NSPoint)window_point {
    NSPoint at = [self convertPoint:window_point fromView:nil];
    self.last = window_point;
    post(self.host, what, (int64_t)(at.x * UI_POINT_UNITS), (int64_t)((self.bounds.size.height - at.y) * UI_POINT_UNITS));
}

- (BOOL)take:(id<NSDraggingInfo>)drag {
    self.files = [drag.draggingPasteboard readObjectsForClasses:@[ NSURL.class ]
                                                        options:@{ NSPasteboardURLReadingFileURLsOnlyKey : @YES }];
    return self.files.count > 0;
}

- (NSDragOperation)draggingEntered:(id<NSDraggingInfo>)drag {
    if (![self take:drag]) return NSDragOperationNone;
    [self tell:UI_NATIVE_DRAG at:drag.draggingLocation];
    return NSDragOperationCopy;
}

- (NSDragOperation)draggingUpdated:(id<NSDraggingInfo>)drag {
    if (self.files.count == 0) return NSDragOperationNone;
    if (!NSEqualPoints(self.last, drag.draggingLocation)) [self tell:UI_NATIVE_DRAG at:drag.draggingLocation];
    return NSDragOperationCopy;
}

- (void)draggingExited:(id<NSDraggingInfo>)drag {
    (void)drag;
    post(self.host, UI_NATIVE_DRAG_LEFT, 0, 0);
}

- (BOOL)performDragOperation:(id<NSDraggingInfo>)drag {
    if (![self take:drag]) return NO;
    [self tell:UI_NATIVE_DROP at:drag.draggingLocation];
    return YES;
}
@end

static UiDropView *drop_view(uint64_t host) {
    for (NSView *view in window_of(host).contentView.subviews) {
        if ([view isKindOfClass:UiDropView.class]) return (UiDropView *)view;
    }
    return nil;
}

uint64_t blood_ui_accept_files(uint64_t host, uint64_t on) {
    NSView *content = window_of(host).contentView;
    if (!content) return 0;
    UiDropView *view = drop_view(host);
    if (!on) {
        [view removeFromSuperview];
        return 1;
    }
    if (view) return 1;
    view = [[UiDropView alloc] initWithFrame:content.bounds];
    view.host = host;
    view.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    [view registerForDraggedTypes:@[ NSPasteboardTypeFileURL ]];
    add_below_overlay(content, view);
    return 1;
}

uint64_t blood_ui_dropped_file(uint64_t host, uint64_t index, uint8_t *out, uint64_t room) {
    NSArray<NSURL *> *files = drop_view(host).files;
    if (index >= files.count) return 0;
    const char *path = files[index].fileSystemRepresentation;
    size_t length = strlen(path);
    if (length <= room && out) memcpy(out, path, length);
    return length;
}

// Stands in for Finder, so a test needs no hand on the mouse.
@interface UiFakeDrag : NSObject
@property NSPasteboard *draggingPasteboard;
@property NSPoint draggingLocation;
@end
@implementation UiFakeDrag
@end

uint64_t blood_ui_drop_press(uint64_t host, const uint8_t *path, uint64_t length, float x, float y) {
    UiDropView *view = drop_view(host);
    NSString *name = [[NSString alloc] initWithBytes:path length:length encoding:NSUTF8StringEncoding];
    if (!view || !name) return 0;
    UiFakeDrag *drag = [UiFakeDrag new];
    drag.draggingPasteboard = [NSPasteboard pasteboardWithUniqueName];
    drag.draggingLocation = [view convertPoint:NSMakePoint(x, view.bounds.size.height - y) toView:nil];
    [drag.draggingPasteboard writeObjects:@[ [NSURL fileURLWithPath:name] ]];
    id<NSDraggingInfo> info = (id<NSDraggingInfo>)drag;
    bool took = [view draggingEntered:info] == NSDragOperationCopy && [view performDragOperation:info];
    [drag.draggingPasteboard releaseGlobally];
    return took;
}

// Views for plugins --------------------------------------------------------------------------------

// What a plugin gets as its parent. Its content is clipped to it and it paints nothing itself.
@interface UiChildView : NSView
@end

@implementation UiChildView
- (BOOL)isFlipped { return YES; }
@end

static NSMutableDictionary<NSNumber *, UiChildView *> *g_children;
static uint64_t g_child_count;

uint64_t blood_ui_child_open(uint64_t host) {
    NSView *content = window_of(host).contentView;
    if (!content) return 0;
    if (!g_children) g_children = [NSMutableDictionary new];
    UiChildView *view = [[UiChildView alloc] initWithFrame:NSZeroRect];
    view.hidden = YES;
    view.clipsToBounds = YES;
    add_below_overlay(content, view);
    g_children[@(++g_child_count)] = view;
    return g_child_count;
}

uint64_t blood_ui_child_place(uint64_t child, float x, float y, float w, float h) {
    UiChildView *view = NSThread.isMainThread ? g_children[@(child)] : nil;
    NSView *content = view.superview;
    if (!content) return 0;
    view.hidden = !(w > 0 && h > 0);
    if (view.hidden) return 1;
    NSRect frame = NSMakeRect(x, content.isFlipped ? y : content.bounds.size.height - y - h, w, h);
    if (!NSEqualRects(view.frame, frame)) view.frame = frame;
    return 1;
}

uint64_t blood_ui_child_native(uint64_t child, uint32_t *kind) {
    UiChildView *view = g_children[@(child)];
    if (kind) *kind = view ? UI_CHILD_NSVIEW : UI_CHILD_NONE;
    return (uint64_t)(__bridge void *)view;
}

uint64_t blood_ui_child_close(uint64_t child) {
    UiChildView *view = NSThread.isMainThread ? g_children[@(child)] : nil;
    if (!view) return 0;
    [view removeFromSuperview];
    [g_children removeObjectForKey:@(child)];
    return 1;
}

// Memory ----------------------------------------------------------------------------------------

uint64_t blood_ui_give_up(const uint8_t *memory, uint64_t length) {
    // Only whole pages inside the block, so nothing next to it is touched.
    uintptr_t page = (uintptr_t)getpagesize();
    uintptr_t from = ((uintptr_t)memory + page - 1) & ~(page - 1);
    uintptr_t to = ((uintptr_t)memory + length) & ~(page - 1);
    return to > from && madvise((void *)from, to - from, MADV_FREE_REUSABLE) == 0;
}
