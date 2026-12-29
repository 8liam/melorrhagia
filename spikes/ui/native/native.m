// The few things Blood's ui package does not offer on a Mac: menus of our own,
// files dropped from Finder, a view for a plugin to draw into, and clocks.
#import <AppKit/AppKit.h>
#include <stdint.h>
#include <time.h>

// Both come from the ui package.
extern void *blood_mac_nswindow(uint64_t host);
extern uint64_t blood_ui_post_event(uint64_t host, uint64_t kind, uint64_t mods, int64_t a, int64_t b);

enum { EV_MENU = 9 };

uint64_t proof_thread_ns(void) { return clock_gettime_nsec_np(CLOCK_THREAD_CPUTIME_ID); }

uint64_t proof_process_ns(void) { return clock_gettime_nsec_np(CLOCK_PROCESS_CPUTIME_ID); }

static NSWindow *window_of(uint64_t host) { return (__bridge NSWindow *)blood_mac_nswindow(host); }

static NSString *text_of(const uint8_t *bytes, size_t length) {
    return [[NSString alloc] initWithBytes:bytes length:length encoding:NSUTF8StringEncoding];
}

// Menus ---------------------------------------------------------------------

@interface ProofMenus : NSObject
@property uint64_t host;
@end

@implementation ProofMenus
- (void)choose:(NSMenuItem *)item { blood_ui_post_event(self.host, EV_MENU, 0, item.tag, 0); }
@end

static ProofMenus *g_menus;

static NSMenu *menu_named(NSString *name) {
    for (NSMenuItem *top in NSApp.mainMenu.itemArray) {
        if ([top.submenu.title isEqualToString:name]) return top.submenu;
    }
    NSMenuItem *top = [[NSMenuItem alloc] initWithTitle:name action:nil keyEquivalent:@""];
    top.submenu = [[NSMenu alloc] initWithTitle:name];
    // After the program's own menu, in the order they are asked for, before Edit.
    NSInteger at = 1;
    while (at < NSApp.mainMenu.numberOfItems && [NSApp.mainMenu itemAtIndex:at].tag == EV_MENU) at++;
    top.tag = EV_MENU;
    [NSApp.mainMenu insertItem:top atIndex:at];
    return top.submenu;
}

// Adds a choice with Command and a letter as its shortcut. Choosing it posts `id`.
bool proof_menu_add(uint64_t host, const uint8_t *menu, size_t menu_len, const uint8_t *title, size_t title_len,
                    uint32_t letter, bool shift, uint32_t id) {
    if (!NSApp.mainMenu) return false;
    if (!g_menus) g_menus = [ProofMenus new];
    g_menus.host = host;
    unichar key = (unichar)letter;
    NSMenuItem *item = [menu_named(text_of(menu, menu_len)) addItemWithTitle:text_of(title, title_len)
                                                                     action:@selector(choose:)
                                                              keyEquivalent:[NSString stringWithCharacters:&key length:1]];
    item.keyEquivalentModifierMask = NSEventModifierFlagCommand | (shift ? NSEventModifierFlagShift : 0);
    item.target = g_menus;
    item.tag = id;
    return true;
}

// Sends Command and a letter through the window as a key press would. For the self check.
bool proof_menu_press(uint64_t host, uint32_t letter) {
    unichar key = (unichar)letter;
    NSString *typed = [NSString stringWithCharacters:&key length:1];
    NSEvent *event = [NSEvent keyEventWithType:NSEventTypeKeyDown location:NSZeroPoint modifierFlags:NSEventModifierFlagCommand
                                     timestamp:NSProcessInfo.processInfo.systemUptime windowNumber:window_of(host).windowNumber context:nil
                                    characters:typed charactersIgnoringModifiers:typed isARepeat:NO keyCode:0];
    return [NSApp.mainMenu performKeyEquivalent:event];
}

// Files from Finder -----------------------------------------------------------

@interface ProofDrop : NSView
@property uint64_t host;
@property uint32_t message;
@property NSArray<NSURL *> *files;
@end

@implementation ProofDrop
// The pointer goes through to the window below. Drags still arrive.
- (NSView *)hitTest:(NSPoint)point { (void)point; return nil; }
- (NSDragOperation)draggingEntered:(id<NSDraggingInfo>)drag { (void)drag; return NSDragOperationCopy; }
- (BOOL)performDragOperation:(id<NSDraggingInfo>)drag {
    self.files = [drag.draggingPasteboard readObjectsForClasses:@[ NSURL.class ] options:@{NSPasteboardURLReadingFileURLsOnlyKey : @YES}];
    if (self.files.count == 0) return NO;
    NSPoint at = [self convertPoint:drag.draggingLocation fromView:nil];
    int64_t x = (int64_t)at.x, y = (int64_t)(self.bounds.size.height - at.y);
    return blood_ui_post_event(self.host, EV_MENU, 0, self.message, x << 16 | y) == 1;
}
@end

static ProofDrop *g_drop;

// Lets files fall on the window. Each drop posts `id` and the point in one number.
bool proof_drop_open(uint64_t host, uint32_t id) {
    NSView *content = window_of(host).contentView;
    if (!content) return false;
    g_drop = [[ProofDrop alloc] initWithFrame:content.bounds];
    g_drop.host = host;
    g_drop.message = id;
    g_drop.autoresizingMask = NSViewWidthSizable | NSViewHeightSizable;
    [g_drop registerForDraggedTypes:@[ NSPasteboardTypeFileURL ]];
    [content addSubview:g_drop];
    return true;
}

// Copies the path of file `index` of the last drop. Returns its length, 0 when there is none.
uint64_t proof_drop_path(uint64_t index, uint8_t *out, size_t room) {
    if (index >= g_drop.files.count) return 0;
    const char *path = g_drop.files[index].fileSystemRepresentation;
    size_t length = strlen(path);
    if (length > room) return 0;
    memcpy(out, path, length);
    return length;
}

@interface ProofDrag : NSObject
@property NSPasteboard *draggingPasteboard;
@property NSPoint draggingLocation;
@end
@implementation ProofDrag
@end

// Acts as Finder letting go of a file. For the self check.
bool proof_drop_fake(const uint8_t *path, size_t length) {
    ProofDrag *drag = [ProofDrag new];
    drag.draggingPasteboard = [NSPasteboard pasteboardWithUniqueName];
    drag.draggingLocation = NSMakePoint(400, 300);
    [drag.draggingPasteboard writeObjects:@[ [NSURL fileURLWithPath:text_of(path, length)] ]];
    BOOL took = [g_drop performDragOperation:(id<NSDraggingInfo>)drag];
    [drag.draggingPasteboard releaseGlobally];
    return took;
}

// A place for a plugin ----------------------------------------------------------

@interface ProofPlugin : NSView
@property uint64_t draws;
@end

@implementation ProofPlugin
- (void)drawRect:(NSRect)dirty {
    (void)dirty;
    self.draws++;
    [[NSColor colorWithSRGBRed:0.13 green:0.02 blue:0.03 alpha:1] setFill];
    NSRectFill(self.bounds);
    [@"A plugin draws here" drawAtPoint:NSMakePoint(16, 16) withAttributes:@{
        NSFontAttributeName : [NSFont systemFontOfSize:13],
        NSForegroundColorAttributeName : NSColor.whiteColor
    }];
}
@end

static ProofPlugin *g_plugin;

// Puts an NSView at a place in the window, in points from its top left corner.
// Returns the view, which is what a plugin takes as its parent. A width of 0 takes it away.
uint64_t proof_plugin_place(uint64_t host, float x, float y, float w, float h) {
    NSView *content = window_of(host).contentView;
    if (!content) return 0;
    if (w <= 0) {
        [g_plugin removeFromSuperview];
        g_plugin = nil;
        return 0;
    }
    if (!g_plugin) {
        g_plugin = [[ProofPlugin alloc] initWithFrame:NSZeroRect];
        [content addSubview:g_plugin];
    }
    double top = content.isFlipped ? y : content.bounds.size.height - y - h;
    NSRect frame = NSMakeRect(x, top, w, h);
    if (!NSEqualRects(g_plugin.frame, frame)) g_plugin.frame = frame;
    return (uint64_t)(__bridge void *)g_plugin;
}

uint64_t proof_plugin_draws(void) { return g_plugin.draws; }

// Closes the file dialog that is open after `ms`. For the self check.
void proof_dialog_cancel(uint64_t ms) {
    CFRunLoopTimerRef timer = CFRunLoopTimerCreateWithHandler(NULL, CFAbsoluteTimeGetCurrent() + (double)ms / 1000.0, 0, 0, 0, ^(CFRunLoopTimerRef t) {
        (void)t;
        if ([NSApp.modalWindow isKindOfClass:NSSavePanel.class]) [(NSSavePanel *)NSApp.modalWindow cancel:nil];
    });
    CFRunLoopAddTimer(CFRunLoopGetMain(), timer, kCFRunLoopCommonModes);
    CFRelease(timer);
}
