//! What instruments that play audio files need besides parameters: a file to play, keys that play
//! something, and settings that can be heard.

use std::error::Error;
use std::path::Path;

use studio_media::decode_file;
use studio_plugin::builtin::{
    BELLWOOD_ID, DRAWBAR_ID, DRUMS_ID, FM_ID, GRAIN_ID, GRAINHAZE_ID, HEXFM_ID, KICK_ID, PADS_ID,
    SAMPLER_ID, SLACKLINE_ID, SLICER_ID, STEPBASS_ID, STRAND_ID, SliceKey, SlicerLoop, THUMP_ID,
    TINES_ID, TRIOSC_ID,
};
use studio_plugin::{ParamDescriptor, ProcessorState};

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
const FAINT: [&str; 11] = [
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
];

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

/// Cases besides the usual ones, whose lowest and highest settings leave most of these processors
/// silent.
pub fn cases(id: &str, params: &[ParamDescriptor]) -> Result<Vec<PlayerCase>, Box<dyn Error>> {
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
