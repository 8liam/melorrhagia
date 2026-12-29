//! Sounds, loops and songs for the analysis to hear, made from fixed seeds.

use std::f64::consts::TAU;

use super::super::random::Random;

/// One audio file: where it goes, and what is in it.
pub struct Sound {
    pub path: String,
    pub rate: u32,
    /// One or two channels.
    pub channels: Vec<Vec<f32>>,
}

/// Rates of the test files.
const RATES: [u32; 5] = [44_100, 48_000, 22_050, 96_000, 11_025];
/// Folders, some of which name a class.
const FOLDERS: [&str; 8] = [
    "Misc",
    "Kicks",
    "Loops & One Shots/Melodic/Misc",
    "Kit 1/OPEN HATS",
    "808s/dry/long",
    "Perc_Loops",
    "Vocal Chops",
    "z z",
];
/// Names beside the ones that say what is inside.
const NAMES: [&str; 6] = ["untitled", "SN", "Loop", "fx riser", "Track", "A-1"];
const KINDS: usize = 12;
/// Chords as steps above the root: major, minor, seventh chords, suspended and open.
const CHORDS: [&[u8]; 7] = [
    &[0, 4, 7],
    &[0, 3, 7],
    &[0, 4, 7, 11],
    &[0, 3, 7, 10],
    &[0, 5, 7],
    &[0, 7],
    &[0, 3, 6],
];
/// Chord loops as steps above the tonic with an index into `CHORDS`.
const LOOPS: [&[(u8, usize)]; 6] = [
    &[(0, 1), (8, 0), (3, 0), (10, 0)],
    &[(0, 0), (7, 0), (9, 1), (5, 0)],
    &[(0, 3), (5, 3)],
    &[(0, 1), (0, 1), (5, 1), (7, 0)],
    &[(2, 3), (7, 2), (0, 2)],
    &[(0, 4), (10, 0), (5, 5), (0, 1), (3, 0), (7, 6)],
];

fn hz(key: f64) -> f64 {
    440.0 * ((key - 69.0) / 12.0).exp2()
}

fn noise(random: &mut Random) -> f64 {
    f64::from(random.within(-1.0, 1.0))
}

/// Adds `sound` to `target` from `start` seconds on.
fn mix(target: &mut [f32], rate: u32, start: f64, sound: &[f32], gain: f32) {
    let offset = (start * f64::from(rate)).round() as usize;
    for (slot, sample) in target.iter_mut().skip(offset).zip(sound) {
        *slot += sample * gain;
    }
}

/// `secs` of a function of the time in seconds.
fn render(rate: u32, secs: f64, mut wave: impl FnMut(f64) -> f64) -> Vec<f32> {
    (0..(secs * f64::from(rate)) as usize)
        .map(|frame| wave(frame as f64 / f64::from(rate)) as f32)
        .collect()
}

/// A sine that falls from `top` to `low` Hz and dies away.
fn thump(rate: u32, secs: f64, top: f64, low: f64, decay: f64) -> Vec<f32> {
    let mut phase = 0.0;
    render(rate, secs, |t| {
        phase += TAU * (low + (top - low) * (-t / 0.03).exp()) / f64::from(rate);
        0.9 * (-t / decay).exp() * phase.sin()
    })
}

/// Noise that dies away. `bright` from 0 to 1 takes out the low end, `body` adds a tone.
fn burst(
    rate: u32,
    secs: f64,
    decay: f64,
    bright: f64,
    body: f64,
    random: &mut Random,
) -> Vec<f32> {
    let mut last = 0.0;
    render(rate, secs, |t| {
        let now = noise(random);
        let sample = now - bright * last;
        last = now;
        (0.4 * sample + body * (TAU * 190.0 * t).sin()) * (-t / decay).exp()
    })
}

/// A tone with overtones, short fades and `vibrato` in semitones.
fn note(rate: u32, secs: f64, key: f64, overtones: u32, vibrato: f64) -> Vec<f32> {
    let mut phase = 0.0;
    render(rate, secs, |t| {
        phase += TAU * hz(key + vibrato * (TAU * 5.5 * t).sin()) / f64::from(rate);
        let wave: f64 = (1..=overtones)
            .map(|n| (phase * f64::from(n)).sin() / f64::from(n))
            .sum();
        0.5 * wave * (t / 0.01).min(1.0) * ((secs - t) / 0.03).min(1.0)
    })
}

/// A drum loop of whole bars.
fn drum_loop(rate: u32, bpm: f64, bars: usize, swing: f64, random: &mut Random) -> Vec<f32> {
    let step = 60.0 / bpm / 4.0;
    let mut out = vec![0.0; (bars as f64 * 16.0 * step * f64::from(rate)) as usize];
    let kick = thump(rate, 0.3, 150.0, 48.0, 0.09);
    let extra = [random.below(16), random.below(16)];
    for index in 0..bars * 16 {
        let late = if index % 2 == 1 { swing * step } else { 0.0 };
        let at = index as f64 * step + late;
        let inside = index % 16;
        if inside == 0 || inside == 8 || extra.contains(&inside) {
            mix(&mut out, rate, at, &kick, 0.8);
        }
        if inside == 4 || inside == 12 {
            let hit = burst(rate, 0.2, 0.05, 0.3, 0.3, random);
            mix(&mut out, rate, at, &hit, 0.8);
        }
        if index % 2 == 0 || swing > 0.0 {
            let hit = burst(rate, 0.05, 0.012, 1.0, 0.0, random);
            mix(&mut out, rate, at, &hit, 0.4);
        }
    }
    out
}

/// A second channel that differs a little from the first.
fn widened(first: &[f32], random: &mut Random) -> Vec<f32> {
    first
        .iter()
        .map(|sample| 0.8 * sample + 0.02 * random.within(-1.0, 1.0))
        .collect()
}

/// One-shots, loops, phrases and edge cases.
pub fn samples(count: usize) -> Vec<Sound> {
    let mut random = Random::new(0x5eed_0001);
    let mut out = Vec::new();
    for index in 0..count {
        let rate = RATES[[0, 0, 0, 1, 1, 2, 3, 4][random.below(8)]];
        let bpm = f64::from(random.within(70.0, 178.0));
        let key = 36.0 + random.below(48) as f64;
        let (kind, mono) = match index % KINDS {
            0 => (
                "kick",
                thump(
                    rate,
                    f64::from(random.within(0.2, 0.7)),
                    f64::from(random.within(90.0, 300.0)),
                    f64::from(random.within(40.0, 70.0)),
                    f64::from(random.within(0.05, 0.12)),
                ),
            ),
            1 => {
                let decay = f64::from(random.within(0.04, 0.1));
                (
                    "snare",
                    burst(
                        rate,
                        0.4,
                        decay,
                        0.2,
                        f64::from(random.within(0.1, 0.5)),
                        &mut random,
                    ),
                )
            }
            2 => {
                let decay = f64::from(random.within(0.01, 0.4));
                ("hat", burst(rate, 0.6, decay, 1.0, 0.0, &mut random))
            }
            3 => {
                let low = hz(24.0 + random.below(16) as f64);
                (
                    "808",
                    thump(
                        rate,
                        1.6,
                        low * f64::from(random.within(1.0, 3.0)),
                        low,
                        0.6,
                    ),
                )
            }
            4 => {
                let secs = f64::from(random.within(0.4, 2.5));
                (
                    "tone",
                    note(rate, secs, key, 1 + random.below(8) as u32, 0.0),
                )
            }
            5 => {
                let secs = f64::from(random.within(1.0, 3.0));
                let mut mixed = vec![0.0; (secs * f64::from(rate)) as usize];
                for step in random.pick(&CHORDS) {
                    let voice = note(rate, secs, key + f64::from(*step), 4, 0.0);
                    mix(&mut mixed, rate, 0.0, &voice, 0.3);
                }
                ("chord", mixed)
            }
            6 => {
                let secs = f64::from(random.within(1.0, 3.0));
                (
                    "riser",
                    render(rate, secs, |t| {
                        0.8 * noise(&mut random) * (t / secs).powi(2)
                    }),
                )
            }
            7 | 8 => {
                let bars = 1 + random.below(4);
                let swing = if random.flag() { 0.2 } else { 0.0 };
                ("beat", drum_loop(rate, bpm, bars, swing, &mut random))
            }
            9 | 10 => {
                let mut line = Vec::new();
                for _ in 0..3 + random.below(8) {
                    let secs = f64::from(random.within(0.15, 0.7));
                    let step = [0.0, 2.0, 3.0, 5.0, 7.0, 10.0, 12.0][random.below(7)];
                    let vibrato = if random.flag() { 0.3 } else { 0.0 };
                    line.extend(note(rate, secs, key + step, 6, vibrato));
                    if random.below(3) == 0 {
                        line.extend(vec![0.0; (0.12 * f64::from(rate)) as usize]);
                    }
                }
                ("voice", line)
            }
            _ => {
                let mut song = vec![0.0; (60.0 / bpm * 16.0 * f64::from(rate)) as usize];
                let chords = random.pick(&LOOPS);
                for beat in 0..4 {
                    let (step, chord) = chords[beat % chords.len()];
                    for tone in CHORDS[chord] {
                        let secs = 60.0 / bpm * 4.0;
                        let voice = note(rate, secs, key + f64::from(step + tone), 3, 0.0);
                        mix(&mut song, rate, beat as f64 * secs, &voice, 0.25);
                    }
                }
                ("keys", song)
            }
        };
        let folder = random.pick(&FOLDERS);
        let name = if random.below(3) == 0 {
            random.pick(&NAMES)
        } else {
            kind
        };
        let channels = if random.below(4) == 0 {
            let second = widened(&mono, &mut random);
            vec![mono, second]
        } else {
            vec![mono]
        };
        out.push(Sound {
            path: format!("{folder}/{name} {index:03}.wav"),
            rate,
            channels,
        });
    }
    for (name, frames, level) in [
        ("one", 1, 0.5),
        ("two", 2, -0.5),
        ("short", 300, 0.3),
        ("silence", 44_100, 0.0),
        ("offset", 30_000, 0.25),
    ] {
        out.push(Sound {
            path: format!("edge/{name}.wav"),
            rate: 44_100,
            channels: vec![vec![level; frames]],
        });
    }
    out
}

/// Songs of `bars` bars with an intro, drums, bass, chords and a melody that come and go.
pub fn songs(count: usize, bars: usize) -> Vec<Sound> {
    let mut random = Random::new(0x5eed_0002);
    (0..count)
        .map(|index| {
            let bpm = f64::from(random.within(78.0, 172.0)).round();
            let rate = if index % 3 == 2 { 48_000 } else { 44_100 };
            Sound {
                path: format!("songs/song {index}.wav"),
                rate,
                channels: song(rate, bpm, bars, index, &mut random),
            }
        })
        .collect()
}

fn song(rate: u32, bpm: f64, bars: usize, index: usize, random: &mut Random) -> Vec<Vec<f32>> {
    let beat = 60.0 / bpm;
    let tonic = 48.0 + random.below(12) as f64;
    let chords = LOOPS[index % LOOPS.len()];
    let frames = ((bars as f64 * 4.0 + 1.0) * beat * f64::from(rate)) as usize;
    let mut sides = vec![vec![0.0_f32; frames], vec![0.0_f32; frames]];
    let swing = if index % 2 == 1 { 0.18 } else { 0.0 };
    // The third song starts with a pickup of one beat, so its bars do not start at zero.
    let pickup = if index == 2 { beat } else { 0.0 };
    for bar in 0..bars {
        let start = pickup + bar as f64 * 4.0 * beat;
        let part = bar / 8;
        let (step, chord) = chords[bar % chords.len()];
        let drums = part % 4 != 0 || index == 4;
        for (voice, tone) in CHORDS[chord].iter().enumerate() {
            let sound = note(rate, 4.0 * beat, tonic + f64::from(step + tone), 3, 0.0);
            let left = [0.10, 0.14, 0.18, 0.12][voice];
            mix(&mut sides[0], rate, start, &sound, left);
            mix(&mut sides[1], rate, start, &sound, 0.28 - left);
        }
        if part % 4 == 2 {
            for eighth in 0..8 {
                let line = [0.0, 3.0, 7.0, 10.0, 12.0][random.below(5)];
                let sound = note(rate, beat * 0.45, tonic + 24.0 + line, 5, 0.0);
                for side in &mut sides {
                    mix(side, rate, start + eighth as f64 * beat / 2.0, &sound, 0.2);
                }
            }
        }
        if !drums || index == 5 {
            continue;
        }
        let rhythm = drum_loop(rate, bpm, 1, swing, random);
        for side in &mut sides {
            mix(side, rate, start, &rhythm, 0.7);
        }
        for quarter in 0..4 {
            let sound = note(rate, beat * 0.8, tonic - 12.0 + f64::from(step), 2, 0.0);
            for side in &mut sides {
                mix(side, rate, start + f64::from(quarter) * beat, &sound, 0.35);
            }
        }
    }
    sides
}
