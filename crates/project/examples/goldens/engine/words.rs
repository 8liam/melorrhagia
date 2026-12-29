//! A compiled song as a list of 64-bit words, for `daw/parity/song_words.blood` to read back in the
//! same order. Counts come before their items, an option is a flag and then its value, floats keep
//! their bits, and an enum is the position of its variant.

use std::collections::HashMap;
use std::sync::Arc;

use studio_core::audio::{RenderLaunchContent, RenderPerformance};
use studio_core::{
    AutomationPoint, AutomationScale, ChannelVoice, CurvePoint, FormulaOp, Lfo, RenderAutomation,
    RenderAutomationTarget, RenderChannel, RenderClip, RenderClipAudio, RenderClipKind,
    RenderController, RenderControllerKind, RenderMarkerAction, RenderMixerTrack, RenderNote,
    RenderSong, SampleBuffer,
};

/// The words of a song, and its audio, which the words refer to by position.
#[derive(Default)]
pub struct Words {
    pub words: Vec<u64>,
    pub samples: Vec<Arc<SampleBuffer>>,
    known: HashMap<*const SampleBuffer, u64>,
}

impl Words {
    pub fn int(&mut self, value: impl Into<u64>) {
        self.words.push(value.into());
    }

    pub fn count(&mut self, value: usize) {
        self.words.push(value as u64);
    }

    pub fn float(&mut self, value: f32) {
        self.int(value.to_bits());
    }

    pub fn double(&mut self, value: f64) {
        self.int(value.to_bits());
    }

    pub fn list<T>(&mut self, items: &[T], mut each: impl FnMut(&mut Self, &T)) {
        self.count(items.len());
        for item in items {
            each(self, item);
        }
    }

    pub fn option<T>(&mut self, value: Option<T>, each: impl FnOnce(&mut Self, T)) {
        self.int(value.is_some());
        if let Some(value) = value {
            each(self, value);
        }
    }

    /// The position of `sample` in the audio, adding it the first time.
    pub fn sample(&mut self, sample: &Arc<SampleBuffer>) {
        let next = self.samples.len() as u64;
        let at = *self.known.entry(Arc::as_ptr(sample)).or_insert(next);
        if at == next {
            self.samples.push(Arc::clone(sample));
        }
        self.int(at);
    }

    pub fn song(&mut self, song: &RenderSong) {
        self.double(song.tempo.0);
        self.int(song.time_signature.numerator);
        self.int(song.time_signature.denominator);
        self.list(&song.channels, Self::channel);
        self.list(&song.patterns, |words, pattern| {
            words.int(pattern.length.0);
            words.list(&pattern.notes, Self::note);
        });
        self.list(&song.clips, Self::clip);
        self.list(&song.mixer, Self::track);
        self.int(song.song_length.0);
        self.option(song.loop_region, |words, region| {
            words.int(region.start.0);
            words.int(region.end.0);
        });
        self.list(&song.markers, |words, marker| {
            words.int(marker.at.0);
            let to = match marker.action {
                RenderMarkerAction::Skip { to } => Some(to),
                RenderMarkerAction::Pause => None,
            };
            words.option(to, |words, to| words.int(to.0));
        });
        self.list(&song.automation, Self::automation);
        self.list(&song.clip_buffers, Self::sample);
        self.list(&song.controllers, Self::controller);
        self.performance(&song.performance);
        self.list(&song.curves, |words, curve| {
            words.int(curve.key.pattern.0);
            words.int(curve.key.channel.0);
            words.int(curve.key.note.0);
            for points in [
                &curve.curves.bend,
                &curve.curves.pressure,
                &curve.curves.timbre,
            ] {
                words.list(points, |words, point: &CurvePoint| {
                    words.int(point.at.0);
                    words.float(point.value);
                });
            }
        });
    }

    fn channel(&mut self, channel: &RenderChannel) {
        self.option(channel.sample.as_ref(), Self::sample);
        self.int(channel.root_key);
        self.float(channel.volume);
        self.float(channel.pan);
        self.int(channel.muted);
        self.float(channel.pitch);
        self.int(channel.mixer_track);
        self.option(channel.instrument, Self::int);
        self.voice(&channel.voice);
        self.list(&channel.children, |words, child| words.int(*child));
    }

    fn voice(&mut self, voice: &ChannelVoice) {
        self.int(voice.cut);
        self.int(voice.cut_by);
        self.int(voice.mono);
        self.int(voice.porta);
        self.float(voice.slide_ms);
        self.int(voice.arp.direction as u64);
        self.int(voice.arp.range);
        self.int(voice.arp.time_ticks);
        self.float(voice.arp.gate);
        self.int(voice.arp.repeat);
        self.int(voice.arp.chord as u64);
        self.option(voice.note_target, |words, target| words.int(target.0));
    }

    fn note(&mut self, note: &RenderNote) {
        self.int(note.start.0);
        self.int(note.length.0);
        self.int(note.channel);
        self.int(note.key);
        self.float(note.velocity);
        self.float(note.release);
        self.float(note.pan);
        self.int(note.glide as u64);
        self.float(note.fine_pitch);
        self.option(note.curve, Self::int);
    }

    fn clip(&mut self, clip: &RenderClip) {
        self.int(clip.start.0);
        self.int(clip.end.0);
        self.clip_kind(&clip.kind);
    }

    fn clip_kind(&mut self, kind: &RenderClipKind) {
        match kind {
            RenderClipKind::Pattern { pattern, offset } => {
                self.int(0_u64);
                self.int(*pattern);
                self.int(offset.0);
            }
            RenderClipKind::Audio {
                channel,
                offset_frames,
                audio,
            } => {
                self.int(1_u64);
                self.int(*channel);
                self.int(*offset_frames);
                self.clip_audio(audio);
            }
        }
    }

    fn clip_audio(&mut self, audio: &RenderClipAudio) {
        self.option(audio.buffer, Self::int);
        self.int(audio.fades.fade_in.0);
        self.int(audio.fades.fade_out.0);
        self.int(audio.fades.fade_in_curve as u64);
        self.int(audio.fades.fade_out_curve as u64);
        self.int(audio.buffer_ppm);
        self.int(audio.speed_ppm);
        self.double(f64::from(audio.gain_millibels));
        self.int(audio.reverse);
    }

    fn track(&mut self, track: &RenderMixerTrack) {
        self.float(track.volume);
        self.float(track.pan);
        self.int(track.muted);
        self.int(track.solo);
        self.int(track.route_to);
        self.list(&track.effects, |words, effect| {
            words.option(*effect, |words, effect| {
                words.int(effect.slot);
                words.float(effect.mix);
                words.int(effect.enabled);
            });
        });
        self.list(&track.sends, |words, send| {
            words.option(*send, |words, send| {
                words.int(send.to);
                words.float(send.level);
                words.int(send.sidechain);
            });
        });
        self.int(track.stereo.phase_inverted);
        self.int(track.stereo.swap);
        self.float(track.stereo.separation);
    }

    fn points(&mut self, points: &[AutomationPoint]) {
        self.list(points, |words, point| {
            words.int(point.time.0);
            words.float(point.value);
            words.int(point.shape as u64);
            words.float(point.tension);
        });
    }

    fn automation(&mut self, lane: &RenderAutomation) {
        self.target(&lane.target);
        self.scale(&lane.scale);
        self.list(&lane.spans, |words, span| {
            words.int(span.start.0);
            words.int(span.end.0);
            words.int(span.offset.0);
            words.points(&span.points);
        });
    }

    fn target(&mut self, target: &RenderAutomationTarget) {
        let (kind, first, second) = match *target {
            RenderAutomationTarget::ChannelVolume(channel) => (0, u64::from(channel), 0),
            RenderAutomationTarget::ChannelPan(channel) => (1, u64::from(channel), 0),
            RenderAutomationTarget::ChannelPitch(channel) => (2, u64::from(channel), 0),
            RenderAutomationTarget::MixerVolume(track) => (3, u64::from(track), 0),
            RenderAutomationTarget::MixerPan(track) => (4, u64::from(track), 0),
            RenderAutomationTarget::MixerSend { track, to } => (5, u64::from(track), to.into()),
            RenderAutomationTarget::EffectMix { track, index } => {
                (6, u64::from(track), index.into())
            }
            RenderAutomationTarget::EffectEnabled { track, index } => {
                (7, u64::from(track), index.into())
            }
            RenderAutomationTarget::Processor { slot, param } => (8, slot.into(), param.0.into()),
            RenderAutomationTarget::Tempo => (9, 0, 0),
        };
        self.words.extend([kind, first, second]);
    }

    /// The range of a straight scale. A parameter's own scale has none: the reader takes the
    /// descriptor of the parameter that the target names.
    fn scale(&mut self, scale: &AutomationScale) {
        let range = match scale {
            AutomationScale::Linear { min, max } => Some((*min, *max)),
            AutomationScale::Param(_) => None,
        };
        self.option(range, |words, (min, max)| {
            words.double(min);
            words.double(max);
        });
    }

    fn controller(&mut self, controller: &RenderController) {
        match &controller.kind {
            RenderControllerKind::Peak {
                source,
                base,
                volume,
                tension,
                attack_ms,
                release_ms,
            } => {
                self.int(0_u64);
                self.int(*source);
                for value in [base, volume, tension, attack_ms, release_ms] {
                    self.float(*value);
                }
            }
            RenderControllerKind::Envelope {
                channel,
                points,
                sustain,
            } => {
                self.int(1_u64);
                self.option(*channel, Self::int);
                self.points(points);
                self.option(*sustain, Self::count);
            }
            RenderControllerKind::Keyboard {
                channel,
                key_low,
                key_high,
            } => {
                self.int(2_u64);
                self.option(*channel, Self::int);
                self.int(*key_low);
                self.int(*key_high);
            }
            RenderControllerKind::Formula { ops, inputs } => {
                self.int(3_u64);
                self.list(ops, Self::op);
                for input in inputs {
                    self.float(*input);
                }
            }
            RenderControllerKind::Xy { x, y } => {
                self.int(4_u64);
                self.float(*x);
                self.float(*y);
            }
        }
        self.lfo(&controller.lfo);
        self.list(&controller.targets, |words, target| {
            words.int(target.output);
            words.target(&target.target);
            words.scale(&target.scale);
            words.float(target.min);
            words.float(target.max);
            words.float(target.curve);
        });
    }

    fn lfo(&mut self, lfo: &Lfo) {
        self.int(lfo.shape as u64);
        self.float(lfo.speed_hz);
        self.option(lfo.sync_beats, Self::float);
        self.float(lfo.amount);
    }

    fn op(&mut self, op: &FormulaOp) {
        let (kind, value) = match *op {
            FormulaOp::Num(number) => (0, number.to_bits()),
            FormulaOp::Var(var) => (1, var as u64),
            FormulaOp::Call(func) => (2, func as u64),
            FormulaOp::Neg => (3, 0),
            FormulaOp::Add => (4, 0),
            FormulaOp::Sub => (5, 0),
            FormulaOp::Mul => (6, 0),
            FormulaOp::Div => (7, 0),
            FormulaOp::Rem => (8, 0),
            FormulaOp::Pow => (9, 0),
        };
        self.words.extend([kind, value]);
    }

    fn performance(&mut self, performance: &RenderPerformance) {
        self.int(performance.enabled);
        self.int(performance.quantize as u64);
        self.list(&performance.slots, |words, slot| {
            words.int(slot.track.0);
            words.int(slot.scene);
            words.int(slot.mode as u64);
            words.int(slot.muted);
            let clip = match &slot.content {
                RenderLaunchContent::Clip { kind, length } => Some((kind, length)),
                RenderLaunchContent::Stop => None,
            };
            words.option(clip, |words, (kind, length)| {
                words.clip_kind(kind);
                words.int(length.0);
            });
        });
    }
}
