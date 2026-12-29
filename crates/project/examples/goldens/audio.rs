//! Renders of every built-in processor. Each case is a JSON file that says what to play, next to
//! the audio Rust made of it as raw little-endian `f32`, the left channel first.

use std::error::Error;
use std::f32::consts::TAU;
use std::fs;
use std::hint::black_box;
use std::path::Path;
use std::time::Instant;

use crate::chains;
use crate::extra;
use crate::{legacy, players};
use serde::Serialize;
use studio_plugin::builtin::kit_goldens::PIECES;
use studio_plugin::chain::Chain;
use studio_plugin::{
    Event, EventKind, ExpressionKind, NoteEvent, NoteExpressionEvent, NoteGlide, ParamDescriptor,
    ParamId, ParamKind, ProcessBlock, ProcessSetup, Processor, ProcessorConfig, ProcessorId,
    ProcessorKind, Registry, TransportInfo,
};

const SAMPLE_RATE: u32 = 48_000;
/// Not a divisor of the event frames, so events land inside blocks.
const BLOCK: usize = 480;
pub const FRAMES: usize = 24_000;
const TEMPO: f64 = 128.0;
/// The effects' input, shared by every case.
pub const INPUT_FILE: &str = "input.f32";
/// Every built-in id starts with this.
const PREFIX: &str = "openstudio.";
/// Frames of one speed run: one second. A short run is more likely to finish without being
/// interrupted, and `daw/parity.sh` makes many.
const SPEED_FRAMES: usize = SAMPLE_RATE as usize;
const SPEED_RUNS: usize = 21;
/// Marks a kit piece among the ids to measure.
const KIT_PREFIX: &str = "kit.";

type Audio = [Vec<f32>; 2];

#[derive(Serialize)]
struct Case {
    processor: String,
    sample_rate: u32,
    block_frames: usize,
    frames: usize,
    tempo: f64,
    /// Whether the processor hears `input.f32` or silence.
    has_input: bool,
    /// Whether it gets `input.f32` with its channels swapped as sidechain.
    has_sidechain: bool,
    params: Vec<Setting>,
    /// What a chain processor plays, unless it is what a new one starts with.
    #[serde(skip_serializing_if = "Option::is_none")]
    chain: Option<Chain>,
    /// The saved state besides the parameters, as text.
    #[serde(skip_serializing_if = "String::is_empty")]
    blob: String,
    events: Vec<Timed>,
}

#[derive(Serialize)]
struct Setting {
    id: u32,
    value: f64,
}

#[derive(Serialize)]
pub struct Timed {
    pub at: usize,
    pub play: Play,
}

#[derive(Serialize, Clone, Copy)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Play {
    On {
        key: u8,
        velocity: f32,
        fine_pitch: f32,
    },
    Porta {
        key: u8,
        from: u8,
        frames: u32,
    },
    Slide {
        key: u8,
        frames: u32,
    },
    Off {
        key: u8,
    },
    AllOff,
    Bend {
        value: f32,
    },
    Pressure {
        key: u8,
        value: f32,
    },
    Timbre {
        key: u8,
        value: f32,
    },
    Param {
        id: u32,
        value: f64,
    },
}

impl Play {
    fn kind(self) -> EventKind {
        let note = |key, velocity, glide, fine_pitch| NoteEvent {
            key,
            velocity,
            channel: 0,
            note_id: None,
            glide,
            fine_pitch,
        };
        let expression = |key, kind, value| {
            EventKind::NoteExpression(NoteExpressionEvent {
                key,
                channel: 0,
                note_id: None,
                kind,
                value,
            })
        };
        match self {
            Self::On {
                key,
                velocity,
                fine_pitch,
            } => EventKind::NoteOn(note(key, velocity, NoteGlide::Off, fine_pitch)),
            Self::Porta { key, from, frames } => {
                EventKind::NoteOn(note(key, 0.8, NoteGlide::Portamento { from, frames }, 0.0))
            }
            Self::Slide { key, frames } => {
                EventKind::NoteOn(note(key, 0.8, NoteGlide::Slide { frames }, 0.0))
            }
            Self::Off { key } => EventKind::NoteOff(note(key, 0.0, NoteGlide::Off, 0.0)),
            Self::AllOff => EventKind::AllNotesOff,
            Self::Bend { value } => EventKind::PitchBend { channel: 0, value },
            Self::Pressure { key, value } => expression(key, ExpressionKind::Pressure, value),
            Self::Timbre { key, value } => expression(key, ExpressionKind::Timbre, value),
            Self::Param { id, value } => EventKind::Param {
                id: ParamId(id),
                value,
            },
        }
    }
}

/// Writes the cases of every built-in processor into `folder`.
pub fn write(folder: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(folder)?;
    let input = program(FRAMES);
    fs::write(folder.join(INPUT_FILE), bytes(&input))?;
    let registry = Registry::with_builtins();
    let mut written = 0;
    for info in registry.list() {
        let (params, listens) = facts_of(&registry, &info.id)?;
        let mut cases = variations(&params);
        cases.extend(saved_projects(info.id.as_str()));
        cases.extend(extra_cases(info.id.as_str()));
        if listens {
            cases.extend(keyed(&params));
        }
        let id = info.id.as_str();
        let mut cases: Vec<_> = with_states(id, &params, cases)?
            .into_iter()
            .map(|(case, blob)| (case, None, blob))
            .collect();
        if let Some(chain) = chains::wired(id)? {
            let case = (WIRED, Vec::new(), chains::moves());
            cases.push((case, Some(chain), String::new()));
        }
        for ((name, settings, moves), chain, blob) in cases {
            let case = Case {
                processor: info.id.as_str().to_owned(),
                sample_rate: SAMPLE_RATE,
                block_frames: BLOCK,
                frames: FRAMES,
                tempo: TEMPO,
                has_input: info.kind == ProcessorKind::Effect,
                has_sidechain: name.starts_with(KEYED),
                params: settings,
                chain,
                blob,
                events: merged(performance(), moves),
            };
            let output = render(&registry, &case, &input)?;
            let stem = format!("{}.{name}", case.processor);
            fs::write(
                folder.join(format!("{stem}.json")),
                serde_json::to_vec_pretty(&case)?,
            )?;
            fs::write(folder.join(format!("{stem}.f32")), bytes(&output))?;
            written += 1;
        }
    }
    println!("{written} audio cases in {}", folder.display());
    Ok(())
}

/// `cases` of processor `id` with the saved state they share, and its own cases with theirs.
fn with_states(
    id: &str,
    params: &[ParamDescriptor],
    cases: Vec<Variation>,
) -> Result<Vec<(Variation, String)>, Box<dyn Error>> {
    let usual = players::blob(id)?;
    let mut cases: Vec<(Variation, String)> = cases
        .into_iter()
        .map(|case| (case, usual.clone()))
        .collect();
    for (name, values, blob) in players::cases(id, params)? {
        let settings = values
            .into_iter()
            .map(|(id, value)| Setting { id, value })
            .collect();
        cases.push(((name, settings, Vec::new()), blob));
    }
    Ok(cases)
}

/// Prints the time each processor in `ids` takes per frame, with its default parameters, or with
/// those of a case for `openstudio.undertow@high`: the fastest of several runs, which other work on the machine disturbs least. `kit.voices` measures the
/// kit piece of that name. `daw/parity` measures the Blood code the same way.
pub fn print_speed(ids: &[String]) -> Result<(), Box<dyn Error>> {
    let registry = Registry::with_builtins();
    let input = program(SPEED_FRAMES);
    for id in ids {
        if let Some(name) = id.strip_prefix(KIT_PREFIX) {
            let (_, piece) = PIECES
                .iter()
                .find(|(each, _)| *each == name)
                .ok_or("no such kit piece")?;
            print_fastest(id, || {
                black_box(piece(&input));
            });
            continue;
        }
        let (name, case) = id.split_once('@').unwrap_or((id, DEFAULT_CASE));
        let (params, _) = facts_of(&registry, &ProcessorId::new(name))?;
        let mut config = if case == WIRED {
            let mut config = config_of(name, &[]);
            config.state.chain = chains::wired(name)?.map(Box::new);
            config
        } else {
            let usual = variations(&params).into_iter().chain(extra_cases(name));
            let ((_, settings, _), blob) = with_states(name, &params, usual.collect())?
                .into_iter()
                .find(|((each, ..), _)| *each == case)
                .ok_or("no such case")?;
            let mut config = config_of(name, &settings);
            config.state.blob.0 = blob.into_bytes();
            config
        };
        if case == DEFAULT_CASE {
            config.state = players::speed_state(name, &params)?;
        }
        let mut processor = registry.instantiate(&config, &setup(128))?.processor;
        let events: Vec<Event> = strikes(name).iter().map(|timed| event(timed, 0)).collect();
        print_fastest(id, || {
            processor.reset();
            black_box(play(processor.as_mut(), &input, false, 128, &events, 0.0));
        });
    }
    Ok(())
}

fn print_fastest(id: &str, mut run: impl FnMut()) {
    let fastest = (0..SPEED_RUNS)
        .map(|_| {
            let start = Instant::now();
            run();
            start.elapsed().as_nanos() as f64 / SPEED_FRAMES as f64
        })
        .fold(f64::INFINITY, f64::min);
    println!("{id} {fastest:.2} ns/frame");
}

pub fn setup(max_block_frames: usize) -> ProcessSetup {
    ProcessSetup {
        sample_rate: SAMPLE_RATE,
        max_block_frames,
    }
}

/// The parameters of a processor and whether it has a sidechain input.
fn facts_of(
    registry: &Registry,
    id: &ProcessorId,
) -> Result<(Vec<ParamDescriptor>, bool), Box<dyn Error>> {
    let instance = registry.instantiate(&ProcessorConfig::new(id.clone()), &setup(BLOCK))?;
    let listens = instance.processor.sidechain_input();
    Ok((instance.controller.params().to_vec(), listens))
}

/// A case: its name, the saved parameters, and the parameter moves while it plays.
type Variation = (&'static str, Vec<Setting>, Vec<Timed>);

/// The settings `legacy_tests.rs` keeps for a processor.
fn saved_projects(id: &str) -> Vec<Variation> {
    legacy::CASES
        .iter()
        .filter(|(family, ..)| id.strip_prefix(PREFIX) == Some(*family))
        .map(|(_, name, values)| {
            let settings = values.iter().map(|&(id, value)| Setting { id, value });
            (*name, settings.collect(), Vec::new())
        })
        .collect()
}

/// The cases of `extra` for a processor.
fn extra_cases(id: &str) -> Vec<Variation> {
    extra::cases(id)
        .into_iter()
        .map(|(name, values)| {
            let settings = values.into_iter().map(|(id, value)| Setting { id, value });
            (name, settings.collect(), Vec::new())
        })
        .collect()
}

/// Names of the cases with a sidechain signal start with this.
const KEYED: &str = "keyed";
/// What the choices call the sidechain.
const SIDECHAIN_LABELS: [&str; 2] = ["External", "Sidechain"];

/// The case that plays a chain with several nodes, on a track with a sidechain signal.
const WIRED: &str = "keyed-wired";

/// The defaults with a sidechain signal, first as they are and then with every choice that picks
/// where the detector listens set to the sidechain.
fn keyed(params: &[ParamDescriptor]) -> Vec<Variation> {
    let external = params
        .iter()
        .filter_map(|param| match &param.kind {
            ParamKind::Choice { labels } => {
                let at = labels
                    .iter()
                    .position(|label| SIDECHAIN_LABELS.contains(&&**label))?;
                Some(Setting {
                    id: param.id.0,
                    value: param.min + at as f64,
                })
            }
            _ => None,
        })
        .collect();
    vec![
        ("keyed", Vec::new(), Vec::new()),
        ("keyed-external", external, Vec::new()),
    ]
}

/// The case that changes nothing.
const DEFAULT_CASE: &str = "default";

/// The parameter sets each processor is played with, and the parameter moves while it plays.
fn variations(params: &[ParamDescriptor]) -> Vec<Variation> {
    let all = |value: &dyn Fn(&ParamDescriptor) -> f64| {
        params
            .iter()
            .map(|param| Setting {
                id: param.id.0,
                value: value(param),
            })
            .collect()
    };
    let mut random = Random(0x9e37_79b9);
    let mixed = params
        .iter()
        .map(|param| Setting {
            id: param.id.0,
            value: random.value(param),
        })
        .collect();
    let moves = params
        .iter()
        .enumerate()
        .map(|(index, param)| Timed {
            at: 1_700 + index * 1_013 % 20_000,
            play: Play::Param {
                id: param.id.0,
                value: random.value(param),
            },
        })
        .collect();
    vec![
        (DEFAULT_CASE, Vec::new(), Vec::new()),
        ("low", all(&|param| param.min), Vec::new()),
        ("high", all(&|param| param.max), Vec::new()),
        ("mixed", mixed, Vec::new()),
        ("moving", Vec::new(), moves),
    ]
}

/// Notes that use every event kind.
fn performance() -> Vec<Timed> {
    let at = |at, play| Timed { at, play };
    let on = |key, velocity, fine_pitch| Play::On {
        key,
        velocity,
        fine_pitch,
    };
    vec![
        at(0, on(48, 1.0, 0.0)),
        at(37, on(55, 0.7, 12.5)),
        at(3_000, on(64, 0.4, 0.0)),
        at(4_500, Play::Off { key: 48 }),
        at(6_001, Play::Bend { value: 0.35 }),
        at(
            7_000,
            Play::Pressure {
                key: 55,
                value: 0.8,
            },
        ),
        at(
            8_000,
            Play::Timbre {
                key: 64,
                value: 0.9,
            },
        ),
        at(
            9_000,
            Play::Porta {
                key: 60,
                from: 52,
                frames: 2_400,
            },
        ),
        at(12_345, Play::Bend { value: 0.0 }),
        at(
            13_000,
            Play::Slide {
                key: 67,
                frames: 960,
            },
        ),
        at(15_000, Play::Off { key: 64 }),
        at(16_000, on(36, 0.9, -30.0)),
        at(20_000, Play::AllOff),
    ]
}

/// The notes of a speed run: four that are held, or four that are let go and struck again.
fn strikes(id: &str) -> Vec<Timed> {
    let players::Strikes { keys, every } = players::strikes(id);
    let mut notes = Vec::new();
    for at in (0..SPEED_FRAMES).step_by(every.unwrap_or(SPEED_FRAMES)) {
        if at > 0 {
            notes.extend(keys.map(|key| Timed {
                at,
                play: Play::Off { key },
            }));
        }
        notes.extend(keys.map(|key| Timed {
            at,
            play: Play::On {
                key,
                velocity: 0.8,
                fine_pitch: 0.0,
            },
        }));
    }
    notes
}

fn merged(mut events: Vec<Timed>, moves: Vec<Timed>) -> Vec<Timed> {
    events.extend(moves);
    events.sort_by_key(|event| event.at);
    events
}

fn event(timed: &Timed, start: usize) -> Event {
    Event {
        offset: (timed.at - start) as u32,
        kind: timed.play.kind(),
    }
}

fn config_of(processor: &str, settings: &[Setting]) -> ProcessorConfig {
    let mut config = ProcessorConfig::new(ProcessorId::new(processor));
    for setting in settings {
        config
            .state
            .set_param(ParamId(setting.id), Some(setting.value));
    }
    config
}

fn render(registry: &Registry, case: &Case, input: &Audio) -> Result<Audio, Box<dyn Error>> {
    let mut config = config_of(&case.processor, &case.params);
    if let Some(chain) = &case.chain {
        config.state.chain = Some(Box::new(chain.clone()));
    }
    config.state.blob.0 = case.blob.clone().into_bytes();
    let mut instance = registry.instantiate(&config, &setup(case.block_frames))?;
    let silence = [vec![0.0; case.frames], vec![0.0; case.frames]];
    let input = if case.has_input { input } else { &silence };
    let events: Vec<Event> = case.events.iter().map(|timed| event(timed, 0)).collect();
    Ok(play(
        instance.processor.as_mut(),
        input,
        case.has_sidechain,
        case.block_frames,
        &events,
        case.tempo,
    ))
}

/// Renders `input` in blocks, with `events` at frames from its start. The song plays from the
/// start when there is a tempo. The sidechain, when there is one, is the input with its channels
/// swapped.
pub fn play(
    processor: &mut dyn Processor,
    input: &Audio,
    has_sidechain: bool,
    block_frames: usize,
    events: &[Event],
    tempo: f64,
) -> Audio {
    let frames = input[0].len();
    let mut output = [vec![0.0; frames], vec![0.0; frames]];
    let [out_left, out_right] = &mut output;
    for start in (0..frames).step_by(block_frames) {
        let end = (start + block_frames).min(frames);
        let due: Vec<Event> = events
            .iter()
            .filter(|event| (start..end).contains(&(event.offset as usize)))
            .map(|event| Event {
                offset: event.offset - start as u32,
                kind: event.kind,
            })
            .collect();
        processor.process(&mut ProcessBlock {
            frames: end - start,
            inputs: [&input[0][start..end], &input[1][start..end]],
            outputs: [&mut out_left[start..end], &mut out_right[start..end]],
            sidechain: has_sidechain.then(|| [&input[1][start..end], &input[0][start..end]]),
            events: &due,
            transport: TransportInfo {
                playing: tempo > 0.0,
                tempo,
                position_beats: start as f64 / f64::from(SAMPLE_RATE) * tempo / 60.0,
                beats_per_bar: 4,
            },
        });
    }
    output
}

/// Tone bursts over a quiet noise floor on the left, a rising sine on the right, and a silent
/// gap, so attacks, tails and stereo differences all show.
pub fn program(frames: usize) -> Audio {
    let mut random = Random(5);
    let seconds = |n: usize| n as f32 / SAMPLE_RATE as f32;
    let left = (0..frames)
        .map(|n| {
            if (14_000..18_000).contains(&(n % 24_000)) {
                return 0.0;
            }
            let t = seconds(n % 6_000);
            let burst = 0.8 * (TAU * 180.0 * t).sin() * (-t * 30.0).exp();
            burst + 0.05 * (random.unit() as f32 * 2.0 - 1.0)
        })
        .collect();
    let right = (0..frames)
        .map(|n| {
            let t = seconds(n % 24_000);
            0.5 * (TAU * (100.0 + 4_000.0 * t) * t).sin()
        })
        .collect();
    [left, right]
}

pub fn bytes(audio: &Audio) -> Vec<u8> {
    audio
        .iter()
        .flatten()
        .flat_map(|sample| sample.to_le_bytes())
        .collect()
}

/// A small repeatable random generator.
struct Random(u32);

impl Random {
    fn unit(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        f64::from(self.0) / f64::from(u32::MAX)
    }

    /// A value `param` can take.
    fn value(&mut self, param: &ParamDescriptor) -> f64 {
        let value = param.min + self.unit() * (param.max - param.min);
        match param.kind {
            ParamKind::Continuous { .. } => value,
            _ => value.round(),
        }
    }
}
