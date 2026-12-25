use super::*;

#[allow(clippy::too_many_arguments)]
pub(crate) fn intel_kpi_card(
    ui: &mut egui::Ui,
    label: &str,
    value: &str,
    detail: &str,
    color: egui::Color32,
) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(9.5)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(egui::RichText::new(value).size(15.0).strong().color(color));
            if !detail.is_empty() {
                ui.label(
                    egui::RichText::new(detail)
                        .size(9.5)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
        });
}

pub(crate) fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    _selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    opposition_notice(ui, world.5.player_government);
    if !world.5.player_government {
        return;
    }
    let Some(agency) = world.3.agency(player_iso()).cloned() else {
        ui.label("Nessuna agenzia di intelligence disponibile per questa nazione.");
        return;
    };
    ui.add_space(4.0);
    ui.columns(4, |columns| {
        intel_kpi_card(
            &mut columns[0],
            "IP DISPONIBILI",
            &format!("{:.0}/100", agency.intel_points().floor()),
            "",
            crate::theme::ACCENT_BRASS,
        );
        intel_kpi_card(
            &mut columns[1],
            "AGENTI",
            &format!("{}/6", agency.agent_count()),
            "",
            crate::theme::TEXT_PRIMARY,
        );
        intel_kpi_card(
            &mut columns[2],
            "BUDGET",
            agency.budget_level.label(),
            &format!(
                "{:.1} mld/mese · +{:.0} IP/m",
                agency.budget_level.monthly_cost(),
                agency.budget_level.monthly_points()
            ),
            crate::theme::ACCENT_STEEL,
        );
        intel_kpi_card(
            &mut columns[3],
            "POSTURA",
            agency.posture.label(),
            "Controspionaggio",
            crate::theme::TEXT_PRIMARY,
        );
    });
    ui.add_space(6.0);
    let mut pending_budget: Option<crate::intel::BudgetLevel> = None;
    let mut pending_posture: Option<crate::intel::Posture> = None;
    let mut pending_sweep = false;
    let mut pending_recruit = false;
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new("Budget operativo")
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                for level in crate::intel::BudgetLevel::ALL {
                    let active = agency.budget_level == level;
                    let response = theme::segmented_button(ui, level.label(), active, true)
                        .on_hover_text(format!(
                            "{}: {:.1} mld/mese · +{:.0} IP/mese",
                            level.label(),
                            level.monthly_cost(),
                            level.monthly_points()
                        ));
                    if response.clicked() {
                        pending_budget = Some(level);
                    }
                }
            });
            ui.add_space(2.0);
            ui.label(
                egui::RichText::new("Postura di controspionaggio")
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                for posture in crate::intel::Posture::ALL {
                    let active = agency.posture == posture;
                    if theme::segmented_button(ui, posture.label(), active, true).clicked() {
                        pending_posture = Some(posture);
                    }
                }
            });
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let can_sweep = agency.intel_points() >= 12.0;
                let sweep = theme::button_enabled(
                    ui,
                    "Rastrella",
                    ButtonVariant::Secondary,
                    ButtonSize::Small,
                    can_sweep,
                )
                .on_hover_text(if can_sweep {
                    "Rastrellamento controspionaggio: 12 IP · disponibile ogni 30 giorni"
                } else {
                    "Servono 12 IP per il rastrellamento"
                });
                if sweep.clicked() && can_sweep {
                    pending_sweep = true;
                }
                let can_recruit = agency.intel_points() >= 15.0 && agency.agent_count() < 6;
                let recruit = theme::button_enabled(
                    ui,
                    "Recluta",
                    ButtonVariant::Emerald,
                    ButtonSize::Small,
                    can_recruit,
                )
                .on_hover_text(if can_recruit {
                    "Recluta un nuovo agente: 15 IP · $0.4B · massimo 6 agenti"
                } else if agency.agent_count() >= 6 {
                    "Organico completo: massimo 6 agenti"
                } else {
                    "Servono 15 IP per reclutare un agente"
                });
                if recruit.clicked() && can_recruit {
                    pending_recruit = true;
                }
            });
        });
    ui.add_space(6.0);
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                crate::icons::icon(ui, Icon::Users, 14.0, crate::theme::ACCENT_BRASS);
                ui.label(
                    egui::RichText::new(format!(
                        "Organico Agenti Operativi ({}/6)",
                        agency.agent_count()
                    ))
                    .size(11.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
                );
            });
            let cards = agency.agent_cards();
            if cards.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nessun agente operativo. Recluta un agente (15 IP · $0.4B).",
                    )
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            }
            for card in &cards {
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::ROW_DARK_BORDER))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new(&card.label)
                                    .size(11.5)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new(card.status)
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
                        });
                    });
            }
        });
    if let Some(level) = pending_budget {
        notice.message = run_intel_budget(&mut world.3, &world.5, economies, level);
    }
    if let Some(posture) = pending_posture {
        notice.message = run_intel_posture(&mut world.3, &world.5, economies, posture);
    }
    if pending_sweep {
        notice.message = run_intel_sweep(&mut world.3, &world.5, clock, economies);
    }
    if pending_recruit {
        notice.message = run_intel_recruit(&mut world.3, &world.5, clock, economies);
    }
}
