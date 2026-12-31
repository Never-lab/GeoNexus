use super::*;

pub(crate) enum WarUiAction {
    Directive(usize, CampaignDirective),
    Priority(usize, ReinforcementPriority),
    /// Reopen the treaty window put off with "Decidi dopo".
    OpenTreaty(usize),
    Ceasefire(String),
    Garrison(String, bool),
    Withdraw(String),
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
    theme::segmented_button(ui, label, active, enabled).clicked()
}

/// One-shot action of the war room, as opposed to the persistent choices.
fn war_action_button(ui: &mut egui::Ui, label: &str, enabled: bool) -> bool {
    theme::button_enabled(
        ui,
        label,
        ButtonVariant::Secondary,
        ButtonSize::Small,
        enabled,
    )
    .clicked()
}

pub(crate) fn war_frame(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    crate::theme::section().show(ui, add_contents);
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
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) {
    let player = world.player.iso();
    let government = world.campaign.player_government;
    let player_economy = player_nation(player, economies);
    let wars_snapshot = world.wars.clone();
    // References to every nation: allies that defend without fighting count in the
    // power of a front too (#193), and cloning 173 economies a frame is not an option.
    let war_nations: Vec<&NationEconomy> = economies.iter().map(|(_, economy)| economy).collect();
    let mut action: Option<WarUiAction> = None;

    if let Some(refusal) = player_economy
        .as_ref()
        .and_then(|economy| economy.occupation_refusal())
    {
        let left =
            crate::mandate::LIBERATION_POINTS.saturating_sub(world.mandate.liberation_points);
        crate::theme::notice(crate::theme::ACCENT_CRIMSON).show(ui, |ui| {
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "{refusal} Liberazione entro {left} giorni, prima se l’occupante si indebolisce."
                    ))
                    .size(13.0)
                    .color(crate::theme::TEXT_PRIMARY),
                )
                .wrap(),
            );
        });
    }

    war_frame(ui, |ui| {
        if let Some(economy) = &player_economy {
            ui.horizontal(|ui| {
                crate::theme::section_title(ui, "Forze schierabili");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "Dichiarare guerra costa {:.0} CP, ne hai {:.0}",
                            WAR_DECLARE_COST, economy.political_capital
                        ))
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    );
                });
            });
            ui.add_space(5.0);
            ui.columns(3, |columns| {
                crate::theme::stat(
                    &mut columns[0],
                    "Esercito",
                    &format!("{:.0}", economy.forces.land),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
                crate::theme::stat(
                    &mut columns[1],
                    "Aeronautica",
                    &format!("{:.0}", economy.forces.air),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
                crate::theme::stat(
                    &mut columns[2],
                    "Marina",
                    &format!("{:.0}", economy.forces.sea),
                    crate::theme::TEXT_PRIMARY,
                    None,
                );
            });
            ui.add_space(6.0);
            let land_mob = crate::war::land_mobility(economy.infrastructure_quality) * 100.0;
            let fuel_rdy = crate::war::fuel_readiness(economy) * 100.0;
            ui.columns(2, |cols| {
                crate::theme::stat_meter(&mut cols[0], "Logistica terrestre", land_mob);
                crate::theme::stat_meter(&mut cols[1], "Carburante aria e mare", fuel_rdy);
            });
        }
    });

    war_frame(ui, |ui| {
        crate::theme::section_title(ui, "Difesa in tempo di pace");
        if !government {
            ui.label(
                egui::RichText::new(
                    "Sei all'opposizione: solo il Governo imposta postura, modernizzazione e aiuti.",
                )
                .size(13.0)
                .color(crate::theme::ACCENT_AMBER),
            );
        }
        if let Some(economy) = &player_economy {
            let profile = crate::war::defense_profile(economy);
            ui.add_space(4.0);
            ui.columns(2, |cols| {
                crate::theme::stat_meter(&mut cols[0], "Deterrenza", profile.deterrence);
                crate::theme::stat_meter(&mut cols[1], "Prontezza operativa", profile.readiness);
            });
            ui.add_space(5.0);
            ui.label(
                egui::RichText::new("Postura")
                    .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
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
            let change = match economy.pending_posture {
                Some(change) => format!(
                    "Passaggio a {} in corso: operativo tra {} giorni. Fino ad allora vale la postura {}.",
                    change.posture.label(),
                    change.ready_day.saturating_sub(clock.day),
                    economy.defense_posture.label()
                ),
                None => format!(
                    "Cambiare postura costa {:.0} CP e richiede {} giorni.",
                    crate::war::POSTURE_CHANGE_COST,
                    crate::war::POSTURE_CHANGE_DAYS
                ),
            };
            ui.add(
                egui::Label::new(egui::RichText::new(change).size(12.0).color(
                    if economy.pending_posture.is_some() {
                        crate::theme::ACCENT_AMBER
                    } else {
                        crate::theme::TEXT_SECONDARY
                    },
                ))
                .wrap(),
            );
            ui.add_space(4.0);
            ui.label(
                egui::RichText::new("Priorità di modernizzazione")
                    .font(crate::theme::font_ui_regular(ui.ctx(), 13.0))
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
            ui.label(
                egui::RichText::new(economy.defense_priority.hint())
                    .size(12.0)
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.add_space(8.0);
            crate::theme::section_title(ui, "Aiuti a nazioni in conflitto");
            let aid_forces = economy.defense_priority.aid_forces();
            let financial = format_billions(AidKind::Financial.cost_b(economy.gdp_b));
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "Militari ({}): +{:.1} Esercito, +{:.1} Aria, +{:.1} Mare al partner, +{:.0} rel. · Finanziari ({financial}): +{financial} cassa partner, +{:.0} rel.",
                        format_billions(AidKind::Military.cost_b(economy.gdp_b)),
                        aid_forces.land,
                        aid_forces.air,
                        aid_forces.sea,
                        AidKind::Military.relation_gain(),
                        AidKind::Financial.relation_gain(),
                    ))
                    .size(12.0)
                    .color(crate::theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            let targets = crate::war::aid_targets(&wars_snapshot, &war_nations, player);
            if targets.is_empty() {
                ui.label(
                    egui::RichText::new("Nessuna nazione in conflitto disponibile per gli aiuti.")
                        .size(13.0)
                        .color(crate::theme::TEXT_MUTED),
                );
            }
            for target in targets {
                let reaction = crate::war::aid_reaction(
                    player,
                    &target.iso_num,
                    economies.iter().map(|(_, economy)| economy),
                    &wars_snapshot,
                    &world.intel,
                    &world.diplomacy,
                );
                let wait = crate::war::aid_days_left(&world.diplomacy, &target.iso_num, clock.day);
                crate::theme::row().show(ui, |ui| {
                    ui.horizontal(|ui| {
                        crate::flags::draw_flag(ui, &target.iso_num, 14.0);
                        ui.label(
                            egui::RichText::new(&target.name)
                                .size(14.0)
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                        ui.label(
                            egui::RichText::new(target.role.to_lowercase())
                                .size(12.0)
                                .color(crate::theme::TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            for kind in AidKind::ALL {
                                let cost_b = kind.cost_b(economy.gdp_b);
                                let cost = format_billions(cost_b);
                                let affordable = economy.treasury_b >= cost_b
                                    && economy.political_capital >= reaction.cost_cp
                                    && wait == 0;
                                let label = format!("{} ({cost})", kind.label());
                                let hint = match kind {
                                    AidKind::Military => format!(
                                        "Invia forniture militari (-{cost}): +{:.1} T / +{:.1} A / +{:.1} M al partner, +{:.0} relazioni",
                                        aid_forces.land,
                                        aid_forces.air,
                                        aid_forces.sea,
                                        kind.relation_gain()
                                    ),
                                    AidKind::Financial => format!(
                                        "Invia sostegno finanziario (-{cost}): +{cost} in cassa al partner, +{:.0} relazioni",
                                        kind.relation_gain()
                                    ),
                                };
                                let hint = format!("{hint}\nReazioni: {}", reaction.summary(kind));
                                let resp = theme::button_enabled(
                                    ui,
                                    &label,
                                    ButtonVariant::Secondary,
                                    ButtonSize::Small,
                                    government && affordable,
                                );
                                let resp = if government && affordable {
                                    resp.on_hover_text(hint)
                                } else {
                                    resp.on_disabled_hover_text(hint)
                                };
                                if resp.clicked() && government && affordable {
                                    action = Some(WarUiAction::Aid(target.iso_num.clone(), kind));
                                }
                            }
                        });
                    });
                    let note = if wait > 0 {
                        format!("Prossimo pacchetto tra {wait} giorni.")
                    } else {
                        format!(
                            "Se invii aiuti militari: {}. Poi {} giorni di attesa.",
                            reaction.summary(AidKind::Military),
                            crate::war::AID_WAIT_DAYS
                        )
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(note)
                                .size(12.0)
                                .color(crate::theme::ACCENT_AMBER),
                        )
                        .wrap(),
                    );
                });
            }
        }
    });

    war_frame(ui, |ui| {
        crate::theme::section_title(
            ui,
            format!("Conflitti attivi ({})", wars_snapshot.fronts.len()),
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
                        egui::RichText::new(format!("{} contro", attacker,))
                            .size(12.0)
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
                        .size(12.0)
                        .color(if mine {
                            crate::theme::ACCENT_CRIMSON
                        } else {
                            crate::theme::TEXT_SECONDARY
                        }),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(
                            egui::RichText::new(format!("{shown:+.0}% fronte"))
                                .size(12.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        )
                        .on_hover_text(
                            "Avanzamento del fronte (-100% difesa totale · +100% capitolazione)",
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
        let Some(brief) = crate::war::front_brief(
            war,
            &war_nations,
            &wars_snapshot,
            &world.intel,
            player,
            clock.day,
        ) else {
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
        crate::theme::notice(crate::theme::ACCENT_CRIMSON).show(ui, |ui| {
            let enemy_header = theme::button(
                ui,
                &enemy.name,
                ButtonVariant::Secondary,
                ButtonSize::Medium,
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
                    .size(12.0)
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
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if capitulated {
                        "Capitolazione"
                    } else {
                        crate::war::front_label(progress)
                    })
                    .size(12.0)
                    .color(crate::theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{progress:+.0}% fronte"))
                            .size(12.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                });
            });
            let ratio = (((progress + 100.0) / 2.0).clamp(2.0, 100.0)) / 100.0;
            theme::meter(
                ui,
                ratio as f32,
                if progress >= 0.0 {
                    crate::theme::METER_NEUTRAL
                } else {
                    crate::theme::ACCENT_CRIMSON
                },
                0.0,
                crate::theme::METER_HEIGHT,
            );
            let half = ((ui.available_width() - 7.0) / 2.0).max(80.0);
            egui::Grid::new(format!("war-meters-{index}"))
                .num_columns(2)
                .spacing([7.0, 7.0])
                .min_col_width(half)
                .show(ui, |ui| {
                    crate::theme::stat_meter(ui, "Controllo", brief.control);
                    crate::theme::stat_meter(ui, "Aria", brief.air);
                    ui.end_row();
                    crate::theme::stat_meter(ui, "Mare", brief.sea);
                    crate::theme::stat_meter(ui, "Rifornimento", brief.supply);
                    ui.end_row();
                });
            ui.label(
                egui::RichText::new(format!(
                    "Potenza {:.2} contro {:.2}. Logoramento tuo {:.0}% · loro {:.0}%.",
                    brief.own_power, brief.enemy_power, own_exhaustion, enemy.war_exhaustion
                ))
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(format!(
                    "Spesa finora {} · forze perse {:.1} punti.",
                    format_billions(war.log.cost_b),
                    war.log.forces_lost
                ))
                .size(12.0)
                .color(crate::theme::TEXT_MUTED),
            );
            if !capitulated {
                for line in &brief.trend {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(line)
                                .size(13.0)
                                .color(crate::theme::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                }
            }
            for cause in &brief.causes {
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!("• {cause}"))
                            .size(12.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            }
            if !capitulated {
                ui.label(
                    egui::RichText::new("Direttiva")
                        .size(12.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
                ui.horizontal_wrapped(|ui| {
                    for item in CampaignDirective::ALL {
                        if war_choice_button(ui, item.label(), item == directive, government) {
                            action = Some(WarUiAction::Directive(index, item));
                        }
                    }
                });
                let forecast = |directive, priority| {
                    crate::war::order_forecast(
                        &wars_snapshot,
                        &war_nations,
                        &world.intel,
                        player,
                        index,
                        directive,
                        priority,
                        clock.day,
                    )
                    .map(|forecast| forecast.summary())
                    .unwrap_or_default()
                };
                for item in CampaignDirective::ALL {
                    let color = if item == directive {
                        crate::theme::TEXT_PRIMARY
                    } else {
                        crate::theme::TEXT_SECONDARY
                    };
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(format!(
                                "{}: {} {}",
                                item.label(),
                                item.hint(),
                                forecast(item, priority)
                            ))
                            .size(12.0)
                            .color(color),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Priorità rinforzi")
                        .size(12.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
                ui.horizontal_wrapped(|ui| {
                    for item in ReinforcementPriority::ALL {
                        let button = theme::segmented_button(
                            ui,
                            item.label(),
                            item == priority,
                            government,
                        )
                        .on_hover_ui(|ui| {
                            ui.set_max_width(320.0);
                            ui.label(forecast(directive, item));
                        });
                        if button.clicked() {
                            action = Some(WarUiAction::Priority(index, item));
                        }
                    }
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(
                            "Più priorità schiera più forze: cresce la potenza, ma anche le perdite. Con Alta il logoramento sale di un terzo. Passa sopra un pulsante per i numeri.",
                        )
                        .size(12.0)
                        .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "Schierati: terra {:.0}, aria {:.0}, mare {:.0}.",
                        commit.land, commit.air, commit.sea
                    ))
                    .size(12.0)
                    .color(crate::theme::TEXT_MUTED),
                );
                ui.add_space(4.0);
                let cd_left =
                    if world.nexus.last_war_op_day > 0 && clock.day < world.nexus.last_war_op_day + 30 {
                        world.nexus.last_war_op_day + 30 - clock.day
                    } else {
                        0
                    };
                ui.label(
                    egui::RichText::new(if cd_left > 0 {
                        format!("Operazioni cyber ed energia: pronte tra {cd_left}g")
                    } else {
                        format!(
                            "Operazioni cyber ed energia (indice AI {:.0})",
                            world.nexus.ai_compute_index
                        )
                    })
                    .font(crate::theme::font_ui_regular(ui.ctx(), 12.0))
                    .color(crate::theme::ACCENT_BRASS),
                );
                ui.horizontal_wrapped(|ui| {
                    let ops_ready = government && cd_left == 0;
                    if war_action_button(ui, "Cyberattacco alla rete (7 CP · $1.4B)", ops_ready) {
                        action = Some(WarUiAction::NexusOp(
                            enemy.iso_num.clone(),
                            crate::nexus::TacticalWarOp::CyberGridAttack,
                        ));
                    }
                    if war_action_button(ui, "Droni sulle centrali (9 CP · $2.2B)", ops_ready) {
                        action = Some(WarUiAction::NexusOp(
                            enemy.iso_num.clone(),
                            crate::nexus::TacticalWarOp::DronePlantStrike,
                        ));
                    }
                });
            }
            if !capitulated {
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Cessate il fuoco")
                        .size(12.0)
                        .color(crate::theme::TEXT_PRIMARY),
                );
                let refusal = crate::war::ceasefire_refusal(
                    &wars_snapshot,
                    &war_nations,
                    player,
                    enemy_iso,
                    clock.day,
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(match &refusal {
                            Some(refusal) => refusal.clone(),
                            None => format!(
                                "{} è pronto a fermarsi. {}",
                                enemy.name,
                                ceasefire_terms(war, clock.day)
                            ),
                        })
                        .size(12.0)
                        .color(if refusal.is_some() {
                            crate::theme::ACCENT_AMBER
                        } else {
                            crate::theme::TEXT_SECONDARY
                        }),
                    )
                    .wrap(),
                );
                let cp = player_economy
                    .as_ref()
                    .map_or(0.0, |economy| economy.political_capital);
                let ready = government && refusal.is_none() && cp >= crate::war::PEACE_COST;
                let label = format!("Proponi · {:.0} CP (ne hai {cp:.0})", crate::war::PEACE_COST);
                if war_action_button(ui, &label, ready) {
                    world_ui.peace_confirm = Some(enemy.iso_num.clone());
                }
                if draw_ceasefire_confirm(
                    ui,
                    &wars_snapshot,
                    player,
                    enemy_iso,
                    clock.day,
                    world_ui,
                    sfx,
                ) {
                    action = Some(WarUiAction::Ceasefire(enemy.iso_num.clone()));
                }
            }
            if player_won {
                let left = crate::war::treaty_days_left(war, government, clock.day);
                ui.label(
                    egui::RichText::new(if government {
                        format!("Detta il trattato entro {left} giorni, poi scatta un armistizio senza cessioni.")
                    } else {
                        format!("Sei all’opposizione: il governo in carica firma entro {left} giorni.")
                    })
                    .size(12.0)
                    .color(crate::theme::ACCENT_AMBER),
                );
                if war_action_button(ui, "Scegli il trattato", government) {
                    action = Some(WarUiAction::OpenTreaty(index));
                }
            }
            if capitulated && !player_won {
                ui.label(
                    egui::RichText::new("Hai capitolato. Il vincitore impone l’occupazione.")
                        .size(12.0)
                        .color(crate::theme::ACCENT_CRIMSON),
                );
            }
        });
    }

    if let Some(picked) = draw_war_aftermath(
        ui,
        &wars_snapshot.aftermath,
        &war_nations,
        player,
        government,
        focus,
        world_ui,
        sfx,
    ) {
        action = Some(picked);
    }
    drop(war_nations);

    if let Some(WarUiAction::Ceasefire(target)) = &action {
        notice.message = run_foreign_action(
            player,
            &mut world.intel,
            &mut world.wars,
            &mut world.diplomacy,
            &world.campaign,
            economies,
            target,
            crate::foreign::ForeignAction::ProposePeace,
            clock.day,
            news,
            None,
            sfx,
        );
    } else if let Some(pending) = action {
        let mut nations = nation_slice(economies);
        let message = match pending {
            WarUiAction::Directive(index, directive) => {
                crate::war::set_directive(&mut world.wars, player, government, index, directive)
            }
            WarUiAction::Priority(index, priority) => {
                crate::war::set_priority(&mut world.wars, player, government, index, priority)
            }
            WarUiAction::OpenTreaty(index) => {
                world_ui.treaty_confirm = None;
                if let Some(war) = world.wars.fronts.get_mut(index) {
                    war.log.prompt = true;
                }
                Ok(String::new())
            }
            WarUiAction::Garrison(iso, reinforced) => crate::peace::set_reinforced(
                &mut world.wars,
                &nations,
                player,
                government,
                &iso,
                reinforced,
            ),
            WarUiAction::Withdraw(iso) => crate::peace::withdraw(
                &mut world.wars,
                &mut nations,
                &mut world.intel,
                player,
                government,
                &iso,
            ),
            WarUiAction::Ceasefire(_) => unreachable!("handled above"),
            WarUiAction::Posture(posture) => crate::war::set_defense_posture(
                &mut nations,
                player,
                government,
                posture,
                clock.day,
            ),
            WarUiAction::Modernization(priority) => {
                crate::war::set_defense_priority(&mut nations, player, government, priority)
            }
            WarUiAction::Aid(target, kind) => match crate::war::send_aid(
                &mut nations,
                &world.wars,
                &mut world.intel,
                &mut world.diplomacy,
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
                player,
                &mut world.nexus,
                &mut nations,
                &mut world.wars,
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
                .size(12.0)
                .color(crate::theme::TEXT_SECONDARY),
        );
    }
}

/// What the finished wars left: reparations and territories, with their price.
#[allow(clippy::too_many_arguments)]
fn draw_war_aftermath(
    ui: &mut egui::Ui,
    aftermath: &crate::peace::Aftermath,
    nations: &[&NationEconomy],
    player: &str,
    government: bool,
    focus: &mut NationFocus,
    world_ui: &mut WorldUiState,
    sfx: &mut SfxRequests,
) -> Option<WarUiAction> {
    let find = |iso: &str| nations.iter().copied().find(|n| n.iso_num == iso);
    let line = |ui: &mut egui::Ui, text: String, color: egui::Color32| {
        ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(color)).wrap());
    };
    let mut action = None;
    let dues: Vec<_> = aftermath
        .reparations
        .iter()
        .filter(|due| due.creditor == player || due.debtor == player)
        .collect();
    if !dues.is_empty() {
        war_frame(ui, |ui| {
            crate::theme::section_title(ui, "Riparazioni");
            for due in dues {
                let (other, verb, sign) = if due.creditor == player {
                    (&due.debtor, "paga", 1.0)
                } else {
                    (&due.creditor, "incassa", -1.0)
                };
                line(
                    ui,
                    format!(
                        "{} {verb} {} al mese, ancora {} mesi.",
                        crate::economy::nation_name(other).unwrap_or(other),
                        format_signed_billions(due.monthly_b * sign),
                        due.months_left
                    ),
                    crate::theme::TEXT_SECONDARY,
                );
            }
        });
    }
    let holder = find(player)?;
    let controlled: Vec<_> = nations
        .iter()
        .copied()
        .filter(|nation| nation.iso_num != player && nation.controller_iso == player)
        .collect();
    if controlled.is_empty() {
        return action;
    }
    war_frame(ui, |ui| {
        crate::theme::section_title(ui, "Territori");
        for territory in controlled {
            let annexed = territory.is_annexed();
            let status = if annexed { "annesso" } else { "occupato" };
            let name = format!("{} · {status}", territory.name);
            if theme::button(ui, &name, ButtonVariant::Secondary, ButtonSize::Small).clicked() {
                focus.selected = Some(territory.iso_num.clone());
            }
            let Some(held) = aftermath.held.iter().find(|h| h.iso == territory.iso_num) else {
                line(
                    ui,
                    "Territorio integrato: nessun presidio.".into(),
                    crate::theme::TEXT_MUTED,
                );
                continue;
            };
            let garrison = held.garrison_b(holder, annexed);
            line(
                ui,
                if annexed {
                    format!(
                        "Presidio e ricostruzione {} al mese.",
                        format_signed_billions(-garrison)
                    )
                } else {
                    let levy = held.levy_b(holder, territory);
                    format!(
                        "Tributo {}, presidio {} al mese: netto {}.",
                        format_signed_billions(levy),
                        format_signed_billions(-garrison),
                        format_signed_billions(levy - garrison)
                    )
                },
                crate::theme::TEXT_SECONDARY,
            );
            let drift = held.drift(holder, territory);
            line(
                ui,
                held.risk(holder, territory),
                if held.months_to_revolt(drift).is_some() {
                    crate::theme::ACCENT_AMBER
                } else {
                    crate::theme::TEXT_SECONDARY
                },
            );
            if held.months_left > 0 {
                line(
                    ui,
                    format!(
                        "Integrazione: ancora {} mesi per {} di PIL, {:.1} mln di abitanti e {} centrali. Si ferma se la resistenza arriva al {:.0}%.",
                        held.months_left,
                        format_billions(territory.gdp_b),
                        territory.population_m,
                        territory.plant_count(),
                        crate::peace::INTEGRATION_STALL
                    ),
                    crate::theme::TEXT_SECONDARY,
                );
            }
            ui.horizontal_wrapped(|ui| {
                for (label, reinforced) in [("Presidio ordinario", false), ("Rinforzato", true)] {
                    if war_choice_button(ui, label, held.reinforced == reinforced, government)
                        && held.reinforced != reinforced
                    {
                        action = Some(WarUiAction::Garrison(held.iso.clone(), reinforced));
                    }
                }
                if !annexed && war_action_button(ui, "Ritira le truppe", government) {
                    world_ui.withdraw_confirm = Some(held.iso.clone());
                }
            });
            if !annexed && world_ui.withdraw_confirm.as_deref() == Some(held.iso.as_str()) {
                let mut cancel = false;
                let message = format!(
                    "Ritirarsi da {}? Finiscono tributo, presidio e rischio di rivolta. Relazioni +20.",
                    territory.name
                );
                if crate::modals::confirm_box(
                    ui,
                    crate::theme::ACCENT_AMBER,
                    &message,
                    "Ritira",
                    sfx,
                    &mut cancel,
                ) {
                    action = Some(WarUiAction::Withdraw(held.iso.clone()));
                    cancel = true;
                }
                if cancel {
                    world_ui.withdraw_confirm = None;
                }
            }
            ui.add_space(6.0);
        }
    });
    action
}
