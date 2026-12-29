//! Repeatable chance. A mark asks its seed instead of a clock or a generator.

use std::hash::{Hash, Hasher};

use super::config::{FNV_OFFSET, FNV_PRIME, MIX_A, MIX_B, MIX_STEP};

/// Where the shape of a mark comes from. Make it from the id of what the mark
/// stands for, never from a position or a time, or it crawls.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(u64);

/// FNV-1a, which gives the same number in every build. The hasher of the
/// standard library does not promise that.
struct Fnv(u64);

impl Hasher for Fnv {
    fn finish(&self) -> u64 {
        self.0
    }

    fn write(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(FNV_PRIME);
        }
    }
}

impl Seed {
    /// The seed of anything with an id, as in `Seed::of(clip.id)` or
    /// `Seed::of(("rack", index))`.
    pub fn of(id: impl Hash) -> Self {
        let mut hasher = Fnv(FNV_OFFSET);
        id.hash(&mut hasher);
        Self(hasher.finish())
    }

    /// Another seed for part `index` of the same mark.
    pub const fn part(self, index: u64) -> Self {
        Self(self.mixed(index))
    }

    /// SplitMix64 over the seed and an index.
    const fn mixed(self, index: u64) -> u64 {
        let mut z = self.0 ^ index.wrapping_add(1).wrapping_mul(MIX_STEP);
        z = (z ^ (z >> 30)).wrapping_mul(MIX_A);
        z = (z ^ (z >> 27)).wrapping_mul(MIX_B);
        z ^ (z >> 31)
    }

    /// Roll number `index`, from 0 to just under 1.
    pub fn roll(self, index: u64) -> f32 {
        const STEPS: u32 = 1 << 24;
        (self.mixed(index) >> 40) as f32 / STEPS as f32
    }

    /// Roll number `index`, between two numbers.
    pub(super) fn between(self, index: u64, low: f32, high: f32) -> f32 {
        low + (high - low) * self.roll(index)
    }

    /// One of `items`. `None` only when there are none.
    pub(super) fn pick<T>(self, index: u64, items: &[T]) -> Option<&T> {
        let last = items.len().checked_sub(1)?;
        items.get(((self.roll(index) * items.len() as f32) as usize).min(last))
    }

    /// Smooth noise along a line, between -1 and 1, with a knot every unit.
    pub(super) fn wander(self, at: f32) -> f32 {
        let knot = at.floor();
        let share = at - knot;
        let ease = share * share * (3.0 - 2.0 * share);
        let value = |knot: f32| self.roll(knot as i64 as u64) * 2.0 - 1.0;
        let (from, to) = (value(knot), value(knot + 1.0));
        from + (to - from) * ease
    }
}
