//! Reference data for the Blood MP3 codec in `daw/codec-mp3`.
//!
//! `make DIR` writes test signals, MP3 files from `rusty_mp3`, damaged and
//! altered copies of them, and what symphonia decodes from each. `score DIR`
//! compares the files the Blood encoder wrote there with those of `rusty_mp3`.
//! `daw/codec-mp3/compare.sh` runs both. `golden DIR` prints the source of
//! `daw/codec-mp3/golden_data.blood` and uses DIR for scratch files.

use std::error::Error;
use std::f64::consts::TAU;
use std::fs;
use std::path::Path;
use std::time::Instant;

use realfft::RealFftPlanner;
use studio_media::{EncodeFormat, decode_file, encode_file};

type Outcome<T> = Result<T, Box<dyn Error>>;

const MUSIC_SECONDS: usize = 30;
const SHORT_SECONDS: usize = 2;
const MAIN_RATE: u32 = 44_100;
const RATES: [u32; 9] = [
    8_000, 11_025, 12_000, 16_000, 22_050, 24_000, 32_000, 44_100, 48_000,
];
const LOW_RATE_KBPS: u32 = 64;
const HIGH_RATE_KBPS: u32 = 128;
const MAIN_KBPS: [u32; 5] = [64, 128, 192, 256, 320];
const SCORED_KBPS: [u32; 3] = [128, 192, 320];
const FFT_SIZE: usize = 2048;
/// Upper edges in Hz of the bands the scores are given in.
const BAND_EDGES: [f64; 9] = [
    200.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 12_000.0, 16_000.0, 20_000.0,
];
/// What `rusty_mp3` puts before the first sample: its own delay, and the 529
/// samples of a decoder, after the silence it decodes from the information frame.
const RUSTY_DELAY: usize = 1152 + 528 + 529;
/// Taken off `global_gain` in mixed blocks, whose altered spectra are loud.
const MIXED_GAIN_CUT: usize = 48;
/// Name, sample rate and bitrate of the files in the package's own tests.
const GOLDEN_FILES: [(&str, u32, u32); 2] = [("MPEG1", 44_100, 96), ("MPEG2", 22_050, 48)];
const GOLDEN_FRAMES: usize = 6000;
const GOLDEN_STRIDE: usize = 11;
const ALTERED_KBPS: u32 = 192;
const TIMING_RUNS: usize = 20;

/// Interleaved stereo or mono audio.
struct Signal {
    name: &'static str,
    channels: u16,
    rate: u32,
    samples: Vec<f32>,
}

/// A small repeatable noise source.
struct Noise(u64);

impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
    }
}

/// Plucked chords, a bass, a hi-hat and a kick, with the parts spread over the
/// two sides.
fn music(rate: u32, channels: u16, seconds: usize) -> Vec<f32> {
    let mut noise = Noise(0x9e37_79b9_7f4a_7c15);
    let step = f64::from(rate) / 4.0;
    let roots = [110.0, 130.81, 98.0, 146.83];
    let ratios = [1.0, 1.25, 1.5, 2.0, 3.0];
    let mut out = Vec::with_capacity(rate as usize * seconds * usize::from(channels));
    let mut high = 0.0;
    for index in 0..rate as usize * seconds {
        let time = index as f64 / f64::from(rate);
        let beat = index as f64 / step;
        let since = beat.fract() / 4.0;
        let root = roots[(beat / 8.0) as usize % roots.len()];
        let (mut left, mut right) = (0.0, 0.0);
        for (part, ratio) in ratios.iter().enumerate() {
            let pan = part as f64 / (ratios.len() - 1) as f64;
            for harmonic in 1..=8 {
                let frequency = root * 2.0 * ratio * f64::from(harmonic);
                if frequency > f64::from(rate) * 0.45 {
                    break;
                }
                let level = 0.05 / f64::from(harmonic) * (-since * 6.0 * f64::from(harmonic)).exp();
                let tone = level * (TAU * frequency * time).sin();
                left += tone * (1.0 - pan);
                right += tone * pan;
            }
        }
        let bass = 0.18 * (TAU * root * 0.5 * time).sin();
        let white = noise.next();
        let hat = (white - high) * 0.12 * (-since * 60.0).exp();
        high = white;
        let kick = if (beat as usize).is_multiple_of(4) {
            0.4 * (TAU * 55.0 * since * (1.0 + (-since * 40.0).exp())).sin() * (-since * 14.0).exp()
        } else {
            0.0
        };
        left += bass + kick + hat * 0.8 + noise.next() * 0.002;
        right += bass + kick + hat * 0.5 + noise.next() * 0.002;
        if channels == 2 {
            out.extend([left as f32, right as f32]);
        } else {
            out.push((0.5 * (left + right)) as f32);
        }
    }
    out
}

/// Sharp clicks with short ringing tails over near silence.
fn clicks(rate: u32, seconds: usize) -> Vec<f32> {
    let mut noise = Noise(42);
    let gap = rate as usize / 5;
    (0..rate as usize * seconds)
        .flat_map(|index| {
            let since = (index % gap) as f64 / f64::from(rate);
            let side = if (index / gap).is_multiple_of(2) {
                0.9
            } else {
                0.3
            };
            let hit = noise.next() * 0.7 * (-since * 250.0).exp();
            [(hit * side) as f32, (hit * (1.2 - side)) as f32]
        })
        .collect()
}

/// White noise, different on each side.
fn noise(rate: u32, seconds: usize) -> Vec<f32> {
    let mut source = Noise(7);
    (0..rate as usize * seconds * 2)
        .map(|_| (source.next() * 0.25) as f32)
        .collect()
}

fn signals() -> Vec<Signal> {
    let stereo = |name, samples| Signal {
        name,
        channels: 2,
        rate: MAIN_RATE,
        samples,
    };
    vec![
        stereo("music", music(MAIN_RATE, 2, MUSIC_SECONDS)),
        stereo("clicks", clicks(MAIN_RATE, MUSIC_SECONDS / 3)),
        stereo("noise", noise(MAIN_RATE, MUSIC_SECONDS / 3)),
    ]
}

/// Raw planar audio: rate, channels and frames as `u32`, then every channel's
/// samples as little-endian `f32`.
fn write_pcm(path: &Path, rate: u32, channels: u16, planar: &[f32]) -> Outcome<()> {
    let frames = u32::try_from(planar.len() / usize::from(channels))?;
    let mut bytes = Vec::with_capacity(12 + planar.len() * 4);
    for word in [rate, u32::from(channels), frames] {
        bytes.extend(word.to_le_bytes());
    }
    for sample in planar {
        bytes.extend(sample.to_le_bytes());
    }
    fs::write(path, bytes)?;
    Ok(())
}

fn planar(samples: &[f32], channels: u16) -> Vec<f32> {
    let count = usize::from(channels);
    (0..count)
        .flat_map(|channel| samples.iter().skip(channel).step_by(count).copied())
        .collect()
}

/// Decodes `NAME.mp3` with symphonia, through the app's own decoder, to
/// `NAME.pcm`. A file symphonia refuses gets no PCM.
fn write_reference(folder: &Path, name: &str) -> Outcome<()> {
    if let Ok(buffer) = decode_file(&folder.join(format!("{name}.mp3")), 0) {
        write_pcm(
            &folder.join(format!("{name}.pcm")),
            buffer.sample_rate,
            buffer.channels,
            &buffer.data,
        )?;
    }
    Ok(())
}

/// The same with the decoder in `rusty_mp3`, for mixed blocks: symphonia 0.6.1
/// leaves lines 30 to 35 of those unscaled.
fn write_second_reference(folder: &Path, name: &str, frames: usize) -> Outcome<()> {
    let mut decoder = rusty_mp3::Mp3Decoder::new();
    decoder.push(&fs::read(folder.join(format!("{name}.mp3")))?);
    decoder.flush();
    let mut samples = Vec::new();
    let mut channels = 0;
    while let Ok(frame) = decoder.next_frame() {
        channels = frame.channels;
        samples.extend(frame.samples);
    }
    let planes = planar(&samples, channels);
    let trimmed: Vec<f32> = planes
        .chunks_exact(planes.len() / usize::from(channels))
        .flat_map(|plane| plane.iter().skip(RUSTY_DELAY).take(frames).copied())
        .collect();
    write_pcm(
        &folder.join(format!("{name}.pcm")),
        MAIN_RATE,
        channels,
        &trimmed,
    )
}

/// Start of every audio frame in a file from `rusty_mp3`, whose frames are
/// `size` bytes, or one more with the padding bit.
fn frames(bytes: &[u8], size: usize) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut at = 0;
    while at + 4 <= bytes.len() {
        starts.push(at);
        at += size + usize::from(bytes[at + 2] >> 1 & 1);
    }
    // The first one is the information frame.
    starts.remove(0);
    starts
}

/// Bytes in a frame of `kbps` at `rate`, without padding.
fn frame_size(rate: u32, kbps: u32) -> usize {
    let samples_per_byte = if rate < 32_000 { 72_000 } else { 144_000 };
    (samples_per_byte * kbps / rate) as usize
}

/// Runs `change` on every audio frame of a copy of `bytes`.
fn edited(bytes: &[u8], size: usize, change: &dyn Fn(&mut [u8], usize)) -> Vec<u8> {
    let mut copy = bytes.to_vec();
    for (index, start) in frames(bytes, size).into_iter().enumerate() {
        if start + 40 <= copy.len() {
            change(&mut copy[start..], index);
        }
    }
    copy
}

/// Writes `value` over `count` bits at bit `at`.
fn set_bits(bytes: &mut [u8], at: usize, count: usize, value: usize) {
    for bit in 0..count {
        let place = at + bit;
        let mask = 0x80 >> (place % 8);
        if value >> (count - 1 - bit) & 1 == 1 {
            bytes[place / 8] |= mask;
        } else {
            bytes[place / 8] &= !mask;
        }
    }
}

/// Copies of an MPEG-1 stereo file with one field changed in every frame. They
/// sound wrong, and reach decoder paths that `rusty_mp3` never writes.
fn altered(bytes: &[u8]) -> Vec<(&'static str, Vec<u8>)> {
    const SIDE_BITS: usize = 32;
    const FIRST_GRANULE: usize = SIDE_BITS + 20;
    const GRANULE_BITS: usize = 59;
    /// Offsets inside one granule's side information.
    const GAIN: usize = 21;
    const SWITCHED: usize = 33;
    const SCALE: usize = 57;
    let size = frame_size(MAIN_RATE, ALTERED_KBPS);
    let edit = |change: &dyn Fn(&mut [u8], usize)| edited(bytes, size, change);
    let granules = |change: &dyn Fn(&mut [u8], usize)| {
        edit(&|frame, _| {
            for granule in 0..4 {
                change(frame, FIRST_GRANULE + granule * GRANULE_BITS);
            }
        })
    };
    let is_short = |frame: &[u8], at: usize| {
        let bit = |place: usize| frame[place / 8] >> (7 - place % 8) & 1 == 1;
        bit(at + SWITCHED) && bit(at + SWITCHED + 1) && !bit(at + SWITCHED + 2)
    };
    vec![
        ("plain_stereo", edit(&|frame, _| set_bits(frame, 24, 4, 0))),
        ("dual", edit(&|frame, _| set_bits(frame, 24, 4, 0b1000))),
        ("mid_side", edit(&|frame, _| set_bits(frame, 24, 4, 0b0110))),
        (
            "intensity",
            edit(&|frame, _| set_bits(frame, 24, 4, 0b0101)),
        ),
        ("both", edit(&|frame, _| set_bits(frame, 24, 4, 0b0111))),
        (
            "alternating",
            edit(&|frame, index| set_bits(frame, 24, 4, 0b0100 | (index % 4))),
        ),
        (
            "coarse_scale",
            granules(&|frame, at| set_bits(frame, at + SCALE, 1, 1)),
        ),
        (
            "preflag",
            granules(&|frame, at| set_bits(frame, at + SCALE - 1, 1, 1)),
        ),
        (
            "quiet",
            granules(&|frame, at| set_bits(frame, at + GAIN, 3, 0b010)),
        ),
        (
            "mixed",
            granules(&|frame, at| {
                if is_short(frame, at) {
                    set_bits(frame, at + SWITCHED + 3, 1, 1);
                    let gain = (0..8).fold(0, |gain, place| {
                        let at = at + GAIN + place;
                        gain << 1 | usize::from(frame[at / 8] >> (7 - at % 8) & 1)
                    });
                    set_bits(frame, at + GAIN, 8, gain.saturating_sub(MIXED_GAIN_CUT));
                }
            }),
        ),
        (
            "window_gain",
            granules(&|frame, at| {
                if is_short(frame, at) {
                    set_bits(frame, at + SWITCHED + 14, 9, 0b001_010_011);
                }
            }),
        ),
    ]
}

fn encode(folder: &Path, name: &str, signal: &Signal, kbps: u32) -> Outcome<f64> {
    let path = folder.join(format!("{name}.mp3"));
    let start = Instant::now();
    encode_file(
        &path,
        &signal.samples,
        signal.channels,
        signal.rate,
        EncodeFormat::Mp3 { kbps },
    )?;
    Ok(start.elapsed().as_secs_f64())
}

fn fastest(mut run: impl FnMut() -> Outcome<f64>) -> Outcome<f64> {
    let mut best = f64::INFINITY;
    for _ in 0..TIMING_RUNS {
        best = best.min(run()?);
    }
    Ok(best)
}

fn make(folder: &Path) -> Outcome<()> {
    fs::create_dir_all(folder)?;
    let signals = signals();
    for signal in &signals {
        let source = planar(&signal.samples, signal.channels);
        let path = folder.join(format!("{}.src", signal.name));
        write_pcm(&path, signal.rate, signal.channels, &source)?;
        for kbps in MAIN_KBPS {
            let name = format!("{}_{kbps}", signal.name);
            encode(folder, &name, signal, kbps)?;
            write_reference(folder, &name)?;
        }
    }
    for rate in RATES {
        for channels in [1, 2] {
            let signal = Signal {
                name: "rate",
                channels,
                rate,
                samples: music(rate, channels, SHORT_SECONDS),
            };
            let kbps = if rate < 32_000 {
                LOW_RATE_KBPS
            } else {
                HIGH_RATE_KBPS
            };
            let name = format!("rate_{rate}_{channels}");
            let source = planar(&signal.samples, channels);
            write_pcm(&folder.join(format!("{name}.src")), rate, channels, &source)?;
            encode(folder, &name, &signal, kbps)?;
            write_reference(folder, &name)?;
        }
    }
    for signal in &signals[..2] {
        let source = signal.name;
        let frames = signal.samples.len() / usize::from(signal.channels);
        let bytes = fs::read(folder.join(format!("{source}_{ALTERED_KBPS}.mp3")))?;
        for (change, copy) in altered(&bytes) {
            let name = format!("{source}_{change}");
            fs::write(folder.join(format!("{name}.mp3")), copy)?;
            if change == "mixed" {
                write_second_reference(folder, &name, frames)?;
            } else {
                write_reference(folder, &name)?;
            }
        }
    }
    for rate in [8_000, 22_050, 24_000] {
        let bytes = fs::read(folder.join(format!("rate_{rate}_2.mp3")))?;
        let size = frame_size(rate, LOW_RATE_KBPS);
        for (change, mode) in [("intensity", 0b0101), ("both", 0b0111)] {
            let copy = edited(&bytes, size, &|frame, _| set_bits(frame, 24, 4, mode));
            let name = format!("rate_{rate}_{change}");
            fs::write(folder.join(format!("{name}.mp3")), copy)?;
            write_reference(folder, &name)?;
        }
    }
    let music = &signals[0];
    let encoded = fastest(|| encode(folder, "timing", music, ALTERED_KBPS))?;
    let decoded = fastest(|| {
        let start = Instant::now();
        decode_file(&folder.join("timing.mp3"), 0)?;
        Ok(start.elapsed().as_secs_f64())
    })?;
    println!("rust music_192 decode {:.2} ms", decoded * 1e3);
    println!("rust music_192 encode {:.2} ms", encoded * 1e3);
    Ok(())
}

/// Reads the audio of a `write_pcm` file, one buffer per channel.
fn read_planes(path: &Path) -> Outcome<Vec<Vec<f32>>> {
    let bytes = fs::read(path)?;
    let words: Vec<[u8; 4]> = bytes.as_chunks::<4>().0.to_vec();
    let [_, _, frames, samples @ ..] = words.as_slice() else {
        return Err("a PCM file is too short".into());
    };
    let frames = u32::from_le_bytes(*frames) as usize;
    Ok(samples
        .chunks_exact(frames.max(1))
        .map(|plane| plane.iter().map(|word| f32::from_le_bytes(*word)).collect())
        .collect())
}

/// Signal and error energy per band.
type Energies = [(f64, f64); BAND_EDGES.len()];

fn band_energies(rate: u32, clean: &[f32], coded: &[f32], total: &mut Energies) -> Outcome<()> {
    let transform = RealFftPlanner::<f64>::new().plan_fft_forward(FFT_SIZE);
    let window = |index: usize| 0.5 - 0.5 * (TAU * index as f64 / FFT_SIZE as f64).cos();
    let length = clean.len().min(coded.len());
    let mut spectra = [transform.make_output_vec(), transform.make_output_vec()];
    for start in (0..length.saturating_sub(FFT_SIZE)).step_by(FFT_SIZE / 2) {
        for (slot, spectrum) in spectra.iter_mut().enumerate() {
            let mut block: Vec<f64> = (0..FFT_SIZE)
                .map(|index| {
                    let clean = f64::from(clean[start + index]);
                    let value = if slot == 0 {
                        clean
                    } else {
                        f64::from(coded[start + index]) - clean
                    };
                    value * window(index)
                })
                .collect();
            transform.process(&mut block, spectrum)?;
        }
        for bin in 1..FFT_SIZE / 2 {
            let hertz = bin as f64 * f64::from(rate) / FFT_SIZE as f64;
            if let Some(band) = BAND_EDGES.iter().position(|edge| hertz < *edge) {
                total[band].0 += spectra[0][bin].norm_sqr();
                total[band].1 += spectra[1][bin].norm_sqr();
            }
        }
    }
    Ok(())
}

/// Signal-to-noise ratio in dB per band, both channels together. symphonia
/// decodes both encoders' files, so each is also checked against a decoder that
/// shares no code with it.
fn score_file(folder: &Path, source: &str, name: &str) -> Outcome<(Vec<f64>, u64)> {
    let path = folder.join(format!("{name}.mp3"));
    let clean = read_planes(&folder.join(format!("{source}.src")))?;
    let decoded = decode_file(&path, 0)?;
    if decoded.frames != clean[0].len() {
        println!(
            "{name}: {} samples decoded, {} in the source",
            decoded.frames,
            clean[0].len()
        );
    }
    let mut total = [(0.0, 0.0); BAND_EDGES.len()];
    for (plane, coded) in clean.iter().zip(decoded.data.chunks_exact(decoded.frames)) {
        band_energies(decoded.sample_rate, plane, coded, &mut total)?;
    }
    let ratios = total
        .iter()
        .map(|(signal, error)| 10.0 * (signal / error.max(f64::MIN_POSITIVE)).log10())
        .collect();
    Ok((ratios, fs::metadata(&path)?.len()))
}

fn score(folder: &Path) -> Outcome<()> {
    let edges: Vec<String> = BAND_EDGES.iter().map(|edge| format!("{edge:>6}")).collect();
    println!(
        "{:<26}{:>9} {}",
        "SNR in dB below Hz",
        "bytes",
        edges.join(" ")
    );
    for source in ["music", "clicks", "noise"] {
        for kbps in SCORED_KBPS {
            for (label, name) in [
                ("rusty", format!("{source}_{kbps}")),
                ("blood", format!("blood_{source}_{kbps}")),
            ] {
                let (ratios, bytes) = score_file(folder, source, &name)?;
                let cells: Vec<String> = ratios.iter().map(|db| format!("{db:>6.1}")).collect();
                println!(
                    "{label} {source:<7}{kbps:<13}{bytes:>9} {}",
                    cells.join(" ")
                );
            }
        }
    }
    Ok(())
}

/// Prints short files and every `GOLDEN_STRIDE`th sample that symphonia decodes
/// from them, as hexadecimal constants.
fn golden(folder: &Path) -> Outcome<()> {
    fs::create_dir_all(folder)?;
    let hex = |bytes: &[u8]| -> String { bytes.iter().map(|byte| format!("{byte:02x}")).collect() };
    println!("/// Files from `rusty_mp3` 1.2.5 and what symphonia 0.6.1 decodes from them, in");
    println!("/// hexadecimal. `mp3_reference golden` prints this file.");
    println!("namespace mp3");
    for (name, rate, kbps) in GOLDEN_FILES {
        let signal = Signal {
            name: "golden",
            channels: 2,
            rate,
            samples: clicks(rate, 1)
                .into_iter()
                .take(GOLDEN_FRAMES * 2)
                .collect(),
        };
        encode(folder, name, &signal, kbps)?;
        let path = folder.join(format!("{name}.mp3"));
        let decoded = decode_file(&path, 0)?;
        let samples: Vec<u8> = decoded
            .data
            .iter()
            .step_by(GOLDEN_STRIDE)
            .flat_map(|sample| sample.to_be_bytes())
            .collect();
        println!(
            "\npriv const {name}_FILE: str = \"{}\"",
            hex(&fs::read(&path)?)
        );
        println!("priv const {name}_SAMPLES: str = \"{}\"", hex(&samples));
    }
    Ok(())
}

fn main() -> Outcome<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.as_slice() {
        [command, folder] if command == "make" => make(Path::new(folder)),
        [command, folder] if command == "score" => score(Path::new(folder)),
        [command, folder] if command == "golden" => golden(Path::new(folder)),
        _ => Err("usage: mp3_reference make|score|golden FOLDER".into()),
    }
}
