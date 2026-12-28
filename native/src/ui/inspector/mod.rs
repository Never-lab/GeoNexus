use super::*;

/// Small uppercase section heading with a vector icon (inspector sections).
pub(crate) fn inspector_section_heading(ui: &mut egui::Ui, icon: Icon, text: &str) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        crate::icons::icon(ui, icon, 12.0, theme::TEXT_MUTED);
        section_heading(ui, text);
    });
}

/// Compact rounded pill used for badges (ISO, role, level, probability, outcome).
pub(crate) fn inspector_pill(
    ui: &mut egui::Ui,
    text: &str,
    fg: egui::Color32,
    bg: egui::Color32,
    border: egui::Color32,
) {
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_XS))
        .inner_margin(egui::Margin::symmetric(6, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(9.5).strong().color(fg));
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

/// Overview stat tile (Frame BG_CARD, subtle border, 11.5 label, 15.0 bold value).
pub(crate) fn inspector_stat_tile(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    value: &str,
    value_color: egui::Color32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, 54.0), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        egui::CornerRadius::same(theme::RADIUS_MD),
        theme::BG_CARD,
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    let mut job = egui::text::LayoutJob::default();
    job.append(
        &label.to_uppercase(),
        0.0,
        egui::TextFormat {
            font_id: theme::font_ui_bold(ui.ctx(), 11.0),
            color: theme::TEXT_MUTED,
            extra_letter_spacing: 0.5,
            ..Default::default()
        },
    );
    let label_galley = painter.layout_job(job);
    painter.galley(
        egui::pos2(rect.left() + 10.0, rect.top() + 7.0),
        label_galley,
        theme::TEXT_MUTED,
    );
    painter.text(
        egui::pos2(rect.left() + 10.0, rect.top() + 26.0),
        egui::Align2::LEFT_TOP,
        value,
        theme::font_ui_bold(ui.ctx(), 15.0),
        value_color,
    );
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
        format!("{:.0}CP", meta.political_cost)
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
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), sense);
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let fill = if !enabled {
            theme::BG_INPUT
        } else if hovered {
            theme::BUTTON_BG_HOVER
        } else {
            theme::BUTTON_BG
        };
        let border = if hovered {
            theme::BORDER_MEDIUM
        } else {
            theme::BORDER_SUBTLE
        };
        let painter = ui.painter();
        painter.rect(
            rect,
            egui::CornerRadius::same(theme::RADIUS_SM),
            fill,
            egui::Stroke::new(1.0, border),
            egui::StrokeKind::Inside,
        );
        let alpha = if enabled { 1.0 } else { 0.45 };
        let label_color = theme::with_opacity(theme::TEXT_PRIMARY, alpha);
        let label_galley = painter.layout_no_wrap(
            label.to_string(),
            crate::theme::font_ui_regular(ui.ctx(), 10.5),
            label_color,
        );
        painter.galley(
            egui::pos2(
                rect.left() + 8.0,
                rect.center().y - label_galley.size().y * 0.5,
            ),
            label_galley,
            label_color,
        );
        let cost_color = if cost_text.ends_with('g') {
            theme::TEXT_WARN
        } else {
            theme::ACCENT_BRASS
        };
        let cost_galley = painter.layout_no_wrap(
            cost_text.to_string(),
            crate::theme::font_ui_regular(ui.ctx(), 9.5),
            theme::with_opacity(cost_color, alpha),
        );
        painter.galley(
            egui::pos2(
                rect.right() - 8.0 - cost_galley.size().x,
                rect.center().y - cost_galley.size().y * 0.5,
            ),
            cost_galley,
            theme::with_opacity(cost_color, alpha),
        );
    }
    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response
    }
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
    let mut nations = nation_slice(economies);
    let result = renew_treaty(
        &mut world.4,
        &mut world.3,
        &mut nations,
        &world.2,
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
    let mut nations = nation_slice(economies);
    let result = revoke_treaty(
        &mut world.4,
        &mut world.3,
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
    let mut nations = nation_slice(economies);
    let result = propose_detailed_treaty(
        &mut world.4,
        &mut world.3,
        &mut nations,
        &world.2,
        day,
        role_government,
        target_iso,
        kind,
        None,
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
    let player = player_iso();
    let treaties = active_pair_treaties(&world.4, player, target_iso);
    if treaties.is_empty() {
        ui.label(
            egui::RichText::new("Nessun trattato bilaterale attivo.")
                .size(10.5)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    let mut action: Option<TreatyRowAction> = None;
    for (index, treaty) in &treaties {
        let key = treaty_revoke_key(treaty);
        let confirming = world_ui.treaty_revoke_confirm.as_deref() == Some(key.as_str());
        egui::Frame::new()
            .fill(theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(8, 6))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        egui::RichText::new(treaty_kind_label(treaty.kind))
                            .size(11.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    inspector_pill(
                        ui,
                        &format!("Liv. {}", treaty.level),
                        theme::SELECTED_TEXT,
                        theme::SELECTED_BG,
                        theme::BORDER_STRONG,
                    );
                });
                ui.label(
                    egui::RichText::new(format!(
                        "Scadenza {}",
                        format_italian_date(treaty.expires_day)
                    ))
                    .size(9.5)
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
                                "Conferma Revoca",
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
pub(crate) fn treaty_probability_colors(pct: u32) -> (egui::Color32, egui::Color32, egui::Color32) {
    if pct >= 70 {
        (theme::TEXT_OK, theme::EMERALD_SOFT, theme::ACCENT_EMERALD)
    } else if pct >= 40 {
        (theme::TEXT_WARN, theme::AMBER_SOFT, theme::ACCENT_AMBER)
    } else {
        (
            theme::TEXT_DANGER,
            theme::CRIMSON_SOFT,
            theme::ACCENT_CRIMSON,
        )
    }
}

pub(crate) fn draw_treaty_card(
    ui: &mut egui::Ui,
    meta: crate::diplomacy::TreatyMeta,
    evaluation: &TreatyEvaluation,
    role_government: bool,
    clicked: &mut Option<TreatyKind>,
) {
    let (prob_fg, prob_bg, prob_border) = treaty_probability_colors(evaluation.probability_pct);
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
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(meta.label)
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    inspector_pill(
                        ui,
                        &format!("{}%", evaluation.probability_pct),
                        prob_fg,
                        prob_bg,
                        prob_border,
                    );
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
                        .size(10.5)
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
                .size(9.5)
                .color(theme::TEXT_MUTED),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.monthly_bonus_summary)
                        .size(10.0)
                        .color(theme::TEXT_SOFT_BRASS),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.requirements_summary)
                        .size(9.5)
                        .color(theme::TEXT_MUTED),
                )
                .wrap(),
            );
            if let Some(blocker) = &evaluation.blocker {
                ui.add_space(2.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(blocker)
                            .size(10.0)
                            .strong()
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
                    .size(10.0)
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
                                        .size(9.5)
                                        .color(theme::TEXT_SECONDARY),
                                )
                                .wrap(),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:+.0}", reason.delta))
                                            .size(9.5)
                                            .strong()
                                            .color(delta_tone(reason.delta, false)),
                                    );
                                },
                            );
                        });
                    }
                });
            }
            if let (Some(host), Some(guest)) =
                (&evaluation.host_official, &evaluation.guest_official)
            {
                ui.label(
                    egui::RichText::new(format!("Delegazioni: {host} ↔ {guest}"))
                        .size(9.0)
                        .color(theme::TEXT_MUTED),
                );
            }
            ui.add_space(4.0);
            let enabled = evaluation.can_propose && role_government;
            let response = theme::button_sized_surface(
                ui,
                "Proponi",
                ButtonVariant::Primary,
                ButtonSize::Small,
                egui::vec2(96.0, 28.0),
                ButtonSurface::Standard,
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

pub(crate) fn exchange_outcome_style(
    outcome: &str,
) -> (&'static str, egui::Color32, egui::Color32, egui::Color32) {
    match outcome {
        "breakthrough" => (
            "Svolta",
            theme::TEXT_OK,
            theme::EMERALD_SOFT,
            theme::ACCENT_EMERALD,
        ),
        "positive" => (
            "Intesa",
            theme::TEXT_WARN,
            theme::AMBER_SOFT,
            theme::ACCENT_AMBER,
        ),
        _ => (
            "Cauti",
            theme::TEXT_MUTED,
            theme::BG_CARD_HOVER,
            theme::BORDER_SUBTLE,
        ),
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
                .size(11.0)
                .color(theme::TEXT_MUTED),
        );
        return;
    }
    for record in records {
        let (label, fg, bg, border) = exchange_outcome_style(&record.outcome);
        egui::Frame::new()
            .fill(theme::BG_CARD)
            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
            .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(format!(
                            "{} · {}",
                            record.date_str,
                            crate::diplomacy::summit_track_short_label(record.track)
                        ))
                        .size(9.5)
                        .color(theme::TEXT_MUTED),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        inspector_pill(ui, label, fg, bg, border);
                    });
                });
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&record.headline)
                            .size(11.5)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(&record.effects_summary)
                            .size(10.5)
                            .color(theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(format!(
                            "{} ↔ {}",
                            record.host_official_name, record.guest_official_name
                        ))
                        .size(9.5)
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
) {
    let treasury = if meta.treasury_cost_b > 0.0 {
        format!(" · {}", format_billions(meta.treasury_cost_b))
    } else {
        String::new()
    };
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(meta.label)
                        .size(12.5)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if availability.cd_left > 0 {
                        inspector_pill(
                            ui,
                            &format!("Ricarica {}g", availability.cd_left),
                            theme::TEXT_WARN,
                            theme::AMBER_SOFT,
                            theme::ACCENT_AMBER,
                        );
                    } else {
                        inspector_pill(
                            ui,
                            &format!("{:.0} CP{treasury}", meta.political_cost),
                            theme::SELECTED_TEXT,
                            theme::SELECTED_BG,
                            theme::BORDER_STRONG,
                        );
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.description)
                        .size(10.5)
                        .color(theme::TEXT_SECONDARY),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.effects_preview)
                        .size(10.0)
                        .color(theme::TEXT_SOFT_BRASS),
                )
                .wrap(),
            );
            ui.add(
                egui::Label::new(
                    egui::RichText::new(meta.tradeoff_preview)
                        .size(9.8)
                        .color(theme::TEXT_WARN),
                )
                .wrap(),
            );
            ui.label(
                egui::RichText::new(format!(
                    "Costo: {:.0} CP{treasury} · Ricarica: {} gg",
                    meta.political_cost, meta.cooldown_days
                ))
                .size(9.5)
                .color(theme::TEXT_MUTED),
            );
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                if !host_present {
                    ui.label(
                        egui::RichText::new("Dicastero vacante")
                            .size(9.5)
                            .strong()
                            .color(theme::TEXT_DANGER),
                    );
                }
                if !guest_present {
                    ui.label(
                        egui::RichText::new("Controparte assente")
                            .size(9.5)
                            .strong()
                            .color(theme::TEXT_DANGER),
                    );
                }
                let enabled = availability.enabled;
                let tooltip = summit_tooltip(meta, host_present, guest_present);
                let response = theme::button_sized_surface(
                    ui,
                    "Tieni Vertice",
                    ButtonVariant::Primary,
                    ButtonSize::Small,
                    egui::vec2(118.0, 28.0),
                    ButtonSurface::Standard,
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
    let mut closed = false;
    // Uniform modal-style header band: brass gradient + flag + title + Close X.
    let bg_idx = ui.painter().add(egui::Shape::Noop);
    let header = egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 14,
            right: 10,
            top: 11,
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(80.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                crate::flags::draw_flag(ui, &nation.iso_num, 18.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(
                        egui::RichText::new("SCHEDA ESTERA")
                            .size(9.0)
                            .strong()
                            .color(theme::ACCENT_BRASS),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        let display_name = selected_economy
                            .as_ref()
                            .map(|e| e.name.as_str())
                            .unwrap_or(&nation.name);
                        ui.label(
                            egui::RichText::new(display_name)
                                .size(15.0)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        inspector_pill(
                            ui,
                            &nation.iso_num,
                            theme::TEXT_SOFT_BRASS,
                            theme::BRASS_SOFT,
                            theme::BORDER_STRONG,
                        );
                        if world.5.player_government {
                            inspector_pill(
                                ui,
                                "Governo",
                                theme::TEXT_OK,
                                theme::EMERALD_SOFT,
                                theme::ACCENT_EMERALD,
                            );
                        } else {
                            inspector_pill(
                                ui,
                                "Opposizione",
                                theme::TEXT_WARN,
                                theme::AMBER_SOFT,
                                theme::ACCENT_AMBER,
                            );
                        }
                    });
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                    if theme::icon_button(
                        ui,
                        Icon::Close,
                        ButtonVariant::Ghost,
                        ButtonSize::Small,
                        Some("Chiudi scheda estera (Esc)"),
                    )
                    .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        closed = true;
                    }
                });
            });
        });
    let header_rect = header.response.rect;
    ui.painter().set(
        bg_idx,
        theme::vertical_gradient_shape(
            header_rect,
            egui::CornerRadius {
                nw: theme::RADIUS_LG,
                ne: theme::RADIUS_LG,
                sw: 0,
                se: 0,
            },
            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28),
            egui::Color32::from_rgba_unmultiplied(18, 23, 29, 16),
        ),
    );
    ui.painter().hline(
        header_rect.x_range(),
        header_rect.bottom() - 0.5,
        egui::Stroke::new(1.0, theme::BORDER_SUBTLE),
    );

    egui::Frame::new()
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width((ui.available_width()).max(80.0));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for candidate in InspectorTab::ALL {
                    if theme::segmented_button(ui, candidate.title(), *tab == candidate, true)
                        .clicked()
                    {
                        *tab = candidate;
                    }
                }
            });
            // Local feedback banner (A05): visible even when the drawer is closed.
            if !notice.message.is_empty() {
                ui.add_space(4.0);
                let mut clear_notice = false;
                egui::Frame::new()
                    .fill(theme::BRASS_SOFT)
                    .stroke(egui::Stroke::new(1.0, theme::BORDER_STRONG))
                    .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
                    .inner_margin(egui::Margin::symmetric(8, 6))
                    .show(ui, |ui| {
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
                                                .size(10.5)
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
            egui::ScrollArea::vertical().show(ui, |ui| match *tab {
                InspectorTab::Overview => match selected_economy {
                    Some(economy) => {
                        let gap = 6.0;
                        let tile_w = ((ui.available_width() - gap) / 2.0).max(80.0);
                        let growth_color = if economy.gdp_growth_pct >= 0.0 {
                            theme::TEXT_OK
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
                        egui::Grid::new("inspector_overview_tiles")
                            .num_columns(2)
                            .spacing([gap, gap])
                            .show(ui, |ui| {
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "PIL",
                                    &format!("{:.2} mld $", economy.gdp_b),
                                    theme::TEXT_PRIMARY,
                                );
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "Crescita",
                                    &format!("{:.2}%", economy.gdp_growth_pct),
                                    growth_color,
                                );
                                ui.end_row();
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "Inflazione",
                                    &format!("{:.2}%", economy.inflation_pct),
                                    inflation_color,
                                );
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "Debito/PIL",
                                    &format!("{:.2}%", economy.debt_to_gdp_pct),
                                    theme::TEXT_PRIMARY,
                                );
                                ui.end_row();
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "Spread",
                                    &format!("{:.1} pb", economy.spread_bps),
                                    spread_color,
                                );
                                inspector_stat_tile(
                                    ui,
                                    tile_w,
                                    "Cassa",
                                    &format!("{:.2} mld $", economy.treasury_b),
                                    treasury_color,
                                );
                                ui.end_row();
                            });
                        ui.add_space(6.0);
                        egui::Frame::new()
                            .fill(theme::BG_CARD)
                            .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
                            .corner_radius(egui::CornerRadius::same(theme::RADIUS_MD))
                            .inner_margin(egui::Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                for (label, value) in [
                                    (
                                        "Saldo mese",
                                        format!("{:.2} mld $", economy.monthly_balance_b),
                                    ),
                                    (
                                        "Disoccupazione",
                                        format!("{:.2}%", economy.unemployment_pct),
                                    ),
                                    (
                                        "Energia",
                                        format!("{:.2}%", economy.energy_reserve_ratio * 100.0),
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
                                                .size(10.0)
                                                .color(theme::TEXT_SECONDARY),
                                        );
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                ui.label(
                                                    egui::RichText::new(&value)
                                                        .size(10.5)
                                                        .strong()
                                                        .color(theme::TEXT_PRIMARY),
                                                );
                                            },
                                        );
                                    });
                                }
                            });
                        if world.4.eu_federated && economy.has_alliance("UE") {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("★ FEDERAZIONE EUROPEA")
                                    .size(10.5)
                                    .strong()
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
                        ui.label("Economia non ancora portata");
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
    diplomacy: &mut DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    target_iso: &str,
    track: SummitTrack,
    free: bool,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match hold_summit(
        diplomacy,
        intel,
        wars,
        &mut nations,
        day,
        target_iso,
        track,
        free,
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
