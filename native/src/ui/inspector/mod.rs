use super::*;

/// Compact rounded pill used for badges (ISO, role, level, probability, outcome).
pub(crate) fn inspector_pill(ui: &mut egui::Ui, text: &str, fg: egui::Color32) {
    crate::theme::tag_frame().show(ui, |ui| {
        ui.label(egui::RichText::new(text).size(12.0).color(fg));
    });
}

/// Tooltip helper: enabled widgets use hover text, disabled ones the disabled hint.
pub(crate) fn themed_tooltip(
    response: egui::Response,
    enabled: bool,
    text: &str,
) -> egui::Response {
    if enabled {
        response.on_hover_text(text)
    } else {
        response.on_disabled_hover_text(text)
    }
}

/// Summit button availability gates shared by inspector grid and negotiator modal.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SummitAvailability {
    pub(crate) enabled: bool,
    pub(crate) cd_left: u32,
    pub(crate) host_missing: bool,
    pub(crate) guest_missing: bool,
    pub(crate) cost_label: String,
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn summit_availability(
    meta: crate::diplomacy::SummitTrackMeta,
    cd_left: u32,
    host_present: bool,
    guest_present: bool,
    role_government: bool,
    political_capital: f64,
    treasury_b: f64,
) -> SummitAvailability {
    let host_missing = !host_present;
    let guest_missing = !guest_present;
    let enabled = role_government
        && cd_left == 0
        && host_present
        && guest_present
        && political_capital >= meta.political_cost
        && (meta.treasury_cost_b == 0.0 || treasury_b - meta.treasury_cost_b >= -30.0);
    let cost_label = if cd_left > 0 {
        format!("{cd_left}g")
    } else {
        format!("{:.0} CP", meta.political_cost)
    };
    SummitAvailability {
        enabled,
        cd_left,
        host_missing,
        guest_missing,
        cost_label,
    }
}

pub(crate) fn summit_tooltip(
    meta: crate::diplomacy::SummitTrackMeta,
    host_present: bool,
    guest_present: bool,
) -> String {
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    let mut tooltip = format!(
        "{} ({:.0} CP{treasury}) — {}",
        meta.label, meta.political_cost, meta.effects_preview
    );
    if !host_present {
        tooltip.push_str(" [Dicastero vacante]");
    }
    if !guest_present {
        tooltip.push_str(" [Controparte assente]");
    }
    tooltip
}

/// Weight of the leader's trust on the outcome of a summit.
pub(crate) fn summit_trust_note(trust: f64) -> String {
    format!(
        "\nFiducia del leader ({trust:+.0}): svolta {:+.0} punti.",
        crate::nexus::trust_summit_points(trust)
    )
}

pub(crate) fn map_summit_error(err: &str) -> String {
    match err {
        "vertice in ricarica" => "Vertice in ricarica".to_string(),
        "capitale insufficiente" => "Capitale Politico insufficiente".to_string(),
        "cassa insufficiente" => "Fondi in cassa insufficienti".to_string(),
        "dicastero vacante" => "Dicastero vacante: nomina un ministro".to_string(),
        "guerra" => "Impossibile tenere vertici durante una guerra".to_string(),
        other => other.to_string(),
    }
}

/// Compact 2-column summit track button: short label left, cost/cooldown right.
pub(crate) fn summit_track_button(
    ui: &mut egui::Ui,
    label: &str,
    cost_text: &str,
    width: f32,
    enabled: bool,
) -> egui::Response {
    theme::button_sized_surface(
        ui,
        &format!("{label} · {cost_text}"),
        ButtonVariant::Secondary,
        ButtonSize::Small,
        egui::vec2(width, 28.0),
        enabled,
    )
}

/// Active treaties between `a` and `b` with their indices in `diplomacy.treaties`.
pub(crate) fn active_pair_treaties(
    diplomacy: &DiplomacyState,
    a: &str,
    b: &str,
) -> Vec<(usize, Treaty)> {
    diplomacy
        .treaties
        .iter()
        .enumerate()
        .filter(|(_, treaty)| {
            treaty.active && ((treaty.a == a && treaty.b == b) || (treaty.a == b && treaty.b == a))
        })
        .map(|(index, treaty)| (index, treaty.clone()))
        .collect()
}

pub(crate) fn treaty_revoke_key(treaty: &Treaty) -> String {
    format!("{:?}|{}|{}", treaty.kind, treaty.a, treaty.b)
}

pub(crate) enum TreatyRowAction {
    AskRevoke(String),
    CancelRevoke,
    Renew(usize),
    ConfirmRevoke(usize),
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn perform_treaty_renew(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    index: usize,
    news: &mut NewsLog,
) -> String {
    let player_iso = world.player.iso();
    let mut nations = nation_slice(economies);
    let result = renew_treaty(
        player_iso,
        &mut world.diplomacy,
        &mut world.intel,
        &mut nations,
        &world.wars,
        day,
        role_government,
        index,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    result.message
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn perform_treaty_revoke(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    index: usize,
    news: &mut NewsLog,
) -> String {
    let player_iso = world.player.iso();
    let mut nations = nation_slice(economies);
    let result = revoke_treaty(
        player_iso,
        &mut world.diplomacy,
        &mut world.intel,
        &mut nations,
        day,
        role_government,
        index,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    result.message
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn perform_propose_treaty(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    role_government: bool,
    target_iso: &str,
    kind: TreatyKind,
    news: &mut NewsLog,
) -> (String, bool) {
    let player_iso = world.player.iso();
    let mut nations = nation_slice(economies);
    let trust = world.nexus.memory_for(target_iso).trust;
    let result = propose_detailed_treaty(
        player_iso,
        &mut world.diplomacy,
        &mut world.intel,
        &mut nations,
        &world.wars,
        day,
        role_government,
        target_iso,
        kind,
        None,
        trust,
    );
    write_back(economies, &nations);
    news.push_drafts(&result.news);
    (result.message, result.ok && result.accepted)
}

/// Active treaties list with inline two-step revoke confirmation and renew.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_active_treaties_list(
    ui: &mut egui::Ui,
    world: &mut WorldResources,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
    world_ui: &mut WorldUiState,
    target_iso: &str,
    role_government: bool,
) {
    let player = world.player.iso();
    let treaties = active_pair_treaties(&world.diplomacy, player, target_iso);
    if treaties.is_empty() {
        ui.label(
            egui::RichText::new("Nessun trattato bilaterale attivo.")
                .size(12.0)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    let mut action: Option<TreatyRowAction> = None;
    for (index, treaty) in &treaties {
        let key = treaty_revoke_key(treaty);
        let confirming = world_ui.treaty_revoke_confirm.as_deref() == Some(key.as_str());
        crate::theme::row().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    egui::RichText::new(treaty_kind_label(treaty.kind))
                        .size(12.0)
                        .color(theme::TEXT_PRIMARY),
                );
                inspector_pill(ui, &format!("Liv. {}", treaty.level), theme::TEXT_SECONDARY);
            });
            ui.label(
                egui::RichText::new(format!(
                    "Scadenza {}",
                    format_italian_date(treaty.expires_day)
                ))
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(3.0);
            ui.horizontal_wrapped(|ui| {
                let renew = themed_tooltip(
                    theme::button_enabled(
                        ui,
                        "Rinnova",
                        ButtonVariant::Secondary,
                        ButtonSize::Small,
                        role_government,
                    ),
                    role_government,
                    "Rinnova o potenzia il trattato (costo ridotto)",
                );
                if renew.clicked() && role_government {
                    action = Some(TreatyRowAction::Renew(*index));
                }
                if confirming {
                    let confirm = themed_tooltip(
                        theme::button_enabled(
                            ui,
                            "Conferma revoca",
                            ButtonVariant::Danger,
                            ButtonSize::Small,
                            role_government,
                        ),
                        role_government,
                        "Conferma la revoca unilaterale del trattato",
                    );
                    if confirm.clicked() && role_government {
                        action = Some(TreatyRowAction::ConfirmRevoke(*index));
                    }
                    if theme::button(ui, "Annulla", ButtonVariant::Ghost, ButtonSize::Small)
                        .clicked()
                    {
                        action = Some(TreatyRowAction::CancelRevoke);
                    }
                } else {
                    let revoke = themed_tooltip(
                        theme::button_enabled(
                            ui,
                            "Revoca",
                            ButtonVariant::Danger,
                            ButtonSize::Small,
                            role_government,
                        ),
                        role_government,
                        "Revoca il trattato (richiede conferma)",
                    );
                    if revoke.clicked() && role_government {
                        action = Some(TreatyRowAction::AskRevoke(key.clone()));
                    }
                }
            });
        });
        ui.add_space(3.0);
    }
    if let Some(action) = action {
        match action {
            TreatyRowAction::AskRevoke(key) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = Some(key);
            }
            TreatyRowAction::CancelRevoke => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
            }
            TreatyRowAction::Renew(index) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
                notice.message =
                    perform_treaty_renew(world, economies, clock.day, role_government, index, news);
            }
            TreatyRowAction::ConfirmRevoke(index) => {
                sfx.play(SfxKind::UiClick);
                world_ui.treaty_revoke_confirm = None;
                notice.message = perform_treaty_revoke(
                    world,
                    economies,
                    clock.day,
                    role_government,
                    index,
                    news,
                );
            }
        }
    }
}

/// Probability badge/meter tone: green >= 70, amber >= 40, crimson below.
pub(crate) fn treaty_probability_color(pct: u32) -> egui::Color32 {
    if pct >= 70 {
        theme::TEXT_OK
    } else if pct >= 40 {
        theme::TEXT_WARN
    } else {
        theme::TEXT_DANGER
    }
}

pub(crate) fn draw_treaty_card(
    ui: &mut egui::Ui,
    meta: crate::diplomacy::TreatyMeta,
    evaluation: &TreatyEvaluation,
    role_government: bool,
    clicked: &mut Option<TreatyKind>,
) {
    let prob_fg = treaty_probability_color(evaluation.probability_pct);
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    let min_rel = if meta.min_relation >= 0.0 {
        format!("+{:.0}", meta.min_relation)
    } else {
        format!("{:.0}", meta.min_relation)
    };
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(meta.label)
                    .size(14.0)
                    .color(theme::TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                inspector_pill(ui, &format!("{}%", evaluation.probability_pct), prob_fg);
            });
        });
        ui.add_space(2.0);
        theme::meter(
            ui,
            evaluation.probability_pct as f32 / 100.0,
            prob_fg,
            0.0,
            4.0,
        );
        ui.add_space(3.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.description)
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
            )
            .wrap(),
        );
        ui.add_space(2.0);
        ui.label(
            egui::RichText::new(format!(
                "{:.0} CP{treasury} · {} gg · Rel. min {min_rel}",
                meta.political_cost, meta.duration_days
            ))
            .size(12.0)
            .color(theme::TEXT_MUTED),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.monthly_bonus_summary)
                    .size(12.0)
                    .color(theme::TEXT_PRIMARY),
            )
            .wrap(),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.requirements_summary)
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            )
            .wrap(),
        );
        if let Some(blocker) = &evaluation.blocker {
            ui.add_space(2.0);
            ui.add(
                egui::Label::new(
                    egui::RichText::new(blocker)
                        .size(12.0)
                        .color(theme::TEXT_DANGER),
                )
                .wrap(),
            );
        }
        if !evaluation.reasons.is_empty() {
            egui::CollapsingHeader::new(
                egui::RichText::new(format!(
                    "Fattori di valutazione ({})",
                    evaluation.reasons.len()
                ))
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
            )
            .id_salt(("treaty_reasons", format!("{:?}", meta.kind)))
            .default_open(false)
            .show(ui, |ui| {
                for reason in &evaluation.reasons {
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(&reason.label)
                                    .size(12.0)
                                    .color(theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!("{:+.0}", reason.delta))
                                    .size(12.0)
                                    .color(delta_tone(reason.delta, false)),
                            );
                        });
                    });
                }
            });
        }
        if let (Some(host), Some(guest)) = (&evaluation.host_official, &evaluation.guest_official) {
            ui.label(
                egui::RichText::new(format!("Delegazioni: {host} e {guest}"))
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
            );
        }
        ui.add_space(4.0);
        let enabled = evaluation.can_propose && role_government;
        let response = theme::button_sized_surface(
            ui,
            "Proponi",
            ButtonVariant::Secondary,
            ButtonSize::Small,
            egui::vec2(96.0, 28.0),
            enabled,
        );
        let response = if enabled {
            response.on_hover_text(format!(
                "Proponi il {} a {}",
                meta.label, evaluation.target_iso
            ))
        } else {
            let hint = evaluation
                .blocker
                .clone()
                .unwrap_or_else(|| "Riservato al Governo in carica".to_string());
            response.on_disabled_hover_text(hint)
        };
        if response.clicked() && enabled {
            *clicked = Some(meta.kind);
        }
    });
}

pub(crate) fn exchange_matches_target(record: &ExchangeRecord, target_iso: &str) -> bool {
    record.host_iso == target_iso || record.guest_iso == target_iso
}

pub(crate) fn exchange_outcome_style(outcome: &str) -> (&'static str, egui::Color32) {
    match outcome {
        "breakthrough" => ("Svolta", theme::TEXT_OK),
        "positive" => ("Intesa", theme::TEXT_PRIMARY),
        _ => ("Cauti", theme::TEXT_MUTED),
    }
}

pub(crate) fn draw_exchange_history(
    ui: &mut egui::Ui,
    diplomacy: &DiplomacyState,
    target_iso: &str,
    target_name: &str,
) {
    let records: Vec<&ExchangeRecord> = diplomacy
        .exchange_log
        .iter()
        .filter(|record| exchange_matches_target(record, target_iso))
        .collect();
    if records.is_empty() {
        ui.label(
            egui::RichText::new(format!("Nessun vertice registrato con {target_name}."))
                .size(12.0)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    for record in records {
        let (label, fg) = exchange_outcome_style(&record.outcome);
        crate::theme::section().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{} · {}",
                        record.date_str,
                        crate::diplomacy::summit_track_short_label(record.track)
                    ))
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    inspector_pill(ui, label, fg);
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&record.headline)
                        .size(12.0)
                        .color(theme::TEXT_PRIMARY),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(&record.effects_summary)
                        .size(12.0)
                        .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(format!(
                        "{} e {}",
                        record.host_official_name, record.guest_official_name
                    ))
                    .size(12.0)
                    .color(theme::TEXT_MUTED),
                )
                .wrap(),
            );
        });
        ui.add_space(5.0);
    }
}

pub(crate) fn draw_summit_row(
    ui: &mut egui::Ui,
    meta: crate::diplomacy::SummitTrackMeta,
    availability: &SummitAvailability,
    host_present: bool,
    guest_present: bool,
    clicked: &mut Option<SummitTrack>,
    trust: f64,
) {
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(meta.label)
                    .size(14.0)
                    .color(theme::TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if availability.cd_left > 0 {
                    inspector_pill(
                        ui,
                        &format!("Ricarica {}g", availability.cd_left),
                        theme::TEXT_WARN,
                    );
                } else {
                    inspector_pill(
                        ui,
                        &format!("{:.0} CP{treasury}", meta.political_cost),
                        theme::TEXT_SECONDARY,
                    );
                }
            });
        });
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.description)
                    .size(12.0)
                    .color(theme::TEXT_SECONDARY),
            )
            .wrap(),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.effects_preview)
                    .size(12.0)
                    .color(theme::TEXT_PRIMARY),
            )
            .wrap(),
        );
        ui.add(
            egui::Label::new(
                egui::RichText::new(meta.tradeoff_preview)
                    .size(12.0)
                    .color(theme::TEXT_WARN),
            )
            .wrap(),
        );
        ui.label(
            egui::RichText::new(format!(
                "Costo: {:.0} CP{treasury} · Ricarica: {} gg",
                meta.political_cost, meta.cooldown_days
            ))
            .size(12.0)
            .color(theme::TEXT_MUTED),
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            if !host_present {
                ui.label(
                    egui::RichText::new("Dicastero vacante")
                        .size(12.0)
                        .color(theme::TEXT_DANGER),
                );
            }
            if !guest_present {
                ui.label(
                    egui::RichText::new("Controparte assente")
                        .size(12.0)
                        .color(theme::TEXT_DANGER),
                );
            }
            let enabled = availability.enabled;
            let tooltip = format!(
                "{}{}",
                summit_tooltip(meta, host_present, guest_present),
                summit_trust_note(trust)
            );
            let response = theme::button_sized_surface(
                ui,
                "Tieni vertice",
                ButtonVariant::Secondary,
                ButtonSize::Small,
                egui::vec2(118.0, 28.0),
                enabled,
            );
            let response = if enabled {
                response.on_hover_text(&tooltip)
            } else {
                response.on_disabled_hover_text(&tooltip)
            };
            if response.clicked() && enabled {
                *clicked = Some(meta.track);
            }
        });
    });
}

/// Inspector destro per la nazione estera selezionata (356px, standard modale
/// con header ottone, bandiera e pulsante di chiusura uniforme, #55).
/// Ritorna `true` se l'utente ha cliccato Chiudi.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_inspector(
    ui: &mut egui::Ui,
    nation: &Nation,
    selected_economy: &Option<NationEconomy>,
    tab: &mut InspectorTab,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    world_ui: &mut WorldUiState,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
) -> bool {
    let player_iso = world.player.iso();
    let mut closed = false;
    let width = ui.available_width();
    let header_rect = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, 92.0));
    ui.allocate_rect(header_rect, egui::Sense::hover());
    let display_name = selected_economy
        .as_ref()
        .map_or(nation.name.as_str(), |economy| economy.name.as_str());
    if crate::artwork::panel_header(
        ui,
        header_rect,
        Some(crate::artwork::ArtKey::DiplomacyBanner),
        display_name,
        "Chiudi scheda estera (Esc)",
    ) {
        sfx.play(SfxKind::UiClick);
        closed = true;
    }

    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(20, 4))
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(80.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                crate::flags::draw_flag(ui, &nation.iso_num, 14.0);
                let bloc = selected_economy
                    .as_ref()
                    .and_then(|economy| economy.bloc)
                    .map(|bloc| format!("Blocco {} · ", bloc.label().to_lowercase()))
                    .unwrap_or_default();
                let relation = world.intel.relation(player_iso, &nation.iso_num);
                ui.label(
                    egui::RichText::new(format!("{bloc}relazioni {relation:+.0}"))
                        .size(12.0)
                        .color(theme::TEXT_SECONDARY),
                );
            });
            ui.add_space(4.0);
            let labels = InspectorTab::ALL.map(|candidate| candidate.title());
            let active = InspectorTab::ALL
                .iter()
                .position(|candidate| candidate == tab)
                .unwrap_or(0);
            if let Some(index) = theme::tab_bar(ui, &labels, active) {
                *tab = InspectorTab::ALL[index];
            }
            // Local feedback banner (A05): visible even when the drawer is closed.
            if !notice.message.is_empty() {
                ui.add_space(4.0);
                let mut clear_notice = false;
                crate::theme::notice(crate::theme::ACCENT_BRASS).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        crate::icons::icon(ui, Icon::AlertTriangle, 14.0, theme::ACCENT_BRASS);
                        let text_w = (ui.available_width() - 30.0).max(80.0);
                        ui.allocate_ui_with_layout(
                            egui::vec2(text_w, 0.0),
                            egui::Layout::top_down(egui::Align::LEFT),
                            |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&notice.message)
                                            .size(12.0)
                                            .color(theme::TEXT_PRIMARY),
                                    )
                                    .wrap(),
                                );
                            },
                        );
                        if theme::icon_button(
                            ui,
                            Icon::Close,
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                            Some("Chiudi messaggio"),
                        )
                        .clicked()
                        {
                            clear_notice = true;
                        }
                    });
                });
                if clear_notice {
                    notice.message.clear();
                }
            }
            ui.add_space(6.0);
            ui.add_space(12.0);
            egui::ScrollArea::vertical().show(ui, |ui| match *tab {
                InspectorTab::Overview => match selected_economy {
                    Some(economy) => {
                        let growth_color = if economy.gdp_growth_pct >= 0.0 {
                            theme::TEXT_PRIMARY
                        } else {
                            theme::TEXT_DANGER
                        };
                        let inflation_color = if economy.inflation_pct >= 5.0 {
                            theme::TEXT_DANGER
                        } else if economy.inflation_pct >= 3.2 {
                            theme::TEXT_WARN
                        } else {
                            theme::TEXT_PRIMARY
                        };
                        let spread_color = if economy.spread_bps > 220.0 {
                            theme::TEXT_DANGER
                        } else if economy.spread_bps > 140.0 {
                            theme::TEXT_WARN
                        } else {
                            theme::TEXT_PRIMARY
                        };
                        let treasury_color = if economy.treasury_b < 0.0 {
                            theme::TEXT_DANGER
                        } else {
                            theme::TEXT_PRIMARY
                        };
                        let stats = [
                            ("PIL", format_billions(economy.gdp_b), theme::TEXT_PRIMARY),
                            (
                                "Crescita",
                                format!("{:+.1}%", economy.gdp_growth_pct),
                                growth_color,
                            ),
                            (
                                "Inflazione",
                                format!("{:.1}%", economy.inflation_pct),
                                inflation_color,
                            ),
                            (
                                "Debito/PIL",
                                format!("{:.0}%", economy.debt_to_gdp_pct),
                                theme::TEXT_PRIMARY,
                            ),
                            (
                                "Spread",
                                format!("{:.0} pb", economy.spread_bps),
                                spread_color,
                            ),
                            ("Cassa", format_billions(economy.treasury_b), treasury_color),
                        ];
                        for row in stats.chunks(3) {
                            ui.columns(3, |columns| {
                                for (column, (label, value, color)) in columns.iter_mut().zip(row) {
                                    crate::theme::stat(column, label, value, *color, None);
                                }
                            });
                            ui.add_space(4.0);
                        }
                        ui.add_space(4.0);
                        crate::theme::row().show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            for (label, value) in [
                                ("Saldo mese", format_billions(economy.monthly_balance_b)),
                                (
                                    "Disoccupazione",
                                    format!("{:.1}%", economy.unemployment_pct),
                                ),
                                (
                                    "Energia",
                                    format!("{:.0}%", economy.energy_reserve_ratio * 100.0),
                                ),
                                (
                                    "Ricerca",
                                    format!(
                                        "{:.1} / {:.1} / {:.1}",
                                        economy.research[0],
                                        economy.research[1],
                                        economy.research[2]
                                    ),
                                ),
                            ] {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(label)
                                            .size(12.0)
                                            .color(theme::TEXT_SECONDARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(&value)
                                                    .size(12.0)
                                                    .color(theme::TEXT_PRIMARY),
                                            );
                                        },
                                    );
                                });
                            }
                        });
                        if world.diplomacy.eu_federated && economy.has_alliance("UE") {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("Federazione europea")
                                    .size(12.0)
                                    .color(theme::ACCENT_BRASS),
                            );
                        }
                        ui.add_space(6.0);
                        draw_services_kpi(ui, economy);
                        ui.add_space(6.0);
                        draw_butterfly(ui, economy);
                        ui.add_space(6.0);
                        draw_history_sparklines(ui, economy);
                    }
                    None => {
                        ui.label("Dati economici non disponibili.");
                    }
                },
                InspectorTab::Diplomacy => {
                    draw_inspector_diplomacy(
                        ui,
                        nation,
                        selected_economy,
                        clock,
                        world,
                        economies,
                        notice,
                        news,
                        world_ui,
                        overlay,
                        sfx,
                    );
                }
                InspectorTab::Intel => {
                    draw_inspector_intel(ui, nation, clock, world, economies, notice);
                }
            });
        });
    closed
}

/// Same short sentence in every panel when opposition actions are blocked
/// (issue #17 adapted to native). Government panels show nothing.
pub(crate) const OPPOSITION_NOTICE_TEXT: &str = "Solo il Governo può usare questi comandi.";

pub(crate) fn opposition_notice(ui: &mut egui::Ui, government: bool) {
    if !government {
        ui.label(egui::RichText::new(OPPOSITION_NOTICE_TEXT).color(theme::TEXT_MUTED));
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn perform_hold_summit(
    player_iso: &str,
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    trust: f64,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match hold_summit(
        player_iso,
        diplomacy,
        intel,
        wars,
        &mut nations,
        day,
        target_iso,
        track,
        free,
        trust,
    ) {
        Ok(outcome) => {
            news.push_drafts(&outcome.news);
            sfx.play(SfxKind::UiClick);
            outcome.message
        }
        Err(err) => {
            sfx.play(SfxKind::Alert);
            map_summit_error(&err)
        }
    };
    write_back(economies, &nations);
    message
}

mod diplomacy;
mod intel;
mod negotiator;

pub(crate) use diplomacy::*;
pub(crate) use intel::*;
pub(crate) use negotiator::*;
