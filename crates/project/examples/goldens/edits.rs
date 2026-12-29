//! Random edits of real projects with their results and inverses, for the Blood code to repeat.
//! Edits are built as JSON, their form in the control protocol: a wrong shape stops the run. Edits of
//! take groups, the panel layout and pitch edits are not among them; the unit tests cover those.

use std::error::Error;
use std::fs;
use std::path::Path;

use serde::Serialize;
use serde_json::{Value, json};
use studio_core::{Channel, ChannelId, Edit, PlaylistTrack, PlaylistTrackId, Project, apply};
use studio_project::load_project;

use crate::project::digest;
use crate::random::Random;

const STEPS: usize = 1500;
/// Ids set free before every edit, for what it adds. `daw/parity` does the same.
pub const FRESH_IDS: u64 = 4;
/// An id no project has.
const NO_ID: u64 = 4_000_000;

#[derive(Serialize)]
struct Step {
    edit: String,
    /// The edit that undoes this one, or empty when it is refused.
    inverse: String,
    /// Digest of the project afterwards, or why the edit is refused.
    result: String,
    /// Digest of the project after the inverse.
    undone: String,
}

/// Writes one file per start project: the project on the first line, then one step per line.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let starts = [
        ("new", Project::new_default()),
        (
            "night-drive",
            load_project(Path::new("assets/demo/night-drive.osp"))?.project,
        ),
        (
            "black-ice",
            load_project(Path::new("assets/demo/black-ice.osp"))?.project,
        ),
    ];
    let mut random = Random::new(0x2545_f491_4f6c_dd1d);
    for (name, mut project) in starts {
        let mut lines = vec![serde_json::to_string(&project)?];
        for _ in 0..STEPS {
            project.restore_id_counter(project.id_counter() + FRESH_IDS);
            let value = random_edit(&project, &mut random)?;
            let edit: Edit = serde_json::from_value(value.clone())
                .map_err(|error| format!("{error} in {value}"))?;
            let mut step = Step {
                edit: serde_json::to_string(&edit)?,
                inverse: String::new(),
                result: String::new(),
                undone: String::new(),
            };
            let mut changed = project.clone();
            match apply(&mut changed, edit) {
                Ok(inverse) => {
                    step.inverse = serde_json::to_string(&inverse)?;
                    step.result = project_digest(&changed)?;
                    let mut undone = changed.clone();
                    apply(&mut undone, inverse)?;
                    step.undone = project_digest(&undone)?;
                    project = changed;
                }
                Err(error) => step.result = error.to_string(),
            }
            lines.push(serde_json::to_string(&step)?);
        }
        fs::write(folder.join(format!("{name}.jsonl")), lines.join("\n"))?;
    }
    Ok(())
}

fn project_digest(project: &Project) -> Result<String, serde_json::Error> {
    Ok(digest(&serde_json::to_vec(project)?))
}

/// The items of the list at `pointer`.
pub fn items<'a>(project: &'a Value, pointer: &str) -> &'a [Value] {
    project
        .pointer(pointer)
        .and_then(Value::as_array)
        .map_or(&[], Vec::as_slice)
}

/// One of the ids in a list, now and then one that does not exist.
fn id(list: &[Value], random: &mut Random) -> Value {
    if list.is_empty() || random.below(40) == 0 {
        return json!(NO_ID);
    }
    list[random.below(list.len())]["id"].clone()
}

/// A copy of one of `list` with a new id, or `otherwise`.
fn copy(list: &[Value], new_id: u64, otherwise: Value, random: &mut Random) -> Value {
    let mut item = if list.is_empty() {
        otherwise
    } else {
        list[random.below(list.len())].clone()
    };
    item["id"] = json!(new_id);
    item
}

fn text(random: &mut Random) -> Value {
    json!(random.pick(&[
        "Bass",
        "",
        "Größe \"x\"",
        "a\\b\n",
        "Kick 2",
        "\u{1f3b9} keys"
    ]))
}

fn color(random: &mut Random) -> Value {
    json!(format!("#{:06x}", random.below(0x0100_0000)))
}

pub fn note(id: u64, random: &mut Random) -> Value {
    let mut note = json!({
        "id": id, "start": random.below(384), "length": 1 + random.below(96),
        "key": random.below(128), "velocity": random.within(0.0, 1.0),
        "pan": random.within(-1.0, 1.0), "muted": random.flag(),
    });
    if random.flag() {
        note["expr"] = json!({
            "release": random.within(0.0, 1.0), "glide": random.pick(&["off", "slide", "portamento"]),
            "color": random.below(16), "fine_pitch": random.within(-120.0, 120.0),
            "accent": random.flag(),
            "curves": {"bend": [{"at": 0, "value": random.within(-2.0, 2.0)}, {"at": 9, "value": 1.5}]},
        });
    }
    note
}

pub fn target(project: &Value, random: &mut Random) -> Value {
    let channel = id(items(project, "/channels"), random);
    let track = random.below(20);
    match random.below(5) {
        0 => {
            json!({"Channel": {"channel": channel, "param": random.pick(&["Volume", "Pan", "Pitch"])}})
        }
        1 => json!({"MixerTrack": {"track": track, "param": random.pick(&["Volume", "Pan"])}}),
        2 => json!({"SendLevel": {"track": track, "to": random.below(20)}}),
        3 => json!({"Processor": {"owner": {"Channel": channel}, "param": random.below(12)}}),
        _ => json!("Tempo"),
    }
}

pub fn points(random: &mut Random) -> Value {
    let points: Vec<Value> = (0..1 + random.below(5))
        .map(|index| {
            json!({
                "time": index * 48, "value": random.within(0.0, 1.0),
                "shape": random.pick(&["Single", "Hold", "Smooth", "Stairs", "DoubleCurve"]),
                "tension": random.within(-1.0, 1.0),
            })
        })
        .collect();
    json!(points)
}

pub fn effect_ids(project: &Value) -> Vec<Value> {
    items(project, "/mixer/tracks")
        .iter()
        .flat_map(|track| items(track, "/effects"))
        .cloned()
        .collect()
}

fn processor(random: &mut Random) -> Value {
    let id = random.pick(&["openstudio.delay", "openstudio.eq", "clap:unknown"]);
    json!({"processor": id, "state": {"params": [{"id": random.below(9), "value": random.within(0.0, 9.0)}]}})
}

pub fn random_edit(project: &Project, random: &mut Random) -> Result<Value, Box<dyn Error>> {
    if random.below(30) == 0 {
        let edits: Vec<Value> = (0..3)
            .map(|_| single_edit(project, random))
            .collect::<Result<_, _>>()?;
        return Ok(json!({"Batch": {"label": "Several", "edits": edits}}));
    }
    single_edit(project, random)
}

fn single_edit(project: &Project, random: &mut Random) -> Result<Value, Box<dyn Error>> {
    let next = project.id_counter() - FRESH_IDS + random.below(2) as u64;
    let model = serde_json::to_value(project)?;
    let project = &model;
    Ok(match random.below(6) {
        0 | 1 => rack_edit(project, next, random),
        2 => note_edit(project, next, random),
        3 => playlist_edit(project, next, random),
        4 => mixer_edit(project, next, random),
        _ => song_edit(project, next, random),
    })
}

fn rack_edit(project: &Value, next: u64, random: &mut Random) -> Value {
    let channels = items(project, "/channels");
    let patterns = items(project, "/patterns");
    let channel = id(channels, random);
    let pattern = id(patterns, random);
    let field = match random.below(13) {
        0 => json!({"Name": text(random)}),
        1 => json!({"Color": color(random)}),
        2 => json!({"Volume": random.within(0.0, 1.5)}),
        3 => json!({"Pan": random.within(-1.2, 1.2)}),
        4 => json!({"Muted": random.flag()}),
        5 => json!({"MixerTrack": random.below(40)}),
        6 => {
            json!({"Voice": {"cut": random.below(4), "cut_by": random.below(4), "mono": random.flag(), "slide_ms": random.within(0.0, 400.0)}})
        }
        7 => json!({"Icon": random.pick(&[None, Some("keys"), Some("drums")])}),
        8 => json!({"MuteLocked": random.flag()}),
        9 => json!({"LoopSteps": random.pick(&[None, Some(1), Some(16), Some(900)])}),
        10 => json!({"Group": random.pick(&[None, Some("Drums"), Some("")])}),
        11 => json!({"Kind": {"Layer": {"children": [channel.clone(), id(channels, random)]}}}),
        _ => json!({"Kind": {"Instrument": {"processor": processor(random)}}}),
    };
    match random.below(9) {
        0 | 8 => {
            json!({"AddChannel": {"channel": copy(channels, next, json!(Channel::sampler(ChannelId(0), "New")), random), "index": random.below(channels.len() + 1)}})
        }
        1 => json!({"RemoveChannel": {"id": channel}}),
        2 => json!({"MoveChannel": {"id": channel, "to": random.below(channels.len())}}),
        3 => {
            json!({"AddPattern": {"pattern": copy(patterns, next, json!(null), random), "index": random.below(patterns.len() + 1)}})
        }
        4 if patterns.len() > 1 => json!({"RemovePattern": {"id": pattern}}),
        5 => json!({"MovePattern": {"id": pattern, "to": random.below(patterns.len())}}),
        6 => {
            let field = match random.below(3) {
                0 => json!({"Name": text(random)}),
                1 => json!({"Color": color(random)}),
                _ => {
                    json!({"Length": random.pick(&[Some(16), Some(0), None]).map_or(json!("Auto"), |steps| json!({"Steps": steps}))})
                }
            };
            json!({"SetPattern": {"id": pattern, "field": field}})
        }
        _ => json!({"SetChannel": {"id": channel, "field": field}}),
    }
}

fn note_edit(project: &Value, next: u64, random: &mut Random) -> Value {
    let patterns = items(project, "/patterns");
    let pattern = &patterns[random.below(patterns.len())];
    let lanes = items(pattern, "/lanes");
    let count = 1 + random.below(3) as u64;
    let add = |channel: Value, random: &mut Random| {
        let notes: Vec<Value> = (0..count).map(|index| note(next + index, random)).collect();
        json!({"AddNotes": {"pattern": pattern["id"], "channel": channel, "notes": notes}})
    };
    if lanes.is_empty() || random.below(3) == 0 {
        return add(id(items(project, "/channels"), random), random);
    }
    let lane = &lanes[random.below(lanes.len())];
    let ids: Vec<Value> = (0..count)
        .map(|_| id(items(lane, "/notes"), random))
        .collect();
    if random.flag() {
        return json!({"RemoveNotes": {"pattern": pattern["id"], "channel": lane["channel"], "ids": ids}});
    }
    let notes: Vec<Value> = ids
        .iter()
        .map(|id| note(id.as_u64().unwrap_or(NO_ID), random))
        .collect();
    json!({"ReplaceNotes": {"pattern": pattern["id"], "channel": lane["channel"], "notes": notes}})
}

fn playlist_edit(project: &Value, next: u64, random: &mut Random) -> Value {
    let tracks = items(project, "/playlist/tracks");
    let clips = items(project, "/playlist/clips");
    let markers = items(project, "/playlist/markers");
    let track = id(tracks, random);
    let source = json!({"Pattern": {"pattern": id(items(project, "/patterns"), random), "offset": random.below(96)}});
    let clip = |id: Value, random: &mut Random| json!({"id": id, "track": track, "start": random.below(4000), "length": 1 + random.below(900), "source": source, "muted": random.flag()});
    match random.below(13) {
        0 | 11 => {
            json!({"AddPlaylistTrack": {"track": copy(tracks, next, json!(PlaylistTrack::numbered(PlaylistTrackId(0), 1)), random), "index": random.below(tracks.len() + 2)}})
        }
        1 => json!({"RemovePlaylistTrack": {"id": track}}),
        2 => {
            let field = match random.below(8) {
                0 => json!({"Name": text(random)}),
                1 => json!({"Color": color(random)}),
                2 => json!({"Muted": random.flag()}),
                3 => json!({"Height": random.pick(&["Small", "Normal", "Large"])}),
                4 => json!({"Mode": random.pick(&["Normal", "Audio", "Instrument"])}),
                5 => json!({"MuteLocked": random.flag()}),
                6 => json!({"Icon": random.pick(&[None, Some("star")])}),
                _ => json!({"Grouped": random.flag()}),
            };
            json!({"SetPlaylistTrack": {"id": track, "field": field}})
        }
        3 | 4 => {
            json!({"AddClips": {"clips": [clip(json!(next), random), clip(json!(next + 1), random)]}})
        }
        5 => json!({"RemoveClips": {"ids": [id(clips, random), id(clips, random)]}}),
        6 => json!({"ReplaceClips": {"clips": [clip(id(clips, random), random)]}}),
        7 => {
            json!({"AddMarker": {"marker": {"id": next, "at": random.below(4000), "name": text(random), "action": "none"}}})
        }
        8 => json!({"RemoveMarker": {"id": id(markers, random)}}),
        9 => {
            let field = match random.below(4) {
                0 => json!({"Name": text(random)}),
                1 => json!({"At": random.below(4000)}),
                2 => json!({"Action": random.pick(&["none", "pause", "skip"])}),
                _ => json!({"Signature": {"numerator": 1 + random.below(40), "denominator": 4}}),
            };
            json!({"SetMarker": {"id": id(markers, random), "field": field}})
        }
        10 => {
            let start = random.below(4000);
            let region = random.pick(&[None, Some(0), Some(96), Some(384)]);
            json!({"SetLoopRegion": {"region": region.map(|length| json!({"start": start, "end": start + length}))}})
        }
        _ => {
            let scene = random.below(9);
            let slot = random.flag().then(|| {
                json!({"track": track, "scene": scene, "content": {"Clip": {"source": source, "length": null}}, "mode": "toggle", "key": random.below(140)})
            });
            json!({"SetLaunchSlot": {"track": track, "scene": scene, "slot": slot}})
        }
    }
}

fn mixer_edit(project: &Value, next: u64, random: &mut Random) -> Value {
    let effects = effect_ids(project);
    let effect = id(&effects, random);
    let index = random.below(20);
    let channel = id(items(project, "/channels"), random);
    let owner = if random.flag() {
        json!({"Effect": effect})
    } else {
        json!({"Channel": channel})
    };
    match random.below(12) {
        0..=2 => {
            let field = match random.below(16) {
                0 => json!({"Name": text(random)}),
                1 => json!({"Color": color(random)}),
                2 => json!({"Volume": random.within(-0.1, 2.5)}),
                3 => json!({"Pan": random.within(-1.0, 1.0)}),
                4 => json!({"Muted": random.flag()}),
                5 => json!({"Solo": random.flag()}),
                6 => json!({"RouteTo": random.below(36)}),
                7 => json!({"PhaseInverted": random.flag()}),
                8 => json!({"SwapStereo": random.flag()}),
                9 => json!({"StereoSeparation": random.within(-1.2, 1.2)}),
                10 => json!({"EffectsBypassed": random.flag()}),
                11 => json!({"Armed": random.flag()}),
                12 => json!({"Input": random.pick(&[None, Some(0), Some(7)])}),
                13 => json!({"Monitor": random.pick(&["Off", "On", "Auto"])}),
                14 => json!({"RecordWet": random.flag()}),
                _ => json!({"Icon": random.pick(&[None, Some("fx")])}),
            };
            json!({"SetMixerTrack": {"index": index, "field": field}})
        }
        3 => {
            let sends: Vec<Value> = (0..random.below(4))
                .map(|_| json!({"to": random.below(20), "level": random.within(0.0, 2.2), "sidechain": random.flag()}))
                .collect();
            json!({"SetMixerSends": {"index": index, "sends": sends}})
        }
        4 | 5 => {
            let slot = json!({"id": next, "processor": processor(random), "enabled": random.flag(), "mix": random.within(0.0, 1.0)});
            json!({"AddEffect": {"track": index, "slot": slot, "index": random.below(3)}})
        }
        6 => json!({"RemoveEffect": {"id": effect}}),
        7 => json!({"MoveEffect": {"id": effect, "to": random.below(3)}}),
        8 => {
            let field = match random.below(3) {
                0 => json!({"Enabled": random.flag()}),
                1 => json!({"Mix": random.within(-0.1, 1.1)}),
                _ => json!({"Name": random.pick(&[None, Some("Echo"), Some("")])}),
            };
            json!({"SetEffect": {"id": effect, "field": field}})
        }
        9 => {
            let value = random.flag().then(|| random.within(0.0, 9.0));
            json!({"SetProcessorParam": {"target": owner, "param": random.below(9), "value": value}})
        }
        10 => json!({"SetProcessor": {"target": owner, "config": processor(random)}}),
        _ => {
            json!({"SetProcessorSandbox": {"target": owner, "sandbox": random.pick(&[None, Some(true), Some(false)])}})
        }
    }
}

fn song_edit(project: &Value, next: u64, random: &mut Random) -> Value {
    let envelopes = items(project, "/automation");
    let controllers = items(project, "/controllers");
    let samples = items(project, "/samples");
    match random.below(17) {
        0 | 1 => {
            let envelope = json!({"id": next, "name": text(random), "color": color(random), "target": target(project, random), "points": points(random)});
            json!({"AddAutomation": {"automation": envelope, "index": random.below(envelopes.len() + 2)}})
        }
        2 => json!({"RemoveAutomation": {"id": id(envelopes, random)}}),
        3 | 4 => {
            let field = match random.below(4) {
                0 => json!({"Name": text(random)}),
                1 => json!({"Color": color(random)}),
                2 => json!({"Target": target(project, random)}),
                _ => json!({"Points": points(random)}),
            };
            json!({"SetAutomation": {"id": id(envelopes, random), "field": field}})
        }
        5 => {
            let peak = json!({"source": random.below(20), "base": 0.25, "volume": 1.0, "tension": 0.0, "attack_ms": 5.0, "release_ms": 150.0});
            let controller =
                json!({"id": next, "name": text(random), "kind": {"peak": peak}, "targets": []});
            json!({"AddController": {"controller": controller, "index": random.below(controllers.len() + 2)}})
        }
        6 => json!({"RemoveController": {"id": id(controllers, random)}}),
        7 => {
            let field = match random.below(6) {
                0 => json!({"Name": text(random)}),
                1 => json!({"Source": random.below(40)}),
                2 => json!({"Base": random.within(-0.2, 1.2)}),
                3 => json!({"Tension": random.within(-1.0, 1.0)}),
                4 => json!({"AttackMs": random.within(0.0, 6000.0)}),
                _ => {
                    json!({"Targets": [{"target": target(project, random), "min": 0.0, "max": random.within(0.0, 1.0)}]})
                }
            };
            json!({"SetController": {"id": id(controllers, random), "field": field}})
        }
        8 => json!({"SetTempo": {"tempo": random.within(5.0, 530.0)}}),
        9 => {
            json!({"SetTimeSignature": {"signature": {"numerator": 1 + random.below(33), "denominator": random.pick(&[1, 2, 3, 4, 8, 16])}}})
        }
        10 => {
            json!({"SetControllerLinks": {"links": [{"cc": random.below(130), "target": target(project, random), "pickup": random.flag()}]}})
        }
        11 => {
            json!({"SetMpe": {"mpe": {"mode": random.pick(&["auto", "off", "lower", "upper"]), "bend_range": random.below(100)}}})
        }
        12 => json!({"SetSwing": {"swing": random.within(-0.1, 1.1)}}),
        13 => {
            json!({"SetProjectInfo": {"author": text(random), "info": {"title": text(random), "genre": text(random), "text": text(random)}}})
        }
        14 => {
            json!({"AddSample": {"sample": {"id": next, "path": "/music/hat.wav", "relative_path": null}}})
        }
        15 => json!({"RemoveSample": {"id": id(samples, random)}}),
        _ => {
            json!({"SetPerformance": {"enabled": random.flag(), "quantize": random.pick(&["off", "beat", "bar", "two_bars", "four_bars"])}})
        }
    }
}
