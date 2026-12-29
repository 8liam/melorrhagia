//! MIDI files written and read, and the notes of the score log.

use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use serde::Serialize;
use studio_core::{Bpm, Project};
use studio_project::midi::{
    MidiNote, MidiScope, MidiSong, ScoreLog, file_from_song, midi_song, parse_midi, song_from_file,
    write_midi,
};

use super::{Case, DEMOS, Damaged};
use crate::project::digest;
use crate::random::Random;

const MIDI_CASES: usize = 600;
const MIDI_FLIPS: usize = 1500;

#[derive(Serialize)]
pub struct Bytes {
    from: Vec<u8>,
    to: String,
}

#[derive(Serialize)]
pub struct Log {
    /// Millisecond, key, and velocity in thousandths, 0 for a release.
    events: Vec<(u64, u8, u16)>,
    now: u64,
    window: Option<u64>,
    bpm: f64,
    to: String,
}

fn notes_text(notes: &[MidiNote]) -> String {
    let mut text = String::new();
    for note in notes {
        let _ = write!(
            text,
            " {} {} {} {:08x}",
            note.start.0,
            note.length.0,
            note.key,
            note.velocity.to_bits()
        );
    }
    text
}

fn song_text(song: &MidiSong) -> String {
    let mut text = String::new();
    for (at, bpm) in &song.tempos {
        let _ = write!(text, "{} {:016x},", at.0, bpm.0.to_bits());
    }
    if let Some(signature) = song.time_signature {
        let _ = write!(text, " {}/{}", signature.numerator, signature.denominator);
    }
    for part in &song.parts {
        let notes = notes_text(&part.notes);
        let _ = write!(text, "|{:?} {}{notes}", part.name.as_bytes(), part.channel);
    }
    text
}

fn import_text(bytes: &[u8]) -> String {
    match parse_midi(bytes) {
        Ok(file) => {
            let song = song_from_file(&file);
            let again = write_midi(&file_from_song(&song));
            format!("{} {}", song_text(&song), digest(&again))
        }
        Err(error) => error.to_string(),
    }
}

pub type MidiCases = (Vec<Case>, Vec<Bytes>, Vec<Damaged>);

pub fn midi_files(
    folder: &Path,
    demos: &[Project],
    random: &mut Random,
) -> Result<MidiCases, Box<dyn Error>> {
    let mut exports = Vec::new();
    for (name, demo) in DEMOS.iter().zip(demos) {
        let song = midi_song(demo, MidiScope::Song).ok_or("no song")?;
        let bytes = write_midi(&file_from_song(&song));
        fs::write(folder.join(format!("{name}.mid")), &bytes)?;
        exports.push(Case {
            from: format!("{name} song"),
            to: digest(&bytes),
        });
        for pattern in &demo.patterns {
            let song = midi_song(demo, MidiScope::Pattern(pattern.id)).ok_or("no pattern")?;
            exports.push(Case {
                from: format!("{name} {}", pattern.id.0),
                to: digest(&write_midi(&file_from_song(&song))),
            });
        }
    }
    let imports = (0..MIDI_CASES)
        .map(|_| {
            let from = random_midi(random);
            let to = import_text(&from);
            Bytes { from, to }
        })
        .collect();
    let mut damaged = Vec::new();
    for _ in 0..MIDI_FLIPS {
        let name = random.pick(&DEMOS);
        let mut bytes = fs::read(folder.join(format!("{name}.mid")))?;
        // Most of them near the headers, where a change matters most.
        let reach = random.pick(&[64, 400, bytes.len()]);
        let at = random.below(reach);
        bytes[at] = random.pick(&[0, 1, 2, 0x7f, 0x80, 0x90, 0xf0, 0xf7, 0xff]);
        damaged.push(Damaged {
            from: name.to_owned(),
            at,
            with: bytes[at],
            to: digest(import_text(&bytes).as_bytes()),
        });
    }
    Ok((exports, imports, damaged))
}

/// A MIDI file of random events, with running status, unknown chunks and now and then a wrong header.
fn random_midi(random: &mut Random) -> Vec<u8> {
    let tracks = 1 + random.below(3);
    let format = random.pick(&[0, 1, 1, 1, 2]);
    let division: u16 = random.pick(&[96, 480, 960, 1, 0, 0xe728]);
    let mut out = b"MThd\0\0\0\x06".to_vec();
    out.extend([0, format, 0, tracks as u8]);
    out.extend(division.to_be_bytes());
    if random.below(8) == 0 {
        out.extend(b"Junk\0\0\0\x03abc");
    }
    for _ in 0..tracks {
        let track = random_track(random);
        out.extend(b"MTrk");
        out.extend((track.len() as u32).to_be_bytes());
        out.extend(track);
    }
    out
}

fn random_track(random: &mut Random) -> Vec<u8> {
    let mut track = Vec::new();
    let mut running = 0;
    for _ in 0..random.below(60) {
        let delta = random.pick(&[0, 1, 48, 96, 127, 128, 300, 20_000]);
        if delta > 0x3fff {
            track.push(0x80 | (delta >> 14) as u8);
        }
        if delta > 0x7f {
            track.push(0x80 | ((delta >> 7) & 0x7f) as u8);
        }
        track.push((delta & 0x7f) as u8);
        let channel = random.below(3) as u8;
        let key = 60 + random.below(4) as u8;
        let event: Vec<u8> = match random.below(14) {
            0..=5 => vec![0x90 | channel, key, random.pick(&[0, 1, 64, 127])],
            6..=8 => vec![0x80 | channel, key, 64],
            9 => vec![0xb0 | channel, random.pick(&[7, 64, 123]), 100],
            10 => vec![random.pick(&[0xc0, 0xd0, 0xe0]), 5],
            11 => vec![0xff, 0x51, 3, random.below(32) as u8, 0x12, 0x34],
            12 => vec![
                0xff,
                0x58,
                4,
                random.below(9) as u8,
                random.below(9) as u8,
                24,
                8,
            ],
            _ => random
                .pick(&[
                    &b"\xff\x03\x04Lead"[..],
                    &b"\xff\x03\x03\xff\xfeA"[..],
                    &b"\xf0\x02\x01\xf7"[..],
                    &b"\xff\x2f\x00"[..],
                ])
                .to_vec(),
        };
        let status = event[0];
        if status == running && status < 0xf0 && random.flag() {
            track.extend(&event[1..]);
        } else {
            track.extend(&event);
        }
        running = if status < 0xf0 { status } else { 0 };
    }
    if random.below(5) > 0 {
        track.extend(b"\0\xff\x2f\0");
    }
    track
}

pub fn score_log(random: &mut Random) -> Log {
    let mut events = Vec::new();
    let mut at = 0;
    for _ in 0..random.below(80) {
        at += random.pick(&[0, 13, 120, 500, 4_000, 100_000]);
        let velocity = random.pick(&[0, 0, 1, 500, 1_000]);
        events.push((at, 60 + random.below(5) as u8, velocity));
    }
    let now = at + random.pick(&[0, 250]);
    let window = random.pick(&[None, Some(0), Some(5_000), Some(3_600_000)]);
    let bpm = f64::from(random.within(5.0, 1_100.0));
    let start = Instant::now();
    let time = |ms: u64| start + Duration::from_millis(ms);
    let mut log = ScoreLog::default();
    for &(at, key, velocity) in &events {
        if velocity == 0 {
            log.note_off(key, time(at));
        } else {
            log.note_on(key, f32::from(velocity) / 1_000.0, time(at));
        }
    }
    // A window from before `start` would depend on the clock of this computer.
    let window = window.filter(|ms| *ms <= now);
    let notes = log.notes(time(now), window.map(Duration::from_millis), Bpm(bpm));
    Log {
        events,
        now,
        window,
        bpm,
        to: notes_text(&notes),
    }
}
