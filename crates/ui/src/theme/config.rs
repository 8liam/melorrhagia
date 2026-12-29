//! The palettes of every theme and the default sizes. The only place with hex colors.

use super::types::{AccentPalette, BloodLight, Palette};

/// Corner radius of a small button, row or swatch.
pub const CONTROL_CORNER: f32 = 3.0;
/// Corner radius of a menu, tooltip or other floating surface, and of the
/// component library's buttons and inputs.
pub const SURFACE_CORNER: f32 = 5.0;
/// Corner radius of a dialog or notification.
pub(super) const DIALOG_CORNER: f32 = 7.0;

/// The second accent on the dark themes' surfaces: marrow, paler and pinker
/// than the first.
const MARROW_ON_DARK: AccentPalette = AccentPalette {
    accent: 0xffb3a8,
    hover: 0xffc8bf,
    active: 0xef9c90,
    ink: 0x2b0709,
    tint: 0x8c3a50,
};

/// The second accent on the light theme's surfaces.
const MARROW_ON_LIGHT: AccentPalette = AccentPalette {
    accent: 0x8a2440,
    hover: 0xa23450,
    active: 0x741a34,
    ink: 0xfff5f4,
    tint: 0xb8606e,
};

/// Clot. A black room: everything dried except what is alive.
pub(super) const CLOT: Palette = Palette {
    light: false,
    blood: BLOOD_ON_DARK,
    background: 0x140c0d,
    panel: 0x1f1415,
    panel_header: 0x291b1c,
    title_bar: 0x332223,
    border: 0x0e0809,
    hover: 0x45292b,
    text: 0xf8ebe8,
    text_muted: 0xcfb2ae,
    accent: 0xff4535,
    accent_hover: 0xff6450,
    accent_active: 0xee3626,
    accent_ink: 0x260406,
    tool_face: 0x382325,
    tool_bevel: 0x4b3032,
    tool_active_glyph: 0xff8f7e,
    active: 0x4c1b1d,
    selected: 0x331f21,
    step_on: 0xe82a1e,
    step_on_alt: 0xff9886,
    step_off: 0x41292b,
    step_off_alt: 0x51302f,
    grid_bar: 0x3a2628,
    grid_beat: 0x2e1e1f,
    grid_step: 0x221617,
    grid_row: 0x1d1213,
    grid_row_alt: 0x150d0e,
    ruler: 0x1a1011,
    note: 0xc8201f,
    note_selected: 0xffa294,
    clip_pattern: 0x9c1f27,
    clip_audio: 0x6f2a34,
    clip_ink: 0xfff1ee,
    clip_ink_inverse: 0x1a0a0b,
    selection: 0xff4535,
    timeline_selection: 0xf03a30,
    playhead: 0xff4535,
    meter_low: 0xc4231f,
    meter_mid: 0xff5038,
    meter_high: 0xffc4b6,
    muted: 0x7a5450,
    led_on: 0xff4a36,
    led_off: 0x170d0e,
    fader_cap: 0xd9b9b3,
    fader_cap_selected: 0xff4535,
    record: 0xff5a4c,
    lcd_face: 0x140c0d,
    lcd_digit: 0xf8ebe8,
    pale_field: 0x140c0d,
    pale_field_ink: 0xf8ebe8,
    white_key: 0xefdcd7,
    black_key: 0x3a2022,
    success: 0xf1b9ae,
    aqua: MARROW_ON_DARK,
};

/// Gauze. Blood on bandage: warm cloth and dark red ink.
pub(super) const GAUZE: Palette = Palette {
    light: true,
    blood: BloodLight {
        clot: 0.20,
        arterial: 0.50,
        serum: 0.58,
        floor: 0.12,
    },
    background: 0xeee0db,
    panel: 0xfaf2ef,
    panel_header: 0xf3e7e3,
    title_bar: 0xe3d0c9,
    border: 0xdcc8c0,
    hover: 0xebd6cf,
    text: 0x2a0c0e,
    text_muted: 0x623535,
    accent: 0xbd1c1b,
    accent_hover: 0xcc2c28,
    accent_active: 0xa81719,
    accent_ink: 0xfff3f0,
    tool_face: 0xfffaf8,
    tool_bevel: 0xdfcbc3,
    tool_active_glyph: 0x8c1416,
    active: 0xf7dad2,
    selected: 0xecdcd6,
    step_on: 0xa51b1d,
    step_on_alt: 0xcc4a3b,
    step_off: 0xe2cec7,
    step_off_alt: 0xebd0c8,
    grid_bar: 0xdbc7bf,
    grid_beat: 0xe4d3cc,
    grid_step: 0xebddd8,
    grid_row: 0xf8efec,
    grid_row_alt: 0xefe3df,
    ruler: 0xe5d5cf,
    note: 0xb3232a,
    note_selected: 0x5c0b13,
    clip_pattern: 0xdba79f,
    clip_audio: 0xc9959a,
    clip_ink: 0x2a0c0e,
    clip_ink_inverse: 0xfffaf8,
    selection: 0xcc2c28,
    timeline_selection: 0xf03a30,
    playhead: 0xbd1c1b,
    meter_low: 0xb3232a,
    meter_mid: 0x8c1416,
    meter_high: 0x4c0810,
    muted: 0xb58d86,
    led_on: 0xab1c1d,
    led_off: 0xdac5bd,
    fader_cap: 0x7c3f3c,
    fader_cap_selected: 0xbd1c1b,
    record: 0xc01c1e,
    lcd_face: 0xeee0db,
    lcd_digit: 0x2a0c0e,
    pale_field: 0xeee0db,
    pale_field_ink: 0x2a0c0e,
    white_key: 0xfdf8f7,
    black_key: 0x5b2c2d,
    success: 0x7d3a30,
    aqua: MARROW_ON_LIGHT,
};

/// Flesh. Raw mid-tone meat, with marks lighter or darker than it.
pub(super) const FLESH: Palette = Palette {
    light: false,
    blood: BLOOD_ON_DARK,
    background: 0x552424,
    panel: 0x70322f,
    panel_header: 0x7a3935,
    title_bar: 0x7a3935,
    border: 0x48191a,
    hover: 0x8a4841,
    text: 0xfff2ef,
    text_muted: 0xfbdcd5,
    accent: 0xffa999,
    accent_hover: 0xffbcae,
    accent_active: 0xf29483,
    accent_ink: 0x3b0a0c,
    tool_face: 0x5a2626,
    tool_bevel: 0x8d4d47,
    tool_active_glyph: 0xffd5cb,
    active: 0x8b2c2a,
    selected: 0x7c3d39,
    step_on: 0xffd3c9,
    step_on_alt: 0xffb09f,
    step_off: 0x8a4b45,
    step_off_alt: 0x95504a,
    grid_bar: 0x6a302e,
    grid_beat: 0x602a29,
    grid_step: 0x5b2726,
    grid_row: 0x5a2726,
    grid_row_alt: 0x6a302e,
    ruler: 0x431a1b,
    note: 0xf5907f,
    note_selected: 0xffe3dc,
    clip_pattern: 0x9c1f27,
    clip_audio: 0x7d2434,
    clip_ink: 0xfff4f1,
    clip_ink_inverse: 0x1c0708,
    selection: 0xffa999,
    timeline_selection: 0xff5a4a,
    playhead: 0xffa999,
    meter_low: 0xee7464,
    meter_mid: 0xffa999,
    meter_high: 0xffe3dc,
    muted: 0xa56c65,
    led_on: 0xffb3a4,
    led_off: 0x351213,
    fader_cap: 0xe8c6bf,
    fader_cap_selected: 0xffa999,
    record: 0xffa093,
    lcd_face: 0x552424,
    lcd_digit: 0xfff2ef,
    pale_field: 0x552424,
    pale_field_ink: 0xfff2ef,
    white_key: 0xf4dfda,
    black_key: 0x5a2626,
    success: 0xffd8cf,
    aqua: MARROW_ON_DARK,
};

/// Vein. Deoxygenated: deep wine and purple black.
pub(super) const VEIN: Palette = Palette {
    light: false,
    blood: BLOOD_ON_DARK,
    background: 0x1b080d,
    panel: 0x2a1017,
    panel_header: 0x36151e,
    title_bar: 0x421b26,
    border: 0x160509,
    hover: 0x562634,
    text: 0xfbecee,
    text_muted: 0xd9b4bc,
    accent: 0xf84b58,
    accent_hover: 0xff6e78,
    accent_active: 0xe63c4a,
    accent_ink: 0x2b030a,
    tool_face: 0x471e29,
    tool_bevel: 0x592836,
    tool_active_glyph: 0xff9ea6,
    active: 0x5e1626,
    selected: 0x421a25,
    step_on: 0xf0505c,
    step_on_alt: 0xffa0a4,
    step_off: 0x52232f,
    step_off_alt: 0x5f2a35,
    grid_bar: 0x411b26,
    grid_beat: 0x34141d,
    grid_step: 0x290f16,
    grid_row: 0x250d14,
    grid_row_alt: 0x1d0a0f,
    ruler: 0x210b11,
    note: 0xc22f45,
    note_selected: 0xffc0c0,
    clip_pattern: 0x861c33,
    clip_audio: 0x6b2a3b,
    clip_ink: 0xfff1f2,
    clip_ink_inverse: 0x1a070c,
    selection: 0xf84b58,
    timeline_selection: 0xf03a44,
    playhead: 0xf84b58,
    meter_low: 0xb82a40,
    meter_mid: 0xf84b58,
    meter_high: 0xffccca,
    muted: 0x84505d,
    led_on: 0xff5a66,
    led_off: 0x160509,
    fader_cap: 0xddb9c0,
    fader_cap_selected: 0xf84b58,
    record: 0xff7a7a,
    lcd_face: 0x1b080d,
    lcd_digit: 0xfbecee,
    pale_field: 0x1b080d,
    pale_field_ink: 0xfbecee,
    white_key: 0xf3dde0,
    black_key: 0x471e29,
    success: 0xf3bcc0,
    aqua: MARROW_ON_DARK,
};

/// Where the hues that are not blood start, in degrees, and how far they go.
pub(super) const FIRST_FOREIGN_HUE: f32 = 20.0;
pub(super) const FOREIGN_HUES: f32 = 320.0;
/// The path those hues take through blood, evenly spaced: hue in degrees, which
/// may pass 360, saturation, and lightness from the darkest clot to the
/// brightest arterial blood of the theme. A search placed the points so that
/// sixteen even hues, and the colors of the demo projects, land as far apart as
/// they can.
pub(super) const AGES: [(f32, f32, f32); 11] = [
    (372.7, 0.88, 1.00),
    (355.4, 0.78, 0.03),
    (372.6, 0.59, 0.88),
    (368.5, 0.70, 0.76),
    (360.9, 0.54, 0.54),
    (345.0, 0.31, 0.51),
    (359.6, 0.88, 0.96),
    (373.5, 0.87, 0.01),
    (365.4, 0.34, 1.00),
    (350.6, 0.75, 0.59),
    (354.0, 0.62, 0.02),
];
/// Colors from this saturation up show at the full strength of their age.
pub(super) const FULL_SATURATION: f32 = 0.4;
/// Least saturation of a color on screen, so a gray leans red.
pub(super) const NEUTRAL_SATURATION: f32 = 0.14;
/// Stored lightness between which most project colors lie, and how much of the
/// range of a theme that span moves a color.
pub(super) const STORED_LIGHTNESS: (f32, f32) = (0.3, 0.7);
pub(super) const LIGHTNESS_SHARE: f32 = 0.55;
/// Blood that leans to blue is venous and never bright: up to the first hue, in
/// degrees, it reaches this share of the range. A light one would be pink. From
/// the second hue on it may be as light as the theme allows.
pub(super) const VENOUS_SHARE: f32 = 0.62;
pub(super) const VENOUS_HUES: (f32, f32) = (350.0, 362.0);
/// The same hues for a color stored as blood, which may be pale serum above
/// them.
pub(super) const SERUM_HUES: (f32, f32) = (360.0, 368.0);

/// Lightness of project colors on dark surfaces.
const BLOOD_ON_DARK: BloodLight = BloodLight {
    clot: 0.23,
    arterial: 0.53,
    serum: 0.80,
    floor: 0.17,
};

pub(crate) mod sizes {
    /// Two 32 px rows, a 10 px gap and 5 px padding above and below.
    pub(crate) const TOOLBAR_HEIGHT: f32 = 84.0;
    pub(crate) const HINT_BAR_HEIGHT: f32 = 24.0;
    pub(crate) const BROWSER_ROW_HEIGHT: f32 = 24.0;
    /// Title bar of a floating panel.
    pub(crate) const PANEL_TITLE_HEIGHT: f32 = 30.0;
    /// Title bar of a view docked in the window, such as the playlist.
    pub(crate) const DOCKED_TITLE_HEIGHT: f32 = 24.0;
    /// Side of a tool in a title bar. It fits the lower, docked bar.
    pub(crate) const TITLE_TOOL: f32 = 20.0;
    pub(crate) const CHANNEL_ROW_HEIGHT: f32 = 31.0;
    pub(crate) const KNOB_SMALL: f32 = 22.0;
    pub(crate) const KNOB_LARGE: f32 = 36.0;
    pub(crate) const FADER_WIDTH: f32 = 24.0;
    pub(crate) const FADER_HEIGHT: f32 = 140.0;
    pub(crate) const METER_WIDTH: f32 = 10.0;
    pub(crate) const STEP_WIDTH: f32 = 14.0;
    pub(crate) const STEP_HEIGHT: f32 = 20.0;
    pub(crate) const PIANO_KEY_WIDTH: f32 = 74.0;
    pub(crate) const RULER_HEIGHT: f32 = 22.0;
    pub(crate) const TRACK_HEADER_WIDTH: f32 = 114.0;
    pub(crate) const TRACK_HEIGHT_SMALL: f32 = 28.0;
    pub(crate) const TRACK_HEIGHT_NORMAL: f32 = 54.0;
    pub(crate) const TRACK_HEIGHT_LARGE: f32 = 108.0;
}

/// Lightness of a hovered and of a pressed state color, as a share of it.
pub(super) const HOVER_LIGHTNESS: f32 = 1.08;
pub(super) const ACTIVE_LIGHTNESS: f32 = 0.92;
/// Opacity of the layer between a dialog and the window.
pub(super) const SHROUD_ALPHA: f32 = 0.55;
/// Opacity of the selection rectangle.
pub(crate) const SELECTION_ALPHA: f32 = 0.3;
/// Opacity of the red time range tint over the ruler and clips.
pub(crate) const TIMELINE_SELECTION_ALPHA: f32 = 0.25;

/// WCAG relative luminance: weights of linear red, green and blue.
pub(super) const LUMINANCE_WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];
/// WCAG contrast adds this to both luminances.
pub(super) const CONTRAST_FLARE: f32 = 0.05;
/// WCAG AA for lines and shapes, which pictures keep against their
/// background.
pub(super) const GRAPHIC_CONTRAST: f32 = 3.0;
/// Lightness step, and most steps, when an ink is darkened or lightened
/// until it reads.
pub(super) const LIGHTNESS_STEP: f32 = 0.02;
pub(super) const LIGHTNESS_STEPS: usize = 50;
/// sRGB decoding: the linear part ends here.
pub(super) const SRGB_LINEAR_MAX: f32 = 0.04045;
/// sRGB decoding: divisor of the linear part.
pub(super) const SRGB_LINEAR_SLOPE: f32 = 12.92;
/// sRGB decoding: offset of the curved part.
pub(super) const SRGB_OFFSET: f32 = 0.055;
/// sRGB decoding: exponent of the curved part.
pub(super) const SRGB_GAMMA: f32 = 2.4;
