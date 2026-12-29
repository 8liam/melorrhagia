//! Renders of the shared building blocks, for the Blood port to reproduce. Only the golden example
//! of `studio-project` builds this. `daw/parity/kit_pieces.blood` holds the same pieces with the
//! same names.

use std::f64::consts::TAU;

use super::dsp::*;
use super::dynamics_kit::*;
use super::instrument::{
    Adsr, Fast, Filter, FilterState, Libm, Maths, Noise, PitchEnv, Voices, hz, oscillator, output,
    ratio,
};
use super::sample_kit::balance;
use crate::{NoteEvent, NoteGlide};

const RATE: f64 = 48_000.0;

/// Two channels of audio.
pub type Audio = [Vec<f32>; 2];

/// A piece makes one render from the shared input.
pub type Piece = fn(&Audio) -> Audio;

/// Every piece with its name.
pub const PIECES: &[(&str, Piece)] = &[
    ("biquads", biquads),
    ("follower", follower),
    ("allpass", allpass),
    ("oversampler", oversampler),
    ("tap-shifter", tap_shifter),
    ("pitch-detector", pitch_detector),
    ("formant", formant),
    ("formant-tilted", formant_tilted),
    ("formant-adaptive", formant_adaptive),
    ("spectrum", spectrum),
    ("band-splitter", band_splitter),
    ("band-engine", band_engine),
    ("band-engine-keyed", band_engine_keyed),
    ("peak-limiter", peak_limiter),
    ("fast-maths", fast_maths),
    ("libm-maths", libm_maths),
    ("oscillators", oscillators),
    ("voices", voices),
];

/// Plays `each` on every stereo frame.
fn frames(input: &Audio, mut each: impl FnMut([f32; 2]) -> [f32; 2]) -> Audio {
    let mut out = [
        Vec::with_capacity(input[0].len()),
        Vec::with_capacity(input[0].len()),
    ];
    for (&left, &right) in input[0].iter().zip(&input[1]) {
        let [a, b] = each([left, right]);
        out[0].push(a);
        out[1].push(b);
    }
    out
}

fn biquads(input: &Audio) -> Audio {
    let filter = |coeffs| {
        let mut filter = Biquad::new();
        filter.set(coeffs);
        filter
    };
    let mut left = [
        filter(Coeffs::peaking(900.0, 1.2, 7.0, RATE)),
        filter(Coeffs::low_shelf(150.0, 0.7, -5.0, RATE)),
        filter(Coeffs::high_shelf(6_000.0, 0.7, 4.0, RATE)),
        filter(Coeffs::notch(2_000.0, 3.0, RATE)),
    ];
    let mut right = [
        filter(Coeffs::low_pass(9_000.0, 0.9, RATE)),
        filter(Coeffs::high_pass(60.0, 0.6, RATE)),
        filter(Coeffs::band_pass(1_500.0, 0.4, RATE)),
        filter(Coeffs::butterworth_low_pass(12_000.0, RATE)),
    ];
    frames(input, |[l, r]| {
        [
            left.iter_mut().fold(l, |x, filter| filter.process(x)),
            right.iter_mut().fold(r, |x, filter| filter.process(x)),
        ]
    })
}

fn follower(input: &Audio) -> Audio {
    let mut follower = Follower::default();
    follower.set(3.0, 120.0, RATE);
    let mut blocker = DcBlocker::new();
    blocker.set_rate(RATE);
    frames(input, |[l, r]| {
        [
            follower.follow(l),
            blocker.process(saturate(r, 4.0, 0.6) + 0.1),
        ]
    })
}

fn allpass(input: &Audio) -> Audio {
    let (mut swept, mut fixed) = (Allpass::default(), Allpass::default());
    swept.allocate(400);
    fixed.allocate(400);
    let mut lfo = Lfo::default();
    let shift = phase_offset(0.3);
    frames(input, |[l, r]| {
        let delay = 200.0 + 100.0 * shift.sine(lfo.sin_cos());
        lfo.advance((0.7 / RATE) as f32);
        [swept.process(l, 0.6, delay), fixed.process_at(r, 0.5, 149)]
    })
}

fn oversampler(input: &Audio) -> Audio {
    let (mut two, mut four) = (Oversampler::new(), Oversampler::new());
    let shape = |x: f32| x / (1.0 + x.abs());
    frames(input, |[l, r]| {
        [
            two.process(Factor::Two, l * 4.0, shape),
            four.process(Factor::Four, r * 4.0, shape),
        ]
    })
}

fn tap_shifter(input: &Audio) -> Audio {
    let mut lines = [DelayLine::default(), DelayLine::default()];
    lines.iter_mut().for_each(|line| line.allocate(4_096));
    let mut shifters = [TapShifter::default(), TapShifter::default()];
    shifters
        .iter_mut()
        .for_each(|shifter| shifter.set_half(960));
    shifters[1].set_period(Some(211.3));
    let ratios = [1.5, 0.8];
    frames(input, |frame| {
        std::array::from_fn(|channel| {
            let (line, shifter) = (&mut lines[channel], &mut shifters[channel]);
            line.push(frame[channel]);
            let sample = shifter.taps().read(line);
            shifter.advance(shifter.speed(ratios[channel]));
            sample
        })
    })
}

/// The pitch of each channel in kilohertz, 0 while there is none.
fn pitch_detector(input: &Audio) -> Audio {
    let mut detectors = [PitchDetector::default(), PitchDetector::default()];
    detectors
        .iter_mut()
        .for_each(|detector| detector.allocate(RATE, 256));
    detectors[1].set_range(90.0, 1_500.0);
    frames(input, |frame| {
        std::array::from_fn(|channel| {
            detectors[channel].push(frame[channel]);
            detectors[channel]
                .latest()
                .map_or(0.0, |pitch| (pitch.frequency / 1_000.0) as f32)
        })
    })
}

fn formant(input: &Audio) -> Audio {
    let mut warp = FormantWarp::default();
    warp.allocate(RATE);
    frames(input, |frame| warp.tick(frame, 1.3))
}

fn formant_tilted(input: &Audio) -> Audio {
    let mut warp = FormantWarp::default();
    warp.allocate_frame(RATE, 0.02);
    frames(input, |frame| warp.tick_tilted(frame, 0.8, 0.5))
}

fn formant_adaptive(input: &Audio) -> Audio {
    let mut warp = FormantWarp::default();
    warp.allocate_adaptive(RATE, 0.04);
    frames(input, |frame| warp.tick_each(frame, [1.2, 0.7]))
}

/// The points of the spectrum display: their places on the left, their levels on the right.
fn spectrum(input: &Audio) -> Audio {
    let tap = SpectrumTap::new();
    tap.set_rate(RATE);
    // Before the silent gap of the input.
    let heard = 12_000;
    tap.push([&input[0][..heard], &input[1][..heard]]);
    let points = tap.spectrum();
    [
        points.iter().map(|[x, _]| *x).collect(),
        points.iter().map(|[_, y]| *y).collect(),
    ]
}

const CROSSOVERS: [f64; MAX_CROSSOVERS] = [120.0, 600.0, 2_500.0, 7_000.0];

fn band_splitter(input: &Audio) -> Audio {
    let mut splitter = BandSplitter::new();
    splitter.configure(5, &CROSSOVERS, RATE);
    let mut bands = [0.0; MAX_BANDS];
    frames(input, |[l, r]| {
        splitter.split(0, l, &mut bands);
        let left = bands[0] - bands[1] + bands[2] - bands[3] + bands[4];
        splitter.split(1, r, &mut bands);
        [left, bands[1] + bands[3]]
    })
}

fn engine() -> BandEngine {
    let mut engine = BandEngine::new();
    engine.allocate(480, RATE);
    engine.configure(4, &CROSSOVERS, RATE);
    let band = |threshold_db, ratio, attack, release| BandSettings {
        threshold_db,
        ratio,
        attack: time_coef(attack, RATE),
        release: time_coef(release, RATE),
        ..BandSettings::NEUTRAL
    };
    engine.set_band(0, band(-30.0, 4.0, 5.0, 80.0));
    engine.set_band(
        1,
        BandSettings {
            limit: true,
            gain: 1.4,
            ..band(-24.0, 1.0, 1.0, 50.0)
        },
    );
    engine.set_band(
        2,
        BandSettings {
            upward: 0.5,
            up_threshold_db: -35.0,
            ..band(-20.0, 3.0, 10.0, 150.0)
        },
    );
    engine.set_band(
        3,
        BandSettings {
            bypass: true,
            ..band(-40.0, 10.0, 1.0, 20.0)
        },
    );
    engine.set_lookahead(96);
    engine
}

fn band_engine(input: &Audio) -> Audio {
    let mut engine = engine();
    frames(input, |frame| engine.process(frame))
}

fn band_engine_keyed(input: &Audio) -> Audio {
    let mut engine = engine();
    frames(input, |[l, r]| {
        let sums = engine.process_keyed([l, r], Some([r, l]), 0.7);
        [sums.wet[0], sums.wet[1] - sums.dry[1]]
    })
}

fn peak_limiter(input: &Audio) -> Audio {
    let mut limiter = PeakLimiter::default();
    limiter.allocate(480);
    limiter.set_ceiling(0.5);
    limiter.set_release(time_coef(80.0, RATE));
    limiter.set_lookahead(96);
    frames(input, |[l, r]| limiter.process([l * 3.0, r * 3.0]))
}

fn maths<M: Maths>(input: &Audio) -> Audio {
    frames(input, |[l, r]| {
        [
            M::sine(f64::from(l) * 3.0) as f32,
            M::tanh(f64::from(r) * 4.0) as f32,
        ]
    })
}

fn fast_maths(input: &Audio) -> Audio {
    maths::<Fast>(input)
}

fn libm_maths(input: &Audio) -> Audio {
    maths::<Libm>(input)
}

/// Sine and triangle on the left, saw, square and noise on the right, all rising.
fn oscillators(input: &Audio) -> Audio {
    let mut noise = Noise::seeded(7);
    let mut phases = [0.0; 5];
    let mut frame = 0.0;
    frames(input, |_| {
        let mut waves = [0.0; 5];
        for (wave, (phase, out)) in phases.iter_mut().zip(&mut waves).enumerate() {
            let step = (60.0 + 0.1 * frame) * (1.0 + wave as f64) / RATE;
            *out = oscillator(wave, *phase, step, &mut noise);
            *phase = (*phase + step).fract();
        }
        frame += 1.0;
        let [sine, triangle, saw, square, noise] = waves;
        [
            output(0.4 * (sine + triangle)),
            output(0.4 * (saw + square) + 0.1 * noise),
        ]
    })
}

/// What the test instrument keeps for a voice.
#[derive(Default)]
struct Voice {
    phase: f64,
    clock: f64,
    filter: FilterState,
}

/// Notes of `voices`: key, first frame and length in frames.
const NOTES: [(u8, usize, usize); 6] = [
    (48, 0, 9_000),
    (55, 0, 15_000),
    (60, 0, 20_000),
    (64, 100, 8_000),
    (72, 10_000, 9_000),
    (40, 12_000, 3_000),
];

/// A small instrument from the kit: a saw with a pitch envelope through a filter that follows the
/// envelope.
fn voices(input: &Audio) -> Audio {
    let mut voices: Voices<Voice> = Voices::default();
    let adsr = Adsr::new([4.0, 180.0, 0.6, 250.0], RATE);
    let sweep = PitchEnv::new([12.0, 60.0, 0.5], RATE);
    let mut noise = Noise::default();
    let [near, far] = balance(0.3);
    let note = |key| NoteEvent {
        key,
        velocity: 0.8,
        channel: 0,
        note_id: None,
        glide: NoteGlide::Off,
        fine_pitch: 0.0,
    };
    let mut frame = 0;
    frames(input, |_| {
        for (key, start, length) in NOTES {
            if frame == start {
                voices.start(note(key), 8);
            }
            if frame == start + length {
                voices.release(Some(note(key)));
            }
        }
        frame += 1;
        let mut sum = 0.0;
        for slot in &mut voices.slots {
            let Some(playing) = slot.note else {
                continue;
            };
            if !slot.amp.active() {
                continue;
            }
            let level = slot.amp.next(adsr);
            let voice = &mut slot.data;
            let step = hz(playing.pitch()) * ratio(sweep.semitones(voice.clock)) / RATE;
            let raw = oscillator(2, voice.phase, step, &mut noise);
            voice.phase = (voice.phase + step).fract();
            voice.clock += 1.0;
            let filter = Filter::new(300.0 + 4_000.0 * level, 0.6, RATE);
            sum += voice.filter.next(raw, filter, 0) * level * f64::from(playing.velocity);
        }
        let hum = 0.01 * (TAU * 50.0 * frame as f64 / RATE).sin();
        [output((sum + hum) * near), output((sum + hum) * far)]
    })
}
