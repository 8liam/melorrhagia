//! Whole songs as the engine renders them: the demos with the processors the port has so far, and
//! made-up songs for each part of the engine. A case is three files: the compiled song as words, its
//! audio and its processors, next to what Rust made of it as raw little-endian `f32`.

mod actions;
mod exports;
mod songs;
mod words;

use std::error::Error;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use actions::Action;
use serde::Serialize;
use studio_core::{
    ChannelKind, EngineCommand, EngineControl, ProcessorBox, Project, RenderSong, SamplePool,
};
use studio_engine::config::MAX_BLOCK_FRAMES;
use studio_engine::{EngineHandle, Renderer};
use studio_media::decode_file;
use studio_plugin::{ProcessSetup, ProcessorConfig, ProcessorId, Registry, builtin};
use studio_project::{compile_offline, load_project};
use words::Words;

use crate::audio::bytes;

pub use exports::write as write_exports;

const SAMPLE_RATE: u32 = 48_000;
/// Longer than one block of the engine, so a callback is split.
const CALLBACK: usize = 700;
const SPEED_CALLBACK: usize = 64;
const SPEED_RUNS: usize = 3;
/// Places of each song whose time in seconds is compared.
const TEMPO_STEPS: u64 = 16;
const PERCENT: usize = 100;
const DEMOS: [&str; 2] = ["night-drive", "black-ice"];
/// Global swing of the demo that is compiled a second time with it.
const SWING: f32 = 0.6;
/// The built-ins that `daw/plugin/builtins` has. Add each one that is ported, and the demos sound
/// more like themselves. Other instruments become the synth, other effects are left out.
const PORTED: [&str; 71] = [
    builtin::SYNTH_ID,
    builtin::WAVETABLE_ID,
    builtin::XENOLOGY_ID,
    builtin::STACK_ID,
    builtin::ATLAS_ID,
    builtin::DELAY_ID,
    builtin::COMPRESSOR_ID,
    builtin::SOFT_CLIPPER_ID,
    builtin::REVERB_ID,
    builtin::PLATE_ID,
    builtin::SHIMMER_ID,
    builtin::SPRING_ID,
    builtin::CONVOLVER_ID,
    builtin::UNDERTOW_ID,
    builtin::CHORUS_ID,
    builtin::CRUSHER_ID,
    builtin::DEESSER_ID,
    builtin::DISTORTION_ID,
    builtin::DOUBLER_ID,
    builtin::FLANGER_ID,
    builtin::GATE_ID,
    builtin::GRIT_ID,
    builtin::LIMITER_ID,
    builtin::MAXIMIZER_ID,
    builtin::MULTIBAND_ID,
    builtin::PHASER_ID,
    builtin::PRISM_ID,
    builtin::STEREO_ID,
    builtin::TAPE_ID,
    builtin::TRANSIENT_ID,
    builtin::TREMOLO_ID,
    builtin::TRISQUASH_ID,
    builtin::TIDELINE_ID,
    builtin::WAVESHAPER_ID,
    builtin::DRUMS_ID,
    builtin::FM_ID,
    builtin::GRAIN_ID,
    builtin::GRAINHAZE_ID,
    builtin::HEXFM_ID,
    builtin::KICK_ID,
    builtin::PADS_ID,
    builtin::SAMPLER_ID,
    builtin::SLICER_ID,
    builtin::STEPBASS_ID,
    builtin::STRAND_ID,
    builtin::THUMP_ID,
    builtin::TRIOSC_ID,
    builtin::WEAVE_ID,
    builtin::WEAVE_SYNTH_ID,
    builtin::SLACKLINE_ID,
    builtin::DRAWBAR_ID,
    builtin::BELLWOOD_ID,
    builtin::TINES_ID,
    builtin::EQ_ID,
    builtin::FILTER_ID,
    builtin::FILAMENT_ID,
    builtin::DUCKER_ID,
    builtin::DUSTDECK_ID,
    builtin::FLOORLINE_ID,
    builtin::RIDER_ID,
    builtin::ROTARY_ID,
    builtin::SPECTRUM_ID,
    builtin::STUTTER_ID,
    builtin::VISUALIZER_ID,
    builtin::TUNER_ID,
    builtin::PITCH_SHIFTER_ID,
    builtin::PITCH_CORRECTOR_ID,
    builtin::FORMANT_ID,
    builtin::SHIFT_ID,
    builtin::VOCODER_ID,
    builtin::DESCANT_ID,
];

/// A song to render from the start.
pub struct Case {
    name: String,
    song: RenderSong,
    /// Engine slots and what runs in them.
    processors: Vec<(u32, ProcessorConfig)>,
    frames: usize,
    /// What happens before which callback, in order.
    script: Vec<(usize, Action)>,
}

#[derive(Serialize)]
struct Installed<'a> {
    slot: u32,
    config: &'a ProcessorConfig,
}

pub fn setup() -> ProcessSetup {
    ProcessSetup {
        sample_rate: SAMPLE_RATE,
        max_block_frames: MAX_BLOCK_FRAMES,
    }
}

/// `project` with nothing but ported processors.
pub fn reduced(mut project: Project) -> Project {
    let ported = |config: &ProcessorConfig| PORTED.contains(&config.processor.as_str());
    for channel in &mut project.channels {
        if let ChannelKind::Instrument { processor } = &mut channel.kind
            && !ported(processor)
        {
            *processor = ProcessorConfig::new(ProcessorId::new(builtin::SYNTH_ID));
        }
    }
    for track in &mut project.mixer.tracks {
        track.effects.retain(|effect| ported(&effect.processor));
    }
    project
}

/// The slots of a compiled song next to the project's configurations.
fn processors_of(project: &Project, song: &RenderSong) -> Vec<(u32, ProcessorConfig)> {
    let instruments = project.channels.iter().zip(&song.channels);
    let instruments = instruments.filter_map(|(channel, compiled)| match &channel.kind {
        ChannelKind::Instrument { processor } => Some((compiled.instrument?, processor.clone())),
        _ => None,
    });
    let effects = project.mixer.tracks.iter().zip(&song.mixer);
    let effects = effects.flat_map(|(track, compiled)| {
        let slots = compiled.effects.iter().flatten().map(|effect| effect.slot);
        slots.zip(track.effects.iter().map(|effect| effect.processor.clone()))
    });
    instruments.chain(effects).collect()
}

fn demo(name: &str, swing: Option<f32>) -> Result<Case, Box<dyn Error>> {
    let path = format!("assets/demo/{name}.osp");
    let mut project = reduced(load_project(Path::new(&path))?.project);
    if let Some(swing) = swing {
        project.swing = swing;
    }
    let name = swing.map_or_else(|| name.to_owned(), |_| format!("{name}-swing"));
    Ok(played(name, &project, &decoded(&project), f64::INFINITY))
}

/// The samples of `project`, without those that are not there.
pub fn decoded(project: &Project) -> SamplePool {
    let mut pool = SamplePool::new();
    for sample in &project.samples {
        if let Ok(buffer) = decode_file(&sample.path, SAMPLE_RATE) {
            pool.insert(sample.id, Arc::new(buffer));
        }
    }
    pool
}

/// The song of `project` played from its start to a second after its end, or for `most` seconds.
pub fn played(name: String, project: &Project, pool: &SamplePool, most: f64) -> Case {
    let registry = Arc::new(Registry::with_builtins());
    let (song, _) = compile_offline(project, pool, registry, setup());
    let seconds = song.tempo_map.seconds_at(song.song_length.0 as f64) + 1.0;
    Case {
        name,
        processors: processors_of(project, &song),
        song,
        frames: (seconds.min(most) * f64::from(SAMPLE_RATE)) as usize,
        script: vec![(0, Action::Song(true)), (0, Action::Play)],
    }
}

fn cases() -> Result<Vec<Case>, Box<dyn Error>> {
    let mut cases = songs::all();
    for name in DEMOS {
        cases.push(demo(name, None)?);
    }
    cases.push(demo(DEMOS[0], Some(SWING))?);
    Ok(cases)
}

/// Writes the cases of the engine into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    write_cases(folder, &cases()?)?;
    println!("engine cases in {}", folder.display());
    Ok(())
}

pub fn write_cases(folder: &Path, cases: &[Case]) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    for case in cases {
        write_song(folder, case)?;
        let file = folder.join(format!("{}.f32", case.name));
        fs::write(file, bytes(&render(case)?))?;
    }
    Ok(())
}

/// Writes what `case` plays: the song, its audio and its processors.
fn write_song(folder: &Path, case: &Case) -> Result<(), Box<dyn Error>> {
    let mut words = Words::default();
    words.count(case.frames);
    words.count(CALLBACK);
    words.song(&case.song);
    words.list(&case.script, |words, (at, action)| {
        words.count(*at);
        action.write(words);
    });
    let samples = words.samples.clone();
    words.list(&samples, |words, sample| {
        words.int(sample.sample_rate);
        words.int(sample.channels);
        words.count(sample.frames);
    });
    // The tempo map, which the reader makes anew from the tempo lane.
    for step in 0..=TEMPO_STEPS {
        let tick = case.song.song_length.0 * step / TEMPO_STEPS;
        words.double(case.song.tempo_map.seconds_at(tick as f64));
    }
    let song: Vec<u8> = words
        .words
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
    let audio: Vec<u8> = samples
        .iter()
        .flat_map(|sample| sample.data.iter().flat_map(|value| value.to_le_bytes()))
        .collect();
    let installed: Vec<Installed<'_>> = case
        .processors
        .iter()
        .map(|(slot, config)| Installed {
            slot: *slot,
            config,
        })
        .collect();
    let file = |suffix: &str| folder.join(format!("{}.{suffix}", case.name));
    fs::write(file("song"), song)?;
    fs::write(file("samples"), audio)?;
    fs::write(file("json"), serde_json::to_vec_pretty(&installed)?)?;
    Ok(())
}

/// The commands that install the processors of `case`.
fn processors(case: &Case) -> Result<Vec<EngineCommand>, Box<dyn Error>> {
    let registry = Registry::with_builtins();
    let mut commands = Vec::new();
    for (slot, config) in &case.processors {
        let made = registry.instantiate(config, &setup())?;
        commands.push(EngineCommand::InstallProcessor {
            slot: *slot,
            processor: ProcessorBox(made.processor),
        });
    }
    Ok(commands)
}

fn start(case: &Case) -> Result<(Renderer, EngineHandle), Box<dyn Error>> {
    let (renderer, mut handle) = Renderer::new(SAMPLE_RATE, MAX_BLOCK_FRAMES);
    for command in processors(case)? {
        handle.send(command)?;
    }
    handle.send(EngineCommand::SwapSong(Box::new(case.song.clone())))?;
    Ok((renderer, handle))
}

fn act(
    case: &Case,
    handle: &mut EngineHandle,
    next: &mut usize,
    callback: usize,
) -> Result<(), Box<dyn Error>> {
    while let Some((at, action)) = case.script.get(*next)
        && *at <= callback
    {
        handle.send(action.command())?;
        *next += 1;
    }
    Ok(())
}

fn render(case: &Case) -> Result<[Vec<f32>; 2], Box<dyn Error>> {
    let (mut renderer, mut handle) = start(case)?;
    let mut sides = [Vec::new(), Vec::new()];
    let mut next = 0;
    for callback in 0..case.frames.div_ceil(CALLBACK) {
        act(case, &mut handle, &mut next, callback)?;
        let frames = CALLBACK.min(case.frames - callback * CALLBACK);
        let mut block = vec![0.0; frames * 2];
        renderer.render(&mut block);
        // The delay lines may have to grow here.
        handle.collect_garbage();
        for (side, samples) in sides.iter_mut().enumerate() {
            samples.extend(block.iter().skip(side).step_by(2));
        }
    }
    Ok(sides)
}

/// Prints how long each demo takes in callbacks of 64 frames: the whole song in milliseconds, then
/// the median, 99th percentile and longest callback in microseconds. Each callback counts with its
/// fastest time of several runs, which other work on the machine disturbs least.
/// `daw/parity/engine_speed.blood` measures the same.
pub fn print_speed() -> Result<(), Box<dyn Error>> {
    for case in cases()? {
        let callbacks = case.frames / SPEED_CALLBACK;
        let mut fastest = vec![f64::INFINITY; callbacks];
        for _ in 0..SPEED_RUNS {
            let (mut renderer, mut handle) = start(&case)?;
            let mut next = 0;
            let mut block = [0.0; SPEED_CALLBACK * 2];
            for (callback, best) in fastest.iter_mut().enumerate() {
                act(&case, &mut handle, &mut next, callback)?;
                let begin = Instant::now();
                renderer.render(black_box(&mut block));
                *best = best.min(begin.elapsed().as_secs_f64() * 1e6);
                handle.collect_garbage();
            }
        }
        let total: f64 = fastest.iter().sum::<f64>() / 1_000.0;
        fastest.sort_by(f64::total_cmp);
        let at = |percent: usize| fastest[(callbacks - 1) * percent / PERCENT];
        println!(
            "{}, {total:.1}, {:.2}, {:.2}, {:.2}",
            case.name,
            at(50),
            at(99),
            at(PERCENT),
        );
    }
    Ok(())
}
