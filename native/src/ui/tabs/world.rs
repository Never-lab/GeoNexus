use super::*;

pub(crate) fn player_nations(
    economies: &Query<(&Nation, &mut NationEconomy)>,
) -> Vec<NationEconomy> {
    economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect()
}
pub(crate) fn draw_eu_federation_card(
    ui: &mut egui::Ui,
    diplomacy: &DiplomacyState,
    player: &NationEconomy,
) {
    if !player.has_alliance("UE") {
        return;
    }
    crate::theme::section()
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if diplomacy.eu_federated {
                        "Federazione europea proclamata"
                    } else {
                        "Progetto Federazione Europea"
                    })
                    .size(13.0)
                    .color(egui::Color32::from_rgb(212, 226, 238)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{:.0}%",
                            diplomacy.eu_federation_progress.round()
                        ))
                        .size(13.0)
                        .color(egui::Color32::from_rgb(223, 208, 166)),
                    );
                });
            });
            theme::meter(
                ui,
                (diplomacy.eu_federation_progress / 100.0).clamp(0.0, 1.0) as f32,
                crate::theme::ACCENT_BRASS,
                0.0,
                6.0,
            );
            ui.label(
                egui::RichText::new(if diplomacy.eu_federated {
                    "Mercato unico integrato, difesa comune e debito federale attivo: spread ridotto e crescita del PIL più alta."
                } else {
                    "Approva i trattati UE in Parlamento, convoca vertici dei capi di governo o fai pressione sui partner."
                })
                .size(12.0)
                .color(egui::Color32::from_rgb(196, 205, 214)),
            );
        });
}

/// Number of rows shown in the World list given the current cap.
pub(crate) fn world_visible_count(total: usize, limit: usize) -> usize {
    total.min(limit.max(1))
}

/// Next World list cap after pressing `Mostra altre`.
pub(crate) fn world_next_limit(limit: usize, total: usize) -> usize {
    limit.saturating_add(WORLD_PAGE).min(total.max(limit))
}

/// Structured summary shown on every incoming diplomatic proposal so the player
/// can see what they give, what they receive, and when it expires (#138).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ProposalDetails {
    pub(crate) gives: String,
    pub(crate) receives: String,
    pub(crate) expiry: String,
}

pub(crate) fn proposal_details(proposal: &crate::diplomacy::Proposal, day: u32) -> ProposalDetails {
    let (gives, receives) = match proposal.kind {
        crate::diplomacy::ProposalKind::Treaty => {
            if let Some(kind) = proposal.treaty {
                let meta = treaty_meta(kind);
                (
                    format!(
                        "Fino a 4 CP alla firma · durata {} giorni (rifiuto: -3 rel.)",
                        meta.duration_days
                    ),
                    format!(
                        "{}: {} · +8 relazioni",
                        meta.label, meta.monthly_bonus_summary
                    ),
                )
            } else {
                (
                    "Fino a 4 CP alla firma (rifiuto: -3 rel.)".to_string(),
                    "Trattato bilaterale · +8 relazioni".to_string(),
                )
            }
        }
        crate::diplomacy::ProposalKind::AidExchange => {
            let aid = proposal.aid_b.unwrap_or(2.5);
            (
                "Nessun costo diretto · cooperazione bilaterale (rifiuto: -3 rel.)".to_string(),
                format!(
                    "+{} in cassa · +1.5 stabilità · +10 relazioni",
                    crate::economy::format_billions(aid)
                ),
            )
        }
        crate::diplomacy::ProposalKind::Summit => {
            let track = proposal.track.unwrap_or(SummitTrack::Foreign);
            let meta = track.meta();
            (
                format!(
                    "Nessun costo di convocazione · {} (rifiuto: -3 rel.)",
                    meta.tradeoff_preview
                ),
                format!("{} — {}", meta.label, meta.effects_preview),
            )
        }
    };
    let left = proposal.expires_day.saturating_sub(day);
    let expiry = format!(
        "Scade il {} (tra {} {})",
        format_sim_date(proposal.expires_day),
        left,
        if left == 1 { "giorno" } else { "giorni" }
    );
    ProposalDetails {
        gives,
        receives,
        expiry,
    }
}

pub(crate) fn draw_proposal_details_lines(ui: &mut egui::Ui, details: &ProposalDetails) {
    ui.add(
        egui::Label::new(
            egui::RichText::new(format!("Dai: {}", details.gives))
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
        )
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(format!("Ricevi: {}", details.receives))
                .size(12.0)
                .color(crate::theme::TEXT_OK),
        )
        .wrap(),
    );
    ui.add(
        egui::Label::new(
            egui::RichText::new(&details.expiry)
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
        )
        .wrap(),
    );
}

/// Requirements and votes for every bloc the player is not in. Returns the bloc
/// asked for, when the button is pressed.
fn draw_bloc_admissions(
    ui: &mut egui::Ui,
    player: &NationEconomy,
    world: &WorldResources,
    economies: &Query<(&Nation, &mut NationEconomy)>,
) -> Option<&'static str> {
    use crate::foreign::{
        bloc_admission, bloc_label, BLOCS, BLOC_CONSENT_RELATION, BLOC_JOIN_COST,
    };
    let mut asked = None;
    egui::CollapsingHeader::new(
        egui::RichText::new("Adesione ai blocchi")
            .size(13.0)
            .color(theme::TEXT_PRIMARY),
    )
    .id_salt("bloc_admissions")
    .default_open(false)
    .show(ui, |ui| {
        for id in BLOCS.into_iter().filter(|id| !player.has_alliance(id)) {
            let admission = bloc_admission(
                player,
                id,
                economies.iter().map(|(_, nation)| nation),
                &world.wars,
                &world.intel,
            );
            crate::theme::row().show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(bloc_label(id))
                        .size(13.0)
                        .color(theme::TEXT_PRIMARY),
                );
                let mut line = |text: String, met: bool| {
                    let (mark, color) = if met {
                        ("OK", theme::TEXT_SECONDARY)
                    } else {
                        ("Manca", theme::TEXT_DANGER)
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!("{mark} · {text}"))
                                .size(12.0)
                                .color(color),
                        )
                        .wrap(),
                    );
                };
                line(admission.area.0.clone(), admission.area.1);
                // Outside the area the rest does not matter.
                if !admission.area.1 {
                    return;
                }
                for (text, met) in &admission.politics {
                    line(text.clone(), *met);
                }
                let votes = if admission.against.is_empty() {
                    format!("Consenso di tutti i {} membri", admission.members)
                } else {
                    let names: Vec<&str> = admission
                        .against
                        .iter()
                        .take(4)
                        .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso))
                        .collect();
                    let more = if admission.against.len() > names.len() {
                        " e altri"
                    } else {
                        ""
                    };
                    format!(
                        "Consenso dei membri: {} contrari su {} (serve +{BLOC_CONSENT_RELATION:.0} con ognuno), {}{more}",
                        admission.against.len(),
                        admission.members,
                        names.join(", ")
                    )
                };
                line(votes, admission.members > 0 && admission.against.is_empty());
                let enabled = world.campaign.player_government
                    && admission.granted()
                    && player.political_capital >= BLOC_JOIN_COST;
                let response = theme::button_enabled(
                    ui,
                    &format!("Chiedi l’adesione · {BLOC_JOIN_COST:.0} CP"),
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    enabled,
                );
                if response.clicked() && enabled {
                    asked = Some(id);
                }
            });
            ui.add_space(3.0);
        }
    });
    asked
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_world(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    inspector_tab: &mut InspectorTab,
    _selected: Option<&Nation>,
    _selected_economy: &Option<NationEconomy>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) {
    let player_iso = world.player.iso();
    let Some(player) = player_nation(player_iso, economies) else {
        ui.label("Dati della nazione non disponibili.");
        return;
    };
    let incoming: Vec<_> = world
        .diplomacy
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso)
        .cloned()
        .collect();
    if !incoming.is_empty() {
        crate::theme::notice(crate::theme::ACCENT_AMBER).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(if incoming.len() == 1 {
                    "Una proposta diplomatica attende risposta".to_string()
                } else {
                    format!(
                        "{} proposte diplomatiche attendono risposta",
                        incoming.len()
                    )
                })
                .size(12.0)
                .color(crate::theme::TEXT_SOFT_BRASS),
            );
            let mut accepted: Option<(String, bool)> = None;
            for proposal in &incoming {
                let details = proposal_details(proposal, clock.day);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&proposal.title)
                            .size(12.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                draw_proposal_details_lines(ui, &details);
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    if theme::button(ui, "Accetta", ButtonVariant::Primary, ButtonSize::Small)
                        .clicked()
                    {
                        accepted = Some((proposal.id.clone(), true));
                    }
                    if theme::button(ui, "Rifiuta", ButtonVariant::Secondary, ButtonSize::Small)
                        .clicked()
                    {
                        accepted = Some((proposal.id.clone(), false));
                    }
                });
                ui.add_space(2.0);
            }
            if let Some((id, accept)) = accepted {
                let trust = incoming
                    .iter()
                    .find(|proposal| proposal.id == id)
                    .map_or(0.0, |p| world.nexus.memory_for(&p.from_iso).trust);
                answer_proposal(
                    player_iso,
                    &mut world.diplomacy,
                    &mut world.intel,
                    &world.wars,
                    &world.campaign,
                    clock,
                    economies,
                    &id,
                    accept,
                    trust,
                    news,
                    sfx,
                );
            }
        });
    }
    draw_eu_federation_card(ui, &world.diplomacy, &player);
    // 3 KPI cards (web DiplomacyPanel:745-786).
    crate::theme::section().show(ui, |ui| {
        let figures = [
            ("Accordi commerciali", player.partner_isos().len()),
            ("Partner energetici", player.energy_partner_isos().len()),
            (
                "Sanzioni attive",
                world.intel.sanctions_by(player_iso).len(),
            ),
            ("Conflitti nel mondo", world.wars.fronts.len()),
        ];
        ui.columns(figures.len(), |columns| {
            for (column, (label, value)) in columns.iter_mut().zip(figures) {
                crate::theme::stat(
                    column,
                    label,
                    &value.to_string(),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
            }
        });
    });
    if let Some(id) = draw_bloc_admissions(ui, &player, world, economies) {
        sfx.play(SfxKind::UiClick);
        let mut nations = nation_slice(economies);
        notice.message = match crate::foreign::join_bloc(
            player_iso,
            id,
            &mut nations,
            &world.wars,
            &world.intel,
            world.campaign.player_government,
            clock.day,
        ) {
            Ok(outcome) => {
                news.push_drafts(&outcome.news);
                write_back(economies, &nations);
                outcome.message
            }
            Err(message) => message,
        };
    }
    let search_response = theme::text_input(
        ui,
        "world-search",
        &mut world_ui.search,
        "Cerca una nazione",
        0.0,
        32.0,
        Some(Icon::Search),
    );
    ui.add_space(4.0);
    if search_response.changed() {
        world_ui.world_limit = WORLD_PAGE;
    }
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
        for filter in WorldFilter::ALL {
            if theme::segmented_button(ui, filter.label(), world_ui.filter == filter, true)
                .clicked()
            {
                world_ui.filter = filter;
                world_ui.world_limit = WORLD_PAGE;
            }
        }
    });
    let q = world_ui.search.trim().to_lowercase();
    let cache_key = format!(
        "{player_iso}|{}|{:?}|{q}|{}|{}|{}|{}|{}",
        clock.day,
        world_ui.filter,
        world.wars.fronts.len(),
        world.diplomacy.treaties.len(),
        world.diplomacy.treaties.iter().filter(|t| t.active).count(),
        world.intel.sanctions_by(player_iso).len(),
        economies.iter().len()
    );
    if world_ui.cached_world_key.as_deref() != Some(cache_key.as_str()) {
        // Count active treaties per partner once in O(treaties) instead of O(nations*treaties).
        let mut treaty_counts: std::collections::HashMap<&str, i64> =
            std::collections::HashMap::new();
        for treaty in &world.diplomacy.treaties {
            if !treaty.active {
                continue;
            }
            if treaty.a == player_iso {
                *treaty_counts.entry(treaty.b.as_str()).or_insert(0) += 1;
            } else if treaty.b == player_iso {
                *treaty_counts.entry(treaty.a.as_str()).or_insert(0) += 1;
            }
        }
        let mut built: Vec<CachedWorldRow> = economies
            .iter()
            .map(|(_, nation)| nation)
            .filter(|nation| nation.iso_num != player_iso && !nation.annexed)
            .filter_map(|nation| {
                if !q.is_empty()
                    && !nation.name.to_lowercase().contains(&q)
                    && !nation.continent.to_lowercase().contains(&q)
                {
                    return None;
                }
                let rel = world.intel.relation(player_iso, &nation.iso_num);
                let at_war = world.wars.at_war(player_iso, &nation.iso_num);
                let has_trade = player.trades_with(&nation.iso_num);
                let has_energy = player
                    .energy_partner_isos()
                    .iter()
                    .any(|iso| iso == &nation.iso_num);
                let treaties = treaty_counts
                    .get(nation.iso_num.as_str())
                    .copied()
                    .unwrap_or(0);
                let sanctioned = world.intel.sanctions_against(player_iso, &nation.iso_num);
                let keep = match world_ui.filter {
                    WorldFilter::Major => nation.is_major,
                    WorldFilter::Allies => {
                        rel >= 40.0
                            || has_trade
                            || treaties > 0
                            || nation
                                .alliances
                                .iter()
                                .any(|alliance| player.has_alliance(alliance))
                    }
                    WorldFilter::Rivals => rel < -15.0 || at_war || sanctioned,
                    WorldFilter::All => true,
                };
                if !keep {
                    return None;
                }
                let meta_text = format!(
                    "PIL {} · {}",
                    crate::economy::format_billions(nation.gdp_b),
                    nation
                        .bloc
                        .map(|bloc| bloc.label().to_string())
                        .unwrap_or_else(|| if nation.alliances.is_empty() {
                            nation.continent.clone()
                        } else {
                            nation.alliances.join(", ")
                        })
                );
                Some(CachedWorldRow {
                    iso: nation.iso_num.clone(),
                    name: nation.name.clone(),
                    gdp_b: nation.gdp_b,
                    meta_text,
                    rel: rel.round() as i64,
                    treaties,
                    at_war,
                    has_trade,
                    has_energy,
                    sanctioned,
                })
            })
            .collect();
        built.sort_by(|a, b| b.gdp_b.total_cmp(&a.gdp_b));
        world_ui.cached_world_rows = built;
        world_ui.cached_world_key = Some(cache_key);
        #[cfg(test)]
        {
            world_ui.world_rebuild_count += 1;
        }
    }
    let total_rows = world_ui.cached_world_rows.len();
    let visible_rows = world_visible_count(total_rows, world_ui.world_limit);
    let mut show_more = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Mostrate {visible_rows} di {total_rows}"))
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
        );
        if visible_rows < total_rows {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if theme::button(
                    ui,
                    "Mostra altre",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                )
                .clicked()
                {
                    show_more = true;
                }
            });
        }
    });
    let can_gov_act = world.campaign.player_government;
    let dialogue_gain = crate::foreign::improve_gain(&player);
    let mut pending_action: Option<(String, crate::foreign::ForeignAction)> = None;
    let mut pending_select: Option<(String, bool)> = None;
    for row in world_ui.cached_world_rows.iter().take(visible_rows) {
        let CachedWorldRow {
            iso,
            name,
            meta_text,
            rel,
            treaties,
            at_war,
            has_trade,
            has_energy,
            sanctioned,
            ..
        } = row;
        let rel = *rel;
        let treaties = *treaties;
        let at_war = *at_war;
        let has_trade = *has_trade;
        let has_energy = *has_energy;
        let sanctioned = *sanctioned;
        let rel_color = if at_war {
            crate::theme::ACCENT_CRIMSON
        } else if rel >= 0 {
            crate::theme::TEXT_PRIMARY
        } else {
            crate::theme::TEXT_DANGER
        };
        let rel_text = if at_war {
            "In guerra".to_string()
        } else {
            format!("{}{rel}", if rel >= 0 { "+" } else { "" })
        };
        crate::theme::row().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                crate::flags::draw_flag(ui, iso, 14.0);
                let name_response = ui.add(
                    egui::Label::new(
                        egui::RichText::new(name.as_str())
                            .size(14.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .truncate()
                    .sense(egui::Sense::click()),
                );
                let name_response = name_response
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .on_hover_text(name.as_str());
                if name_response.clicked() {
                    pending_select = Some((iso.clone(), false));
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(rel_text.clone())
                            .size(13.0)
                            .color(rel_color),
                    );
                });
            });
            let mut meta = meta_text.clone();
            if treaties > 0 {
                meta.push_str(&format!(
                    " · {treaties} {}",
                    if treaties == 1 {
                        "trattato"
                    } else {
                        "trattati"
                    }
                ));
            }
            if has_trade {
                meta.push_str(" · commercio");
            }
            if has_energy {
                meta.push_str(" · energia");
            }
            ui.horizontal(|ui| {
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if can_gov_act && !at_war {
                        if theme::button(
                            ui,
                            "Trattati e vertici",
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            pending_select = Some((iso.clone(), true));
                        }
                        let label = crate::foreign::improve_label(
                            world.intel.relation(player_iso, iso),
                            dialogue_gain,
                        );
                        if theme::button(ui, &label, ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::Improve));
                        }
                    }
                    if sanctioned {
                        ui.label(
                            egui::RichText::new("Sanzionata")
                                .size(12.0)
                                .color(crate::theme::TEXT_DANGER),
                        );
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&meta)
                                    .size(12.0)
                                    .color(crate::theme::TEXT_MUTED),
                            )
                            .truncate(),
                        );
                    });
                });
            });
        });
    }
    if show_more {
        world_ui.world_limit = world_next_limit(world_ui.world_limit, total_rows);
    }
    if let Some((iso, open_diplomacy)) = pending_select {
        focus.selected = Some(iso);
        if open_diplomacy {
            *inspector_tab = InspectorTab::Diplomacy;
        }
    }
    if let Some((target, action)) = pending_action {
        let message = run_foreign_action(
            player_iso,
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
        notice.message = message;
        // The rows keep the relations of the day: show the new one at once.
        world_ui.cached_world_key = None;
    }
}
