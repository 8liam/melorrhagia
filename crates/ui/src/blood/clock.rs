//! How hard the app bleeds right now. The app feeds the clock while the
//! transport runs, and widgets read it when they paint. The clock never asks
//! for a frame, so a window where nothing plays draws nothing.

use gpui::{App, Bounds, Global, Pixels, Window, point, px};
use studio_core::Bleeding;

use super::config::*;
use super::marks::splat;
use super::seed::Seed;
use super::types::Shade;
use crate::theme::theme;

/// What the engine reports, once for each poll.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vitals {
    /// Whether the transport runs.
    pub playing: bool,
    /// Peak of the master output, linear.
    pub level: f32,
    /// How far into the current beat the song is, from 0 to 1.
    pub beat: f32,
}

/// What widgets move by. All of it is 0 or stands still when nothing plays,
/// when the user picked Dry and when motion is reduced.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Pulse {
    /// Whether blood moves at all.
    pub flowing: bool,
    /// Output level from 0 to 1, quick to rise and slow to fall. 0 on Seep.
    pub level: f32,
    /// 1 on the beat, falling to 0 before the next. 0 on Seep.
    pub beat: f32,
    /// Seconds of flow so far, for [`super::Drips::time`]. Runs slower on Seep.
    pub time: f32,
}

/// Blood on the glass after the master clipped.
#[derive(Debug, Clone, Copy)]
struct Spatter {
    index: u64,
    born: f32,
}

/// The user's pick, apart from the clock, so that watching it costs nothing
/// while a song plays.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BleedingStatus(pub Bleeding);

impl Global for BleedingStatus {}

#[derive(Debug, Default)]
struct Clock {
    pulse: Pulse,
    spatters: Vec<Spatter>,
    thrown: u64,
}

impl Global for Clock {}

impl Clock {
    /// Steps of fading a spatter still has to go through.
    fn left(&self, spatter: &Spatter) -> f32 {
        let age = (self.pulse.time - spatter.born) / SPATTER_LIFE;
        ((1.0 - age) * SPATTER_FADES).ceil()
    }

    /// Changes only when the spatters look different.
    fn glass(&self) -> (u64, usize, f32) {
        let steps = self.spatters.iter().map(|spatter| self.left(spatter)).sum();
        (self.thrown, self.spatters.len(), steps)
    }

    fn feed(&mut self, vitals: Vitals, seconds: f32, bleeding: Bleeding) {
        let strength = match bleeding {
            Bleeding::Dry => None,
            Bleeding::Seep => Some(SEEP),
            Bleeding::Hemorrhage => Some(HEMORRHAGE),
        };
        let Some((force, speed)) = strength.filter(|_| vitals.playing) else {
            self.pulse = Pulse {
                time: self.pulse.time,
                ..Pulse::default()
            };
            self.spatters.clear();
            return;
        };
        let seconds = seconds.clamp(0.0, MAX_FEED_SECONDS);
        let fallen = self.pulse.level - LEVEL_FALL * seconds;
        let time = self.pulse.time + seconds * speed;
        self.pulse = Pulse {
            flowing: true,
            level: (vitals.level * force).clamp(0.0, 1.0).max(fallen),
            beat: force * (-BEAT_FALL * vitals.beat.clamp(0.0, 1.0)).exp(),
            time,
        };
        self.spatters
            .retain(|spatter| time - spatter.born < SPATTER_LIFE);
        let rested = self
            .spatters
            .last()
            .is_none_or(|last| time - last.born >= SPATTER_SECONDS);
        if bleeding == Bleeding::Hemorrhage
            && vitals.level >= CLIPPING_LEVEL
            && rested
            && self.spatters.len() < MAX_SPATTERS
        {
            self.spatters.push(Spatter {
                index: self.thrown,
                born: time,
            });
            self.thrown += 1;
        }
    }
}

/// Moves the clock by `seconds`. Call it for each engine poll. Does nothing
/// while the transport stays stopped. Returns whether what [`spatter`] paints
/// changed.
pub fn feed(vitals: Vitals, seconds: f32, cx: &mut App) -> bool {
    let bleeding = bleeding(cx);
    let flowing = |clock: &Clock| clock.pulse.flowing;
    if !vitals.playing && !cx.try_global::<Clock>().is_some_and(flowing) {
        return false;
    }
    let clock = cx.default_global::<Clock>();
    let before = clock.glass();
    clock.feed(vitals, seconds, bleeding);
    clock.glass() != before
}

/// How hard to bleed in this frame.
pub fn pulse(cx: &App) -> Pulse {
    let pulse = cx.try_global::<Clock>().map(|clock| clock.pulse);
    let pulse = pulse.unwrap_or_default();
    if cx.reduce_motion() {
        return Pulse {
            time: pulse.time,
            ..Pulse::default()
        };
    }
    pulse
}

/// The user's pick in Options > Appearance > Bleeding.
pub fn bleeding(cx: &App) -> Bleeding {
    cx.try_global::<BleedingStatus>()
        .map(|status| status.0)
        .unwrap_or_default()
}

/// Changes how much moves, and repaints every window.
pub fn set_bleeding(bleeding: Bleeding, cx: &mut App) {
    cx.set_global(BleedingStatus(bleeding));
    cx.default_global::<Clock>()
        .feed(Vitals::default(), 0.0, bleeding);
    cx.refresh_windows();
}

/// Paints what the master threw on the glass when it clipped: drops that cling
/// to the left and right edges of `bounds` and fade. They reach a few pixels
/// in, so no control is covered.
pub fn spatter(bounds: Bounds<Pixels>, window: &mut Window, cx: &App) {
    let Some(clock) = cx.try_global::<Clock>() else {
        return;
    };
    if cx.reduce_motion() || clock.spatters.is_empty() {
        return;
    }
    let ink = Shade::Arterial.ink(&theme(cx).colors);
    for spatter in &clock.spatters {
        let seed = Seed::of(("spatter", spatter.index));
        // Few steps, since each strength is a sheet of its own.
        let left = clock.left(spatter) / SPATTER_FADES;
        let side = if seed.roll(1) < 0.5 {
            bounds.left()
        } else {
            bounds.right()
        };
        let (high, low) = SPATTER_HEIGHTS;
        let at = point(
            side,
            bounds.top() + bounds.size.height * seed.between(2, high, low),
        );
        let across = px(seed.between(3, SPATTER_SIZE.0, SPATTER_SIZE.1));
        splat(at, across, ink.opacity(left * SPATTER_ALPHA), seed, window);
    }
}

/// Spatters on the glass now.
#[cfg(test)]
pub(super) fn thrown(cx: &App) -> usize {
    cx.try_global::<Clock>()
        .map_or(0, |clock| clock.spatters.len())
}
