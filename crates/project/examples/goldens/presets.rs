//! The factory presets: every value of each, their order in the browser, what a search finds, how the
//! palette ranks them, and half a second of the sound of each.

use std::error::Error;
use std::fs;
use std::io::{BufWriter, Write};
use std::path::Path;

use serde::Serialize;
use studio_plugin::chain::Chain;
use studio_plugin::{
    Event, EventKind, FactoryPreset, Genre, NoteEvent, ProcessorConfig, ProcessorKind,
    ProcessorState, RandomAmount, Registry, SoundRole, build_factory_preset, builtin_params,
    factory_entries, factory_tags, fx_recipe_for, genres_of, randomize_state, ranked, tags_of,
};
use studio_project::{PresetSource, factory_preset_key, list_presets, preset_key};

use super::audio::{FRAMES, INPUT_FILE, bytes, play, program, setup};
use super::project::digest;
use super::random::Random;

/// Searches, half of them for one processor and half through all presets.
const SEARCHES: usize = 200;
/// Text that a user may type and that finds little or nothing.
const ODD_SEARCHES: [&str; 6] = ["", "  ", "é", "zzz", "_", "pad pad"];
/// Seeds that each processor is randomized with.
const SEEDS: [u64; 4] = [0, 1, 7, 0xFFFF_FFFF_FFFF_FFFF];
/// A name no genre has.
const NO_GENRE: &str = "polka";
const BRIGHTNESS: [Option<f32>; 5] = [None, Some(0.0), Some(0.35), Some(1.0), Some(7.0)];
/// The key a preset is played on unless its palette row names one, and the frame it is let go.
const KEY: u8 = 48;
const RELEASE: usize = 16_800;
/// Frames of a block, and the tempo that arpeggios and delays follow.
const BLOCK: usize = 256;
const TEMPO: f64 = 120.0;

#[derive(Serialize)]
struct PresetCase {
    id: String,
    processor: String,
    folder: String,
    name: String,
    /// What the browser filters by.
    tags: Vec<String>,
    role: Option<SoundRole>,
    genres: Vec<Genre>,
    brightness: Option<f32>,
    key: Option<u8>,
    /// Every parameter with the bits of its value.
    params: Vec<(u32, u64)>,
    /// The saved state besides the parameters, as text.
    blob: String,
    chain: Option<Chain>,
    /// Digest of the whole preset file.
    file: String,
}

/// The factory presets of one processor as the browser lists them.
#[derive(Serialize)]
struct Listing {
    processor: String,
    ids: Vec<String>,
    tags: Vec<Vec<String>>,
}

#[derive(Serialize)]
struct Search {
    text: String,
    /// Only the presets of this processor.
    processor: Option<String>,
    ids: Vec<String>,
}

#[derive(Serialize)]
struct Ranking {
    role: SoundRole,
    genre: Option<String>,
    brightness: Option<f32>,
    ids: Vec<String>,
}

#[derive(Serialize)]
struct Recipe {
    role: SoundRole,
    genre: Option<Genre>,
    /// Processors with the name and the bits of each value.
    steps: Vec<(String, Vec<(String, u64)>)>,
}

#[derive(Serialize)]
struct Shuffle {
    processor: String,
    wild: bool,
    seed: u64,
    params: Vec<(u32, u64)>,
}

/// One rendered preset. Its audio is in the file `<index>.f32`.
#[derive(Serialize)]
struct Sound {
    id: String,
    /// Whether it plays a note. If not, it hears the input.
    is_instrument: bool,
    key: u8,
    release: usize,
    frames: usize,
    block_frames: usize,
    tempo: f64,
}

fn write_lines<T: Serialize>(path: &Path, lines: &[T]) -> Result<(), Box<dyn Error>> {
    let mut file = BufWriter::new(fs::File::create(path)?);
    for line in lines {
        serde_json::to_writer(&mut file, line)?;
        file.write_all(b"\n")?;
    }
    Ok(file.flush()?)
}

fn bits_of(state: &ProcessorState) -> Vec<(u32, u64)> {
    state
        .params
        .iter()
        .map(|param| (param.id.0, param.value.to_bits()))
        .collect()
}

/// Writes the tables into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let cases: Vec<PresetCase> = factory_entries().map(case).collect::<Result<_, _>>()?;
    write_lines(&folder.join("presets.jsonl"), &cases)?;
    let listings = listings()?;
    write_lines(&folder.join("listings.jsonl"), &listings)?;
    write_lines(&folder.join("searches.jsonl"), &searches(&cases, &listings))?;
    write_lines(&folder.join("rankings.jsonl"), &rankings())?;
    write_lines(&folder.join("recipes.jsonl"), &recipes())?;
    write_lines(&folder.join("shuffles.jsonl"), &shuffles())?;
    println!("{} factory presets in {}", cases.len(), folder.display());
    Ok(())
}

fn case(entry: &FactoryPreset) -> Result<PresetCase, Box<dyn Error>> {
    let id = entry.id();
    let preset = build_factory_preset(entry)?;
    let row = tags_of(&id);
    Ok(PresetCase {
        processor: entry.processor.to_owned(),
        folder: entry.folder.to_owned(),
        name: entry.name.to_owned(),
        tags: factory_tags(&id),
        role: row.map(|tags| tags.role),
        genres: genres_of(&id).to_vec(),
        brightness: row.map(|tags| tags.brightness),
        key: row.and_then(|tags| tags.key),
        params: bits_of(&preset.config.state),
        blob: String::from_utf8(preset.config.state.blob.0.clone())?,
        file: digest(preset.to_json()?.as_bytes()),
        chain: preset.config.state.chain.map(|chain| *chain),
        id,
    })
}

/// What the preset menu of every processor shows, read from `assets/presets`.
fn listings() -> Result<Vec<Listing>, Box<dyn Error>> {
    let prefix = factory_preset_key("");
    Registry::with_builtins()
        .list()
        .into_iter()
        .map(|info| {
            let shown: Vec<_> = list_presets(&info.id)
                .into_iter()
                .filter(|entry| entry.source == PresetSource::Factory)
                .collect();
            let ids = shown
                .iter()
                .filter_map(|entry| preset_key(&entry.path))
                .map(|key| {
                    Ok(key
                        .strip_prefix(&prefix)
                        .ok_or("no factory key")?
                        .to_owned())
                })
                .collect::<Result<_, Box<dyn Error>>>()?;
            Ok(Listing {
                processor: info.id.as_str().to_owned(),
                ids,
                tags: shown.into_iter().map(|entry| entry.tags).collect(),
            })
        })
        .collect()
}

/// A piece of a name or a tag, as someone types it.
fn typed(random: &mut Random, case: &PresetCase) -> String {
    let words: Vec<&str> = case
        .name
        .split_whitespace()
        .chain(case.tags.iter().map(String::as_str))
        .collect();
    let word: Vec<char> = random.pick(&words).chars().collect();
    let from = if random.flag() {
        0
    } else {
        random.below(word.len())
    };
    let length = 1 + random.below(word.len() - from);
    let piece: String = word[from..from + length].iter().collect();
    if random.flag() {
        piece.to_uppercase()
    } else {
        piece
    }
}

/// Runs searches with the rule of `preset_filter.rs` in `studio-panels`, which is private there: every
/// word is part of the name or of a tag.
fn searches(cases: &[PresetCase], listings: &[Listing]) -> Vec<Search> {
    let mut random = Random::new(0x5EA_2C4);
    let filled: Vec<&Listing> = listings.iter().filter(|all| !all.ids.is_empty()).collect();
    (0..SEARCHES)
        .map(|index| {
            let listing = (index % 2 == 0).then(|| random.pick(&filled));
            let shown: Vec<&PresetCase> = match listing {
                Some(listing) => listing
                    .ids
                    .iter()
                    .filter_map(|id| cases.iter().find(|case| case.id == *id))
                    .collect(),
                None => cases.iter().collect(),
            };
            let text = match ODD_SEARCHES.get(index / 2) {
                Some(odd) => (*odd).to_owned(),
                None => (0..1 + random.below(3))
                    .map(|_| {
                        let about = random.pick(&shown);
                        typed(&mut random, about)
                    })
                    .collect::<Vec<_>>()
                    .join(" "),
            };
            let words: Vec<String> = text.split_whitespace().map(str::to_lowercase).collect();
            let ids = shown
                .iter()
                .filter(|case| {
                    let name = case.name.to_lowercase();
                    words.iter().all(|word| {
                        name.contains(word.as_str())
                            || case.tags.iter().any(|tag| tag.contains(word.as_str()))
                    })
                })
                .map(|case| case.id.clone())
                .collect();
            Search {
                text,
                processor: listing.map(|listing| listing.processor.clone()),
                ids,
            }
        })
        .collect()
}

fn rankings() -> Vec<Ranking> {
    let genres: Vec<Option<&str>> = Genre::ALL
        .into_iter()
        .map(|genre| Some(genre.as_str()))
        .chain([Some(NO_GENRE), None])
        .collect();
    let mut rankings = Vec::new();
    for role in SoundRole::ALL {
        for genre in &genres {
            for brightness in BRIGHTNESS {
                let ids = ranked(role, *genre, brightness)
                    .into_iter()
                    .map(|(tags, _)| tags.id.to_owned())
                    .collect();
                rankings.push(Ranking {
                    role,
                    genre: genre.map(str::to_owned),
                    brightness,
                    ids,
                });
            }
        }
    }
    rankings
}

fn recipes() -> Vec<Recipe> {
    let mut recipes = Vec::new();
    for role in SoundRole::ALL {
        for genre in Genre::ALL.into_iter().map(Some).chain([None]) {
            let steps = fx_recipe_for(role, genre).map_or(&[][..], |recipe| recipe.steps);
            let steps = steps
                .iter()
                .map(|step| {
                    let values = step
                        .values
                        .iter()
                        .map(|(name, value)| ((*name).to_owned(), value.to_bits()));
                    (step.processor.to_owned(), values.collect())
                })
                .collect();
            recipes.push(Recipe { role, genre, steps });
        }
    }
    recipes
}

fn shuffles() -> Vec<Shuffle> {
    let mut shuffles = Vec::new();
    for info in Registry::with_builtins().list() {
        let config = ProcessorConfig::new(info.id.clone());
        let params = builtin_params(&config).unwrap_or_default();
        for amount in [RandomAmount::Subtle, RandomAmount::Wild] {
            for seed in SEEDS {
                let state = randomize_state(&config.state, &params, amount, seed);
                shuffles.push(Shuffle {
                    processor: info.id.as_str().to_owned(),
                    wild: amount == RandomAmount::Wild,
                    seed,
                    params: bits_of(&state),
                });
            }
        }
    }
    shuffles
}

/// Writes half a second of every preset into `folder`: a note for an instrument, the shared input for an
/// effect.
pub fn write_sounds(folder: &Path) -> Result<(), Box<dyn Error>> {
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)?;
    let input = program(FRAMES);
    fs::write(folder.join(INPUT_FILE), bytes(&input))?;
    let silence = [vec![0.0; FRAMES], vec![0.0; FRAMES]];
    let registry = Registry::with_builtins();
    let mut sounds = Vec::new();
    for (index, entry) in factory_entries().enumerate() {
        let preset = build_factory_preset(entry)?;
        let key = tags_of(&entry.id())
            .and_then(|tags| tags.key)
            .unwrap_or(KEY);
        let is_instrument = registry
            .get(&preset.config.processor)
            .is_some_and(|factory| factory.info().kind == ProcessorKind::Instrument);
        let sound = Sound {
            id: entry.id(),
            is_instrument,
            key,
            release: RELEASE,
            frames: FRAMES,
            block_frames: BLOCK,
            tempo: TEMPO,
        };
        let mut instance = registry.instantiate(&preset.config, &setup(BLOCK))?;
        let events = if is_instrument { note(key) } else { Vec::new() };
        let input = if is_instrument { &silence } else { &input };
        let sidechain = !is_instrument;
        let audio = play(
            instance.processor.as_mut(),
            input,
            sidechain,
            BLOCK,
            &events,
            TEMPO,
        );
        fs::write(folder.join(format!("{index}.f32")), bytes(&audio))?;
        sounds.push(sound);
    }
    write_lines(&folder.join("sounds.jsonl"), &sounds)?;
    println!("{} preset sounds in {}", sounds.len(), folder.display());
    Ok(())
}

fn note(key: u8) -> Vec<Event> {
    let note = NoteEvent {
        key,
        velocity: 1.0,
        channel: 0,
        note_id: None,
        glide: Default::default(),
        fine_pitch: 0.0,
    };
    vec![
        Event {
            offset: 0,
            kind: EventKind::NoteOn(note),
        },
        Event {
            offset: RELEASE as u32,
            kind: EventKind::NoteOff(note),
        },
    ]
}
