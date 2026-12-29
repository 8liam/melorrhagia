//! Strengths and sizes of the marks the panels share.

/// Group that a stained element and its hover layers form. Layers answer to
/// the closest one, so stained elements may sit inside each other.
pub(super) const GROUP: &str = "stain";
/// Id of the layer that shows while the mouse is down.
pub(super) const PRESSED: &str = "stain-pressed";

/// Strength of the dried film behind a group on dark and on light themes.
/// Dark cracks under dark text have to stay faint.
pub(super) const FILM_ALPHA: (f32, f32) = (0.85, 0.35);
/// Strength of a hover stain on dark and on light themes.
pub(super) const HOVER_ALPHA: (f32, f32) = (0.75, 0.80);
/// How much fresh blood a selected and a pressed mark hold, on dark and on
/// light themes.
pub(super) const SELECTED_BLOOD: (f32, f32) = (0.34, 0.22);
pub(super) const PRESSED_BLOOD: (f32, f32) = (0.55, 0.34);

/// Width of a splat around a bead, as a share of the bead.
pub(super) const BEAD_SPLAT: f32 = 1.9;
/// Size of a dried bead, as a share of a wet one.
pub(super) const BEAD_DRIED: f32 = 0.8;
/// Line width of the ring around a bead, and its distance from it.
pub(super) const BEAD_RING: f32 = 1.5;
pub(super) const BEAD_RING_GAP: f32 = 2.0;

/// Shortest thumb of a scroll run, as in the component library's scrollbar.
pub(super) const MIN_THUMB: f32 = 48.0;
/// Strength of the dried run behind the thumb.
pub(super) const RUN_ALPHA: f32 = 0.35;

/// Strength of the sheen on a scroll thumb under the pointer.
pub(super) const THUMB_SHEEN: f32 = 0.22;

/// The stain of an empty panel.
pub(super) const EMPTY_STAIN: f32 = 132.0;
pub(super) const EMPTY_ALPHA: (f32, f32) = (0.55, 0.40);
pub(super) const EMPTY_GAP: f32 = 4.0;
pub(super) const EMPTY_TEXT: f32 = 12.0;
pub(super) const EMPTY_PADDING: f32 = 12.0;
