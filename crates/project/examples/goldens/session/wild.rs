//! Stories of random requests with fixed seeds: chops, audio to notes, audio edits and pitch edits.
//! A few of the settings of each are wrong on purpose.

use std::error::Error;

use serde_json::{Map, Value, json};

use super::Teller;
use crate::random::Random;

type Told = Result<(), Box<dyn Error>>;

const SOUNDS: [&str; 6] = ["voice", "loop", "clicks", "tone", "silent", "voice"];
const CHOPS: usize = 160;
const NOTES: usize = 120;
const EDITS: usize = 240;
const PITCH_EDITS: usize = 90;
/// One in this many settings is refused.
const WRONG: usize = 30;
/// Undo steps are taken back once the project holds this many clips or channels.
const CROWD: usize = 24;

struct Wild<'a> {
    random: Random,
    teller: &'a mut Teller,
}

impl Wild<'_> {
    fn number(&mut self, choices: &[f64]) -> Value {
        json!(self.random.pick(choices))
    }

    /// One of `right`, or now and then one of `wrong`.
    fn mostly<T: Copy + serde::Serialize>(&mut self, right: &[T], wrong: &[T]) -> Value {
        let choices = if self.random.below(WRONG) == 0 {
            wrong
        } else {
            right
        };
        json!(self.random.pick(choices))
    }

    /// Adds a field half of the time.
    fn maybe(
        &mut self,
        fields: &mut Map<String, Value>,
        name: &str,
        make: impl Fn(&mut Self) -> Value,
    ) {
        if self.random.flag() {
            let value = make(self);
            fields.insert(name.into(), value);
        }
    }

    fn sound(&mut self) -> String {
        if self.random.below(25) == 0 {
            return self
                .random
                .pick(&["@@/broken.wav", "@@/none.wav", "voice.wav"])
                .into();
        }
        format!("@@/{}.wav", self.random.pick(&SOUNDS))
    }

    /// A file, an audio clip or a channel.
    fn source(&mut self) -> Value {
        let clips: Vec<Value> = self
            .teller
            .project()
            .playlist
            .clips
            .iter()
            .map(|clip| json!(clip.id))
            .collect();
        let channels: Vec<Value> = self
            .teller
            .project()
            .channels
            .iter()
            .map(|channel| json!(channel.id))
            .collect();
        match self.random.below(6) {
            0 | 1 if !clips.is_empty() => {
                json!({"from": "clip", "clip": clips[self.random.below(clips.len())]})
            }
            2 => json!({"from": "channel", "channel": channels[self.random.below(channels.len())]}),
            _ => json!({"from": "file", "path": self.sound()}),
        }
    }

    fn slicing(&mut self) -> Value {
        let mut fields = Map::new();
        let mode = self
            .random
            .pick(&["onsets", "syllables", "grid", "beats", "markers", "ranges"]);
        fields.insert("mode".into(), json!(mode));
        match mode {
            "onsets" | "syllables" => {
                self.maybe(&mut fields, "sensitivity", |wild| {
                    wild.mostly(&[0.0, 0.3, 0.5, 0.8, 1.0], &[1.5])
                });
                self.maybe(&mut fields, "min_length_ms", |wild| {
                    wild.mostly(&[20.0, 60.0, 400.0], &[0.0, -1.0])
                });
            }
            "grid" => {
                fields.insert(
                    "slices".into(),
                    self.mostly(&[1, 2, 4, 7, 16, 64], &[0, 999]),
                );
            }
            "beats" => {
                fields.insert("beats".into(), self.mostly(&[0.25, 0.5, 1.0, 2.0], &[0.0]));
                self.maybe(&mut fields, "bpm", |wild| {
                    wild.mostly(&[60.0, 120.0, 174.5], &[0.0])
                });
            }
            "markers" => {
                fields.insert(
                    "starts_secs".into(),
                    self.random.pick(&[0, 1, 2]).pipe(|index| {
                        [
                            json!([0.0, 0.25, 0.5]),
                            json!([0.02, 0.05]),
                            json!([0.5, 0.2, 90.0]),
                        ][index]
                            .clone()
                    }),
                );
            }
            _ => {
                fields.insert(
                    "ranges_secs".into(),
                    self.random.pick(&[0, 1, 2]).pipe(|index| {
                        [
                            json!([[0.0, 0.05], [0.02, 0.08]]),
                            json!([[0.1, 0.8], [1.7, 2.6]]),
                            json!([[0.4, 0.1]]),
                        ][index]
                            .clone()
                    }),
                );
            }
        }
        Value::Object(fields)
    }

    fn channel_of(&mut self) -> Value {
        if self.random.below(12) == 0 {
            return json!(9_999);
        }
        let ids: Vec<Value> = self
            .teller
            .project()
            .channels
            .iter()
            .map(|channel| json!(channel.id))
            .collect();
        ids[self.random.below(ids.len())].clone()
    }

    /// A range of frames, mostly inside one second.
    fn range(&mut self) -> Value {
        let start = self.random.pick(&[0, 7, 500, 2_000, 20_000]);
        let length = self.random.pick(&[100, 1_000, 2_500, 24_000, 24_000]);
        json!({"start": start, "end": start + length})
    }

    fn edit(&mut self) -> Value {
        let op = self.random.pick(&[
            "cut",
            "copy",
            "paste",
            "delete",
            "trim",
            "silence",
            "normalize",
            "remove_dc",
            "crossfade_loop",
            "learn_noise",
            "reduce_noise",
            "reverse",
            "fade_in",
            "fade_out",
            "gain",
            "insert_silence",
            "isolate",
        ]);
        let mut fields = Map::new();
        fields.insert("op".into(), json!(op));
        let needs_range = [
            "cut",
            "copy",
            "delete",
            "trim",
            "learn_noise",
            "fade_in",
            "fade_out",
        ]
        .contains(&op);
        if needs_range {
            let range = self.range();
            fields.insert("range".into(), range);
        } else if !["paste", "insert_silence"].contains(&op) {
            self.maybe(&mut fields, "range", Self::range);
        }
        match op {
            "paste" | "insert_silence" => {
                fields.insert("at".into(), self.mostly(&[0, 1_000, 4_800], &[900_000]));
                if op == "insert_silence" {
                    fields.insert(
                        "frames".into(),
                        json!(self.random.pick(&[0, 10, 999, 48_000])),
                    );
                }
            }
            "normalize" => {
                self.maybe(&mut fields, "peak_db", |wild| {
                    wild.number(&[-1.0, 0.0, -12.5])
                });
                self.maybe(&mut fields, "lufs", |wild| wild.number(&[-14.0, -23.0]));
            }
            "crossfade_loop" => {
                fields.insert("fade".into(), self.mostly(&[64, 1_000], &[0, 40_000]));
            }
            "reduce_noise" => self.maybe(&mut fields, "amount", |wild| {
                wild.mostly(&[0.0, 0.7, 1.0], &[2.0])
            }),
            "fade_in" | "fade_out" => self.maybe(&mut fields, "curve", |wild| {
                json!(wild.random.pick(&[
                    "linear",
                    "equal_power",
                    "exponential",
                    "logarithmic",
                    "s_curve"
                ]))
            }),
            "gain" => {
                fields.insert("db".into(), self.number(&[-6.0, 0.0, 3.5, 200.0]));
            }
            "isolate" => {
                fields.insert(
                    "part".into(),
                    json!(self.random.pick(&["harmonic", "percussive", "mid", "side"])),
                );
            }
            _ => {}
        }
        Value::Object(fields)
    }

    fn pitch_edit(&mut self) -> Value {
        let mut fields = Map::new();
        if self.random.below(8) > 0 {
            fields.insert("note".into(), self.mostly(&[0, 0, 1, 2], &[3, 40]));
        }
        match self.random.below(8) {
            0 => {
                fields.insert("join".into(), json!(true));
            }
            1 => {
                fields.insert("reset".into(), json!(true));
            }
            2 => {
                fields.insert("split_at".into(), self.number(&[0.4, 1.1, 2.2, 9.0]));
            }
            _ => {
                self.maybe(&mut fields, "semitones", |wild| {
                    wild.mostly(&[-3.0, 1.5, 12.0], &[60.0])
                });
                self.maybe(&mut fields, "correction", |wild| {
                    wild.mostly(&[0.0, 0.8, 1.0], &[1.5])
                });
                self.maybe(&mut fields, "drift", |wild| wild.number(&[0.0, 0.5, 2.0]));
                self.maybe(&mut fields, "vibrato", |wild| wild.number(&[0.0, 1.5]));
                self.maybe(&mut fields, "formant", |wild| wild.number(&[-2.0, 3.0]));
                self.maybe(&mut fields, "gain_db", |wild| {
                    wild.mostly(&[-6.0, 2.0], &[99.0])
                });
                if self.random.below(5) == 0 {
                    fields.insert("key".into(), self.number(&[57.0, 60.5]));
                }
                if self.random.below(5) == 0 {
                    fields.insert("start".into(), self.number(&[0.05, 0.9, 1.75]));
                    fields.insert("end".into(), self.number(&[0.7, 1.35, 2.9]));
                }
            }
        }
        Value::Object(fields)
    }

    /// Sends the request, and takes it back when the project gets crowded.
    fn send(&mut self, op: &str, mut fields: Map<String, Value>) -> Told {
        fields.insert("op".into(), json!(op));
        self.teller.attempt(Value::Object(fields))?;
        let project = self.teller.project();
        if project.channels.len() + project.playlist.clips.len() + project.patterns.len() > CROWD {
            self.teller.session(json!({"op": "undo"}))?;
        }
        Ok(())
    }
}

/// Calls a function on a value, so that a choice reads from left to right.
trait Pipe: Sized {
    fn pipe<T>(self, next: impl FnOnce(Self) -> T) -> T {
        next(self)
    }
}

impl Pipe for usize {}

/// A saved project at 120 BPM with an audio clip of a voice and of a loop.
fn wild(teller: &mut Teller, seed: u64) -> Result<Wild<'_>, Box<dyn Error>> {
    teller.command(json!({"op": "set_tempo", "bpm": 120.0}))?;
    let tracks: Vec<Value> = teller
        .project()
        .playlist
        .tracks
        .iter()
        .map(|track| json!(track.id))
        .collect();
    for (index, sound) in ["voice", "loop"].iter().enumerate() {
        teller.command(json!({"op": "place_audio_clip", "track": tracks[index],
            "sample": format!("@@/{sound}.wav"), "start": index * 96}))?;
    }
    teller.session(json!({"op": "save", "path": "@@/wild.osp"}))?;
    Ok(Wild {
        random: Random::new(seed),
        teller,
    })
}

pub(super) fn chops(teller: &mut Teller) -> Told {
    let mut wild = wild(teller, 0x51f0_77aa_1c3d_9e25)?;
    for _ in 0..CHOPS {
        let mut fields = Map::new();
        fields.insert("source".into(), wild.source());
        wild.maybe(&mut fields, "slicing", Wild::slicing);
        if wild.random.below(3) == 0 {
            wild.send("analyze_audio", fields)?;
            continue;
        }
        wild.maybe(&mut fields, "name", |wild| {
            json!(wild.random.pick(&["Chopped", " ", "x"]))
        });
        wild.maybe(&mut fields, "mixer_track", |wild| {
            wild.mostly(&[0, 4, 9], &[9_999])
        });
        wild.maybe(&mut fields, "keys", |wild| {
            json!(wild.random.pick(&["chromatic", "pitch"]))
        });
        wild.maybe(&mut fields, "keep_formants", |wild| {
            json!(wild.random.flag())
        });
        if wild.random.below(4) == 0 {
            fields.insert("channel".into(), wild.channel_of());
        }
        if wild.random.below(3) == 0 {
            fields.insert("slices".into(), json!([{"slice": wild.random.below(3), "reverse": true, "semitones": 3.0,
                "gain": wild.mostly(&[0.5, 1.0], &[9.0])}, {"fade_in_ms": 2.0, "stretch": wild.mostly(&[0.5, 1.5], &[0.0])}]));
        }
        wild.send("chop_audio", fields)?;
    }
    Ok(())
}

pub(super) fn notes(teller: &mut Teller) -> Told {
    let mut wild = wild(teller, 0x0b3e_9c41_72d5_f817)?;
    for _ in 0..NOTES {
        let mut fields = Map::new();
        fields.insert("source".into(), wild.source());
        fields.insert(
            "mode".into(),
            json!(wild.random.pick(&["melodic", "chords", "drums"])),
        );
        wild.maybe(&mut fields, "replace", |wild| json!(wild.random.flag()));
        wild.maybe(&mut fields, "grid", |wild| wild.mostly(&[1, 24, 48], &[0]));
        wild.maybe(&mut fields, "min_note_ms", |wild| {
            wild.mostly(&[40.0, 200.0], &[0.0, -5.0])
        });
        wild.maybe(&mut fields, "bends", |wild| json!(wild.random.flag()));
        wild.maybe(&mut fields, "voices", |wild| wild.mostly(&[1, 3, 8], &[0]));
        wild.maybe(&mut fields, "sensitivity", |wild| {
            wild.mostly(&[0.0, 0.4, 0.9, 1.0], &[1.1])
        });
        wild.maybe(&mut fields, "scale", |wild| {
            json!(wild.random.pick(&["major", "minor"]))
        });
        wild.maybe(&mut fields, "root", |wild| {
            wild.mostly(&[0, 7, 11], &[60, 130])
        });
        if wild.random.below(3) == 0 {
            fields.insert("channel".into(), wild.channel_of());
        }
        if wild.random.below(3) == 0 {
            let pattern = json!(wild.teller.project().patterns[0].id);
            fields.insert("pattern".into(), pattern);
        }
        if wild.random.below(3) == 0 {
            fields.insert(
                "kick".into(),
                json!({"channel": wild.channel_of(), "key": wild.mostly(&[36, 60], &[128])}),
            );
        }
        wild.send("audio_to_midi", fields)?;
    }
    Ok(())
}

pub(super) fn edits(teller: &mut Teller) -> Told {
    let mut wild = wild(teller, 0x6d2b_13f5_8a90_c47d)?;
    let tracks: Vec<Value> = wild
        .teller
        .project()
        .playlist
        .tracks
        .iter()
        .map(|track| json!(track.id))
        .collect();
    for index in 0..EDITS {
        let mut fields = Map::new();
        let ops: Vec<Value> = (0..wild.random.pick(&[1, 1, 2, 3]))
            .map(|_| wild.edit())
            .collect();
        fields.insert("ops".into(), json!(ops));
        let sound = wild.sound();
        let with_source = wild.random.below(25) > 0;
        if with_source {
            fields.insert("source".into(), json!(sound));
        }
        if wild.random.below(15) > 0 {
            fields.insert("output".into(), json!(format!("@@/edited {index}.wav")));
        }
        wild.maybe(&mut fields, "snap", |wild| json!(wild.random.flag()));
        match wild.random.below(6) {
            0 => {
                fields.insert(
                    "place".into(),
                    json!({"track": tracks[index % 5], "start": index * 24}),
                );
            }
            1 => {
                let clips: Vec<Value> = wild
                    .teller
                    .project()
                    .playlist
                    .clips
                    .iter()
                    .map(|clip| json!(clip.id))
                    .collect();
                fields.insert(
                    "replace".into(),
                    json!({"clip": clips[wild.random.below(clips.len())]}),
                );
            }
            2 => {
                fields.insert("replace".into(), json!({"channel": wild.channel_of()}));
            }
            _ => {}
        }
        wild.send("edit_audio_file", fields)?;
    }
    Ok(())
}

pub(super) fn pitch(teller: &mut Teller) -> Told {
    let mut wild = wild(teller, 0x3c86_ef0d_b912_5a4b)?;
    for _ in 0..PITCH_EDITS {
        let mut fields = Map::new();
        let op = wild.random.pick(&["detect", "render", "render", "to_midi"]);
        let mut spec = Map::new();
        spec.insert("op".into(), json!(op));
        let clips: Vec<Value> = wild
            .teller
            .project()
            .playlist
            .clips
            .iter()
            .map(|clip| json!(clip.id))
            .collect();
        match wild.random.below(24) {
            0 => {}
            1..=14 => {
                spec.insert("clip".into(), clips[0].clone());
            }
            15..=17 => {
                spec.insert("clip".into(), clips[wild.random.below(clips.len())].clone());
            }
            _ => {
                spec.insert("source".into(), json!(wild.sound()));
            }
        }
        wild.maybe(&mut spec, "root", |wild| wild.mostly(&[0, 5, 11], &[12]));
        wild.maybe(&mut spec, "scale", |wild| {
            json!(wild.random.pick(&["major", "minor"]))
        });
        wild.maybe(&mut spec, "correction", |wild| {
            wild.mostly(&[0.0, 0.5, 1.0], &[2.0])
        });
        wild.maybe(&mut spec, "transition_ms", |wild| {
            wild.mostly(&[0.0, 60.0], &[-1.0])
        });
        let edits: Vec<Value> = (0..wild.random.pick(&[0, 1, 1, 2]))
            .map(|_| wild.pitch_edit())
            .collect();
        spec.insert("edits".into(), json!(edits));
        wild.maybe(&mut spec, "name", |wild| {
            json!(wild.random.pick(&["Tuned", " "]))
        });
        fields.insert("spec".into(), Value::Object(spec));
        wild.send("edit_pitch", fields)?;
    }
    Ok(())
}
