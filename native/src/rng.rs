//! Random sequence of the running game: one state, saved with it.

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::Resource;

/// xorshift64. The state is never zero: zero is the fixed point of xorshift.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct SimRng {
    state: u64,
}

impl Default for SimRng {
    fn default() -> Self {
        Self::fresh(0)
    }
}

impl SimRng {
    /// Zero means "no saved state" (saves older than 1.6.0): it gets a fresh seed.
    pub fn from_state(state: u64) -> Self {
        if state == 0 {
            Self::default()
        } else {
            Self { state }
        }
    }

    /// Seed for a new game. The previous state is mixed in, so two games started
    /// within one tick of the system clock still differ.
    pub fn reseed(&mut self) {
        *self = Self::fresh(self.state);
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    /// Next value in `[0, 1)`.
    pub fn roll(&mut self) -> f64 {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        (self.state >> 11) as f64 / (1u64 << 53) as f64
    }

    fn fresh(previous: u64) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_nanos() as u64);
        Self {
            state: mix(nanos ^ previous).max(1),
        }
    }
}

/// SplitMix64 finalizer: close clock readings give unrelated seeds.
fn mix(mut value: u64) -> u64 {
    value = value.wrapping_add(0x9E37_79B9_7F4A_7C15);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^ (value >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_games_use_different_seeds() {
        let mut rng = SimRng::default();
        let mut seen = std::collections::BTreeSet::new();
        for _ in 0..1000 {
            rng.reseed();
            assert_ne!(rng.state(), 0);
            assert!(seen.insert(rng.state()));
        }
    }

    #[test]
    fn a_missing_state_is_replaced_and_a_saved_one_is_kept() {
        assert_ne!(SimRng::from_state(0).state(), 0);
        assert_eq!(SimRng::from_state(42).state(), 42);
    }
}
