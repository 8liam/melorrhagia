//! Settings that the cases for every processor do not reach.

use studio_plugin::builtin::TIDELINE_ID;

/// A case: its name and the saved parameters.
type Extra = (&'static str, Vec<(u32, f64)>);

/// The extra cases of a processor.
pub fn cases(id: &str) -> Vec<Extra> {
    match id {
        TIDELINE_ID => vec![
            ("busy", every_band_moving(0.0)),
            ("busy-linear", every_band_moving(1.0)),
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
