use bevy::prelude::*;

/// Featured nations on the React start screen, in the same order.
pub const FEATURED_NATIONS: [&str; 12] = [
    "380", "840", "156", "276", "250", "826", "643", "804", "392", "356", "076", "792",
];

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum PlayPhase {
    #[default]
    Menu,
    Running,
}

#[derive(States, Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub enum MapView {
    #[default]
    Globe,
    Map,
}

/// Order of the per-frame game systems, inside `Update`.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Input and game time: the simulated world may change here.
    Sim,
    /// Entities on the map and globe follow the simulated world.
    SyncWorld,
    /// Movement and effects of those entities.
    Animate,
}

/// Game states and system order, shared by every plugin of the game.
pub struct GameStatePlugin;

impl Plugin for GameStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<PlayPhase>()
            .init_state::<MapView>()
            .configure_sets(
                Update,
                (GameSet::Sim, GameSet::SyncWorld, GameSet::Animate).chain(),
            );
    }
}

/// `OnExit(PlayPhase::Running)` cleanup: no entity of the finished game stays
/// on the menu globe or leaks into the next game.
pub(crate) fn despawn_all<F: bevy::ecs::query::QueryFilter>(
    mut commands: Commands,
    entities: Query<Entity, F>,
) {
    for entity in &entities {
        commands.entity(entity).despawn();
    }
}

/// `OnExit(PlayPhase::Running)` cleanup: the next game rebuilds from scratch.
pub(crate) fn reset_resource<R: Resource<Mutability = bevy::ecs::component::Mutable> + Default>(
    mut resource: ResMut<R>,
) {
    *resource = R::default();
}

impl MapView {
    pub fn label(self) -> &'static str {
        match self {
            Self::Globe => "Globo 3D",
            Self::Map => "Mappa 2D",
        }
    }
}

/// Transient visual presentation of the 3D globe; independent from map coloring.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum GlobePresentation {
    #[default]
    Political,
    Geographic,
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
    Relazioni,
    Stabilita,
    Guerra,
}

impl MapMode {
    pub const ALL: [Self; 9] = [
        Self::Politica,
        Self::PilProCapite,
        Self::Energia,
        Self::Debito,
        Self::Clima,
        Self::Blocco,
        Self::Relazioni,
        Self::Stabilita,
        Self::Guerra,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Politica => "Politica",
            Self::PilProCapite => "PIL pro capite",
            Self::Energia => "Energia",
            Self::Debito => "Debito",
            Self::Clima => "Clima",
            Self::Blocco => "Blocco",
            Self::Relazioni => "Relazioni",
            Self::Stabilita => "Stabilità",
            Self::Guerra => "Guerra",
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
            Self::Relazioni => "Relazioni: <-20 / -20..+20 / >+20",
            Self::Stabilita => "Stabilità: <45% / 45-70% / >70%",
            Self::Guerra => "Guerra: in pace / in conflitto",
        }
    }

    /// Modello puro della legenda dock: campioni discreti reali (nessun
    /// gradiente fittizio dove la mappa usa 3 fasce, #143), con supporto
    /// palette per daltonici (#149).
    #[cfg(test)]
    pub fn legend_model(self, player: &str) -> MapLegendModel {
        self.legend_model_for(player, false)
    }

    pub fn legend_model_for(self, player: &str, colorblind: bool) -> MapLegendModel {
        // Real-world samples: political palette colour of each named nation.
        const POLITICAL_SAMPLES: [(&str, &str); 4] = [
            ("380", "Italia"),
            ("840", "USA"),
            ("156", "Cina"),
            ("643", "Russia"),
        ];
        let band_colors = |normal: [[u8; 3]; 3]| -> [[u8; 3]; 3] {
            if colorblind {
                crate::countries::COLORBLIND_BANDS_BAD_TO_GOOD
            } else {
                normal
            }
        };
        let rev_colors = |normal: [[u8; 3]; 3]| -> [[u8; 3]; 3] {
            if colorblind {
                crate::countries::COLORBLIND_BANDS_GOOD_TO_BAD
            } else {
                normal
            }
        };
        match self {
            Self::Politica => discrete_legend(
                POLITICAL_SAMPLES
                    .into_iter()
                    .map(|(iso, label)| (crate::countries::political_rgb(iso, player), label))
                    .collect(),
            ),
            Self::PilProCapite => {
                let c = band_colors(crate::countries::GDP_PER_CAPITA_COLORS);
                discrete_legend(vec![(c[0], "<10k"), (c[1], "10-30k"), (c[2], ">30k $")])
            }
            Self::Energia => {
                let c = band_colors(crate::countries::ENERGY_COLORS);
                discrete_legend(vec![(c[0], "<97%"), (c[1], "97-100%"), (c[2], ">=100%")])
            }
            Self::Debito => {
                let c = rev_colors(crate::countries::DEBT_COLORS);
                discrete_legend(vec![(c[0], "<60%"), (c[1], "60-100%"), (c[2], ">100%")])
            }
            Self::Clima => {
                let c = rev_colors(crate::countries::DROUGHT_COLORS);
                discrete_legend(vec![(c[0], "<0.2"), (c[1], "0.2-0.5"), (c[2], ">0.5")])
            }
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
            Self::Relazioni => {
                let c = band_colors(crate::countries::RELATIONS_COLORS);
                discrete_legend(vec![(c[0], "<-20"), (c[1], "-20..+20"), (c[2], ">+20")])
            }
            Self::Stabilita => {
                let c = band_colors(crate::countries::STABILITY_COLORS);
                discrete_legend(vec![(c[0], "<45%"), (c[1], "45-70%"), (c[2], ">70%")])
            }
            Self::Guerra => {
                let c = if colorblind {
                    [
                        crate::countries::COLORBLIND_BANDS_GOOD_TO_BAD[0],
                        crate::countries::COLORBLIND_BANDS_GOOD_TO_BAD[2],
                    ]
                } else {
                    crate::countries::WAR_COLORS
                };
                discrete_legend(vec![(c[0], "In pace"), (c[1], "In conflitto")])
            }
        }
    }
}

/// Tipo di legenda mostrata nel dock per il modo attivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapLegendKind {
    /// Campioni colorati discreti (Politica, Blocco).
    Discrete,
    /// Barra gradiente costruita sugli stop reali delle fasce.
    #[cfg(test)]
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
#[cfg(test)]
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
#[cfg(test)]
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

#[cfg(test)]
fn lerp_u8(a: u8, b: u8, t: f32) -> u8 {
    (a as f32 + (b as f32 - a as f32) * t)
        .round()
        .clamp(0.0, 255.0) as u8
}

/// Contextual dock legend: names the active view (globe vs flat map), keeps
/// the color-mode explanation and the plant marker layer state.
/// `hovered_name` is appended when the pointer is over a nation.
pub fn view_legend_detail(
    view: MapView,
    mode: MapMode,
    markers_visible: bool,
    hovered_name: Option<&str>,
) -> String {
    let layers = match view {
        MapView::Map => "confini, regioni e città",
        MapView::Globe => "rilievi e confini",
    };
    let mut text = format!(
        "{} · {layers} · {} · centrali {}",
        view.label(),
        mode.legend(),
        if markers_visible {
            "visibili"
        } else {
            "nascoste"
        }
    );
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
    X0_5,
    X1,
    X2,
    X4,
    X8,
}

/// Ore per giorno nella barra temporale HUD (00:00..23:00 → nuovo giorno).
pub const HOURS_PER_DAY: u32 = 24;
/// Secondi reali per ora a ciascuna velocità (ritmo da grande strategia:
/// 0.5x = 0.60s/ora = 14.4s/giorno; 1x = 0.30s/ora = 7.2s/giorno;
/// 2x = 0.15s/ora = 3.6s/giorno; 4x = 0.075s/ora = 1.8s/giorno;
/// 8x = 0.035s/ora = 0.84s/giorno).
pub const SECS_PER_HOUR_X0_5: f32 = 0.60;
pub const SECS_PER_HOUR_X1: f32 = 0.30;
pub const SECS_PER_HOUR_X2: f32 = 0.15;
pub const SECS_PER_HOUR_X4: f32 = 0.075;
pub const SECS_PER_HOUR_X8: f32 = 0.035;
/// Secondi reali per giorno intero (24 ore) a ciascuna velocità.
pub const SECS_PER_DAY_X0_5: f32 = SECS_PER_HOUR_X0_5 * HOURS_PER_DAY as f32;
pub const SECS_PER_DAY_X1: f32 = SECS_PER_HOUR_X1 * HOURS_PER_DAY as f32;
pub const SECS_PER_DAY_X2: f32 = SECS_PER_HOUR_X2 * HOURS_PER_DAY as f32;
pub const SECS_PER_DAY_X4: f32 = SECS_PER_HOUR_X4 * HOURS_PER_DAY as f32;
pub const SECS_PER_DAY_X8: f32 = SECS_PER_HOUR_X8 * HOURS_PER_DAY as f32;
/// Tetto al delta accumulato per frame: un padre lungo (sospensione,
/// hitch) non deve scaricare decine di giorni in un colpo solo.
pub const MAX_FRAME_SECS: f32 = 1.0;

impl GameSpeed {
    pub const ALL: [Self; 6] = [
        Self::Paused,
        Self::X0_5,
        Self::X1,
        Self::X2,
        Self::X4,
        Self::X8,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Paused => "Pausa",
            Self::X0_5 => "0.5x",
            Self::X1 => "1x",
            Self::X2 => "2x",
            Self::X4 => "4x",
            Self::X8 => "8x",
        }
    }

    /// Secondi reali per ogni ora (00..23), `None` in pausa.
    pub fn secs_per_hour(self) -> Option<f32> {
        match self {
            Self::Paused => None,
            Self::X0_5 => Some(SECS_PER_HOUR_X0_5),
            Self::X1 => Some(SECS_PER_HOUR_X1),
            Self::X2 => Some(SECS_PER_HOUR_X2),
            Self::X4 => Some(SECS_PER_HOUR_X4),
            Self::X8 => Some(SECS_PER_HOUR_X8),
        }
    }

    /// Secondi per giorno (24 ore), `None` in pausa.
    pub fn secs_per_day(self) -> Option<f32> {
        match self {
            Self::Paused => None,
            Self::X0_5 => Some(SECS_PER_DAY_X0_5),
            Self::X1 => Some(SECS_PER_DAY_X1),
            Self::X2 => Some(SECS_PER_DAY_X2),
            Self::X4 => Some(SECS_PER_DAY_X4),
            Self::X8 => Some(SECS_PER_DAY_X8),
        }
    }
}

/// Stato del tempo continuo: velocità scelta in HUD, ora corrente (0..=23) e
/// residuo accumulato verso l'ora successiva.
/// Default `Paused` = comportamento storico (solo step manuali da footer).
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq)]
pub struct ClockSpeed {
    pub speed: GameSpeed,
    pub hour: u8,
    pub carry_secs: f32,
}

impl ClockSpeed {
    pub fn set_speed(&mut self, speed: GameSpeed) {
        // Cambio velocità azzera il residuo sub-orario mantenendo l'ora corrente
        // così cambiare tra 1x e 2x o mettere pausa alle 14:00 non riporta a 00:00.
        self.speed = speed;
        self.carry_secs = 0.0;
    }

    /// Azzera velocità, ora (00:00) e residuo (nuova partita / reset / load).
    pub fn reset_clock(&mut self) {
        self.speed = GameSpeed::Paused;
        self.hour = 0;
        self.carry_secs = 0.0;
    }
}

/// Continuous simulation time in days: whole days elapsed plus the current
/// hour (`0..=23`) and sub-hour fraction in `ClockSpeed::carry_secs`.
/// In pause the sub-hour fraction is frozen; manual day steps advance whole days.
pub fn sim_days(clock: &GameClock, speed: &ClockSpeed) -> f64 {
    let sub_hour = match speed.speed.secs_per_hour() {
        Some(interval) if interval > 0.0 => (speed.carry_secs / interval).clamp(0.0, 1.0) as f64,
        _ => 0.0,
    };
    let day_frac =
        ((f64::from(speed.hour.min(23)) + sub_hour) / HOURS_PER_DAY as f64).clamp(0.0, 1.0);
    clock.day as f64 + day_frac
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

/// Avanza l'orologio orario (00:00..23:00 → nuovo giorno) in base a `delta_secs`
/// e alla velocità attiva. Ritorna `(giorni_completati, prossima_ora, nuovo_residuo)`.
pub fn advance_clock_hours(
    delta_secs: f32,
    speed: GameSpeed,
    current_hour: u8,
    carry_secs: f32,
) -> (u32, u8, f32) {
    let clamped_hour = current_hour.min((HOURS_PER_DAY - 1) as u8);
    let Some(hour_interval) = speed.secs_per_hour() else {
        return (0, clamped_hour, carry_secs);
    };
    if !delta_secs.is_finite() || delta_secs <= 0.0 {
        return (0, clamped_hour, carry_secs);
    }
    let total = carry_secs.max(0.0) + delta_secs;
    let whole_hours = (total / hour_interval).floor() as u32;
    let next_carry = total - whole_hours as f32 * hour_interval;
    let total_hours = u32::from(clamped_hour) + whole_hours;
    let days = total_hours / HOURS_PER_DAY;
    let next_hour = (total_hours % HOURS_PER_DAY) as u8;
    (days, next_hour, next_carry)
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

    /// Last day of the displayed month: the monthly accounts close here.
    pub fn is_month_end(self) -> bool {
        #[cfg(test)]
        if WEB_CALENDAR.get() {
            return self.day > 0 && self.day.is_multiple_of(30);
        }
        let (year, month, day) = self.date_parts();
        u32::from(day) == month_length(year, month)
    }

    /// Last day of March, June, September or December.
    pub fn is_quarter_end(self) -> bool {
        self.is_month_end() && self.date_parts().1.is_multiple_of(3)
    }

    /// Days until the next month end, never zero: on a month end it counts to
    /// the following one.
    pub fn days_to_month_end(self) -> u32 {
        let (year, month, day) = GameClock { day: self.day + 1 }.date_parts();
        1 + month_length(year, month) - u32::from(day)
    }
}

#[cfg(test)]
thread_local! {
    static WEB_CALENDAR: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// While it lives, months close every 30 days on this thread, as in the web
/// engine: the fixtures recorded there keep checking the formulas (#102).
#[cfg(test)]
pub(crate) struct WebCalendar;

#[cfg(test)]
impl WebCalendar {
    pub(crate) fn start() -> Self {
        WEB_CALENDAR.set(true);
        Self
    }

    pub(crate) fn active() -> bool {
        WEB_CALENDAR.get()
    }
}

#[cfg(test)]
impl Drop for WebCalendar {
    fn drop(&mut self) {
        WEB_CALENDAR.set(false);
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
    for month in 1..=12 {
        let length = month_length(year, month);
        if remaining < length {
            return (year, month, (remaining + 1) as u8);
        }
        remaining -= length;
    }
    (year, 12, 31)
}

fn month_length(year: u32, month: u8) -> u32 {
    match month {
        2 if is_leap(year) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

fn is_leap(year: u32) -> bool {
    year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn globe_presentation_defaults_to_political() {
        assert_eq!(GlobePresentation::default(), GlobePresentation::Political);
    }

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

    /// Issue #102: 2026-2036 holds three leap years.
    #[test]
    fn every_month_closes_once_on_its_last_day() {
        let mut closings = Vec::new();
        for day in 0..366 * 11 {
            let clock = GameClock { day };
            let (year, month, _) = clock.date_parts();
            let tomorrow = GameClock { day: day + 1 }.date_parts();
            assert_eq!(clock.is_month_end(), tomorrow.1 != month, "day {day}");
            assert_eq!(
                clock.is_quarter_end(),
                clock.is_month_end() && matches!(month, 3 | 6 | 9 | 12)
            );
            let next = day + clock.days_to_month_end();
            assert!(next > day && GameClock { day: next }.is_month_end());
            assert!((day + 1..next).all(|day| !GameClock { day }.is_month_end()));
            if clock.is_month_end() {
                closings.push((year, month));
            }
        }
        for year in 2026..=2036 {
            let months: Vec<u8> = closings
                .iter()
                .filter(|(closed, _)| *closed == year)
                .map(|(_, month)| *month)
                .collect();
            assert_eq!(months, (1..=12).collect::<Vec<u8>>(), "{year}");
        }
        // 29 February 2028.
        assert_eq!(GameClock { day: 789 }.date_parts(), (2028, 2, 29));
        assert!(GameClock { day: 789 }.is_month_end());
    }

    #[test]
    fn carry_accumulates_across_frames_until_a_full_day() {
        let (days, hour, carry) = advance_clock_hours(0.02, GameSpeed::X8, 0, 0.0);
        assert_eq!((days, hour), (0, 0));
        assert!((carry - 0.02).abs() < 1e-6);
        // 0.02s + 0.83s = 0.85s: one day at 8x (0.84s) plus 0.01s of carry.
        let (days, hour, carry) = advance_clock_hours(0.83, GameSpeed::X8, hour, carry);
        assert_eq!((days, hour), (1, 0));
        assert!((carry - 0.01).abs() < 1e-4);
    }

    #[test]
    fn x1_interval_matches_hourly_speed_table() {
        assert_eq!(GameSpeed::X8.secs_per_day(), Some(SECS_PER_DAY_X8));
        assert_eq!(GameSpeed::Paused.secs_per_day(), None);
        assert_eq!(GameSpeed::X1.secs_per_hour(), Some(SECS_PER_HOUR_X1));
        assert!(GameSpeed::X2.secs_per_hour().unwrap() < GameSpeed::X1.secs_per_hour().unwrap());
        assert!(GameSpeed::X4.secs_per_hour().unwrap() < GameSpeed::X2.secs_per_hour().unwrap());
        assert!(GameSpeed::X8.secs_per_hour().unwrap() < GameSpeed::X4.secs_per_hour().unwrap());
    }

    #[test]
    fn x0_5_is_slower_than_x1_and_covers_half_speed() {
        // X0.5 impiega il doppio dei secondi per ora rispetto a X1.
        assert_eq!(GameSpeed::X0_5.secs_per_hour(), Some(SECS_PER_HOUR_X0_5));
        assert_eq!(GameSpeed::X0_5.secs_per_day(), Some(SECS_PER_DAY_X0_5));
        assert!(GameSpeed::X0_5.secs_per_hour().unwrap() > GameSpeed::X1.secs_per_hour().unwrap());
        assert!(GameSpeed::X0_5.secs_per_day().unwrap() > GameSpeed::X1.secs_per_day().unwrap());
        // Un mese da 30 giorni a X0.5 = 30 * 14.4s = 432s ~= 7.2 minuti.
        // (432.0 / 14.4 = 30.0 sulla carta; il floating point può dare 29.999...
        // quindi si usa un margine minimo prima del floor.)
        let (days, hour, carry) = advance_clock_hours(432.001, GameSpeed::X0_5, 0, 0.0);
        assert_eq!((days, hour), (30, 0));
        assert!((carry - 0.001).abs() < 1e-4);
    }

    #[test]
    fn hourly_clock_ticks_0_to_23_and_rolls_over_day_faster_at_x2() {
        // Paused never advances hours or days.
        assert_eq!(
            advance_clock_hours(10.0, GameSpeed::Paused, 7, 0.1),
            (0, 7, 0.1)
        );

        // At 1x (0.30s/hour): 0.91s advances 3 hours (0 -> 3), 0 days.
        let (days, hour, carry) = advance_clock_hours(0.91, GameSpeed::X1, 0, 0.0);
        assert_eq!(days, 0);
        assert_eq!(hour, 3);
        assert!((carry - 0.01).abs() < 1e-4);

        // At 2x (0.15s/hour): same 0.91s advances 6 hours (0 -> 6), twice as fast.
        let (days2, hour2, _) = advance_clock_hours(0.91, GameSpeed::X2, 0, 0.0);
        assert_eq!(days2, 0);
        assert_eq!(hour2, 6);

        // Crossing 23:00 -> rolls over to day +1 at 01:00.
        let (days_roll, hour_roll, _) = advance_clock_hours(0.61, GameSpeed::X1, 23, 0.0);
        assert_eq!(days_roll, 1);
        assert_eq!(hour_roll, 1);
    }

    #[test]
    fn sim_days_freezes_in_pause_and_flows_at_speed() {
        let clock = GameClock { day: 10 };
        // Paused at hour 0: frozen at the whole day, carry ignored.
        let paused = ClockSpeed {
            speed: GameSpeed::Paused,
            hour: 0,
            carry_secs: 0.2,
        };
        assert_eq!(sim_days(&clock, &paused), 10.0);
        // X1 at 12:00 with 0 sub-hour carry = exact half day (10.5).
        let x1 = ClockSpeed {
            speed: GameSpeed::X1,
            hour: 12,
            carry_secs: 0.0,
        };
        assert!((sim_days(&clock, &x1) - 10.5).abs() < 1e-6);
        // Manual step: whole days move it even while paused.
        assert_eq!(sim_days(&GameClock { day: 11 }, &paused), 11.0);
    }

    #[test]
    fn vehicle_days_delta_caps_the_8x_rush_but_not_1x_or_steps() {
        // 1x: icons advance in lockstep with the simulation.
        assert!((vehicle_days_delta(3.0, GameSpeed::X1) - 3.0).abs() < 1e-9);
        // 8x the sim rate is ~8.57x; icons take only 2.5x the 1x pace.
        let ratio = (SECS_PER_DAY_X1 / SECS_PER_DAY_X8) as f64;
        let at_x8 = vehicle_days_delta(ratio, GameSpeed::X8);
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
    fn map_legend_models_cover_all_nine_modes() {
        for mode in MapMode::ALL {
            let model = mode.legend_model("380");
            assert!(!model.stops.is_empty(), "{mode:?} needs legend stops");
            assert_eq!(model.kind, MapLegendKind::Discrete, "{mode:?}");
            for (index, stop) in model.stops.iter().enumerate() {
                assert!(
                    (0.0..=1.0).contains(&stop.position),
                    "{mode:?} stop {index} position {}",
                    stop.position
                );
                assert!(!stop.label.is_empty(), "{mode:?} empty band label");
            }
        }
        assert_eq!(MapMode::ALL.len(), 9);
        assert_ne!(
            MapMode::Energia.legend_model_for("380", false).stops[0].color,
            MapMode::Energia.legend_model_for("380", true).stops[0].color
        );
    }

    #[test]
    fn block_legend_has_all_three_blocs_with_real_colors() {
        use crate::blocs::BlocId;
        let model = MapMode::Blocco.legend_model("380");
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
    fn political_legend_samples_use_real_atlas_palette() {
        let model = MapMode::Politica.legend_model("380");
        assert_eq!(model.kind, MapLegendKind::Discrete);
        let samples = [
            ("380", "Italia"),
            ("840", "USA"),
            ("156", "Cina"),
            ("643", "Russia"),
        ];
        assert_eq!(model.stops.len(), samples.len());
        for (stop, (iso, label)) in model.stops.iter().zip(samples) {
            assert_eq!(stop.color, crate::countries::political_rgb(iso, "380"));
            assert_eq!(stop.label, label);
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
            MapMode::Relazioni,
            MapMode::Stabilita,
        ] {
            let model = mode.legend_model("380");
            assert_eq!(model.kind, MapLegendKind::Discrete, "{mode:?}");
            assert_eq!(model.stops.len(), 3, "{mode:?}");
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
        assert!(map.contains("centrali visibili"), "{map}");
        assert_ne!(globe_on, map);
    }
}
