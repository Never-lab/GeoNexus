use super::*;

pub(crate) fn live_roll() -> f64 {
    // shortcut: the live roll is not saved, so a load starts a new sequence
    use std::sync::atomic::{AtomicU64, Ordering};
    static STATE: AtomicU64 = AtomicU64::new(0xA5A5_1F3C_9E37_79B9);
    let mut state = STATE.load(Ordering::Relaxed);
    state ^= state << 13;
    state ^= state >> 7;
    state ^= state << 17;
    STATE.store(state, Ordering::Relaxed);
    (state >> 11) as f64 / ((1u64 << 53) as f64)
}

/// Gate del tempo, unico per i bottoni manuali e per il continuo:
/// evento in attesa di scelta, outcome o rapporto trimestrale fermano il mondo.
pub(crate) fn time_blocked(world: &WorldResources) -> bool {
    world.6.pending.is_some()
        || world.7.outcome.is_some()
        || world.7.pending_quarterly_report.is_some()
        || world.8.pending_call.is_some()
}

/// Un giorno di mondo + valutazione mandato: lo stesso step usato dai
/// bottoni "Avanza giorno/mese" e dal system continuo (nessuna doppia logica).
pub(crate) fn advance_one_day(
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    show_quarterly_briefing: bool,
) {
    let had_outcome = world.7.outcome.is_some();
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    crate::sim::advance_day(
        &mut crate::sim::WorldDay {
            clock,
            market: &mut world.0,
            climate: &mut world.1,
            wars: &mut world.2,
            intel: &mut world.3,
            diplomacy: &mut world.4,
            campaign: &mut world.5,
            events: &mut world.6,
            mandate: &mut world.7,
            nexus: &mut world.8,
            nations: &mut nations,
            news,
        },
        show_quarterly_briefing,
        &mut live_roll,
    );
    write_back(economies, &nations);
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

/// Tempo continuo: solo in `Running`, solo se velocita' != pausa e nessun
/// gate attivo. Il residuo resta in `ClockSpeed`; se un gate scatta a meta'
/// batch i giorni dovuti restanti si perdono (niente raffica alla ripresa).
#[allow(clippy::too_many_arguments)]
pub(crate) fn advance_continuous_time(
    time: Res<Time>,
    phase: Res<PlayPhase>,
    overlay: Res<UiOverlayState>,
    settings: Res<GameSettings>,
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
    mut world: WorldResources,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut news: ResMut<NewsLog>,
) {
    // Web heartbeat pauses while Pause/Settings/SaveLoad are open (and
    // Pause has already forced GameSpeed::Paused, keeping Settings/SaveLoad
    // from overwriting the chosen speed underneath).
    if *phase != PlayPhase::Running || time_blocked(&world) || overlay.any_modal_open() {
        return;
    }
    let delta = time.delta_secs().min(MAX_FRAME_SECS);
    let (days, next_hour, carry) = advance_clock_hours(
        delta,
        time_speed.speed,
        time_speed.hour,
        time_speed.carry_secs,
    );
    time_speed.hour = next_hour;
    time_speed.carry_secs = carry;
    for _ in 0..days {
        advance_one_day(
            &mut clock,
            &mut world,
            &mut economies,
            &mut news,
            settings.show_quarterly_briefing,
        );
        if time_blocked(&world) || overlay.any_modal_open() {
            time_speed.hour = 0;
            time_speed.carry_secs = 0.0;
            break;
        }
    }
}
