use super::*;

/// Height shared by every element of the top bar, so they sit on one line.
pub(crate) const HUD_ITEM_HEIGHT: f32 = 44.0;

pub(crate) fn career_rank_title(rank: crate::campaign::CareerRank) -> &'static str {
    use crate::campaign::CareerRank;
    match rank {
        CareerRank::Activist => "Attivista",
        CareerRank::Deputy => "Deputato",
        CareerRank::PartyLeader => "Capo Partito",
        CareerRank::OppositionChief => "Capo Opposizione",
        CareerRank::HeadOfGovernment => "Capo del Governo",
        CareerRank::Statesman => "Statista",
    }
}

/// Clickable HUD nation chip: name + role (Governo / Carriera / Opposizione).
pub(crate) fn draw_hud_nation_chip(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    campaign: &CampaignState,
) -> egui::Response {
    let (role, role_color) = if campaign.player_government {
        ("Governo".to_string(), crate::theme::TEXT_MUTED)
    } else if campaign.active {
        (
            format!("Carriera · {}", career_rank_title(campaign.rank)),
            crate::theme::TEXT_MUTED,
        )
    } else {
        ("Opposizione".to_string(), crate::theme::TEXT_MUTED)
    };
    let title_color = crate::theme::TEXT_PRIMARY;
    let name = truncate_galley(ui, &economy.name, 16.0, title_color, 165.0);
    let role_galley = truncate_galley(ui, &role, 12.0, role_color, 165.0);
    let flag = egui::vec2(42.0, 28.0);
    let flag_gap = 12.0;
    let text_w = name.size().x.max(role_galley.size().x);
    let (rect, response) = ui.allocate_exact_size(
        egui::vec2(flag.x + flag_gap + text_w, HUD_ITEM_HEIGHT),
        egui::Sense::click(),
    );
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.rect_filled(
            rect.expand2(egui::vec2(8.0, 0.0)),
            egui::CornerRadius::same(crate::theme::RADIUS_SM),
            crate::theme::BG_CARD_HOVER,
        );
    }
    let flag_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left(), rect.center().y - flag.y * 0.5),
        flag,
    );
    crate::flags::paint_flag(painter, flag_rect, &economy.iso_num);
    let text_x = flag_rect.right() + flag_gap;
    let text_top = rect.center().y - (name.size().y + role_galley.size().y) * 0.5;
    let role_y = text_top + name.size().y;
    painter.galley(egui::pos2(text_x, text_top), name, title_color);
    painter.galley(egui::pos2(text_x, role_y), role_galley, role_color);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text("Centra la mappa sulla tua nazione")
}

/// Nearest upcoming institutional deadline surfaced in the top HUD (#135).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct HudDeadline {
    pub(crate) label: &'static str,
    pub(crate) detail: String,
    pub(crate) days_left: u32,
    pub(crate) tab: UiTab,
    pub(crate) politics_sub_tab: Option<PoliticsSubTab>,
    pub(crate) urgent: bool,
    /// Longer explanation for the tooltip.
    pub(crate) hint: Option<String>,
}

/// Tab where the player can act on a crisis alert (#195).
pub(crate) fn alert_tab(alert: &crate::events::CrisisAlert) -> UiTab {
    match alert.category() {
        "energy" => UiTab::Energy,
        "economy" => UiTab::Economy,
        _ => UiTab::Politics,
    }
}

impl HudDeadline {
    /// Name and time left without the caption, for a crowded bar.
    fn short(&self) -> (&str, String) {
        // The default alert has no countdown: its figures are what matters.
        if self.days_left == 0 && self.hint.is_some() {
            return (self.label, self.detail.clone());
        }
        let name = self
            .detail
            .split_once(" · ")
            .map_or(self.label, |(name, _)| name);
        (name, format!("{}g", self.days_left))
    }
}

/// How tightly the figures of the bar are packed. The date starts right after them,
/// so the row takes the first of these that fits instead of running over it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct HudFit {
    pub(crate) gap: f32,
    /// Two deadlines share one place, a line each.
    stacked: bool,
    /// How many of [`HUD_EXTRAS_FIRST_OUT`] lose their secondary figure, which stays
    /// in the popover.
    pub(crate) dropped: usize,
}

/// The monthly balance is the last to go.
const HUD_EXTRAS_FIRST_OUT: [HudKpi; 5] = [
    HudKpi::PoliticalCapital,
    HudKpi::Energy,
    HudKpi::Gdp,
    HudKpi::DebtSpread,
    HudKpi::Treasury,
];

impl HudFit {
    pub(crate) fn shows_extra(self, kpi: HudKpi) -> bool {
        !HUD_EXTRAS_FIRST_OUT[..self.dropped].contains(&kpi)
    }
}

/// From the roomiest to the tightest.
fn hud_fits() -> impl Iterator<Item = HudFit> {
    let fit = |gap, stacked, dropped| HudFit {
        gap,
        stacked,
        dropped,
    };
    [fit(20.0, false, 0), fit(12.0, false, 0)]
        .into_iter()
        .chain((0..=HUD_EXTRAS_FIRST_OUT.len()).map(move |dropped| fit(12.0, true, dropped)))
}

fn hud_text(
    ui: &egui::Ui,
    text: &str,
    size: f32,
    color: egui::Color32,
) -> std::sync::Arc<egui::Galley> {
    let font = crate::theme::font_ui_regular(ui.ctx(), size);
    ui.painter().layout_no_wrap(text.to_string(), font, color)
}

fn deadlines_width(ui: &egui::Ui, deadlines: &[&HudDeadline], fit: HudFit) -> f32 {
    let width = |text: &str, size: f32| hud_text(ui, text, size, egui::Color32::WHITE).size().x;
    if !fit.stacked {
        return deadlines
            .iter()
            .map(|d| fit.gap + width(d.label, 12.0).max(width(&d.detail, 15.0)))
            .sum();
    }
    let widest = deadlines
        .iter()
        .map(|d| {
            let (name, left) = d.short();
            if deadlines.len() == 1 {
                width(name, 12.0).max(width(&left, 15.0))
            } else {
                width(&format!("{name} {left}"), 13.0)
            }
        })
        .fold(0.0, f32::max);
    fit.gap + widest
}

pub(crate) fn hud_fit(
    ui: &egui::Ui,
    economy: &NationEconomy,
    deadlines: &[&HudDeadline],
) -> HudFit {
    let room = ui.available_width();
    hud_fits()
        .find(|fit| {
            let figures: f32 = HudKpi::ALL
                .iter()
                .map(|kpi| hud_kpi_width(ui, *kpi, economy, fit.shows_extra(*kpi)) + fit.gap)
                .sum();
            figures - fit.gap + deadlines_width(ui, deadlines, *fit) <= room
        })
        .or_else(|| hud_fits().last())
        .expect("at least one fit")
}

fn hud_kpi_width(ui: &egui::Ui, kpi: HudKpi, economy: &NationEconomy, extras: bool) -> f32 {
    let width = |text: &str, size: f32| hud_text(ui, text, size, egui::Color32::WHITE).size().x;
    let (main, extra) = hud_kpi_content(kpi, economy);
    let extra = extra
        .filter(|_| extras)
        .map_or(0.0, |(text, _)| HUD_EXTRA_GAP + width(&text, 13.0));
    (width(&main, 18.0) + extra).max(width(kpi.label(), 12.0) + 4.0 + HUD_HELP_SIDE)
}

const HUD_EXTRA_GAP: f32 = 6.0;
const HUD_HELP_SIDE: f32 = 16.0;

/// Draws the deadlines and returns the one that was clicked.
pub(crate) fn draw_hud_deadlines(
    ui: &mut egui::Ui,
    deadlines: &[&HudDeadline],
    fit: HudFit,
) -> Option<HudDeadline> {
    let mut clicked = None;
    if !fit.stacked || deadlines.len() < 2 {
        for deadline in deadlines {
            let (name, left) = deadline.short();
            let (label, value) = if fit.stacked {
                (name, left)
            } else {
                (deadline.label, deadline.detail.clone())
            };
            if draw_hud_deadline_chip(ui, deadline, label, &value).clicked() {
                clicked = Some((*deadline).clone());
            }
        }
        return clicked;
    }
    let width = deadlines_width(ui, deadlines, fit) - fit.gap;
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(width, HUD_ITEM_HEIGHT), egui::Sense::hover());
    let height = rect.height() / deadlines.len() as f32;
    for (index, deadline) in deadlines.iter().enumerate() {
        let line = egui::Rect::from_min_size(
            rect.min + egui::vec2(0.0, height * index as f32),
            egui::vec2(width, height),
        );
        let (name, left) = deadline.short();
        let response = ui
            .interact(
                line,
                ui.id().with(("hud_deadline", index)),
                egui::Sense::click(),
            )
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .on_hover_text(format!("{}: {}", deadline.label, deadline.detail));
        let color = if response.hovered() || response.has_focus() {
            crate::theme::ACCENT_BRASS
        } else if deadline.urgent {
            crate::theme::TEXT_WARN
        } else {
            crate::theme::TEXT_PRIMARY
        };
        let text = hud_text(ui, &format!("{name} {left}"), 13.0, color);
        let y = line.center().y - text.size().y * 0.5;
        ui.painter().galley(egui::pos2(line.left(), y), text, color);
        if response.clicked() {
            clicked = Some((*deadline).clone());
        }
    }
    clicked
}

/// Time left to dictate a treaty. It has its own chip: a nearer deadline must not
/// hide it (#201).
pub(crate) fn treaty_hud_deadline(
    day: u32,
    player: &str,
    wars: &ActiveWars,
    government: bool,
) -> Option<HudDeadline> {
    let left = wars
        .fronts
        .iter()
        .filter(|war| war.is_capitulated() && war.winner == player)
        .map(|war| crate::war::treaty_days_left(war, government, day))
        .min()?;
    Some(HudDeadline {
        label: "Trattato",
        detail: format!("{left} giorni"),
        days_left: left,
        tab: UiTab::War,
        politics_sub_tab: None,
        urgent: left <= 10,
        hint: None,
    })
}

/// Computes the nearest upcoming deadline across active bill vote, crisis alert,
/// next election, and active legislature promises (#135).
pub(crate) fn next_hud_deadline(
    day: u32,
    economy: &NationEconomy,
    events: &EventState,
    mandate: &MandateState,
    wars: &ActiveWars,
    government: bool,
) -> Option<HudDeadline> {
    // A default ahead hides every other deadline until the treasury recovers (#195).
    if government {
        if let Some((floor, _)) = crate::mandate::default_risk(economy) {
            return Some(HudDeadline {
                label: "Rischio default",
                detail: format!(
                    "{} / {}",
                    format_billions(economy.treasury_b),
                    format_billions(floor)
                ),
                days_left: 0,
                tab: UiTab::Economy,
                politics_sub_tab: None,
                urgent: true,
                hint: crate::mandate::default_risk_text(economy, day),
            });
        }
    }
    let mut best: Option<HudDeadline> = None;
    let mut consider = |candidate: HudDeadline| {
        if best
            .as_ref()
            .is_none_or(|curr| candidate.days_left < curr.days_left)
        {
            best = Some(candidate);
        }
    };
    if let Some(bill) = &economy.active_bill {
        consider(HudDeadline {
            label: "Prossima scadenza",
            detail: format!("Voto legge · {}g", bill.days_left),
            days_left: bill.days_left,
            tab: UiTab::Politics,
            politics_sub_tab: Some(PoliticsSubTab::Laws),
            urgent: bill.days_left <= 7,
            hint: None,
        });
    }
    if crate::initiative::open_ultimatum(wars, &economy.iso_num).is_some() {
        let left = crate::initiative::ultimatum_days_left(day);
        consider(HudDeadline {
            label: "Prossima scadenza",
            detail: format!("Ultimatum · {left}g"),
            days_left: left,
            tab: UiTab::State,
            politics_sub_tab: None,
            urgent: true,
            hint: None,
        });
    }
    if let Some(alert) = events.alerts.first() {
        let left = alert.deadline.saturating_sub(day);
        consider(HudDeadline {
            label: "Allerta crisi",
            detail: format!("Scatta tra {left}g"),
            days_left: left,
            tab: alert_tab(alert),
            politics_sub_tab: None,
            urgent: left <= 10,
            hint: alert
                .brief(economy, day)
                .map(|(title, text)| format!("{title}. {text}")),
        });
    }
    if economy.next_election_day >= day {
        let left = economy.next_election_day.saturating_sub(day);
        consider(HudDeadline {
            label: "Prossima scadenza",
            detail: format!("Elezioni · {left}g"),
            days_left: left,
            tab: UiTab::Politics,
            politics_sub_tab: Some(PoliticsSubTab::Elections),
            urgent: left <= 30,
            hint: None,
        });
    }
    if let Some(left) = mandate
        .promises
        .iter()
        .filter(|p| p.status == crate::mandate::PromiseStatus::Active && p.deadline_day >= day)
        .map(|p| p.deadline_day.saturating_sub(day))
        .min()
    {
        consider(HudDeadline {
            label: "Prossima scadenza",
            detail: format!("Promessa · {left}g"),
            days_left: left,
            tab: UiTab::State,
            politics_sub_tab: None,
            urgent: left <= 30,
            hint: None,
        });
    }
    best
}

/// Clickable next-deadline indicator in the top HUD bar (#135).
fn draw_hud_deadline_chip(
    ui: &mut egui::Ui,
    deadline: &HudDeadline,
    label: &str,
    value: &str,
) -> egui::Response {
    let value_color = if deadline.urgent {
        crate::theme::TEXT_WARN
    } else {
        crate::theme::TEXT_PRIMARY
    };
    let label = hud_text(ui, label, 12.0, crate::theme::TEXT_MUTED);
    let value = hud_text(ui, value, 15.0, value_color);
    let width = label.size().x.max(value.size().x);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, HUD_ITEM_HEIGHT), egui::Sense::click());
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        painter.rect_filled(
            rect.expand2(egui::vec2(8.0, 0.0)),
            egui::CornerRadius::same(crate::theme::RADIUS_SM),
            crate::theme::BG_CARD_HOVER,
        );
    }
    let top = rect.center().y - (label.size().y + value.size().y) * 0.5;
    let value_y = top + label.size().y;
    painter.galley(
        egui::pos2(rect.left(), top),
        label,
        crate::theme::TEXT_MUTED,
    );
    painter.galley(egui::pos2(rect.left(), value_y), value, value_color);
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .on_hover_text(match &deadline.hint {
            Some(hint) => format!("{hint}\nClic per aprire la scheda"),
            None => format!("{} — clic per aprire la scheda", deadline.detail),
        })
}

/// HUD KPI chip content (main value + optional coloured sub-value with units and trends, #135).
pub(crate) fn hud_kpi_content(
    kpi: HudKpi,
    economy: &NationEconomy,
) -> (String, Option<(String, egui::Color32)>) {
    match kpi {
        HudKpi::Gdp => {
            let growth = economy.gdp_growth_pct;
            let growth_text = format!("{}{:.1}%", if growth >= 0.0 { "+" } else { "" }, growth);
            let growth_color = if growth >= 0.0 {
                crate::theme::TEXT_OK
            } else {
                crate::theme::TEXT_DANGER
            };
            (
                format_billions(economy.gdp_b),
                Some((growth_text, growth_color)),
            )
        }
        HudKpi::Treasury => {
            let bal = economy.monthly_balance_b;
            let bal_color = if bal >= 0.0 {
                crate::theme::TEXT_OK
            } else {
                crate::theme::TEXT_DANGER
            };
            (
                format_billions(economy.treasury_b),
                Some((format!("{}/m", format_signed_billions(bal)), bal_color)),
            )
        }
        HudKpi::DebtSpread => {
            let spread_color = if economy.spread_bps > 220.0 {
                crate::theme::TEXT_DANGER
            } else if economy.spread_bps > 150.0 {
                crate::theme::TEXT_WARN
            } else {
                crate::theme::TEXT_SECONDARY
            };
            (
                format!("{:.0}%", economy.debt_to_gdp_pct),
                Some((
                    format!("{:.0} pb", economy.spread_bps.round()),
                    spread_color,
                )),
            )
        }
        HudKpi::PoliticalCapital => {
            let committed = crate::laws::committed_bill_cp(economy);
            let extra = if committed > 0.0 {
                Some((format!("-{committed:.0} imp."), crate::theme::TEXT_WARN))
            } else {
                Some(("/100".to_string(), crate::theme::TEXT_MUTED))
            };
            (
                format!("{:.0} CP", economy.political_capital.floor()),
                extra,
            )
        }
        HudKpi::Energy => {
            let margin = economy.energy_available_gw() - economy.energy_demand_gw();
            let margin_color = if economy.energy_reserve_ratio >= 1.0 {
                crate::theme::TEXT_SECONDARY
            } else {
                crate::theme::TEXT_DANGER
            };
            (
                format!("{:.0}%", (economy.energy_reserve_ratio * 100.0).round()),
                Some((format!("{margin:+.1} GW"), margin_color)),
            )
        }
        HudKpi::Approval => (format!("{:.0}%", economy.approval_pct.round()), None),
    }
}

/// The figure itself carries the state: only values that need attention are
/// coloured, everything else stays in the primary text colour.
pub(crate) fn hud_value_color(state: HudChipState) -> egui::Color32 {
    match state {
        HudChipState::Neutral | HudChipState::Ok => crate::theme::TEXT_PRIMARY,
        HudChipState::Warn => crate::theme::TEXT_WARN,
        HudChipState::Danger => crate::theme::TEXT_DANGER,
    }
}

/// Clickable HUD figure: muted label over the value, no box. The `?` guide
/// link appears next to the label while the figure is hovered or its guide is
/// open. Returns `(chip_response, help_clicked)`.
pub(crate) fn draw_hud_kpi_chip(
    ui: &mut egui::Ui,
    kpi: HudKpi,
    economy: &NationEconomy,
    inspected: bool,
    guide_open: bool,
    extras: bool,
) -> (egui::Response, bool) {
    let (main, extra) = hud_kpi_content(kpi, economy);
    let extra = extra.filter(|_| extras);
    let value_color = hud_value_color(hud_chip_state(kpi, economy));
    let layout = |text: String, size: f32, color: egui::Color32| {
        let font = crate::theme::font_ui_regular(ui.ctx(), size);
        ui.painter().layout_no_wrap(text, font, color)
    };
    let label = layout(kpi.label().to_string(), 12.0, crate::theme::TEXT_MUTED);
    let value = layout(main, 18.0, value_color);
    let extra = extra.map(|(text, color)| (layout(text, 13.0, color), color));
    let (extra_gap, help_side) = (HUD_EXTRA_GAP, HUD_HELP_SIDE);
    let width = hud_kpi_width(ui, kpi, economy, extras);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, HUD_ITEM_HEIGHT), egui::Sense::click());

    let top = rect.center().y - (label.size().y + value.size().y) * 0.5;
    let help_rect = egui::Rect::from_center_size(
        egui::pos2(
            rect.left() + label.size().x + 4.0 + help_side * 0.5,
            top + label.size().y * 0.5,
        ),
        egui::vec2(help_side, help_side),
    );
    let help = ui
        .interact(
            help_rect.expand(3.0),
            ui.id().with(("hud_kpi_help", kpi.label())),
            egui::Sense::click(),
        )
        .on_hover_cursor(egui::CursorIcon::Help)
        .on_hover_text(format!("Cos'è {}? Apri la guida", kpi.label()));

    let hot = response.hovered() || response.has_focus() || help.hovered();
    let painter = ui.painter();
    if hot || inspected || guide_open {
        painter.rect_filled(
            rect.expand2(egui::vec2(8.0, 0.0)),
            egui::CornerRadius::same(crate::theme::RADIUS_SM),
            crate::theme::BG_CARD_HOVER,
        );
        painter.text(
            help_rect.center(),
            egui::Align2::CENTER_CENTER,
            "?",
            crate::theme::font_ui_regular(ui.ctx(), 12.0),
            if help.hovered() || guide_open {
                crate::theme::ACCENT_BRASS
            } else {
                crate::theme::TEXT_MUTED
            },
        );
    }
    let value_y = top + label.size().y;
    let value_size = value.size();
    painter.galley(
        egui::pos2(rect.left(), top),
        label,
        crate::theme::TEXT_MUTED,
    );
    painter.galley(egui::pos2(rect.left(), value_y), value, value_color);
    if let Some((extra, color)) = extra {
        // Shared baseline: the smaller figure sits on the foot of the value.
        let extra_y = value_y + value_size.y - extra.size().y - 2.0;
        painter.galley(
            egui::pos2(rect.left() + value_size.x + extra_gap, extra_y),
            extra,
            color,
        );
    }
    (
        response.on_hover_cursor(egui::CursorIcon::PointingHand),
        help.clicked(),
    )
}

/// Interactive beginner guide popover opened by clicking `?` on a top HUD KPI.
/// Returns `true` when the user closes it.
pub(crate) fn draw_hud_kpi_guide_card(
    ctx: &egui::Context,
    kpi: HudKpi,
    anchor: egui::Rect,
    screen: egui::Rect,
) -> (egui::Rect, bool) {
    const WIDTH: f32 = 360.0;
    let (title, body, tip) = kpi.beginner_guide();
    let x = (anchor.center().x - WIDTH * 0.5).clamp(
        screen.left() + 10.0,
        (screen.right() - 10.0 - WIDTH).max(screen.left() + 10.0),
    );
    let y = anchor.bottom() + 8.0;
    let mut close = false;
    let resp = egui::Area::new(egui::Id::new("hud-kpi-guide-card"))
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(x, y))
        .default_width(WIDTH)
        .show(ctx, |ui| {
            crate::theme::popover_frame().show(ui, |ui| {
                ui.set_width(WIDTH - 32.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(title)
                            .font(crate::theme::font_ui_regular(ui.ctx(), 14.0))
                            .color(crate::theme::TEXT_PRIMARY),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if crate::theme::icon_button(
                            ui,
                            Icon::Close,
                            ButtonVariant::Ghost,
                            ButtonSize::Small,
                            Some("Chiudi guida"),
                        )
                        .clicked()
                        {
                            close = true;
                        }
                    });
                });
                ui.add_space(6.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(body)
                            .size(14.0)
                            .color(crate::theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
                ui.add_space(8.0);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(tip)
                            .size(13.0)
                            .color(crate::theme::TEXT_SECONDARY),
                    )
                    .wrap(),
                );
            });
        });
    (resp.response.rect, close)
}

/// HUD date and hour, two aligned lines like the figures on the left:
/// `01 Gen 2026` over `08:00`, or over `08:00 · In pausa` in amber.
pub(crate) fn draw_hud_date_box(
    ui: &mut egui::Ui,
    day: u32,
    hour: u8,
    speed: GameSpeed,
) -> egui::Response {
    let paused = speed == GameSpeed::Paused;
    let hour_text = format!("{:02}:00", hour.min(23));
    let (line, line_color) = if paused {
        (format!("{hour_text} · In pausa"), crate::theme::TEXT_WARN)
    } else {
        (hour_text.clone(), crate::theme::TEXT_MUTED)
    };
    let date = ui.painter().layout_no_wrap(
        format_sim_date(day),
        crate::theme::font_ui_regular(ui.ctx(), 16.0),
        crate::theme::TEXT_PRIMARY,
    );
    let status = ui.painter().layout_no_wrap(
        line,
        crate::theme::font_ui_regular(ui.ctx(), 12.0),
        line_color,
    );
    // Fixed width: the controls next to it must not jump when time runs.
    let width = date.size().x.max(status.size().x).max(108.0);
    let (rect, response) =
        ui.allocate_exact_size(egui::vec2(width, HUD_ITEM_HEIGHT), egui::Sense::hover());
    let top = rect.center().y - (date.size().y + status.size().y) * 0.5;
    let status_pos = egui::pos2(rect.right() - status.size().x, top + date.size().y);
    ui.painter().galley(
        egui::pos2(rect.right() - date.size().x, top),
        date,
        crate::theme::TEXT_PRIMARY,
    );
    ui.painter().galley(status_pos, status, line_color);
    response.on_hover_text(if paused {
        format!("Simulazione in pausa alle {hour_text}: premi Play o Spazio per riprendere")
    } else {
        format!(
            "Velocità {} attiva · ore {hour_text} (24 ore = 1 giorno)",
            speed.label()
        )
    })
}

/// HUD speed cluster: pause/play button, +1g step, and 0.5x–8x labels. The running (or
/// preselected) speed is one surface step up, Play is the brass action.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_speed_controls(
    ui: &mut egui::Ui,
    time_speed: &mut ClockSpeed,
    phase: PlayPhase,
    clock: &mut GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    overlay: &mut UiOverlayState,
    sfx: &mut SfxRequests,
    show_quarterly_briefing: bool,
) {
    let paused = time_speed.speed == GameSpeed::Paused;
    let blocked = phase != PlayPhase::Running || time_blocked(overlay, world);
    ui.scope(|ui| {
        // The HUD right slot is laid out right-to-left and centred: children
        // added first end up on the right.
        ui.spacing_mut().item_spacing = egui::vec2(2.0, 0.0);
        for candidate in GameSpeed::ALL
            .into_iter()
            .filter(|candidate| *candidate != GameSpeed::Paused)
            .rev()
        {
            let label = candidate.label();
            let digit_hint = match candidate {
                GameSpeed::X0_5 => "0",
                GameSpeed::X1 => "1",
                GameSpeed::X2 => "2",
                GameSpeed::X4 => "3",
                GameSpeed::X8 => "4",
                GameSpeed::Paused => "",
            };
            let preselected = paused && overlay.pause_last_running_speed == candidate;
            let active = !paused && time_speed.speed == candidate;
            let tooltip = if paused {
                format!(
                    "Preseleziona velocità {label} (tasto {digit_hint} · resta in pausa finché non premi Play o Spazio)"
                )
            } else {
                format!("Velocità {label} (tasto {digit_hint})")
            };
            if theme::segmented_button(ui, label, active || preselected, true)
                .on_hover_text(tooltip)
                .clicked()
            {
                overlay.select_speed(time_speed, candidate, sfx);
            }
        }
        if theme::button_enabled(
            ui,
            "+1g",
            ButtonVariant::Ghost,
            ButtonSize::Small,
            !blocked,
        )
        .on_hover_text(if blocked {
            "Avanzamento bloccato da modale o decisione in corso"
        } else {
            "Avanza manualmente di un giorno"
        })
        .clicked()
            && !blocked
        {
            advance_one_day(clock, world, economies, news, show_quarterly_briefing);
        }
        let (glyph, variant, tooltip) = if paused {
            (
                Icon::Play,
                ButtonVariant::Primary,
                "Riprendi simulazione (Spazio)",
            )
        } else {
            (
                Icon::Pause,
                ButtonVariant::Ghost,
                "Metti in pausa (Spazio)",
            )
        };
        let pause_clicked =
            theme::icon_button(ui, glyph, variant, ButtonSize::Medium, Some(tooltip)).clicked();
        if pause_clicked {
            overlay.toggle_pause(time_speed, sfx);
        }
    });
}

pub(crate) fn kpi_tone_color(tone: KpiTone) -> egui::Color32 {
    match tone {
        KpiTone::Positive => crate::theme::TEXT_OK,
        KpiTone::Negative => crate::theme::TEXT_DANGER,
        KpiTone::Neutral => crate::theme::TEXT_WARN,
    }
}

/// Hover/focus breakdown popover (web `.hud-kpi-popover`): dark surface, brass
/// border, title/summary header, subtitle, factor rows with tone deltas, foot.
pub(crate) fn draw_hud_kpi_popover(
    ctx: &egui::Context,
    anchor: egui::Rect,
    breakdown: &KpiBreakdown,
    screen: egui::Rect,
) -> egui::Rect {
    const WIDTH: f32 = 316.0;
    let x = (anchor.center().x - WIDTH * 0.5).clamp(
        screen.left() + 8.0,
        (screen.right() - 8.0 - WIDTH).max(screen.left() + 8.0),
    );
    let y = anchor.bottom() + 7.0;
    let title_color = crate::theme::TEXT_PRIMARY;
    let subtitle_color = crate::theme::TEXT_MUTED;
    let label_color = crate::theme::TEXT_SECONDARY;
    let foot_color = crate::theme::TEXT_MUTED;
    let response = egui::Area::new(egui::Id::new("hud-kpi-popover"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .sense(egui::Sense::empty())
        .fixed_pos(egui::pos2(x, y))
        .default_width(WIDTH)
        .show(ctx, |ui| {
            crate::theme::popover_frame().show(ui, |ui| {
                let inner_w = WIDTH - 32.0;
                ui.set_width(inner_w);
                let summary_galley = ui.painter().layout_no_wrap(
                    breakdown.summary_value.clone(),
                    crate::theme::font_ui_regular(ui.ctx(), 14.0),
                    crate::theme::TEXT_PRIMARY,
                );
                let title_max = (inner_w - summary_galley.size().x - 8.0).max(40.0);
                let title_galley =
                    truncate_galley(ui, &breakdown.title, 14.0, title_color, title_max);
                let head_h = title_galley.size().y.max(summary_galley.size().y);
                let (head_rect, head_resp) =
                    ui.allocate_exact_size(egui::vec2(inner_w, head_h), egui::Sense::hover());
                let painter = ui.painter();
                painter.galley(
                    egui::pos2(head_rect.left(), head_rect.top()),
                    title_galley,
                    title_color,
                );
                painter.galley(
                    egui::pos2(
                        head_rect.right() - summary_galley.size().x,
                        head_rect.top() + (head_h - summary_galley.size().y) * 0.5,
                    ),
                    summary_galley,
                    crate::theme::TEXT_PRIMARY,
                );
                head_resp
                    .on_hover_text(format!("{} — {}", breakdown.title, breakdown.summary_value));
                if !breakdown.subtitle.is_empty() {
                    ui.add_space(3.0);
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(&breakdown.subtitle)
                                .size(12.0)
                                .color(subtitle_color),
                        )
                        .wrap(),
                    );
                }
                ui.add_space(5.0);
                let (sep_rect, _) =
                    ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    sep_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 46),
                );
                ui.add_space(6.0);
                for (index, factor) in breakdown.factors.iter().enumerate() {
                    let row_w = ui.available_width();
                    let delta_galley = ui.painter().layout_no_wrap(
                        factor.formatted.clone(),
                        crate::theme::font_ui_regular(ui.ctx(), 13.0),
                        kpi_tone_color(factor.tone),
                    );
                    let label_max = (row_w - delta_galley.size().x - 8.0).max(60.0);
                    let label_galley = ui.painter().layout(
                        factor.label.clone(),
                        crate::theme::font_ui_regular(ctx, 13.0),
                        label_color,
                        label_max,
                    );
                    let row_h = label_galley.size().y.max(delta_galley.size().y);
                    let (row_rect, _) =
                        ui.allocate_exact_size(egui::vec2(row_w, row_h), egui::Sense::hover());
                    let painter = ui.painter();
                    painter.galley(
                        egui::pos2(row_rect.left(), row_rect.top()),
                        label_galley,
                        label_color,
                    );
                    painter.galley(
                        egui::pos2(
                            row_rect.right() - delta_galley.size().x,
                            row_rect.top() + (row_h - delta_galley.size().y) * 0.5,
                        ),
                        delta_galley,
                        kpi_tone_color(factor.tone),
                    );
                    if index + 1 < breakdown.factors.len() {
                        ui.add_space(5.0);
                    }
                }
                ui.add_space(6.0);
                let (sep2_rect, _) =
                    ui.allocate_exact_size(egui::vec2(inner_w, 1.0), egui::Sense::hover());
                ui.painter().rect_filled(
                    sep2_rect,
                    0.0,
                    egui::Color32::from_rgba_unmultiplied(154, 165, 177, 36),
                );
                ui.add_space(5.0);
                let foot_galley = ui.painter().layout_no_wrap(
                    "Clic per aprire la scheda, ? per la guida".to_string(),
                    crate::theme::font_ui_regular(ctx, 12.0),
                    foot_color,
                );
                let (foot_rect, _) = ui.allocate_exact_size(
                    egui::vec2(inner_w, foot_galley.size().y),
                    egui::Sense::hover(),
                );
                ui.painter().galley(
                    egui::pos2(foot_rect.right() - foot_galley.size().x, foot_rect.top()),
                    foot_galley,
                    foot_color,
                );
            });
        });
    response.response.rect
}
