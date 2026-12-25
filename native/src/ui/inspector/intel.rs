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
    if !world.5.player_government {
        opposition_notice(ui, false);
        return;
    }
    let target = nation.iso_num.clone();
    let Some(agency) = world.3.agency(player_iso()).cloned() else {
        ui.label("Agenzia assente");
        return;
    };
    let (capital, treasury) = player_nation(economies)
        .map(|player| (player.political_capital, player.treasury_b))
        .unwrap_or((0.0, -30.0));
    ui.label(
        egui::RichText::new(format!(
            "Operazioni coperte contro {} · {:.0} IP disponibili",
            nation.name,
            agency.intel_points().floor()
        ))
        .size(11.0)
        .strong()
        .color(crate::theme::TEXT_SECONDARY),
    );
    let col_w = ((ui.available_width() - 7.0) / 2.0).max(90.0);
    let mut launch: Option<crate::intel::OpKind> = None;
    egui::Grid::new("inspector-intel-ops")
        .num_columns(2)
        .spacing([7.0, 5.0])
        .show(ui, |ui| {
            for (index, kind) in crate::intel::OpKind::ALL.into_iter().enumerate() {
                let (cost_ip, cost_b, cost_cp, min_infiltration, min_dossier, duration) =
                    kind.ui_cost();
                let enabled = agency.intel_points() >= cost_ip
                    && capital >= cost_cp
                    && treasury > -30.0;
                let cost = format!(
                    "Costo: {cost_ip:.0} IP · ${cost_b:.1}B · {cost_cp:.0} CP · {duration}g\nPrerequisiti: Infiltrazione {min_infiltration:.0}% · Dossier {min_dossier:.0}%"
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
                    ButtonSurface::Standard,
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
            &mut world.3,
            &world.2,
            &world.5,
            clock,
            economies,
            &target,
            kind,
        );
    }
    ui.add_space(4.0);
    ui.label(
        egui::RichText::new("Agenti")
            .size(11.0)
            .strong()
            .color(crate::theme::TEXT_SECONDARY),
    );
    let cards = agency.agent_cards();
    let mut assign_id: Option<String> = None;
    let mut exfil = false;
    if cards.is_empty() {
        ui.label(
            egui::RichText::new("Nessun agente operativo.")
                .size(11.0)
                .color(crate::theme::TEXT_MUTED),
        );
    }
    for card in &cards {
        ui.horizontal_wrapped(|ui| {
            ui.label(
                egui::RichText::new(&card.label)
                    .size(11.0)
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(format!("· {}", card.status))
                    .size(10.0)
                    .strong()
                    .color(intel_status_color(card.status)),
            );
            if let Some(assigned) = &card.assigned {
                ui.label(
                    egui::RichText::new(format!("→ {assigned}"))
                        .size(10.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            if card.ready
                && theme::button(ui, "Assegna", ButtonVariant::Secondary, ButtonSize::Small)
                    .clicked()
            {
                assign_id = Some(card.id.clone());
            }
        });
    }
    if theme::button(ui, "Ripiega rete", ButtonVariant::Ghost, ButtonSize::Small)
        .on_hover_text(format!("Ritira la rete e libera l'agente da {target}"))
        .clicked()
    {
        exfil = true;
    }
    if let Some(id) = assign_id {
        notice.message = run_intel_assign(&mut world.3, &world.5, economies, &target, &id);
    }
    if exfil {
        notice.message = run_intel_exfil(&mut world.3, &world.5, economies, &target);
    }
}
