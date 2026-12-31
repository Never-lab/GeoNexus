use super::*;

pub(crate) fn draw_tab_intelligence(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    let player_iso = world.player.iso();
    let is_gov = world.campaign.player_government;
    if world.intel.agency(player_iso).is_none() {
        let snapshot: Vec<NationEconomy> = economies.iter().map(|(_, e)| e.clone()).collect();
        crate::intel::ensure_player_agency(player_iso, &mut world.intel, &snapshot);
    }
    let Some(agency) = world.intel.agency(player_iso).cloned() else {
        crate::theme::section()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new("Nessuna agenzia di intelligence attiva")
                        .size(13.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "I servizi di sicurezza non sono ancora stati inizializzati per questa nazione.",
                    )
                    .size(12.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            });
        return;
    };

    // AI-generated National Intelligence Operations Center header illustration.

    // Foreign target dossier card (#55): always populated whenever any foreign
    // nation is selected so selecting a foreign country never leaves Intelligence
    // empty or disconnected from the map selection.
    let mut pending_target_op: Option<(String, crate::intel::OpKind)> = None;
    let mut pending_target_assign: Option<(String, String)> = None;
    if let Some(target_nation) = selected.filter(|n| n.iso_num != player_iso) {
        let summary = agency.target_summary(&target_nation.iso_num);
        let relation = world.intel.relation(player_iso, &target_nation.iso_num);
        let sanctioned = world
            .intel
            .sanctions_against(player_iso, &target_nation.iso_num);
        let (capital, treasury, gdp_b) = player_nation(player_iso, economies)
            .map(|p| (p.political_capital, p.treasury_b, p.gdp_b))
            .unwrap_or((0.0, -30.0, 0.0));
        crate::theme::section()
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 7.0;
                    crate::flags::draw_flag(ui, &target_nation.iso_num, 18.0);
                    ui.label(
                        egui::RichText::new(format!("Dossier Estero · {}", target_nation.name))
                            .font(crate::theme::font_ui_regular(ui.ctx(), 15.0))
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let status_text = if summary.compromised {
                            "Rete compromessa"
                        } else if summary.has_network {
                            "Rete attiva"
                        } else {
                            "Nessuna cellula"
                        };
                        let status_color = if summary.compromised {
                            crate::theme::TEXT_DANGER
                        } else if summary.has_network {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_MUTED
                        };
                        ui.label(
                            egui::RichText::new(status_text)
                                .size(12.0)
                                .color(status_color),
                        );
                    });
                });
                ui.add_space(5.0);
                ui.columns(3, |cols| {
                    crate::theme::stat_note(
                        &mut cols[0],
                        "Infiltrazione",
                        &format!("{:.0}%", summary.infiltration_pct.round()),
                        if summary.has_network {
                            "Cellula presente"
                        } else {
                            "Non infiltrata"
                        },
                        if summary.infiltration_pct >= 40.0 {
                            crate::theme::ACCENT_EMERALD
                        } else {
                            crate::theme::ACCENT_STEEL
                        },
                    );
                    crate::theme::stat_note(
                        &mut cols[1],
                        "Dossier",
                        &format!("{:.0}%", summary.dossier_pct.round()),
                        if summary.dossier_pct > 0.0 {
                            "Dati raccolti"
                        } else {
                            "Vuoto"
                        },
                        crate::theme::ACCENT_BRASS,
                    );
                    crate::theme::stat_note(
                        &mut cols[2],
                        "Copertura",
                        &format!("{:.0}%", summary.cover_pct.round()),
                        &format!("Rel. {:+.0}", relation),
                        if summary.compromised {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::TEXT_PRIMARY
                        },
                    );
                });
                ui.add_space(5.0);
                if !summary.has_network && summary.dossier_pct <= 0.0 {
                    ui.label(
                        egui::RichText::new(format!(
                            "Nessuna informazione raccolta su {}. Avvia un'infiltrazione o assegna un agente per aprire il dossier.",
                            target_nation.name
                        ))
                        .size(12.0)
                        .color(crate::theme::TEXT_MUTED),
                    );
                } else if sanctioned {
                    ui.label(
                        egui::RichText::new(format!(
                            "Sanzioni attive verso {} · {} operazioni coperte in corso.",
                            target_nation.name, summary.active_ops
                        ))
                        .size(12.0)
                        .color(crate::theme::ACCENT_AMBER),
                    );
                }
                if is_gov {
                    ui.add_space(4.0);
                    ui.horizontal_wrapped(|ui| {
                        for kind in [
                            crate::intel::OpKind::InfiltrateNetwork,
                            crate::intel::OpKind::ExtractDossier,
                        ] {
                            let (cost_ip, cost_b, cost_cp, min_inf, min_dos, dur) = kind.ui_cost(gdp_b);
                            let can_run = agency.intel_points() >= cost_ip
                                && capital >= cost_cp
                                && treasury > -30.0;
                            let btn = theme::button_enabled(
                                ui,
                                kind.label(),
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                                can_run,
                            )
                            .on_hover_text(format!(
                                "{cost_ip:.0} IP · {} · {cost_cp:.0} CP · {dur}g (req. inf {min_inf:.0}%, dossier {min_dos:.0}%)",
                                crate::economy::format_billions(cost_b)
                            ));
                            if btn.clicked() && can_run {
                                pending_target_op = Some((target_nation.iso_num.clone(), kind));
                            }
                        }
                        if let Some(ready_agent) =
                            agency.agent_cards().into_iter().find(|c| c.ready)
                        {
                            if theme::button(
                                ui,
                                "Schiera agente",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                            )
                            .on_hover_text(format!(
                                "Assegna {} in {}",
                                ready_agent.label, target_nation.name
                            ))
                            .clicked()
                            {
                                pending_target_assign =
                                    Some((target_nation.iso_num.clone(), ready_agent.id));
                            }
                        }
                    });
                }
            });
        ui.add_space(6.0);
    }

    if !is_gov {
        crate::theme::notice(crate::theme::ACCENT_AMBER)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    egui::RichText::new(
                        "Ruolo Opposizione: puoi consultare lo stato dei servizi e i dossier esistenti, ma budget, reclutamento e operazioni coperte sono riservati al Governo.",
                    )
                    .size(12.0)
                    .color(crate::theme::ACCENT_AMBER),
                );
            });
        ui.add_space(6.0);
    }

    ui.add_space(14.0);
    let gdp_b = player_nation(player_iso, economies).map_or(0.0, |player| player.gdp_b);
    let recruit_cost = crate::economy::format_billions(crate::intel::recruit_cost_b(gdp_b));
    ui.columns(4, |columns| {
        crate::theme::stat_note(
            &mut columns[0],
            "Punti Intelligence (IP)",
            &format!("{:.0}/100", agency.intel_points().floor()),
            "",
            crate::theme::TEXT_PRIMARY,
        );
        crate::theme::stat_note(
            &mut columns[1],
            "Agenti",
            &format!("{}/6", agency.agent_count()),
            "",
            crate::theme::TEXT_PRIMARY,
        );
        crate::theme::stat_note(
            &mut columns[2],
            "Budget",
            agency.budget_level.label(),
            &format!(
                "{} e +{:.0} IP al mese",
                crate::economy::format_billions(agency.budget_level.monthly_cost(gdp_b)),
                agency.budget_level.monthly_points()
            ),
            crate::theme::TEXT_PRIMARY,
        );
        crate::theme::stat_note(
            &mut columns[3],
            "Postura",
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
    crate::theme::section()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::theme::section_title(ui, "Budget dei servizi");
            ui.add(
                egui::Label::new(
                    egui::RichText::new(
                        "Ogni mese il Tesoro finanzia i punti intelligence (IP), che servono per infiltrare reti, estrarre dossier e reclutare agenti.",
                    )
                    .size(13.0)
                    .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                for level in crate::intel::BudgetLevel::ALL {
                    let active = agency.budget_level == level;
                    let cost = crate::economy::format_billions(level.monthly_cost(gdp_b));
                    let btn_label = format!(
                        "{} ({cost} · +{:.0} IP)",
                        level.label(),
                        level.monthly_points()
                    );
                    let response = theme::segmented_button(ui, &btn_label, active, is_gov)
                        .on_hover_text(format!(
                            "{}: costa {cost} al mese e genera +{:.0} Punti Intelligence al mese",
                            level.label(),
                            level.monthly_points()
                        ));
                    if response.clicked() && is_gov {
                        pending_budget = Some(level);
                    }
                }
            });
            ui.add_space(8.0);
            crate::theme::section_title(ui, "Controspionaggio");
            let posture_explain = match agency.posture {
                crate::intel::Posture::Passive => {
                    "Controlli minimi. Nessun attrito diplomatico, ma reti estere e sabotaggi passano più facilmente."
                }
                crate::intel::Posture::Vigilant => {
                    "Equilibrio tra sicurezza interna (protegge rete elettrica e dossier) e normali relazioni diplomatiche."
                }
                crate::intel::Posture::Lockdown => {
                    "Controlli serrati che smantellano le cellule straniere e abbattono il rischio di sabotaggi cyber ed energetici."
                }
            };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(posture_explain)
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(5.0, 5.0);
                for posture in crate::intel::Posture::ALL {
                    let active = agency.posture == posture;
                    if theme::segmented_button(ui, posture.label(), active, is_gov).clicked()
                        && is_gov
                    {
                        pending_posture = Some(posture);
                    }
                }
            });
            ui.add_space(8.0);
            crate::theme::section_title(ui, "Azioni dirette");
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "Il rastrellamento scopre ed espelle le spie straniere. Un nuovo agente costa anche {recruit_cost}, fino a sei in organico.",
                    ))
                    .size(13.0)
                    .color(crate::theme::TEXT_MUTED),
                )
                .wrap(),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                let can_sweep = is_gov && agency.intel_points() >= 12.0;
                let sweep = theme::button_enabled(
                    ui,
                    "Rastrella spie (12 IP)",
                    ButtonVariant::Secondary,
                    ButtonSize::Medium,
                    can_sweep,
                )
                .on_hover_text(if !is_gov {
                    "Riservato al Governo"
                } else if agency.intel_points() >= 12.0 {
                    "Rastrellamento controspionaggio: 12 IP · disponibile ogni 30 giorni"
                } else {
                    "Servono 12 IP per il rastrellamento"
                });
                if sweep.clicked() && can_sweep {
                    pending_sweep = true;
                }
                let can_recruit =
                    is_gov && agency.intel_points() >= 15.0 && agency.agent_count() < 6;
                let recruit = theme::button_enabled(
                    ui,
                    "Recluta agente (15 IP)",
                    ButtonVariant::Secondary,
                    ButtonSize::Medium,
                    can_recruit,
                )
                .on_hover_text(if !is_gov {
                    "Riservato al Governo".to_string()
                } else if agency.agent_count() >= 6 {
                    "Organico completo: massimo 6 agenti".to_string()
                } else if agency.intel_points() >= 15.0 {
                    format!("Recluta un nuovo agente: 15 IP · {recruit_cost} · massimo 6 agenti")
                } else {
                    "Servono 15 IP per reclutare un agente".to_string()
                });
                if recruit.clicked() && can_recruit {
                    pending_recruit = true;
                }
            });
        });
    ui.add_space(6.0);
    // Active covert operations & networks summary
    crate::theme::section()
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            crate::theme::section_title_with(
                ui,
                "Operazioni e reti estere",
                format!(
                    "{} operazioni · {} reti",
                    agency.operations.len(),
                    agency.active_network_targets().len()
                ),
            );
            ui.add_space(4.0);
            let networks = agency.active_network_targets();
            if agency.operations.is_empty() && networks.is_empty() {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "Nessuna operazione o rete attiva. Seleziona una nazione sulla mappa per avviarne una dalla sua scheda.",
                        )
                        .size(14.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            } else {
                for op in &agency.operations {
                    let target_name =
                        crate::economy::nation_name(&op.target).unwrap_or(op.target.as_str());
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, &op.target, 15.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{} → {} ({} giorni rimanenti)",
                                op.kind.label(),
                                target_name,
                                op.days_left
                            ))
                            .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                }
                for (iso, summary) in networks.iter().take(6) {
                    let name = crate::economy::nation_name(iso).unwrap_or(iso.as_str());
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, iso, 15.0);
                        ui.label(
                            egui::RichText::new(format!(
                                "{name}: infiltrazione {:.0}% · dossier {:.0}%",
                                summary.infiltration_pct, summary.dossier_pct
                            ))
                            .size(14.0)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                }
            }
        });
    ui.add_space(6.0);
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::theme::section_title_with(ui, "Agenti", format!("{} di 6", agency.agent_count()));
        ui.add_space(4.0);
        let cards = agency.agent_cards();
        if cards.is_empty() {
            ui.label(
                egui::RichText::new("Nessun agente operativo. Reclutane uno dalle azioni dirette.")
                    .size(14.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
        }
        for card in &cards {
            crate::theme::row().show(ui, |ui| {
                ui.set_width(ui.available_width());
                let status = match &card.assigned {
                    Some(iso) => format!(
                        "{} · {}",
                        card.status,
                        crate::economy::nation_name(iso).unwrap_or(iso.as_str())
                    ),
                    None => card.status.to_string(),
                };
                crate::theme::title_with_status(
                    ui,
                    &card.label,
                    14.0,
                    &status,
                    intel_status_color(card.status),
                );
            });
        }
    });
    if let Some((target, kind)) = pending_target_op {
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
    if let Some((target, agent_id)) = pending_target_assign {
        notice.message = run_intel_assign(
            player_iso,
            &mut world.intel,
            &world.campaign,
            economies,
            &target,
            &agent_id,
        );
    }
    if let Some(level) = pending_budget {
        notice.message = run_intel_budget(
            player_iso,
            &mut world.intel,
            &world.campaign,
            economies,
            level,
        );
    }
    if let Some(posture) = pending_posture {
        notice.message = run_intel_posture(
            player_iso,
            &mut world.intel,
            &world.campaign,
            economies,
            posture,
        );
    }
    if pending_sweep {
        notice.message = run_intel_sweep(
            player_iso,
            &mut world.intel,
            &world.campaign,
            clock,
            economies,
        );
    }
    if pending_recruit {
        notice.message = run_intel_recruit(
            player_iso,
            &mut world.intel,
            &world.campaign,
            clock,
            economies,
        );
    }
}
