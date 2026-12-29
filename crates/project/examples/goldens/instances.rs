//! What the first, the second and ten instances of a processor cost. Instances share the tables and the
//! audio that never change, and only the first one should pay for them.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::Arc;
use std::time::Instant;

use studio_core::{Channel, EffectSlot, Project};
use studio_engine::config::MAX_BLOCK_FRAMES;
use studio_plugin::builtin::{
    ATLAS_ID, AtlasPatch, AtlasState, CONVOLVER_ID, FILAMENT_ID, GRAIN_ID, PADS_ID, PRISM_ID,
    PadKit, SAMPLER_ID, WAVETABLE_ID, XENOLOGY_ID, sample_blob,
};
use studio_plugin::{
    ProcessSetup, ProcessorConfig, ProcessorId, ProcessorKind, Registry, StateBlob,
};
use studio_project::ProcessorHost;

const RATE: u32 = 48_000;
const INSTANCES: usize = 10;
/// Ten seconds in stereo, 3.8 MB once decoded.
const SAMPLE_FRAMES: u32 = RATE * 10;
const SAMPLE_FILE: &str = "tone.wav";
const PATCH_FILE: &str = "tone.sfz";
/// Marks a case that plays a file.
const WITH_FILE: &str = "@file";
const KIB: f64 = 1024.0;

/// Writes the settings of every processor worth measuring, and the files they play.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let folder = fs::canonicalize(folder)?;
    let sample = folder.join(SAMPLE_FILE);
    write_sample(&sample)?;
    let patch = folder.join(PATCH_FILE);
    fs::write(
        &patch,
        format!("<region> sample={SAMPLE_FILE} pitch_keycenter=60\n"),
    )?;

    let mut kit = PadKit::default();
    for pad in 0..kit.pads.len() {
        kit.set_sample(pad, None, &sample)?;
    }
    let mut layers = AtlasState::default();
    layers.layers[0] = Some(AtlasPatch::File {
        path: patch,
        preset: 0,
    });
    let plain = [
        PRISM_ID,
        CONVOLVER_ID,
        FILAMENT_ID,
        WAVETABLE_ID,
        XENOLOGY_ID,
        ATLAS_ID,
    ]
    .map(|id| (id.to_owned(), id, StateBlob::default()));
    let filed = [
        (ATLAS_ID, layers.to_blob()),
        (SAMPLER_ID, sample_blob(&sample)),
        (PADS_ID, kit.blob()),
        (GRAIN_ID, sample_blob(&sample)),
    ]
    .map(|(id, blob)| (format!("{id}{WITH_FILE}"), id, blob));
    let mut names = Vec::new();
    for (name, id, blob) in plain.into_iter().chain(filed) {
        let mut config = ProcessorConfig::new(ProcessorId::new(id));
        config.state.blob = blob;
        fs::write(
            folder.join(format!("{name}.json")),
            serde_json::to_vec(&config)?,
        )?;
        names.push(name);
    }
    fs::write(folder.join("names.txt"), names.join("\n") + "\n")?;
    println!("{} instance cases in {}", names.len(), folder.display());
    Ok(())
}

fn write_sample(path: &Path) -> Result<(), Box<dyn Error>> {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for frame in 0..SAMPLE_FRAMES {
        let sample = (f64::from(frame) * 0.05).sin() * 12_000.0;
        writer.write_sample(sample as i16)?;
        writer.write_sample(-sample as i16)?;
    }
    writer.finalize()?;
    Ok(())
}

/// Adds `INSTANCES` of the case `name` to a project one by one, as a user does, and prints the
/// milliseconds for the first and the second and the memory all of them took. Run it in a process of its
/// own, because the memory of a process seldom shrinks.
pub fn print(folder: &Path, name: &str) -> Result<(), Box<dyn Error>> {
    let config: ProcessorConfig =
        serde_json::from_slice(&fs::read(folder.join(format!("{name}.json")))?)?;
    let registry = Arc::new(Registry::with_builtins());
    let kind = registry
        .get(&config.processor)
        .ok_or("no such processor")?
        .info()
        .kind;
    let setup = ProcessSetup {
        sample_rate: RATE,
        max_block_frames: MAX_BLOCK_FRAMES,
    };
    let mut host = ProcessorHost::new(registry, setup);
    let mut project = Project::new_default();
    // The host makes the processors of the project it starts with now.
    let mut held = vec![host.sync(&project)];
    let before = resident()?;
    let mut spent = Vec::new();
    for _ in 0..INSTANCES {
        if kind == ProcessorKind::Instrument {
            let id = project.allocate_channel_id();
            let channel = Channel::instrument(id, "Instrument", config.clone());
            project.channels.push(channel);
        } else {
            let slot = EffectSlot::new(project.allocate_effect_slot_id(), config.clone());
            project.mixer.tracks[1].effects.push(slot);
        }
        let start = Instant::now();
        let commands = host.sync(&project);
        spent.push(start.elapsed().as_secs_f64() * 1000.0);
        if commands.is_empty() {
            return Err("no instance was made".into());
        }
        held.push(commands);
    }
    let memory = (resident()? - before) / KIB;
    println!("{name} {:.2} {:.2} {memory:.1}", spent[0], spent[1]);
    drop(held);
    Ok(())
}

/// The memory of this process in KiB.
fn resident() -> Result<f64, Box<dyn Error>> {
    let pid = std::process::id().to_string();
    let output = Command::new("ps")
        .args(["-o", "rss=", "-p", &pid])
        .output()?;
    Ok(String::from_utf8(output.stdout)?.trim().parse()?)
}
