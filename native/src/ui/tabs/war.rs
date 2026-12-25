use super::*;

pub(crate) enum WarUiAction {
    Directive(usize, CampaignDirective),
    Priority(usize, ReinforcementPriority),
    Treaty(usize, TreatyTerm),
}

pub(crate) fn war_choice_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    enabled: bool,
) -> bool {
    let fill = if active {
        crate::theme::BUTTON_PRIMARY_TOP
    } else {
        crate::theme::BUTTON_BG
    };
    let stroke = egui::Stroke::new(
        1.0,
        if active {
            crate::theme::BUTTON_PRIMARY_BORDER
        } else {
            crate::theme::BORDER_SUBTLE
        },
    );
    let text = egui::RichText::new(label).size(11.0).color(if active {
        crate::theme::BUTTON_PRIMARY_TEXT
    } else {
        crate::theme::TEXT_PRIMARY
    });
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
        .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                egui::RichText::new(label)
                    .size(10.0)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.label(
                egui::RichText::new(value)
                    .size(15.0)
                    .strong()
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
) {
    let player = player_iso();
    let government = world.5.player_government;
    let mut nations = nation_slice(economies);
    let player_economy = nations
        .iter()
        .find(|economy| economy.iso_num == player)
        .cloned();
    let wars_snapshot = world.2.clone();
    let mut action: Option<WarUiAction> = None;

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new("Comando")
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        if let Some(economy) = &player_economy {
            ui.label(
                egui::RichText::new(format!(
                    "Non muovi le unità una per una. Scegli la direttiva e la priorità: lo stato maggiore schiera terra, aria e mare. Dichiarare guerra costa {:.0} di Capitale Politico. Ora ne hai {:.0}.",
                    WAR_DECLARE_COST, economy.political_capital
                ))
                .size(11.5)
                .color(crate::theme::TEXT_SECONDARY),
            );
            ui.columns(3, |columns| {
                war_stat(
                    &mut columns[0],
                    "Terra",
                    format!("{:.0}", economy.forces.land),
                );
                war_stat(
                    &mut columns[1],
                    "Aria",
                    format!("{:.0}", economy.forces.air),
                );
                war_stat(
                    &mut columns[2],
                    "Mare",
                    format!("{:.0}", economy.forces.sea),
                );
            });
            ui.label(
                egui::RichText::new(format!(
                    "Infrastrutture {:.0}: terra al {:.0}%. Energia e petrolio: aria e mare al {:.0}%.",
                    economy.infrastructure_quality,
                    crate::war::land_mobility(economy.infrastructure_quality) * 100.0,
                    crate::war::fuel_readiness(economy) * 100.0
                ))
                .size(11.0)
                .color(crate::theme::TEXT_MUTED),
            );
        }
    });

    war_frame(ui, |ui| {
        ui.label(
            egui::RichText::new(format!("Conflitti attivi ({})", wars_snapshot.fronts.len()))
                .size(12.5)
                .strong()
                .color(crate::theme::TEXT_PRIMARY),
        );
        if wars_snapshot.fronts.is_empty() {
            ui.label(
                egui::RichText::new(
                    "Nessun fronte aperto. Dalla scheda di una nazione puoi dichiarare guerra.",
                )
                .size(11.5)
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
            let row = ui
                .horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} vs {}{}",
                            attacker,
                            defender,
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
        let Some(enemy) = nations.iter().find(|economy| economy.iso_num == enemy_iso) else {
            continue;
        };
        let Some(brief) = crate::war::front_brief(war, &nations, &wars_snapshot, &world.3, player)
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

    let held: Vec<(String, String, String)> = nations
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
                    news.push(item.day, item.text());
                    Ok(item.body)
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
