//! Settings that the cases for every processor do not reach.

use studio_plugin::builtin::{PRISM_ID, TIDELINE_ID};

/// A case: its name and the saved parameters.
type Extra = (&'static str, Vec<(u32, f64)>);

/// The extra cases of a processor.
pub fn cases(id: &str) -> Vec<Extra> {
    match id {
        TIDELINE_ID => vec![
            ("busy", every_band_moving(0.0)),
            ("busy-linear", every_band_moving(1.0)),
        ],
        PRISM_ID => vec![
            ("coupled", PRISM_COUPLED.to_vec()),
            ("matrix", PRISM_MATRIX.to_vec()),
            ("rack", PRISM_RACK.to_vec()),
        ],
        _ => Vec::new(),
    }
}

/// Tideline with its dynamics at work in all eight bands, at three shapes, in either phase mode.
fn every_band_moving(phase: f64) -> Vec<(u32, f64)> {
    let mut settings = vec![(1, phase)];
    for band in 0..8_u32 {
        // Gain, Q, dynamics, threshold, ratio, attack, release and range.
        for (param, value) in [
            (3, 3.0),
            (4, 1.5),
            (7, 1.0),
            (8, -45.0),
            (9, 4.0),
            (10, 2.0),
            (11, 60.0),
            (12, -9.0),
        ] {
            settings.push((100 + band * 20 + param, value));
        }
    }
    settings
}

/// Prism with all three oscillators in warps that hear each other, a ladder into a negative comb.
const PRISM_COUPLED: [(u32, f64); 23] = [
    // A: FM, seven voices.
    (3, 5.0),
    (4, 0.4),
    (10, 7.0),
    (11, 0.3),
    // B: AM.
    (16, 1.0),
    (17, 6.0),
    (19, 9.0),
    (20, 0.7),
    (24, 0.4),
    // C: ring modulation, one octave down.
    (143, 1.0),
    (144, 7.0),
    (146, 10.0),
    (147, 0.5),
    (148, -1.0),
    // Filters: types, resonance and drive.
    (40, 11.0),
    (42, 0.5),
    (43, 0.4),
    (45, 1.0),
    (46, 9.0),
    (47, 800.0),
    (48, 0.6),
    // A legato glide.
    (112, 2.0),
    (113, 60.0),
];

/// Prism with LFOs, envelopes and macros on many rows, sources on every route, formants beside a peak.
const PRISM_MATRIX: [(u32, f64); 41] = [
    // Unison on the supersaw curve.
    (10, 5.0),
    (11, 0.4),
    (136, 2.0),
    (32, 1.0),
    (36, 1.0),
    (38, 0.2),
    // Formant and peak in parallel.
    (40, 10.0),
    (42, 0.5),
    (45, 1.0),
    (46, 8.0),
    (51, 1.0),
    // LFO 1 a smooth random one with a rise, LFO 2 a gate.
    (68, 6.0),
    (69, 5.0),
    (190, 200.0),
    (73, 11.0),
    (74, 3.0),
    // Rows: LFO 1 to position, LFO 2 to amp, envelope 2 to cutoff, LFO 1 to detune.
    (88, 4.0),
    (89, 1.0),
    (90, 0.5),
    (91, 5.0),
    (92, 15.0),
    (93, 0.8),
    (94, 1.0),
    (95, 11.0),
    (96, 0.4),
    (97, 4.0),
    (98, 22.0),
    (99, 0.3),
    // Macro 1 to macro 2, macro 2 to pan, bent and bipolar.
    (161, 0.6),
    (100, 19.0),
    (101, 69.0),
    (102, 0.5),
    (103, 20.0),
    (104, 16.0),
    (105, 0.7),
    (269, 0.5),
    (270, 1.0),
    // Routes of the sub and the noise, noise pitch, amp hold.
    (320, 3.0),
    (321, 1.0),
    (323, 0.6),
    (301, 50.0),
];

/// Prism through every effect.
const PRISM_RACK: [(u32, f64); 14] = [
    (116, 1.0),
    (367, 1.0),
    (118, 12.0),
    (120, 1.0),
    (124, 1.0),
    (130, 1.0),
    (336, 1.0),
    (341, 1.0),
    (346, 1.0),
    (351, 1.0),
    (357, 1.0),
    (361, 6.0),
    (362, 1.0),
    (364, 3_000.0),
];
