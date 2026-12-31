use super::*;

/// Reset the live world resources + economy entities to the opening 2026
/// state via the pure `save::reset_opening_world_as` helper.
pub(crate) fn reset_live_world(
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    player: IsoCode,
    role_government: bool,
) {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    *world.player = PlayerNation(player);
    crate::save::reset_opening_world_as(
        world.player.iso(),
        role_government,
        clock,
        time_speed,
        &mut world.market,
        &mut world.climate,
        &mut world.wars,
        &mut world.intel,
        &mut world.diplomacy,
        &mut world.campaign,
        &mut world.events,
        &mut world.mandate,
        news,
        &mut nations,
    );
    write_back(economies, &nations);
    *world.nexus = crate::nexus::NexusState::default();
}

/// Back to the initial menu (web `handleReturnToMainMenu`): closes overlays,
/// clears hover/selection, pauses the clock and switches phase. The live world
/// is reset to the fresh opening 2026 state so the menu shows day-0 values and
/// the next "Inizia Simulazione 2026" never inherits the previous game.
#[allow(clippy::too_many_arguments)]
pub(crate) fn return_to_main_menu(
    overlay: &mut UiOverlayState,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    focus: &mut NationFocus,
    phase: &mut NextState<PlayPhase>,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    menu: &mut StartMenuState,
    economy_ui: &mut EconomyUiState,
) {
    reset_live_world(
        clock,
        time_speed,
        world,
        economies,
        news,
        PlayerNation::default().0,
        true,
    );
    economy_ui.draft.clear();
    overlay.reset_for_main_menu();
    focus.hovered = None;
    focus.hovered_province = None;
    focus.selected = Some(world.player.iso().to_string());
    phase.set_if_different(PlayPhase::Menu);
    *tab = UiTab::State;
    *inspector_tab = InspectorTab::Overview;
    menu.role_government = world.campaign.player_government;
    menu.view = StartMenuView::Main;
    menu.search.clear();
    overlay.refresh_saves();
}

/// Apply a successfully loaded save: pause the clock at the saved hour, close the modal stack
/// but keep the command drawer open on the current tab so the load notice is
/// visible (web load keeps the drawer; issue #29/A14).
pub(crate) fn enter_loaded_world(
    overlay: &mut UiOverlayState,
    time_speed: &mut ClockSpeed,
    hour: u8,
) {
    time_speed.reset_clock();
    time_speed.hour = hour.min(23);
    overlay.close_all_overlays();
    overlay.drawer_open = true;
    overlay.pause_last_running_speed = GameSpeed::X1;
}

/// Apply a Save/Load modal outcome: capture+write, read+apply, delete or
/// back to the main menu. Errors stay in the modal notice (and footer).
#[allow(clippy::too_many_arguments)]
pub(crate) fn process_save_outcome(
    outcome: SaveOutcome,
    overlay: &mut UiOverlayState,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    focus: &mut NationFocus,
    phase: &mut NextState<PlayPhase>,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    notice: &mut SaveNotice,
    menu: &mut StartMenuState,
    economy_ui: &mut EconomyUiState,
    app_exit: &mut MessageWriter<AppExit>,
) {
    match outcome {
        SaveOutcome::None => {}
        SaveOutcome::Close => overlay.close_save_load(),
        SaveOutcome::Save(raw_slot) => {
            let snapshot = NativeSave::capture(
                *world.player,
                clock,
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
                news,
                economies,
            );
            match write_save_slot(&save_dir(), &raw_slot, &snapshot) {
                Ok(meta) => {
                    let message = format!("Partita salvata nello slot \"{}\".", meta.slot);
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    notice.message = message;
                    let slot = meta.slot.clone();
                    overlay.slot_written(meta);
                    overlay.claim_slot(&slot);
                }
                Err(err) => {
                    let message = format!("Errore salvataggio: {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                    overlay.refresh_saves();
                }
            }
        }
        SaveOutcome::Load(raw_slot) => {
            let path = existing_slot_path(&save_dir(), &raw_slot);
            match read_save_entry(&path) {
                Ok((_, save)) => match save.apply(
                    &mut world.player,
                    clock,
                    &mut world.market,
                    &mut world.climate,
                    &mut world.wars,
                    &mut world.intel,
                    &mut world.diplomacy,
                    &mut world.campaign,
                    &mut world.events,
                    &mut world.mandate,
                    &mut world.nexus,
                    &mut world.rng,
                    news,
                    economies,
                ) {
                    Ok(()) => {
                        economy_ui.draft.clear();
                        enter_loaded_world(overlay, time_speed, save.hour);
                        overlay.slot_loaded(&raw_slot);
                        phase.set_if_different(PlayPhase::Running);
                        focus.hovered = None;
                        focus.hovered_province = None;
                        focus.selected = Some(world.player.iso().to_string());
                        *inspector_tab = InspectorTab::Overview;
                        menu.role_government = world.campaign.player_government;
                        menu.view = StartMenuView::Main;
                        menu.search.clear();
                        let message = format!("Partita \"{raw_slot}\" caricata (in pausa).");
                        overlay.save_notice = message.clone();
                        overlay.save_notice_is_error = false;
                        notice.message = message;
                    }
                    Err(err) => {
                        let message = format!("Impossibile caricare \"{raw_slot}\": {err}");
                        overlay.save_notice = message.clone();
                        overlay.save_notice_is_error = true;
                        notice.message = message;
                    }
                },
                Err(err) => {
                    let message = format!("Impossibile caricare \"{raw_slot}\": {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                }
            }
        }
        SaveOutcome::Delete(slot) => match delete_save_slot(&save_dir(), &slot) {
            Ok(()) => {
                let message = format!("Salvataggio \"{slot}\" eliminato.");
                overlay.save_notice = message.clone();
                overlay.save_notice_is_error = false;
                notice.message = message;
                overlay.slot_removed(&slot);
            }
            Err(err) => {
                let message = format!("Impossibile eliminare \"{slot}\": {err}");
                overlay.save_notice = message.clone();
                overlay.save_notice_is_error = true;
                notice.message = message;
                overlay.refresh_saves();
            }
        },
        SaveOutcome::Export(slot) => {
            match crate::save::export_save_backup(&save_dir(), &crate::save::backup_dir(), &slot) {
                Ok(path) => {
                    let message = format!("Backup esportato: {}", path.display());
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    notice.message = message;
                    overlay.backup_files =
                        crate::save::list_backup_files(&crate::save::backup_dir());
                }
                Err(err) => {
                    let message = format!("Errore export backup \"{slot}\": {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                    overlay.refresh_saves();
                }
            }
        }
        SaveOutcome::Import(source) => {
            match crate::save::import_save_backup(&source, &crate::save::backup_dir(), &save_dir())
            {
                Ok(meta) => {
                    let message = format!("Backup importato nello slot \"{}\".", meta.slot);
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    overlay.import_backup_input.clear();
                    notice.message = message;
                    overlay.slot_written(meta);
                }
                Err(err) => {
                    let message = format!("Errore import backup: {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                    overlay.refresh_saves();
                }
            }
        }
        SaveOutcome::DeleteCorrupted(file_name) => {
            match crate::save::delete_corrupted_file(&save_dir(), &file_name) {
                Ok(()) => {
                    let message = format!("File danneggiato \"{file_name}\" rimosso.");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = false;
                    notice.message = message;
                    overlay
                        .invalid_save_slots
                        .retain(|entry| entry.file_name != file_name);
                }
                Err(err) => {
                    let message = format!("Impossibile rimuovere \"{file_name}\": {err}");
                    overlay.save_notice = message.clone();
                    overlay.save_notice_is_error = true;
                    notice.message = message;
                    overlay.refresh_saves();
                }
            }
        }
        SaveOutcome::ReturnToMenu => {
            return_to_main_menu(
                overlay,
                clock,
                time_speed,
                world,
                economies,
                news,
                focus,
                phase,
                tab,
                inspector_tab,
                menu,
                economy_ui,
            );
        }
    }
    let _ = app_exit;
}

/// Applies an optional user-created President / Prime Minister & custom party
/// identity directly onto the player's starting nation (visible across Stato,
/// Governo, Parlamento, Crisi, Telefono Rosso, and JSON saves).
pub(crate) fn apply_custom_leader(
    nation: &mut NationEconomy,
    role_government: bool,
    custom: &CustomLeaderDraft,
) {
    if !custom.enabled {
        return;
    }
    let first = custom.first_name.trim();
    let last = custom.last_name.trim();
    let party_name = custom.party_name.trim();
    let party_short = custom.party_short.trim();
    let (ideo_label, econ_ax, soc_ax, green_ax) =
        CUSTOM_IDEOLOGIES[custom.ideology_index.min(CUSTOM_IDEOLOGIES.len() - 1)];
    let portrait_key = crate::portraits::PORTRAIT_ASSETS
        .get(custom.portrait_index % crate::portraits::PORTRAIT_ASSETS.len())
        .map(|a| a.key.to_string());

    let mut player_party_id: Option<String> = None;
    if let Some(party) = nation.parties.iter_mut().find(|p| p.is_player_party) {
        if !party_name.is_empty() {
            party.name = party_name.to_string();
        }
        if !party_short.is_empty() {
            party.short_name = party_short.chars().take(6).collect();
        } else if !party_name.is_empty() {
            let abbr: String = party_name
                .split_whitespace()
                .filter_map(|w| w.chars().next())
                .take(4)
                .collect::<String>()
                .to_uppercase();
            if !abbr.is_empty() {
                party.short_name = abbr;
            }
        }
        party.econ_axis = econ_ax;
        party.social_axis = soc_ax;
        party.green_axis = green_ax;
        player_party_id = Some(party.id.clone());
    }

    let target_idx = if role_government {
        nation
            .politicians
            .iter()
            .position(|p| p.ministry == Some(Ministry::HeadOfGovernment))
    } else if let Some(ref pid) = player_party_id {
        nation
            .politicians
            .iter()
            .position(|p| p.party_id == *pid && p.ministry.is_none())
            .or_else(|| nation.politicians.iter().position(|p| p.party_id == *pid))
    } else {
        nation.politicians.iter().position(|p| p.ministry.is_none())
    };

    if let Some(pol) = target_idx.and_then(|i| nation.politicians.get_mut(i)) {
        if !first.is_empty() {
            pol.first_name = first.to_string();
        }
        if !last.is_empty() {
            pol.last_name = last.to_string();
        }
        pol.age = custom.age.clamp(30, 82);
        pol.ideology_label = ideo_label.to_string();
        pol.econ_axis = econ_ax;
        pol.social_axis = soc_ax;
        pol.green_axis = green_ax;
        if let Some(key) = portrait_key {
            pol.portrait_key = Some(key);
        }
        if let Some(pid) = player_party_id {
            pol.party_id = pid;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn begin_run(
    iso: &str,
    role_government: bool,
    scenario: crate::nexus::ScenarioId,
    custom_leader: &CustomLeaderDraft,
    focus: &mut NationFocus,
    phase: &mut NextState<PlayPhase>,
    view: &mut NextState<MapView>,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    politics_ui: &mut PoliticsUiState,
    economy_ui: &mut EconomyUiState,
    world_ui: &mut WorldUiState,
    tab: &mut UiTab,
    inspector_tab: &mut InspectorTab,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
) {
    // Web handleStartGame always creates `createInitialWorldState(iso, role)`:
    // reset the live world first so a new game never inherits the previous one,
    // even if this is reached without the menu-return reset.
    let Some(player) = IsoCode::known(iso) else {
        return;
    };
    reset_live_world(
        clock,
        time_speed,
        world,
        economies,
        news,
        player,
        role_government,
    );
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let (nexus_init, scenario_news) =
        crate::nexus::initialize_for_scenario(scenario, &mut nations, &mut world.market, iso);
    *world.nexus = nexus_init;
    world.rng.reseed();
    info!("New game: simulation seed {}", world.rng.state());
    write_back(economies, &nations);
    news.push_drafts(&scenario_news);
    for (_, mut economy) in economies.iter_mut() {
        crate::economy::reseat_player_party_for_role(&mut economy, iso, role_government);
    }
    let mut nations: Vec<NationEconomy> = if economies.iter().next().is_some() {
        economies
            .iter()
            .map(|(_, economy)| economy.clone())
            .collect()
    } else {
        crate::economy::opening_snapshot(iso, role_government).nations
    };
    if let Some(player_nation) = nations.iter_mut().find(|nation| nation.iso_num == iso) {
        world
            .campaign
            .initialize_role(player_nation, role_government, clock.day);
        apply_custom_leader(player_nation, role_government, custom_leader);
        for (_, mut economy) in economies.iter_mut() {
            if economy.iso_num == iso {
                *economy = player_nation.clone();
            }
        }
    }
    crate::diplomacy::reseat_opening(
        iso,
        &mut world.diplomacy,
        &world.intel,
        &world.wars,
        &nations,
    );
    crate::war::allocate_player_fronts(&mut world.wars, iso);
    if let Some(player) = nations.iter().find(|nation| nation.iso_num == iso) {
        let strategic = crate::choices::strategic(iso, &world.nexus, &world.diplomacy);
        crate::mandate::open_mandate(
            &mut world.mandate,
            player,
            &world.campaign,
            &strategic,
            clock.day,
        );
        crate::council::open_books(
            &mut world.mandate.council,
            player,
            &world.campaign,
            &world.nexus,
            &strategic,
            clock.day,
        );
    }
    // Fresh world opening: seed EU state (22%, not federated) on a new game.
    world.diplomacy.eu_federation_progress = crate::diplomacy::opening_eu_progress();
    world.diplomacy.eu_federated = false;
    focus.selected = Some(iso.to_string());
    politics_ui.tab = if role_government {
        PoliticsSubTab::Situation
    } else {
        PoliticsSubTab::Elections
    };
    politics_ui.use_concessions = false;
    politics_ui.category = None;
    politics_ui.last_vote = None;
    politics_ui.inspected_party = None;
    economy_ui.sub_tab = EconomySubTab::Taxes;
    economy_ui.draft.clear();
    world_ui.search.clear();
    world_ui.filter = WorldFilter::Major;
    world_ui.world_limit = WORLD_PAGE;
    *tab = if role_government {
        UiTab::State
    } else {
        UiTab::Politics
    };
    *inspector_tab = InspectorTab::Overview;
    phase.set_if_different(PlayPhase::Running);
    // Start directly on the 2.5D strategic map centered on the chosen nation
    // (the 3D Globe remains one click away in the bottom dock).
    view.set_if_different(MapView::Map);
    let nation_name = crate::economy::nation_name(iso).unwrap_or(iso).to_string();
    if role_government {
        news.push_draft(&crate::news::NewsDraft {
            day: clock.day,
            category: "politics",
            severity: "info",
            title: format!("Simulazione avviata: {nation_name} (Governo)"),
            body: "Hai assunto la guida dell’esecutivo: bilancio, tasse, energia, leggi e diplomazia sono ora nelle tue mani.".into(),
            nation_iso: iso.to_string(),
        });
    } else {
        let party = nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .and_then(|nation| nation.parties.iter().find(|party| party.is_player_party))
            .map(|party| party.name.clone())
            .unwrap_or_else(|| "il tuo partito".into());
        news.push_draft(&crate::news::NewsDraft {
            day: clock.day,
            category: "politics",
            severity: "info",
            title: format!(
                "Nuova sfida politica in {nation_name}: Nuovo Leader scende in campo!"
            ),
            body: format!(
                "Aperta la corsa alle elezioni tra 180 giorni: {party} presenta il programma elettorale per conquistare la guida del Paese."
            ),
            nation_iso: iso.to_string(),
        });
    }
}

pub(crate) fn player_nation(
    player_iso: &str,
    economies: &Query<(&Nation, &mut NationEconomy)>,
) -> Option<NationEconomy> {
    economies
        .iter()
        .find(|(nation, _)| nation.iso_num == player_iso)
        .map(|(_, economy)| economy.clone())
}
