# Our copy of Blood's ui

This is `pkg/ui` of Blood 0.0.26 (MIT, see [LICENSE](LICENSE)) with the changes below. Blood finds a package by its name, so a program that depends on `ui` inside this workspace gets this copy. The commit "copy Blood's ui package 0.0.26" holds the untouched files, and `git diff 28c887d5 -- daw/ui-fork` shows every change since.

Left out of the copy: `android/`, `app/`, `examples/`, `terminal/`, `web/` and `android_vk_tests.blood`, which compiles the C files of `android/`. Nothing here uses them. File dialogs are in `desktop/` (package `ui.desktop`), which is unchanged.

## Changes

| Change | Files | Why |
|---|---|---|
| Packages of Blood get `source: .Blood` | `package.blood`, `render_plan/package.blood` | They are not in this workspace |
| Tests read their sources from `daw/ui-fork` | `*_tests.blood` | They name files from the root of the repository. Checks of files that are not here are gone |
| Marks in the image pass | `mac/shaders.metal.inc`, `linux/shaders.wgsl.inc`, `win/shaders.hlsl` and the built `mac/shaders.metallib`, `win/shaders_dxil.inc` | One ink, wet or dried, from a sheet that holds tone, gloss and coverage. Bent pieces make ribbons. Without a mark bit in `flags` the pass does what it did |
| Canvases | `painting.blood`, `slab/slab.blood`, `gpu/abi.blood`, `gpu/encode.blood`, `routing/projection.blood`, `window/core.blood`, `window/shell.blood` | An app paints boxes of a view with instances of its own. `ui` places them in the right draw band and tells where they are. The app no longer reaches into `Window.core.fb` |
| Spaces of canvases | `painting.blood`, `slab/slab.blood` | Editors of plugins use the same canvas families, and several of them show in one window. `View.space_canvases` numbers what one of them drew |
| An unknown image id stops the program | `view.blood` | The hosts throw the whole frame away without a word when an instance names an image they do not have |
| `ui.engine.RUN_OVERLAY` | `painting.blood` | Text over a menu needs a bit that had no name |
| Nine more cursors | `host/abi.blood`, `ui_host_abi.h`, `mac/shell_mac.m`, `linux/{shell,x11,wayland}_linux.c`, `linux/shell_linux.h`, `win/shell_win.c`, `win/ui_win.h` | Cross, move, open and closed hand, both diagonals, forbidden, pencil, scissors |
| Focus of canvases | `routing/projection.blood`, `routing/routes.blood` | A canvas or a box that hears the pointer and no keys was a stop of Tab, and a focused one got a ring over its own focus line |
| Selected text in the color of the caret | `slab/field.blood` | It was always blue. A field that sets `Style.caret_ink` now selects in that color |
| Text as heavy as in other Mac programs | `mac/metal_mac.m` | CoreGraphics thickens glyphs by the lightness of their ink (font smoothing), and gpui does the same. `ui` had it switched off, so light text on dark looked thin. A glyph is now cached once for each of the five weights in use. `defaults write -g AppleFontSmoothing -int 0` turns it off, as everywhere |
| A focus ring in the ink of the app | `style.blood`, `gpu/encode.blood` | gpui-component draws a glow of three points at half the strength of the focus color right around a field. `Style.focus_glow` gives that ring in the color of the caret, with the opacity it says. The control draws it itself, without `focus_for`. Without it the ring of `ui` stays |
| A picture before a menu item | `menu.blood` | Some items have a glyph. `Menu.picture` keeps its number for the app that draws the menu. It is not in the wire format |
| `Scene.focus_next` | `step.blood` | `Input.Focus` only knows the controls of the last build, so a dialog that opened needed a frame of its own before it could get the keyboard. This does what `Cmds.focus` does, for a program whose loop decides about the focus |
| A wheel goes on to what lies under | `step.blood` | Only the topmost node that hears the wheel was asked. When it passed, nobody below heard of it, so a fader inside a row that scrolls sideways stopped the row |
| A left press goes through a box that hears only the wheel | `step.blood`, `routing/{authority,routes}.blood` | The right and the middle button already did. The left one was swallowed by the header row of the channel rack, which listens for Shift and the wheel, so the rack could not be dragged by the gaps in it |
| Shortcuts on every layout | `step.blood`, `window/core.blood`, `mac/shell_mac.m`, `linux/{shell,x11}_linux.c` | A letter that is not Latin was no shortcut, and with Caps Lock no letter was. When no shortcut has the typed letter, the one the key has on a Latin layout counts, unless something with the focus wants text. gpui does the same. The hosts now send that letter in `EV_TEXT.a` and with chords |
| The end of a key on Linux | `linux/{shell,x11,wayland}_linux.c`, `linux/shell_linux.h` | Linux never sent `EV_KEY_UP`, so a note played on the typing keyboard did not end. X11 also asks for repeats without made-up releases |
| F11 goes to the app | `linux/shell_linux.c`, `win/shell_win.c` | The hosts kept it for full screen, and the app has a command on it. `-DUI_WIN_F11_FULLSCREEN=1` brings it back on Windows, for the tests of that code |
| Menu bar, dropped files, plugin views | `native.blood`, `native.h`, `mac/native_mac.m`, `linux/native_linux.c`, `win/native_win.c`, `package.blood` | `ui` builds menus and encodes them, but no host shows them. The other two do not exist |
| Less work in a frame that rebuilds | `view.blood`, `step.blood`, `routing/{authority,projection,routes}.blood`, `slab/motion.blood`, `gpu/render_queue.blood`, `mac/metal_mac.m` | A wheel turn rebuilds the view. For each control `ui` searched the marks up to ten times, copied two whole styles to learn that nothing moves, and looked through all images twice for foreign textures. It now walks the marks once, leaves nodes without motion early and looks once. A centered short label keeps the bounds of its ink |
| Memory given back | `native.blood`, `native.h`, `mac/native_mac.m`, `linux/native_linux.c`, `win/native_win.c` | `ui.give_up_pages` frees a large block and tells macOS that its pages are free, because the allocator there keeps them. On Linux and Windows it only frees the block |
| Cheaper marks on the Mac | `mac/shaders.metal.inc` and the built `mac/shaders.metallib` | Every pixel of a flat mark turned the same ink into light, and every other one undid the sRGB of three channels to use one or two. The vertex stage does the first, and the second takes only what it needs. The pictures are the same to the last bit. The shaders of Linux and Windows still do the old sums, nothing here can build or run them |
| Four tests end early on Windows | `win_shell_tests.blood`, `gpu/rounded_clip_tests.blood` | The two smoke programs and the drawn part of the rounded clip fail on GitHub's machines, which have no display, with Blood's own files too. A Windows PC still runs them. The fourth checks a build script of the Mac |
| Three checks of text on the Mac | `mac/smoke_mac.m`, `mac_smoke_tests.blood`, `quick_wins_tests.blood` | They expected glyphs without font smoothing: one upload for each letter in every ink, capitals centered to half a point, and a semibold that is at most 6 % darker than CoreText's own. Smoothing makes up to five pictures of a letter, adds a pixel on top and darkens thin strokes |
| Tints in the snapping test | `win/smoke_win.c` | It used the flag bits 6 and 7 as "reserved". They are marks now |

New tests are in `painting_tests.blood`, `native_tests.blood`, `latin_key_tests.blood` and `host/pointer_cursor_tests.blood`. `mac/smoke_mac.m` checks the new cursors as well.

## What each system has

| | macOS | Windows | Linux |
|---|---|---|---|
| Marks | drawn and tested | compiled, never run | checked with naga, never run |
| Pencil and scissors | drawn here | pen of the system, cross | pencil on X11, else a cross |
| Weight of text | as gpui | thinner than gpui | thinner than gpui |
| Menu bar | yes | returns false, draw it in the window | returns false, draw it in the window |
| Dropped files | hover and drop | drop only, never run | returns false |
| Plugin view | `NSView` | declared, returns none | declared, returns none |

A window that is resized by hand on macOS runs a loop of AppKit in which `poll` does not return. `ui` redraws by itself there, unless the view has a canvas, which it cannot paint. A program with canvases uses `Window.poll_live` and a callback of its own. `daw/blood-kit/README.md` shows it.

On Windows and Linux gpui raises the contrast of a glyph and corrects its gamma in the shader. The shaders of `ui` use the coverage as it is, so light text on dark is thinner there than in the Rust app. This was found by reading both sources, no PC was at hand. The size, tracking and width of text follow the same font on all three systems.

## Build the shaders

`sh daw/ui-fork/build-shaders.sh --check` tells whether the built files belong to the sources.

- macOS: `sh daw/ui-fork/mac/build-metallib.sh` needs the Metal toolchain (`xcodebuild -downloadComponent MetalToolchain`). With a stale library the program compiles the source when it starts, which took 0.3 to 0.5 s the first time on an M6 and is cached after that.
- Windows: `DXC=<path to dxc> sh daw/ui-fork/win/build-dxil.sh` runs on Linux too. The files here come from DXC 1.10.2611.
- Linux: the source ships. `naga daw/ui-fork/linux/shaders.wgsl.inc` checks it after a copy with the ending `.wgsl`.

## Move to a newer release

1. Copy `pkg/ui` of the new tag over this folder without the parts left out above, and commit that alone.
2. Take `source: .Blood` into the two `package.blood` files, then change the paths of the tests:

   ```sh
   grep -rl 'pkg/ui' daw/ui-fork --include='*_tests.blood' |
     xargs sed -i '' -e 's|"pkg/ui|"daw/ui-fork|g' -e 's|-Ipkg/ui|-Idaw/ui-fork|g'
   ```

3. Apply our commits with `git cherry-pick`. The files `painting.blood` and `native*` are ours and never conflict.
4. Build the shaders, then run `blood check`, `blood lint` and `blood test` for the package.
5. Change `toolchain` in `workspace.blood` and the version at the top of this page.
