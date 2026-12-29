//! Makes the commands of the scripts from the JSON schema of `Command`.

use std::collections::BTreeMap;
use std::error::Error;

use serde_json::{Map, Value, json};
use studio_control::{Command, apply, apply_batch};
use studio_core::Project;
use studio_plugin::builtin::ATLAS_BUILTIN_PATCHES;
use studio_plugin::factory_entries;

use super::{Facts, Files, LONGEST, Script, step};
use crate::random::Random;

/// Deepest nesting of made values.
const DEPTH: usize = 9;
/// An id no project has.
const NO_ID: u64 = 4_000_000;
/// One in this many ids or numbers is a wrong one.
const WRONG: usize = 30;

const TICKS: [u64; 12] = [0, 1, 6, 12, 24, 36, 48, 96, 192, 384, 768, 1536];
const FAR_TICKS: [u64; 6] = [
    3_839_616,
    3_839_617,
    4_294_967_296,
    9_223_372_036_854_775_807,
    18_446_744_073_709_551_600,
    u64::MAX,
];
const UNIT: [f64; 9] = [0.0, 0.1, 0.25, 0.333_333_34, 0.5, 0.75, 0.9, 1.0, 1e-7];
const ANY: [f64; 16] = [
    -1.0, -0.5, -0.0, 1.5, 2.0, 3.0, 8.0, 12.0, 60.0, 120.0, 174.5, 440.0, 5_000.0, 1e38, 1e39,
    -1e39,
];
const TEXTS: [&str; 9] = [
    "",
    "  ",
    "Kick",
    " Drums ",
    "a \"b\" \\ c\n",
    "ünï ✓",
    "4/4",
    "7/8",
    "none",
];
const FORMULAS: [&str; 6] = [
    "a * b",
    "sin(a) + c",
    "a +",
    "",
    "1 / 0",
    "(a - 0.5) * 2 + b",
];
const PROCESSORS: [&str; 16] = [
    "openstudio.synth",
    "openstudio.sampler",
    "openstudio.reverb",
    "openstudio.delay",
    "openstudio.eq",
    "openstudio.stutter",
    "openstudio.slackline",
    "openstudio.weave",
    "openstudio.weave_synth",
    "openstudio.convolver",
    "openstudio.atlas",
    "openstudio.prism",
    "openstudio.slicer",
    "openstudio.drums",
    "clap:com.example.verb",
    "openstudio.nope",
];
/// Commands with many forms, which come up more often than the rest.
const RICH: [&str; 7] = [
    "set_channel",
    "set_mixer_track",
    "set_internal_controller",
    "transform_notes",
    "edit_chain",
    "load_slicer_loop",
    "set_playlist_track",
];

pub(super) struct Maker<'a> {
    pub(super) random: Random,
    pub(super) schema: &'a Value,
    pub(super) files: &'a Files,
    pub(super) facts: Facts,
    /// The command that is being made.
    pub(super) op: String,
    /// The processor that the channel or slot chosen last holds.
    pub(super) holder: String,
}

impl Maker<'_> {
    pub(super) fn script(
        &mut self,
        start: &'static str,
        mut project: Project,
        tally: &mut BTreeMap<String, (u32, u32)>,
    ) -> Result<Script, Box<dyn Error>> {
        let batch = self.random.below(12) == 0;
        let count = 1 + self.random.below(LONGEST);
        let mut steps = Vec::new();
        self.facts = Facts::of(&project);
        if batch {
            let commands: Vec<(String, Command)> =
                (0..count).filter_map(|_| self.command()).collect();
            let texts = commands.iter().map(|(text, _)| text.clone()).collect();
            let list = commands.into_iter().map(|(_, command)| command).collect();
            let done = apply_batch(&mut project, Some("Script".into()), list);
            steps.push(step(&project, texts, done)?);
        } else {
            for _ in 0..count {
                let Some((text, command)) = self.command() else {
                    continue;
                };
                let done = apply(&mut project, command);
                let counts = tally.entry(self.op.clone()).or_default();
                if done.is_ok() {
                    counts.0 += 1;
                } else {
                    counts.1 += 1;
                }
                steps.push(step(&project, vec![text], done)?);
                self.facts = Facts::of(&project);
            }
        }
        Ok(Script {
            start,
            batch,
            steps,
        })
    }

    /// A command as text and as Rust reads it. `None` for the rare text that is refused, which the
    /// wire samples cover.
    fn command(&mut self) -> Option<(String, Command)> {
        let schema = self.schema;
        let options = schema["oneOf"].as_array()?;
        let mut at = self.random.below(options.len());
        if self.random.below(5) == 0 {
            let wanted = self.random.pick(&RICH);
            at = options.iter().position(|option| op_of(option) == wanted)?;
        }
        // Most commands that need something the project lacks give way to another one.
        while self.lacking(op_of(&options[at])) && self.random.below(8) > 0 {
            at = self.random.below(options.len());
        }
        self.op = op_of(&options[at]).to_owned();
        let text = self.value(&options[at], "", 0).to_string();
        let command = serde_json::from_str(&text).ok()?;
        Some((text, command))
    }

    /// Whether the project has nothing that `op` could change.
    fn lacking(&self, op: &str) -> bool {
        let facts = &self.facts;
        let has = |ids: &[&str]| {
            let mut all = facts.channels.iter().chain(&facts.effects);
            all.any(|(_, processor)| ids.contains(&processor.as_str()))
        };
        match op {
            "set_internal_controller"
            | "link_internal_controller"
            | "unlink_internal_controller"
            | "delete_internal_controller" => facts.controllers.iter().all(|(_, peak)| *peak),
            "set_peak_controller"
            | "link_peak_controller"
            | "unlink_peak_controller"
            | "delete_peak_controller" => facts.controllers.iter().all(|(_, peak)| !peak),
            "set_automation_points" | "delete_automation" => facts.automation.is_empty(),
            "set_time_marker" | "delete_time_marker" => facts.markers.is_empty(),
            "set_effect" | "remove_effect" | "move_effect" | "replace_effect" => {
                facts.effects.is_empty()
            }
            "move_clips" | "resize_clips" | "chop_clips" | "delete_clips" | "set_clip_source"
            | "set_clips_muted" => facts.clips.is_empty(),
            "set_audio_clip_fades" | "set_audio_clip_stretch" | "set_audio_clip_gain" => {
                facts.clips.iter().all(|(_, audio)| !audio)
            }
            "load_preset"
            | "set_processor_param"
            | "randomize_processor"
            | "set_plugin_sandbox" => facts.effects.is_empty(),
            "select_take" => !facts.takes,
            _ => {
                let wanted = wanted_by(op);
                !wanted.is_empty() && !has(wanted)
            }
        }
    }

    fn wrong(&mut self) -> bool {
        self.random.below(WRONG) == 0
    }

    fn value(&mut self, schema: &Value, name: &str, depth: usize) -> Value {
        if let Some(target) = schema["$ref"].as_str() {
            let found = target
                .strip_prefix('#')
                .and_then(|pointer| self.schema.pointer(pointer));
            return found.map_or(Value::Null, |found| self.value(found, name, depth));
        }
        if let Some(constant) = schema.get("const") {
            return constant.clone();
        }
        if let Some(choices) = schema["enum"].as_array() {
            return choices[self.random.below(choices.len())].clone();
        }
        for key in ["oneOf", "anyOf"] {
            if let Some(choices) = schema[key].as_array() {
                let choice = self.random.below(choices.len());
                let made = self.value(&choices[choice], name, depth);
                return match (made, schema.get("properties")) {
                    (Value::Object(mut fields), Some(_)) => {
                        self.fields(schema, &mut fields, depth);
                        Value::Object(fields)
                    }
                    (made, _) => made,
                };
            }
        }
        let kind = match &schema["type"] {
            Value::Array(_) if self.random.below(4) == 0 => return Value::Null,
            Value::Array(kinds) => kinds[0].as_str().unwrap_or_default(),
            kind => kind.as_str().unwrap_or_default(),
        };
        if depth > DEPTH {
            return Value::Null;
        }
        match kind {
            "object" => {
                let mut fields = Map::new();
                self.fields(schema, &mut fields, depth);
                Value::Object(fields)
            }
            "array" => self.list(schema, name, depth),
            "integer" => self.whole(schema, name),
            "number" => self.number(name),
            "string" => self.text(name),
            "boolean" => json!(self.random.flag()),
            _ => Value::Null,
        }
    }

    fn fields(&mut self, schema: &Value, fields: &mut Map<String, Value>, depth: usize) {
        let Some(properties) = schema["properties"].as_object() else {
            return;
        };
        let required = schema["required"].as_array().cloned().unwrap_or_default();
        for (key, property) in properties {
            // The seed of a random change has to be known.
            if key == "seed" {
                fields.insert("seed".into(), json!(self.random.below(1_000)));
                continue;
            }
            let optional = !required.contains(&json!(key));
            if optional && self.random.flag() {
                continue;
            }
            // The value of a setting is named by its tag.
            let name = match fields.get("setting") {
                Some(Value::String(tag)) if key == "value" => tag.clone(),
                _ => key.clone(),
            };
            fields.insert(key.clone(), self.value(property, &name, depth + 1));
        }
    }

    fn list(&mut self, schema: &Value, name: &str, depth: usize) -> Value {
        if self.op == "set_stutter_pattern" && depth == 1 && !self.wrong() {
            return self.curve();
        }
        if let Some(items) = schema["prefixItems"].as_array() {
            return items
                .iter()
                .map(|item| self.value(item, name, depth + 1))
                .collect();
        }
        let count = match self.random.below(12) {
            _ if schema["maxItems"].is_u64() && !self.wrong() => 2,
            0 => 0,
            1 => 40,
            _ => 1 + self.random.below(4),
        };
        let made: Vec<Value> = (0..count)
            .map(|_| self.value(&schema["items"], name, depth + 1))
            .collect();
        let mut list = Value::Array(made);
        // The first number of a pair on a note's curve is a time.
        let curve = ["bend", "pressure", "timbre"].contains(&name);
        if curve
            && schema["maxItems"].is_u64()
            && let Some(first) = list.get_mut(0)
        {
            *first = json!(self.random.below(48));
        }
        // Lists of times mostly rise, as a client would send them.
        let is_pair = schema["maxItems"].is_u64();
        let of_times = curve || ["rhythm", "starts_secs", "points"].contains(&name);
        if of_times && !is_pair && self.random.below(5) > 0 {
            sort(&mut list);
        }
        list
    }

    /// A drawn stutter or slackline curve.
    fn curve(&mut self) -> Value {
        let tension = self.random.flag();
        [0.0, 0.5, 1.0]
            .iter()
            .map(|time| {
                let mut point = vec![json!(time), self.number("value")];
                if tension && *time > 0.0 {
                    point.push(self.number("value"));
                }
                Value::Array(point)
            })
            .collect()
    }

    fn one_of(&mut self, ids: &[u64]) -> Value {
        if ids.is_empty() || self.wrong() {
            return json!(NO_ID);
        }
        json!(ids[self.random.below(ids.len())])
    }

    /// Channels or effects that the command is made for, mostly.
    fn fitting(&mut self, all: &[(u64, String)]) -> Value {
        let wanted = wanted_by(&self.op);
        let fits: Vec<u64> = all
            .iter()
            .filter(|(_, processor)| wanted.is_empty() || wanted.contains(&processor.as_str()))
            .map(|(id, _)| *id)
            .collect();
        let id = if fits.is_empty() || self.random.below(12) == 0 {
            let any: Vec<u64> = all.iter().map(|(id, _)| *id).collect();
            self.one_of(&any)
        } else {
            self.one_of(&fits)
        };
        let held = all.iter().find(|(held, _)| id == json!(held));
        self.holder = held
            .map(|(_, processor)| processor.clone())
            .unwrap_or_default();
        id
    }

    fn whole(&mut self, schema: &Value, name: &str) -> Value {
        let op = self.op.clone();
        let in_playlist = ["playlist", "clip", "launch", "automation"]
            .iter()
            .any(|part| op.contains(part));
        match name {
            "channel" | "children" | "layer_children" => {
                let all = std::mem::take(&mut self.facts.channels);
                let id = self.fitting(&all);
                self.facts.channels = all;
                return id;
            }
            "slot" => {
                let all = std::mem::take(&mut self.facts.effects);
                let id = self.fitting(&all);
                self.facts.effects = all;
                return id;
            }
            "pattern" if op != "set_stutter_pattern" => {
                let ids = self.facts.patterns.clone();
                return self.one_of(&ids);
            }
            "track" if in_playlist => {
                let ids = self.facts.tracks.clone();
                return self.one_of(&ids);
            }
            "track" | "mixer_track" | "route_to" | "note_target" | "source" => {
                return json!(self.random.below(36));
            }
            "pattern" => return json!(1 + self.random.below(12)),
            "group" if op == "select_take" => return json!(1 + self.random.below(3)),
            "take" => return json!(self.random.below(3)),
            "node" | "from" | "to" if op == "edit_chain" => return json!(self.random.below(4)),
            "macro" => return json!(1 + self.random.below(8)),
            "to" => return json!(self.random.below(5)),
            "clip" | "clips" => {
                let audio = op.starts_with("set_audio_clip") && self.random.below(12) > 0;
                let ids: Vec<u64> = self
                    .facts
                    .clips
                    .iter()
                    .filter(|(_, plays)| *plays || !audio)
                    .map(|(id, _)| *id)
                    .collect();
                return self.one_of(&ids);
            }
            "ids" => {
                let ids = self.facts.notes.clone();
                return self.one_of(&ids);
            }
            "automation" => {
                let ids = self.facts.automation.clone();
                return self.one_of(&ids);
            }
            "controller" => {
                let peak = op.contains("_peak_");
                let any = self.random.below(12) == 0;
                let ids: Vec<u64> = self
                    .facts
                    .controllers
                    .iter()
                    .filter(|(_, is_peak)| any || *is_peak == peak)
                    .map(|(id, _)| *id)
                    .collect();
                return self.one_of(&ids);
            }
            "marker" => {
                let ids = self.facts.markers.clone();
                return self.one_of(&ids);
            }
            "sample" => {
                let ids = self.facts.samples.clone();
                return self.one_of(&ids);
            }
            _ => {}
        }
        if self.wrong() {
            return self.border(schema);
        }
        let is_time = [
            "start", "end", "length", "time", "at", "grid", "step", "fade_in", "fade_out",
            "offset", "lengths", "rhythm", "timing", "points", "bend", "pressure", "timbre",
        ]
        .contains(&name);
        if is_time && !(op == "fill_steps") {
            if self.random.below(40) == 0 {
                return json!(self.random.pick(&FAR_TICKS));
            }
            return json!(self.random.pick(&TICKS));
        }
        if name.contains("key") {
            return json!(self.random.below(129));
        }
        if name == "cc" {
            return json!(self.random.pick(&[7_u8, 7, 1, 36, 127, 128]));
        }
        if let (Some(low @ 0..), Some(high)) =
            (schema["minimum"].as_i64(), schema["maximum"].as_i64())
        {
            let step = i64::try_from(self.random.below(12)).unwrap_or(0);
            return json!((low + step).min(high));
        }
        let small = i64::try_from(self.random.below(17)).unwrap_or(0);
        let signed = schema["format"]
            .as_str()
            .is_some_and(|format| format.starts_with("int"));
        json!(if signed { small - 8 } else { small })
    }

    /// The largest or smallest number the type holds.
    fn border(&mut self, schema: &Value) -> Value {
        let (low, high) = match schema["format"].as_str().unwrap_or_default() {
            "uint8" => (0, u64::from(u8::MAX)),
            "uint16" => (0, u64::from(u16::MAX)),
            "uint32" => (0, u64::from(u32::MAX)),
            "int8" => (i64::from(i8::MIN), 127),
            "int16" => (i64::from(i16::MIN), 32_767),
            "int32" => (i64::from(i32::MIN), 2_147_483_647),
            "int64" => (i64::MIN, 9_223_372_036_854_775_807),
            _ => (0, u64::MAX),
        };
        if self.random.flag() {
            json!(high)
        } else {
            json!(low)
        }
    }

    fn number(&mut self, name: &str) -> Value {
        if name == "bpm" || name == "source_bpm" {
            return json!(
                self.random
                    .pick(&[60.0, 120.0, 174.5, 5.0, 10.0, 522.0, 999.0, 1_000.0, 0.0])
            );
        }
        if name == "ranges_secs" {
            return json!(
                self.random
                    .pick(&[0.0, 0.1, 0.25, 0.5, 0.75, 1.0, 1.000_001, 2.0])
            );
        }
        if ["min_length_ms", "slide_ms", "attack_ms", "release_ms"].contains(&name) {
            return json!(
                self.random
                    .pick(&[0.0, 1.0, 20.0, 60.0, 400.0, 5_000.0, 90_000.0])
            );
        }
        if self.random.below(12) == 0 {
            json!(self.random.pick(&ANY))
        } else {
            json!(self.random.pick(&UNIT))
        }
    }

    fn text(&mut self, name: &str) -> Value {
        let files = self.files;
        let from = |random: &mut Random, list: &[String]| json!(list[random.below(list.len())]);
        match (self.op.as_str(), name) {
            ("import_midi", "path") => from(&mut self.random, &files.songs),
            ("load_preset" | "add_instrument_channel", "path") => {
                from(&mut self.random, &files.presets)
            }
            ("set_channel", "path") => from(&mut self.random, &files.patches),
            ("set_channel", "file") => from(&mut self.random, &files.tables),
            (_, "path" | "sample" | "file") => from(&mut self.random, &files.sounds),
            (_, "processor") => json!(self.random.pick(&PROCESSORS)),
            (_, "id" | "preset") => {
                let loading = self.op == "load_preset" && self.random.below(8) > 0;
                let ids: Vec<String> = factory_entries()
                    .filter(|entry| !loading || entry.processor == self.holder)
                    .map(|entry| entry.id())
                    .collect();
                if ids.is_empty() || self.wrong() {
                    return json!("Nope");
                }
                json!(ids[self.random.below(ids.len())])
            }
            ("set_channel", "name") if self.random.flag() => {
                json!(self.random.pick(&ATLAS_BUILTIN_PATCHES))
            }
            (_, "expression") => json!(self.random.pick(&FORMULAS)),
            (_, "color") => json!(self.random.pick(&["#1a2b3c", "#FF8800"])),
            (_, "group") => json!(self.random.pick(&["Drums", "Drums", "Bass", " ", ""])),
            _ if self.random.below(60) == 0 => json!("x".repeat(300)),
            _ => json!(self.random.pick(&TEXTS)),
        }
    }
}

/// The processors that a command is made for, empty when any will do.
fn wanted_by(op: &str) -> &'static [&'static str] {
    match op {
        "load_slicer_loop" | "dump_slices" | "chop_pattern" => &["openstudio.slicer"],
        "load_drum_pad" => &["openstudio.pads"],
        "load_grain_sample" => &["openstudio.grain", "openstudio.filament"],
        "set_effect_impulse" => &["openstudio.convolver"],
        "set_stutter_pattern" => &["openstudio.stutter", "openstudio.slackline"],
        "edit_chain" => &["openstudio.weave", "openstudio.weave_synth"],
        "set_plugin_sandbox" => &["clap:com.example.synth", "vst3:com.example.verb"],
        _ => &[],
    }
}

fn op_of(option: &Value) -> &str {
    option["properties"]["op"]["const"]
        .as_str()
        .unwrap_or_default()
}

fn sort(list: &mut Value) {
    let time = |item: &Value| {
        match item {
            Value::Object(fields) => fields["time"].as_f64(),
            Value::Array(pair) => pair.first().and_then(Value::as_f64),
            _ => item.as_f64(),
        }
        .unwrap_or(0.0)
    };
    if let Value::Array(items) = list
        && items
            .iter()
            .any(|item| item.get(0).is_none_or(Value::is_u64))
    {
        items.sort_by(|a, b| time(a).total_cmp(&time(b)));
        items.dedup_by(|a, b| time(a) == time(b));
    }
}
