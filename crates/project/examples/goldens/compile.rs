//! Projects and the songs this Rust code compiles from them: the demos, a file of every format
//! version, projects after hundreds of random edits, and crowded ones with every kind of clip,
//! controller and launch slot. The project files are in the folder `in`, the songs next to it in the
//! form of the engine cases.

mod crowded;

use std::error::Error;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::sync::Arc;

use serde_json::{Value, json};
use studio_core::{
    CHANNEL_VOLUME_MAX, ChannelField, Edit, EngineCommand, EngineControl, Project, SamplePool,
    apply, targets_valid,
};
use studio_engine::Renderer;
use studio_engine::config::MAX_BLOCK_FRAMES;
use studio_library::packs;
use studio_plugin::Registry;
use studio_project::config::MIXER_VOLUME_MAX;
use studio_project::{
    History, ProcessorHost, compile_song, load_project, pending_stretches, run_stretches,
    save_project,
};

use crate::edits::{FRESH_IDS, random_edit};
use crate::engine::{Case, decoded, played, reduced, setup, write_cases};
use crate::media::time;
use crate::project::SOURCES;
use crate::random::Random;

/// Edits between two saved projects, and how many are saved of each start.
const EDITS: usize = 200;
const EDITED: usize = 4;
const CROWDED: usize = 6;
/// Seconds of the other songs that are played.
const PLAYED_SECONDS: f64 = 10.0;
/// Global swing of the demo that is compiled a second time with it.
const SWING: f32 = 0.6;
/// Notes, clips and envelope points of the speed measurement.
const SPEED_NOTES: u64 = 5_000;
const SPEED_CLIPS: u64 = 4_000;
const SPEED_POINTS: u64 = 1_000;

/// Compiles in one run: one alone is too short to time.
const COMPILES: usize = 50;
/// The project whose edits are timed on their way to the engine, and the frames of the callback
/// after each.
const EDITED_PROJECT: &str = "5000-notes";
const EDIT_BLOCK: usize = 64;

/// A project and how much of its song is played, in seconds.
struct Source {
    name: String,
    project: Project,
    seconds: f64,
}

fn load(path: &str) -> Result<Project, Box<dyn Error>> {
    Ok(reduced(load_project(Path::new(path))?.project))
}

fn sources() -> Result<Vec<Source>, Box<dyn Error>> {
    let mut sources = Vec::new();
    for path in SOURCES {
        let name = Path::new(path).file_stem().ok_or("a source has no name")?;
        sources.push(Source {
            name: name.to_string_lossy().into_owned(),
            project: load(path)?,
            // One from start to end: the engine cases do the same with every demo.
            seconds: if path == SOURCES[0] {
                f64::INFINITY
            } else {
                PLAYED_SECONDS
            },
        });
    }
    let mut project = load(SOURCES[0])?;
    project.swing = SWING;
    sources.push(Source {
        name: "swing".to_owned(),
        project,
        seconds: PLAYED_SECONDS,
    });
    let mut random = Random::new(0x6a09_e667_f3bc_c909);
    for (name, mut project) in [
        ("new", Project::new_default()),
        ("night-drive", load(SOURCES[0])?),
        ("black-ice", load(SOURCES[1])?),
    ] {
        for step in 1..=EDITED {
            edit(&mut project, &mut random)?;
            sources.push(Source {
                name: format!("edited-{name}-{step}"),
                project: reduced(project.clone()),
                seconds: 0.0,
            });
        }
    }
    for index in 0..CROWDED {
        sources.push(Source {
            name: format!("crowded-{index}"),
            project: crowded::project(load(SOURCES[index % 2])?, &mut random)?,
            seconds: PLAYED_SECONDS,
        });
    }
    Ok(sources)
}

/// Applies random edits, without those that are refused, and brings the settings back into the
/// range that a file may have. The interface keeps them there, edits do not.
fn edit(project: &mut Project, random: &mut Random) -> Result<(), Box<dyn Error>> {
    for _ in 0..EDITS {
        project.restore_id_counter(project.id_counter() + FRESH_IDS);
        let edit: Edit = serde_json::from_value(random_edit(project, random)?)?;
        let mut changed = project.clone();
        if apply(&mut changed, edit).is_ok() {
            *project = changed;
        }
    }
    for channel in &mut project.channels {
        channel.volume = channel.volume.clamp(0.0, CHANNEL_VOLUME_MAX);
        channel.pan = channel.pan.clamp(-1.0, 1.0);
    }
    // Rust may read a number of 17 digits one step of an `f64` off, Blood reads it exactly.
    project.tempo.0 = project.tempo.0.round();
    let tracks = project.mixer.tracks.len();
    for track in &mut project.mixer.tracks {
        track.volume = track.volume.clamp(0.0, MIXER_VOLUME_MAX);
        track.stereo_separation = track.stereo_separation.clamp(-1.0, 1.0);
        track.route_to.0 = track.route_to.0.min(tracks as u16 - 1);
        for effect in &mut track.effects {
            effect.mix = effect.mix.clamp(0.0, 1.0);
        }
    }
    project.controllers.retain(|controller| {
        controller.kind.is_valid() && targets_valid(controller.kind.tag(), &controller.targets)
    });
    Ok(())
}

/// Writes every project and its song into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    let input = folder.join("in");
    fs::create_dir_all(&input)?;
    let mut cases: Vec<Case> = Vec::new();
    for source in sources()? {
        let file = input.join(format!("{}.osp", source.name));
        save_project(&source.project, &file)?;
        // What a load makes of the file, so both sides start from the same.
        let project = load_project(&file)?.project;
        let pool = decoded(&project);
        cases.push(played(source.name, &project, &pool, source.seconds));
    }
    let packs = packs::root().map(|root| root.to_string_lossy().into_owned());
    fs::write(folder.join("packs"), packs.unwrap_or_default())?;
    write_cases(folder, &cases)?;
    println!("compiled songs in {}", folder.display());
    Ok(())
}

/// Prints how long it takes to open a project and to compile its song after an edit that changes no
/// sound, in milliseconds, for `daw/parity` to print next to its own. The projects stay in `folder`.
pub fn print_speed(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let packs = packs::root().map(|root| root.to_string_lossy().into_owned());
    fs::write(folder.join("packs"), packs.unwrap_or_default())?;
    let demo = load(SOURCES[0])?;
    let projects = [
        ("5000-notes", crowded::notes(SPEED_NOTES)?),
        (
            "4000-audio-clips",
            crowded::audio_clips(&demo, SPEED_CLIPS)?,
        ),
        ("looped-envelopes", crowded::envelopes(SPEED_POINTS)?),
        ("night-drive", demo),
    ];
    for (name, project) in projects {
        let file = folder.join(format!("{name}.osp"));
        save_project(&project, &file)?;
        time(&format!("load {name}"), || load_project(&file));
        let project = load_project(&file)?.project;
        let pool = decoded(&project);
        let mut host = ProcessorHost::new(Arc::new(Registry::with_builtins()), setup());
        drop(host.sync(&project));
        host.confirm_delivered();
        let stretched = run_stretches(&pending_stretches(&project, &pool));
        time(&format!("compile {name} {COMPILES} times"), || {
            for _ in 0..COMPILES {
                black_box(compile_song(&project, &pool, host.slots()));
            }
        });
        drop(stretched);
        if name == EDITED_PROJECT {
            time_edits(name, project, &pool)?;
        }
    }
    crate::files::print_speed(&load(SOURCES[0])?)
}

/// Times what happens between an edit and the engine that plays it: the edit and its undo step, the
/// processors, the song, the queue, and a short callback that takes the song. It is what
/// `ProjectStore` and `EngineBridge` do, without the cost of gpui.
fn time_edits(name: &str, mut project: Project, pool: &SamplePool) -> Result<(), Box<dyn Error>> {
    let setup = setup();
    let (mut renderer, mut handle) = Renderer::new(setup.sample_rate, MAX_BLOCK_FRAMES);
    let mut host = ProcessorHost::new(Arc::new(Registry::with_builtins()), setup);
    let mut history = History::default();
    let mut out = vec![0.0; EDIT_BLOCK * 2];
    let id = project.channels.first().ok_or("no channel to edit")?.id;
    let (mut quiet, mut missed) = (false, 0_usize);
    time(&format!("edit {name} {COMPILES} times"), || {
        for _ in 0..COMPILES {
            quiet = !quiet;
            let volume = if quiet { 0.5 } else { 0.6 };
            let edit = Edit::SetChannel {
                id,
                field: ChannelField::Volume(volume),
            };
            let label = edit.label();
            match apply(&mut project, edit) {
                Ok(inverse) => history.record(label, inverse),
                Err(_) => missed += 1,
            }
            for command in host.sync(&project) {
                missed += usize::from(handle.send(command).is_err());
            }
            host.confirm_delivered();
            let song =
                EngineCommand::SwapSong(Box::new(compile_song(&project, pool, host.slots())));
            missed += usize::from(handle.send(song).is_err());
            renderer.render(&mut out);
            handle.collect_garbage();
        }
        missed
    });
    if missed > 0 {
        return Err("the engine missed an edit".into());
    }
    Ok(())
}

/// The project that `model` describes.
fn project_of(model: Value) -> Result<Project, Box<dyn Error>> {
    Ok(serde_json::from_value(model)?)
}

/// A model of an empty song with one synth channel, one pattern and the usual playlist tracks.
fn empty_model() -> Result<Value, Box<dyn Error>> {
    let mut project = Project::new_default();
    project.channels.truncate(1);
    project.patterns.truncate(1);
    let mut model = serde_json::to_value(&project)?;
    model["channels"][0]["kind"] = json!({"Instrument": {"processor": {"processor": "openstudio.synth", "state": {"params": []}}}});
    Ok(model)
}
