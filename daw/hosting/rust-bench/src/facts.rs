//! What must be the same in both languages. `daw/hosting/proof/facts.blood` prints the same lines.

use std::error::Error;

use studio_plugin::{
    Controller, Event, EventKind, ExpressionKind, NoteEvent, NoteExpressionEvent, ParamDescriptor,
    ParamId, ParamKind, ProcessBlock, Processor, TransportInfo,
};

use crate::{FRAMES, SETUP, descriptors, open};

const KEY: u8 = 69;
const NOTE_ID: Option<u32> = Some(5);
const OFFSET: u32 = 17;
const TEXTS: usize = 64;
const SCRIPT_BLOCKS: usize = 240;
const MOVED_SHARE: f64 = 0.375;
const TEMPO: f64 = 120.0;
const FNV_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x100_0000_01b3;

pub fn show(target: &str) -> Result<(), Box<dyn Error>> {
    for plugin in descriptors(target)? {
        let id = plugin.format_id.clone();
        let mut lines = vec![format!("descriptor {}", serde_json::to_string(&plugin)?)];
        let mut instance = open(plugin, None)?;
        let params = instance.controller.params().to_vec();
        lines.push(format!("params {}", serde_json::to_string(&params)?));
        for param in params.iter().take(TEXTS) {
            for value in [param.min, param.default, param.max] {
                let text = instance.controller.format_value(param.id, value);
                lines.push(format!("text {} {text}", param.id.0));
            }
        }
        lines.push(format!(
            "latency {} editor {}",
            instance.processor.latency(),
            instance.controller.has_editor()
        ));
        lines.push(format!("new-state {}", state(instance.controller.as_mut())));
        lines.push(format!("sound {}", sound(instance.processor.as_mut(), &params)));
        instance.controller.idle();
        lines.push(format!("played-state {}", state(instance.controller.as_mut())));
        for line in lines {
            println!("fact {id} {line}");
        }
    }
    Ok(())
}

fn state(controller: &mut dyn Controller) -> String {
    controller.save_blob().map_or_else(
        || "none".into(),
        |blob| blob.0.iter().map(|byte| format!("{byte:02x}")).collect(),
    )
}

fn movable(params: &[ParamDescriptor]) -> Option<(ParamId, f64)> {
    let param = params
        .iter()
        .find(|param| matches!(param.kind, ParamKind::Continuous { .. }) && param.max > param.min)?;
    Some((param.id, param.min + (param.max - param.min) * MOVED_SHARE))
}

fn note(key: u8, velocity: f32, note_id: Option<u32>, fine_pitch: f32) -> NoteEvent {
    NoteEvent {
        key,
        velocity,
        channel: 0,
        note_id,
        glide: Default::default(),
        fine_pitch,
    }
}

/// The events of block `index` of the performance: a note with everything an app can send to it.
fn script(index: usize, param: Option<(ParamId, f64)>) -> Vec<Event> {
    let held = note(KEY, 0.8, NOTE_ID, 20.0);
    let expression = |kind, value| {
        EventKind::NoteExpression(NoteExpressionEvent {
            key: KEY,
            channel: 0,
            note_id: NOTE_ID,
            kind,
            value,
        })
    };
    let kind = match (index, param) {
        (0, _) => EventKind::NoteOn(held),
        (20, _) => EventKind::PitchBend {
            channel: 0,
            value: 0.5,
        },
        (40, _) => expression(ExpressionKind::Bend, 2.0),
        (60, _) => expression(ExpressionKind::Pressure, 0.75),
        (80, _) => expression(ExpressionKind::Timbre, 0.875),
        (100, Some((id, value))) => EventKind::Param { id, value },
        (140, _) => EventKind::NoteOff(held),
        (180, _) => EventKind::NoteOn(note(KEY - 12, 0.5, None, 0.0)),
        (200, _) => EventKind::AllNotesOff,
        _ => return Vec::new(),
    };
    vec![Event {
        offset: OFFSET,
        kind,
    }]
}

/// A number made of every sample of the performance.
fn sound(processor: &mut dyn Processor, params: &[ParamDescriptor]) -> String {
    let param = movable(params);
    let input: Vec<f32> = (0..FRAMES)
        .map(|frame| ((frame % 200) as f32 - 100.0) / 400.0)
        .collect();
    let (mut left, mut right) = (vec![0.0_f32; FRAMES], vec![0.0_f32; FRAMES]);
    let (mut hash, mut audible) = (FNV_BASIS, false);
    for index in 0..SCRIPT_BLOCKS {
        processor.process(&mut ProcessBlock {
            frames: FRAMES,
            inputs: [&input, &input],
            outputs: [&mut left, &mut right],
            sidechain: None,
            events: &script(index, param),
            transport: TransportInfo {
                playing: true,
                tempo: TEMPO,
                position_beats: (index * FRAMES) as f64 / f64::from(SETUP.sample_rate) * TEMPO
                    / 60.0,
                beats_per_bar: 4,
            },
        });
        for sample in left.iter().zip(&right).flat_map(|(l, r)| [*l, *r]) {
            hash = (hash ^ u64::from(sample.to_bits())).wrapping_mul(FNV_PRIME);
            audible |= sample != 0.0;
        }
    }
    format!("{hash} {}", if audible { "audible" } else { "silent" })
}
