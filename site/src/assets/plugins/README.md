# Plugin pictures

One picture of the editor of every built-in, named by its id without `openstudio.`. They are the app's own editors in the theme Clot, drawn without a window. Do not edit them by hand. Take them again after an editor changes, from the root of the repository:

```sh
blood build daw/panels/param_editor/gallery --release -o target/editor-gallery
target/editor-gallery capture FOLDER
```

This writes `<id>-<tab>.png` for every tab, 1000 points high. A word after the folder, such as `prism`, takes only the plugins whose id holds it.

The site has the first tab of each plugin, except for the pads, the Step Bass and the Xenology (second tab), Weave (its third picture, a chain with a node selected) and Shift (fourth tab). Cut off the empty part below the editor, leave the same margin as at the top, and save as lossless WebP, at most 1800 pixels wide. Lossy WebP shifts red towards other hues, and `scripts/blood/check-hue.py` refuses it.
