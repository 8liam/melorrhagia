//! Made-up songs, one for each part of the engine. All start from one plain song.

use std::sync::Arc;

use studio_core::audio::{RenderLaunchContent, RenderLaunchSlot, RenderPerformance};
use studio_core::{
    ArpChord, ArpDirection, ArpSettings, AutomationPoint, AutomationScale, Bpm, ChannelId,
    ClipFades, CurveKey, CurvePoint, CurveShape, DEFAULT_NOTE_RELEASE, FadeCurve, Glide,
    LaunchMode, LaunchQuantize, Lfo, LfoShape, LoopRegion, NoteCurves, NoteId, PPQ, PatternId,
    PlaylistTrackId, RenderAutomation, RenderAutomationSpan, RenderAutomationTarget, RenderChannel,
    RenderClip, RenderClipAudio, RenderClipKind, RenderController, RenderControllerKind,
    RenderControllerTarget, RenderCurve, RenderEffect, RenderMarker, RenderMarkerAction,
    RenderMixerTrack, RenderNote, RenderPattern, RenderSend, RenderSong, SampleBuffer, TempoMap,
    Tick, TimeSignature,
};
use studio_plugin::{ParamId, ProcessorConfig, ProcessorId, builtin};

use super::Case;
use super::actions::Action::{self, *};

const BAR: u64 = PPQ as u64 * 4;
const BEAT: u64 = PPQ as u64;
const BARS: u64 = 4;
const CHANNELS: u32 = 8;
const INSERTS: usize = 8;
/// The synths play the last channels, in processor slots 0 and 1.
const SYNTHS: [u32; 2] = [6, 7];
/// Processor slots of the effects.
const DELAY: u32 = 10;
const COMPRESSOR: u32 = 11;
const CLIPPER: u32 = 12;
const REVERB: u32 = 13;
/// Parameters the songs set, by id.
const SYNTH_CUTOFF: u32 = 5;
const COMPRESSOR_THRESHOLD: u32 = 0;
const COMPRESSOR_LOOKAHEAD: u32 = 6;
const COMPRESSOR_SIDECHAIN: u32 = 7;
const CLIPPER_OVERSAMPLING: u32 = 3;
const DELAY_TIME: u32 = 0;

type Build = fn(&mut Case);

const BUILDS: [(&str, Build); 12] = [
    ("plain", |_| {}),
    ("tempo", tempo),
    ("automation", automation),
    ("clips", clips),
    ("glides", glides),
    ("voices", voices),
    ("routing", routing),
    ("latency", latency),
    ("transport", transport),
    ("controllers", controllers),
    ("launch", launch),
    ("live", live),
];

pub fn all() -> Vec<Case> {
    BUILDS
        .iter()
        .map(|(name, build)| {
            let mut case = plain(name);
            build(&mut case);
            case
        })
        .collect()
}

/// A tone with overtones that fades out, so every part of the sample sounds different.
fn tone(sample_rate: u32, channels: u16, frames: usize, hz: f32) -> Arc<SampleBuffer> {
    let wave = |frame: usize, side: usize| {
        let phase = hz * frame as f32 / sample_rate as f32;
        let saw = 2.0 * phase.fract() - 1.0;
        let bent = saw * saw.abs() * 0.4 + saw * 0.2;
        let left = 1.0 - frame as f32 / frames as f32;
        bent * left * (1.0 - side as f32 * 0.3)
    };
    let data = (0..usize::from(channels))
        .flat_map(|side| (0..frames).map(move |frame| wave(frame, side)))
        .collect();
    Arc::new(SampleBuffer {
        sample_rate,
        channels,
        frames,
        data,
    })
}

fn note(start: u64, length: u64, channel: u32, key: u8) -> RenderNote {
    RenderNote {
        start: Tick(start),
        length: Tick(length),
        channel,
        key,
        velocity: 0.6 + (key % 5) as f32 * 0.08,
        release: DEFAULT_NOTE_RELEASE,
        pan: (key % 7) as f32 / 10.0 - 0.3,
        glide: Glide::Off,
        fine_pitch: 0.0,
        curve: None,
    }
}

fn sorted(mut notes: Vec<RenderNote>) -> Vec<RenderNote> {
    notes.sort_by_key(|note| note.start);
    notes
}

fn processor(id: &str, params: &[(u32, f64)]) -> ProcessorConfig {
    let mut config = ProcessorConfig::new(ProcessorId::new(id));
    for (id, value) in params {
        config.state.set_param(ParamId(*id), Some(*value));
    }
    config
}

fn on(slot: u32, mix: f32) -> Option<RenderEffect> {
    Some(RenderEffect::on(slot, mix))
}

fn send(to: u16, level: f32, sidechain: bool) -> Option<RenderSend> {
    Some(RenderSend {
        to,
        level,
        sidechain,
    })
}

/// Six sampler channels and two synths over eight inserts, a bar of notes, four bars long.
fn plain(name: &str) -> Case {
    let sounds = [
        tone(44_100, 2, 30_000, 220.0),
        tone(48_000, 1, 20_000, 110.0),
        tone(96_000, 2, 60_000, 330.0),
    ];
    let channels = (0..CHANNELS)
        .map(|index| RenderChannel {
            sample: (!SYNTHS.contains(&index)).then(|| Arc::clone(&sounds[index as usize % 3])),
            root_key: 60,
            volume: 0.5 + index as f32 * 0.05,
            pan: index as f32 * 0.2 - 0.7,
            muted: false,
            pitch: 0.0,
            mixer_track: index as u16 + 1,
            instrument: SYNTHS.contains(&index).then(|| index - SYNTHS[0]),
            voice: Default::default(),
            children: Vec::new(),
        })
        .collect();
    let notes = (0..CHANNELS)
        .flat_map(|channel| {
            (0..4).map(move |beat| {
                let start = beat * BEAT + u64::from(channel) * 5;
                let key = 52 + (channel * 5 + beat as u32 * 3) as u8 % 24;
                note(start, 30 + u64::from(channel) * 9, channel, key)
            })
        })
        .collect();
    let clips = (0..BARS)
        .map(|bar| RenderClip {
            start: Tick(bar * BAR),
            end: Tick((bar + 1) * BAR),
            kind: RenderClipKind::Pattern {
                pattern: 0,
                offset: Tick::ZERO,
            },
        })
        .collect();
    let mixer = (0..=INSERTS)
        .map(|index| RenderMixerTrack {
            volume: 0.7,
            pan: index as f32 * 0.05 - 0.2,
            muted: false,
            solo: false,
            route_to: 0,
            effects: Default::default(),
            sends: [None; studio_core::MAX_MIXER_SENDS],
            stereo: studio_core::RenderStereo::NEUTRAL,
        })
        .collect();
    let song = RenderSong {
        tempo: Bpm(133.0),
        time_signature: TimeSignature::default(),
        channels,
        patterns: vec![RenderPattern {
            length: Tick(BAR),
            notes: sorted(notes),
        }],
        clips,
        mixer,
        song_length: Tick(BAR * BARS),
        loop_region: None,
        markers: Vec::new(),
        automation: Vec::new(),
        tempo_map: TempoMap::new(Bpm(133.0), None),
        clip_buffers: Vec::new(),
        controllers: Vec::new(),
        performance: Default::default(),
        curves: Vec::new(),
    };
    let synth = || processor(builtin::SYNTH_ID, &[]);
    Case {
        name: name.to_owned(),
        song,
        processors: vec![(0, synth()), (1, synth())],
        frames: 48_000 * 8,
        script: vec![(0, Song(true)), (0, Play)],
    }
}

fn point(time: u64, value: f32, shape: CurveShape, tension: f32) -> AutomationPoint {
    AutomationPoint {
        time: Tick(time),
        value,
        shape,
        tension,
    }
}

/// A lane that covers most of the song with two clips of one envelope.
fn lane(target: RenderAutomationTarget, min: f64, max: f64, turn: usize) -> RenderAutomation {
    let shapes = [
        CurveShape::Single,
        CurveShape::Smooth,
        CurveShape::Stairs,
        CurveShape::DoubleCurve,
        CurveShape::Pulse,
        CurveShape::Hold,
    ];
    let points: Arc<[AutomationPoint]> = (0..6)
        .map(|index| {
            let shape = shapes[(index + turn) % shapes.len()];
            let value = [0.2, 0.9, 0.4, 1.0, 0.1, 0.6][(index * 5 + turn) % 6];
            let tension = [0.4, -0.3, 0.2, 0.7, 0.0, -0.8][(index + turn) % 6];
            point(index as u64 * 130, value, shape, tension)
        })
        .collect();
    let span = |start, end, offset| RenderAutomationSpan {
        start: Tick(start),
        end: Tick(end),
        offset: Tick(offset),
        points: Arc::clone(&points),
    };
    RenderAutomation {
        target,
        scale: AutomationScale::Linear { min, max },
        spans: vec![span(10, 800, 0), span(900, BAR * 4, 90)],
    }
}

fn tempo(case: &mut Case) {
    let lane = lane(RenderAutomationTarget::Tempo, 70.0, 210.0, 0);
    case.song.tempo_map = TempoMap::new(case.song.tempo, Some(&lane));
    case.song.automation = vec![lane];
}

fn automation(case: &mut Case) {
    use RenderAutomationTarget as Target;
    case.processors
        .push((DELAY, processor(builtin::DELAY_ID, &[])));
    case.song.mixer[1].effects[0] = on(DELAY, 0.5);
    case.song.mixer[1].sends[0] = send(5, 0.3, false);
    let cutoff = Target::Processor {
        slot: 0,
        param: ParamId(SYNTH_CUTOFF),
    };
    let targets = [
        (Target::ChannelVolume(0), 0.0, 1.25),
        (Target::ChannelVolume(6), 0.0, 1.25),
        (Target::ChannelPan(1), -1.0, 1.0),
        (Target::ChannelPitch(2), -12.0, 12.0),
        (Target::MixerVolume(3), 0.0, 1.25),
        (Target::MixerPan(4), -1.0, 1.0),
        (Target::MixerSend { track: 1, to: 5 }, 0.0, 1.0),
        (Target::EffectMix { track: 1, index: 0 }, 0.0, 1.0),
        (Target::EffectEnabled { track: 1, index: 0 }, 0.0, 1.0),
        (cutoff, 100.0, 8_000.0),
    ];
    case.song.automation = targets
        .into_iter()
        .enumerate()
        .map(|(turn, (target, min, max))| lane(target, min, max, turn))
        .collect();
}

/// Audio clips at every speed, direction and fade, as stretch modes and clip settings make them.
fn clips(case: &mut Case) {
    case.song.clip_buffers = vec![
        tone(48_000, 2, 90_000, 180.0),
        tone(48_000, 1, 70_000, 270.0),
    ];
    let curves = [
        FadeCurve::Linear,
        FadeCurve::EqualPower,
        FadeCurve::Exponential,
        FadeCurve::Logarithmic,
        FadeCurve::SCurve,
    ];
    let audio = (0..10_u64).map(|index| {
        let at = index as usize;
        RenderClip {
            start: Tick(index * 140 + 7),
            end: Tick(index * 140 + 7 + 100 + index * 21),
            kind: RenderClipKind::Audio {
                channel: index as u32 % 6,
                offset_frames: index * 777,
                audio: RenderClipAudio {
                    buffer: [None, Some(0), Some(1)][at % 3],
                    fades: ClipFades {
                        fade_in: Tick(index * 8),
                        fade_out: Tick(60 - index * 5),
                        fade_in_curve: curves[at % 5],
                        fade_out_curve: curves[(at + 2) % 5],
                    },
                    buffer_ppm: [1_000_000, 1_500_000, 640_000][at % 3],
                    speed_ppm: [1_000_000, 1_189_207, 749_153, 2_000_000][at % 4],
                    gain_millibels: [0, -300, 250][(at + 1) % 3],
                    reverse: !at.is_multiple_of(3) && at % 2 == 1,
                },
            },
        }
    });
    case.song.clips.extend(audio);
    case.song.clips.sort_by_key(|clip| clip.start);
}

fn glides(case: &mut Case) {
    let song = &mut case.song;
    for (channel, slide_ms) in [(0, 60.0), (1, 200.0), (6, 90.0), (7, 140.0)] {
        song.channels[channel].voice.slide_ms = slide_ms;
        song.channels[channel].voice.mono = channel % 2 == 1;
        song.channels[channel].voice.porta = channel == 0;
    }
    let curve = |id: u64, to: f32| {
        let line = |middle, end| {
            [(0, 0.0), (20, middle), (60, end)]
                .map(|(at, value)| CurvePoint {
                    at: Tick(at),
                    value,
                })
                .to_vec()
        };
        RenderCurve {
            key: CurveKey {
                pattern: PatternId(1),
                channel: ChannelId(7),
                note: NoteId(id),
            },
            curves: Arc::new(NoteCurves {
                bend: line(to, -to),
                pressure: line(1.0, 0.3),
                timbre: line(0.2, 0.9),
            }),
        }
    };
    song.curves = vec![curve(1, 2.0), curve(2, -7.0)];
    for (index, note) in song.patterns[0].notes.iter_mut().enumerate() {
        note.glide = [Glide::Off, Glide::Portamento, Glide::Slide][index % 3];
        note.fine_pitch = [0.0, 35.0, -80.0, 120.0][index % 4];
        if note.channel >= SYNTHS[0] {
            note.curve = [None, Some(0), Some(1)][index % 3];
        }
        note.length = Tick(note.length.0 + 50);
    }
}

/// Cut groups, mono, every direction of the arpeggiator, and note offs across the loop.
fn voices(case: &mut Case) {
    let song = &mut case.song;
    let directions = [
        (1, ArpDirection::Up, ArpChord::Off),
        (2, ArpDirection::Down, ArpChord::Major),
        (3, ArpDirection::UpDown, ArpChord::Minor7),
        (6, ArpDirection::Sticky, ArpChord::Power),
        (7, ArpDirection::Random, ArpChord::Major7),
    ];
    for (channel, direction, chord) in directions {
        song.channels[channel].voice.arp = ArpSettings {
            direction,
            range: 1 + channel as u8 % 3,
            time_ticks: 8 + channel as u32 * 2,
            gate: 0.3 + channel as f32 * 0.1,
            repeat: 1 + channel as u8 % 2,
            chord,
        };
    }
    for channel in [0, 4, 5] {
        song.channels[channel].voice.cut = 1;
        song.channels[channel].voice.cut_by = 1;
    }
    song.channels[4].voice.mono = true;
    let held = (0..8).map(|index| note(index * 48, 120, index as u32, 50 + index as u8 * 3));
    song.patterns[0].notes.extend(held);
    song.patterns[0].notes.sort_by_key(|note| note.start);
}

/// Buses, sends into tracks before and after, a sidechain, and the stereo tools.
fn routing(case: &mut Case) {
    let keyed = [(COMPRESSOR_THRESHOLD, -40.0), (COMPRESSOR_SIDECHAIN, 1.0)];
    case.processors.extend([
        (DELAY, processor(builtin::DELAY_ID, &[(DELAY_TIME, 180.0)])),
        (COMPRESSOR, processor(builtin::COMPRESSOR_ID, &keyed)),
        (REVERB, processor(builtin::REVERB_ID, &[])),
    ]);
    let mixer = &mut case.song.mixer;
    mixer[1].route_to = 7;
    mixer[2].route_to = 7;
    mixer[7].route_to = 8;
    mixer[1].sends[0] = send(4, 0.4, false);
    mixer[6].sends[0] = send(3, 0.5, false);
    mixer[6].sends[1] = send(5, 0.2, false);
    mixer[2].sends[0] = send(8, 1.0, true);
    mixer[8].effects[0] = on(COMPRESSOR, 1.0);
    mixer[4].effects[0] = on(DELAY, 0.7);
    mixer[5].effects[0] = on(REVERB, 0.6);
    mixer[3].stereo.swap = true;
    mixer[5].stereo.phase_inverted = true;
    mixer[6].stereo.separation = 0.4;
    mixer[7].stereo.separation = -0.6;
    case.script
        .extend([(300, Solo(8, true)), (500, Solo(8, false))]);
}

/// Processors with latency on some paths only, wet and half wet, and one on an instrument's bus.
fn latency(case: &mut Case) {
    let ahead = [(COMPRESSOR_LOOKAHEAD, 5.0), (COMPRESSOR_THRESHOLD, -30.0)];
    case.processors.extend([
        (COMPRESSOR, processor(builtin::COMPRESSOR_ID, &ahead)),
        (
            CLIPPER,
            processor(builtin::SOFT_CLIPPER_ID, &[(CLIPPER_OVERSAMPLING, 2.0)]),
        ),
    ]);
    let mixer = &mut case.song.mixer;
    mixer[1].effects[0] = on(COMPRESSOR, 0.5);
    mixer[1].sends[0] = send(5, 0.5, false);
    mixer[7].effects[0] = on(CLIPPER, 1.0);
    mixer[2].route_to = 7;
    case.script
        .push((400, Param(COMPRESSOR, COMPRESSOR_LOOKAHEAD, 2.0)));
    case.script.push((520, Metronome(true)));
}

/// The click in 7/8, a count-in, the loop over a selection, and a marker that skips.
fn transport(case: &mut Case) {
    case.song.time_signature = TimeSignature {
        numerator: 7,
        denominator: 8,
    };
    case.song.loop_region = Some(LoopRegion {
        start: Tick(BEAT * 2),
        end: Tick(BEAT * 9 + 13),
    });
    case.song.markers = vec![RenderMarker {
        at: Tick(BEAT * 4 + 5),
        action: RenderMarkerAction::Skip { to: Tick(BEAT * 6) },
    }];
    case.script = vec![
        (0, Song(true)),
        (0, Metronome(true)),
        (0, Record(1, true)),
        (500, Stop),
        (520, Play),
    ];
}

fn controllers(case: &mut Case) {
    use RenderAutomationTarget as Target;
    let wobble = Lfo {
        shape: LfoShape::Triangle,
        speed_hz: 3.0,
        sync_beats: Some(0.75),
        amount: 0.3,
    };
    let link = |output, target| RenderControllerTarget {
        output,
        target,
        scale: AutomationScale::Linear { min: 0.0, max: 1.0 },
        min: 0.1,
        max: 0.9,
        curve: 0.2,
    };
    let cutoff = RenderControllerTarget {
        scale: AutomationScale::Linear {
            min: 100.0,
            max: 9_000.0,
        },
        ..link(
            0,
            Target::Processor {
                slot: 1,
                param: ParamId(SYNTH_CUTOFF),
            },
        )
    };
    let formula = "clamp(a + 0.5 * sin(beat * pi) * b + frac(time) / 3, 0, 1)";
    let ops = studio_core::parse_formula(formula)
        .map(|formula| formula.ops().to_vec())
        .unwrap_or_default();
    let kinds = [
        (
            RenderControllerKind::Peak {
                source: 1,
                base: 0.2,
                volume: 0.8,
                tension: 0.3,
                attack_ms: 2.0,
                release_ms: 100.0,
            },
            wobble,
            vec![link(0, Target::MixerVolume(4)), cutoff],
        ),
        (
            RenderControllerKind::Envelope {
                channel: Some(0),
                points: Arc::new([
                    point(0, 0.0, CurveShape::Single, 0.3),
                    point(48, 1.0, CurveShape::Smooth, 0.0),
                    point(192, 0.2, CurveShape::Single, 0.0),
                ]),
                sustain: Some(1),
            },
            Lfo {
                sync_beats: None,
                shape: LfoShape::Sine,
                ..wobble
            },
            vec![link(0, Target::MixerPan(5))],
        ),
        (
            RenderControllerKind::Keyboard {
                channel: Some(1),
                key_low: 40,
                key_high: 90,
            },
            Lfo::default(),
            vec![
                link(0, Target::MixerPan(6)),
                link(1, Target::MixerVolume(6)),
            ],
        ),
        (
            RenderControllerKind::Formula {
                ops,
                inputs: [0.2, 0.5, 0.0],
            },
            Lfo::default(),
            vec![link(0, Target::MixerPan(8))],
        ),
        (
            RenderControllerKind::Xy { x: 0.3, y: 0.7 },
            Lfo::default(),
            vec![
                link(0, Target::MixerPan(2)),
                link(1, Target::MixerVolume(2)),
            ],
        ),
    ];
    case.song.controllers = kinds
        .into_iter()
        .map(|(kind, lfo, targets)| RenderController { kind, lfo, targets })
        .collect();
}

/// The launch grid: patterns and audio on odd lengths, in every mode.
fn launch(case: &mut Case) {
    let kinds = [
        RenderClipKind::Pattern {
            pattern: 0,
            offset: Tick(30),
        },
        RenderClipKind::Audio {
            channel: 1,
            offset_frames: 50,
            audio: RenderClipAudio::default(),
        },
    ];
    let modes = [LaunchMode::Trigger, LaunchMode::Gate, LaunchMode::Toggle];
    let slots = (0..4_u32)
        .flat_map(|track| (0..3_u8).map(move |scene| (track, scene)))
        .map(|(track, scene)| {
            let at = track as usize + usize::from(scene);
            let content = match scene {
                2 => RenderLaunchContent::Stop,
                _ => RenderLaunchContent::Clip {
                    kind: kinds[at % 2],
                    length: Tick(100 + 37 * at as u64),
                },
            };
            RenderLaunchSlot {
                track: PlaylistTrackId(track),
                scene,
                mode: modes[at % 3],
                muted: false,
                content,
            }
        })
        .collect();
    case.song.performance = RenderPerformance {
        enabled: true,
        quantize: LaunchQuantize::Beat,
        slots,
    };
    let presses = (0..40_usize).map(|index| {
        let (track, scene) = (index as u32 * 7 % 4, (index % 3) as u8);
        let action = if index % 4 == 3 {
            Release(track, scene)
        } else {
            Launch(track, scene)
        };
        (index * 17, action)
    });
    case.script = std::iter::once((0, Song(true))).chain(presses).collect();
}

/// What a player does while a pattern loops.
fn live(case: &mut Case) {
    let mut script: Vec<(usize, Action)> = vec![(0, Play), (60, Tempo(151.5))];
    for index in 0..24_u32 {
        let (at, channel) = (20 + index as usize * 25, index % CHANNELS);
        let key = 48 + (index * 5 % 24) as u8;
        script.extend([
            (at, On(channel, key, 0.3 + index as f32 * 0.02)),
            (at + 3, Bend(channel, index as f32 / 12.0 - 1.0)),
            (at + 5, Pressure(channel, key, 0.8)),
            (at + 40, Off(channel, key)),
        ]);
    }
    script.extend([
        (200, MixerVolume(3, 0.2)),
        (260, Param(0, SYNTH_CUTOFF, 900.0)),
        (330, Position(77)),
        (600, Tempo(88.0)),
        (690, Stop),
    ]);
    script.sort_by_key(|(at, _)| *at);
    case.script = script;
}
