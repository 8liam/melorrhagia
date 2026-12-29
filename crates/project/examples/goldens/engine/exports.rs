//! Two songs exported in every format and with every setting. `daw/parity/export_case.blood` lists
//! the same exports by name.

use std::error::Error;
use std::fs;
use std::ops::ControlFlow;
use std::path::Path;

use studio_core::{PPQ, Tick};
use studio_engine::{
    BitDepth, ExportOptions, ExportReport, LevelMode, RenderRange, TailMode, apply_dither,
    export_wav, render_offline, write_wav,
};
use studio_media::{EncodeFormat, FlacBits, encode_file};

use super::{Case, SAMPLE_RATE, processors, songs, write_song};

/// One song whose tempo moves, and one with processors that delay.
const SONGS: [&str; 2] = ["tempo", "latency"];

/// What a file is made with.
enum Kind {
    /// By the engine, with or without dither.
    Wav(BitDepth, bool),
    /// By the encoder, dithered at the bits it keeps.
    Encoded(EncodeFormat),
    /// The samples of a 24-bit FLAC file in a WAV file: the FLAC encoder makes single frames of
    /// hundreds of megabytes at 24 bits.
    Flac24,
}

fn exports() -> Vec<(&'static str, Kind, ExportOptions)> {
    use BitDepth::{Float32, Sixteen, TwentyFour};
    let plain = ExportOptions::default();
    let cut = ExportOptions {
        tail: TailMode::Cut,
        ..plain.clone()
    };
    let bar = u64::from(PPQ) * 4;
    let range = Some(RenderRange {
        start: Tick(bar / 2),
        end: Tick(bar * 2),
    });
    let flac = EncodeFormat::Flac {
        bits: FlacBits::Sixteen,
    };
    let level = |level| ExportOptions {
        level,
        ..cut.clone()
    };
    vec![
        ("float.wav", Kind::Wav(Float32, true), plain.clone()),
        ("24.wav", Kind::Wav(TwentyFour, true), plain.clone()),
        ("16.wav", Kind::Wav(Sixteen, true), plain.clone()),
        ("16-plain.wav", Kind::Wav(Sixteen, false), cut.clone()),
        (
            "wrap.wav",
            Kind::Wav(Float32, false),
            ExportOptions {
                tail: TailMode::Wrap,
                ..plain.clone()
            },
        ),
        (
            "range.wav",
            Kind::Wav(Float32, false),
            ExportOptions {
                range,
                ..cut.clone()
            },
        ),
        (
            "normalized.wav",
            Kind::Wav(Float32, false),
            level(LevelMode::Normalize { ceiling_db: -1.0 }),
        ),
        (
            "loudness.wav",
            Kind::Wav(TwentyFour, true),
            level(LevelMode::Loudness {
                lufs: -16.0,
                true_peak_db: -1.0,
            }),
        ),
        ("16.flac", Kind::Encoded(flac), cut.clone()),
        ("24.flac", Kind::Flac24, cut.clone()),
        (
            "320.mp3",
            Kind::Encoded(EncodeFormat::Mp3 { kbps: 320 }),
            cut.clone(),
        ),
        (
            "6.ogg",
            Kind::Encoded(EncodeFormat::Ogg { quality: 6.0 }),
            cut.clone(),
        ),
    ]
}

/// Writes the songs, each export of them and what its report says: frames, peak, loudness, true peak
/// and gain as `f64`, with not a number where there is none.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    for case in songs::all() {
        if !SONGS.contains(&case.name.as_str()) {
            continue;
        }
        write_song(folder, &case)?;
        for (name, kind, options) in exports() {
            let path = folder.join(format!("{}-{name}", case.name));
            let report = export(&case, &kind, options, &path)?;
            let loudness = report.loudness;
            let values = [
                report.frames as f64,
                f64::from(report.peak),
                loudness.integrated_lufs.map_or(f64::NAN, f64::from),
                loudness.true_peak_dbtp.map_or(f64::NAN, f64::from),
                f64::from(report.gain_db),
            ];
            let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
            fs::write(folder.join(format!("{}-{name}.report", case.name)), bytes)?;
        }
    }
    println!("exports in {}", folder.display());
    Ok(())
}

fn export(
    case: &Case,
    kind: &Kind,
    mut options: ExportOptions,
    path: &Path,
) -> Result<ExportReport, Box<dyn Error>> {
    let setup = processors(case)?;
    if let Kind::Wav(depth, dither) = kind {
        options.bit_depth = *depth;
        options.dither = *dither;
        return Ok(export_wav(&case.song, setup, SAMPLE_RATE, &options, path)?);
    }
    let go = |_| ControlFlow::Continue(());
    let audio = render_offline(&case.song, setup, SAMPLE_RATE, &options, go)?;
    let mut audio = audio.ok_or("the render stopped")?;
    let report = ExportReport::from(&audio);
    match kind {
        Kind::Wav(..) => {}
        Kind::Flac24 => write_wav(&audio, BitDepth::TwentyFour, true, path)?,
        Kind::Encoded(format) => {
            if matches!(format, EncodeFormat::Flac { .. }) {
                apply_dither(&mut audio.samples, BitDepth::Sixteen);
            }
            encode_file(
                path,
                &audio.samples,
                audio.channels,
                audio.sample_rate,
                *format,
            )?;
        }
    }
    Ok(report)
}
