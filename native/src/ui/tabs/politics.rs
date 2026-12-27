use super::*;

pub(crate) fn stance_color(stance: crate::laws::VoteStance) -> egui::Color32 {
    match stance {
        crate::laws::VoteStance::Yes => crate::theme::VOTE_YES_TEXT,
        crate::laws::VoteStance::No => crate::theme::VOTE_NO_TEXT,
        crate::laws::VoteStance::Abstain => crate::theme::VOTE_ABSTAIN_TEXT,
    }
}

pub(crate) fn signed_score(value: f64) -> String {
    format!("{}{value:.2}", if value >= 0.0 { "+" } else { "" })
}

/// Tooltip for a hemicycle dot / party chip (web `tooltipText`).
pub(crate) fn vote_tooltip(
    party_name: &str,
    seats: u32,
    vote: Option<&crate::laws::PartyVote>,
) -> String {
    match vote {
        Some(vote) => {
            let factors = vote
                .factors
                .iter()
                .map(|factor| {
                    format!(
                        "{} {}{:.2}",
                        factor.label,
                        if factor.delta >= 0.0 { "+" } else { "" },
                        factor.delta
                    )
                })
                .collect::<Vec<_>>()
                .join(" · ");
            format!(
                "{party_name} ({}, score {}): {factors}",
                vote.stance.label(),
                signed_score(vote.score)
            )
        }
        None => format!("{party_name} ({seats} seggi)"),
    }
}

/// Party votes sorted by seats descending (web primary-reason grid order).
pub(crate) fn sorted_party_votes(
    forecast: &crate::laws::VoteForecast,
) -> Vec<&crate::laws::PartyVote> {
    let mut votes: Vec<&crate::laws::PartyVote> = forecast.party_votes.iter().collect();
    votes.sort_by_key(|vote| std::cmp::Reverse(vote.seats));
    votes
}

/// Web `canToppleGov = approvalPct < 42 || stabilityPct < 45`.
pub(crate) fn can_topple_government(approval_pct: f64, stability_pct: f64) -> bool {
    approval_pct < 42.0 || stability_pct < 45.0
}

pub(crate) fn draw_hemicycle(
    ui: &mut egui::Ui,
    parties: &[crate::cabinet::Party],
    total_seats: u32,
    forecast: Option<&crate::laws::VoteForecast>,
    inspected: &mut Option<String>,
) {
    egui::Frame::new()
        .fill(crate::theme::BG_CARD)
        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(10))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(if forecast.is_some() {
                        "Proiezione Voto Parlamentare"
                    } else {
                        "Emiciclo Parlamentare"
                    })
                    .size(12.0)
                    .strong()
                    .color(crate::theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if let Some(forecast) = forecast {
                        ui.label(
                            egui::RichText::new(format!("{} Ast.", forecast.abstain_seats))
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} No", forecast.no_seats))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::VOTE_NO_TEXT),
                        );
                        ui.label(
                            egui::RichText::new(format!("{} Sì", forecast.yes_seats))
                                .size(11.0)
                                .strong()
                                .color(crate::theme::VOTE_YES_TEXT),
                        );
                    } else {
                        let coalition: u32 = parties
                            .iter()
                            .filter(|party| party.in_coalition)
                            .map(|party| party.seats)
                            .sum();
                        let threshold = total_seats / 2 + 1;
                        ui.label(
                            egui::RichText::new(format!(
                                "Maggioranza: {coalition} / {total_seats} (soglia {threshold})"
                            ))
                            .size(11.0)
                            .color(crate::theme::TEXT_SECONDARY),
                        );
                    }
                });
            });
            let stance_for = |party_id: &str| -> Option<crate::laws::VoteStance> {
                forecast.and_then(|forecast| {
                    forecast
                        .party_votes
                        .iter()
                        .find(|vote| vote.party_id == party_id)
                        .map(|vote| vote.stance)
                })
            };
            struct Dot {
                x: f32,
                y: f32,
                color: egui::Color32,
                party_id: String,
                party_name: String,
                seats: u32,
            }
            let mut sorted: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted.sort_by(|a, b| {
                let key_a = a.econ_axis * 0.72 + a.social_axis * 0.28;
                let key_b = b.econ_axis * 0.72 + b.social_axis * 0.28;
                key_a.total_cmp(&key_b)
            });
            let visual_total = total_seats.clamp(60, 150);
            struct SeatAssignment {
                color: egui::Color32,
                party_id: String,
                party_name: String,
                seats: u32,
            }
            let mut seat_assignments: Vec<SeatAssignment> = Vec::new();
            let mut assigned = 0i64;
            let party_count = sorted.len();
            for (idx, party) in sorted.iter().enumerate() {
                let count = if idx + 1 == party_count {
                    (i64::from(visual_total) - assigned).max(0) as usize
                } else {
                    ((f64::from(party.seats) / f64::from(total_seats.max(1)))
                        * f64::from(visual_total))
                    .round() as usize
                };
                assigned += count as i64;
                let stance = stance_for(&party.id);
                let color = if forecast.is_some() {
                    match stance {
                        Some(crate::laws::VoteStance::Yes) => {
                            parse_hex_color("#6ea87d", crate::theme::ACCENT_EMERALD)
                        }
                        Some(crate::laws::VoteStance::No) => {
                            parse_hex_color("#cf6464", crate::theme::ACCENT_CRIMSON)
                        }
                        _ => parse_hex_color("#7c8896", crate::theme::TEXT_SECONDARY),
                    }
                } else {
                    parse_hex_color(&party.display_color(), crate::theme::ACCENT_BRASS)
                };
                for _ in 0..count {
                    seat_assignments.push(SeatAssignment {
                        color,
                        party_id: party.id.clone(),
                        party_name: party.name.clone(),
                        seats: party.seats,
                    });
                }
            }
            let rows = 6usize;
            let cx = 180.0f32;
            let cy = 160.0f32;
            let r_min = 70.0f32;
            let r_max = 144.0f32;
            let radii: Vec<f32> = (0..rows)
                .map(|i| r_min + (i as f32 / (rows - 1) as f32) * (r_max - r_min))
                .collect();
            let total_radius: f32 = radii.iter().sum();
            let mut row_counts: Vec<i64> = radii
                .iter()
                .map(|r| {
                    (((r / total_radius) * seat_assignments.len() as f32).round() as i64).max(6)
                })
                .collect();
            let diff = seat_assignments.len() as i64 - row_counts.iter().sum::<i64>();
            if let Some(last) = row_counts.last_mut() {
                *last += diff;
            }
            let mut positions: Vec<(f32, f32, f32, f32)> = Vec::new();
            for row in 0..rows {
                let count = row_counts[row].max(1) as usize;
                let radius = radii[row];
                for i in 0..count {
                    let t = if count == 1 {
                        0.5
                    } else {
                        i as f32 / (count - 1) as f32
                    };
                    let angle = std::f32::consts::PI * (1.0 - t);
                    positions.push((
                        angle,
                        radius,
                        cx + radius * angle.cos(),
                        cy - radius * angle.sin(),
                    ));
                }
            }
            positions.sort_by(|a, b| b.0.total_cmp(&a.0).then_with(|| a.1.total_cmp(&b.1)));
            positions.truncate(seat_assignments.len());
            let dots: Vec<Dot> = positions
                .iter()
                .zip(seat_assignments.iter())
                .map(|(pos, assignment)| Dot {
                    x: pos.2,
                    y: pos.3,
                    color: assignment.color,
                    party_id: assignment.party_id.clone(),
                    party_name: assignment.party_name.clone(),
                    seats: assignment.seats,
                })
                .collect();
            let width = ui.available_width().max(120.0);
            let logical_h = 174.0f32;
            let scale = (width / 360.0).min(162.0 / logical_h);
            let draw_size = egui::vec2(360.0 * scale, logical_h * scale);
            let (rect, response) = ui.allocate_exact_size(draw_size, egui::Sense::hover());
            let painter = ui.painter_at(rect);
            let to_screen =
                |x: f32, y: f32| egui::pos2(rect.left() + x * scale, rect.top() + y * scale);
            // Background dashed semicircle (web: M 30 160 A 150 150 0 0 1 330 160).
            let arc_color = egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36);
            let mut angle = std::f32::consts::PI;
            while angle > 0.0 {
                let end = (angle - 0.035).max(0.0);
                let p1 = to_screen(180.0 + 150.0 * angle.cos(), 160.0 - 150.0 * angle.sin());
                let p2 = to_screen(180.0 + 150.0 * end.cos(), 160.0 - 150.0 * end.sin());
                painter.line_segment([p1, p2], egui::Stroke::new(1.0 * scale, arc_color));
                angle -= 0.085;
            }
            let mut hover_text: Option<String> = None;
            if let Some(pointer) = response.hover_pos() {
                for dot in &dots {
                    let center = to_screen(dot.x, dot.y);
                    if center.distance(pointer) <= 5.0 * scale {
                        let vote = forecast.and_then(|forecast| {
                            forecast
                                .party_votes
                                .iter()
                                .find(|vote| vote.party_id == dot.party_id)
                        });
                        hover_text = Some(match vote {
                            Some(vote) => format!(
                                "{} · {}",
                                vote.stance.name_it(),
                                vote_tooltip(&dot.party_name, dot.seats, Some(vote))
                            ),
                            None => vote_tooltip(&dot.party_name, dot.seats, None),
                        });
                        break;
                    }
                }
            }
            for dot in &dots {
                let center = to_screen(dot.x, dot.y);
                let color = egui::Color32::from_rgba_unmultiplied(
                    dot.color.r(),
                    dot.color.g(),
                    dot.color.b(),
                    237,
                );
                painter.circle_filled(center, (3.9 * scale).max(1.4), color);
            }
            let verdict = match forecast {
                Some(forecast) => {
                    if forecast.will_pass {
                        "APPROVATA"
                    } else {
                        "RESPINTA"
                    }
                }
                None => "",
            };
            if forecast.is_some() {
                let color = if forecast.is_some_and(|forecast| forecast.will_pass) {
                    crate::theme::ACCENT_EMERALD
                } else {
                    crate::theme::ACCENT_CRIMSON
                };
                painter.text(
                    to_screen(180.0, 141.0),
                    egui::Align2::CENTER_CENTER,
                    verdict,
                    crate::theme::font_ui_regular(ui.ctx(), (15.5 * scale).max(7.0)),
                    color,
                );
                painter.text(
                    to_screen(180.0, 157.0),
                    egui::Align2::CENTER_CENTER,
                    "STIMA ESITO AULA",
                    crate::theme::font_ui_regular(ui.ctx(), (9.2 * scale).max(5.0)),
                    color,
                );
            } else {
                painter.text(
                    to_screen(180.0, 141.0),
                    egui::Align2::CENTER_CENTER,
                    total_seats.to_string(),
                    crate::theme::font_ui_regular(ui.ctx(), (20.0 * scale).max(8.0)),
                    crate::theme::TEXT_PRIMARY,
                );
                painter.text(
                    to_screen(180.0, 157.0),
                    egui::Align2::CENTER_CENTER,
                    "SEGGI TOTALI",
                    crate::theme::font_ui_regular(ui.ctx(), (9.2 * scale).max(5.0)),
                    crate::theme::TEXT_MUTED,
                );
            }
            if let Some(text) = hover_text {
                response.on_hover_text(text);
            }
            // Party chips sorted by seats descending (hover/click inspects).
            let mut sorted_parties: Vec<&crate::cabinet::Party> = parties.iter().collect();
            sorted_parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
            ui.add_space(4.0);
            ui.horizontal_wrapped(|ui| {
                for party in sorted_parties {
                    let party_color =
                        parse_hex_color(&party.display_color(), crate::theme::ACCENT_BRASS);
                    let vote = forecast.and_then(|forecast| {
                        forecast
                            .party_votes
                            .iter()
                            .find(|vote| vote.party_id == party.id)
                    });
                    let stance = vote.map(|vote| vote.stance);
                    let is_inspected =
                        forecast.is_some() && inspected.as_deref() == Some(party.id.as_str());
                    let (bg, border) = if is_inspected {
                        (
                            crate::theme::PARTY_INSPECTED_BG,
                            crate::theme::PARTY_INSPECTED_BORDER,
                        )
                    } else {
                        match stance {
                            Some(crate::laws::VoteStance::Yes) => (
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 41),
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 122),
                            ),
                            Some(crate::laws::VoteStance::No) => (
                                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 41),
                                egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122),
                            ),
                            Some(crate::laws::VoteStance::Abstain) => (
                                egui::Color32::from_rgba_unmultiplied(148, 163, 184, 36),
                                egui::Color32::from_rgba_unmultiplied(148, 163, 184, 87),
                            ),
                            None if party.is_player_party => (
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 41),
                                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128),
                            ),
                            None => (
                                egui::Color32::from_rgba_unmultiplied(154, 165, 177, 20),
                                egui::Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                            ),
                        }
                    };
                    let chip = egui::Frame::new()
                        .fill(bg)
                        .stroke(egui::Stroke::new(1.0, border))
                        .corner_radius(egui::CornerRadius::same(5))
                        .inner_margin(egui::Margin::symmetric(6, 2))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                let (dot_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(8.0, 8.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter()
                                    .circle_filled(dot_rect.center(), 4.0, party_color);
                                ui.label(
                                    egui::RichText::new(party.short_label())
                                        .size(11.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(party.seats.to_string())
                                        .size(11.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                if let Some(stance) = stance {
                                    ui.label(
                                        egui::RichText::new(stance.label())
                                            .size(9.5)
                                            .strong()
                                            .color(stance_color(stance)),
                                    );
                                } else if party.in_coalition {
                                    ui.label(
                                        egui::RichText::new("GOV")
                                            .size(9.5)
                                            .strong()
                                            .color(crate::theme::SLIDER_HANDLE_HOVER),
                                    );
                                }
                            });
                        });
                    if forecast.is_some() {
                        let response = ui.interact(
                            chip.response.rect,
                            ui.id().with(("party-chip", party.id.as_str())),
                            egui::Sense::click(),
                        );
                        let response = response
                            .on_hover_cursor(egui::CursorIcon::PointingHand)
                            .on_hover_text(vote_tooltip(&party.name, party.seats, vote));
                        if response.clicked() {
                            if inspected.as_deref() == Some(party.id.as_str()) {
                                *inspected = None;
                            } else {
                                *inspected = Some(party.id.clone());
                            }
                        } else if response.hovered() {
                            *inspected = Some(party.id.clone());
                        }
                    }
                }
            });
            if let Some(forecast) = forecast {
                if !forecast.party_votes.is_empty() {
                    ui.add_space(6.0);
                    let active_vote = inspected.as_deref().and_then(|party_id| {
                        forecast
                            .party_votes
                            .iter()
                            .find(|vote| vote.party_id == party_id)
                    });
                    if let Some(vote) = active_vote {
                        egui::Frame::new()
                            .fill(crate::theme::VOTE_PANEL_BG)
                            .stroke(egui::Stroke::new(1.0, crate::theme::VOTE_PANEL_BORDER))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(9, 7))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} ({} seggi)",
                                            vote.party_name, vote.seats
                                        ))
                                        .size(11.5)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} · {}",
                                                    vote.stance.label(),
                                                    signed_score(vote.score)
                                                ))
                                                .size(11.5)
                                                .strong()
                                                .color(stance_color(vote.stance)),
                                            );
                                        },
                                    );
                                });
                                ui.horizontal_wrapped(|ui| {
                                    for factor in &vote.factors {
                                        let (bg, fg) = if factor.delta > 0.0 {
                                            (
                                                crate::theme::VOTE_FACTOR_POS_BG,
                                                crate::theme::VOTE_YES_TEXT,
                                            )
                                        } else if factor.delta < 0.0 {
                                            (
                                                crate::theme::VOTE_FACTOR_NEG_BG,
                                                crate::theme::VOTE_NO_TEXT,
                                            )
                                        } else {
                                            (
                                                crate::theme::VOTE_FACTOR_ZERO_BG,
                                                crate::theme::VOTE_ABSTAIN_TEXT,
                                            )
                                        };
                                        egui::Frame::new()
                                            .fill(bg)
                                            .corner_radius(egui::CornerRadius::same(4))
                                            .inner_margin(egui::Margin::symmetric(6, 2))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{}: {}{:.2}",
                                                        factor.label,
                                                        if factor.delta >= 0.0 { "+" } else { "" },
                                                        factor.delta
                                                    ))
                                                    .size(10.5)
                                                    .color(fg),
                                                );
                                            });
                                    }
                                });
                            });
                    } else {
                        egui::Frame::new()
                            .fill(crate::theme::VOTE_PANEL_BG_SOFT)
                            .stroke(egui::Stroke::new(
                                1.0,
                                crate::theme::VOTE_PANEL_BORDER_SOFT,
                            ))
                            .corner_radius(egui::CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(8, 6))
                            .show(ui, |ui| {
                                ui.set_width(ui.available_width());
                                ui.label(
                                    egui::RichText::new(
                                        "Motivo principale di voto (passa su un partito per i fattori)",
                                    )
                                    .size(9.5)
                                    .strong()
                                    .color(crate::theme::LAFFER_OK_TEXT),
                                );
                                let votes = sorted_party_votes(forecast);
                                let col_w = ((ui.available_width() - 10.0) / 2.0).max(60.0);
                                for chunk in votes.chunks(2) {
                                    ui.horizontal(|ui| {
                                        for (position, vote) in chunk.iter().enumerate() {
                                            if position == 1 {
                                                ui.add_space(10.0);
                                            }
                                            ui.allocate_ui_with_layout(
                                                egui::vec2(col_w, 16.0),
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    ui.set_width(col_w);
                                                    ui.label(
                                                        egui::RichText::new(&vote.short_name)
                                                            .size(10.5)
                                                            .strong()
                                                            .color(stance_color(vote.stance)),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(
                                                                &vote.primary_reason,
                                                            )
                                                            .size(10.5)
                                                            .color(crate::theme::TEXT_REASON),
                                                        )
                                                        .truncate(),
                                                    )
                                                    .on_hover_text(&vote.primary_reason);
                                                },
                                            );
                                        }
                                    });
                                }
                            });
                    }
                }
            }
        });
}

pub(crate) struct CampaignActionUi {
    pub(crate) title: &'static str,
    pub(crate) description: &'static str,
    pub(crate) summary: &'static str,
    pub(crate) political_cost: f64,
    pub(crate) funds_cost_m: f64,
    pub(crate) cooldown_days: u32,
}

/// Web `CAMPAIGN_ACTIONS` copy plus the engine cost tuple from
/// `CampaignAction::cost` (`campaign.rs`): costs are displayed before running
/// the action and mirrored to keep disabled states in sync.
pub(crate) fn campaign_action_ui(action: crate::campaign::CampaignAction) -> CampaignActionUi {
    use crate::campaign::CampaignAction as Action;
    match action {
        Action::PiazzaRally => CampaignActionUi {
            title: "Comizio Nazionale in Piazza",
            description:
                "Riempi la piazza principale presentando le tue 3 idee di programma: spinge subito i sondaggi del partito e l’entusiasmo degli elettori.",
            summary: "+2.4% / +4.8% sondaggi · +6 Slancio · +35 XP Carriera",
            political_cost: 8.0,
            funds_cost_m: 1.2,
            cooldown_days: 20,
        },
        Action::TvDebate => CampaignActionUi {
            title: "Dibattito Televisivo in Prima Serata",
            description:
                "Confronto live in TV nazionale: scala con Carisma, Competenza e Coerenza delle tue idee. Una grande prova sposta milioni di indecisi!",
            summary: "Alto impatto (-1% / +6.2% sondaggi) · +8 Slancio · +50 XP",
            political_cost: 10.0,
            funds_cost_m: 0.8,
            cooldown_days: 30,
        },
        Action::SocialBlitz => CampaignActionUi {
            title: "Campagna Social & Video Virali",
            description:
                "Lancia clip brevi, infografiche e sponsorizzazioni sulle tue idee chiave per conquistare Giovani, Ceto Medio e astensionisti.",
            summary: "+1.6% / +3.2% sondaggi · +4 Slancio · +25 XP",
            political_cost: 5.0,
            funds_cost_m: 0.9,
            cooldown_days: 14,
        },
        Action::RegionalTour => CampaignActionUi {
            title: "Tour Territoriale nelle Province",
            description:
                "Incontra lavoratori, agricoltori, pensionati e imprese locali su tutto il territorio nazionale consolidando la base e l’affluenza.",
            summary: "+2.0% / +3.8% sondaggi · +2.5% Affluenza · +32 XP",
            political_cost: 7.0,
            funds_cost_m: 1.0,
            cooldown_days: 22,
        },
        Action::OpponentDossier => CampaignActionUi {
            title: "Dossier Mediatico contro gli Avversari",
            description:
                "Smaschera i punti deboli della coalizione rivale davanti alla stampa: più forte se economia o energia sono in difficoltà, ma attenzione al contraccolpo!",
            summary: "-3.5% rivale · +1.8% / +4.2% tuo partito · Rischio credibilità",
            political_cost: 9.0,
            funds_cost_m: 1.1,
            cooldown_days: 28,
        },
        Action::FundraiserConvention => CampaignActionUi {
            title: "Convention & Raccolta Fondi",
            description:
                "Organizza la convention programmatica del tuo partito: ricarica Fondi Campagna, Capitale Politico e consolida la credibilità del leader.",
            summary: "+$2.8M–$4.2M Fondi · +12 CP · +3 Credibilità · +40 XP",
            political_cost: 0.0,
            funds_cost_m: 0.0,
            cooldown_days: 35,
        },
    }
}

/// Engine titles for the three Aula actions (keeps the full
/// `OppositionAction::ALL` contract in sync with the UI list).
pub(crate) fn aula_opposition_summary() -> String {
    crate::politics::OppositionAction::ALL
        .iter()
        .filter(|action| {
            matches!(
                action,
                crate::politics::OppositionAction::Obstruction
                    | crate::politics::OppositionAction::ShadowBudget
                    | crate::politics::OppositionAction::NoConfidence
            )
        })
        .map(|action| action.title())
        .collect::<Vec<_>>()
        .join(" · ")
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn opposition_action_row(
    ui: &mut egui::Ui,
    title: &str,
    description: &str,
    danger: bool,
    button_label: &str,
    variant: ButtonVariant,
    enabled: bool,
    disabled_hint: &str,
) -> bool {
    let mut clicked = false;
    let (bg, border, title_color, desc_color) = if danger {
        (
            crate::theme::DANGER_ROW_BG,
            crate::theme::DANGER_ROW_BORDER,
            crate::theme::TEXT_DANGER_PALE,
            crate::theme::TEXT_DANGER_MUTED,
        )
    } else {
        (
            crate::theme::ROW_DARK_BG,
            crate::theme::ROW_DARK_BORDER,
            crate::theme::TEXT_PRIMARY,
            crate::theme::TEXT_MUTED_COOL,
        )
    };
    egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(8))
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(title)
                        .size(12.0)
                        .strong()
                        .color(title_color),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let response = theme::button_enabled(
                        ui,
                        button_label,
                        variant,
                        ButtonSize::Small,
                        enabled,
                    );
                    let response = if !enabled && !disabled_hint.is_empty() {
                        response.on_hover_text(disabled_hint)
                    } else {
                        response
                    };
                    if response.clicked() && enabled {
                        clicked = true;
                    }
                });
            });
            ui.add(
                egui::Label::new(
                    egui::RichText::new(description)
                        .size(10.5)
                        .color(desc_color),
                )
                .wrap(),
            );
        });
    clicked
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_politics(
    ui: &mut egui::Ui,
    selected: Option<&Nation>,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    politics_ui: &mut PoliticsUiState,
    sfx: &mut SfxRequests,
) {
    let is_player = selected.is_some_and(|nation| nation.iso_num == player_iso());
    if !is_player {
        ui.label("Seleziona la tua nazione per aprire la scheda Politica.");
        opposition_notice(ui, world.5.player_government);
        return;
    }
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::PolBanner,
        112.0,
        "PARLAMENTO, LEGGI & CAMPAGNA",
        "Maggioranze, gruppi sociali e consenso nazionale",
        crate::theme::ACCENT_BRASS,
    );
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(4.0, 5.0);
        for tab in PoliticsSubTab::ALL {
            if theme::segmented_button(ui, tab.label(), politics_ui.tab == tab, true).clicked() {
                politics_ui.tab = tab;
            }
        }
    });
    ui.separator();
    let Some(nation) = player_nation(economies) else {
        ui.label("Nazione non trovata");
        return;
    };
    let government = world.5.player_government;
    let forecast = if politics_ui.tab == PoliticsSubTab::Laws {
        let active_bill = nation.active_bill.as_ref();
        let selected_law = active_bill
            .and_then(|bill| {
                crate::laws::catalog()
                    .iter()
                    .find(|law| law.id == bill.law_id)
            })
            .or_else(|| {
                crate::laws::catalog()
                    .iter()
                    .find(|law| law.id == politics_ui.selected_law)
            })
            .unwrap_or(&crate::laws::catalog()[0]);
        let (boost, negotiated): (f64, &[String]) = if let Some(bill) = active_bill {
            (
                if bill.concessions { 0.25 } else { 0.0 },
                &bill.negotiated_parties,
            )
        } else {
            (
                if politics_ui.use_concessions {
                    0.25
                } else {
                    0.0
                },
                &[],
            )
        };
        Some(crate::laws::forecast_votes_with_negotiations(
            &nation,
            selected_law,
            boost,
            negotiated,
        ))
    } else {
        None
    };
    if matches!(
        politics_ui.tab,
        PoliticsSubTab::Situation | PoliticsSubTab::Laws
    ) {
        draw_hemicycle(
            ui,
            &nation.parties,
            nation.total_seats,
            forecast.as_ref(),
            &mut politics_ui.inspected_party,
        );
        ui.add_space(6.0);
    }
    match politics_ui.tab {
        PoliticsSubTab::Situation => {
            ui.columns(3, |columns| {
                for (index, (label, value, color)) in [
                    (
                        "CAPITALE POLITICO",
                        format!("{:.0}/100", nation.political_capital.round()),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "CONSENSO",
                        format!("{:.0}%", nation.approval_pct),
                        if nation.approval_pct >= 45.0 {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_DANGER
                        },
                    ),
                    (
                        "PROSSIME ELEZIONI",
                        String::new(),
                        crate::theme::TEXT_PRIMARY,
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    egui::Frame::new()
                        .fill(crate::theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(&mut columns[index], |ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.5))
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            if label == "PROSSIME ELEZIONI" {
                                let days = nation.next_election_day.saturating_sub(clock.day);
                                ui.label(
                                    egui::RichText::new(format!("{days}g"))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 17.5))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(format_sim_date(nation.next_election_day))
                                        .size(11.5)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(value)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 20.0))
                                        .color(color),
                                );
                            }
                        });
                }
            });
            ui.add_space(6.0);
            if !government {
                let capital = nation.political_capital;
                let can_topple = can_topple_government(nation.approval_pct, nation.stability_pct);
                let mut action: Option<crate::politics::OppositionAction> = None;
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(12))
                    .inner_margin(egui::Margin::symmetric(14, 12))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal_wrapped(|ui| {
                            ui.label(
                                egui::RichText::new("Azioni Parlamentari di Opposizione")
                                    .size(12.0)
                                    .strong()
                                    .color(crate::theme::TEXT_SOFT_BRASS),
                            )
                            .on_hover_text(format!(
                                "Azioni d'Aula: {}",
                                aula_opposition_summary()
                            ));
                            if theme::button(
                                ui,
                                "Comizi & Propaganda in Campagna →",
                                ButtonVariant::Ghost,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                politics_ui.tab = PoliticsSubTab::Elections;
                            }
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    "Strumenti d’Aula per logorare la maggioranza e forzare la crisi di governo. Per comizi, dibattiti TV e blitz social usa la scheda Campagna.",
                                )
                                .size(11.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            )
                            .wrap(),
                        );
                        if opposition_action_row(
                            ui,
                            "Ostruzionismo Parlamentare",
                            "Migliora la coesione d'opposizione e blocca l'agenda: Stabilità Gov -4.5%, Consenso Gov -2.5%, Tensioni +2.5% (10 CP).",
                            false,
                            "10 CP",
                            ButtonVariant::Secondary,
                            capital >= 10.0,
                            "Servono 10 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::Obstruction);
                        }
                        if opposition_action_row(
                            ui,
                            "Contro-Manovra Ombra",
                            "Presenta un bilancio alternativo in Parlamento: forte balzo nei sondaggi (+4.4%) e pressione su ceto medio/imprese (14 CP).",
                            false,
                            "14 CP",
                            ButtonVariant::Primary,
                            capital >= 14.0,
                            "Servono 14 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::ShadowBudget);
                        }
                        let confidence_desc = format!(
                            "Fa cadere l'esecutivo e porta subito alle urne. Richiede Consenso Gov < 42% (ora {:.0}%) o Stabilità < 45% (ora {:.0}%). Costo: 20 CP.",
                            nation.approval_pct, nation.stability_pct
                        );
                        if opposition_action_row(
                            ui,
                            "Mozione di Sfiducia in Aula",
                            &confidence_desc,
                            true,
                            "Sfiducia",
                            ButtonVariant::Danger,
                            can_topple && capital >= 20.0,
                            "Richiede Consenso Gov < 42% o Stabilità < 45% e 20 CP",
                        ) {
                            action = Some(crate::politics::OppositionAction::NoConfidence);
                        }
                    });
                if let Some(action) = action {
                    notice.message =
                        run_opposition_action(&mut world.5, clock, economies, news, action);
                }
                ui.add_space(6.0);
            }
            // Coalition Cohesion meter (Issue #37)
            {
                let cohesion = nation.coalition_cohesion;
                let coh_color = if cohesion >= 60.0 {
                    crate::theme::ACCENT_EMERALD
                } else if cohesion >= 35.0 {
                    crate::theme::ACCENT_AMBER
                } else {
                    crate::theme::ACCENT_CRIMSON
                };
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new("COESIONE DI COALIZIONE")
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{cohesion:.0}%"))
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                                            .color(coh_color),
                                    );
                                },
                            );
                        });
                        crate::theme::meter(
                            ui,
                            (cohesion / 100.0) as f32,
                            coh_color,
                            ui.available_width().max(40.0),
                            5.0,
                        );
                        if cohesion < 35.0 {
                            ui.label(
                                egui::RichText::new(
                                    "Allerta tenuta coalizione: leggi ostili agli alleati possono provocare dimissioni di ministri e crisi di governo!",
                                )
                                .size(10.0)
                                .color(crate::theme::ACCENT_CRIMSON),
                            );
                        }
                    });
                ui.add_space(6.0);
            }
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new("Partiti in Parlamento")
                            .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    let mut parties: Vec<&crate::cabinet::Party> = nation.parties.iter().collect();
                    parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
                    for party in parties {
                        egui::Frame::new()
                            .fill(egui::Color32::from_rgba_unmultiplied(14, 18, 23, 158))
                            .stroke(egui::Stroke::new(
                                1.0,
                                if party.is_player_party {
                                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 128)
                                } else {
                                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36)
                                },
                            ))
                            .corner_radius(egui::CornerRadius::same(7))
                            .inner_margin(egui::Margin::symmetric(10, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(12.0, 12.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(
                                        dot_rect.center(),
                                        5.5,
                                        parse_hex_color(
                                            &party.display_color(),
                                            crate::theme::ACCENT_BRASS,
                                        ),
                                    );
                                    ui.vertical(|ui| {
                                        let name = if party.is_player_party {
                                            format!("{} (TU)", party.name)
                                        } else {
                                            party.name.clone()
                                        };
                                        ui.label(
                                            egui::RichText::new(name)
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                                                .color(crate::theme::TEXT_PRIMARY),
                                        );
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{} · Sondaggi: {:.1}%",
                                                if party.in_coalition {
                                                    "Coalizione di Governo"
                                                } else {
                                                    "Opposizione"
                                                },
                                                party.support_pct
                                            ))
                                            .size(12.5)
                                            .color(crate::theme::TEXT_SECONDARY),
                                        );
                                    });
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "{} seggi",
                                                    party.seats
                                                ))
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                                                .color(crate::theme::TEXT_PRIMARY),
                                            );
                                        },
                                    );
                                });
                            });
                    }
                });
        }
        PoliticsSubTab::Laws => {
            // Active parliamentary bill iter + per-party negotiation card (Issue #37)
            if let Some(bill) = nation.active_bill.clone() {
                let bill_law = crate::laws::catalog()
                    .iter()
                    .find(|l| l.id == bill.law_id)
                    .unwrap_or(&crate::laws::catalog()[0]);
                let elapsed = bill.total_days.saturating_sub(bill.days_left);
                let progress = elapsed as f32 / bill.total_days.max(1) as f32;
                let forecast_ref = forecast.as_ref().expect("forecast computed for laws");
                let offers = crate::laws::party_negotiation_offers(
                    &nation,
                    bill_law,
                    bill.concessions,
                    &bill.negotiated_parties,
                );
                let mut negotiate_party: Option<String> = None;
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(30, 36, 46, 240))
                    .stroke(egui::Stroke::new(1.5, crate::theme::ACCENT_BRASS))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("ITER IN AULA: {}", bill_law.title))
                                    .size(12.5)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Voto tra {}g",
                                            bill.days_left
                                        ))
                                        .size(11.5)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                    );
                                },
                            );
                        });
                        crate::theme::meter(
                            ui,
                            progress,
                            crate::theme::ACCENT_BRASS,
                            ui.available_width().max(60.0),
                            5.0,
                        );
                        let margin =
                            (forecast_ref.yes_seats as i32 - forecast_ref.no_seats as i32).abs();
                        let tight = margin <= (f64::from(nation.total_seats) * 0.14).ceil() as i32;
                        ui.label(
                            egui::RichText::new(format!(
                                "Proiezione attuale: {} Sì · {} No · {} Ast.{}",
                                forecast_ref.yes_seats,
                                forecast_ref.no_seats,
                                forecast_ref.abstain_seats,
                                if tight {
                                    " · Margine stretto: rischio franchi tiratori!"
                                } else {
                                    ""
                                }
                            ))
                            .size(11.0)
                            .color(if tight {
                                crate::theme::ACCENT_AMBER
                            } else if forecast_ref.will_pass {
                                crate::theme::VOTE_YES_TEXT
                            } else {
                                crate::theme::VOTE_NO_TEXT
                            }),
                        );
                        if !offers.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new("Negoziazione con singoli partiti:")
                                    .size(10.5)
                                    .strong()
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            for offer in &offers {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} ({} seggi) — {}",
                                            offer.short_name, offer.seats, offer.demand_label
                                        ))
                                        .size(10.5)
                                        .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let can_deal = government
                                                && !offer.already_negotiated
                                                && nation.political_capital >= offer.cp_cost;
                                            let btn_text = if offer.already_negotiated {
                                                "Accordo chiuso".to_string()
                                            } else {
                                                format!(
                                                    "Tratta (-{:.0} CP, -${:.1}B)",
                                                    offer.cp_cost, offer.treasury_cost_b
                                                )
                                            };
                                            if theme::button_enabled(
                                                ui,
                                                &btn_text,
                                                ButtonVariant::Secondary,
                                                ButtonSize::Small,
                                                can_deal,
                                            )
                                            .clicked()
                                                && can_deal
                                            {
                                                negotiate_party = Some(offer.party_id.clone());
                                            }
                                        },
                                    );
                                });
                            }
                        }
                    });
                if let Some(party_id) = negotiate_party {
                    let mut nations = player_nations(economies);
                    if let Some(player_n) = nations.iter_mut().find(|n| n.iso_num == player_iso()) {
                        match crate::laws::negotiate_party_on_bill(
                            player_n, &party_id, government, clock.day,
                        ) {
                            Ok((msg, draft)) => {
                                sfx.play(SfxKind::UiClick);
                                notice.message = msg;
                                news.push_draft(&draft);
                                write_back(economies, &nations);
                            }
                            Err(err) => notice.message = err,
                        }
                    }
                }
                ui.add_space(6.0);
            }

            let selected_law = crate::laws::catalog()
                .iter()
                .find(|law| law.id == politics_ui.selected_law)
                .unwrap_or(&crate::laws::catalog()[0]);
            let forecast_ref = forecast.as_ref().expect("forecast computed for laws");
            let active_ids = &nation.law_ids;
            let active = active_ids.iter().any(|id| id == selected_law.id);
            let exclusive_blocked = selected_law
                .exclusive_with()
                .iter()
                .any(|other| active_ids.iter().any(|id| id == other));
            let alliance_blocked = selected_law
                .required_alliance()
                .is_some_and(|alliance| !nation.has_alliance(alliance));
            let bill_in_progress = nation.active_bill.is_some();
            let cost = selected_law.political_cost()
                + if politics_ui.use_concessions {
                    10.0
                } else {
                    0.0
                };
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(
                    1.0,
                    if forecast_ref.will_pass {
                        egui::Color32::from_rgba_unmultiplied(110, 168, 125, 117)
                    } else {
                        egui::Color32::from_rgba_unmultiplied(194, 93, 93, 122)
                    },
                ))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        crate::icons::icon(ui, Icon::FileText, 14.0, crate::theme::ACCENT_BRASS);
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new(selected_law.title)
                                    .size(13.5)
                                    .strong()
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                            ui.label(
                                egui::RichText::new(format!("CP: {cost:.0}"))
                                    .size(11.0)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                        });
                    });
                    ui.label(
                        egui::RichText::new(selected_law.description)
                            .size(11.5)
                            .color(crate::theme::TEXT_SECONDARY),
                    );
                    for effect in selected_law.effects_summary.iter() {
                        ui.label(
                            egui::RichText::new(format!("• {effect}"))
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                        );
                    }
                    ui.checkbox(
                        &mut politics_ui.use_concessions,
                        "Mediazione e concessioni (+10 CP)",
                    );
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(
                                "Negozia emendamenti e concessioni in aula: -$3B di cassa per spingere i partiti indecisi verso il SÌ.",
                            )
                            .size(10.5)
                            .color(crate::theme::TEXT_MUTED),
                        )
                        .wrap(),
                    );
                    if let Some(alliance) = selected_law.required_alliance() {
                        if alliance_blocked {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Richiede l’appartenenza all’alleanza {alliance}."
                                ))
                                .size(11.0)
                                .color(crate::theme::ACCENT_AMBER),
                            );
                        }
                    }
                    if exclusive_blocked {
                        ui.label(
                            egui::RichText::new(
                                "Incompatibile con una legge già in vigore.",
                            )
                            .size(11.0)
                            .color(crate::theme::ACCENT_AMBER),
                        );
                    }
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(if forecast_ref.will_pass {
                                format!(
                                    "Prevista approvazione ({} Sì vs {} No)",
                                    forecast_ref.yes_seats, forecast_ref.no_seats
                                )
                            } else {
                                format!(
                                    "Rischio bocciatura ({} Sì vs {} No)",
                                    forecast_ref.yes_seats, forecast_ref.no_seats
                                )
                            })
                            .size(12.0)
                            .strong()
                            .color(if forecast_ref.will_pass {
                                crate::theme::VOTE_YES_TEXT
                            } else {
                                crate::theme::VOTE_NO_TEXT
                            }),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if active {
                                let repeal_cp = crate::laws::repeal_cost(selected_law);
                                let can_repeal = government && nation.political_capital >= repeal_cp;
                                let repeal_btn = theme::button_enabled(
                                    ui,
                                    &format!("Abroga (-{repeal_cp:.0} CP)"),
                                    ButtonVariant::Danger,
                                    ButtonSize::Small,
                                    can_repeal,
                                );
                                if repeal_btn.clicked() && can_repeal {
                                    let mut nations = player_nations(economies);
                                    if let Some(player_n) =
                                        nations.iter_mut().find(|n| n.iso_num == player_iso())
                                    {
                                        match crate::laws::repeal_law(
                                            player_n,
                                            government,
                                            selected_law.id,
                                            clock.day,
                                        ) {
                                            Ok((msg, draft)) => {
                                                sfx.play(SfxKind::UiClick);
                                                politics_ui.last_vote = Some(msg.clone());
                                                notice.message = msg;
                                                news.push_draft(&draft);
                                                write_back(economies, &nations);
                                            }
                                            Err(err) => notice.message = err,
                                        }
                                    }
                                }
                            } else {
                                let can_propose = government
                                    && !bill_in_progress
                                    && !exclusive_blocked
                                    && !alliance_blocked
                                    && nation.political_capital >= cost;
                                let days = crate::laws::debate_days(selected_law);
                                let label = if bill_in_progress {
                                    "Iter in corso".to_string()
                                } else {
                                    format!("Avvia Iter ({days}g)")
                                };
                                let propose = theme::button_enabled(
                                    ui,
                                    &label,
                                    ButtonVariant::Primary,
                                    ButtonSize::Small,
                                    can_propose,
                                );
                                let propose = if !can_propose {
                                    propose.on_hover_text(if bill_in_progress {
                                        "Attendi la chiusura dell'iter parlamentare in corso"
                                    } else if !government {
                                        "Solo il Governo può proporre leggi"
                                    } else if exclusive_blocked || alliance_blocked {
                                        "Prerequisiti della legge non soddisfatti"
                                    } else {
                                        "Capitale Politico insufficiente"
                                    })
                                } else {
                                    propose
                                };
                                if propose.clicked() && can_propose {
                                    let mut nations = player_nations(economies);
                                    if let Some(player_n) =
                                        nations.iter_mut().find(|n| n.iso_num == player_iso())
                                    {
                                        match crate::laws::introduce_bill(
                                            player_n,
                                            government,
                                            selected_law.id,
                                            politics_ui.use_concessions,
                                            clock.day,
                                        ) {
                                            Ok((msg, draft)) => {
                                                sfx.play(SfxKind::UiClick);
                                                politics_ui.last_vote = Some(msg.clone());
                                                notice.message = msg;
                                                news.push_draft(&draft);
                                                write_back(economies, &nations);
                                            }
                                            Err(message) => notice.message = message,
                                        }
                                    }
                                }
                            }
                        });
                    });
                });
            if let Some(last_vote) = &politics_ui.last_vote {
                ui.label(
                    egui::RichText::new(last_vote)
                        .size(11.5)
                        .strong()
                        .color(crate::theme::ACCENT_BRASS),
                );
            }
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = egui::vec2(3.0, 4.0);
                if theme::segmented_button(ui, "Tutte", politics_ui.category.is_none(), true)
                    .clicked()
                {
                    politics_ui.category = None;
                }
                for (index, category) in crate::laws::Category::ALL.iter().enumerate() {
                    if theme::segmented_button(
                        ui,
                        category.label(),
                        politics_ui.category == Some(index),
                        true,
                    )
                    .clicked()
                    {
                        politics_ui.category = Some(index);
                    }
                }
            });
            for law in crate::laws::catalog() {
                if let Some(filter) = politics_ui.category {
                    if law.category() != crate::laws::Category::ALL[filter] {
                        continue;
                    }
                }
                let is_active = active_ids.iter().any(|id| id == law.id);
                let is_selected = law.id == selected_law.id;
                let blocked = law
                    .exclusive_with()
                    .iter()
                    .any(|other| active_ids.iter().any(|id| id == other))
                    || law
                        .required_alliance()
                        .is_some_and(|alliance| !nation.has_alliance(alliance));
                let fill = if is_selected {
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 36)
                } else {
                    egui::Color32::from_rgba_unmultiplied(14, 18, 23, 153)
                };
                let stroke = if is_selected {
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 133)
                } else if is_active {
                    egui::Color32::from_rgba_unmultiplied(110, 168, 125, 97)
                } else {
                    egui::Color32::from_rgba_unmultiplied(148, 163, 184, 36)
                };
                egui::Frame::new()
                    .fill(fill)
                    .stroke(egui::Stroke::new(1.0, stroke))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(9, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let text_color = if blocked {
                                crate::theme::TEXT_MUTED
                            } else {
                                crate::theme::TEXT_PRIMARY
                            };
                            let title = ui.add(
                                egui::Label::new(
                                    egui::RichText::new(law.title)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                        .color(if is_selected {
                                            crate::theme::SELECTED_TEXT
                                        } else {
                                            text_color
                                        }),
                                )
                                .sense(egui::Sense::click()),
                            );
                            if title
                                .on_hover_cursor(egui::CursorIcon::PointingHand)
                                .clicked()
                            {
                                politics_ui.selected_law = law.id.to_string();
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if is_active {
                                        ui.label(
                                            egui::RichText::new("ATTIVA")
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 12.0))
                                                .color(crate::theme::ACCENT_EMERALD),
                                        );
                                    } else {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "{:.0} CP",
                                                law.political_cost()
                                            ))
                                            .size(12.5)
                                            .color(crate::theme::TEXT_MUTED),
                                        );
                                    }
                                },
                            );
                        });
                    });
            }
        }
        PoliticsSubTab::Groups => {
            let strikes: Vec<(String, u32)> = nation
                .active_strikes()
                .iter()
                .map(|strike| {
                    (
                        crate::economy::strike_sector_for(strike).to_string(),
                        strike.days_left,
                    )
                })
                .collect();
            if !strikes.is_empty() {
                egui::Frame::new()
                    .fill(crate::theme::DANGER_ROW_BG)
                    .stroke(egui::Stroke::new(
                        1.0,
                        crate::theme::DANGER_ROW_BORDER,
                    ))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.label(
                            egui::RichText::new(format!(
                                "Scioperi Attivi ({})",
                                strikes.len()
                            ))
                            .size(12.0)
                            .strong()
                            .color(crate::theme::TEXT_CRITICAL),
                        );
                        for (sector, days_left) in strikes {
                            ui.label(
                                egui::RichText::new(format!(
                                    "• Settore {sector} — ancora {days_left} giorni (riduce produzione e gettito)"
                                ))
                                .size(11.5)
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                        }
                    });
            }
            for group in &nation.social_groups {
                let meta = crate::economy::social_group_meta(group.id);
                let approval_color = if group.approval >= 55.0 {
                    crate::theme::TEXT_OK
                } else if group.approval >= 38.0 {
                    crate::theme::TEXT_WARN
                } else {
                    crate::theme::TEXT_DANGER
                };
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(10))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(meta.name)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(format!("({}% elettorato)", group.share_pct))
                                    .size(12.5)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!("{:.0}%", group.approval))
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 16.0))
                                            .color(approval_color),
                                    );
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Rischio sciopero: {:.0}%",
                                            group.strike_risk.round()
                                        ))
                                        .size(12.5)
                                        .color(
                                            if group.strike_risk > 50.0 {
                                                crate::theme::VOTE_NO_TEXT
                                            } else {
                                                crate::theme::TEXT_SECONDARY
                                            },
                                        ),
                                    );
                                },
                            );
                        });
                        let width = (ui.available_width() - 2.0).max(1.0);
                        let (bar_rect, _) =
                            ui.allocate_exact_size(egui::vec2(width, 6.0), egui::Sense::hover());
                        ui.painter().rect_filled(
                            bar_rect,
                            egui::CornerRadius::same(3),
                            egui::Color32::from_rgba_unmultiplied(148, 163, 184, 40),
                        );
                        let fraction = group.approval.clamp(2.0, 100.0) / 100.0;
                        let mut fill = bar_rect;
                        fill.set_width(bar_rect.width() * fraction as f32);
                        ui.painter().rect_filled(
                            fill,
                            egui::CornerRadius::same(3),
                            parse_hex_color(meta.color, crate::theme::ACCENT_BRASS),
                        );
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(format!("Priorità: {}", meta.priority_label))
                                    .size(12.5)
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Potere d’acquisto: {:.0}",
                                            group.disposable_income_idx.round()
                                        ))
                                        .size(12.5)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                },
                            );
                        });
                    });
            }
        }
        PoliticsSubTab::Elections => {
            let campaign = world.5.clone();
            let day = clock.day;
            let capital = nation.political_capital;
            // Campaign KPI row (web CampaignPanel: resources).
            ui.columns(3, |columns| {
                let kpis = [
                    (
                        "SLANCIO",
                        format!("{:+.1}", campaign.momentum),
                        if campaign.momentum >= 0.0 {
                            crate::theme::TEXT_OK
                        } else {
                            crate::theme::TEXT_DANGER
                        },
                    ),
                    (
                        "FONDI",
                        format!("${:.1}M", campaign.funds_m),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "CREDIBILITÀ",
                        format!("{:.0}", campaign.credibility),
                        crate::theme::TEXT_PRIMARY,
                    ),
                ];
                for (index, (label, value, color)) in kpis.into_iter().enumerate() {
                    egui::Frame::new()
                        .fill(crate::theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(8))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(&mut columns[index], |ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 11.5))
                                    .color(crate::theme::TEXT_MUTED),
                            );
                            ui.label(
                                egui::RichText::new(value)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 19.0))
                                    .color(color),
                            );
                        });
                }
            });
            ui.add_space(7.0);
            let mut pending_campaign: Option<crate::campaign::CampaignAction> = None;
            let mut pending_snap = false;
            for action in crate::campaign::CampaignAction::ALL {
                let meta = campaign_action_ui(action);
                let art_key = match action {
                    crate::campaign::CampaignAction::PiazzaRally => {
                        crate::artwork::ArtKey::PolRally
                    }
                    crate::campaign::CampaignAction::TvDebate => crate::artwork::ArtKey::PolTv,
                    crate::campaign::CampaignAction::SocialBlitz => {
                        crate::artwork::ArtKey::PolSocial
                    }
                    crate::campaign::CampaignAction::RegionalTour => {
                        crate::artwork::ArtKey::PolRally
                    }
                    crate::campaign::CampaignAction::OpponentDossier => {
                        crate::artwork::ArtKey::PolTv
                    }
                    crate::campaign::CampaignAction::FundraiserConvention => {
                        crate::artwork::ArtKey::PolParliament
                    }
                };
                let ready_day = campaign.cooldowns.get(action.id()).copied().unwrap_or(0);
                let cd_left = ready_day.saturating_sub(day);
                let lack_cp = capital < meta.political_cost;
                let lack_funds = campaign.funds_m < meta.funds_cost_m;
                let enabled = cd_left == 0 && !lack_cp && !lack_funds;
                let is_fundraiser = matches!(
                    action,
                    crate::campaign::CampaignAction::FundraiserConvention
                );
                let button_label = if cd_left > 0 {
                    format!("{cd_left}g")
                } else if is_fundraiser {
                    "Avvia".to_string()
                } else {
                    "Lancia".to_string()
                };
                let variant = if is_fundraiser {
                    ButtonVariant::Emerald
                } else {
                    ButtonVariant::Primary
                };
                let disabled_hint = if cd_left > 0 {
                    format!("Disponibile tra {cd_left} giorni")
                } else if lack_cp {
                    format!("Servono {:.0} CP", meta.political_cost)
                } else if lack_funds {
                    format!("Servono ${:.1}M di fondi", meta.funds_cost_m)
                } else {
                    String::new()
                };
                let cost_line = if meta.political_cost > 0.0 || meta.funds_cost_m > 0.0 {
                    let funds = if meta.funds_cost_m > 0.0 {
                        format!(" · ${:.1}M", meta.funds_cost_m)
                    } else {
                        String::new()
                    };
                    format!(
                        "Costo: {:.0} CP{funds} · Cooldown {}g",
                        meta.political_cost, meta.cooldown_days
                    )
                } else {
                    format!("Ricompensa fondi/CP · Cooldown {}g", meta.cooldown_days)
                };
                egui::Frame::new()
                    .fill(crate::theme::ROW_DARK_BG_DEEP)
                    .stroke(egui::Stroke::new(1.1, crate::theme::BORDER_MEDIUM))
                    .corner_radius(egui::CornerRadius::same(9))
                    .inner_margin(egui::Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            crate::artwork::draw_art_thumbnail(
                                ui,
                                art_key,
                                126.0,
                                74.0,
                                crate::theme::ACCENT_BRASS,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(meta.title)
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 15.5))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let button = theme::button_enabled(
                                                ui,
                                                &button_label,
                                                variant,
                                                ButtonSize::Medium,
                                                enabled,
                                            );
                                            let button = if enabled {
                                                button.on_hover_text(cost_line.clone())
                                            } else {
                                                button.on_hover_text(disabled_hint.clone())
                                            };
                                            if button.clicked() && enabled {
                                                pending_campaign = Some(action);
                                            }
                                        },
                                    );
                                });
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(meta.description)
                                            .size(13.0)
                                            .color(crate::theme::TEXT_SECONDARY),
                                    )
                                    .wrap(),
                                );
                                ui.label(
                                    egui::RichText::new(meta.summary)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.label(
                                    egui::RichText::new(cost_line)
                                        .size(12.0)
                                        .color(crate::theme::TEXT_MUTED),
                                );
                            });
                        });
                    });
                ui.add_space(6.0);
            }
            ui.add_space(2.0);
            if government {
                let days_to_election = nation.next_election_day.saturating_sub(day);
                let can_snap = days_to_election > 95 && capital >= 15.0;
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(200, 174, 116, 20))
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            crate::icons::icon(ui, Icon::Vote, 14.0, crate::theme::ACCENT_BRASS);
                            ui.label(
                                egui::RichText::new("Sciogli le Camere (Elezioni Anticipate)")
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let button = theme::button_enabled(
                                        ui,
                                        "Convoca",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                        can_snap,
                                    );
                                    let button = if can_snap {
                                        button.on_hover_text("Convoca elezioni anticipate tra 90 giorni (15 CP)")
                                    } else if days_to_election <= 95 {
                                        button.on_hover_text("Elezioni già imminenti (≤ 95 giorni)")
                                    } else {
                                        button.on_hover_text("Servono 15 CP")
                                    };
                                    if button.clicked() && can_snap {
                                        pending_snap = true;
                                    }
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(
                                    "Sfrutta i sondaggi favorevoli e convoca il voto tra 90 giorni per consolidare la maggioranza (Costo: 15 CP).",
                                )
                                .size(12.5)
                                .color(crate::theme::TEXT_MUTED_COOL),
                            )
                            .wrap(),
                        );
                    });
            } else {
                egui::Frame::new()
                    .fill(crate::theme::DANGER_ROW_BG)
                    .stroke(egui::Stroke::new(1.0, crate::theme::OPPOSITION_BORDER))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::symmetric(11, 9))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            crate::icons::icon(ui, Icon::Vote, 14.0, crate::theme::ACCENT_BRASS);
                            ui.label(
                                egui::RichText::new(
                                    "Azione Parlamentare: Ostruzionismo, Contro-Manovra & Sfiducia",
                                )
                                .size(12.0)
                                .strong()
                                .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button(
                                        ui,
                                        "Apri Aula →",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        politics_ui.tab = PoliticsSubTab::Situation;
                                    }
                                },
                            );
                        });
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(format!(
                                    "Tutte le mosse d'Aula sono riunite nella scheda Aula. Stato sfiducia: Consenso Gov {:.0}% (<42%), Stabilità {:.0}% (<45%).",
                                    nation.approval_pct, nation.stability_pct
                                ))
                                .size(10.5)
                                .color(crate::theme::TEXT_MUTED_COOL),
                            )
                            .wrap(),
                        );
                    });
            }
            if let Some(action) = pending_campaign {
                notice.message = run_campaign_action(&mut world.5, clock, economies, action);
            }
            if pending_snap {
                notice.message = run_snap_election(&mut world.5, clock, economies);
            }
        }
    }
    opposition_notice(ui, government);
}
