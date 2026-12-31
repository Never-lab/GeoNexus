use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_inspector_diplomacy(
    ui: &mut egui::Ui,
    nation: &Nation,
    selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    world_ui: &mut WorldUiState,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) {
    let player_iso = world.player.iso();
    let player_econ = player_nation(player_iso, economies);
    let both_eu = player_econ
        .as_ref()
        .is_some_and(|economy| economy.has_alliance("UE"))
        && selected_economy
            .as_ref()
            .is_some_and(|economy| economy.has_alliance("UE"));
    if world_ui.war_declare_confirm.as_deref() != Some(nation.iso_num.as_str()) {
        world_ui.war_declare_confirm = None;
    }
    if let Some(economy) = selected_economy {
        if let Some(head) = cabinet::head_of_government(&economy.politicians) {
            crate::theme::section().show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    draw_politician_portrait_in_roster(
                        ui,
                        head,
                        &economy.politicians,
                        Some(&economy.iso_num),
                        78.0,
                    );
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 2.0;
                        ui.label(
                            egui::RichText::new(&economy.leader_title)
                                .font(theme::font_ui_regular(ui.ctx(), 12.0))
                                .color(theme::TEXT_MUTED),
                        );
                        ui.label(
                            egui::RichText::new(head.full_name())
                                .font(theme::font_ui_regular(ui.ctx(), 16.0))
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(&head.ideology_label)
                                .size(13.0)
                                .color(theme::TEXT_SECONDARY),
                        );
                    });
                });
            });
            ui.add_space(4.0);
        }
        let map = cabinet::cabinet_map(&economy.politicians);
        let mut counterparts = Vec::new();
        for (label, ministry) in [
            ("Esteri", Ministry::Foreign),
            ("Economia", Ministry::Economy),
            ("Difesa", Ministry::Defense),
        ] {
            let index = cabinet::MINISTRY_ORDER
                .iter()
                .position(|candidate| *candidate == ministry)
                .unwrap_or(0);
            if let Some(person) = map[index] {
                counterparts.push(format!("{label}: {}", person.full_name()));
            }
        }
        if !counterparts.is_empty() {
            ui.label(
                egui::RichText::new(counterparts.join(" · "))
                    .size(13.0)
                    .color(theme::TEXT_SECONDARY),
            );
        }
    }
    if let (Some(economy), Some(player)) = (selected_economy, player_econ.as_ref()) {
        draw_agenda(ui, economy, player, world, economies, clock.day);
    }
    if both_eu {
        if let Some(player_econ) = player_econ.as_ref() {
            ui.add_space(4.0);
            draw_eu_federation_card(ui, &world.diplomacy, player_econ);
        }
    }
    let incoming: Vec<_> = world
        .diplomacy
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso && proposal.from_iso == nation.iso_num)
        .cloned()
        .collect();
    if !incoming.is_empty() {
        ui.add_space(6.0);
        theme::section_title(ui, "Proposte in arrivo");
        ui.add_space(3.0);
        for proposal in incoming {
            let details = proposal_details(&proposal, clock.day);
            let mut answer: Option<bool> = None;
            crate::theme::row().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&proposal.title)
                            .size(12.0)
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                draw_proposal_details_lines(ui, &details);
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    if theme::button(ui, "Accetta", ButtonVariant::Primary, ButtonSize::Small)
                        .clicked()
                    {
                        answer = Some(true);
                    }
                    if theme::button(ui, "Rifiuta", ButtonVariant::Secondary, ButtonSize::Small)
                        .clicked()
                    {
                        answer = Some(false);
                    }
                });
            });
            if let Some(accept) = answer {
                sfx.play(SfxKind::UiClick);
                answer_proposal(
                    player_iso,
                    &mut world.diplomacy,
                    &mut world.intel,
                    &world.wars,
                    &world.campaign,
                    clock,
                    economies,
                    &proposal.id,
                    accept,
                    world.nexus.memory_for(&proposal.from_iso).trust,
                    news,
                    sfx,
                );
            }
            ui.add_space(4.0);
        }
    }
    let government = world.campaign.player_government;
    let target = nation.iso_num.clone();
    let player_cp = player_econ
        .as_ref()
        .map(|economy| economy.political_capital)
        .unwrap_or(0.0);
    let at_war = world.wars.at_war(player_iso, &target);
    let target_annexed = selected_economy
        .as_ref()
        .is_some_and(|economy| economy.is_annexed());
    let player_war = world.wars.fronts.iter().find(|war| {
        (war.attacker == player_iso && war.defender == target)
            || (war.defender == player_iso && war.attacker == target)
    });
    let war_capitulated = player_war.is_some_and(|war| war.is_capitulated());
    if let Some(war) = player_war {
        let progress = war::player_front_progress(war, player_iso);
        ui.label(
            egui::RichText::new(format!(
                "Guerra: {} · progresso {:+.0}% · intensità {:.0}%",
                war::front_label(progress),
                progress,
                war.intensity
            ))
            .size(12.0)
            .color(theme::ACCENT_CRIMSON_TEXT),
        );
    }
    opposition_notice(ui, government);

    // Vertici tra Funzionari (web ForeignNationCard:673-759).
    if !at_war && !target_annexed {
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            theme::section_title(ui, "Vertici");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::button(ui, "Storico", ButtonVariant::Ghost, ButtonSize::Small)
                    .on_hover_text("Apri lo storico dei vertici con questa nazione")
                    .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    overlay.open_treaty_negotiator(target.clone(), TreatyNegotiatorTab::History);
                }
            });
        });
        ui.add_space(3.0);
        let gap = 6.0;
        let button_w = ((ui.available_width() - gap) / 2.0).max(90.0);
        let mut clicked_track: Option<SummitTrack> = None;
        egui::Grid::new("inspector_summit_tracks")
            .num_columns(2)
            .spacing([gap, 5.0])
            .show(ui, |ui| {
                for (index, track) in SummitTrack::ORDER.into_iter().enumerate() {
                    let meta = track.meta();
                    let cd_left =
                        summit_cooldown_remaining(&world.diplomacy, &target, track, clock.day);
                    let host_present = player_econ
                        .as_ref()
                        .and_then(|economy| summit_official(economy, track, false))
                        .is_some();
                    let guest_present = selected_economy
                        .as_ref()
                        .and_then(|economy| summit_official(economy, track, true))
                        .is_some();
                    let availability = summit_availability(
                        meta,
                        cd_left,
                        host_present,
                        guest_present,
                        government,
                        player_cp,
                        player_econ
                            .as_ref()
                            .map(|economy| economy.treasury_b)
                            .unwrap_or(0.0),
                    );
                    let tooltip = format!(
                        "{}{}",
                        summit_tooltip(meta, host_present, guest_present),
                        summit_trust_note(world.nexus.memory_for(&target).trust)
                    );
                    let response = summit_track_button(
                        ui,
                        meta.short_label,
                        &availability.cost_label,
                        button_w,
                        availability.enabled,
                    )
                    .on_hover_text(tooltip);
                    if response.clicked() && availability.enabled {
                        clicked_track = Some(track);
                    }
                    if index % 2 == 1 {
                        ui.end_row();
                    }
                }
            });
        if let Some(track) = clicked_track {
            notice.message = perform_hold_summit(
                player_iso,
                &mut world.diplomacy,
                &mut world.intel,
                &world.wars,
                economies,
                clock.day,
                &target,
                track,
                false,
                world.nexus.memory_for(&target).trust,
                news,
                sfx,
            );
        }
    }

    // Trattati Bilaterali (web ForeignNationCard:581-669).
    ui.add_space(6.0);
    theme::section_title(ui, "Trattati bilaterali");
    ui.add_space(3.0);
    draw_active_treaties_list(
        ui, world, clock, economies, notice, news, sfx, world_ui, &target, government,
    );
    ui.add_space(5.0);
    let negotiator = themed_tooltip(
        theme::button_sized_surface(
            ui,
            "Negozia un trattato",
            ButtonVariant::Primary,
            ButtonSize::Small,
            egui::vec2(ui.available_width().max(120.0), 30.0),
            !at_war,
        ),
        !at_war,
        &format!("Apri il negoziatore trattati con {}", nation.name),
    );
    if negotiator.clicked() && !at_war {
        sfx.play(SfxKind::UiClick);
        overlay.open_treaty_negotiator(target.clone(), TreatyNegotiatorTab::Treaties);
    }

    // Relazioni, Sanzioni & Guerra (web ForeignNationCard:761-838).
    ui.add_space(8.0);
    let section_title = if government {
        "Relazioni, sanzioni e guerra".to_string()
    } else {
        "Relazioni, sanzioni e guerra (solo governo)".to_string()
    };
    theme::section_title(ui, section_title);
    ui.add_space(3.0);
    let is_sanctioned = world.intel.sanctions_against(player_iso, &target);
    let active_instruments = world.intel.instruments_from(player_iso, &target);
    let intl_sanctions = selected_economy
        .as_ref()
        .map(|economy| economy.sanction_labels())
        .unwrap_or_default();
    if is_sanctioned {
        let labels = active_instruments
            .iter()
            .map(|instrument| instrument.label())
            .collect::<Vec<_>>()
            .join(", ");
        ui.label(
            egui::RichText::new(format!("Sanzioni attive (tue): {labels}"))
                .size(12.0)
                .color(theme::ACCENT_CRIMSON),
        );
    } else if !intl_sanctions.is_empty() {
        ui.label(
            egui::RichText::new(format!(
                "Sanzioni internazionali: {}",
                intl_sanctions.join(", ")
            ))
            .size(12.0)
            .color(theme::ACCENT_CRIMSON),
        );
    }
    let open_instruments: Vec<crate::intel::SanctionInstrument> =
        crate::intel::SanctionInstrument::ALL
            .into_iter()
            .filter(|instrument| !active_instruments.contains(instrument))
            .collect();
    let sanction_cost = if is_sanctioned { 4 } else { 8 };
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for instrument in open_instruments {
            let label = format!(
                "Sanzioni {} · {} CP",
                instrument.plural_label(),
                sanction_cost
            );
            let tooltip = format!(
                "Impone sanzioni {} contro {} ({} CP)",
                instrument.plural_label(),
                nation.name,
                sanction_cost
            );
            let response = theme::button_enabled(
                ui,
                &label,
                ButtonVariant::Secondary,
                ButtonSize::Small,
                government,
            );
            let response = themed_tooltip(response, government, &tooltip);
            if response.clicked() && government {
                sfx.play(SfxKind::UiClick);
                let selected = [instrument];
                notice.message = run_foreign_action(
                    player_iso,
                    &mut world.intel,
                    &mut world.wars,
                    &mut world.diplomacy,
                    &world.campaign,
                    economies,
                    &target,
                    crate::foreign::ForeignAction::Sanction,
                    clock.day,
                    news,
                    Some(&selected),
                    sfx,
                );
            }
        }
        if is_sanctioned {
            let response = theme::button_enabled(
                ui,
                "Revoca sanzioni · 5 CP",
                ButtonVariant::Secondary,
                ButtonSize::Small,
                government,
            );
            let response = themed_tooltip(response, government, "Revoca le sanzioni attive (5 CP)");
            if response.clicked() && government {
                sfx.play(SfxKind::UiClick);
                notice.message = run_foreign_action(
                    player_iso,
                    &mut world.intel,
                    &mut world.wars,
                    &mut world.diplomacy,
                    &world.campaign,
                    economies,
                    &target,
                    crate::foreign::ForeignAction::LiftSanction,
                    clock.day,
                    news,
                    None,
                    sfx,
                );
            }
        }
    });
    if both_eu && !world.diplomacy.eu_federated {
        ui.add_space(4.0);
        let response = theme::button_sized_surface(
            ui,
            "Vertice federazione UE · 14 CP (rel. ≥ +55)",
            ButtonVariant::Secondary,
            ButtonSize::Small,
            egui::vec2(ui.available_width(), 30.0),
            government,
        );
        let response = themed_tooltip(
            response,
            government,
            "Costo 14 CP · relazioni minime +55 · entrambe le nazioni in UE",
        );
        if response.clicked() && government {
            sfx.play(SfxKind::UiClick);
            notice.message = run_foreign_action(
                player_iso,
                &mut world.intel,
                &mut world.wars,
                &mut world.diplomacy,
                &world.campaign,
                economies,
                &target,
                crate::foreign::ForeignAction::PushEuFederation,
                clock.day,
                news,
                None,
                sfx,
            );
        }
    }
    ui.add_space(5.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
        for action in crate::foreign::ForeignAction::ALL
            .into_iter()
            .filter(|action| {
                !matches!(
                    action,
                    crate::foreign::ForeignAction::Sanction
                        | crate::foreign::ForeignAction::LiftSanction
                        | crate::foreign::ForeignAction::PushEuFederation
                        | crate::foreign::ForeignAction::TradeDeal
                        | crate::foreign::ForeignAction::EnergyDeal
                        | crate::foreign::ForeignAction::DeclareWar
                ) && !(matches!(action, crate::foreign::ForeignAction::ProposePeace) && !at_war)
            })
        {
            let (label, enabled, tooltip) = match action {
                crate::foreign::ForeignAction::ProposePeace => {
                    let label = if war_capitulated {
                        "Trattato dal pannello Guerra".to_string()
                    } else {
                        format!("Cessate il fuoco · {:.0} CP", war::PEACE_COST)
                    };
                    (
                        label,
                        government && !war_capitulated,
                        format!(
                            "Chiedi cessate il fuoco con {} ({:.0} CP · fino a logoramento -20 e stabilità +6, secondo la durata della guerra)",
                            nation.name,
                            war::PEACE_COST
                        ),
                    )
                }
                crate::foreign::ForeignAction::Improve => (
                    crate::foreign::improve_label(
                        world.intel.relation(player_iso, &target),
                        player_econ
                            .as_ref()
                            .map_or(0.0, crate::foreign::improve_gain),
                    ),
                    government && !at_war,
                    "Migliora le relazioni bilaterali. L’effetto comprende i bonus dei tuoi ministri; le relazioni si fermano a 100."
                        .to_string(),
                ),
                crate::foreign::ForeignAction::Denounce => (
                    "Condanna · 4 CP (-22 rel., +1 stab.)".to_string(),
                    government,
                    "Condanna pubblica: relazioni -22, stabilità +1 (4 CP)".to_string(),
                ),
                crate::foreign::ForeignAction::Aid => {
                    let cost = crate::economy::format_billions(
                        war::AidKind::Financial
                            .cost_b(player_econ.as_ref().map_or(0.0, |player| player.gdp_b)),
                    );
                    let effects = format!(
                        "Invia aiuti economici: -{cost} cassa, relazioni +24, stabilità +1 (4 CP)"
                    );
                    if war::in_active_war(&world.wars, &target) {
                        // Taking a side: same wait and reactions as the war room.
                        let reaction = war::aid_reaction(
                            player_iso,
                            &target,
                            economies.iter().map(|(_, economy)| economy),
                            &world.wars,
                            &world.intel,
                            &world.diplomacy,
                        );
                        let wait = war::aid_days_left(&world.diplomacy, &target, clock.day);
                        let label = if wait > 0 {
                            format!("Aiuti · tra {wait} giorni")
                        } else {
                            format!(
                                "Aiuti · {:.0} CP, {cost} (+24 rel., il nemico {:.0})",
                                4.0 + reaction.cost_cp,
                                war::AidKind::Financial.enemy_relation()
                            )
                        };
                        (
                            label,
                            government && !at_war && wait == 0,
                            format!(
                                "{effects}\nReazioni: {}. Poi {} giorni di attesa.",
                                reaction.summary(war::AidKind::Financial),
                                war::AID_WAIT_DAYS
                            ),
                        )
                    } else {
                        (
                            format!("Aiuti · 4 CP, {cost} (+24 rel., +1 stab.)"),
                            government,
                            effects,
                        )
                    }
                }
                crate::foreign::ForeignAction::Alliance => {
                    let meta = treaty_meta(TreatyKind::Alliance);
                    let allied =
                        crate::diplomacy::are_allied(&world.diplomacy, player_iso, &target);
                    (
                        if allied {
                            "Alleanza già firmata".to_string()
                        } else {
                            format!(
                                "Alleanza · {:.0} CP (rel. ≥ +{:.0})",
                                meta.political_cost, meta.min_relation
                            )
                        },
                        government && !at_war && !allied,
                        format!(
                            "{}\nAlla firma: +15 relazioni, stabilità +2, commercio aperto. Ogni mese: {}. Dura {} giorni.",
                            meta.description, meta.monthly_bonus_summary, meta.duration_days
                        ),
                    )
                }
                other => (other.title().to_string(), government, other.title().to_string()),
            };
            let response = theme::button_enabled(
                ui,
                &label,
                ButtonVariant::Secondary,
                ButtonSize::Small,
                enabled,
            );
            let response = themed_tooltip(response, enabled, &tooltip);
            if response.clicked()
                && enabled
                && matches!(action, crate::foreign::ForeignAction::ProposePeace)
            {
                sfx.play(SfxKind::UiClick);
                world_ui.peace_confirm = Some(target.clone());
            } else if response.clicked() && enabled {
                sfx.play(SfxKind::UiClick);
                notice.message = run_foreign_action(player_iso,
                    &mut world.intel,
                    &mut world.wars,
                    &mut world.diplomacy,
                    &world.campaign,
                    economies,
                    &target,
                    action,
                    clock.day,
                    news,
                    None,
                    sfx,
                );
            }
        }
    });
    if at_war
        && draw_ceasefire_confirm(
            ui,
            &world.wars,
            player_iso,
            &target,
            clock.day,
            world_ui,
            sfx,
        )
    {
        notice.message = run_foreign_action(
            player_iso,
            &mut world.intel,
            &mut world.wars,
            &mut world.diplomacy,
            &world.campaign,
            economies,
            &target,
            crate::foreign::ForeignAction::ProposePeace,
            clock.day,
            news,
            None,
            sfx,
        );
    }
    if !at_war && !target_annexed {
        ui.add_space(8.0);
        let confirming_war = world_ui.war_declare_confirm.as_deref() == Some(target.as_str());
        if confirming_war {
            let alliances_note = selected_economy
                .as_ref()
                .filter(|economy| !economy.alliances.is_empty())
                .map(|economy| {
                    format!(
                        "• Alleanze del bersaglio ({}): possibili co-belligeranti in difesa",
                        economy.alliances.join(", ")
                    )
                })
                .unwrap_or_else(|| {
                    "• Nessun blocco difensivo rilevato: probabile scontro diretto".to_string()
                });
            let shared = player_econ
                .as_ref()
                .zip(selected_economy.as_ref())
                .map(|(own, target)| own.shared_alliances(target))
                .unwrap_or_default();
            let bloc_note = (!shared.is_empty()).then(|| {
                format!(
                    "• È un alleato: esci da {} e perdi {:.0} relazioni con ogni altro membro",
                    shared.join(", "),
                    -crate::foreign::ALLY_ATTACK_RELATION
                )
            });
            let ally_note = crate::diplomacy::are_allied(&world.diplomacy, player_iso, &target)
                .then(|| "• Rompe l’alleanza bilaterale che ci lega".to_string());
            let can_declare = government && player_cp >= war::WAR_DECLARE_COST;
            crate::theme::notice(theme::ACCENT_CRIMSON).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(format!(
                        "Confermare dichiarazione di guerra a {}?",
                        nation.name
                    ))
                    .size(13.0)
                    .color(theme::TEXT_DANGER),
                );
                for line in [
                    format!(
                        "• Costo immediato: {:.0} CP (ne hai {:.0})",
                        war::WAR_DECLARE_COST,
                        player_cp
                    ),
                    "• Rottura di trattati, commercio e rotte energetiche bilaterali".to_string(),
                    alliances_note,
                    "• Aumento del logoramento bellico e pressione su stabilità e spread"
                        .to_string(),
                ]
                .into_iter()
                .chain(bloc_note)
                .chain(ally_note)
                {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(line)
                                .size(12.0)
                                .color(theme::TEXT_SECONDARY),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let confirm = theme::button_enabled(
                        ui,
                        "Conferma guerra",
                        ButtonVariant::Danger,
                        ButtonSize::Small,
                        can_declare,
                    );
                    if confirm.clicked() && can_declare {
                        sfx.play(SfxKind::UiClick);
                        world_ui.war_declare_confirm = None;
                        notice.message = run_foreign_action(
                            player_iso,
                            &mut world.intel,
                            &mut world.wars,
                            &mut world.diplomacy,
                            &world.campaign,
                            economies,
                            &target,
                            crate::foreign::ForeignAction::DeclareWar,
                            clock.day,
                            news,
                            None,
                            sfx,
                        );
                    }
                    if theme::button(ui, "Annulla", ButtonVariant::Secondary, ButtonSize::Small)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        world_ui.war_declare_confirm = None;
                    }
                });
            });
        } else {
            let mut label = format!("Dichiara guerra · {:.0} CP", war::WAR_DECLARE_COST);
            if player_cp < war::WAR_DECLARE_COST {
                label.push_str(&format!(" (ne hai {:.0})", player_cp));
            }
            let can_declare = government && player_cp >= war::WAR_DECLARE_COST;
            let resp = theme::button_sized_surface(
                ui,
                &label,
                ButtonVariant::Danger,
                ButtonSize::Small,
                egui::vec2(ui.available_width().max(120.0), 30.0),
                can_declare,
            );
            let resp = themed_tooltip(
                resp,
                can_declare,
                &format!(
                    "Richiede conferma: apre un conflitto armato con {} ({:.0} CP)",
                    nation.name,
                    war::WAR_DECLARE_COST
                ),
            );
            if resp.clicked() && can_declare {
                sfx.play(SfxKind::UiClick);
                world_ui.war_declare_confirm = Some(target.clone());
            }
        }
    }
}

/// Goal, rival and attitude towards the player of a major nation (#89).
fn draw_agenda(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    player: &NationEconomy,
    world: &WorldResources,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    day: u32,
) {
    use crate::initiative::{attitude, derive_agenda};
    if !economy.is_major || economy.annexed || economy.iso_num == player.iso_num {
        return;
    }
    let state = &world.diplomacy.initiative;
    // Agendas are stored from the first day played: before it, work them out here.
    let agenda = state
        .agendas
        .get(&economy.iso_num)
        .cloned()
        .unwrap_or_else(|| {
            derive_agenda(
                state,
                economy,
                economies.iter().map(|(_, other)| other),
                &world.wars,
                &world.intel,
                day,
            )
        });
    let rival = agenda.rival.as_deref().map_or_else(
        || "nessuno".to_string(),
        |iso| {
            let name = crate::economy::nation_name(iso).unwrap_or(iso);
            format!("{name}: {}", agenda.rival_reason)
        },
    );
    let mood = attitude(state, economy, player, &world.wars, &world.intel, day);
    let memory = world.nexus.memory_for(&economy.iso_num);
    let trust = format!(
        "{} ({:+.0}): {}",
        memory.stance_label(),
        memory.trust,
        crate::nexus::trust_effects(memory.trust)
    );
    ui.add_space(4.0);
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        for (label, text) in [
            ("Obiettivo", agenda.goal.label().to_string()),
            ("Rivale", rival),
            ("Verso di noi", mood),
            ("Fiducia", trust),
        ] {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                );
                ui.label(
                    egui::RichText::new(text)
                        .size(13.0)
                        .color(theme::TEXT_PRIMARY),
                );
            });
        }
    });
}
