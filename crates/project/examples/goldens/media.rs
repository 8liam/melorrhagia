//! What `studio-media` and `studio-library` make of fixed inputs: decoded files, stretched, tuned
//! and edited audio as raw little-endian `f32` (one channel after the other), and everything that is
//! no audio in `results.json`.
//!
//! `write` also leaves a peak file and the library lists in the folders the environment names, for
//! the Blood code to read.

use std::error::Error;
use std::f64::consts::TAU;
use std::fs;
use std::hint::black_box;
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde::Serialize;
use studio_core::{FadeCurve, PitchSettings, PitchSheet, Scale, ScaleKind};
use studio_library::{
    AudioFormat, BrowserLists, EntryId, EntryKind, LibraryConfig, LibraryEntry, LibraryFolder,
    LibraryFolderId, LibraryIndex, ScanBatch, SearchQuery, save_config, save_lists,
};
use studio_media::edit::{
    AudioDoc, EditMemory, EditOp, FrameRange, IsolatePart, NOISE_WINDOW, apply_op, save_wav,
};
use studio_media::pitch::{self, NoteChange};
use studio_media::{
    EncodeFormat, FlacBits, PeakCache, compute_peaks, decode_file, encode_file,
    integrated_loudness_channels, time_stretch,
};

const RATE: u32 = 48_000;
/// The rate the test files claim to have, so decoding at `RATE` converts them.
const FILE_RATE: u32 = 44_100;
const SECONDS: usize = 3;
const RATIOS: [f64; 4] = [0.5, 0.8, 1.25, 2.0];
/// Files in the search index, and how many one folder holds.
const FILES: u32 = 10_000;
const FILES_PER_FOLDER: u32 = 100;
const WORDS: [&str; 10] = [
    "Kick", "Snare", "Deep", "Soft", "Vinyl", "Hat", "Loop", "Bright", "Room", "Clap",
];
const QUERIES: [&str; 6] = [
    "kick",
    "soft kick",
    "kit 42 vinyl",
    "9999",
    "bright room 77",
    "nothing like it",
];
const SEARCH_LIMIT: usize = 200;

/// Each speed measurement runs at least this often and at least this long. The fastest run counts.
const SPEED_RUNS: usize = 5;
const SPEED_RUN_MS: f64 = 300.0;
/// How often the test signal repeats in one.
const SPEED_REPEATS: usize = 10;
const SEARCHES: usize = 20;

#[derive(Serialize)]
struct Results {
    /// Integrated loudness of the signal in LUFS.
    loudness: Option<f32>,
    ratios: Vec<f64>,
    edits: Vec<EditCase>,
    /// Notes as they were found.
    detected: PitchSheet,
    /// The same after the edits the tuned audio has.
    edited: PitchSheet,
    searches: Vec<Search>,
}

#[derive(Serialize)]
struct EditCase {
    name: &'static str,
    ops: Vec<EditOp>,
}

#[derive(Serialize)]
struct Search {
    text: &'static str,
    found: Vec<u32>,
}

/// Writes the golden data into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder.join("decode"))?;
    let source = signal();
    save(&folder.join("source.f32"), &source)?;
    write_files(&folder.join("decode"), &source)?;
    write_decoded(&folder.join("decode"))?;
    write_disk_formats(folder, &source)?;

    let buffer = source.to_buffer();
    for (index, ratio) in RATIOS.iter().enumerate() {
        let stretched = AudioDoc::from_buffer(&time_stretch(&buffer, *ratio));
        save(&folder.join(format!("stretch.{index}.f32")), &stretched)?;
    }
    let edits = edit_cases();
    for case in &edits {
        let mut doc = source.clone();
        let mut memory = EditMemory::default();
        for op in &case.ops {
            apply_op(&mut doc, &mut memory, op)?;
        }
        save(&folder.join(format!("edit.{}.f32", case.name)), &doc)?;
    }

    let voice = voice();
    save(&folder.join("voice.f32"), &voice)?;
    let mut doc = pitch::detect(&voice);
    let track: Vec<f32> = doc.track.pitch.iter().map(|p| p.unwrap_or(-1.0)).collect();
    fs::write(folder.join("track.f32"), bytes_of(&track))?;
    fs::write(folder.join("level.f32"), bytes_of(&doc.track.level))?;
    let detected = doc.sheet();
    tune(&mut doc)?;
    save(&folder.join("tuned.f32"), &pitch::render(&voice, &doc))?;

    let index = index();
    let results = Results {
        loudness: integrated_loudness_channels(&[&source.planes[0], &source.planes[1]], RATE),
        ratios: RATIOS.to_vec(),
        edits,
        detected,
        edited: doc.sheet(),
        searches: QUERIES
            .iter()
            .map(|text| Search {
                text,
                found: search(&index, text),
            })
            .collect(),
    };
    fs::write(
        folder.join("results.json"),
        serde_json::to_vec_pretty(&results)?,
    )?;
    println!("media results in {}", folder.display());
    Ok(())
}

/// The signal in every format there is an encoder for, and what Rust decodes from each file.
fn write_files(folder: &Path, source: &AudioDoc) -> Result<(), Box<dyn Error>> {
    let samples: Vec<f32> = (0..source.frames())
        .flat_map(|frame| [source.planes[0][frame], source.planes[1][frame]])
        .collect();
    let encoded = [
        (
            "16.flac",
            EncodeFormat::Flac {
                bits: FlacBits::Sixteen,
            },
        ),
        ("cbr.mp3", EncodeFormat::Mp3 { kbps: 192 }),
        ("vorbis.ogg", EncodeFormat::Ogg { quality: 6.0 }),
    ];
    for (name, format) in encoded {
        encode_file(&folder.join(name), &samples, 2, FILE_RATE, format)?;
    }
    for (name, bits, sample_format) in [
        ("16.wav", 16, hound::SampleFormat::Int),
        ("24.wav", 24, hound::SampleFormat::Int),
        ("float.wav", 32, hound::SampleFormat::Float),
    ] {
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: FILE_RATE,
            bits_per_sample: bits,
            sample_format,
        };
        let mut writer = hound::WavWriter::create(folder.join(name), spec)?;
        for sample in &samples {
            match sample_format {
                hound::SampleFormat::Float => writer.write_sample(*sample)?,
                hound::SampleFormat::Int => {
                    let full = ((1_i64 << (bits - 1)) - 1) as f32;
                    writer.write_sample((sample * full) as i32)?;
                }
            }
        }
        writer.finalize()?;
    }
    if cfg!(target_os = "macos") {
        for (name, container, codec) in [
            ("be.aiff", "AIFF", "BEI16"),
            ("le.caf", "caff", "LEI16"),
            ("alac.m4a", "m4af", "alac"),
            ("aac.m4a", "m4af", "aac"),
        ] {
            let done = std::process::Command::new("afconvert")
                .args(["-f", container, "-d", codec])
                .arg(folder.join("16.wav"))
                .arg(folder.join(name))
                .status()?;
            if !done.success() {
                return Err(format!("afconvert could not write {name}").into());
            }
        }
    }
    Ok(())
}

/// What the files in `folder` decode to.
fn write_decoded(folder: &Path) -> Result<(), Box<dyn Error>> {
    let files: Vec<PathBuf> = fs::read_dir(folder)?
        .map(|entry| entry.map(|entry| entry.path()))
        .collect::<Result<_, _>>()?;
    for file in files {
        for rate in [FILE_RATE, RATE] {
            let decoded = AudioDoc::from_buffer(&decode_file(&file, rate)?);
            save(
                &PathBuf::from(format!("{}.{rate}.f32", file.display())),
                &decoded,
            )?;
        }
    }
    Ok(())
}

/// A peak file, the folder list and the favorites, in the folders that `MELORRHAGIA_CACHE_DIR`
/// and `MELORRHAGIA_CONFIG_DIR` name.
fn write_disk_formats(folder: &Path, source: &AudioDoc) -> Result<(), Box<dyn Error>> {
    let file = folder.join("peaks.wav");
    save_wav(source, &file)?;
    PeakCache::open()?.get_or_compute(&file, &source.to_buffer())?;
    let folder = |id, path: &str, name: &str| LibraryFolder {
        id: LibraryFolderId(id),
        path: PathBuf::from(path),
        display_name: name.to_owned(),
    };
    save_config(&LibraryConfig {
        folders: vec![
            folder(3, "/samples/Drums", "Drums"),
            folder(7, "/samples/K\u{e4}lte \"1\"", "K\u{e4}lte \"1\""),
        ],
    })?;
    save_lists(&BrowserLists {
        favorites: vec!["/samples/Drums/kick.wav".into()],
        recent: vec!["/samples/b.wav".into(), "/samples/a.wav".into()],
    })?;
    Ok(())
}

/// Tones, noise and hits, different on both sides.
pub fn signal() -> AudioDoc {
    let rate = f64::from(RATE);
    let mut state = 0x2545_f491_u32;
    let mut noise = move || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        f64::from(state) / f64::from(u32::MAX) * 2.0 - 1.0
    };
    let plane = |hz: f64, noise: &mut dyn FnMut() -> f64| {
        (0..RATE as usize * SECONDS)
            .map(|frame| {
                let at = frame as f64 / rate;
                // The first half second holds only noise, for the noise reduction to learn.
                let tones = if at < 0.5 {
                    0.0
                } else {
                    0.25 * (TAU * hz * at).sin() + 0.1 * (TAU * hz * 7.3 * at).sin()
                };
                let since = at % 0.25;
                let hit = if at < 0.5 {
                    0.0
                } else {
                    0.4 * (-since * 90.0).exp() * (TAU * 1_800.0 * since).cos()
                };
                (tones + hit + 0.02 * noise()) as f32
            })
            .collect::<Vec<f32>>()
    };
    AudioDoc {
        sample_rate: RATE,
        planes: vec![plane(220.0, &mut noise), plane(331.0, &mut noise)],
    }
}

/// Two sung notes, a rest, and a third note with vibrato.
pub fn voice() -> AudioDoc {
    let rate = f64::from(RATE);
    let mut phase = 0.0;
    let mut level = 0.0_f64;
    let mut hz = 200.0;
    let plane = (0..RATE as usize * SECONDS)
        .map(|frame| {
            let at = frame as f64 / rate;
            let key = match at {
                ..0.1 => None,
                ..0.8 => Some(57.0),
                ..1.4 => Some(60.2),
                ..1.7 => None,
                ..2.8 => Some(62.0 + 0.6 * (TAU * 5.5 * at).sin()),
                _ => None,
            };
            if let Some(key) = key {
                hz = 440.0 * 2.0_f64.powf((key - 69.0) / 12.0);
            }
            let step = 1.0 / (0.005 * rate);
            level = if key.is_some() {
                (level + step).min(1.0)
            } else {
                (level - step).max(0.0)
            };
            phase = (phase + hz / rate) % 1.0;
            let sum: f64 = (1..24)
                .map(|harmonic| (TAU * phase * f64::from(harmonic)).cos() / f64::from(harmonic))
                .sum();
            (sum * level * 0.2) as f32
        })
        .collect();
    AudioDoc {
        sample_rate: RATE,
        planes: vec![plane],
    }
}

/// One of every kind of edit.
fn tune(doc: &mut pitch::PitchDoc) -> Result<(), pitch::PitchError> {
    doc.set_settings(PitchSettings {
        scale: Scale {
            root: 0,
            kind: ScaleKind::Major,
        },
        correction: 0.8,
        transition_ms: 60.0,
    })?;
    doc.split(0, 19_200)?;
    let change = |shift, formant, gain_db, vibrato| NoteChange {
        shift: Some(shift),
        formant: Some(formant),
        gain_db: Some(gain_db),
        vibrato: Some(vibrato),
        ..Default::default()
    };
    doc.change(1, change(3.0, 0.0, -3.0, 1.0))?;
    doc.change(3, change(-2.0, 2.5, 2.0, 0.2))?;
    let start = doc.notes[3].out_start;
    let end = doc.notes[3].out_end;
    doc.stretch(3, start, end + 9_600)
}

fn edit_cases() -> Vec<EditCase> {
    let part = FrameRange::new(30_001, 110_017);
    let whole = FrameRange::new(0, RATE as usize * SECONDS);
    let hiss = FrameRange::new(0, NOISE_WINDOW * 8);
    let case = |name, ops: &[EditOp]| EditCase {
        name,
        ops: ops.to_vec(),
    };
    vec![
        case(
            "cut-paste",
            &[EditOp::Cut { range: part }, EditOp::Paste { at: 777 }],
        ),
        case(
            "copy-paste",
            &[
                EditOp::Copy {
                    range: FrameRange::new(0, 501),
                },
                EditOp::Paste { at: 64_000 },
                EditOp::Trim { range: part },
            ],
        ),
        case("delete", &[EditOp::Delete { range: part }]),
        case(
            "silence",
            &[
                EditOp::Silence { range: part },
                EditOp::InsertSilence { at: 5, frames: 999 },
            ],
        ),
        case(
            "normalize",
            &[EditOp::Normalize {
                range: part,
                peak_db: Some(-1.0),
            }],
        ),
        case(
            "loudness",
            &[EditOp::NormalizeLoudness {
                range: whole,
                lufs: -14.0,
            }],
        ),
        case("dc", &[EditOp::RemoveDc { range: part }]),
        case(
            "loop",
            &[EditOp::CrossfadeLoop {
                range: part,
                fade: 4_800,
            }],
        ),
        case(
            "noise",
            &[
                EditOp::LearnNoise { range: hiss },
                EditOp::ReduceNoise {
                    range: whole,
                    amount: 0.7,
                },
            ],
        ),
        case("reverse", &[EditOp::Reverse { range: part }]),
        case(
            "fade-in",
            &[EditOp::FadeIn {
                range: part,
                curve: FadeCurve::SCurve,
            }],
        ),
        case(
            "fade-out",
            &[EditOp::FadeOut {
                range: part,
                curve: FadeCurve::EqualPower,
            }],
        ),
        case(
            "gain",
            &[EditOp::Gain {
                range: part,
                db: -7.3,
            }],
        ),
        case(
            "harmonic",
            &[EditOp::Isolate {
                range: whole,
                part: IsolatePart::Harmonic,
            }],
        ),
        case(
            "percussive",
            &[EditOp::Isolate {
                range: part,
                part: IsolatePart::Percussive,
            }],
        ),
        case(
            "mid",
            &[EditOp::Isolate {
                range: part,
                part: IsolatePart::Mid,
            }],
        ),
        case(
            "side",
            &[EditOp::Isolate {
                range: part,
                part: IsolatePart::Side,
            }],
        ),
    ]
}

/// `FILES` files in folders of `FILES_PER_FOLDER`. `daw/parity` builds the same.
fn index() -> LibraryIndex {
    let mut entries = Vec::new();
    for folder in 0..FILES / FILES_PER_FOLDER {
        let parent = EntryId(folder * (FILES_PER_FOLDER + 1));
        let name = format!("Kit {folder}");
        let path = PathBuf::from(format!("/samples/{name}"));
        entries.push(LibraryEntry {
            id: parent,
            parent: None,
            name,
            kind: EntryKind::Folder,
            path: path.clone(),
        });
        for file in 0..FILES_PER_FOLDER {
            let number = folder * FILES_PER_FOLDER + file;
            let word = |step: u32| WORDS[(number / step % 10) as usize];
            let name = format!("{} {} {number}.wav", word(7), word(3));
            entries.push(LibraryEntry {
                id: EntryId(parent.0 + 1 + file),
                parent: Some(parent),
                path: path.join(&name),
                name,
                kind: EntryKind::Audio(AudioFormat::Wav),
            });
        }
    }
    let mut index = LibraryIndex::default();
    index.apply_batch(ScanBatch {
        folder: LibraryFolderId(0),
        entries,
    });
    index
}

fn search(index: &LibraryIndex, text: &str) -> Vec<u32> {
    let query = SearchQuery {
        text: text.to_owned(),
    };
    let found = index.search(&query, SEARCH_LIMIT);
    found.into_iter().map(|id| id.0).collect()
}

fn bytes_of(samples: &[f32]) -> Vec<u8> {
    samples
        .iter()
        .flat_map(|sample| sample.to_le_bytes())
        .collect()
}

fn save(path: &Path, doc: &AudioDoc) -> std::io::Result<()> {
    fs::write(path, bytes_of(&doc.planes.concat()))
}

/// Prints how long each part takes in milliseconds, for `daw/parity` to print next to its own. The
/// files it decodes stay in `folder`.
pub fn print_speed(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let once = signal();
    let long = AudioDoc {
        sample_rate: RATE,
        planes: once
            .planes
            .iter()
            .map(|p| p.repeat(SPEED_REPEATS))
            .collect(),
    };
    save(&folder.join("source.f32"), &once)?;
    let voice = voice();
    save(&folder.join("voice.f32"), &voice)?;
    let voice = AudioDoc {
        sample_rate: RATE,
        planes: vec![voice.planes[0].repeat(SPEED_REPEATS)],
    };
    write_files(folder, &long)?;
    for name in [
        "16.wav",
        "16.flac",
        "cbr.mp3",
        "vorbis.ogg",
        "alac.m4a",
        "aac.m4a",
    ] {
        let file = folder.join(name);
        if file.exists() {
            time(&format!("decode {name}"), || decode_file(&file, FILE_RATE));
        }
    }
    let file = folder.join("16.wav");
    time("decode 16.wav at 48 kHz", || decode_file(&file, RATE));
    let buffer = long.to_buffer();
    time("peaks", || compute_peaks(&buffer));
    time("loudness", || {
        integrated_loudness_channels(&[&long.planes[0], &long.planes[1]], RATE)
    });
    time("stretch by 0.8", || time_stretch(&buffer, 0.8));
    time("stretch by 1.25", || time_stretch(&buffer, 1.25));
    time("pitch detection", || pitch::detect(&voice));
    let mut doc = pitch::detect(&voice);
    for index in 0..doc.notes.len() {
        let change = NoteChange {
            shift: Some(1.3),
            formant: Some(1.0),
            ..Default::default()
        };
        doc.change(index, change)?;
    }
    time("pitch render", || pitch::render(&voice, &doc));
    let edited = |ops: &[EditOp]| {
        let mut doc = long.clone();
        let mut memory = EditMemory::default();
        for op in ops {
            if let Err(error) = apply_op(&mut doc, &mut memory, op) {
                eprintln!("{error}");
            }
        }
        doc
    };
    let range = long.all();
    let hiss = FrameRange::new(0, NOISE_WINDOW * 8);
    let clean = [
        EditOp::LearnNoise { range: hiss },
        EditOp::ReduceNoise { range, amount: 0.7 },
    ];
    time("noise reduction", || edited(&clean));
    let part = IsolatePart::Harmonic;
    time("isolate harmonic", || {
        edited(&[EditOp::Isolate { range, part }])
    });
    time("normalize", || {
        edited(&[EditOp::Normalize {
            range,
            peak_db: None,
        }])
    });
    let index = index();
    time("search 10,000 files", || {
        for _ in 0..SEARCHES {
            for text in QUERIES {
                black_box(search(&index, text));
            }
        }
    });
    Ok(())
}

pub fn time<T>(name: &str, mut work: impl FnMut() -> T) {
    let (mut fastest, mut spent, mut runs) = (f64::INFINITY, 0.0, 0);
    while runs < SPEED_RUNS || spent < SPEED_RUN_MS {
        let start = Instant::now();
        black_box(work());
        let elapsed = start.elapsed().as_secs_f64() * 1e3;
        fastest = fastest.min(elapsed);
        spent += elapsed;
        runs += 1;
    }
    println!("{name}, {fastest:.2} ms");
}
