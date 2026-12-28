use super::*;

pub(crate) enum WarUiAction {
    Directive(usize, CampaignDirective),
    Priority(usize, ReinforcementPriority),
    Treaty(usize, TreatyTerm),
    Posture(DefensePosture),
    Modernization(DefensePriority),
    Aid(String, AidKind),
    NexusOp(String, crate::nexus::TacticalWarOp),
}

pub(crate) fn war_choice_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    enabled: bool,
) -> bool {
    let (fill, stroke, text_color) = if active {
        (
            crate::theme::BUTTON_PRIMARY_TOP,
            egui::Stroke::new(1.2, crate::theme::BUTTON_PRIMARY_BORDER),
            crate::theme::BUTTON_PRIMARY_TEXT,
        )
    } else {
        (
            crate::theme::BUTTON_BG,
            egui::Stroke::new(1.0, crate::theme::BORDER_MEDIUM),
            crate::theme::TEXT_PRIMARY,
        )
    };
    let text = egui::RichText::new(label)
        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
        .color(text_color);
    ui.add_enabled(
        enabled,
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
    )
    .clicked()
}

pub(crate) fn war_meter(ui: &mut egui::Ui, label: &str, value: f64) {
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(10.5)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{value:.0}"))
                        .size(10.5)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
        });
        let fill = if value >= 50.0 {
            crate::theme::ACCENT_EMERALD
        } else {
            crate::theme::ACCENT_CRIMSON
        };
        theme::meter(
            ui,
            ((value / 100.0).clamp(0.0, 1.0)).max(0.02) as f32,
            fill,
            0.0,
            5.0,
        );
    });
}

pub(crate) fn war_stat(ui: &mut egui::Ui, label: &str, value: String) {
    egui::Frame::new()
        .fill(crate::theme::BG_INPUT)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(label.to_uppercase())
                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(value)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 18.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
        });
}

pub(crate) fn war_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_LG))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, add_contents);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_war(
    ui: &mut egui::Ui,
    focus: &mut NationFocus,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) {
    let player = player_iso();
    let government = world.5.player_government;
    let player_economy = player_nation(economies);
    let wars_snapshot = world.2.clone();
    // Avoid cloning all 173 NationEconomy structs every frame: collect only
    // nations actually involved in active wars (typically 2-6) for war UI reads,
    // and only snapshot/write_back full state when the player clicks an action.
    let mut relevant_isos: std::collections::HashSet<&str> = std::collections::HashSet::new();
    relevant_isos.insert(player);
    for w in &wars_snapshot.fronts {
        relevant_isos.insert(w.attacker.as_str());
        relevant_isos.insert(w.defender.as_str());
        for ally in &w.allies {
            relevant_isos.insert(ally.as_str());
        }
    }
    let war_nations: Vec<NationEconomy> = economies
        .iter()
        .filter(|(n, e)| relevant_isos.contains(n.iso_num.as_str()) || e.controller_iso == player)
        .map(|(_, e)| e.clone())
        .collect();
    let mut action: Option<WarUiAction> = None;

    // Dramatic AI-generated War Command Room header illustration.
    let active_count = wars_snapshot.fronts.len();
    let subtitle = if active_count == 0 {
        "Stato Maggiore in prontezza operativa · Nessun fronte attivo".to_string()
    } else if active_count == 1 {
        "1 conflitto attivo monitorato dallo Stato Maggiore".to_string()
    } else {
        format!("{active_count} conflitti attivi monitorati dallo Stato Maggiore")
    };
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::WarBanner,
        122.0,
        "COMANDO SUPREMO & FORZE ARMATE",
        &subtitle,
        crate::theme::ACCENT_CRIMSON,
    );
    ui.add_space(6.0);

    war_frame(ui, |ui| {
        if let Some(economy) = &player_economy {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("FORZE SCHIERABILI")
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                        .color(crate::theme::ACCENT_BRASS),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Dichiarazione: {:.0} CP · Disponibili: {:.0} CP",
                            WAR_DECLARE_COST, economy.political_capital
                        ))
                        .size(12.5)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(5.0);
            ui.columns(3, |columns| {
                war_stat(
                    &mut columns[0],
                    "Esercito (Terra)",
                    format!("{:.0}", economy.forces.land),
                );
                war_stat(
                    &mut columns[1],
                    "Aeronautica (Aria)",
                    format!("{:.0}", economy.forces.air),
                );
                war_stat(
                    &mut columns[2],
                    "Marina (Mare)",
                    format!("{:.0}", economy.forces.sea),
                );
            });
            ui.add_space(6.0);
            let land_mob = crate::war::land_mobility(economy.infrastructure_quality) * 100.0;
            let fuel_rdy = crate::war::fuel_readiness(economy) * 100.0;
            ui.columns(2, |cols| {
                war_meter(&mut cols[0], "Logistica Terra (Infrastrutture)", land_mob);
                war_meter(&mut cols[1], "Prontezza Aria/Mare (Carburante)", fuel_rdy);
            });
        }
    });

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new("DIFESA IN TEMPO DI PACE")
                .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                .color(crate::theme::TEXT_PRIMARY),
        );
        if !government {
            ui.label(
                egui::RichText::new(
                    "Sei all'opposizione: solo il Governo imposta postura, modernizzazione e aiuti.",
                )
                .size(12.5)
                .color(crate::theme::ACCENT_AMBER),
            );
        }
        if let Some(economy) = &player_economy {
            let profile = crate::war::defense_profile(economy);
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                war_meter(&mut cols[0], "Deterrenza Strategica", profile.deterrence);
                war_meter(&mut cols[1], "Prontezza Operativa", profile.readiness);
            });
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Postura Militare")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.horizontal_wrapped(|ui| {
                for item in DefensePosture::ALL {
                    if war_choice_button(
                        ui,
                        item.label(),
                        item == economy.defense_posture,
                        government,
                    ) {
                        action = Some(WarUiAction::Posture(item));
                    }
                }
            });
            ui.label(
                egui::RichText::new(economy.defense_posture.hint())
                    .size(12.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Priorità di Modernizzazione")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.horizontal_wrapped(|ui| {
                for item in DefensePriority::ALL {
                    if war_choice_button(
                        ui,
                        item.label(),
                        item == economy.defense_priority,
                        government,
                    ) {
                        action = Some(WarUiAction::Modernization(item));
                    }
                }
            });
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new(
                    "Aiuti a nazioni in conflitto: Militari ($2.5B) o Finanziari ($4.0B) con bonus relazioni.",
                )
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
            );
            let targets = crate::war::aid_targets(&wars_snapshot, &war_nations, player);
            if targets.is_empty() {
                ui.label(
                    egui::RichText::new("Nessuna nazione in conflitto disponibile per gli aiuti.")
                        .size(12.5)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            for target in targets {
                ui.horizontal_wrapped(|ui| {
                    crate::flags::draw_flag(ui, &target.iso_num, 15.0);
                    ui.label(
                        egui::RichText::new(format!("{} · {}", target.name, target.role))
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    for kind in AidKind::ALL {
                        let affordable = economy.treasury_b >= kind.cost_b();
                        let label = format!("{} ({:.1}B $)", kind.label(), kind.cost_b());
                        if war_choice_button(ui, &label, false, government && affordable) {
                            action = Some(WarUiAction::Aid(target.iso_num.clone(), kind));
                        }
                    }
                });
            }
        }
    });

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new(format!("CONFLITTI ATTIVI ({})", wars_snapshot.fronts.len()))
                .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                .color(crate::theme::TEXT_PRIMARY),
        );
        if wars_snapshot.fronts.is_empty() {
            ui.label(
                egui::RichText::new(
                    "Nessun fronte aperto. Dalla scheda di una nazione sulla mappa puoi dichiarare guerra.",
                )
                .size(13.0)
                .color(crate::theme::TEXT_MUTED),
            );
        }
        for war in &wars_snapshot.fronts {
            let attacker =
                crate::economy::nation_name(&war.attacker).unwrap_or(war.attacker.as_str());
            let defender =
                crate::economy::nation_name(&war.defender).unwrap_or(war.defender.as_str());
            let mine = war.attacker == player || war.defender == player;
            let target_iso = if mine {
                if war.attacker == player {
                    war.defender.clone()
                } else {
                    war.attacker.clone()
                }
            } else {
                war.defender.clone()
            };
            let shown = if mine {
                crate::war::player_front_progress(war, player)
            } else {
                war.attacker_progress
            };
            let ally_suffix = if war.allies.is_empty() {
                String::new()
            } else {
                let names: Vec<&str> = war
                    .allies
                    .iter()
                    .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso.as_str()))
                    .collect();
                format!(" (+{})", names.join(", "))
            };
            let row = ui
                .horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    crate::flags::draw_flag(ui, &war.attacker, 12.0);
                    ui.label(
                        egui::RichText::new(format!("{} vs ", attacker,))
                            .size(11.5)
                            .color(if mine {
                                crate::theme::ACCENT_CRIMSON
                            } else {
                                crate::theme::TEXT_SECONDARY
                            }),
                    );
                    crate::flags::draw_flag(ui, &war.defender, 12.0);
                    ui.label(
                        egui::RichText::new(format!(
                            "{}{}{}",
                            defender,
                            ally_suffix,
                            if mine { " · tuo" } else { "" }
                        ))
                        .size(11.5)
                        .color(if mine {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::TEXT_SECONDARY
                        }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}{:.0}",
                                if shown > 0.0 { "+" } else { "" },
                                shown
                            ))
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    });
                })
                .response
                .interact(egui::Sense::click())
                .on_hover_cursor(egui::CursorIcon::PointingHand);
            if row.clicked() {
                focus.selected = Some(target_iso);
            }
        }
    });

    for (index, war) in wars_snapshot.fronts.iter().enumerate() {
        if war.attacker != player && war.defender != player {
            continue;
        }
        let enemy_iso = if war.attacker == player {
            war.defender.as_str()
        } else {
            war.attacker.as_str()
        };
        let Some(enemy) = war_nations
            .iter()
            .find(|economy| economy.iso_num == enemy_iso)
        else {
            continue;
        };
        let Some(brief) =
            crate::war::front_brief(war, &war_nations, &wars_snapshot, &world.3, player)
        else {
            continue;
        };
        let progress = crate::war::player_front_progress(war, player);
        let commit = crate::war::commit_of(war, player);
        let directive = crate::war::directive_of(war, player);
        let priority = crate::war::priority_of(war, player);
        let days = (i64::from(clock.day) - i64::from(war.start_day)).max(0);
        let capitulated = war.is_capitulated();
        let player_won = capitulated && war.winner == player;
        let own_exhaustion = player_economy
            .as_ref()
            .map(|economy| economy.war_exhaustion)
            .unwrap_or(0.0);
        egui::Frame::new()
            .fill(crate::theme::CRIMSON_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_XL))
            .inner_margin(egui::Margin::symmetric(11, 10))
            .show(ui, |ui| {
                let enemy_header = ui.add(
                    egui::Button::new(
                        egui::RichText::new(&enemy.name)
                            .size(13.0)
                            .strong()
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .fill(crate::theme::BUTTON_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
                );
                if enemy_header.clicked() {
                    focus.selected = Some(enemy.iso_num.clone());
                }
                if !war.allies.is_empty() {
                    let ally_names: Vec<&str> = war
                        .allies
                        .iter()
                        .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso.as_str()))
                        .collect();
                    ui.label(
                        egui::RichText::new(format!(
                            "Co-belligeranti difensore: {}",
                            ally_names.join(", ")
                        ))
                        .size(10.5)
                        .strong()
                        .color(crate::theme::ACCENT_AMBER),
                    );
                }
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {} {}",
                        if war.attacker == player {
                            "Sei l’attaccante"
                        } else {
                            "Sei il difensore"
                        },
                        days,
                        if days == 1 { "giorno" } else { "giorni" }
                    ))
                    .size(10.5)
                    .color(crate::theme::TEXT_SECONDARY),
                );
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(if capitulated {
                            "Capitolazione"
                        } else {
                            crate::war::front_label(progress)
                        })
                        .size(11.5)
                        .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "{}{:.0}",
                                if progress > 0.0 { "+" } else { "" },
                                progress
                            ))
                            .size(11.5)
                            .color(crate::theme::TEXT_PRIMARY),
                        );
                    });
                });
                let ratio = (((progress + 100.0) / 2.0).clamp(2.0, 100.0)) / 100.0;
                theme::meter(
                    ui,
                    ratio as f32,
                    if progress >= 0.0 {
                        crate::theme::ACCENT_EMERALD
                    } else {
                        crate::theme::ACCENT_CRIMSON
                    },
                    0.0,
                    7.0,
                );
                let half = ((ui.available_width() - 7.0) / 2.0).max(80.0);
                egui::Grid::new(format!("war-meters-{index}"))
                    .num_columns(2)
                    .spacing([7.0, 7.0])
                    .min_col_width(half)
                    .show(ui, |ui| {
                        war_meter(ui, "Controllo", brief.control);
                        war_meter(ui, "Aria", brief.air);
                        ui.end_row();
                        war_meter(ui, "Mare", brief.sea);
                        war_meter(ui, "Rifornimento", brief.supply);
                        ui.end_row();
                    });
                ui.label(
                    egui::RichText::new(format!(
                        "Potenza {:.2} contro {:.2}. Logoramento tuo {:.0}% · loro {:.0}%.",
                        brief.own_power, brief.enemy_power, own_exhaustion, enemy.war_exhaustion
                    ))
                    .size(10.5)
                    .color(crate::theme::TEXT_MUTED),
                );
                for cause in &brief.causes {
                    ui.label(
                        egui::RichText::new(format!("• {cause}"))
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                }
                if !capitulated {
                    ui.label(
                        egui::RichText::new("Direttiva")
                            .size(11.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for item in CampaignDirective::ALL {
                            if war_choice_button(ui, item.label(), item == directive, government) {
                                action = Some(WarUiAction::Directive(index, item));
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new("Priorità rinforzi")
                            .size(11.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.horizontal_wrapped(|ui| {
                        for item in ReinforcementPriority::ALL {
                            if war_choice_button(ui, item.label(), item == priority, government) {
                                action = Some(WarUiAction::Priority(index, item));
                            }
                        }
                    });
                    ui.label(
                        egui::RichText::new(format!(
                            "Schierati: terra {:.0}, aria {:.0}, mare {:.0}.",
                            commit.land, commit.air, commit.sea
                        ))
                        .size(10.5)
                        .color(crate::theme::TEXT_MUTED),
                    );
                    ui.add_space(4.0);
                    let cd_left = if world.8.last_war_op_day > 0
                        && clock.day < world.8.last_war_op_day + 30
                    {
                        world.8.last_war_op_day + 30 - clock.day
                    } else {
                        0
                    };
                    ui.label(
                        egui::RichText::new(if cd_left > 0 {
                            format!("Operazioni Nexus · Guerra <-> Energia & Cyber (ricarica {cd_left}g)")
                        } else {
                            format!(
                                "Operazioni Nexus · Guerra <-> Energia & Cyber (Indice AI {:.0})",
                                world.8.ai_compute_index
                            )
                        })
                        .font(crate::theme::font_ui_bold(ui.ctx(), 11.5))
                        .color(crate::theme::ACCENT_BRASS),
                    );
                    ui.horizontal_wrapped(|ui| {
                        let ops_ready = government && cd_left == 0;
                        if war_choice_button(
                            ui,
                            "Cyber-Attacco Rete (-7 CP · -$1.4B)",
                            false,
                            ops_ready,
                        ) {
                            action = Some(WarUiAction::NexusOp(
                                enemy.iso_num.clone(),
                                crate::nexus::TacticalWarOp::CyberGridAttack,
                            ));
                        }
                        if war_choice_button(
                            ui,
                            "Raid Droni Centrali (-9 CP · -$2.2B)",
                            false,
                            ops_ready,
                        ) {
                            action = Some(WarUiAction::NexusOp(
                                enemy.iso_num.clone(),
                                crate::nexus::TacticalWarOp::DronePlantStrike,
                            ));
                        }
                    });
                }
                if player_won {
                    ui.horizontal_wrapped(|ui| {
                        for term in TreatyTerm::ALL {
                            if war_choice_button(ui, term.label(), false, government) {
                                action = Some(WarUiAction::Treaty(index, term));
                            }
                        }
                    });
                }
                if capitulated && !player_won {
                    ui.label(
                        egui::RichText::new("Hai capitolato. Il vincitore impone l’occupazione.")
                            .size(11.5)
                            .color(crate::theme::ACCENT_CRIMSON),
                    );
                }
            });
    }

    let held: Vec<(String, String, String)> = war_nations
        .iter()
        .filter(|economy| economy.iso_num != player && economy.controller_iso == player)
        .map(|economy| {
            (
                economy.iso_num.clone(),
                economy.name.clone(),
                if economy.is_annexed() {
                    "annesso"
                } else {
                    "occupato"
                }
                .to_string(),
            )
        })
        .collect();
    if !held.is_empty() {
        war_frame(ui, |ui| {
            ui.label(
                egui::RichText::new("Territori")
                    .size(12.5)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
            );
            for (iso_num, name, status) in &held {
                let territory = ui.add(
                    egui::Button::new(
                        egui::RichText::new(format!("{name} · {status}"))
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .fill(crate::theme::BUTTON_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
                );
                if territory.clicked() {
                    focus.selected = Some(iso_num.clone());
                }
            }
        });
    }

    if let Some(pending) = action {
        let mut nations = nation_slice(economies);
        let message = match pending {
            WarUiAction::Directive(index, directive) => {
                crate::war::set_directive(&mut world.2, player, government, index, directive)
            }
            WarUiAction::Priority(index, priority) => {
                crate::war::set_priority(&mut world.2, player, government, index, priority)
            }
            WarUiAction::Treaty(index, term) => match crate::war::settle_war_treaty(
                &mut world.2,
                &mut nations,
                &mut world.3,
                player,
                government,
                index,
                term,
                clock.day,
            ) {
                Ok(item) => {
                    sfx.play(SfxKind::TreatySigned);
                    news.push(item.day, item.text());
                    Ok(item.body)
                }
                Err(message) => Err(message),
            },
            WarUiAction::Posture(posture) => {
                crate::war::set_defense_posture(&mut nations, player, government, posture)
            }
            WarUiAction::Modernization(priority) => {
                crate::war::set_defense_priority(&mut nations, player, government, priority)
            }
            WarUiAction::Aid(target, kind) => match crate::war::send_aid(
                &mut nations,
                &world.2,
                &mut world.3,
                player,
                &target,
                kind,
                government,
                clock.day,
            ) {
                Ok(report) => {
                    news.push_draft(&report.news);
                    Ok(report.message)
                }
                Err(message) => Err(message),
            },
            WarUiAction::NexusOp(target, op) => match crate::nexus::execute_tactical_war_op(
                &mut world.8,
                &mut nations,
                &mut world.2,
                clock.day,
                &target,
                op,
                government,
            ) {
                Ok((msg, draft)) => {
                    sfx.play(SfxKind::Alert);
                    news.push_draft(&draft);
                    Ok(msg)
                }
                Err(message) => Err(message),
            },
        };
        notice.message = match message {
            Ok(message) | Err(message) => message,
        };
        write_back(economies, &nations);
    }
    if !notice.message.is_empty() {
        ui.label(
            egui::RichText::new(&notice.message)
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
        );
    }
}
