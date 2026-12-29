use studio_core::{EngineState, StereoPeak, Tick};

use super::component::vitals;

#[test]
fn the_clock_hears_the_master_and_the_beat() {
    let mut state = EngineState {
        playing: true,
        playhead: Tick(96 * 3 + 48),
        ..EngineState::default()
    };
    state.meters[0] = StereoPeak {
        left: 0.2,
        right: 0.7,
    };
    let vitals = vitals(&state);
    assert!(vitals.playing);
    assert_eq!(vitals.level, 0.7);
    assert_eq!(vitals.beat, 0.5);
}
