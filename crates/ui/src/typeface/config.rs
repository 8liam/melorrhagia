//! Names and files of the app's typeface.

/// The interface face: written with a fingertip, in regular, semibold and
/// bold. Every digit has the same width. Reads from 11 px up.
pub const HAND: &str = "Melorrhagia Hand";
/// The display face, with runs and spatter that hang below the line. Use it
/// from 20 px up.
pub const GUSH: &str = "Melorrhagia Gush";

/// Drawn by `scripts/blood/build-fonts.py`.
pub(super) const FILES: [&[u8]; 4] = [
    include_bytes!("../../../../assets/fonts/MelorrhagiaHand-Regular.ttf"),
    include_bytes!("../../../../assets/fonts/MelorrhagiaHand-SemiBold.ttf"),
    include_bytes!("../../../../assets/fonts/MelorrhagiaHand-Bold.ttf"),
    include_bytes!("../../../../assets/fonts/MelorrhagiaGush-Regular.ttf"),
];
