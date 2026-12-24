use bevy::prelude::*;

/// Featured nations on the React start screen, in the same order.
pub const FEATURED_NATIONS: [&str; 12] = [
    "380", "840", "156", "276", "250", "826", "643", "804", "392", "356", "076", "792",
];

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PlayPhase {
    #[default]
    Menu,
    Running,
}

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MapView {
    #[default]
    Globe,
    Map,
}

/// Modo di colorazione della mappa (dock in `ui.rs`, recolor in
/// `countries.rs`). Default `Politica` = colori di spawn invariati.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum MapMode {
    #[default]
    Politica,
    PilProCapite,
    Energia,
    Debito,
}

impl MapMode {
    pub const ALL: [Self; 4] = [
        Self::Politica,
        Self::PilProCapite,
        Self::Energia,
        Self::Debito,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Politica => "Politica",
            Self::PilProCapite => "PIL pro capite",
            Self::Energia => "Energia",
            Self::Debito => "Debito",
        }
    }

    /// Riga di legenda testuale mostrata nel dock per il modo attivo.
    pub fn legend(self) -> &'static str {
        match self {
            Self::Politica => "Colori politici per nazione",
            Self::PilProCapite => "PIL pro capite: <10k / 10-30k / >30k $",
            Self::Energia => "Energia: <97% / 97-100% / >=100%",
            Self::Debito => "Debito/PIL: <60% / 60-100% / >100%",
        }
    }
}

#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GameClock {
    pub day: u32,
}

/// Velocita' del tempo continuo (parita' HUD web, `SPEED_INTERVALS` in
/// `src/App.tsx`). Vive in una risorsa separata da `GameClock` perche'
/// `economy.rs` costruisce letterali `GameClock { day }` e non va toccato.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GameSpeed {
    #[default]
    Paused,
    X1,
    X2,
    X4,
    X8,
}

/// Secondi reali per giorno a ciascuna velocita' (come `SPEED_INTERVALS` web).
pub const SECS_PER_DAY_X1: f32 = 0.85;
pub const SECS_PER_DAY_X2: f32 = 0.42;
pub const SECS_PER_DAY_X4: f32 = 0.185;
pub const SECS_PER_DAY_X8: f32 = 0.075;
/// Tetto al delta accumulato per frame: un padre lungo (sospensione,
/// hitch) non deve scaricare decine di giorni in un colpo solo.
pub const MAX_FRAME_SECS: f32 = 1.0;

impl GameSpeed {
    pub const ALL: [Self; 5] = [Self::Paused, Self::X1, Self::X2, Self::X4, Self::X8];

    pub fn label(self) -> &'static str {
        match self {
            Self::Paused => "Pausa",
            Self::X1 => "1x",
            Self::X2 => "2x",
            Self::X4 => "4x",
            Self::X8 => "8x",
        }
    }

    /// Secondi per giorno, `None` in pausa.
    pub fn secs_per_day(self) -> Option<f32> {
        match self {
            Self::Paused => None,
            Self::X1 => Some(SECS_PER_DAY_X1),
            Self::X2 => Some(SECS_PER_DAY_X2),
            Self::X4 => Some(SECS_PER_DAY_X4),
            Self::X8 => Some(SECS_PER_DAY_X8),
        }
    }
}

/// Stato del tempo continuo: velocita' scelta in HUD + residuo accumulato.
/// Default `Paused` = comportamento storico (solo step manuali da footer).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ClockSpeed {
    pub speed: GameSpeed,
    pub carry_secs: f32,
}

impl ClockSpeed {
    pub fn set_speed(&mut self, speed: GameSpeed) {
        // Cambio velocita' azzera il residuo: niente giorno immediato
        // dal resto accumulato col vecchio intervallo.
        self.speed = speed;
        self.carry_secs = 0.0;
    }
}

/// Logica pura di accumulo: giorni interi maturati da `delta_secs` piu'
/// il residuo `carry_secs`, e il nuovo residuo. In pausa (o con delta
/// non valido) nessun giorno e il residuo resta invariato.
pub fn days_due(delta_secs: f32, speed: GameSpeed, carry_secs: f32) -> (u32, f32) {
    let Some(interval) = speed.secs_per_day() else {
        return (0, carry_secs);
    };
    if !delta_secs.is_finite() || delta_secs <= 0.0 {
        return (0, carry_secs);
    }
    let total = carry_secs.max(0.0) + delta_secs;
    let days = (total / interval).floor() as u32;
    (days, total - days as f32 * interval)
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

    #[test]
    fn paused_never_accumulates_days() {
        assert_eq!(days_due(60.0, GameSpeed::Paused, 0.5), (0, 0.5));
    }

    #[test]
    fn carry_accumulates_across_frames_until_a_full_day() {
        let (days, carry) = days_due(0.02, GameSpeed::X8, 0.0);
        assert_eq!(days, 0);
        assert!((carry - 0.02).abs() < 1e-6);
        let (days, carry) = days_due(0.2, GameSpeed::X8, carry);
        assert_eq!(days, 2); // 0.22s / 0.075s = 2 giorni, residuo 0.07s
        assert!((carry - 0.07).abs() < 1e-5);
    }

    #[test]
    fn x1_interval_matches_web_speed_table() {
        let (days, carry) = days_due(2.0, GameSpeed::X1, 0.0);
        assert_eq!(days, 2); // 2.0s / 0.85s
        assert!((carry - 0.3).abs() < 1e-5);
        assert_eq!(GameSpeed::X8.secs_per_day(), Some(SECS_PER_DAY_X8));
        assert_eq!(GameSpeed::Paused.secs_per_day(), None);
    }

    #[test]
    fn changing_speed_resets_the_carry() {
        let mut state = ClockSpeed::default();
        assert_eq!(state.speed, GameSpeed::Paused);
        state.carry_secs = 0.8;
        state.set_speed(GameSpeed::X8);
        assert_eq!(state.speed, GameSpeed::X8);
        assert_eq!(state.carry_secs, 0.0);
    }
}
