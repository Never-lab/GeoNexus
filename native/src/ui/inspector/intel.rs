use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn intel_status_color(status: &str) -> egui::Color32 {
    match status {
        "Pronto" => crate::theme::TEXT_OK,
        "Schierato" => crate::theme::ACCENT_STEEL,
        "Compromesso" => crate::theme::TEXT_WARN,
        _ => crate::theme::TEXT_DANGER,
    }
}

pub(crate) fn draw_inspector_intel(
    ui: &mut egui::Ui,
    nation: &Nation,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    let player_iso = world.player.iso();
    if !world.campaign.player_government {
        opposition_notice(ui, false);
        return;
    }
    let target = nation.iso_num.clone();
    let Some(agency) = world.intel.agency(player_iso).cloned() else {
        ui.label("Agenzia assente");
        return;
    };
    let (capital, treasury, gdp_b) = player_nation(player_iso, economies)
        .map(|player| (player.political_capital, player.treasury_b, player.gdp_b))
        .unwrap_or((0.0, -30.0, 0.0));
    let summary = agency.target_summary(&target);
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        let (status, status_color) = if summary.compromised {
            ("Compromessa", crate::theme::TEXT_DANGER)
        } else if summary.has_network {
            ("Rete attiva", crate::theme::TEXT_OK)
        } else {
            ("Nessuna cellula", crate::theme::TEXT_MUTED)
        };
        crate::theme::title_with_status(ui, "Rete locale", 14.0, status, status_color);
        ui.columns(3, |columns| {
            for (column, (label, value)) in columns.iter_mut().zip([
                ("Infiltrazione", summary.infiltration_pct),
                ("Dossier", summary.dossier_pct),
                ("Copertura", summary.cover_pct),
            ]) {
                crate::theme::stat(
                    column,
                    label,
                    &format!("{value:.0}%"),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
            }
        });
        if !summary.has_network && summary.dossier_pct <= 0.0 {
            ui.label(
                egui::RichText::new(
                    "Nessun dato raccolto: avvia un’infiltrazione o assegna un agente.",
                )
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
            );
        }
    });
    ui.add_space(4.0);
    crate::theme::section_title_with(
        ui,
        "Operazioni coperte",
        format!("{:.0} IP disponibili", agency.intel_points().floor()),
    );
    let col_w = ((ui.available_width() - 7.0) / 2.0).max(90.0);
    let mut launch: Option<crate::intel::OpKind> = None;
    egui::Grid::new("inspector-intel-ops")
        .num_columns(2)
        .spacing([7.0, 5.0])
        .show(ui, |ui| {
            for (index, kind) in crate::intel::OpKind::ALL.into_iter().enumerate() {
                let (cost_ip, cost_b, cost_cp, min_infiltration, min_dossier, duration) =
                    kind.ui_cost(gdp_b);
                let enabled = agency.intel_points() >= cost_ip
                    && capital >= cost_cp
                    && treasury > -30.0;
                let cost = format!(
                    "Costo: {cost_ip:.0} IP · {} · {cost_cp:.0} CP · {duration}g\nPrerequisiti: Infiltrazione {min_infiltration:.0}% · Dossier {min_dossier:.0}%",
                    crate::economy::format_billions(cost_b)
                );
                let tooltip = if enabled {
                    cost
                } else {
                    format!("{cost}\nRisorse o prerequisiti insufficienti")
                };
                let response = theme::button_sized_surface(
                    ui,
                    kind.label(),
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    egui::vec2(col_w, 24.0),
                    enabled,
                )
                .on_hover_text(tooltip);
                if response.clicked() && enabled {
                    launch = Some(kind);
                }
                if index % 2 == 1 {
                    ui.end_row();
                }
            }
        });
    if let Some(kind) = launch {
        notice.message = run_intel_op(
            player_iso,
            &mut world.intel,
            &world.wars,
            &world.campaign,
            clock,
            economies,
            &target,
            kind,
        );
    }
    ui.add_space(12.0);
    crate::theme::section_title(ui, "Agenti");
    let cards = agency.agent_cards();
    let mut assign_id: Option<String> = None;
    let mut exfil = false;
    if cards.is_empty() {
        ui.label(
            egui::RichText::new("Nessun agente operativo.")
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
        );
    }
    for card in &cards {
        crate::theme::row().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(24.0);
                ui.label(
                    egui::RichText::new(&card.label)
                        .size(13.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if card.ready {
                        if theme::button(ui, "Assegna", ButtonVariant::Secondary, ButtonSize::Small)
                            .clicked()
                        {
                            assign_id = Some(card.id.clone());
                        }
                    } else {
                        let place = card
                            .assigned
                            .as_deref()
                            .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso));
                        let status = match place {
                            Some(place) => format!("{} · {place}", card.status),
                            None => card.status.to_string(),
                        };
                        ui.label(
                            egui::RichText::new(status)
                                .size(12.0)
                                .color(intel_status_color(card.status)),
                        );
                    }
                });
            });
        });
    }
    if theme::button(
        ui,
        "Ripiega rete",
        ButtonVariant::Secondary,
        ButtonSize::Small,
    )
    .on_hover_text(format!("Ritira la rete e libera l'agente da {target}"))
    .clicked()
    {
        exfil = true;
    }
    if let Some(id) = assign_id {
        notice.message = run_intel_assign(
            player_iso,
            &mut world.intel,
            &world.campaign,
            economies,
            &target,
            &id,
        );
    }
    if exfil {
        notice.message = run_intel_exfil(
            player_iso,
            &mut world.intel,
            &world.campaign,
            economies,
            &target,
        );
    }
}
