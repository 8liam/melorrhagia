//! Projects zipped with their files.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;
use studio_core::{Channel, EffectSlot, Project, SampleRef};
use studio_plugin::builtin::{
    ATLAS_ID, AtlasPatch, AtlasState, CONVOLVER_ID, ImpulseSettings, SAMPLER_ID,
};
use studio_plugin::{ProcessorConfig, ProcessorId, StateBlob};
use studio_project::{export_package, load_project, unpack_package};

use super::{DEMOS, relative};

/// Projects with files of every kind, zipped and unpacked again.
pub fn write_packages(folder: &Path, demos: &[Project]) -> Result<(), Box<dyn Error>> {
    let sources = folder.join("sources");
    for (name, content) in [
        ("lib/kick.wav", "kick"),
        ("lib/sub/Kick.wav", "other kick"),
        ("lib/back\\slash.wav", "slash"),
        ("irs/hall.wav", "hall"),
        (
            "patches/piano/piano.sfz",
            "<region> sample=samples/c4.wav\n<region> sample=../shared/pad.wav\n<region> sample=gone.wav\n",
        ),
        ("patches/piano/samples/c4.wav", "c4"),
        ("patches/shared/pad.wav", "pad"),
        ("patches/empty.sfz", "// no regions"),
    ] {
        let path = sources.join(name);
        fs::create_dir_all(path.parent().ok_or("no folder")?)?;
        fs::write(path, content)?;
    }
    let at = |name: &str| sources.join(name);
    let mut project = Project::new_default();
    for path in [
        at("lib/kick.wav"),
        at("lib/sub/Kick.wav"),
        at("lib/back\\slash.wav"),
        at("lib/gone.wav"),
        at("lib/sub/../kick.wav"),
        PathBuf::from("pack:/Drums/Kicks/Kick - Deep.wav"),
    ] {
        let id = project.allocate_sample_id();
        project.samples.push(SampleRef {
            id,
            path,
            relative_path: None,
        });
    }
    let mut atlas = AtlasState::default();
    for (layer, name) in ["patches/piano/piano.sfz", "patches/empty.sfz"]
        .into_iter()
        .enumerate()
    {
        atlas.layers[layer] = Some(AtlasPatch::File {
            path: at(name),
            preset: 0,
        });
    }
    let kick = at("lib/kick.wav").to_string_lossy().into_owned();
    for (id, blob) in [
        (SAMPLER_ID, StateBlob(kick.into_bytes())),
        (ATLAS_ID, atlas.to_blob()),
    ] {
        let mut config = ProcessorConfig::new(ProcessorId::new(id));
        config.state.blob = blob;
        let channel = project.allocate_channel_id();
        project
            .channels
            .push(Channel::instrument(channel, id, config));
    }
    let impulse = ImpulseSettings {
        file: Some(at("irs/hall.wav")),
        ..ImpulseSettings::default()
    };
    let mut config = ProcessorConfig::new(ProcessorId::new(CONVOLVER_ID));
    config.state.blob = impulse.to_blob();
    let slot = project.allocate_effect_slot_id();
    project.mixer.tracks[1]
        .effects
        .push(EffectSlot::new(slot, config));

    let mut reports = Vec::new();
    for (name, project) in [("files", &project), (DEMOS[1], &demos[1])] {
        // Saved as it is, so that both sides start with the same paths.
        fs::write(
            folder.join(format!("{name}.json")),
            serde_json::to_vec(project)?,
        )?;
        let zip = folder.join("rust").join(format!("{name}.zip"));
        fs::create_dir_all(folder.join("rust"))?;
        let report = export_package(project, &zip)?;
        unpack_package(&zip, &folder.join("rust").join(name))?;
        reports.push(json!({"name": name, "files": report.files, "missing": report.missing}));
    }
    fs::write(folder.join("packages.json"), serde_json::to_vec(&reports)?)?;
    Ok(())
}

/// Unpacks the packages that the Blood code wrote and compares them with those of this code.
pub fn read_packages(folder: &Path) -> Result<(), Box<dyn Error>> {
    let folder = folder.join("files");
    for name in ["files", DEMOS[1]] {
        let out = folder.join("read-by-rust").join(name);
        if out.exists() {
            fs::remove_dir_all(&out)?;
        }
        let project = unpack_package(&folder.join("blood").join(format!("{name}.zip")), &out)?;
        load_project(&project)?;
        let (ours, theirs) = (tree(&out)?, tree(&folder.join("rust").join(name))?);
        if ours != theirs {
            return Err(format!("the package {name} of the Blood code differs").into());
        }
        println!(
            "Rust unpacks {name}.zip of Blood: {} files, equal",
            ours.len()
        );
    }
    Ok(())
}

/// Names and contents of files.
type Tree = Vec<(String, Vec<u8>)>;

/// Every file below `root` with its content.
fn tree(root: &Path) -> Result<Tree, Box<dyn Error>> {
    let mut files = Vec::new();
    let mut folders = vec![root.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in fs::read_dir(folder)? {
            let path = entry?.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                files.push((relative(&path, root), fs::read(&path)?));
            }
        }
    }
    files.sort();
    Ok(files)
}
