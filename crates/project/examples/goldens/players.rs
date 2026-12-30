//! What instruments that play audio files need besides parameters: a file to play, keys that play
//! something, and settings that can be heard.

use std::error::Error;
use std::path::Path;

use studio_media::decode_file;
use studio_plugin::builtin::{
    ATLAS_BUILTIN_PATCHES, ATLAS_ID, AtlasPatch, AtlasState, BELLWOOD_ID, DRAWBAR_ID, DRUMS_ID,
    FM_ID, GRAIN_ID, GRAINHAZE_ID, HEXFM_ID, KICK_ID, PADS_ID, PRISM_ID, SAMPLER_ID, SLACKLINE_ID,
    SLICER_ID, STACK_ID, STEPBASS_ID, STRAND_ID, SliceKey, SlicerLoop, THUMP_ID, TINES_ID,
    TRIOSC_ID, WAVETABLE_ID, XENOLOGY_ID, set_wavetable,
};
use studio_plugin::{ParamDescriptor, ParamKind, ProcessorState};

/// The loop the slicer plays, inside the packs folder.
const LOOP: &str = "../../assets/packs/Loops/Break - 140 BPM.wav";
const SLICES: u64 = 16;
/// The base key that puts every key of the performance on a slice.
const LOW_BASE_KEY: f64 = 36.0;
/// The keys the performance plays.
const PLAYED_KEYS: [f64; 6] = [48.0, 55.0, 64.0, 60.0, 67.0, 36.0];
/// Ends of the names of parameters that silence a player at one end of their range. The last is
/// the foot mark of the drawbars.
const SILENCING: [&str; 6] = ["Gain", "Level", "Attack", "Start Offset", "Freeze", "'"];
/// Synths and grain players that are given no state, most of them silent at their lowest and highest
/// settings.
const FAINT: [&str; 14] = [
    BELLWOOD_ID,
    DRAWBAR_ID,
    FM_ID,
    GRAIN_ID,
    GRAINHAZE_ID,
    HEXFM_ID,
    STEPBASS_ID,
    STRAND_ID,
    THUMP_ID,
    TINES_ID,
    TRIOSC_ID,
    STACK_ID,
    WAVETABLE_ID,
    XENOLOGY_ID,
];

/// Synths whose usual cases leave most of their choices alone, and their cases that turn every choice.
const CHOOSY: [&str; 2] = [STACK_ID, XENOLOGY_ID];
const TURNS: [&str; 10] = [
    "choices-0",
    "choices-1",
    "choices-2",
    "choices-3",
    "choices-4",
    "choices-5",
    "choices-6",
    "choices-7",
    "choices-8",
    "choices-9",
];
/// The amount of a modulation or of a send in those cases.
const TURN_AMOUNT: f64 = 0.3;

/// The sampled patch of an Atlas case.
const ATLAS_SFZ: &str = "../../daw/parity/atlas.sfz";

/// The wavetable file of Prism and Wavetable: frames, and channels that differ.
const TABLE_FILE: &str = "../../target/goldens";
const TABLE_NAME: &str = "four-channels.wav";
const TABLE_CHANNELS: u16 = 4;
const TABLE_SAMPLES: u32 = 3 * 2_048;

/// Curves drawn into the first and eighth slot of Slackline's two envelopes, with bends, a jump and
/// a hold. The first plays before any key, the eighth on the second key of the performance.
const DRAWN: &str = r#"{"version":1,"time":{"0":[[0.0,1.0,0.4],[0.3,0.4,0.0],[0.3,0.9,-0.6],[1.0,0.5,0.0]],"7":[[0.0,0.7,-1.0],[0.45,0.1,0.0],[0.6,0.1,0.25],[1.0,1.0,0.0]]},"volume":{"0":[[0.1,0.2,0.7],[0.5,1.0,0.0],[0.5,0.3,-0.3],[1.0,0.8,0.0]],"7":[[0.0,1.0,-0.5],[0.25,0.0,0.0],[0.7,0.6,0.5],[0.9,1.0,0.0]]}}"#;
/// Half a bar in the length list, which passes within the second a case lasts.
const DRAWN_PARAMS: [(&str, f64); 6] = [
    ("Length", 0.0),
    ("Trigger", 1.0),
    ("Time key", 48.0),
    ("Volume key", 48.0),
    ("Hold", 1.0),
    ("Velocity mix", 0.5),
];

/// A case: its name, parameter values by id, and the saved state besides them.
pub type PlayerCase = (&'static str, Vec<(u32, f64)>, String);

/// The state a file player is given in every case. The slicer has no loop of its own; the others
/// come with files from the packs.
pub fn blob(id: &str) -> Result<String, Box<dyn Error>> {
    if id != SLICER_ID {
        return Ok(String::new());
    }
    let mut cut = chromatic()?;
    // Every key within reach of any base key, some of them repitched.
    cut.keys = (i8::MIN..=i8::MAX)
        .map(|offset| SliceKey {
            offset,
            slice: offset.rem_euclid(SLICES as i8) as u8,
            cents: i32::from(offset.rem_euclid(5)) * 50 - 100,
        })
        .collect();
    Ok(text(&cut))
}

/// The loop in equal slices on consecutive keys.
fn chromatic() -> Result<SlicerLoop, Box<dyn Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(LOOP)
        .canonicalize()?;
    let audio = decode_file(&path, 0)?;
    let frames = audio.frames as u64;
    let starts: Vec<u64> = (0..SLICES).map(|slice| slice * frames / SLICES).collect();
    Ok(SlicerLoop::new(&path, audio.sample_rate, frames, &starts))
}

fn text(cut: &SlicerLoop) -> String {
    String::from_utf8_lossy(&cut.blob().0).into_owned()
}

/// Atlas with four built-in patches in each of the `TURNS`, and with an SFZ file on two layers.
fn atlas_cases(params: &[ParamDescriptor]) -> Result<Vec<PlayerCase>, Box<dyn Error>> {
    let text = |state: AtlasState| String::from_utf8_lossy(&state.to_blob().0).into_owned();
    let mut cases = Vec::new();
    for (turn, name) in TURNS.iter().enumerate() {
        let mut state = AtlasState::default();
        for (layer, slot) in state.layers.iter_mut().enumerate() {
            let patch = ATLAS_BUILTIN_PATCHES[(turn + layer * 3) % ATLAS_BUILTIN_PATCHES.len()];
            *slot = Some(AtlasPatch::Builtin {
                name: patch.to_owned(),
            });
        }
        let settings = params.iter().filter_map(|param| turned(param, turn));
        let spread = params.iter().filter_map(|param| {
            let value = match &*param.name {
                "Glide" => 60.0,
                "Layer 1 Pan" => -0.4,
                "Layer 2 Transpose" => 12.0,
                "Layer 3 Tune" => 9.0,
                "Layer 4 Key Low" => 55.0,
                "Layer 4 Key High" => 65.0,
                name if name.ends_with("Cutoff") => 1_800.0,
                name if name.ends_with("Resonance") => 0.6,
                name if name.ends_with("Sustain") => 0.5,
                _ => return None,
            };
            Some((param.id.0, value))
        });
        cases.push((*name, settings.chain(spread).collect(), text(state)));
    }
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(ATLAS_SFZ)
        .canonicalize()?;
    let mut state = AtlasState::default();
    for layer in [0, 2] {
        state.layers[layer] = Some(AtlasPatch::File {
            path: path.clone(),
            preset: 0,
        });
    }
    let transpose = params
        .iter()
        .find(|param| param.name == "Layer 3 Transpose")
        .ok_or("Atlas has no transpose")?;
    cases.push(("sampled", vec![(transpose.id.0, 7.0)], text(state)));
    Ok(cases)
}

/// Prism or Wavetable with a file of more than two channels on both oscillators.
fn imported_case(id: &str) -> Result<PlayerCase, Box<dyn Error>> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join(TABLE_FILE);
    std::fs::create_dir_all(&folder)?;
    let path = folder.canonicalize()?.join(TABLE_NAME);
    let mut file = hound::WavWriter::create(
        &path,
        hound::WavSpec {
            channels: TABLE_CHANNELS,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        },
    )?;
    for n in 0..TABLE_SAMPLES {
        // Ramps of 1 to 4 teeth a frame, each frame quieter in one channel and louder in another.
        let frame = (n / 2_048) as i32;
        for channel in 0..i32::from(TABLE_CHANNELS) {
            let tooth = (n as i32 % 2_048) * 32 * (channel + 1) % 65_536 - 32_768;
            file.write_sample((tooth / (1 + (channel + frame) % 4)) as i16)?;
        }
    }
    file.finalize()?;
    let mut state = ProcessorState::default();
    set_wavetable(
        id,
        &mut state,
        None,
        Some(path.to_string_lossy().into_owned()),
    )?;
    let values = state.params.iter().map(|param| (param.id.0, param.value));
    let blob = String::from_utf8_lossy(&state.blob.0).into_owned();
    Ok(("imported", values.collect(), blob))
}

/// Cases besides the usual ones, whose lowest and highest settings leave most of these processors
/// silent.
pub fn cases(id: &str, params: &[ParamDescriptor]) -> Result<Vec<PlayerCase>, Box<dyn Error>> {
    if id == ATLAS_ID {
        return atlas_cases(params);
    }
    if id == PRISM_ID {
        return Ok(vec![imported_case(id)?]);
    }
    if id == SLACKLINE_ID {
        let set = |fields: &[(&str, f64)]| -> Vec<(u32, f64)> {
            let named = |name: &str| fields.iter().find(|(field, _)| *field == name);
            params
                .iter()
                .filter_map(|param| Some((param.id.0, named(&param.name)?.1)))
                .collect()
        };
        return Ok(vec![
            ("drawn", set(&DRAWN_PARAMS[..2]), DRAWN.to_owned()),
            ("keys", set(&DRAWN_PARAMS), DRAWN.to_owned()),
        ]);
    }
    if ![SAMPLER_ID, PADS_ID, SLICER_ID].contains(&id) && !FAINT.contains(&id) {
        return Ok(Vec::new());
    }
    let state = blob(id)?;
    let heard = |value: &dyn Fn(&ParamDescriptor) -> f64| -> Vec<(u32, f64)> {
        let mut keys = PLAYED_KEYS.iter().cycle();
        params
            .iter()
            .filter(|param| !SILENCING.iter().any(|end| param.name.ends_with(end)))
            .map(|param| {
                let is_pad_key = id == PADS_ID && param.name.ends_with("Key");
                let key = is_pad_key.then(|| keys.next()).flatten();
                (param.id.0, key.copied().unwrap_or_else(|| value(param)))
            })
            .collect()
    };
    let mut cases = vec![
        ("heard", heard(&|param| param.default), state.clone()),
        ("heard-low", heard(&|param| param.min), state.clone()),
        ("heard-high", heard(&|param| param.max), state.clone()),
    ];
    if CHOOSY.contains(&id) {
        cases.extend(TURNS.iter().enumerate().map(|(turn, name)| {
            let settings = params.iter().filter_map(|param| turned(param, turn));
            (*name, settings.collect(), String::new())
        }));
    }
    if id == WAVETABLE_ID {
        cases.push(imported_case(id)?);
    }
    if id == SLICER_ID {
        let base = params
            .iter()
            .find(|param| param.name.starts_with("Base Key"));
        let base = base.ok_or("the slicer has no base key")?;
        let set = |fields: &[(&str, f64)]| -> Vec<(u32, f64)> {
            let slices = params.iter().filter_map(|param| {
                let field = fields.iter().find(|(name, _)| {
                    param.name == *name
                        || (param.name.starts_with("Slice ") && param.name.ends_with(name))
                })?;
                Some((param.id.0, field.1))
            });
            slices.chain([(base.id.0, LOW_BASE_KEY)]).collect()
        };
        let plain = text(&chromatic()?);
        cases.extend([
            ("chromatic", set(&[]), plain.clone()),
            (
                "stretched",
                set(&[(" Stretch", 1.7), (" Reverse", 1.0), ("Cut Itself", 0.0)]),
                plain.clone(),
            ),
            (
                "chopped",
                set(&[("Chop Mode", 1.0), (" Pitch", -5.0)]),
                plain,
            ),
        ]);
    }
    Ok(cases)
}

/// The setting of `param` in case `turn` of `TURNS`: each case gives a choice its next value. None
/// for one that keeps its default.
fn turned(param: &ParamDescriptor, turn: usize) -> Option<(u32, f64)> {
    let at = param.id.0 as usize + turn;
    let value = match &param.kind {
        ParamKind::Choice { labels } => (at % labels.len()) as f64,
        ParamKind::Toggle => (at % 2) as f64,
        _ if param.name.starts_with("Mod ") || param.name.ends_with("Send") => TURN_AMOUNT,
        _ => return None,
    };
    Some((param.id.0, value))
}

/// The notes of a speed run and the frames from one strike to the next.
pub struct Strikes {
    pub keys: [u8; 4],
    pub every: Option<usize>,
}

/// What a speed run plays on `id`. An instrument whose notes die away is struck again and again,
/// because it would be silent for most of the run.
pub fn strikes(id: &str) -> Strikes {
    let keys = match id {
        DRUMS_ID | PADS_ID => [36, 38, 42, 46],
        SLICER_ID => [60, 62, 64, 66],
        _ => [48, 55, 60, 64],
    };
    let dies = [
        BELLWOOD_ID,
        DRUMS_ID,
        KICK_ID,
        PADS_ID,
        SAMPLER_ID,
        SLICER_ID,
        STRAND_ID,
        THUMP_ID,
        TINES_ID,
    ]
    .contains(&id);
    Strikes {
        keys,
        every: dies.then_some(12_000),
    }
}

/// The state of a speed run. The slicer plays its four slices together.
pub fn speed_state(id: &str, params: &[ParamDescriptor]) -> Result<ProcessorState, Box<dyn Error>> {
    let mut state = ProcessorState::default();
    state.blob.0 = blob(id)?.into_bytes();
    if id == SLICER_ID {
        let cut = params.iter().find(|param| param.name == "Cut Itself");
        state.set_param(cut.ok_or("the slicer cannot cut itself")?.id, Some(0.0));
    }
    Ok(state)
}
