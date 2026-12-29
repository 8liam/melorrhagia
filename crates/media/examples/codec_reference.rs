//! Reference output for the Blood codecs in `daw/`.
//!
//! `make DIR` writes test files with the encoders the app uses. `decode FILE...`
//! decodes each file with symphonia, as `decode_file` does but without the
//! downmix, and writes `FILE.f32`: sample rate and channel count as
//! little-endian `u32`, then interleaved `f32` samples. Both print one line of
//! timings per file. `scripts/codecs/compare.sh` runs them.

use std::error::Error;
use std::f32::consts::TAU;
use std::fs;
use std::path::Path;
use std::time::Instant;

use studio_media::{EncodeFormat, FlacBits, encode_file};
use symphonia::core::codecs::CodecParameters;
use symphonia::core::codecs::audio::AudioDecoderOptions;
use symphonia::core::errors::Error as SymphoniaError;
use symphonia::core::formats::probe::Hint;
use symphonia::core::formats::{FormatOptions, TrackType};
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// Length of the generated music.
const SECONDS: usize = 20;
const RATE: u32 = 44_100;
/// Best of this many runs is reported.
const RUNS: usize = 5;
/// For each 5.1 channel in WAVE order, its place in Vorbis order.
const SURROUND_PLACES: [usize; 6] = [0, 2, 1, 5, 3, 4];
const OGG_QUALITIES: [i8; 12] = [-1, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10];
const WAV_DEPTHS: [u16; 3] = [16, 24, 32];
const OGG_RATES: [u32; 6] = [8_000, 11_025, 16_000, 22_050, 32_000, 96_000];

fn main() -> Outcome<()> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    match arguments.split_first() {
        Some((command, [directory])) if command == "make" => make(Path::new(directory)),
        Some((command, files)) if command == "decode" => {
            for file in files {
                if let Err(error) = reference(Path::new(file)) {
                    println!("refused {file}: {error}");
                }
            }
            Ok(())
        }
        _ => Err("usage: codec_reference make DIR | decode FILE...".into()),
    }
}

/// Chords, a bass, drum hits and noise that swells and stops: tones,
/// transients, wide and narrow stereo, and silence.
fn music(rate: u32, channels: usize, seconds: usize) -> Vec<f32> {
    let mut noise = 0x2545_f491_u32;
    let mut samples = Vec::with_capacity(rate as usize * seconds * channels);
    for frame in 0..rate as usize * seconds {
        let time = frame as f32 / rate as f32;
        let beat = time * 2.0;
        let since_hit = beat.fract() / 2.0;
        noise ^= noise << 13;
        noise ^= noise >> 17;
        noise ^= noise << 5;
        let hiss = noise as f32 / u32::MAX as f32 * 2.0 - 1.0;
        let root = [110.0, 130.81, 98.0, 146.83][(time as usize / 2) % 4];
        let chord: f32 = [1.0, 1.5, 2.0, 2.52, 4.0, 6.0]
            .iter()
            .enumerate()
            .map(|(index, ratio)| (TAU * root * ratio * time).sin() / (index + 2) as f32)
            .sum();
        let kick = (TAU * (50.0 * since_hit + 8.0 * (1.0 - (-since_hit * 30.0).exp()))).sin()
            * (-since_hit * 12.0).exp();
        let snare = if beat as usize % 2 == 1 {
            hiss * (-since_hit * 25.0).exp()
        } else {
            0.0
        };
        let hat = hiss * (-(beat * 4.0).fract() * 12.0).exp() * 0.2;
        let loud = if (time as usize) % 10 == 9 { 0.0 } else { 0.6 };
        for channel in 0..channels {
            let side = channel as f32 - (channels - 1) as f32 / 2.0;
            let wide = (TAU * (root * 3.0 + side) * time).sin() * 0.15 * side;
            let sample = 0.25 * chord + 0.5 * kick + 0.3 * snare + hat * (1.0 + 0.3 * side) + wide;
            samples.push((sample * loud).clamp(-1.0, 1.0));
        }
    }
    samples
}

/// Noise from a fixed seed with loud bursts. The tests of `daw/codec-vorbis`
/// make the same samples and know the checksum of the encoded file.
fn bursts(frames: usize, channels: usize) -> Vec<f32> {
    let mut noise = 0x2545_f491_u32;
    let mut samples = Vec::with_capacity(frames * channels);
    for frame in 0..frames {
        let loud = if frame / 3000 % 3 == 1 {
            0.5
        } else {
            0.007_812_5
        };
        for _ in 0..channels {
            noise ^= noise << 13;
            noise ^= noise >> 17;
            noise ^= noise << 5;
            samples.push(((noise >> 16) as i32 - 32_768) as f32 / 32_768.0 * loud);
        }
    }
    samples
}

/// The app hands its samples to the Ogg encoder as they are, which takes them
/// in Vorbis order. The Blood encoder takes WAVE order.
fn wave_order(samples: &[f32], channels: usize) -> Vec<f32> {
    if channels != SURROUND_PLACES.len() {
        return samples.to_vec();
    }
    let frames = samples.chunks_exact(channels);
    frames
        .flat_map(|frame| SURROUND_PLACES.map(|channel| frame[channel]))
        .collect()
}

fn make(directory: &Path) -> Outcome<()> {
    fs::create_dir_all(directory)?;
    let stereo = music(RATE, 2, SECONDS);
    raw(&directory.join("music.pcm"), &stereo, 2, RATE)?;
    for quality in OGG_QUALITIES {
        let format = EncodeFormat::Ogg {
            quality: f32::from(quality),
        };
        write(
            &directory.join(format!("music-q{quality}.ogg")),
            &stereo,
            2,
            RATE,
            format,
        )?;
    }
    for (name, channels, seconds) in [("mono", 1, 5), ("surround", 6, 5)] {
        let samples = music(RATE, channels, seconds);
        let path = directory.join(format!("{name}-q6.ogg"));
        raw(
            &directory.join(format!("{name}.pcm")),
            &wave_order(&samples, channels),
            channels as u16,
            RATE,
        )?;
        write(
            &path,
            &samples,
            channels as u16,
            RATE,
            EncodeFormat::Ogg { quality: 6.0 },
        )?;
    }
    let samples = bursts(20_000, 2);
    raw(&directory.join("bursts.pcm"), &samples, 2, RATE)?;
    write(
        &directory.join("bursts-q6.ogg"),
        &samples,
        2,
        RATE,
        EncodeFormat::Ogg { quality: 6.0 },
    )?;
    for rate in OGG_RATES {
        let samples = music(rate, 2, 5);
        raw(
            &directory.join(format!("rate{rate}.pcm")),
            &samples,
            2,
            rate,
        )?;
        let path = directory.join(format!("rate{rate}-q6.ogg"));
        write(&path, &samples, 2, rate, EncodeFormat::Ogg { quality: 6.0 })?;
    }
    // One of the 24 bit frames of flacenc takes 470 MB, so one second is enough.
    write(
        &directory.join("music-16.flac"),
        &stereo,
        2,
        RATE,
        EncodeFormat::Flac {
            bits: FlacBits::Sixteen,
        },
    )?;
    let short = &stereo[..RATE as usize * 2];
    raw(&directory.join("short.pcm"), short, 2, RATE)?;
    write(
        &directory.join("short-24.flac"),
        short,
        2,
        RATE,
        EncodeFormat::Flac {
            bits: FlacBits::TwentyFour,
        },
    )?;
    let surround = music(RATE, 6, 1);
    raw(&directory.join("wide.pcm"), &surround, 6, RATE)?;
    for depth in WAV_DEPTHS {
        wav(
            &directory.join(format!("music-{depth}.wav")),
            &stereo,
            2,
            depth,
        )?;
        wav(
            &directory.join(format!("wide-{depth}.wav")),
            &surround,
            6,
            depth,
        )?;
    }
    Ok(())
}

/// Writes a WAV file with hound, scaled as the app's export does it.
fn wav(path: &Path, samples: &[f32], channels: u16, bits: u16) -> Outcome<()> {
    let float = bits == 32;
    let sample_format = if float {
        hound::SampleFormat::Float
    } else {
        hound::SampleFormat::Int
    };
    let spec = hound::WavSpec {
        channels,
        sample_rate: RATE,
        bits_per_sample: bits,
        sample_format,
    };
    let full_scale = ((1_i32 << (bits - 1).min(30)) - 1) as f32;
    let mut best = f64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        let mut writer = hound::WavWriter::create(path, spec)?;
        for &sample in samples {
            if float {
                writer.write_sample(sample)?;
            } else {
                writer.write_sample((sample.clamp(-1.0, 1.0) * full_scale).round() as i32)?;
            }
        }
        writer.finalize()?;
        best = best.min(start.elapsed().as_secs_f64());
    }
    println!("rust-encode {} {:.3} ms", path.display(), best * 1e3);
    Ok(())
}

fn write(
    path: &Path,
    samples: &[f32],
    channels: u16,
    rate: u32,
    format: EncodeFormat,
) -> Outcome<()> {
    let mut best = f64::MAX;
    for _ in 0..RUNS {
        let start = Instant::now();
        encode_file(path, samples, channels, rate, format)?;
        best = best.min(start.elapsed().as_secs_f64());
    }
    println!("rust-encode {} {:.3} ms", path.display(), best * 1e3);
    Ok(())
}

fn raw(path: &Path, samples: &[f32], channels: u16, rate: u32) -> Outcome<()> {
    let mut bytes = Vec::with_capacity(8 + samples.len() * 4);
    bytes.extend_from_slice(&rate.to_le_bytes());
    bytes.extend_from_slice(&u32::from(channels).to_le_bytes());
    bytes.extend(samples.iter().flat_map(|sample| sample.to_le_bytes()));
    Ok(fs::write(path, bytes)?)
}

fn reference(path: &Path) -> Outcome<()> {
    let mut best = f64::MAX;
    let mut result = None;
    for _ in 0..RUNS {
        let start = Instant::now();
        result = Some(decode(path)?);
        best = best.min(start.elapsed().as_secs_f64());
    }
    let (samples, channels, rate) = result.ok_or("no runs")?;
    let mut name = path.as_os_str().to_owned();
    name.push(".f32");
    raw(Path::new(&name), &samples, channels, rate)?;
    println!("rust-decode {} {:.3} ms", path.display(), best * 1e3);
    Ok(())
}

fn decode(path: &Path) -> Outcome<(Vec<f32>, u16, u32)> {
    let stream = MediaSourceStream::new(Box::new(fs::File::open(path)?), Default::default());
    let mut hint = Hint::new();
    if let Some(extension) = path.extension().and_then(|extension| extension.to_str()) {
        hint.with_extension(extension);
    }
    let mut format = symphonia::default::get_probe().probe(
        &hint,
        stream,
        FormatOptions::default(),
        MetadataOptions::default(),
    )?;
    let track = format
        .default_track(TrackType::Audio)
        .ok_or("no audio track")?;
    let track_id = track.id;
    let Some(CodecParameters::Audio(params)) = track.codec_params.clone() else {
        return Err("no audio parameters".into());
    };
    let mut decoder = symphonia::default::get_codecs()
        .make_audio_decoder(&params, &AudioDecoderOptions::default())?;
    let (mut samples, mut scratch) = (Vec::new(), Vec::new());
    let (mut channels, mut rate) = (0, params.sample_rate.unwrap_or(0));
    while let Some(packet) = format.next_packet()? {
        if packet.track_id != track_id {
            continue;
        }
        let decoded = match decoder.decode(&packet) {
            Ok(decoded) => decoded,
            Err(SymphoniaError::DecodeError(_)) => continue,
            Err(error) => return Err(error.into()),
        };
        channels = decoded.spec().channels().count();
        rate = decoded.spec().rate();
        decoded.copy_to_vec_interleaved(&mut scratch);
        samples.extend_from_slice(&scratch);
    }
    Ok((samples, u16::try_from(channels)?, rate))
}
