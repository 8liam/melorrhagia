//! What happens to a song while it plays, in a form that goes into a file.

use studio_core::audio::LaunchTarget;
use studio_core::{
    Bpm, EngineCommand, ExpressionKind, MixerParam, PlayMode, PlaylistTrackId, Tick,
};
use studio_plugin::ParamId;

use super::words::Words;

#[derive(Clone, Copy)]
pub enum Action {
    Play,
    Stop,
    Song(bool),
    Metronome(bool),
    /// Count-in bars, and whether it loops over the selection.
    Record(u8, bool),
    On(u32, u8, f32),
    Off(u32, u8),
    Bend(u32, f32),
    Pressure(u32, u8, f32),
    Tempo(f64),
    Position(u64),
    Launch(u32, u8),
    Release(u32, u8),
    Param(u32, u32, f64),
    MixerVolume(u16, f32),
    Solo(u16, bool),
}

impl Action {
    pub fn command(self) -> EngineCommand {
        let slot = |track, scene| LaunchTarget::Slot {
            track: PlaylistTrackId(track),
            scene,
        };
        match self {
            Self::Play => EngineCommand::Play,
            Self::Stop => EngineCommand::Stop,
            Self::Song(true) => EngineCommand::SetPlayMode(PlayMode::Song),
            Self::Song(false) => EngineCommand::SetPlayMode(PlayMode::Pattern),
            Self::Metronome(on) => EngineCommand::SetMetronome(on),
            Self::Record(count_in_bars, loop_song) => EngineCommand::StartRecording {
                count_in_bars,
                loop_song,
            },
            Self::On(channel, key, velocity) => EngineCommand::NoteOn {
                channel,
                key,
                velocity,
            },
            Self::Off(channel, key) => EngineCommand::NoteOff { channel, key },
            Self::Bend(channel, value) => EngineCommand::PitchBend { channel, value },
            Self::Pressure(channel, key, value) => EngineCommand::NoteExpression {
                channel,
                key,
                kind: ExpressionKind::Pressure,
                value,
            },
            Self::Tempo(bpm) => EngineCommand::SetTempo(Bpm(bpm)),
            Self::Position(tick) => EngineCommand::SetPosition(Tick(tick)),
            Self::Launch(track, scene) => EngineCommand::Launch {
                target: slot(track, scene),
                quantize: None,
            },
            Self::Release(track, scene) => EngineCommand::ReleaseLaunch {
                target: slot(track, scene),
            },
            Self::Param(slot, param, value) => EngineCommand::SetProcessorParam {
                slot,
                param: ParamId(param),
                value,
            },
            Self::MixerVolume(track, value) => EngineCommand::SetMixerParam {
                track,
                param: MixerParam::Volume,
                value,
            },
            Self::Solo(track, on) => EngineCommand::SetMixerParam {
                track,
                param: MixerParam::Solo,
                value: f32::from(u8::from(on)),
            },
        }
    }

    /// Always four words: which one, two whole numbers and a float.
    pub fn write(self, words: &mut Words) {
        let (kind, first, second, value) = match self {
            Self::Play => (0, 0, 0, 0.0),
            Self::Stop => (1, 0, 0, 0.0),
            Self::Song(on) => (2, u64::from(on), 0, 0.0),
            Self::Metronome(on) => (3, u64::from(on), 0, 0.0),
            Self::Record(bars, looped) => (4, bars.into(), u64::from(looped), 0.0),
            Self::On(channel, key, velocity) => {
                (5, channel.into(), key.into(), f64::from(velocity))
            }
            Self::Off(channel, key) => (6, channel.into(), key.into(), 0.0),
            Self::Bend(channel, value) => (7, channel.into(), 0, f64::from(value)),
            Self::Pressure(channel, key, value) => {
                (8, channel.into(), key.into(), f64::from(value))
            }
            Self::Tempo(bpm) => (9, 0, 0, bpm),
            Self::Position(tick) => (10, tick, 0, 0.0),
            Self::Launch(track, scene) => (11, track.into(), scene.into(), 0.0),
            Self::Release(track, scene) => (12, track.into(), scene.into(), 0.0),
            Self::Param(slot, param, value) => (13, slot.into(), param.into(), value),
            Self::MixerVolume(track, value) => (14, track.into(), 0, f64::from(value)),
            Self::Solo(track, on) => (15, track.into(), u64::from(on), 0.0),
        };
        words.words.extend([kind, first, second, value.to_bits()]);
    }
}
