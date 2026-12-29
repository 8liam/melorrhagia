//! What `studio-compose` makes of random requests, one JSON line per call: the call, its input and a
//! digest of the result, or the message when it is refused.

use std::error::Error;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;
use studio_compose::{
    ApproachStyle, ArpMode, ArpRequest, BassRequest, BassRhythm, Chord, ChordExtension,
    ChordPartRequest, ChordQuality, ChordRhythm, ComposeError, ComposedNote, DrumLane, Genre,
    GridLane, GrooveRequest, Humanize, Key, Lane, LaneRole, Meter, MotifRequest, PitchClass,
    ScaleKind, Voicing, VoicingStyle, arpeggiate, bassline, build_groove, chord_part, clashes,
    contour, extend_chord, genre_profile, groove_notes, guess_key, motif, note_name, overlaps,
    parse_note, parse_progression, progressions_by_vibe, quantize_notes, rhythm, song_plan,
    transpose_notes, voice_chord,
};
use studio_core::time::TimeSignature;

use super::project::digest;
use super::random::Random;

/// Seeds every generator runs with for every genre and for none.
const SEEDS: u64 = 60;
/// Longest pattern, in steps, that a random request asks for.
const STEPS: [u32; 9] = [1, 7, 12, 16, 32, 48, 64, 128, 256];
const CHORD_STEPS: [u32; 7] = [3, 8, 12, 16, 24, 32, 64];
const ROLES: [LaneRole; 4] = [
    LaneRole::Melodic,
    LaneRole::Bass,
    LaneRole::Drum,
    LaneRole::Effect,
];
const NUMERALS: [&str; 24] = [
    "i", "II", "iii", "IV7", "v7", "VImaj7", "vii°", "viio7", "viiø7", "bII", "#iv", "bVII9",
    "imaj7", "Isus2", "vsus", "V+", "Iaug", "iidim7", "bbVII", "iv9", "Imaj9", "Ii", "viii",
    "Vfoo",
];
const NOTES: [&str; 20] = [
    "C4",
    "c#3",
    "Bb3",
    "B#3",
    "Cb4",
    "F##5",
    "Gbb2",
    "C-1",
    "G9",
    "G#9",
    "A-2",
    "H3",
    "C",
    "",
    "4",
    "C999999999",
    "C1x",
    "Cx1",
    "é4",
    "E+3",
];
const RHYTHMS: [BassRhythm; 9] = [
    BassRhythm::Sustain,
    BassRhythm::Eighths,
    BassRhythm::Offbeat,
    BassRhythm::Octaves,
    BassRhythm::Syncopated,
    BassRhythm::Sub808,
    BassRhythm::Glide808,
    BassRhythm::Rolling,
    BassRhythm::Stabs,
];
const APPROACHES: [ApproachStyle; 4] = [
    ApproachStyle::None,
    ApproachStyle::Chromatic,
    ApproachStyle::Fifth,
    ApproachStyle::Octave,
];
const CHORD_RHYTHMS: [ChordRhythm; 4] = [
    ChordRhythm::Sustained,
    ChordRhythm::Stabs,
    ChordRhythm::Pumps,
    ChordRhythm::Broken,
];
const EXTENSIONS: [ChordExtension; 3] = [
    ChordExtension::None,
    ChordExtension::Sevenths,
    ChordExtension::Ninths,
];
const ARP_MODES: [ArpMode; 4] = [ArpMode::Up, ArpMode::Down, ArpMode::UpDown, ArpMode::Random];
const LANES: [DrumLane; 7] = [
    DrumLane::Kick,
    DrumLane::Snare,
    DrumLane::Clap,
    DrumLane::ClosedHat,
    DrumLane::OpenHat,
    DrumLane::Perc,
    DrumLane::Crash,
];

#[derive(Serialize)]
struct Case<'a> {
    call: &'a str,
    /// The input as JSON.
    input: String,
    result: String,
}

struct Cases(BufWriter<fs::File>);

impl Cases {
    fn add<T: Serialize>(
        &mut self,
        call: &str,
        input: &impl Serialize,
        result: Result<T, ComposeError>,
    ) -> Result<(), Box<dyn Error>> {
        let case = Case {
            call,
            input: serde_json::to_string(input)?,
            result: match result {
                Ok(made) => digest(&serde_json::to_vec(&made)?),
                Err(error) => error.to_string(),
            },
        };
        serde_json::to_writer(&mut self.0, &case)?;
        Ok(self.0.write_all(b"\n")?)
    }
}

/// Writes the golden data into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let file = fs::File::create(folder.join("cases.jsonl"))?;
    let mut cases = Cases(BufWriter::new(file));
    let mut random = Random::new(0xC0_4905E);
    write_tables(&mut cases, &mut random)?;
    let genres = Genre::ALL.into_iter().map(Some).chain([None]);
    for genre in genres {
        for seed in 0..SEEDS {
            write_generators(&mut cases, &mut random, genre, seed)?;
        }
    }
    Ok(cases.0.flush()?)
}

fn write_tables(cases: &mut Cases, random: &mut Random) -> Result<(), Box<dyn Error>> {
    for genre in Genre::ALL {
        cases.add("profile", &genre, Ok(genre_profile(genre)))?;
        for (numerator, denominator) in [(4, 4), (3, 4), (6, 8), (7, 8), (5, 4), (0, 0)] {
            let signature = TimeSignature {
                numerator,
                denominator,
            };
            cases.add("plan", &(genre, signature), Ok(song_plan(genre, signature)))?;
        }
        for entry in genre_profile(genre).progressions {
            for vibe in entry.vibes {
                let vibe = format!(" {} ", vibe.to_uppercase());
                cases.add("vibe", &vibe, Ok(progressions_by_vibe(&vibe)))?;
            }
        }
    }
    for key in 0..=127 {
        cases.add("name", &key, Ok(note_name(key)))?;
    }
    for text in NOTES {
        cases.add("note", &text, parse_note(text))?;
    }
    for scale in ScaleKind::ALL {
        for root in 0..12 {
            let key = Key::new(PitchClass::new(root), scale);
            for numeral in NUMERALS {
                cases.add(
                    "progression",
                    &(numeral, key),
                    parse_progression(numeral, key),
                )?;
            }
            for _ in 0..4 {
                let text =
                    [", ", "-", "|", "\u{2003}"].map(|by| random.pick(&NUMERALS).to_owned() + by);
                let text = text.concat();
                cases.add("progression", &(&text, key), parse_progression(&text, key))?;
            }
        }
    }
    for root in 0..12 {
        for quality in ChordQuality::ALL {
            let chord = Chord::new(PitchClass::new(root), quality);
            for _ in 0..12 {
                let voicing = voicing(random);
                cases.add("voicing", &(chord, voicing), voice_chord(chord, voicing))?;
                let input = (chord, (key(random), random.pick(&EXTENSIONS)));
                cases.add(
                    "extend",
                    &input,
                    Ok(extend_chord(chord, input.1.0, input.1.1)),
                )?;
            }
        }
    }
    Ok(())
}

fn key(random: &mut Random) -> Key {
    Key::new(
        PitchClass::new(random.below(12) as u8),
        random.pick(&ScaleKind::ALL),
    )
}

/// `make` two times out of three.
fn maybe<T>(random: &mut Random, make: impl FnOnce(&mut Random) -> T) -> Option<T> {
    (random.below(3) > 0).then(|| make(random))
}

/// A key range, which is at times too narrow or upside down.
fn range(random: &mut Random, low: usize) -> (u8, u8) {
    let from = low + random.below(24);
    let to = if random.below(12) == 0 {
        random.below(130)
    } else {
        from + 12 + random.below(30)
    };
    (from as u8, to as u8)
}

fn voicing(random: &mut Random) -> Voicing {
    let (low, high) = range(random, 36);
    Voicing {
        style: random.pick(&[VoicingStyle::Close, VoicingStyle::Spread]),
        inversion: random.below(7) as u8,
        low,
        high,
    }
}

fn chords(random: &mut Random) -> Vec<Chord> {
    let count = random.below(40) % 9;
    (0..count)
        .map(|_| {
            let root = PitchClass::new(random.below(12) as u8);
            Chord::new(root, random.pick(&ChordQuality::ALL))
        })
        .collect()
}

fn humanize(random: &mut Random) -> Humanize {
    Humanize {
        seed: random.step(),
        timing_ticks: random.below(30) as u32,
        velocity: random.within(0.0, 1.2),
    }
}

fn grid(random: &mut Random) -> Vec<GridLane> {
    let count = random.below(3);
    (0..count)
        .map(|_| {
            let length = random.pick(&[16, 16, 16, 8, 5, 32, 64, 65, 0]);
            let steps = (0..length).map(|_| {
                let chance = random.within(0.0, 1.0);
                random.pick(&[0.0, 0.0, 1.0, chance])
            });
            let steps = steps.collect();
            GridLane {
                lane: random.pick(&LANES),
                steps,
            }
        })
        .collect()
}

fn write_generators(
    cases: &mut Cases,
    random: &mut Random,
    genre: Option<Genre>,
    seed: u64,
) -> Result<(), Box<dyn Error>> {
    let mut lanes: Vec<(LaneRole, Vec<ComposedNote>)> = Vec::new();
    if let Some(genre) = genre {
        let request = GrooveRequest {
            seed,
            ..GrooveRequest::new(genre, 128)
        };
        write_groove(cases, &request)?;
        let request = GrooveRequest {
            genre,
            steps: random.pick(&STEPS),
            seed: random.step(),
            variant: maybe(random, |r| r.below(5) as u32),
            fills: maybe(random, Random::flag),
            crash: random.flag(),
            swing: maybe(random, |r| r.within(0.0, 1.02)),
            grid: grid(random),
        };
        write_groove(cases, &request)?;
    }

    let request = ChordPartRequest {
        chords: chords(random),
        key: maybe(random, key),
        genre,
        steps_per_chord: random.pick(&CHORD_STEPS),
        voicing: maybe(random, voicing),
        voice_leading: maybe(random, Random::flag),
        rhythm: maybe(random, |r| r.pick(&CHORD_RHYTHMS)),
        extension: maybe(random, |r| r.pick(&EXTENSIONS)),
        velocity: maybe(random, |r| r.within(0.0, 1.0)),
        seed,
        humanize: maybe(random, humanize),
    };
    let part = chord_part(&request);
    if let Ok(part) = &part {
        lanes.push((LaneRole::Melodic, part.notes.clone()));
    }
    cases.add("chords", &request, part)?;

    let (low, high) = range(random, 48);
    let request = ArpRequest {
        chords: chords(random),
        mode: random.pick(&ARP_MODES),
        steps_per_chord: random.pick(&CHORD_STEPS),
        rate_steps: random.below(9) as u32,
        low,
        high,
        velocity: random.within(0.0, 1.0),
        seed,
        genre,
        humanize: maybe(random, humanize),
    };
    let made = arpeggiate(&request);
    keep(&mut lanes, random, &made);
    cases.add("arp", &request, made)?;

    let request = BassRequest {
        chords: chords(random),
        rhythm: maybe(random, |r| r.pick(&RHYTHMS)),
        steps_per_chord: random.pick(&CHORD_STEPS),
        low: random.below(110) as u8,
        velocity: random.within(0.0, 1.0),
        genre,
        kick: (random.below(4) == 0).then(|| {
            (0..random.below(33))
                .map(|_| random.within(0.0, 1.0))
                .collect()
        }),
        beats: (random.below(5) == 0).then(|| {
            (0..random.below(9))
                .map(|_| maybe(random, |r| r.below(30) as i8 - 12))
                .collect()
        }),
        busyness: maybe(random, |r| r.within(0.0, 1.02)),
        approach: maybe(random, |r| r.pick(&APPROACHES)),
        seed,
        humanize: maybe(random, humanize),
    };
    let made = bassline(&request);
    keep(&mut lanes, random, &made);
    cases.add("bass", &request, made)?;

    for _ in 0..2 {
        let (low, high) = range(random, 55);
        let request = MotifRequest {
            key: key(random),
            seed,
            steps: random.pick(&STEPS),
            low,
            high,
            velocity: random.within(0.0, 1.0),
            chords: maybe(random, chords),
            steps_per_chord: random.below(40) as u32,
            genre,
            humanize: maybe(random, humanize),
        };
        let made = motif(&request);
        keep(&mut lanes, random, &made);
        cases.add("motif", &request, made)?;
    }
    write_critique(cases, random, &lanes)
}

fn keep(
    lanes: &mut Vec<(LaneRole, Vec<ComposedNote>)>,
    random: &mut Random,
    made: &Result<Vec<ComposedNote>, ComposeError>,
) {
    if let Ok(notes) = made {
        lanes.push((random.pick(&ROLES), notes.clone()));
    }
}

fn write_groove(cases: &mut Cases, request: &GrooveRequest) -> Result<(), Box<dyn Error>> {
    let made = build_groove(request);
    if let Ok(groove) = &made {
        cases.add(
            "groove-notes",
            request,
            Ok(groove_notes(groove, None, request.seed)),
        )?;
    }
    cases.add("groove", request, made)
}

fn write_critique(
    cases: &mut Cases,
    random: &mut Random,
    written: &[(LaneRole, Vec<ComposedNote>)],
) -> Result<(), Box<dyn Error>> {
    let beat = random.pick(&[96, 48, 100]);
    let bar = beat * random.pick(&[4, 3, 7]);
    let meter = Meter {
        beat,
        bar,
        length: bar * (1 + random.below(8) as u64),
    };
    let sizes = ((meter.beat, meter.bar), meter.length);
    let lanes: Vec<Lane> = written
        .iter()
        .map(|(role, notes)| Lane {
            role: *role,
            notes: notes.clone(),
        })
        .collect();
    let input = (written, sizes);
    cases.add("clashes", &input, Ok(clashes(&lanes, meter)))?;
    cases.add("key", &input, Ok(guess_key(&lanes)))?;
    for (_, notes) in written {
        let input = (notes, sizes);
        let read = (
            (rhythm(notes, meter), contour(notes, meter)),
            overlaps(notes, meter),
        );
        cases.add("read", &input, Ok(read))?;
        let by = random.below(60) as i32 - 30;
        cases.add("transpose", &(notes, by), transpose_notes(notes, by))?;
        let key = key(random);
        cases.add("quantize", &(notes, key), Ok(quantize_notes(notes, key)))?;
    }
    Ok(())
}
