//! Stories with a fixed course: every query, every kind of render and every file request.

use std::error::Error;
use std::fs;

use serde_json::{Value, json};

use super::Teller;

type Told = Result<(), Box<dyn Error>>;

const BAR: u64 = 384;

/// Folders for stems, which have to exist.
pub(super) const STEM_FOLDERS: [&str; 5] = ["stems", "named", "flac", "one", "mp3"];

/// Every built-in processor.
pub(super) const BUILTINS: [&str; 71] = [
    "openstudio.atlas",
    "openstudio.bellwood",
    "openstudio.chorus",
    "openstudio.compressor",
    "openstudio.convolver",
    "openstudio.crusher",
    "openstudio.deesser",
    "openstudio.delay",
    "openstudio.descant",
    "openstudio.distortion",
    "openstudio.doubler",
    "openstudio.drawbar",
    "openstudio.drums",
    "openstudio.ducker",
    "openstudio.dustdeck",
    "openstudio.eq",
    "openstudio.filament",
    "openstudio.filter",
    "openstudio.flanger",
    "openstudio.floorline",
    "openstudio.fm",
    "openstudio.formant",
    "openstudio.gate",
    "openstudio.grain",
    "openstudio.grainhaze",
    "openstudio.grit",
    "openstudio.hexfm",
    "openstudio.kick",
    "openstudio.limiter",
    "openstudio.maximizer",
    "openstudio.multiband",
    "openstudio.pads",
    "openstudio.phaser",
    "openstudio.pitch_corrector",
    "openstudio.pitch_shifter",
    "openstudio.plate",
    "openstudio.prism",
    "openstudio.reverb",
    "openstudio.rider",
    "openstudio.rotary",
    "openstudio.sampler",
    "openstudio.shift",
    "openstudio.shimmer",
    "openstudio.slackline",
    "openstudio.slicer",
    "openstudio.soft_clipper",
    "openstudio.spectrum",
    "openstudio.spring",
    "openstudio.stack",
    "openstudio.stepbass",
    "openstudio.stereo",
    "openstudio.strand",
    "openstudio.stutter",
    "openstudio.synth",
    "openstudio.tape",
    "openstudio.thump",
    "openstudio.tideline",
    "openstudio.tines",
    "openstudio.transient",
    "openstudio.tremolo",
    "openstudio.triosc",
    "openstudio.trisquash",
    "openstudio.tuner",
    "openstudio.undertow",
    "openstudio.visualizer",
    "openstudio.vocoder",
    "openstudio.waveshaper",
    "openstudio.wavetable",
    "openstudio.weave",
    "openstudio.weave_synth",
    "openstudio.xenology",
];

/// The processors that Rust cannot make without an installed pack.
pub(super) const NEEDS_FILES: [&str; 2] = ["openstudio.grain", "openstudio.sampler"];

pub(super) fn start(teller: &mut Teller) -> Told {
    teller.ask(json!({"hello": {"protocol_version": 0}}))?;
    teller.ask(
        json!({"hello": {"protocol_version": studio_control::protocol_config::PROTOCOL_VERSION}}),
    )?;
    teller.must(json!("status"))?;
    for refused in [
        json!({"live": {"op": "play"}}),
        json!({"session": {"op": "save"}}),
        json!({"session": {"op": "open", "path": "@@/none.osp"}}),
        json!({"session": {"op": "open", "path": "none.osp"}}),
        json!({"session": {"op": "open", "path": "@@/broken.osp"}}),
        json!({"session": {"op": "open", "path": "@@/later.osp"}}),
        json!({"session": {"op": "open", "path": "@@/tone.wav"}}),
        json!({"session": {"op": "save", "path": "@@/no/such/folder/a.osp"}}),
        json!({"session": {"op": "nope"}}),
        json!({"query": {"query": "snapshot", "extra": 1}}),
        json!({"command": {"op": "delete_channel", "channel": 99}}),
        json!({"batch": {"commands": []}}),
    ] {
        teller.ask(refused)?;
    }
    for step in ["undo", "redo"] {
        teller.session(json!({"op": step}))?;
    }
    every_query(teller)?;
    teller.command(json!({"op": "set_tempo", "bpm": 90.0}))?;
    teller.must(json!({"batch": {"label": "Two", "commands": [
        {"op": "set_tempo", "bpm": 91.0}, {"op": "set_time_signature", "numerator": 3, "denominator": 4}]}}))?;
    teller.ask(json!({"batch": {"commands": [
        {"op": "set_tempo", "bpm": 92.0}, {"op": "delete_channel", "channel": 99}]}}))?;
    teller.must(json!("status"))?;
    for refused in [
        json!({"op": "open", "path": "@@/bench.osp"}),
        json!({"op": "new"}),
        json!({"op": "import_flp", "path": "@@/tiny.flp"}),
        json!({"op": "new_from_template", "template": {"kind": "builtin", "name": "trap"}}),
    ] {
        teller.attempt(refused)?;
    }
    teller.session(json!({"op": "save", "path": "@@/saved.osp"}))?;
    teller.must(json!("status"))?;
    for step in ["undo", "undo", "undo", "redo", "redo", "redo"] {
        teller.session(json!({"op": step}))?;
        teller.must(json!("status"))?;
    }
    teller.session(json!({"op": "new", "name": "Fresh", "discard_unsaved": true}))?;
    every_query(teller)
}

/// The lists of processors and the parameters of each.
pub(super) fn processors(teller: &mut Teller) -> Told {
    teller.must(json!({"catalog": {"query": "processors"}}))?;
    for kind in ["instrument", "effect"] {
        teller.must(json!({"catalog": {"query": "processors", "kind": kind}}))?;
    }
    for id in BUILTINS
        .iter()
        .chain(&["openstudio.nope", "clap:com.example.synth", ""])
    {
        teller.ask(json!({"catalog": {"query": "processor_params", "processor": id}}))?;
    }
    Ok(())
}

/// Reads all there is to read about the open project, and some of what is not there.
fn every_query(teller: &mut Teller) -> Told {
    let project = teller.project().clone();
    let mut queries = vec![
        json!({"query": "info"}),
        json!({"query": "snapshot"}),
        json!({"query": "controller_links"}),
        json!({"query": "pattern_stats"}),
        json!({"query": "pattern_stats", "drum_only": true}),
        json!({"query": "pattern", "pattern": 999_999}),
        json!({"query": "automation", "automation": 999_999}),
        json!({"query": "pattern_stats", "pattern": 999_999}),
    ];
    for pattern in &project.patterns {
        queries.push(json!({"query": "pattern", "pattern": pattern.id}));
        queries.push(json!({"query": "pattern_stats", "pattern": pattern.id}));
        queries.push(json!({"query": "pattern_stats", "pattern": pattern.id, "drum_only": true}));
    }
    for clip in &project.automation {
        queries.push(json!({"query": "automation", "automation": clip.id}));
    }
    for track in 0..=project.mixer.tracks.len() {
        queries.push(json!({"query": "mixer_track", "track": track}));
    }
    for query in queries {
        teller.ask(json!({"query": query}))?;
    }
    let mut owners = vec![
        json!({"owner": "channel", "channel": 999_999}),
        json!({"owner": "effect", "slot": 999_999}),
    ];
    for channel in &project.channels {
        owners.push(json!({"owner": "channel", "channel": channel.id}));
    }
    for track in &project.mixer.tracks {
        for slot in &track.effects {
            owners.push(json!({"owner": "effect", "slot": slot.id}));
        }
    }
    for owner in owners {
        for query in ["chain", "owner_params"] {
            teller.ask(json!({"catalog": {"query": query, "owner": owner}}))?;
        }
    }
    Ok(())
}

fn read(teller: &mut Teller, name: &str) -> Told {
    teller.session(json!({"op": "open", "path": format!("@@/{name}.osp")}))?;
    teller.must(json!("status"))?;
    every_query(teller)?;
    teller.session(json!({"op": "save", "path": format!("@@/{name} again.osp")}))?;
    teller.session(json!({"op": "export_midi", "path": format!("@@/{name}.mid")}))?;
    Ok(())
}

pub(super) fn bench(teller: &mut Teller) -> Told {
    read(teller, "bench")
}

pub(super) fn night_drive(teller: &mut Teller) -> Told {
    read(teller, "night-drive")?;
    let part = json!({"ticks": {"start": 16 * BAR, "end": 18 * BAR}});
    teller.session(
        json!({"op": "render", "path": "@@/part.wav", "range": part, "bit_depth": "float32"}),
    )?;
    teller.session(json!({"op": "render_stems", "dir": "@@", "range": part, "tail": "cut"}))?;
    Ok(())
}

pub(super) fn black_ice(teller: &mut Teller) -> Told {
    read(teller, "black-ice")?;
    let part = json!({"ticks": {"start": 32 * BAR, "end": 33 * BAR}});
    teller.session(
        json!({"op": "render", "path": "@@/part.wav", "range": part, "bit_depth": "float32"}),
    )?;
    Ok(())
}

/// Two bars with a sampler, a synth, an audio clip, effects and automation, the song of
/// `tests/round_trip.rs`.
fn song(teller: &mut Teller) -> Result<Value, Box<dyn Error>> {
    teller.command(json!({"op": "set_tempo", "bpm": 120.0}))?;
    let kick = teller.command(json!({"op": "add_sampler_channel", "name": "Big kick",
        "sample": "@@/clicks.wav", "mixer_track": 1}))?["channel"]
        .clone();
    let lead = teller.command(json!({"op": "add_instrument_channel", "name": "Lead",
        "processor": "openstudio.synth", "mixer_track": 2}))?["channel"]
        .clone();
    let pattern = teller.command(
        json!({"op": "create_pattern", "name": "Drums", "color": "#aa3300",
        "length_steps": 16}),
    )?["pattern"]
        .clone();
    let steps: Vec<bool> = (0..16).map(|step| step % 4 == 0).collect();
    teller
        .command(json!({"op": "set_steps", "pattern": pattern, "channel": kick, "steps": steps}))?;
    let notes: Vec<Value> = [60, 64, 67, 72]
        .iter()
        .enumerate()
        .map(|(index, key)| json!({"start": index * 96, "length": 72, "key": key, "velocity": 0.7}))
        .collect();
    teller.command(
        json!({"op": "write_notes", "pattern": pattern, "channel": lead, "notes": notes}),
    )?;
    let tracks: Vec<Value> = teller
        .project()
        .playlist
        .tracks
        .iter()
        .map(|track| json!(track.id))
        .collect();
    let placed = teller.command(json!({"op": "place_pattern_clips", "clips": [
        {"track": tracks[0], "pattern": pattern, "start": 0},
        {"track": tracks[0], "pattern": pattern, "start": BAR}]}))?;
    let audio = teller.command(json!({"op": "place_audio_clip", "track": tracks[1],
        "sample": "@@/tone.wav", "start": BAR, "mixer_track": 3}))?;
    for (track, setting, value) in [(1, "volume", 0.8), (2, "pan", -0.3)] {
        teller.command(json!({"op": "set_mixer_track", "track": track,
            "setting": {"setting": setting, "value": value}}))?;
    }
    let reverb = teller
        .command(json!({"op": "add_effect", "track": 2, "processor": "openstudio.reverb"}))?;
    teller.command(json!({"op": "set_effect", "slot": reverb["slot"],
        "setting": {"setting": "mix", "value": 0.3}}))?;
    teller.command(json!({"op": "create_automation", "name": "Kick fade",
        "target": {"target": "channel_volume", "channel": kick},
        "points": [{"time": 0, "value": 0.8}, {"time": 2 * BAR, "value": 0.4}],
        "place": {"track": tracks[2], "start": 0}}))?;
    Ok(
        json!({"kick": kick, "lead": lead, "pattern": pattern, "tracks": tracks,
        "clips": placed["clips"], "audio": audio["clip"]}),
    )
}

fn render(teller: &mut Teller, path: &str, settings: Value) -> Told {
    let mut request = json!({"op": "render", "path": format!("@@/{path}")});
    if let (Some(fields), Value::Object(settings)) = (request.as_object_mut(), settings) {
        fields.extend(settings);
    }
    teller.attempt(request)?;
    Ok(())
}

pub(super) fn renders(teller: &mut Teller) -> Told {
    let song = song(teller)?;
    let loud = |lufs: f32| json!({"loudness": {"lufs": lufs, "true_peak_dbtp": -1.0}});
    for (path, settings) in [
        ("plain.wav", json!({})),
        ("float.wav", json!({"bit_depth": "float32"})),
        ("24.wav", json!({"bit_depth": "pcm24", "tail": "cut"})),
        ("undithered.wav", json!({"dither": false, "tail": "wrap"})),
        ("low.wav", json!({"sample_rate": 22_050, "tail": "cut"})),
        (
            "high.wav",
            json!({"sample_rate": 96_000, "tail": "cut", "bit_depth": "float32"}),
        ),
        (
            "pattern.wav",
            json!({"pattern": song["pattern"], "tail": "cut"}),
        ),
        (
            "part.wav",
            json!({"range": {"ticks": {"start": 100, "end": 500}}}),
        ),
        (
            "normal.wav",
            json!({"level": {"normalize": {"ceiling_dbfs": -1.0}}, "bit_depth": "float32"}),
        ),
        (
            "loud.wav",
            json!({"level": loud(-16.0), "bit_depth": "float32"}),
        ),
        (
            "quiet.wav",
            json!({"level": loud(-60.0), "bit_depth": "float32"}),
        ),
        ("16.flac", json!({"tail": "cut"})),
        ("24.flac", json!({"tail": "cut", "bit_depth": "pcm24"})),
        ("a.mp3", json!({"tail": "cut", "mp3_kbps": 192})),
        ("a.ogg", json!({"tail": "cut", "ogg_quality": 5})),
        ("odd", json!({"tail": "cut", "format": "flac"})),
        ("bad.aiff", json!({})),
        ("noextension", json!({})),
        ("bad.flac", json!({"bit_depth": "float32"})),
        ("bad1.wav", json!({"sample_rate": 1})),
        ("bad2.wav", json!({"sample_rate": 4_000_000})),
        ("bad3.wav", json!({"level": loud(3.0)})),
        (
            "bad4.wav",
            json!({"level": {"normalize": {"ceiling_dbfs": 5.0}}}),
        ),
        ("bad5.wav", json!({"range": "loop_region"})),
        ("bad6.wav", json!({"pattern": 9_999})),
        (
            "bad7.wav",
            json!({"range": {"ticks": {"start": 500, "end": 500}}}),
        ),
        ("bad.mp3", json!({"mp3_kbps": 123})),
        ("bad.ogg", json!({"ogg_quality": 50})),
        ("bad2.mp3", json!({"sample_rate": 96_000})),
        ("none/there.wav", json!({})),
        ("none/there.flac", json!({})),
        ("none/there.mp3", json!({})),
        ("broken.osp/there.wav", json!({})),
    ] {
        render(teller, path, settings)?;
    }
    teller.command(json!({"op": "set_loop_region", "start": BAR / 2, "end": BAR}))?;
    render(
        teller,
        "region.wav",
        json!({"range": "loop_region", "tail": "cut"}),
    )?;
    for (name, settings) in [
        ("stems", json!({"bit_depth": "float32"})),
        (
            "named",
            json!({"name": "A/B: \"song\"", "tail": "cut", "level": loud(-18.0)}),
        ),
        ("flac", json!({"format": "flac", "range": "loop_region"})),
        ("one", json!({"pattern": song["pattern"], "tail": "wrap"})),
        ("mp3", json!({"format": "mp3", "bit_depth": "float32"})),
    ] {
        let mut request = json!({"op": "render_stems", "dir": format!("@@/{name}")});
        if let (Some(fields), Value::Object(settings)) = (request.as_object_mut(), settings) {
            fields.extend(settings);
        }
        teller.attempt(request)?;
    }
    teller.attempt(json!({"op": "render_stems", "dir": "relative"}))?;
    for (path, pattern) in [
        ("song.mid", Value::Null),
        ("one.mid", song["pattern"].clone()),
        ("no.mid", json!(9_999)),
    ] {
        teller.attempt(
            json!({"op": "export_midi", "path": format!("@@/{path}"), "pattern": pattern}),
        )?;
    }
    teller.attempt(json!({"op": "export_midi", "path": "relative.mid"}))?;
    // Files that went away are left out, and the report names them.
    fs::remove_file(format!("{}/tone.wav", teller.folder))?;
    render(teller, "missing.wav", json!({"tail": "cut"}))?;
    every_query(teller)
}

/// Clips and patterns turned into audio.
pub(super) fn bounces(teller: &mut Teller) -> Told {
    let song = song(teller)?;
    let (clips, tracks) = (song["clips"].clone(), song["tracks"].clone());
    teller.attempt(json!({"op": "consolidate", "clips": clips}))?;
    teller.session(json!({"op": "save", "path": "@@/song.osp"}))?;
    for request in [
        json!({"op": "consolidate", "clips": []}),
        json!({"op": "consolidate", "clips": [9_999]}),
        json!({"op": "consolidate", "clips": clips, "sample_rate": 3}),
        json!({"op": "consolidate", "clips": clips}),
        json!("undo"),
        json!({"op": "consolidate", "clips": [clips[0]], "tail": "cut", "sample_rate": 44_100}),
        json!("undo"),
        json!({"op": "consolidate", "clips": [clips[1], song["audio"]], "dir": "@@/made"}),
        json!("undo"),
        json!({"op": "consolidate", "clips": [song["audio"]], "dir": "relative"}),
        json!({"op": "bounce_pattern", "pattern": song["pattern"], "track": tracks[3], "start": 96}),
        json!({"op": "bounce_pattern", "pattern": song["pattern"], "track": tracks[3], "start": 2 * BAR, "tail": "wrap"}),
        json!({"op": "bounce_pattern", "pattern": 9_999, "track": tracks[3], "start": 0}),
        json!({"op": "bounce_pattern", "pattern": song["pattern"], "track": 9_999, "start": 0}),
        json!("undo"),
        json!("undo"),
        json!("redo"),
    ] {
        let request = match request {
            Value::String(step) => json!({"op": step}),
            other => other,
        };
        teller.attempt(request)?;
    }
    every_query(teller)
}

/// The song, a mixer track and a channel recorded into audio.
pub(super) fn resample(teller: &mut Teller) -> Told {
    let song = song(teller)?;
    teller.session(json!({"op": "save", "path": "@@/song.osp"}))?;
    let sources = [
        json!({"from": "song"}),
        json!({"from": "mixer_track", "track": 2}),
        json!({"from": "mixer_track", "track": 0}),
        json!({"from": "channel", "channel": song["lead"]}),
        json!({"from": "mixer_track", "track": 900}),
        json!({"from": "channel", "channel": 9_999}),
    ];
    let ranges = [
        json!("song"),
        json!({"ticks": {"start": 96, "end": 480}}),
        json!("loop_region"),
    ];
    for source in &sources {
        for (index, mode) in ["file", "place", "replace"].iter().enumerate() {
            let range = &ranges[index % 2];
            let worked = teller.attempt(
                json!({"op": "resample", "source": source, "mode": mode, "range": range}),
            )?;
            if !worked.is_null() && *mode != "file" {
                teller.session(json!({"op": "undo"}))?;
            }
        }
    }
    for request in [
        json!({"source": sources[0], "range": ranges[2]}),
        json!({"source": sources[1], "name": "My: take", "track": song["tracks"][4], "tail": "cut"}),
        json!({"source": sources[1], "name": " ", "mode": "file"}),
        json!({"source": sources[1], "track": 9_999}),
        json!({"source": sources[1], "dir": "@@/takes", "sample_rate": 44_100, "tail": "wrap"}),
        json!({"source": sources[1], "sample_rate": 7}),
    ] {
        let mut request = request;
        request["op"] = json!("resample");
        teller.attempt(request)?;
    }
    every_query(teller)
}

/// Packages, imports, templates, presets and the library.
pub(super) fn files(teller: &mut Teller) -> Told {
    let song = song(teller)?;
    let owner = json!({"owner": "channel", "channel": song["lead"]});
    for request in [
        json!({"op": "export_package", "path": "@@/song.zip"}),
        json!({"op": "export_package", "path": "relative.zip"}),
        json!({"op": "export_package", "path": "@@/none/song.zip"}),
        json!({"op": "open_package", "path": "@@/song.zip"}),
        json!({"op": "save", "path": "@@/song.osp"}),
        json!({"op": "open_package", "path": "@@/song.zip", "dir": "@@/unpacked"}),
        json!({"op": "open_package", "path": "@@/song.zip"}),
        json!({"op": "open_package", "path": "@@/none.zip"}),
        json!({"op": "open_package", "path": "@@/tone.wav"}),
        json!({"op": "open", "path": "@@/song.osp"}),
        json!({"op": "list_templates"}),
        json!({"op": "save_template", "name": " Mine "}),
        json!({"op": "save_template", "name": ""}),
        json!({"op": "save_template", "name": "a/b"}),
        json!({"op": "list_templates"}),
        json!({"op": "save_preset", "owner": owner, "name": "Session bell", "tags": ["Bell", " bell ", "Soft"]}),
        json!({"op": "save_preset", "owner": owner, "name": ""}),
        json!({"op": "save_preset", "owner": {"owner": "channel", "channel": 9_999}, "name": "None"}),
        json!({"op": "edit_preset", "preset": "Instruments/Synth/Clean Sine Sub", "change": {"action": "favourite", "favourite": true}}),
        json!({"op": "edit_preset", "preset": "Instruments/Synth/Clean Sine Sub", "change": {"action": "favourite", "favourite": false}}),
        json!({"op": "edit_preset", "preset": "Instruments/Synth/Clean Sine Sub", "change": {"action": "delete"}}),
        json!({"op": "edit_preset", "preset": "Nope", "change": {"action": "favourite", "favourite": true}}),
        json!({"op": "edit_preset", "preset": {"kind": "file", "path": "@@/Mine.ospreset"}, "change": {"action": "favourite", "favourite": true}}),
        json!({"op": "edit_preset", "preset": {"kind": "file", "path": "@@/Mine.ospreset"}, "change": {"action": "rename", "name": "Other"}}),
        json!({"op": "edit_preset", "preset": {"kind": "file", "path": "@@/none.ospreset"}, "change": {"action": "delete"}}),
        json!({"op": "import_flp", "path": "@@/tiny.flp"}),
        json!({"op": "import_flp", "path": "@@/broken.flp"}),
        json!({"op": "import_flp", "path": "@@/none.flp"}),
        json!({"op": "import_flp", "path": "tiny.flp"}),
        json!({"op": "new_from_template", "template": {"kind": "user", "name": "Mine"}}),
        json!({"op": "new_from_template", "template": {"kind": "user", "name": "None"}}),
    ] {
        teller.attempt(request)?;
    }
    let added =
        teller.command(json!({"op": "add_instrument_channel", "processor": "openstudio.fm"}))?;
    let channel = json!({"owner": "channel", "channel": added["channel"]});
    let saved =
        teller.session(json!({"op": "save_preset", "owner": channel, "name": "Second bell"}))?;
    let mut path = teller.placeless(saved["path"].as_str().unwrap_or_default());
    for change in [
        json!({"action": "favourite", "favourite": true}),
        json!({"action": "rename", "name": "Third bell"}),
        json!({"action": "rename", "name": " "}),
        json!({"action": "delete"}),
        json!({"action": "delete"}),
    ] {
        let done = teller.attempt(json!({"op": "edit_preset", "preset": {"kind": "file", "path": path}, "change": change}))?;
        if let Some(renamed) = done["path"].as_str() {
            path = teller.placeless(renamed);
        }
    }
    for name in ["empty", "basic", "trap", "house", "hip_hop"] {
        teller.session(json!({"op": "new_from_template", "template": {"kind": "builtin", "name": name}, "discard_unsaved": true}))?;
        teller.must(json!({"query": {"query": "snapshot"}}))?;
    }
    for query in [
        json!({"query": "folders"}),
        json!({"query": "search", "text": "kick", "limit": 5}),
        json!({"query": "browse", "path": "@@"}),
        json!({"query": "sample_info", "path": "@@/tone.wav"}),
        json!({"query": "sample_info", "path": "@@/none.wav"}),
        json!({"query": "sample_info", "path": "@@/broken.wav"}),
    ] {
        teller.ask(json!({"library": query}))?;
    }
    Ok(())
}

/// Every part that the audio editor isolates, and noise reduction.
pub(super) fn isolation(teller: &mut Teller) -> Told {
    for sound in ["loop", "voice"] {
        for part in ["harmonic", "percussive", "mid", "side"] {
            teller.attempt(json!({"op": "edit_audio_file", "source": format!("@@/{sound}.wav"),
                "output": format!("@@/{sound}-{part}.wav"), "ops": [{"op": "isolate", "part": part}]}))?;
        }
        teller.attempt(json!({"op": "edit_audio_file", "source": format!("@@/{sound}.wav"),
            "output": format!("@@/{sound}-clean.wav"), "ops": [
                {"op": "learn_noise", "range": {"start": 0, "end": 20_000}}, {"op": "reduce_noise", "amount": 0.7}]}))?;
    }
    Ok(())
}
