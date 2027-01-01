use super::*;

/// Windows that stop the clock, the most serious first (#192, #274).
///
/// Clock-blocking policy (#274):
/// | Window            | Blocks clock? | User preference / note                          |
/// |-------------------|---------------|-------------------------------------------------|
/// | `Outcome`         | Yes (always)  | End of mandate / election result                |
/// | `Crisis`          | Yes (always)  | Active emergency requiring immediate choice     |
/// | `RedPhone`        | Yes (always)  | Urgent diplomatic/strategic call                |
/// | `QuarterlyReport` | Optional      | Only when `show_quarterly_briefing` is enabled  |
/// | `Finale`          | Yes (always)  | End-of-chapter council resolution               |
/// | `BreakingNews`    | Optional      | Only when `show_breaking_news` is enabled       |
/// | `Council`         | Optional      | Ordinary council meetings (can be dismissed)    |
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum DecisionWindow {
    Outcome,
    Crisis,
    RedPhone,
    QuarterlyReport,
    Finale,
    BreakingNews,
    Council,
}

/// The only decision window on screen: the others keep waiting in their own state.
pub(crate) fn next_decision(
    events: &EventState,
    mandate: &MandateState,
    nexus: &crate::nexus::NexusState,
) -> Option<DecisionWindow> {
    [
        (mandate.outcome.is_some(), DecisionWindow::Outcome),
        (events.pending.is_some(), DecisionWindow::Crisis),
        (nexus.pending_call.is_some(), DecisionWindow::RedPhone),
        (
            mandate.pending_quarterly_report.is_some(),
            DecisionWindow::QuarterlyReport,
        ),
        (!mandate.council.finales.is_empty(), DecisionWindow::Finale),
        (
            events.breaking.front().is_some(),
            DecisionWindow::BreakingNews,
        ),
        (mandate.council.open, DecisionWindow::Council),
    ]
    .into_iter()
    .find_map(|(waiting, window)| waiting.then_some(window))
}

/// An event, a mandate window, a red phone call or a finished war waits for the
/// player's answer.
pub(crate) fn decision_pending(
    events: &EventState,
    mandate: &MandateState,
    nexus: &crate::nexus::NexusState,
    wars: &ActiveWars,
) -> bool {
    peacetime_decision_pending(events, mandate, nexus) || wars.awaits_player()
}

/// The windows that come before those of a finished war.
pub(crate) fn peacetime_decision_pending(
    events: &EventState,
    mandate: &MandateState,
    nexus: &crate::nexus::NexusState,
) -> bool {
    next_decision(events, mandate, nexus).is_some()
}

/// Time gate, the same for the manual buttons and for the running clock.
pub(crate) fn time_blocked(overlay: &UiOverlayState, world: &WorldResources) -> bool {
    overlay.any_modal_open()
        || decision_pending(&world.events, &world.mandate, &world.nexus, &world.wars)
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
    wars: &ActiveWars,
) -> bool {
    overlay.any_modal_open()
        || government_modal_open(gov_ui)
        || decision_pending(events, mandate, nexus, wars)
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
    let mut nations = take_nations(economies);
    let rng = &mut *world.rng;
    crate::sim::advance_day(
        &mut crate::sim::WorldDay {
            player: world.player.iso(),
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
    put_nations(economies, nations);
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

/// Tempo continuo (system attivo solo in `Running`): avanza solo se velocita' != pausa e nessun
/// gate attivo. Il residuo resta in `ClockSpeed`; se un gate scatta a meta'
/// batch i giorni dovuti restanti si perdono (niente raffica alla ripresa).
#[allow(clippy::too_many_arguments)]
pub(crate) fn advance_continuous_time(
    time: Res<Time>,
    overlay: Res<UiOverlayState>,
    settings: Res<GameSettings>,
    mut clock: ResMut<GameClock>,
    mut time_speed: ResMut<ClockSpeed>,
    mut world: WorldResources,
    mut economies: Query<(&Nation, &mut NationEconomy)>,
    mut news: ResMut<NewsLog>,
    mut notice: ResMut<SaveNotice>,
) {
    // Web heartbeat pauses while Pause/Settings/SaveLoad are open (and
    // Pause has already forced GameSpeed::Paused, keeping Settings/SaveLoad
    // from overwriting the chosen speed underneath).
    if time_blocked(&overlay, &world) {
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
        // Rotating monthly autosave on dedicated slots (#91).
        if settings.auto_save && clock.is_month_end() {
            let slot = crate::save::autosave_slot_for_day(clock.day);
            let snapshot = crate::save::NativeSave::capture(
                *world.player,
                &clock,
                time_speed.hour,
                &world.market,
                &world.climate,
                &world.wars,
                &world.intel,
                &world.diplomacy,
                &world.campaign,
                &world.events,
                &world.mandate,
                &world.nexus,
                &world.rng,
                &news,
                &economies,
            );
            if let Err(err) =
                crate::save::write_save_slot(&crate::save::save_dir(), &slot, &snapshot)
            {
                notice.message = format!("Autosalvataggio fallito ({slot}): {err}");
            } else {
                notice.message = format!("Autosalvataggio completato ({slot}).");
            }
        }
        if time_blocked(&overlay, &world) {
            time_speed.hour = 0;
            time_speed.carry_secs = 0.0;
            break;
        }
    }
}
