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
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(30, 46, 68, 120))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(125, 156, 181, 122),
        ))
        .corner_radius(egui::CornerRadius::same(9))
        .inner_margin(egui::Margin::symmetric(12, 9))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if diplomacy.eu_federated {
                        "Federazione Europea Proclamata!"
                    } else {
                        "Progetto Federazione Europea"
                    })
                    .size(12.5)
                    .strong()
                    .color(egui::Color32::from_rgb(212, 226, 238)),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{:.0}%",
                            diplomacy.eu_federation_progress.round()
                        ))
                        .size(13.0)
                        .strong()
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
                    "Mercato unico integrato, difesa comune e debito federale attivo: spread ridotto e crescita PIL potenziata!"
                } else {
                    "Approva i trattati UE in Parlamento, convoca Vertici Capi di Governo o fai pressione sui partner UE per raggiungere il 100%."
                })
                .size(11.0)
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
) {
    let player_iso = player_iso();
    let Some(player) = player_nation(economies) else {
        ui.label("Nazione giocatore assente");
        return;
    };
    let incoming: Vec<_> = world
        .4
        .proposals
        .iter()
        .filter(|proposal| proposal.to_iso == player_iso)
        .cloned()
        .collect();
    let sovereign_count = economies.iter().filter(|(_, n)| !n.annexed).count();
    let world_subtitle =
        format!("{sovereign_count} stati sovrani, relazioni e scenari internazionali");
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::WorldBanner,
        112.0,
        "MONDO & NAZIONI",
        &world_subtitle,
        crate::theme::ACCENT_STEEL,
    );
    ui.add_space(6.0);
    if !incoming.is_empty() {
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(201, 157, 80, 36))
            .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(format!(
                        "{} proposte diplomatiche estere in attesa di risposta",
                        incoming.len()
                    ))
                    .size(11.5)
                    .strong()
                    .color(crate::theme::TEXT_SOFT_BRASS),
                );
                let mut accepted: Option<(String, bool)> = None;
                for proposal in &incoming {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&proposal.title)
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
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
                    answer_proposal(
                        &mut world.4,
                        &mut world.3,
                        &world.2,
                        &world.5,
                        clock,
                        economies,
                        &id,
                        accept,
                        news,
                    );
                }
            });
    }
    draw_eu_federation_card(ui, &world.4, &player);
    if !world.2.fronts.is_empty() {
        ui.label(
            egui::RichText::new(format!(
                "Conflitti Attivi nel Mondo ({})",
                world.2.fronts.len()
            ))
            .size(11.5)
            .strong()
            .color(crate::theme::ACCENT_CRIMSON_TEXT),
        );
    }
    // 3 KPI cards (web DiplomacyPanel:745-786).
    ui.columns(3, |columns| {
        for (index, (label, value, color)) in [
            (
                "ACCORDI COMM.",
                player.partner_isos().len().to_string(),
                crate::theme::ACCENT_STEEL,
            ),
            (
                "PARTNER ENERGIA",
                player.energy_partner_isos().len().to_string(),
                crate::theme::ACCENT_AMBER,
            ),
            (
                "SANZIONI ATTIVE",
                world.3.sanctions_by(player_iso).len().to_string(),
                crate::theme::ACCENT_CRIMSON,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(6))
                .inner_margin(egui::Margin::symmetric(8, 6))
                .show(&mut columns[index], |ui| {
                    ui.label(
                        egui::RichText::new(label)
                            .size(10.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    ui.label(egui::RichText::new(value).size(16.0).strong().color(color));
                });
        }
    });
    let search_response = theme::text_input(
        ui,
        "world-search",
        &mut world_ui.search,
        "Cerca una nazione (es. Germania, USA, Cina, Ucraina)...",
        0.0,
        32.0,
        Some(Icon::Search),
    );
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
    struct WorldRow {
        iso: String,
        name: String,
        gdp_b: f64,
        meta_text: String,
        rel: i64,
        treaties: i64,
        at_war: bool,
        has_trade: bool,
        has_energy: bool,
        sanctioned: bool,
    }
    let q = world_ui.search.trim().to_lowercase();
    let mut rows: Vec<WorldRow> = economies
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
            let rel = world.3.relation(player_iso, &nation.iso_num);
            let at_war = world.2.at_war(player_iso, &nation.iso_num);
            let has_trade = player.trades_with(&nation.iso_num);
            let has_energy = player
                .energy_partner_isos()
                .iter()
                .any(|iso| iso == &nation.iso_num);
            let treaties = world
                .4
                .treaties
                .iter()
                .filter(|treaty| {
                    treaty.active
                        && ((treaty.a == player_iso && treaty.b == nation.iso_num)
                            || (treaty.a == nation.iso_num && treaty.b == player_iso))
                })
                .count();
            let sanctioned = world.3.sanctions_against(player_iso, &nation.iso_num);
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
            Some(WorldRow {
                iso: nation.iso_num.clone(),
                name: nation.name.clone(),
                gdp_b: nation.gdp_b,
                meta_text,
                rel: rel.round() as i64,
                treaties: treaties as i64,
                at_war,
                has_trade,
                has_energy,
                sanctioned,
            })
        })
        .collect();
    rows.sort_by(|a, b| b.gdp_b.total_cmp(&a.gdp_b));
    let total_rows = rows.len();
    let visible_rows = world_visible_count(total_rows, world_ui.world_limit);
    let mut show_more = false;
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(format!("Mostrate {visible_rows} di {total_rows}"))
                .size(11.5)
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
    rows.truncate(visible_rows);
    let can_gov_act = world.5.player_government;
    let mut pending_action: Option<(String, crate::foreign::ForeignAction)> = None;
    let mut pending_select: Option<(String, bool)> = None;
    for row in rows {
        let WorldRow {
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
        let rel_color = if at_war {
            crate::theme::ACCENT_CRIMSON
        } else if rel >= 40 {
            crate::theme::ACCENT_EMERALD
        } else if rel >= 0 {
            crate::theme::TEXT_SECONDARY
        } else {
            crate::theme::TEXT_DANGER
        };
        let rel_text = if at_war {
            "IN GUERRA".to_string()
        } else {
            format!("{}{rel}", if rel >= 0 { "+" } else { "" })
        };
        egui::Frame::new()
            .fill(egui::Color32::from_rgba_unmultiplied(22, 28, 35, 235))
            .stroke(egui::Stroke::new(
                1.0,
                if at_war {
                    egui::Color32::from_rgba_unmultiplied(194, 93, 93, 140)
                } else {
                    crate::theme::BORDER_SUBTLE
                },
            ))
            .corner_radius(egui::CornerRadius::same(7))
            .inner_margin(egui::Margin::symmetric(9, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 6.0;
                    crate::flags::draw_flag(ui, &iso, 14.0);
                    let rel_width = ui
                        .painter()
                        .layout_no_wrap(
                            rel_text.clone(),
                            crate::theme::font_ui_regular(ui.ctx(), 13.0),
                            rel_color,
                        )
                        .size()
                        .x;
                    let name_width = (ui.available_width() - rel_width - 16.0).max(60.0);
                    let name_response = ui.add_sized(
                        [name_width, 18.0],
                        egui::Label::new(
                            egui::RichText::new(&name)
                                .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                .color(crate::theme::TEXT_PRIMARY),
                        )
                        .truncate()
                        .sense(egui::Sense::click()),
                    );
                    let name_response = name_response
                        .on_hover_cursor(egui::CursorIcon::PointingHand)
                        .on_hover_text(&name);
                    if name_response.clicked() {
                        pending_select = Some((iso.clone(), false));
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(rel_text.clone())
                                .size(13.0)
                                .strong()
                                .color(rel_color),
                        );
                    });
                });
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(&meta_text)
                            .size(10.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    if treaties > 0 {
                        ui.label(
                            egui::RichText::new(format!("{treaties}T"))
                                .size(10.0)
                                .strong()
                                .color(crate::theme::TEXT_SOFT_BRASS),
                        );
                    }
                    if has_trade {
                        ui.label(
                            egui::RichText::new("Comm.")
                                .size(10.0)
                                .color(crate::theme::ACCENT_STEEL),
                        );
                    }
                    if has_energy {
                        ui.label(
                            egui::RichText::new("Energia")
                                .size(10.0)
                                .color(crate::theme::ACCENT_AMBER),
                        );
                    }
                    if sanctioned {
                        ui.label(
                            egui::RichText::new("Sanzionata")
                                .size(10.0)
                                .strong()
                                .color(crate::theme::ACCENT_CRIMSON),
                        );
                    }
                });
                if can_gov_act && !at_war {
                    ui.horizontal_wrapped(|ui| {
                        if theme::button(ui, "Dialogo", ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            pending_action =
                                Some((iso.clone(), crate::foreign::ForeignAction::Improve));
                        }
                        if theme::button(
                            ui,
                            "Trattati & Vertici",
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                        )
                        .clicked()
                        {
                            pending_select = Some((iso.clone(), true));
                        }
                    });
                }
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
            &mut world.3,
            &mut world.2,
            &mut world.4,
            &world.5,
            economies,
            &target,
            action,
            clock.day,
            news,
            None,
        );
        notice.message = message;
    }
}
