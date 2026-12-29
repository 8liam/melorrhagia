//! Projects built as JSON, their form in files: a wrong shape stops the run.

use std::error::Error;

use serde_json::{Value, json};
use studio_core::Project;

use super::{empty_model, project_of};
use crate::edits::{effect_ids, items, note, points, target};
use crate::random::Random;

const AUDIO_CHANNELS: usize = 4;
const AUDIO_CLIPS: usize = 40;
const ENVELOPES: usize = 12;
const NOTES: usize = 120;
/// Ticks of the part of the song that new things are put into.
const SPAN: usize = 3_072;
const FADES: [&str; 5] = [
    "linear",
    "equal_power",
    "exponential",
    "logarithmic",
    "s_curve",
];
const FORMULAS: [&str; 4] = [
    "a * sin(time * b) + c",
    "clamp(beat / 16, 0, 1) ^ 2",
    "min(max(a, b), frac(beat)) % 0.7",
    "abs(-a + floor(time)) / (1 + exp(b))",
];

/// Hands out ids that `model` does not use yet.
struct Fresh(u64);

impl Fresh {
    fn id(&mut self) -> u64 {
        self.0 += 1;
        self.0
    }
}

fn push(model: &mut Value, pointer: &str, item: Value) -> Result<(), Box<dyn Error>> {
    let list = model.pointer_mut(pointer).and_then(Value::as_array_mut);
    list.ok_or_else(|| format!("no list at {pointer}"))?
        .push(item);
    Ok(())
}

fn pick(list: &[Value], random: &mut Random) -> Value {
    list[random.below(list.len())]["id"].clone()
}

/// `project` with every kind of clip, controller, marker and launch slot added to it.
pub fn project(project: Project, random: &mut Random) -> Result<Project, Box<dyn Error>> {
    let mut fresh = Fresh(project.id_counter());
    let mut model = serde_json::to_value(project)?;
    for list in ["markers", "clips"] {
        let playlist = &mut model["playlist"];
        if playlist[list].is_null() {
            playlist[list] = json!([]);
        }
    }
    for list in ["automation", "controllers"] {
        if model[list].is_null() {
            model[list] = json!([]);
        }
    }
    let audio = channels(&mut model, &mut fresh, random)?;
    for _ in 0..NOTES {
        let pattern = random.below(items(&model, "/patterns").len());
        let lanes = items(&model, &format!("/patterns/{pattern}/lanes")).len();
        if lanes > 0 {
            let lane = random.below(lanes);
            let notes = format!("/patterns/{pattern}/lanes/{lane}/notes");
            push(&mut model, &notes, note(fresh.id(), random))?;
        }
    }
    envelopes_of(&mut model, &mut fresh, random)?;
    for _ in 0..AUDIO_CLIPS {
        let clip = json!({
            "id": fresh.id(), "track": pick(items(&model, "/playlist/tracks"), random),
            "start": random.below(SPAN), "length": 1 + random.below(900),
            "source": audio_source(&audio, random), "muted": random.below(8) == 0,
        });
        push(&mut model, "/playlist/clips", clip)?;
    }
    for action in ["none", "skip", "skip", "pause"] {
        let marker =
            json!({"id": fresh.id(), "at": random.below(SPAN), "name": "Here", "action": action});
        push(&mut model, "/playlist/markers", marker)?;
    }
    controllers(&mut model, &mut fresh, &audio, random)?;
    launch_slots(&mut model, &audio, random);
    for track in 1..6 {
        model["mixer"]["tracks"][track]["sends"] = json!([
            {"to": 6 + random.below(4), "level": random.within(0.0, 1.0), "sidechain": random.flag()},
        ]);
    }
    model["swing"] = json!(random.within(0.0, 1.0));
    model["time_signature"] = json!({"numerator": 2 + random.below(6), "denominator": 4});
    model["next_id"] = json!(fresh.id() + 1);
    project_of(model)
}

/// Adds audio channels and a layer, and answers the ids of the audio channels.
fn channels(
    model: &mut Value,
    fresh: &mut Fresh,
    random: &mut Random,
) -> Result<Vec<Value>, Box<dyn Error>> {
    let mut audio = Vec::new();
    let add = |model: &mut Value, id: u64, kind: Value, random: &mut Random| {
        let channel = json!({
            "id": id, "name": "Added", "color": "#5c7ea6", "kind": kind,
            "volume": random.within(0.1, 1.0), "pan": random.within(-1.0, 1.0), "muted": false,
            "mixer_track": random.below(8),
        });
        push(model, "/channels", channel)
    };
    for _ in 0..AUDIO_CHANNELS {
        let sample = pick(items(model, "/samples"), random);
        let id = fresh.id();
        add(model, id, json!({"AudioClip": {"sample": sample}}), random)?;
        audio.push(json!({"id": id}));
    }
    let children: Vec<Value> = (0..3)
        .map(|_| pick(items(model, "/channels"), random))
        .collect();
    let id = fresh.id();
    add(model, id, json!({"Layer": {"children": children}}), random)?;
    let notes: Vec<Value> = (0..12).map(|_| note(fresh.id(), random)).collect();
    push(
        model,
        "/patterns/0/lanes",
        json!({"channel": id, "notes": notes}),
    )?;
    Ok(audio)
}

fn audio_source(channels: &[Value], random: &mut Random) -> Value {
    let stretch = match random.below(4) {
        0 | 1 => json!("off"),
        2 => json!({"ratio": {"ppm": 500_000 + random.below(1_500_000)}}),
        _ => json!({"tempo": {"source_bpm_milli": 60_000 + random.below(120_000)}}),
    };
    let audio = json!({
        "fade_in": random.below(60), "fade_out": random.below(60),
        "fade_in_curve": random.pick(&FADES), "fade_out_curve": random.pick(&FADES),
        "pitch_cents": random.pick(&[0, 0, 300, -700]), "stretch": stretch,
        "reverse": random.flag(),
    });
    json!({"Audio": {"channel": pick(channels, random), "offset_frames": random.below(4_000), "audio": audio}})
}

/// Adds envelopes with a clip or two each.
fn envelopes_of(
    model: &mut Value,
    fresh: &mut Fresh,
    random: &mut Random,
) -> Result<(), Box<dyn Error>> {
    for _ in 0..ENVELOPES {
        let id = fresh.id();
        let target = any_target(model, random);
        push(
            model,
            "/automation",
            json!({"id": id, "name": "Curve", "color": "#9c6ad0", "target": target, "points": points(random)}),
        )?;
        for _ in 0..1 + random.below(2) {
            let clip = json!({
                "id": fresh.id(), "track": pick(items(model, "/playlist/tracks"), random),
                "start": random.below(SPAN), "length": 1 + random.below(900), "muted": false,
                "source": {"Automation": {"automation": id, "offset": random.below(96)}},
            });
            push(model, "/playlist/clips", clip)?;
        }
    }
    Ok(())
}

/// A target of `target`, or one of an effect.
fn any_target(model: &Value, random: &mut Random) -> Value {
    let effects = effect_ids(model);
    if effects.is_empty() || random.flag() {
        return target(model, random);
    }
    let effect = pick(&effects, random);
    if random.flag() {
        json!({"EffectSlot": {"slot": effect, "param": random.pick(&["Mix", "Enabled"])}})
    } else {
        json!({"Processor": {"owner": {"Effect": effect}, "param": random.below(6)}})
    }
}

fn controllers(
    model: &mut Value,
    fresh: &mut Fresh,
    audio: &[Value],
    random: &mut Random,
) -> Result<(), Box<dyn Error>> {
    let channels = items(model, "/channels").to_vec();
    let lfo = |random: &mut Random| {
        json!({
            "shape": random.pick(&["sine", "triangle", "saw", "square"]), "speed_hz": random.within(0.1, 9.0),
            "sync_beats": random.pick(&[None, Some(1.0), Some(0.75)]), "amount": random.within(-1.0, 1.0),
        })
    };
    let mut kinds = vec![
        json!({"peak": {
            "source": random.below(12), "base": random.within(0.0, 1.0), "volume": random.within(-1.0, 1.0),
            "tension": random.within(-1.0, 1.0), "attack_ms": 4.0, "release_ms": random.within(1.0, 500.0),
            "lfo": lfo(random),
        }}),
        json!({"envelope": {
            "channel": pick(&channels, random), "points": points(random),
            "sustain": random.pick(&[None, Some(0)]), "lfo": lfo(random),
        }}),
        json!({"keyboard": {"channel": pick(&channels, random), "key_low": random.below(60), "key_high": 61 + random.below(60)}}),
        json!({"envelope": {"channel": pick(audio, random), "points": points(random)}}),
        json!({"xy": {"x": random.within(0.0, 1.0), "y": random.within(0.0, 1.0)}}),
    ];
    for expression in FORMULAS {
        kinds.push(json!({"formula": {
            "expression": expression, "a": random.within(0.0, 1.0), "b": random.within(0.0, 1.0),
            "c": random.within(0.0, 1.0),
        }}));
    }
    for kind in kinds {
        let outputs = if kind["keyboard"].is_null() && kind["xy"].is_null() {
            1
        } else {
            2
        };
        let mut targets: Vec<Value> = Vec::new();
        for _ in 0..1 + random.below(3) {
            let target = any_target(model, random);
            if targets.iter().all(|other| other["target"] != target) {
                targets.push(json!({
                    "output": random.below(outputs), "target": target, "min": random.within(0.0, 1.0),
                    "max": random.within(0.0, 1.0), "curve": random.within(-1.0, 1.0),
                }));
            }
        }
        let controller =
            json!({"id": fresh.id(), "name": "Mover", "kind": kind, "targets": targets});
        push(model, "/controllers", controller)?;
    }
    Ok(())
}

fn launch_slots(model: &mut Value, audio: &[Value], random: &mut Random) {
    let mut slots = Vec::new();
    for track in items(model, "/playlist/tracks").iter().take(3) {
        for scene in 0..3 {
            let pattern = pick(items(model, "/patterns"), random);
            let content = match random.below(3) {
                0 => json!("Stop"),
                1 => {
                    json!({"Clip": {"source": {"Pattern": {"pattern": pattern, "offset": random.below(96)}}}})
                }
                _ => {
                    json!({"Clip": {"source": audio_source(audio, random), "length": random.pick(&[None, Some(384)])}})
                }
            };
            slots.push(json!({
                "track": track["id"], "scene": scene, "content": content,
                "mode": random.pick(&["trigger", "gate", "toggle"]),
            }));
        }
    }
    slots.sort_by_key(|slot| (slot["track"].as_u64(), slot["scene"].as_u64()));
    model["performance"] = json!({
        "enabled": random.flag(), "quantize": random.pick(&["off", "beat", "bar", "two_bars", "four_bars"]), "slots": slots,
    });
}

/// `count` notes in patterns of a hundred, each pattern placed four times.
pub fn notes(count: u64) -> Result<Project, Box<dyn Error>> {
    const PER_PATTERN: u64 = 100;
    const PLACES: u64 = 4;
    let mut model = empty_model()?;
    let channel = model["channels"][0]["id"].clone();
    let track = model["playlist"]["tracks"][0]["id"].clone();
    let mut fresh = Fresh(model["next_id"].as_u64().unwrap_or_default());
    let mut patterns = Vec::new();
    let mut clips = Vec::new();
    for index in 0..count / PER_PATTERN {
        let notes: Vec<Value> = (0..PER_PATTERN)
            .map(|step| {
                json!({
                    "id": fresh.id(), "start": step * 24, "length": 24, "key": 36 + (step * 7 + index) % 48,
                    "velocity": 0.8, "pan": 0.0, "muted": false,
                })
            })
            .collect();
        let id = fresh.id();
        let mut pattern = model["patterns"][0].clone();
        pattern["id"] = json!(id);
        pattern["lanes"] = json!([{"channel": channel, "notes": notes}]);
        patterns.push(pattern);
        for place in 0..PLACES {
            clips.push(json!({
                "id": fresh.id(), "track": track, "start": (index * PLACES + place) * 2_400, "length": 2_400,
                "source": {"Pattern": {"pattern": id, "offset": 0}}, "muted": false,
            }));
        }
    }
    model["patterns"] = json!(patterns);
    model["playlist"]["clips"] = json!(clips);
    model["next_id"] = json!(fresh.id() + 1);
    project_of(model)
}

/// `count` audio clips of the first sample of `demo`, half of them stretched to the song's tempo.
pub fn audio_clips(demo: &Project, count: u64) -> Result<Project, Box<dyn Error>> {
    let mut model = empty_model()?;
    let mut fresh = Fresh(model["next_id"].as_u64().unwrap_or_default());
    let (sample, channel) = (fresh.id(), fresh.id());
    let mut file = serde_json::to_value(&demo.samples[0])?;
    file["id"] = json!(sample);
    model["samples"] = json!([file]);
    let mut audio = model["channels"][0].clone();
    audio["id"] = json!(channel);
    audio["kind"] = json!({"AudioClip": {"sample": sample}});
    push(&mut model, "/channels", audio)?;
    let tracks = items(&model, "/playlist/tracks").to_vec();
    let clips: Vec<Value> = (0..count)
        .map(|index| {
            let audio = if index % 2 == 0 {
                json!({"stretch": {"tempo": {"source_bpm_milli": 100_000 + index % 32 * 1_000}}})
            } else {
                json!({"fade_in": 4, "fade_out": 4})
            };
            json!({
                "id": fresh.id(), "track": tracks[index as usize % tracks.len()]["id"], "start": index * 24,
                "length": 96, "source": {"Audio": {"channel": channel, "offset_frames": 0, "audio": audio}},
                "muted": false,
            })
        })
        .collect();
    model["playlist"]["clips"] = json!(clips);
    model["next_id"] = json!(fresh.id() + 1);
    project_of(model)
}

/// Eight envelopes of `count` points, each placed a hundred times.
pub fn envelopes(count: u64) -> Result<Project, Box<dyn Error>> {
    const ENVELOPES: u64 = 8;
    const PLACES: u64 = 100;
    let mut model = empty_model()?;
    let track = model["playlist"]["tracks"][0]["id"].clone();
    let mut fresh = Fresh(model["next_id"].as_u64().unwrap_or_default());
    let mut envelopes = Vec::new();
    let mut clips = Vec::new();
    for index in 0..ENVELOPES {
        let id = fresh.id();
        let points: Vec<Value> = (0..count)
            .map(|at| json!({"time": at, "value": (at % 100) as f64 / 100.0, "shape": "Single", "tension": 0.0}))
            .collect();
        let target = json!({"MixerTrack": {"track": index, "param": "Volume"}});
        envelopes.push(json!({"id": id, "name": "Curve", "color": "#9c6ad0", "target": target, "points": points}));
        for place in 0..PLACES {
            clips.push(json!({
                "id": fresh.id(), "track": track, "start": place * count, "length": count, "muted": false,
                "source": {"Automation": {"automation": id, "offset": 0}},
            }));
        }
    }
    model["automation"] = json!(envelopes);
    model["playlist"]["clips"] = json!(clips);
    model["next_id"] = json!(fresh.id() + 1);
    project_of(model)
}
