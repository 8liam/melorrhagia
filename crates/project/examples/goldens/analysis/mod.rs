//! What `studio-analysis` hears in generated sounds, loops and songs. The audio is in `audio`, one
//! JSON line per result in `cases.jsonl`, pictures as raw RGB. The entries of the analysis cache are
//! left in the folder that `MELORRHAGIA_CACHE_DIR` names, for the Blood code to read.

mod sounds;

use std::error::Error;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;
use studio_analysis::features::{note_name, root_pitch};
use studio_analysis::notes::{
    ChordOptions, DrumOptions, MelodicOptions, chord_notes, drum_hits, melodic_notes,
};
use studio_analysis::picture::{BarGrid, Panel, draw, encode_png};
use studio_analysis::scan::{gain_dips, presence, scan};
use studio_analysis::slices::{
    BeatTempo, OnsetSlicing, SliceMode, SliceSpan, describe_segments, slice_buffer,
};
use studio_analysis::song::{SongAnalysis, analyze_song, analyze_song_samples};
use studio_analysis::{
    AnalysisCache, BatchOutcome, analyze_folder, analyze_samples, class_from_name, class_from_path,
    loop_tempo, mono,
};
use studio_core::SampleBuffer;
use studio_core::edit::HeardNote;
use studio_media::decode_file;

use self::sounds::{Sound, samples, songs};
use super::media::time;
use super::random::Random;

const SAMPLES: usize = 156;
const SONGS: usize = 6;
const SONG_BARS: usize = 36;
/// Names made of words that do and do not say a class.
const PATHS: usize = 4_000;
/// How often a song is heard again to see whether its chord loop is one of several that tie. The
/// Rust code picks any of those, so there is nothing to compare then.
const REPEATS: usize = 6;
const BEATS_PER_BAR: f64 = 4.0;
const SONG_BPM: f32 = 120.0;
/// Bands and moments of the loudness map that are read back.
const SCAN_BANDS: [(f32, f32); 4] = [
    (20.0, 20_000.0),
    (20.0, 120.0),
    (250.0, 2_000.0),
    (6_000.0, 16_000.0),
];
const SCAN_SPANS: [(f64, f64); 3] = [(0.0, 1e6), (0.0, 0.3), (0.5, 1.5)];
const WORDS: [&str; 40] = [
    "kick",
    "Kicks",
    "snare",
    "SNR",
    "clap",
    "cclaps",
    "hat",
    "HiHat",
    "open",
    "closed",
    "ride",
    "crash",
    "rim",
    "shot",
    "perc",
    "bongo",
    "bass",
    "808",
    "808s",
    "synth",
    "pad",
    "piano",
    "vocal",
    "vox",
    "chant",
    "fx",
    "riser",
    "impact",
    "loop",
    "Loops",
    "One",
    "Shots",
    "Drum",
    "120bpm",
    "Am",
    "misc",
    "tom",
    "shaker",
    "kickdrum",
    "\u{e9}t\u{e9}",
];
const JOINTS: [&str; 6] = [" ", "_", "-", "", "/", " 01 "];

#[derive(Serialize)]
struct Case<'a, T: Serialize> {
    part: &'a str,
    /// Audio file under `audio`, or the text that was read.
    of: &'a str,
    result: T,
}

#[derive(Serialize)]
struct Slices {
    starts: Vec<u64>,
    ends: Vec<u64>,
    bpm: Option<f64>,
}

#[derive(Serialize)]
struct Measured {
    start: u64,
    end: u64,
    rms_dbfs: f32,
    peak_dbfs: f32,
    pitch: Option<studio_analysis::RootPitch>,
}

#[derive(Serialize)]
struct Heard {
    start: usize,
    end: usize,
    key: u8,
    velocity: f32,
    bend: Vec<(usize, f32)>,
}

#[derive(Serialize)]
struct Hit {
    start: usize,
    part: String,
    velocity: f32,
}

#[derive(Serialize)]
struct Levels {
    frames: usize,
    level_db: Vec<f32>,
    width_db: Vec<f32>,
    /// Share heard, and level over the rest.
    presence: Option<(f32, f32)>,
    /// Usual gain and deepest dip.
    dips: Option<(f32, f32)>,
}

/// Where the lines go.
type Lines = BufWriter<fs::File>;

fn line<T: Serialize>(out: &mut Lines, part: &str, of: &str, result: T) -> std::io::Result<()> {
    serde_json::to_writer(&mut *out, &Case { part, of, result })?;
    out.write_all(b"\n")
}

/// Writes the golden data into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    let audio = folder.join("audio");
    let (samples, songs) = (samples(SAMPLES), songs(SONGS, SONG_BARS));
    for sound in samples.iter().chain(&songs) {
        write_wav(&audio.join(&sound.path), sound)?;
    }
    let mut out = BufWriter::new(fs::File::create(folder.join("cases.jsonl"))?);
    write_cache(&mut out, &audio)?;
    for sound in &samples {
        let buffer = decode_file(&audio.join(&sound.path), 0)?;
        write_parts(&mut out, &sound.path, &buffer)?;
    }
    let mut unstable = 0;
    for sound in songs.iter().chain(samples.iter().step_by(9)) {
        let analysis = analyze_song(&audio.join(&sound.path))?;
        let stable = has_one_loop(&audio.join(&sound.path), &analysis)?;
        unstable += usize::from(!stable);
        line(&mut out, "song", &sound.path, (stable, analysis))?;
    }
    write_pictures(folder, &samples, &songs)?;
    write_paths(&mut out)?;
    for midi in 0..=127_u8 {
        line(&mut out, "note name", &midi.to_string(), note_name(midi))?;
    }
    out.flush()?;
    println!(
        "{} sounds and {} songs in {}, {unstable} with chord loops that tie",
        samples.len(),
        songs.len(),
        folder.display()
    );
    Ok(())
}

/// Whether the chord loop comes out the same every time.
fn has_one_loop(path: &Path, first: &SongAnalysis) -> Result<bool, Box<dyn Error>> {
    for _ in 0..REPEATS {
        if analyze_song(path)?.progression != first.progression {
            return Ok(false);
        }
    }
    Ok(true)
}

fn write_wav(path: &Path, sound: &Sound) -> Result<(), Box<dyn Error>> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let spec = hound::WavSpec {
        channels: sound.channels.len() as u16,
        sample_rate: sound.rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for frame in 0..sound.channels[0].len() {
        for channel in &sound.channels {
            writer.write_sample((channel[frame].clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16)?;
        }
    }
    writer.finalize()?;
    Ok(())
}

/// Analyzes the whole folder into the cache of the app, in the order the batch reports.
fn write_cache(out: &mut Lines, audio: &Path) -> Result<(), Box<dyn Error>> {
    let cache = AnalysisCache::open()?;
    let mut failed = None;
    analyze_folder(&cache, audio, |progress| {
        let of = progress.path.strip_prefix(audio).unwrap_or(progress.path);
        let made = progress.outcome != BatchOutcome::Failed;
        let written = line(
            out,
            "file",
            &of.to_string_lossy(),
            (made, progress.analysis),
        );
        if let Err(error) = written {
            failed = Some(error);
        }
    })?;
    failed.map_or(Ok(()), |error| Err(error.into()))
}

/// Tempo, slices, notes, pitch and loudness map of one sample.
fn write_parts(out: &mut Lines, of: &str, buffer: &SampleBuffer) -> Result<(), Box<dyn Error>> {
    let (samples, rate) = (mono(buffer), buffer.sample_rate);
    line(
        out,
        "loop tempo",
        of,
        loop_tempo(buffer, BEATS_PER_BAR, SONG_BPM),
    )?;
    line(out, "root pitch", of, root_pitch(&samples, rate))?;
    let sharp = OnsetSlicing {
        sensitivity: 0.9,
        ..OnsetSlicing::default()
    };
    let detect = BeatTempo::Detect {
        song_bpm: f64::from(SONG_BPM),
        beats_per_bar: BEATS_PER_BAR,
    };
    let modes = [
        ("onset slices", SliceMode::Onsets(OnsetSlicing::default())),
        ("fine onset slices", SliceMode::Onsets(sharp)),
        ("syllables", SliceMode::Syllables(OnsetSlicing::default())),
        ("grid slices", SliceMode::Grid { slices: 7 }),
        (
            "beat slices",
            SliceMode::Beats {
                beats: 0.5,
                tempo: detect,
            },
        ),
        (
            "fixed beat slices",
            SliceMode::Beats {
                beats: 1.0,
                tempo: BeatTempo::Fixed(97.3),
            },
        ),
    ];
    for (name, mode) in modes {
        let points = slice_buffer(buffer, mode)?;
        let spans: Vec<SliceSpan> = points.spans();
        let slices = Slices {
            starts: points.starts,
            ends: points.ends,
            bpm: points.bpm,
        };
        line(out, name, of, slices)?;
        if name == "onset slices" {
            let measured: Vec<Measured> = describe_segments(&samples, rate, &spans)
                .into_iter()
                .map(|segment| Measured {
                    start: segment.span.start,
                    end: segment.span.end,
                    rms_dbfs: segment.rms_dbfs,
                    peak_dbfs: segment.peak_dbfs,
                    pitch: segment.pitch,
                })
                .collect();
            line(out, "segments", of, measured)?;
        }
    }
    let bent = MelodicOptions {
        bends: true,
        ..MelodicOptions::default()
    };
    line(
        out,
        "melody",
        of,
        heard(melodic_notes(&samples, rate, MelodicOptions::default())?),
    )?;
    line(
        out,
        "melody with bends",
        of,
        heard(melodic_notes(&samples, rate, bent)?),
    )?;
    line(
        out,
        "chord notes",
        of,
        heard(chord_notes(&samples, rate, ChordOptions::default())?),
    )?;
    let hits: Vec<Hit> = drum_hits(&samples, rate, DrumOptions::default())?
        .into_iter()
        .map(|hit| Hit {
            start: hit.start,
            part: format!("{:?}", hit.part),
            velocity: hit.velocity,
        })
        .collect();
    line(out, "drum hits", of, hits)?;
    line(out, "loudness map", of, levels(buffer)?)?;
    Ok(())
}

fn heard(notes: Vec<HeardNote>) -> Vec<Heard> {
    notes
        .into_iter()
        .map(|note| Heard {
            start: note.start,
            end: note.end,
            key: note.key,
            velocity: note.velocity,
            bend: note
                .bend
                .iter()
                .map(|point| (point.frame, point.semitones))
                .collect(),
        })
        .collect()
}

/// The first channel against the last, and what a gate does to the first.
fn levels(buffer: &SampleBuffer) -> Result<Levels, Box<dyn Error>> {
    let frames = buffer.frames;
    let first = &buffer.data[..frames];
    let last = &buffer.data[buffer.data.len() - frames..];
    let map = scan(first, last, buffer.sample_rate)?;
    let gated: Vec<f32> = first
        .iter()
        .enumerate()
        .map(|(frame, sample)| {
            if frame / 5_000 % 3 == 1 {
                sample * 0.25
            } else {
                sample * 0.9
            }
        })
        .collect();
    let rest = scan(&gated, last, buffer.sample_rate)?;
    let mut levels = Levels {
        frames: map.len(),
        level_db: Vec::new(),
        width_db: Vec::new(),
        presence: presence(&map, &rest, 0..map.len(), 100.0, 6.0)
            .map(|found| (found.heard, found.over_rest_db)),
        dips: gain_dips(first, &gated, buffer.sample_rate)
            .map(|found| (found.usual_db, found.dip_db)),
    };
    for (start, end) in SCAN_SPANS {
        for (low, high) in SCAN_BANDS {
            let span = map.frames(start, end);
            levels.level_db.push(map.level_db(span.clone(), low, high));
            levels.width_db.push(map.width_db(span, low, high));
        }
    }
    Ok(levels)
}

/// Pictures of every eighth sample, and of all songs together with bars and sections.
fn write_pictures(folder: &Path, samples: &[Sound], songs: &[Sound]) -> Result<(), Box<dyn Error>> {
    let pictures = folder.join("pictures");
    fs::create_dir_all(&pictures)?;
    let load = |sound: &Sound| -> Result<(Vec<f32>, u32), Box<dyn Error>> {
        let buffer = decode_file(&folder.join("audio").join(&sound.path), 0)?;
        Ok((mono(&buffer), buffer.sample_rate))
    };
    for (index, sound) in samples.iter().step_by(8).enumerate() {
        let (samples, sample_rate) = load(sound)?;
        let panel = Panel {
            title: sound.path.clone(),
            samples: &samples,
            sample_rate,
            start_secs: 1.5,
            bars: None,
            sections: Vec::new(),
        };
        save_picture(&pictures.join(format!("{index}.rgb")), &[panel])?;
    }
    let loaded = songs.iter().map(load).collect::<Result<Vec<_>, _>>()?;
    let panels: Vec<Panel<'_>> = songs
        .iter()
        .zip(&loaded)
        .map(|(sound, (samples, sample_rate))| Panel {
            title: sound.path.clone(),
            samples,
            sample_rate: *sample_rate,
            start_secs: 0.0,
            bars: Some(BarGrid {
                bar_secs: 2.0,
                first_bar: 1.0,
            }),
            sections: vec![(0.0, "Intro".to_owned()), (16.0, "Drop".to_owned())],
        })
        .collect();
    save_picture(&pictures.join("songs.rgb"), &panels)?;
    let titles: Vec<&str> = samples
        .iter()
        .step_by(8)
        .chain(songs)
        .map(|sound| sound.path.as_str())
        .collect();
    fs::write(pictures.join("titles.json"), serde_json::to_vec(&titles)?)?;
    Ok(())
}

/// Width and height as 32-bit numbers, then the pixels. A PNG of the same goes beside it.
fn save_picture(path: &Path, panels: &[Panel<'_>]) -> Result<(), Box<dyn Error>> {
    let picture = draw(panels)?;
    let mut bytes = Vec::with_capacity(picture.pixels.len() + 8);
    bytes.extend((picture.width as u32).to_le_bytes());
    bytes.extend((picture.height as u32).to_le_bytes());
    bytes.extend(&picture.pixels);
    fs::write(path, bytes)?;
    fs::write(path.with_extension("png"), encode_png(&picture)?)?;
    Ok(())
}

/// The class that random names and paths say.
fn write_paths(out: &mut Lines) -> Result<(), Box<dyn Error>> {
    let mut random = Random::new(0x5eed_0003);
    for _ in 0..PATHS {
        let mut path = String::new();
        for _ in 0..1 + random.below(6) {
            path.push_str(random.pick(&WORDS));
            path.push_str(random.pick(&JOINTS));
        }
        path.push_str(".wav");
        line(
            out,
            "class of a path",
            &path,
            class_from_path(Path::new(&path)),
        )?;
        line(out, "class of a name", &path, class_from_name(&path))?;
    }
    Ok(())
}

/// Bars of the song that the speed is measured with, about four minutes.
const SPEED_BARS: usize = 116;
const SPEED_FILES: usize = 156;

/// Prints milliseconds for `daw/parity.sh analysis-speed`. The audio stays in `folder` for the Blood
/// measurement.
pub fn print_speed(folder: &Path) -> Result<(), Box<dyn Error>> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    let library = folder.join("library");
    for sound in samples(SPEED_FILES) {
        write_wav(&library.join(&sound.path), &sound)?;
    }
    let song = folder.join("song.wav");
    write_wav(&song, &songs(1, SPEED_BARS)[0])?;
    let buffer = decode_file(&song, 0)?;
    let (left, right) = buffer.data.split_at(buffer.frames);
    time("decode song", || decode_file(&song, 0));
    time("analyze song", || {
        analyze_song_samples(left, right, buffer.sample_rate)
    });
    time("analyze song file", || analyze_song(&song));
    let samples = mono(&buffer);
    time("analyze song as a sample", || {
        analyze_samples(&samples, buffer.sample_rate)
    });
    let half = &samples[..samples.len() / 8];
    time("find notes", || {
        melodic_notes(half, buffer.sample_rate, MelodicOptions::default())
    });
    time("find chords", || {
        chord_notes(half, buffer.sample_rate, ChordOptions::default())
    });
    time("find drum hits", || {
        drum_hits(half, buffer.sample_rate, DrumOptions::default())
    });
    time("loudness map", || scan(left, right, buffer.sample_rate));
    let panel = Panel {
        title: "song".to_owned(),
        samples: &samples,
        sample_rate: buffer.sample_rate,
        start_secs: 0.0,
        bars: None,
        sections: Vec::new(),
    };
    let picture = draw(std::slice::from_ref(&panel))?;
    time("draw picture", || draw(std::slice::from_ref(&panel)));
    time("encode PNG", || encode_png(&picture));
    let store = folder.join("store");
    time("scan folder", || {
        if store.exists() {
            fs::remove_dir_all(&store)?;
        }
        let cache = AnalysisCache::in_dir(&store).map_err(std::io::Error::other)?;
        analyze_folder(&cache, &library, |_| {}).map_err(std::io::Error::other)
    });
    let cache = AnalysisCache::in_dir(&store)?;
    time("scan folder again", || {
        analyze_folder(&cache, &library, |_| {})
    });
    Ok(())
}
