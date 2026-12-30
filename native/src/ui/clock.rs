use super::*;

/// An event, a mandate window or a red phone call waits for the player's answer.
pub(crate) fn decision_pending(
    events: &EventState,
    mandate: &MandateState,
    nexus: &crate::nexus::NexusState,
) -> bool {
    events.pending.is_some() || mandate.awaits_player() || nexus.pending_call.is_some()
}

/// Time gate, the same for the manual buttons and for the running clock.
pub(crate) fn time_blocked(overlay: &UiOverlayState, world: &WorldResources) -> bool {
    overlay.any_modal_open() || decision_pending(&world.events, &world.mandate, &world.nexus)
}

/// A window covers the game: no shortcuts, map clicks or HUD popovers under it.
/// Government dialogs count here but not in [`time_blocked`]: the clock keeps
/// running behind them.
pub(crate) fn game_blocked_by_window(
    overlay: &UiOverlayState,
    gov_ui: &GovernmentUiState,
    events: &EventState,
    mandate: &MandateState,
    nexus: &crate::nexus::NexusState,
) -> bool {
    overlay.any_modal_open()
        || government_modal_open(gov_ui)
        || decision_pending(events, mandate, nexus)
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
    let had_outcome = world.mandate.outcome.is_some();
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    let rng = &mut *world.rng;
    crate::sim::advance_day(
        &mut crate::sim::WorldDay {
            clock,
            market: &mut world.market,
            climate: &mut world.climate,
            wars: &mut world.wars,
            intel: &mut world.intel,
            diplomacy: &mut world.diplomacy,
            campaign: &mut world.campaign,
            events: &mut world.events,
            mandate: &mut world.mandate,
            nexus: &mut world.nexus,
            nations: &mut nations,
            news,
        },
        show_quarterly_briefing,
        &mut || rng.roll(),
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
    if *phase != PlayPhase::Running || time_blocked(&overlay, &world) {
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
        if time_blocked(&overlay, &world) {
            time_speed.hour = 0;
            time_speed.carry_secs = 0.0;
            break;
        }
    }
}
