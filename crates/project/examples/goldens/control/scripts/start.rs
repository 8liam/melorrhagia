//! The projects that the scripts start from and the files that their commands name.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde_json::{Map, Value, json};
use studio_control::apply;
use studio_core::Project;
use studio_plugin::{Preset, ProcessorConfig, ProcessorId};
use studio_project::midi::{MidiScope, save_midi};

const RATE: u32 = 48_000;

/// Files that commands name, all below the folder of the scripts.
pub(super) struct Files {
    pub(super) sounds: Vec<String>,
    pub(super) patches: Vec<String>,
    pub(super) presets: Vec<String>,
    pub(super) songs: Vec<String>,
    pub(super) tables: Vec<String>,
}

impl Files {
    pub(super) fn write(folder: &Path) -> Result<Self, Box<dyn Error>> {
        let at = |name: &str| folder.join(name).display().to_string();
        write_wav(&folder.join("tone.wav"), 4_800, |frame| {
            (f64::from(frame) * 440.0 * std::f64::consts::TAU / f64::from(RATE)).sin() * 0.5
        })?;
        write_wav(&folder.join("clicks.wav"), RATE, |frame| {
            let since = f64::from(frame % (RATE / 4));
            let sign = if frame % 2 == 0 { 0.6 } else { -0.6 };
            (-since / (0.002 * f64::from(RATE))).exp() * sign
        })?;
        fs::write(folder.join("broken.wav"), "no wave")?;
        fs::write(
            folder.join("Piano.sfz"),
            "<region> sample=tone.wav lokey=0 hikey=127\n",
        )?;
        fs::write(folder.join("Empty.sfz"), "// nothing\n")?;
        let mut config = ProcessorConfig::new(ProcessorId::new("openstudio.reverb"));
        config.state.params = vec![studio_plugin::ParamValue {
            id: studio_plugin::ParamId(5),
            value: 0.6,
        }];
        fs::write(
            folder.join("Mine.ospreset"),
            Preset::new("Mine", config).to_json()?,
        )?;
        fs::write(folder.join("Bad.ospreset"), "{\"name\": 3")?;
        let mut song = Project::new_default();
        let (pattern, channel) = (song.patterns[0].id, song.channels[0].id);
        for (lane, key) in [(channel, 60), (song.channels[1].id, 36)] {
            send(
                &mut song,
                json!({"op": "write_notes", "pattern": pattern, "channel": lane, "notes": [
                    {"start": 0, "length": 48, "key": key}, {"start": 96, "length": 96, "key": key}]}),
            )?;
        }
        save_midi(&song, MidiScope::Pattern(pattern), &folder.join("two.mid"))?;
        fs::write(folder.join("broken.mid"), "MThd")?;
        let missing = at("missing.wav");
        Ok(Self {
            sounds: vec![
                at("tone.wav"),
                at("clicks.wav"),
                at("tone.wav"),
                at("clicks.wav"),
                at("broken.wav"),
                missing,
                "relative.wav".into(),
            ],
            patches: vec![
                at("Piano.sfz"),
                at("Piano.sfz"),
                at("Empty.sfz"),
                at("tone.wav"),
            ],
            presets: vec![
                at("Mine.ospreset"),
                at("Mine.ospreset"),
                at("Bad.ospreset"),
                "x.ospreset".into(),
            ],
            songs: vec![
                at("two.mid"),
                at("two.mid"),
                at("broken.mid"),
                at("none.mid"),
                "two.mid".into(),
            ],
            tables: vec![
                at("tone.wav"),
                at("clicks.wav"),
                at("broken.wav"),
                "tone.wav".into(),
            ],
        })
    }
}

fn write_wav(path: &Path, frames: u32, sample: impl Fn(u32) -> f64) -> Result<(), Box<dyn Error>> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)?;
    for frame in 0..frames {
        writer.write_sample((sample(frame) * 32_000.0) as i16)?;
    }
    writer.finalize()?;
    Ok(())
}

/// Applies one command that must work, and gives its response.
fn send(project: &mut Project, command: Value) -> Result<Value, Box<dyn Error>> {
    let applied = apply(project, serde_json::from_value(command.clone())?)
        .map_err(|error| format!("{error} in {command}"))?;
    Ok(serde_json::to_value(applied.response)?)
}

/// A project with one of everything a command can change.
pub(super) fn bench(files: &Files) -> Result<Project, Box<dyn Error>> {
    let mut project = Project::new_default();
    let song = &mut project;
    let (tone, clicks) = (files.sounds[0].as_str(), files.sounds[1].as_str());
    let pattern = json!(song.patterns[0].id);
    let track = json!(song.playlist.tracks[0].id);
    let mut channels = Map::new();
    for name in [
        "synth",
        "sampler",
        "grain",
        "slicer",
        "pads",
        "atlas",
        "prism",
        "filament",
        "weave_synth",
    ] {
        let processor = format!("openstudio.{name}");
        let added = send(
            song,
            json!({"op": "add_instrument_channel", "processor": processor}),
        )?;
        channels.insert(name.into(), added["channel"].clone());
    }
    send(
        song,
        json!({"op": "load_slicer_loop", "channel": channels["slicer"], "sample": clicks}),
    )?;
    send(
        song,
        json!({"op": "load_drum_pad", "channel": channels["pads"], "pad": 0, "sample": tone}),
    )?;
    send(
        song,
        json!({"op": "load_grain_sample", "channel": channels["grain"], "sample": tone}),
    )?;
    send(
        song,
        json!({"op": "set_channel", "channel": channels["sampler"], "setting": {"setting": "sample", "value": tone}}),
    )?;
    let children = json!([channels["synth"], channels["pads"]]);
    send(
        song,
        json!({"op": "add_layer_channel", "children": children}),
    )?;
    send(song, json!({"op": "add_sampler_channel", "sample": tone}))?;
    send(
        song,
        json!({"op": "add_instrument_channel", "processor": "clap:com.example.synth"}),
    )?;
    for (channel, start) in [("synth", 0), ("slicer", 24)] {
        let notes: Vec<Value> = (0..6_u64)
            .map(|index| json!({"start": start + index * 48, "length": 40, "key": 60 + index}))
            .collect();
        send(
            song,
            json!({"op": "write_notes", "pattern": pattern, "channel": channels[channel], "notes": notes}),
        )?;
    }
    let mut slots = Vec::new();
    for name in ["reverb", "convolver", "stutter", "slackline", "weave", "eq"] {
        let processor = format!("openstudio.{name}");
        slots.push(send(
            song,
            json!({"op": "add_effect", "track": 1, "processor": processor}),
        )?);
    }
    send(
        song,
        json!({"op": "add_effect", "track": 2, "processor": "vst3:com.example.verb"}),
    )?;
    send(
        song,
        json!({"op": "set_mixer_send", "track": 1, "to": 2, "level": 0.5}),
    )?;
    let placed: Vec<Value> = (0..3_u64)
        .map(|index| json!({"track": track, "pattern": pattern, "start": index * 384}))
        .collect();
    send(song, json!({"op": "place_pattern_clips", "clips": placed}))?;
    let second = json!(song.playlist.tracks[1].id);
    for start in [0_u64, 768] {
        send(
            song,
            json!({"op": "place_audio_clip", "track": second, "sample": clicks, "start": start}),
        )?;
    }
    let target = json!({"target": "channel_volume", "channel": channels["synth"]});
    let points = json!([{"time": 0, "value": 0.0}, {"time": 384, "value": 1.0}]);
    let place = json!({"track": song.playlist.tracks[2].id, "start": 0});
    send(
        song,
        json!({"op": "create_automation", "target": target, "points": points, "place": place}),
    )?;
    send(
        song,
        json!({"op": "create_automation", "target": {"target": "tempo"}, "points": points, "pattern": pattern}),
    )?;
    send(
        song,
        json!({"op": "create_peak_controller", "source": 1, "targets": [target]}),
    )?;
    let channel = &channels["synth"];
    for kind in [
        json!({"kind": "envelope", "channel": channel}),
        json!({"kind": "keyboard", "channel": channel}),
        json!({"kind": "formula", "expression": "a * b"}),
        json!({"kind": "xy"}),
    ] {
        send(
            song,
            json!({"op": "create_internal_controller", "kind": kind}),
        )?;
    }
    for name in ["synth", "pads"] {
        send(
            song,
            json!({"op": "set_channel", "channel": channels[name], "setting": {"setting": "group", "value": "Drums"}}),
        )?;
    }
    send(
        song,
        json!({"op": "add_time_marker", "at": 384, "name": "Drop"}),
    )?;
    send(
        song,
        json!({"op": "link_controller", "cc": 7, "target": target}),
    )?;
    send(
        song,
        json!({"op": "set_launch_slot", "track": track, "scene": 0, "content": {"type": "pattern", "pattern": pattern}}),
    )?;
    // Takes come from recording, which no command does.
    let mut value = serde_json::to_value(&project)?;
    let lane = value["patterns"][0]["lanes"][0].clone();
    let clips: Vec<Value> = project
        .playlist
        .clips
        .iter()
        .map(|clip| json!(clip.id))
        .collect();
    value["takes"] = json!([
        {"id": 1, "active": 0, "source": {"Notes": {"pattern": pattern, "takes": [{"lanes": [lane]}, {"lanes": []}]}}},
        {"id": 2, "active": 1, "source": {"Audio": {"clips": [clips[0], clips[1]]}}},
    ]);
    Ok(serde_json::from_value(value)?)
}
