use bevy::prelude::*;

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameClock {
    pub day: u32,
}

impl GameClock {
    pub fn advance_day(&mut self) {
        self.day += 1;
    }

    pub fn date_parts(self) -> (u32, u8, u8) {
        civil_date(self.day)
    }

    /// Month index 0..=11, same as `getSimDateParts`.
    pub fn month_index(self) -> u8 {
        self.date_parts().1 - 1
    }

    pub fn is_month_end(self) -> bool {
        self.day > 0 && self.day.is_multiple_of(30)
    }
}

fn civil_date(day: u32) -> (u32, u8, u8) {
    let mut remaining = day;
    let mut year = 2026;
    loop {
        let year_days = if is_leap(year) { 366 } else { 365 };
        if remaining < year_days {
            break;
        }
        remaining -= year_days;
        year += 1;
    }
    let month_lengths = [
        31,
        if is_leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    for (month, length) in (1..).zip(month_lengths) {
        if remaining < length {
            return (year, month, (remaining + 1) as u8);
        }
        remaining -= length;
    }
    (year, 12, 31)
}

fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_zero_is_the_first_of_january() {
        assert_eq!(GameClock { day: 0 }.date_parts(), (2026, 1, 1));
    }

    #[test]
    fn day_thirty_is_still_january_and_closes_the_month() {
        let clock = GameClock { day: 30 };
        assert_eq!(clock.date_parts(), (2026, 1, 31));
        assert!(clock.is_month_end());
        assert_eq!(GameClock { day: 31 }.date_parts(), (2026, 2, 1));
        assert!(!GameClock { day: 31 }.is_month_end());
    }
}
