//! What the Rust code makes of the other files of users: settings, templates, presets, MIDI files and
//! packages. Also what controllers do to a project, and the notes of the score log.

mod links;
mod midi;
mod packages;

use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;
use serde_json::{Value, json};
use studio_core::Project;
use studio_library::presets;
use studio_plugin::builtin::{TRIOSC_ID, WAVETABLE_ID};
use studio_plugin::{ProcessorConfig, ProcessorId, Registry};
use studio_project::midi::{
    MidiScope, file_from_song, midi_song, parse_midi, song_from_file, write_midi,
};
use studio_project::{
    BuiltinTemplate, PresetSource, list_presets, load_preset, load_project, load_settings,
    save_preset, save_settings, save_user_preset, save_user_template, set_favourite,
};

use links::{Link, links};
use midi::{Bytes, Log, midi_files, score_log};
pub use packages::read_packages;

use crate::media::time;
use crate::project::digest;
use crate::random::Random;

/// MIDI files in one run: one alone is too short to time.
const MIDI_RUNS: usize = 50;
const SETTINGS_CASES: usize = 400;
const LOG_CASES: usize = 200;
const PRESET_DAMAGES: usize = 600;
const DEMOS: [&str; 2] = ["night-drive", "black-ice"];

#[derive(Serialize)]
struct Index {
    packs: Option<PathBuf>,
    factory: Option<PathBuf>,
    settings: Vec<Case>,
    templates: Vec<Case>,
    presets: Vec<Case>,
    damaged_presets: Vec<Damaged>,
    lists: Vec<Case>,
    exports: Vec<Case>,
    imports: Vec<Bytes>,
    damaged_imports: Vec<Damaged>,
    logs: Vec<Log>,
    links: Vec<Link>,
}

/// An input, or the name of one, and the text or digest it leads to.
#[derive(Serialize)]
struct Case {
    from: String,
    to: String,
}

/// The file `from` with the byte at `at` replaced.
#[derive(Serialize)]
struct Damaged {
    from: String,
    at: usize,
    with: u8,
    to: String,
}

pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    if std::env::var_os("MELORRHAGIA_CONFIG_DIR").is_none() {
        return Err("set MELORRHAGIA_CONFIG_DIR: this writes settings and presets".into());
    }
    if folder.exists() {
        fs::remove_dir_all(folder)?;
    }
    fs::create_dir_all(folder)?;
    let folder = &folder.canonicalize()?;
    let mut random = Random::new(0x5851_f42d_4c95_7f2d);
    let demos: Vec<Project> = DEMOS
        .iter()
        .map(|name| Ok(load_project(&PathBuf::from(format!("assets/demo/{name}.osp")))?.project))
        .collect::<Result<_, Box<dyn Error>>>()?;
    let (presets, damaged_presets) = preset_files(folder, &mut random)?;
    let (exports, imports, damaged_imports) = midi_files(folder, &demos, &mut random)?;
    let index = Index {
        packs: studio_library::packs::root(),
        factory: presets::root(),
        settings: settings(&mut random)?,
        templates: templates(folder, &demos[1])?,
        presets,
        damaged_presets,
        lists: lists()?,
        exports,
        imports,
        damaged_imports,
        logs: (0..LOG_CASES).map(|_| score_log(&mut random)).collect(),
        links: links(&demos, &mut random)?,
    };
    packages::write_packages(folder, &demos)?;
    fs::write(folder.join("index.json"), serde_json::to_vec(&index)?)?;
    Ok(())
}

/// Settings files with values of every kind in every field, saved again.
fn settings(random: &mut Random) -> Result<Vec<Case>, Box<dyn Error>> {
    let path = studio_utils::paths::config_dir()?.join("settings.json");
    let mut cases = Vec::new();
    for _ in 0..SETTINGS_CASES {
        let mut file = json!({"audio": {}});
        for field in [
            "recent_files",
            "browser_width",
            "panels",
            "more_panels",
            "star_prompt_shown",
            "theme",
            "bleeding",
            "controller_links",
            "sandbox_plugins",
        ] {
            if random.below(3) > 0 {
                file[field] = setting(field, random);
            }
        }
        for field in [
            "device_name",
            "input_device_name",
            "sample_rate",
            "buffer_frames",
            "midi_inputs",
        ] {
            if random.below(3) > 0 {
                file["audio"][field] = setting(field, random);
            }
        }
        if random.below(20) == 0 {
            file["audio"] = Value::Null;
        }
        let from = file.to_string();
        fs::write(&path, &from)?;
        let to = match load_settings() {
            Ok(settings) => {
                save_settings(&settings)?;
                fs::read_to_string(&path)?
            }
            Err(_) => "refused".to_owned(),
        };
        cases.push(Case { from, to });
    }
    fs::remove_file(&path)?;
    Ok(cases)
}

fn setting(field: &str, random: &mut Random) -> Value {
    if random.below(30) == 0 {
        return random_value(random);
    }
    match field {
        "recent_files" => (0..random.below(16))
            .map(|_| json!(format!("/songs/{}.osp", random.below(12))))
            .collect(),
        "browser_width" => json!(random.within(-10.0, 900.0)),
        "panels" | "more_panels" => (0..random.below(5))
            .map(|_| {
                json!(random.pick(&["Mixer", "Browser", "PianoRoll", "PitchEditor", "Playlist"]))
            })
            .collect(),
        "star_prompt_shown" | "sandbox_plugins" => json!(random.flag()),
        "theme" => json!(random.pick(&["Clot", "clot", "Vein", "dark", ""])),
        "bleeding" => json!(random.pick(&["Hemorrhage", "hemorrhage", "Trickle", "Dry", "off"])),
        "controller_links" => json!([{
            "cc": random.below(128), "midi_channel": random.pick(&[None, Some(3)]), "target": "Tempo",
        }]),
        "midi_inputs" => json!(random.pick(&[None, Some(["Größe \"x\"", "b\\c\n"])])),
        "sample_rate" | "buffer_frames" => json!(random.pick(&[44_100, 0])),
        _ => json!(random.pick(&[Some("Speakers \u{1f3b9}"), None])),
    }
}

fn random_value(random: &mut Random) -> Value {
    match random.below(6) {
        0 => Value::Null,
        1 => json!(-1),
        2 => json!("text"),
        3 => json!([]),
        4 => json!({}),
        _ => json!(1.5),
    }
}

fn templates(folder: &Path, demo: &Project) -> Result<Vec<Case>, Box<dyn Error>> {
    let mut cases = Vec::new();
    for template in BuiltinTemplate::ALL {
        cases.push(Case {
            from: template.name().to_owned(),
            to: serde_json::to_string(&template.project())?,
        });
    }
    let path = save_user_template(demo, &folder.join("template-rust"), "Größe 1.2")?;
    let name = path.file_name().ok_or("a template has no name")?;
    cases.push(Case {
        from: name.to_string_lossy().into_owned(),
        to: digest(&fs::read(&path)?),
    });
    Ok(cases)
}

/// The files of all factory presets.
fn preset_paths() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let mut paths = Vec::new();
    let mut folders = vec![presets::root().ok_or("no factory presets")?];
    while let Some(next) = folders.pop() {
        for entry in fs::read_dir(next)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else if presets::is_preset(&path) {
                paths.push(path);
            }
        }
    }
    paths.sort();
    Ok(paths)
}

/// Every factory preset saved again, and damaged copies of some.
fn preset_files(
    folder: &Path,
    random: &mut Random,
) -> Result<(Vec<Case>, Vec<Damaged>), Box<dyn Error>> {
    let root = presets::root().ok_or("no factory presets")?;
    let paths = preset_paths()?;
    let scratch = folder.join("scratch.ospreset");
    let again = |from: &Path| -> Result<String, Box<dyn Error>> {
        let Ok(preset) = load_preset(from) else {
            return Ok("refused".to_owned());
        };
        save_preset(&scratch, &preset)?;
        Ok(digest(&fs::read(&scratch)?))
    };
    let mut cases = Vec::new();
    for path in &paths {
        cases.push(Case {
            from: relative(path, &root),
            to: again(path)?,
        });
    }
    let mut damaged = Vec::new();
    let broken = folder.join("broken.ospreset");
    for _ in 0..PRESET_DAMAGES {
        let path = &paths[random.below(paths.len())];
        let mut bytes = fs::read(path)?;
        let mut at = random.below(bytes.len());
        // Half of them a digit for a digit, which mostly still reads.
        let with = if let Some(ahead) = bytes[at..].iter().position(u8::is_ascii_digit)
            && random.flag()
        {
            at += ahead;
            random.pick(b"0129")
        } else {
            random.pick(b"0129-.eE\"{}[],:nx \\\n\xff")
        };
        bytes[at] = with;
        fs::write(&broken, &bytes)?;
        damaged.push(Damaged {
            from: relative(path, &root),
            at,
            with,
            to: again(&broken)?,
        });
    }
    fs::remove_file(broken)?;
    fs::remove_file(scratch)?;
    Ok((cases, damaged))
}

/// Prints milliseconds for reading and listing presets, and for MIDI files.
pub fn print_speed(demo: &Project) -> Result<(), Box<dyn Error>> {
    let paths = preset_paths()?;
    time("read every factory preset", || {
        paths
            .iter()
            .filter(|path| load_preset(path).is_ok())
            .count()
    });
    let wavetable = ProcessorId::new(WAVETABLE_ID);
    drop(list_presets(&wavetable));
    time("list presets again", || list_presets(&wavetable).len());
    let song = || midi_song(demo, MidiScope::Song).map(|song| write_midi(&file_from_song(&song)));
    let bytes = song().ok_or("no song")?;
    time(&format!("write MIDI {MIDI_RUNS} times"), || {
        (0..MIDI_RUNS)
            .map(|_| song().map_or(0, |bytes| bytes.len()))
            .sum::<usize>()
    });
    time(&format!("read MIDI {MIDI_RUNS} times"), || {
        (0..MIDI_RUNS)
            .map(|_| parse_midi(&bytes).map_or(0, |file| song_from_file(&file).note_count()))
            .sum::<usize>()
    });
    Ok(())
}

fn relative(path: &Path, root: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The presets each built-in processor lists, with some of the user and two favourites.
fn lists() -> Result<Vec<Case>, Box<dyn Error>> {
    let root = presets::root().ok_or("no factory presets")?;
    let user = presets::user_root().ok_or("no user presets")?;
    let config = ProcessorConfig::new(ProcessorId::new(TRIOSC_ID));
    for name in ["zeta", "Alpha", "Größe: 1/2"] {
        save_user_preset(config.clone(), name, &["Lead".to_owned()])?;
    }
    set_favourite("user:openstudio.triosc/zeta", true)?;
    let first = list_presets(&config.processor)
        .into_iter()
        .find(|entry| entry.source == PresetSource::Factory)
        .ok_or("no factory presets of Tri Osc")?;
    let key = studio_project::preset_key(&first.path).ok_or("no key")?;
    set_favourite(&key, true)?;
    let mut cases = vec![Case {
        from: "favourites.json".to_owned(),
        to: fs::read_to_string(user.join("favourites.json"))?,
    }];
    let registry = Registry::with_builtins();
    for info in registry.list() {
        let mut to = String::new();
        for entry in list_presets(&info.id) {
            let base = match entry.source {
                PresetSource::Factory => &root,
                PresetSource::User => &user,
            };
            let place = relative(&entry.path, base);
            writeln!(to, "{} {place} {}", entry.name, entry.favourite)?;
        }
        cases.push(Case {
            from: info.id.as_str().to_owned(),
            to,
        });
    }
    Ok(cases)
}
