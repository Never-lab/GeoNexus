use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq)]
pub struct GameClock {
    pub year: u32,
    pub month: u8,
}

impl Default for GameClock {
    fn default() -> Self {
        Self {
            year: 2026,
            month: 1,
        }
    }
}

impl GameClock {
    pub fn advance_month(&mut self) {
        if self.month >= 12 {
            self.month = 1;
            self.year += 1;
        } else {
            self.month += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn december_rolls_into_january() {
        let mut clock = GameClock {
            year: 2026,
            month: 12,
        };
        clock.advance_month();
        assert_eq!(
            clock,
            GameClock {
                year: 2027,
                month: 1
            }
        );
    }
}
