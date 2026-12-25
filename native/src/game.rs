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
    Clima,
    Blocco,
}

impl MapMode {
    pub const ALL: [Self; 6] = [
        Self::Politica,
        Self::PilProCapite,
        Self::Energia,
        Self::Debito,
        Self::Clima,
        Self::Blocco,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Politica => "Politica",
            Self::PilProCapite => "PIL pro capite",
            Self::Energia => "Energia",
            Self::Debito => "Debito",
            Self::Clima => "Clima",
            Self::Blocco => "Blocco",
        }
    }

    /// Riga di legenda testuale mostrata nel dock per il modo attivo.
    pub fn legend(self) -> &'static str {
        match self {
            Self::Politica => "Colori politici per nazione",
            Self::PilProCapite => "PIL pro capite: <10k / 10-30k / >30k $",
            Self::Energia => "Energia: <97% / 97-100% / >=100%",
            Self::Debito => "Debito/PIL: <60% / 60-100% / >100%",
            Self::Clima => "Siccità: <0.2 / 0.2-0.5 / >0.5",
            Self::Blocco => "Blocco: occidentale / orientale / non allineato",
        }
    }

    /// Modello puro della legenda dock: campioni discreti per Politica/Blocco,
    /// barra gradiente con gli stop reali di `countries::paint_color` per le
    /// viste tematiche. Etichette allineate con `legend()`.
    pub fn legend_model(self) -> MapLegendModel {
        const POLITICAL_SAMPLE_ISOS: [&str; 4] = ["380", "840", "156", "643"];
        match self {
            Self::Politica => discrete_legend(
                POLITICAL_SAMPLE_ISOS
                    .into_iter()
                    .map(|iso| (crate::countries::nation_rgb(iso), ""))
                    .collect(),
            ),
            Self::PilProCapite => gradient_legend(
                (0.0, 60.0),
                crate::countries::GDP_PER_CAPITA_THRESHOLDS,
                crate::countries::GDP_PER_CAPITA_COLORS,
                ["<10k", "10-30k", ">30k $"],
            ),
            Self::Energia => gradient_legend(
                (0.9, 1.1),
                crate::countries::ENERGY_THRESHOLDS,
                crate::countries::ENERGY_COLORS,
                ["<97%", "97-100%", ">=100%"],
            ),
            Self::Debito => gradient_legend(
                (0.0, 150.0),
                crate::countries::DEBT_THRESHOLDS,
                crate::countries::DEBT_COLORS,
                ["<60%", "60-100%", ">100%"],
            ),
            Self::Clima => gradient_legend(
                (0.0, 1.0),
                crate::countries::DROUGHT_THRESHOLDS,
                crate::countries::DROUGHT_COLORS,
                ["<0.2", "0.2-0.5", ">0.5"],
            ),
            Self::Blocco => discrete_legend(vec![
                (
                    crate::countries::bloc_rgb(crate::blocs::BlocId::Western),
                    crate::blocs::BlocId::Western.label(),
                ),
                (
                    crate::countries::bloc_rgb(crate::blocs::BlocId::Eastern),
                    crate::blocs::BlocId::Eastern.label(),
                ),
                (
                    crate::countries::bloc_rgb(crate::blocs::BlocId::Nonaligned),
                    crate::blocs::BlocId::Nonaligned.label(),
                ),
                (crate::countries::NO_DATA_COLOR, "N/D"),
            ]),
        }
    }
}

/// Tipo di legenda mostrata nel dock per il modo attivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapLegendKind {
    /// Campioni colorati discreti (Politica, Blocco).
    Discrete,
    /// Barra gradiente costruita sugli stop reali delle fasce.
    Gradient,
}

/// Singolo campione/stop della legenda: colore reale + etichetta fascia.
#[derive(Debug, Clone, PartialEq)]
pub struct MapLegendStop {
    /// Posizione normalizzata 0..=1 sulla barra (ordine per i campioni).
    pub position: f32,
    /// Colore RGB reale della fascia (stessa fonte di `countries::paint_color`).
    pub color: [u8; 3],
    /// Etichetta breve della fascia; vuota per i campioni senza etichetta.
    pub label: &'static str,
}

/// Modello puro della legenda per il modo attivo (testabile senza UI).
#[derive(Debug, Clone, PartialEq)]
pub struct MapLegendModel {
    pub kind: MapLegendKind,
    pub stops: Vec<MapLegendStop>,
}

/// Costruisce gli stop di una legenda a gradiente dalle soglie e dai colori
/// reali delle tre fasce. Ogni stop e' al centro della propria fascia nel
/// range di visualizzazione `range = (min, max)`.
fn gradient_legend(
    range: (f64, f64),
    thresholds: [f64; 2],
    colors: [[u8; 3]; 3],
    labels: [&'static str; 3],
) -> MapLegendModel {
    let (lo, hi) = range;
    let span = (hi - lo).max(f64::EPSILON);
    let centers = [
        (lo + thresholds[0]) * 0.5,
        (thresholds[0] + thresholds[1]) * 0.5,
        (thresholds[1] + hi) * 0.5,
    ];
    let stops = centers
        .into_iter()
        .zip(colors)
        .zip(labels)
        .map(|((center, color), label)| MapLegendStop {
            position: ((center - lo) / span).clamp(0.0, 1.0) as f32,
            color,
            label,
        })
        .collect();
    MapLegendModel {
        kind: MapLegendKind::Gradient,
        stops,
    }
}

/// Costruisce una legenda a campioni discreti con posizioni equidistanti.
fn discrete_legend(stops: Vec<([u8; 3], &'static str)>) -> MapLegendModel {
    let last = stops.len().saturating_sub(1).max(1) as f32;
    let stops = stops
        .into_iter()
        .enumerate()
        .map(|(index, (color, label))| MapLegendStop {
            position: index as f32 / last,
            color,
            label,
        })
        .collect();
    MapLegendModel {
        kind: MapLegendKind::Discrete,
        stops,
    }
}

/// Colore interpolato lungo gli stop ordinati della legenda (`t` in 0..=1).
pub fn legend_gradient_color(stops: &[MapLegendStop], t: f32) -> [u8; 3] {
    let Some(first) = stops.first() else {
        return crate::countries::NO_DATA_COLOR;
    };
    let t = t.clamp(0.0, 1.0);
    if t <= first.position {
        return first.color;
    }
    for pair in stops.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if t <= b.position {
            let span = (b.position - a.position).max(f32::EPSILON);
            let mix = ((t - a.position) / span).clamp(0.0, 1.0);
            return [
                lerp_u8(a.color[0], b.color[0], mix),
                lerp_u8(a.color[1], b.color[1], mix),
                lerp_u8(a.color[2], b.color[2], mix),
            ];
        }
    }
    stops.last().map_or(first.color, |stop| stop.color)
}

fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

/// Contextual dock legend: names the active view (globe vs flat map), keeps
/// the color-mode explanation and, on the globe, the plant marker layer state.
/// `hovered_name` is appended when the pointer is over a nation.
pub fn view_legend_detail(
    view: MapView,
    mode: MapMode,
    markers_visible: bool,
    hovered_name: Option<&str>,
) -> String {
    let mut text = match view {
        MapView::Map => format!("Mappa 2D · {}", mode.legend()),
        MapView::Globe => format!(
            "Globo 3D · rilievi e confini · {} · centrali {}",
            mode.legend(),
            if markers_visible {
                "visibili"
            } else {
                "nascoste"
            }
        ),
    };
    if let Some(name) = hovered_name {
        text.push_str(" · ");
        text.push_str(name);
    }
    text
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
/// Continuous simulation time in days: whole days elapsed plus the
/// fraction of the current day accumulated in `ClockSpeed::carry_secs`.
/// In pause the fraction is frozen (the world does not advance), so
/// anything driven by this clock — trade ships/planes — stays still
/// exactly when the simulation does, and speeds up with 2x/4x/8x.
/// Manual day steps move it by whole days via `GameClock::day`.
pub fn sim_days(clock: &GameClock, speed: &ClockSpeed) -> f64 {
    let frac = match speed.speed.secs_per_day() {
        Some(interval) if interval > 0.0 => (speed.carry_secs / interval) as f64,
        _ => 0.0,
    };
    clock.day as f64 + frac.clamp(0.0, 1.0)
}

/// How many *vehicle* days a span of `sim_delta_days` simulation days is
/// worth to the decorative ship/plane icons. They follow the simulation
/// flow (frozen in pause/gates, full days on manual steps) but not
/// linearly: at 8x the world runs 11.3x faster than 1x and a ship would
/// cross the screen like a Formula 1 car. Above 2.5x the 1x rate the
/// icons stop accelerating, so 4x and 8x look the same on the map while
/// the simulation itself keeps its own pace.
pub fn vehicle_days_delta(sim_delta_days: f64, speed: GameSpeed) -> f64 {
    let delta = sim_delta_days.max(0.0);
    let Some(interval) = speed.secs_per_day() else {
        // Paused: continuous time is frozen, but a manual day step still
        // counts in full.
        return delta;
    };
    let rate_ratio = SECS_PER_DAY_X1 / interval; // 1x=1, 2x≈2, 4x≈4.6, 8x≈11.3
    delta * (2.5 / rate_ratio as f64).min(1.0)
}

/// Per-system accumulator turning `sim_days` into icon time. Kept in a
/// Bevy `Local` by each move system (ships, planes) so no shared resource
/// or system ordering is needed; it advances every frame even with no
/// icons alive, so spawns never jump.
#[derive(Default)]
pub struct IconTempo {
    last_sim: f64,
    days: f64,
}

impl IconTempo {
    pub fn advance(&mut self, now_sim_days: f64, speed: GameSpeed) -> f64 {
        self.days += vehicle_days_delta(now_sim_days - self.last_sim, speed);
        self.last_sim = now_sim_days;
        self.days
    }

    /// Reduced animations: hold icon time but keep tracking the simulation
    /// clock, so re-enabling animations never produces a time jump.
    pub fn freeze(&mut self, now_sim_days: f64) -> f64 {
        self.last_sim = now_sim_days;
        self.days
    }

    #[cfg(test)]
    pub fn days(&self) -> f64 {
        self.days
    }
}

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
    fn sim_days_freezes_in_pause_and_flows_at_speed() {
        let clock = GameClock { day: 10 };
        // Paused: frozen at the whole day, carry ignored.
        let paused = ClockSpeed {
            speed: GameSpeed::Paused,
            carry_secs: 0.4,
        };
        assert_eq!(sim_days(&clock, &paused), 10.0);
        // X1 with half a day accumulated in the carry.
        let x1 = ClockSpeed {
            speed: GameSpeed::X1,
            carry_secs: SECS_PER_DAY_X1 * 0.5,
        };
        assert!((sim_days(&clock, &x1) - 10.5).abs() < 1e-6);
        // Manual step: whole days move it even while paused.
        assert_eq!(sim_days(&GameClock { day: 11 }, &paused), 11.0);
    }

    #[test]
    fn vehicle_days_delta_caps_the_8x_rush_but_not_1x_or_steps() {
        // 1x: icons advance in lockstep with the simulation.
        assert!((vehicle_days_delta(3.0, GameSpeed::X1) - 3.0).abs() < 1e-9);
        // 8x the sim rate is 11.3x; icons take only 2.5x the 1x pace, so
        // per real second they move 2.5/11.3 of the sim delta.
        let at_x8 = vehicle_days_delta(11.3, GameSpeed::X8);
        assert!(at_x8 > 2.4 && at_x8 < 2.6, "x8 vehicle days: {at_x8}");
        // Paused manual step still counts a full day.
        assert_eq!(vehicle_days_delta(1.0, GameSpeed::Paused), 1.0);
        // Clock resets (new game) never run the icons backwards.
        assert_eq!(vehicle_days_delta(-5.0, GameSpeed::X1), 0.0);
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

    #[test]
    fn icon_tempo_freeze_holds_days_without_jump_on_resume() {
        let mut tempo = IconTempo::default();
        let after_one = tempo.advance(1.0, GameSpeed::X1);
        assert!((after_one - 1.0).abs() < 1e-9);
        let frozen = tempo.freeze(5.0);
        assert_eq!(frozen, after_one);
        assert_eq!(tempo.days(), after_one);
        // Resuming after the freeze only counts the delta since freeze.
        let resumed = tempo.advance(6.0, GameSpeed::X1);
        assert!((resumed - 2.0).abs() < 1e-9);
    }

    #[test]
    fn map_legend_models_cover_all_six_modes() {
        for mode in MapMode::ALL {
            let model = mode.legend_model();
            assert!(!model.stops.is_empty(), "{mode:?} needs legend stops");
            match mode {
                MapMode::Politica | MapMode::Blocco => {
                    assert_eq!(model.kind, MapLegendKind::Discrete, "{mode:?}");
                    for (index, stop) in model.stops.iter().enumerate() {
                        assert!(
                            (0.0..=1.0).contains(&stop.position),
                            "{mode:?} stop {index} position {}",
                            stop.position
                        );
                    }
                }
                _ => {
                    assert_eq!(model.kind, MapLegendKind::Gradient, "{mode:?}");
                    assert_eq!(model.stops.len(), 3, "{mode:?}");
                    for pair in model.stops.windows(2) {
                        assert!(
                            pair[0].position < pair[1].position,
                            "{mode:?} stops not sorted: {:?}",
                            model.stops
                        );
                    }
                    for stop in &model.stops {
                        assert!(!stop.label.is_empty(), "{mode:?} empty band label");
                        assert!(
                            mode.legend().contains(stop.label),
                            "{mode:?} legend {:?} misses band label {:?}",
                            mode.legend(),
                            stop.label
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn block_legend_has_all_three_blocs_with_real_colors() {
        use crate::blocs::BlocId;
        let model = MapMode::Blocco.legend_model();
        assert_eq!(model.kind, MapLegendKind::Discrete);
        assert!(model.stops.len() >= 3);
        for bloc in [BlocId::Western, BlocId::Eastern, BlocId::Nonaligned] {
            let stop = model
                .stops
                .iter()
                .find(|stop| stop.label == bloc.label())
                .unwrap_or_else(|| panic!("missing bloc swatch {}", bloc.label()));
            assert_eq!(stop.color, crate::countries::bloc_rgb(bloc));
            assert!(
                MapMode::Blocco
                    .legend()
                    .to_lowercase()
                    .contains(&bloc.label().to_lowercase()),
                "legend text misses {}",
                bloc.label()
            );
        }
    }

    #[test]
    fn political_legend_samples_use_real_hoi4_palette() {
        let model = MapMode::Politica.legend_model();
        assert_eq!(model.kind, MapLegendKind::Discrete);
        let isos = ["380", "840", "156", "643"];
        assert_eq!(model.stops.len(), isos.len());
        for (stop, iso) in model.stops.iter().zip(isos) {
            assert_eq!(stop.color, crate::countries::nation_rgb(iso));
            assert!(stop.label.is_empty());
        }
    }

    #[test]
    fn gradient_legend_positions_follow_thresholds_and_colors() {
        let model = gradient_legend(
            (0.0, 100.0),
            [20.0, 60.0],
            [[255, 0, 0], [0, 255, 0], [0, 0, 255]],
            ["bassa", "media", "alta"],
        );
        assert_eq!(model.kind, MapLegendKind::Gradient);
        assert_eq!(model.stops.len(), 3);
        assert!((model.stops[0].position - 0.10).abs() < 1e-6);
        assert!((model.stops[1].position - 0.40).abs() < 1e-6);
        assert!((model.stops[2].position - 0.80).abs() < 1e-6);
        assert_eq!(model.stops[0].color, [255, 0, 0]);
        assert_eq!(model.stops[1].label, "media");
        assert_eq!(model.stops[2].color, [0, 0, 255]);
    }

    #[test]
    fn gradient_sampling_clamps_ends_and_interpolates_stops() {
        let stops = [
            MapLegendStop {
                position: 0.0,
                color: [0, 0, 0],
                label: "",
            },
            MapLegendStop {
                position: 1.0,
                color: [200, 100, 0],
                label: "",
            },
        ];
        assert_eq!(legend_gradient_color(&stops, -1.0), [0, 0, 0]);
        assert_eq!(legend_gradient_color(&stops, 0.5), [100, 50, 0]);
        assert_eq!(legend_gradient_color(&stops, 2.0), [200, 100, 0]);
        for mode in [
            MapMode::PilProCapite,
            MapMode::Energia,
            MapMode::Debito,
            MapMode::Clima,
        ] {
            let model = mode.legend_model();
            let first = model.stops.first().expect("first stop").color;
            let last = model.stops.last().expect("last stop").color;
            assert_eq!(legend_gradient_color(&model.stops, 0.0), first, "{mode:?}");
            assert_eq!(legend_gradient_color(&model.stops, 1.0), last, "{mode:?}");
        }
    }

    #[test]
    fn view_legend_is_contextual_and_describes_visible_layers() {
        let globe_on = view_legend_detail(MapView::Globe, MapMode::Politica, true, None);
        assert!(globe_on.contains("Globo 3D"), "{globe_on}");
        assert!(globe_on.contains("rilievi e confini"), "{globe_on}");
        assert!(globe_on.contains(MapMode::Politica.legend()), "{globe_on}");
        assert!(globe_on.contains("centrali visibili"), "{globe_on}");

        let globe_off =
            view_legend_detail(MapView::Globe, MapMode::PilProCapite, false, Some("Italia"));
        assert!(
            globe_off.contains(MapMode::PilProCapite.legend()),
            "{globe_off}"
        );
        assert!(globe_off.contains("centrali nascoste"), "{globe_off}");
        assert!(globe_off.ends_with(" · Italia"), "{globe_off}");

        let map = view_legend_detail(MapView::Map, MapMode::Politica, true, None);
        assert!(map.contains("Mappa 2D"), "{map}");
        assert!(map.contains(MapMode::Politica.legend()), "{map}");
        assert!(!map.contains("Globo"), "{map}");
        assert!(!map.contains("centrali"), "{map}");
        assert_ne!(globe_on, map);
    }
}
