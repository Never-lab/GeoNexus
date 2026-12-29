use super::*;

pub(crate) fn parse_hex_color(value: &str, fallback: egui::Color32) -> egui::Color32 {
    let hex = value.strip_prefix('#').unwrap_or(value);
    if hex.len() != 6 {
        return fallback;
    }
    let parse = |range: std::ops::Range<usize>| -> Option<u8> {
        u8::from_str_radix(hex.get(range)?, 16).ok()
    };
    let (Some(r), Some(g), Some(b)) = (parse(0..2), parse(2..4), parse(4..6)) else {
        return fallback;
    };
    egui::Color32::from_rgb(r, g, b)
}

/// High-definition studio portrait with zero-duplicate cached roster
/// resolution, Lanczos-2 mip-matched texture scaling (zero bilinear grain),
/// rounded studio frame, and brass/steel rim.
pub(crate) fn draw_politician_portrait_in_roster(
    ui: &mut egui::Ui,
    person: &crate::cabinet::Politician,
    roster: &[crate::cabinet::Politician],
    iso_num: Option<&str>,
    size: f32,
) {
    let resolved =
        crate::portraits::resolve_portrait_in_roster_cached(ui.ctx(), person, roster, iso_num);
    if let Some(texture) = crate::portraits::texture_for_size(ui.ctx(), resolved.key, size) {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
        let corner = egui::CornerRadius::same((size * 0.10).round().clamp(4.0, 14.0) as u8);
        let uv = if resolved.mirror {
            egui::Rect::from_min_max(egui::pos2(1.0, 0.0), egui::pos2(0.0, 1.0))
        } else {
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0))
        };
        let image = egui::Image::new((texture.id(), egui::vec2(size, size)))
            .uv(uv)
            .corner_radius(corner)
            .fit_to_exact_size(egui::vec2(size, size));
        let _ = ui.put(rect, image);
        let rim = if person.ministry == Some(Ministry::HeadOfGovernment) {
            crate::theme::ACCENT_BRASS
        } else if person.in_scandal {
            crate::theme::ACCENT_CRIMSON
        } else {
            crate::theme::BORDER_MEDIUM
        };
        ui.painter().rect_stroke(
            rect,
            corner,
            egui::Stroke::new(1.5, rim),
            egui::StrokeKind::Inside,
        );
        return;
    }
    draw_politician_portrait_procedural(ui, person, size);
}

/// Convenience wrapper when no full nation roster is available.
#[allow(dead_code)]
pub(crate) fn draw_politician_portrait(
    ui: &mut egui::Ui,
    person: &crate::cabinet::Politician,
    size: f32,
) {
    draw_politician_portrait_in_roster(ui, person, &[], None, size);
}

/// Deterministic procedural portrait painted from `PortraitSpec` (web
/// `PoliticianPortrait` colors/glasses/beard/hair style/age lines).
pub(crate) fn draw_politician_portrait_procedural(
    ui: &mut egui::Ui,
    person: &crate::cabinet::Politician,
    size: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let w = rect.width();
    let h = rect.height();
    let left = rect.left();
    let top = rect.top();
    let cx = rect.center().x;
    let spec = &person.portrait;
    let bg = parse_hex_color(&spec.bg_tone, egui::Color32::from_rgb(27, 42, 65));
    let skin = parse_hex_color(&spec.skin_tone, egui::Color32::from_rgb(236, 192, 159));
    let hair = parse_hex_color(&spec.hair_color, egui::Color32::from_rgb(42, 31, 27));
    let suit = parse_hex_color(&spec.suit_color, egui::Color32::from_rgb(30, 41, 59));
    let tie = parse_hex_color(&spec.tie_color, egui::Color32::from_rgb(29, 78, 216));
    let corner = egui::CornerRadius::same((w * 0.10).round().clamp(2.0, 14.0) as u8);
    painter.rect_filled(rect, corner, bg);
    // Neck and suit shoulders.
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(cx - w * 0.075, top + h * 0.52),
            egui::pos2(cx + w * 0.075, top + h * 0.70),
        ),
        egui::CornerRadius::same(2),
        skin,
    );
    let shoulder_y = top + h * 0.70;
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(left + w * 0.03, top + h),
            egui::pos2(left + w * 0.17, shoulder_y),
            egui::pos2(left + w * 0.36, top + h * 0.62),
            egui::pos2(left + w * 0.64, top + h * 0.62),
            egui::pos2(left + w * 0.83, shoulder_y),
            egui::pos2(left + w * 0.97, top + h),
        ],
        suit,
        egui::Stroke::NONE,
    ));
    // Shirt collar and tie.
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(cx - w * 0.115, top + h * 0.63),
            egui::pos2(cx + w * 0.115, top + h * 0.63),
            egui::pos2(cx + w * 0.04, top + h),
            egui::pos2(cx - w * 0.04, top + h),
        ],
        egui::Color32::from_rgb(236, 231, 218),
        egui::Stroke::NONE,
    ));
    painter.add(egui::Shape::convex_polygon(
        vec![
            egui::pos2(cx - w * 0.025, top + h * 0.68),
            egui::pos2(cx + w * 0.025, top + h * 0.68),
            egui::pos2(cx + w * 0.045, top + h * 0.95),
            egui::pos2(cx, top + h),
            egui::pos2(cx - w * 0.045, top + h * 0.95),
        ],
        tie,
        egui::Stroke::NONE,
    ));
    // Ears and head.
    painter.circle_filled(egui::pos2(cx - w * 0.235, top + h * 0.43), w * 0.052, skin);
    painter.circle_filled(egui::pos2(cx + w * 0.235, top + h * 0.43), w * 0.052, skin);
    painter.circle_filled(egui::pos2(cx, top + h * 0.42), w * 0.235, skin);
    // Hair variants.
    let ellipse = |center: egui::Pos2, rx: f32, ry: f32, fill: egui::Color32| {
        egui::Shape::ellipse_filled(center, egui::vec2(rx, ry), fill)
    };
    match spec.hair_style {
        crate::politicians::HairStyle::ShortPart => {
            painter.add(ellipse(
                egui::pos2(cx - w * 0.02, top + h * 0.215),
                w * 0.235,
                h * 0.13,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.195, top + h * 0.33),
                w * 0.05,
                h * 0.10,
                hair,
            ));
        }
        crate::politicians::HairStyle::SlickBack => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.195),
                w * 0.245,
                h * 0.15,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.205, top + h * 0.32),
                w * 0.045,
                h * 0.085,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.205, top + h * 0.32),
                w * 0.045,
                h * 0.085,
                hair,
            ));
        }
        crate::politicians::HairStyle::WavyBob => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.22),
                w * 0.25,
                h * 0.14,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.225, top + h * 0.42),
                w * 0.065,
                h * 0.16,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.225, top + h * 0.42),
                w * 0.065,
                h * 0.16,
                hair,
            ));
        }
        crate::politicians::HairStyle::Updo => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.225),
                w * 0.235,
                h * 0.13,
                hair,
            ));
            painter.circle_filled(egui::pos2(cx, top + h * 0.105), w * 0.075, hair);
        }
        crate::politicians::HairStyle::Receding => {
            painter.add(ellipse(
                egui::pos2(cx - w * 0.19, top + h * 0.305),
                w * 0.07,
                h * 0.075,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.19, top + h * 0.305),
                w * 0.07,
                h * 0.075,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.245),
                w * 0.17,
                h * 0.05,
                hair,
            ));
        }
        crate::politicians::HairStyle::Cropped => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.205),
                w * 0.235,
                h * 0.135,
                hair,
            ));
        }
        crate::politicians::HairStyle::SilverClassic => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.215),
                w * 0.24,
                h * 0.14,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx - w * 0.20, top + h * 0.32),
                w * 0.045,
                h * 0.08,
                hair,
            ));
            painter.add(ellipse(
                egui::pos2(cx + w * 0.20, top + h * 0.32),
                w * 0.045,
                h * 0.08,
                hair,
            ));
        }
    }
    // Beard overlays.
    match spec.beard {
        crate::politicians::BeardStyle::Stubble => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.50),
                w * 0.175,
                h * 0.105,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 65),
            ));
        }
        crate::politicians::BeardStyle::Trimmed => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.50),
                w * 0.175,
                h * 0.095,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 165),
            ));
        }
        crate::politicians::BeardStyle::Mustache => {
            painter.add(ellipse(
                egui::pos2(cx, top + h * 0.495),
                w * 0.09,
                h * 0.024,
                egui::Color32::from_rgba_unmultiplied(30, 24, 20, 190),
            ));
        }
        crate::politicians::BeardStyle::None => {}
    }
    // Eyes, glasses and age lines.
    let eye_color = egui::Color32::from_rgb(42, 31, 27);
    let eye_y = top + h * 0.43;
    painter.circle_filled(egui::pos2(cx - w * 0.083, eye_y), w * 0.017, eye_color);
    painter.circle_filled(egui::pos2(cx + w * 0.083, eye_y), w * 0.017, eye_color);
    if spec.glasses {
        painter.circle_stroke(
            egui::pos2(cx - w * 0.083, eye_y),
            w * 0.052,
            egui::Stroke::new((w * 0.022).max(1.0), eye_color),
        );
        painter.circle_stroke(
            egui::pos2(cx + w * 0.083, eye_y),
            w * 0.052,
            egui::Stroke::new((w * 0.022).max(1.0), eye_color),
        );
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.032, eye_y),
                egui::pos2(cx + w * 0.032, eye_y),
            ],
            egui::Stroke::new((w * 0.02).max(1.0), eye_color),
        );
    }
    if spec.age_lines >= 1 {
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.075, top + h * 0.305),
                egui::pos2(cx + w * 0.075, top + h * 0.305),
            ],
            egui::Stroke::new(1.0, hair.gamma_multiply(0.6)),
        );
    }
    if spec.age_lines >= 2 {
        painter.line_segment(
            [
                egui::pos2(cx - w * 0.06, top + h * 0.333),
                egui::pos2(cx + w * 0.06, top + h * 0.333),
            ],
            egui::Stroke::new(1.0, hair.gamma_multiply(0.5)),
        );
    }
    painter.rect_stroke(
        rect,
        corner,
        egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
        egui::StrokeKind::Inside,
    );
    if person.portrait_key.is_some() {
        painter.circle_filled(
            egui::pos2(rect.right() - w * 0.12, top + h * 0.12),
            w * 0.036,
            crate::theme::ACCENT_BRASS,
        );
    }
}

pub(crate) fn trait_style(
    tone: &str,
) -> (egui::Color32, egui::Color32, egui::Color32, &'static str) {
    match tone {
        "positive" => (
            crate::theme::EMERALD_SOFT,
            egui::Color32::from_rgba_unmultiplied(110, 168, 125, 92),
            crate::theme::ACCENT_EMERALD,
            "Positivo",
        ),
        "negative" => (
            crate::theme::CRIMSON_SOFT,
            egui::Color32::from_rgba_unmultiplied(194, 93, 93, 107),
            crate::theme::ACCENT_CRIMSON,
            "Critico",
        ),
        _ => (
            crate::theme::AMBER_SOFT,
            egui::Color32::from_rgba_unmultiplied(201, 157, 80, 97),
            crate::theme::ACCENT_AMBER,
            "Misto",
        ),
    }
}

pub(crate) fn draw_trait_pill(ui: &mut egui::Ui, trait_id: crate::cabinet::TraitId) {
    let meta = trait_meta(trait_id);
    let (bg, border, color, _) = trait_style(meta.tone);
    let response = egui::Frame::new()
        .fill(bg)
        .stroke(egui::Stroke::new(1.0, border))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(meta.label)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(color),
            );
        })
        .response;
    response.on_hover_text(format!(
        "{}: {} ({})",
        meta.label, meta.description, meta.effects_summary
    ));
}

pub(crate) fn stat_color(value: f64, neutral: bool) -> egui::Color32 {
    if neutral {
        return crate::theme::ACCENT_STEEL;
    }
    if value >= 75.0 {
        crate::theme::ACCENT_EMERALD
    } else if value >= 52.0 {
        crate::theme::ACCENT_BRASS
    } else if value >= 35.0 {
        crate::theme::ACCENT_AMBER
    } else {
        crate::theme::ACCENT_CRIMSON
    }
}

pub(crate) fn delta_tone(value: f64, invert: bool) -> egui::Color32 {
    if value.abs() < 0.005 {
        return crate::theme::TEXT_SECONDARY;
    }
    let positive_is_good = if invert { value < 0.0 } else { value > 0.0 };
    if positive_is_good {
        crate::theme::ACCENT_EMERALD
    } else {
        egui::Color32::from_rgb(224, 123, 123)
    }
}

pub(crate) fn format_signed(value: f64, decimals: usize, suffix: &str) -> String {
    let factor = 10f64.powi(decimals as i32);
    let rounded = (value * factor).round() / factor;
    let sign = if rounded > 0.0 { "+" } else { "" };
    format!("{sign}{rounded:.decimals$}{suffix}")
}

pub(crate) fn draw_mini_stat_bar(ui: &mut egui::Ui, label: &str, value: f64, neutral: bool) {
    let v = value.clamp(0.0, 100.0);
    let color = stat_color(v, neutral);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(crate::theme::TEXT_SECONDARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{:.0}", v.round()))
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                        .color(color),
                );
            });
        });
        theme::meter(ui, (v / 100.0) as f32, color, 0.0, 6.5);
    });
}

pub(crate) fn draw_dossier_stat_row(
    ui: &mut egui::Ui,
    label: &str,
    value: f64,
    hint: &str,
    neutral: bool,
) {
    let v = value.clamp(0.0, 100.0);
    let color = stat_color(v, neutral);
    ui.vertical(|ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(hint)
                    .size(13.0)
                    .color(crate::theme::TEXT_MUTED),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(
                    egui::RichText::new(format!("{:.0}", v.round()))
                        .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                        .color(color),
                );
            });
        });
        theme::meter(ui, (v / 100.0) as f32, color, 0.0, 7.0);
    });
}

pub(crate) fn ministry_icon(icon_key: &str) -> Icon {
    match icon_key {
        "crown" => Icon::Crown,
        "landmark" => Icon::Landmark,
        "globe" => Icon::Globe,
        "shield" => Icon::Shield,
        "shield-alert" => Icon::AlertTriangle,
        "zap" => Icon::Zap,
        "heart-pulse" => Icon::Activity,
        "scale" => Icon::Scale,
        "eye" => Icon::Eye,
        _ => Icon::Activity,
    }
}

pub(crate) fn party_badge_text(
    nation: &NationEconomy,
    person: &crate::cabinet::Politician,
) -> (String, egui::Color32) {
    if person.party_id == "independent" {
        return ("Indipendente".into(), crate::theme::ACCENT_STEEL);
    }
    match nation
        .parties
        .iter()
        .find(|party| party.id == person.party_id)
    {
        Some(party) => {
            let color = if party.in_coalition {
                crate::theme::ACCENT_BRASS
            } else {
                crate::theme::ACCENT_STEEL
            };
            (party.short_label().to_string(), color)
        }
        None => ("Indipendente".into(), crate::theme::ACCENT_STEEL),
    }
}

pub(crate) fn draw_party_pill(
    ui: &mut egui::Ui,
    nation: &NationEconomy,
    person: &crate::cabinet::Politician,
) {
    let (label, color) = party_badge_text(nation, person);
    egui::Frame::new()
        .fill(crate::theme::BG_INPUT)
        .stroke(egui::Stroke::new(1.0, color.gamma_multiply(0.65)))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(label)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(color),
            );
        });
}

pub(crate) fn draw_ideology_pill(ui: &mut egui::Ui, text: &str) {
    egui::Frame::new()
        .fill(egui::Color32::from_rgba_unmultiplied(125, 156, 181, 36))
        .stroke(egui::Stroke::new(
            1.0,
            egui::Color32::from_rgba_unmultiplied(125, 156, 181, 87),
        ))
        .corner_radius(egui::CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(
                egui::RichText::new(text)
                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(crate::theme::ACCENT_STEEL),
            );
        });
}

pub(crate) fn draw_segment_button(ui: &mut egui::Ui, label: &str, active: bool) -> bool {
    let (fill, stroke, text_color) = if active {
        (
            crate::theme::SELECTED_BG,
            egui::Stroke::new(1.2, crate::theme::BORDER_STRONG),
            crate::theme::SELECTED_TEXT,
        )
    } else {
        (
            crate::theme::BUTTON_BG,
            egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
            crate::theme::TEXT_SECONDARY,
        )
    };
    let text = egui::RichText::new(label)
        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
        .color(text_color);
    ui.add(
        egui::Button::new(text)
            .fill(fill)
            .stroke(stroke)
            .corner_radius(egui::CornerRadius::same(crate::theme::RADIUS_SM)),
    )
    .clicked()
}

pub(crate) fn run_directive(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    directive: CabinetDirectiveId,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::execute_cabinet_directive(
                &mut economy,
                directive,
                campaign.player_government,
                day,
            ) {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

pub(crate) fn run_recruit(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    preferred: Option<Ministry>,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::recruit_technocrat(
                &mut economy,
                preferred,
                campaign.player_government,
                day,
            ) {
                Ok(outcome) => {
                    news.push_drafts(&outcome.news);
                    outcome.message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

pub(crate) fn run_scandal(
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    politician_id: &str,
    choice: ScandalChoice,
    news: &mut NewsLog,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso() {
            return match cabinet::resolve_minister_scandal(
                &mut economy,
                politician_id,
                choice,
                campaign.player_government,
                day,
            ) {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

/// Legacy engine entry point kept referenced so the cabinet mission API stays
/// compiled for saves/tests; the UI now uses `Vertici tra Funzionari`.
#[allow(dead_code)]
#[allow(clippy::too_many_arguments)]
pub(crate) fn run_mission(
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target_iso: &str,
    mission: MissionMinistry,
    news: &mut NewsLog,
) -> String {
    // Keep the legacy cabinet mission surface compiled for saves/tests.
    let _ = MissionMinistry::ALL;
    let mut nations = nation_slice(economies);
    let message = match cabinet::send_ministerial_mission_iso(
        &mut nations,
        intel,
        wars,
        target_iso,
        mission,
        campaign.player_government,
        day,
    ) {
        Ok((message, drafts)) => {
            news.push_drafts(&drafts);
            message
        }
        Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_tab_government(
    ui: &mut egui::Ui,
    _selected: Option<&Nation>,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
    news: &mut NewsLog,
    gov_ui: &mut GovernmentUiState,
    sfx: &mut SfxRequests,
) {
    let Some(player) = player_nation(economies) else {
        ui.label("Economia del giocatore non ancora pronta");
        return;
    };
    let is_gov = world.5.player_government;
    let day = clock.day;
    let mods = cabinet::compute_modifiers(&player);
    let active_scandals: Vec<crate::cabinet::Politician> = player
        .politicians
        .iter()
        .filter(|person| person.ministry.is_some() && person.in_scandal)
        .cloned()
        .collect();
    let active_scandal_ids: Vec<String> = active_scandals
        .iter()
        .map(|person| person.id.clone())
        .collect();
    if !active_scandal_ids.is_empty() && active_scandal_ids != gov_ui.last_scandal_ids {
        sfx.play(SfxKind::Scandal);
    }
    gov_ui.last_scandal_ids = active_scandal_ids;
    crate::artwork::draw_header_banner(
        ui,
        crate::artwork::ArtKey::GovernmentBanner,
        112.0,
        "GOVERNO & GABINETTO",
        "Ministeri, direttive e coesione di coalizione",
        crate::theme::ACCENT_BRASS,
    );
    ui.add_space(6.0);
    let vacant_count = mods.total_ministries.saturating_sub(mods.filled_ministries);
    let cabinet_count = mods.filled_ministries;
    let mut pending: Option<GovAction> = None;

    // Sub-tab navigation: Consiglio / Decreti.
    ui.horizontal(|ui| {
        let mut cabinet_label = format!("Consiglio ({cabinet_count} ministri)");
        if !active_scandals.is_empty() {
            cabinet_label = format!("Consiglio ({}!)", active_scandals.len());
        } else if vacant_count > 0 {
            cabinet_label = format!("Consiglio ({vacant_count} vacanti)");
        }
        if draw_segment_button(ui, &cabinet_label, gov_ui.tab == GovTab::Cabinet) {
            gov_ui.tab = GovTab::Cabinet;
        }
        if draw_segment_button(ui, "Decreti", gov_ui.tab == GovTab::Directives) {
            gov_ui.tab = GovTab::Directives;
        }
        if draw_segment_button(ui, "Archivio Politici", gov_ui.tab == GovTab::Archive) {
            gov_ui.tab = GovTab::Archive;
        }
    });
    if !is_gov {
        egui::Frame::new()
            .fill(crate::theme::AMBER_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_AMBER))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(
                        "Ruolo Opposizione: puoi ispezionare la composizione del Governo e i dossier, ma nomine, revoche e decreti spettano all’Esecutivo in carica.",
                    )
                    .size(13.0)
                    .color(crate::theme::ACCENT_AMBER),
                );
            });
    }
    // Government warning / causal insights (App.tsx:1405-1412, simulation.ts:1242-1272).
    if mods.active_scandals > 0 {
        egui::Frame::new()
            .fill(crate::theme::CRIMSON_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "Scandalo nel Consiglio dei Ministri ({} caso attivo)",
                        mods.active_scandals
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::ACCENT_CRIMSON),
                );
                ui.label(
                    egui::RichText::new("Le polemiche su un membro del Governo erodono consenso e stabilità: intervieni dalla scheda Governo per chiudere la crisi.")
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
    } else if mods.filled_ministries < mods.total_ministries {
        let vac = mods.total_ministries - mods.filled_ministries;
        egui::Frame::new()
            .fill(crate::theme::AMBER_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_AMBER))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "{vac} {} vacante{} nel Governo",
                        if vac == 1 { "ministero" } else { "ministeri" },
                        if vac == 1 { "" } else { "i" }
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::ACCENT_AMBER),
                );
                ui.label(
                    egui::RichText::new("I dicasteri scoperti riducono l’efficacia amministrativa e rallentano l’azione dell’Esecutivo.")
                        .size(13.0)
                        .color(crate::theme::TEXT_SECONDARY),
                );
            });
    } else if mods.avg_competence >= 78.0 {
        egui::Frame::new()
            .fill(crate::theme::EMERALD_SOFT)
            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_EMERALD))
            .corner_radius(egui::CornerRadius::same(6))
            .inner_margin(egui::Margin::symmetric(10, 7))
            .show(ui, |ui| {
                ui.label(
                    egui::RichText::new(format!(
                        "Esecutivo ad alta competenza ({}/100)",
                        mods.avg_competence.round() as i32
                    ))
                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.5))
                    .color(crate::theme::ACCENT_EMERALD),
                );
                ui.label(
                    egui::RichText::new(format!(
                        "La squadra di governo contribuisce con {}{:.2}% crescita PIL e {}{} bps sullo spread.",
                        if mods.gdp_growth_delta >= 0.0 { "+" } else { "" },
                        mods.gdp_growth_delta,
                        if mods.spread_delta_bps <= 0.0 { "" } else { "+" },
                        mods.spread_delta_bps.round() as i32
                    ))
                    .size(13.0)
                    .color(crate::theme::TEXT_SECONDARY),
                );
            });
    }

    match gov_ui.tab {
        GovTab::Cabinet => {
            // Head of Government hero card.
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(1.2, crate::theme::BORDER_STRONG))
                .corner_radius(egui::CornerRadius::same(8))
                .inner_margin(egui::Margin::same(12))
                .show(ui, |ui| {
                    if let Some(pm) = cabinet::head_of_government(&player.politicians) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            draw_politician_portrait_in_roster(
                                ui,
                                pm,
                                &player.politicians,
                                Some(&player.iso_num),
                                118.0,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                ui.label(
                                    egui::RichText::new(player.leader_title.to_uppercase())
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(pm.full_name())
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 22.0))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    if theme::button(
                                        ui,
                                        "Dossier",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        gov_ui.dossier = Some(pm.id.clone());
                                    }
                                });
                                ui.horizontal_wrapped(|ui| {
                                    draw_party_pill(ui, &player, pm);
                                    draw_ideology_pill(ui, &pm.ideology_label);
                                });
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {} · In carica: {}g",
                                        pm.age, pm.birthplace, pm.tenure_days
                                    ))
                                    .size(13.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            });
                        });
                        ui.add_space(8.0);
                        ui.columns(4, |cols| {
                            draw_mini_stat_bar(&mut cols[0], "Comp.", pm.competence, false);
                            draw_mini_stat_bar(&mut cols[1], "Lealtà", pm.loyalty, false);
                            draw_mini_stat_bar(&mut cols[2], "Carisma", pm.charisma, false);
                            draw_mini_stat_bar(&mut cols[3], "Integrità", pm.integrity, false);
                        });
                        ui.add_space(6.0);
                        ui.horizontal_wrapped(|ui| {
                            for trait_id in &pm.traits {
                                draw_trait_pill(ui, *trait_id);
                            }
                        });
                    } else {
                        ui.label("In fase di formazione");
                    }
                    ui.separator();
                    // Net executive impact strip.
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("IMPATTO NETTO DELL’ESECUTIVO")
                                .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                .color(crate::theme::ACCENT_BRASS),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new(format!(
                                    "Dicasteri {}/{} · Comp. {}",
                                    mods.filled_ministries,
                                    mods.total_ministries,
                                    mods.avg_competence.round() as i32
                                ))
                                .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    });
                    let diplomacy_pct = (mods.diplomacy_bonus * 100.0).round() as i32;
                    let law_vote_pct = if mods.law_vote_bonus.abs() <= 1.5 {
                        (mods.law_vote_bonus * 100.0).round() as i32
                    } else {
                        mods.law_vote_bonus.round() as i32
                    };
                    let chips: [(&str, String, egui::Color32); 6] = [
                        (
                            "PIL / anno",
                            format_signed(mods.gdp_growth_delta, 2, "%"),
                            delta_tone(mods.gdp_growth_delta, false),
                        ),
                        (
                            "Spread",
                            format!(
                                "{}{} bps",
                                if mods.spread_delta_bps > 0.0 { "+" } else { "" },
                                mods.spread_delta_bps.round() as i32
                            ),
                            delta_tone(mods.spread_delta_bps, true),
                        ),
                        (
                            "Stabilità",
                            format_signed(mods.stability_delta, 1, ""),
                            delta_tone(mods.stability_delta, false),
                        ),
                        (
                            "CP / mese",
                            format_signed(mods.political_capital_delta, 1, ""),
                            delta_tone(mods.political_capital_delta, false),
                        ),
                        (
                            "Diplomazia",
                            format!(
                                "{}{}%",
                                if diplomacy_pct > 0 { "+" } else { "" },
                                diplomacy_pct
                            ),
                            delta_tone(f64::from(diplomacy_pct), false),
                        ),
                        (
                            "Voti Aula",
                            format!(
                                "{}{}%",
                                if law_vote_pct > 0 { "+" } else { "" },
                                law_vote_pct
                            ),
                            delta_tone(f64::from(law_vote_pct), false),
                        ),
                    ];
                    egui::Grid::new("cabinet_impact_strip")
                        .num_columns(3)
                        .spacing([8.0, 8.0])
                        .show(ui, |ui| {
                            for (index, (label, value, color)) in chips.iter().enumerate() {
                                egui::Frame::new()
                                    .fill(crate::theme::BG_INPUT)
                                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                                    .corner_radius(egui::CornerRadius::same(6))
                                    .inner_margin(egui::Margin::symmetric(8, 5))
                                    .show(ui, |ui| {
                                        ui.set_min_width(140.0);
                                        ui.label(
                                            egui::RichText::new(label.to_uppercase())
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 11.0))
                                                .color(crate::theme::TEXT_MUTED),
                                        );
                                        ui.label(
                                            egui::RichText::new(value)
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 16.0))
                                                .color(*color),
                                        );
                                    });
                                if index % 3 == 2 {
                                    ui.end_row();
                                }
                            }
                        });
                });
            ui.add_space(8.0);

            // Active ministerial scandal banners.
            for person in &active_scandals {
                let min_label = person
                    .ministry
                    .map(Ministry::short_label)
                    .unwrap_or("Esecutivo");
                egui::Frame::new()
                    .fill(egui::Color32::from_rgba_unmultiplied(194, 93, 93, 30))
                    .stroke(egui::Stroke::new(1.2, crate::theme::ACCENT_CRIMSON))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(11))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            draw_politician_portrait_in_roster(
                                ui,
                                person,
                                &player.politicians,
                                Some(&player.iso_num),
                                86.0,
                            );
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "SCANDALO MINISTERIALE · {min_label}"
                                    ))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                    .color(egui::Color32::from_rgb(236, 168, 168)),
                                );
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 17.5))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        person.scandal_headline.clone().unwrap_or_else(|| {
                                            "Inchiesta giornalistica e pressioni parlamentari su conflitti di interesse nel dicastero.".into()
                                        }),
                                    )
                                    .size(13.5)
                                    .color(egui::Color32::from_rgb(224, 198, 198)),
                                );
                            });
                        });
                        ui.add_space(6.0);
                        ui.columns(3, |cols| {
                            if cols[0]
                                .add_enabled(is_gov, egui::Button::new("Chiedi Dimissioni"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Dismiss,
                                ));
                            }
                            if cols[1]
                                .add_enabled(is_gov, egui::Button::new("Difendi in TV"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Defend,
                                ));
                            }
                            if cols[2]
                                .add_enabled(is_gov, egui::Button::new("Commissione d’Inchiesta"))
                                .clicked()
                            {
                                pending = Some(GovAction::Scandal(
                                    person.id.clone(),
                                    ScandalChoice::Inquiry,
                                ));
                            }
                        });
                    });
                ui.add_space(6.0);
            }

            // 8 Ministry cards.
            ui.label(
                egui::RichText::new(format!(
                    "CONSIGLIO DEI MINISTRI ({} DICASTERI)",
                    crate::cabinet::MINISTRY_ORDER.len() - 1
                ))
                .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                .color(crate::theme::ACCENT_BRASS),
            );
            ui.add_space(4.0);
            for ministry in crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1) {
                let meta = ministry_meta(ministry);
                let minister = player
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(ministry));
                let is_scandal = minister.is_some_and(|person| person.in_scandal);
                let border = if is_scandal {
                    crate::theme::ACCENT_CRIMSON
                } else if minister.is_none() {
                    crate::theme::ACCENT_AMBER
                } else {
                    crate::theme::BORDER_MEDIUM
                };
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.1, border))
                    .corner_radius(egui::CornerRadius::same(8))
                    .inner_margin(egui::Margin::same(11))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            crate::icons::icon(
                                ui,
                                ministry_icon(meta.icon_key),
                                18.0,
                                crate::theme::ACCENT_BRASS,
                            );
                            ui.label(
                                egui::RichText::new(meta.label)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 16.5))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if is_scandal {
                                        ui.label(
                                            egui::RichText::new("SCANDALO")
                                                .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                                .color(crate::theme::ACCENT_CRIMSON),
                                        );
                                    }
                                },
                            );
                        });
                        ui.label(
                            egui::RichText::new(meta.primary_impact)
                                .size(13.0)
                                .color(crate::theme::ACCENT_STEEL),
                        );
                        ui.separator();
                        if let Some(person) = minister {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                draw_politician_portrait_in_roster(
                                    ui,
                                    person,
                                    &player.politicians,
                                    Some(&player.iso_num),
                                    94.0,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 18.0))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.horizontal_wrapped(|ui| {
                                        draw_party_pill(ui, &player, person);
                                        ui.label(
                                            egui::RichText::new(&person.ideology_label)
                                                .size(13.0)
                                                .color(crate::theme::TEXT_SECONDARY),
                                        );
                                    });
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} anni · {}",
                                            person.age, person.birthplace
                                        ))
                                        .size(12.5)
                                        .color(crate::theme::TEXT_MUTED),
                                    );
                                });
                            });
                            ui.add_space(6.0);
                            ui.columns(3, |cols| {
                                draw_mini_stat_bar(&mut cols[0], "Comp.", person.competence, false);
                                draw_mini_stat_bar(&mut cols[1], "Lealtà", person.loyalty, false);
                                draw_mini_stat_bar(
                                    &mut cols[2],
                                    "Integrità",
                                    person.integrity,
                                    false,
                                );
                            });
                            ui.add_space(4.0);
                            ui.horizontal_wrapped(|ui| {
                                for trait_id in &person.traits {
                                    draw_trait_pill(ui, *trait_id);
                                }
                            });
                            ui.add_space(5.0);
                            ui.horizontal_wrapped(|ui| {
                                if theme::button(
                                    ui,
                                    "Dossier",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Medium,
                                )
                                .clicked()
                                {
                                    gov_ui.dossier = Some(person.id.clone());
                                }
                                if theme::button_enabled(
                                    ui,
                                    "Revoca",
                                    ButtonVariant::Danger,
                                    ButtonSize::Medium,
                                    is_gov,
                                )
                                .on_disabled_hover_text(
                                    "Azione riservata al Governo in carica (sei all’Opposizione)",
                                )
                                .clicked()
                                    && is_gov
                                {
                                    pending = Some(GovAction::Dismiss(ministry));
                                }
                                if theme::button_enabled(
                                    ui,
                                    "Sostituisci",
                                    ButtonVariant::Primary,
                                    ButtonSize::Medium,
                                    is_gov,
                                )
                                .on_disabled_hover_text(
                                    "Azione riservata al Governo in carica (sei all’Opposizione)",
                                )
                                .clicked()
                                    && is_gov
                                {
                                    gov_ui.candidate_search.clear();
                                    gov_ui.replace_ministry = Some(ministry);
                                }
                            });
                        } else {
                            ui.label(
                                egui::RichText::new("VACANTE — Malus operativo")
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                    .color(egui::Color32::from_rgb(232, 168, 168)),
                            );
                            ui.label(
                                egui::RichText::new(meta.description)
                                    .size(13.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                            ui.add_space(4.0);
                            if theme::button_enabled(
                                ui,
                                "Nomina Ministro",
                                ButtonVariant::Primary,
                                ButtonSize::Medium,
                                is_gov,
                            )
                            .on_disabled_hover_text(
                                "Azione riservata al Governo in carica (sei all’Opposizione)",
                            )
                            .clicked()
                                && is_gov
                            {
                                gov_ui.candidate_search.clear();
                                gov_ui.replace_ministry = Some(ministry);
                            }
                        }
                    });
                ui.add_space(6.0);
            }

            // Reserve roster with appointment actions.
            let reserves: Vec<crate::cabinet::Politician> = player
                .politicians
                .iter()
                .filter(|person| person.ministry.is_none())
                .cloned()
                .collect();
            ui.separator();
            ui.label(
                egui::RichText::new(format!(
                    "RISERVE ({}) — NOMINE DALLA PANCHINA",
                    reserves.len()
                ))
                .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                .color(crate::theme::ACCENT_BRASS),
            );
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new("Dicastero:")
                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                        .color(crate::theme::TEXT_SECONDARY),
                );
                egui::ComboBox::from_id_salt("reserve_ministry")
                    .selected_text(ministry_meta(gov_ui.reserve_ministry).short_label)
                    .show_ui(ui, |ui| {
                        for ministry in crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1) {
                            ui.selectable_value(
                                &mut gov_ui.reserve_ministry,
                                ministry,
                                ministry_meta(ministry).label,
                            );
                        }
                    });
            });
            ui.add_space(4.0);
            for person in &reserves {
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::symmetric(10, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 11.0;
                            draw_politician_portrait_in_roster(
                                ui,
                                person,
                                &player.politicians,
                                Some(&player.iso_num),
                                78.0,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.label(
                                    egui::RichText::new(person.full_name())
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 16.5))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(&person.role_title)
                                        .size(13.0)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                ui.horizontal_wrapped(|ui| {
                                    draw_party_pill(ui, &player, person);
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "Comp {:.0} · Car {:.0} · Int {:.0}",
                                            person.competence, person.charisma, person.integrity
                                        ))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                        .color(crate::theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.add_space(2.0);
                                ui.horizontal_wrapped(|ui| {
                                    if theme::button(
                                        ui,
                                        "Dossier",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Small,
                                    )
                                    .clicked()
                                    {
                                        gov_ui.dossier = Some(person.id.clone());
                                    }
                                    let appoint_lbl = format!(
                                        "Nomina a {}",
                                        ministry_meta(gov_ui.reserve_ministry).short_label
                                    );
                                    if theme::button_enabled(
                                        ui,
                                        &appoint_lbl,
                                        ButtonVariant::Primary,
                                        ButtonSize::Small,
                                        is_gov,
                                    )
                                    .on_disabled_hover_text(
                                        "Azione riservata al Governo in carica (sei all’Opposizione)",
                                    )
                                    .clicked()
                                        && is_gov
                                    {
                                        pending = Some(GovAction::Appoint(
                                            gov_ui.reserve_ministry,
                                            person.id.clone(),
                                        ));
                                    }
                                });
                            });
                        });
                    });
                ui.add_space(5.0);
            }
        }
        GovTab::Directives => {
            ui.columns(2, |cols| {
                for (index, (label, value, color)) in [
                    (
                        "Capitale Politico",
                        format!("{:.0} / 100 CP", player.political_capital.round()),
                        crate::theme::ACCENT_BRASS,
                    ),
                    (
                        "Tesoro di Stato",
                        format!("${:.1}B", player.treasury_b),
                        if player.treasury_b >= 0.0 {
                            crate::theme::TEXT_PRIMARY
                        } else {
                            crate::theme::ACCENT_CRIMSON
                        },
                    ),
                ]
                .into_iter()
                .enumerate()
                {
                    egui::Frame::new()
                        .fill(crate::theme::BG_CARD)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 7))
                        .show(&mut cols[index], |ui| {
                            ui.label(
                                egui::RichText::new(label)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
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
            ui.add_space(6.0);
            ui.label(
                egui::RichText::new("DIRETTIVE & DECRETI DELL’ESECUTIVO")
                    .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                    .color(crate::theme::ACCENT_BRASS),
            );
            for directive_id in CabinetDirectiveId::ALL {
                let meta = directive_id.meta();
                let last_day = player
                    .last_cabinet_action_day
                    .get(directive_id.key())
                    .copied();
                let elapsed = last_day.map(|last| day.saturating_sub(last));
                let cooldown_remaining = match elapsed {
                    Some(elapsed) if elapsed < meta.cooldown_days => meta.cooldown_days - elapsed,
                    _ => 0,
                };
                let on_cooldown = cooldown_remaining > 0;
                let enough_cp = player.political_capital >= meta.political_cost;
                let enough_treasury = meta.treasury_cost_b <= 0.0
                    || player.treasury_b - meta.treasury_cost_b >= -30.0;
                let can_execute = is_gov && !on_cooldown && enough_cp && enough_treasury;
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if on_cooldown {
                            crate::theme::BORDER_SUBTLE
                        } else {
                            crate::theme::BORDER_STRONG
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::same(9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new(meta.title)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 16.0))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(meta.subtitle)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.5))
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if meta.treasury_cost_b > 0.0 {
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "${:.1}B",
                                                meta.treasury_cost_b
                                            ))
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                            .color(if enough_treasury {
                                                crate::theme::ACCENT_AMBER
                                            } else {
                                                egui::Color32::from_rgb(223, 160, 160)
                                            }),
                                        );
                                    }
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.0} CP",
                                            meta.political_cost
                                        ))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                        .color(if enough_cp {
                                            crate::theme::TEXT_PRIMARY
                                        } else {
                                            egui::Color32::from_rgb(223, 160, 160)
                                        }),
                                    );
                                },
                            );
                        });
                        ui.label(
                            egui::RichText::new(meta.description)
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                        );
                        egui::Frame::new()
                            .fill(crate::theme::EMERALD_SOFT)
                            .stroke(egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(110, 168, 125, 71),
                            ))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(meta.effects_summary)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                        .color(egui::Color32::from_rgb(166, 207, 176)),
                                );
                            });
                        egui::Frame::new()
                            .fill(crate::theme::AMBER_SOFT)
                            .stroke(egui::Stroke::new(
                                1.0,
                                egui::Color32::from_rgba_unmultiplied(201, 157, 80, 92),
                            ))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(8, 5))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(meta.tradeoff_summary)
                                            .size(12.5)
                                            .color(egui::Color32::from_rgb(232, 198, 130)),
                                    )
                                    .wrap(),
                                );
                            });
                        ui.horizontal(|ui| {
                            ui.label(
                                egui::RichText::new(if on_cooldown {
                                    format!("Ricarica: {cooldown_remaining}g rimanenti")
                                } else {
                                    format!("Intervallo: {} giorni", meta.cooldown_days)
                                })
                                .size(12.5)
                                .color(if on_cooldown {
                                    crate::theme::ACCENT_AMBER
                                } else {
                                    crate::theme::TEXT_MUTED
                                }),
                            );
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let label = if on_cooldown {
                                        format!("Attendi {cooldown_remaining}g")
                                    } else {
                                        "Emana Decreto".to_string()
                                    };
                                    if ui
                                        .add_enabled(can_execute, egui::Button::new(label))
                                        .on_disabled_hover_text(if !is_gov {
                                            "Azione riservata al Governo in carica (sei all’Opposizione)"
                                        } else if on_cooldown {
                                            "Direttiva in ricarica"
                                        } else if !enough_cp {
                                            "Capitale Politico insufficiente"
                                        } else if !enough_treasury {
                                            "Fondi di Tesoreria insufficienti"
                                        } else {
                                            ""
                                        })
                                        .clicked()
                                    {
                                        pending = Some(GovAction::Directive(meta.id));
                                    }
                                },
                            );
                        });
                    });
                ui.add_space(5.0);
            }
            // Issue #9: Foreign Intelligence Report directly from the Government panel.
            {
                let intel_last_day = player
                    .last_cabinet_action_day
                    .get(cabinet::INTEL_REPORT_KEY)
                    .copied();
                let intel_cooldown = match intel_last_day.map(|last| day.saturating_sub(last)) {
                    Some(elapsed) if elapsed < cabinet::INTEL_REPORT_COOLDOWN_DAYS => {
                        cabinet::INTEL_REPORT_COOLDOWN_DAYS - elapsed
                    }
                    _ => 0,
                };
                let intel_on_cooldown = intel_cooldown > 0;
                let intel_enough_cp = player.political_capital >= cabinet::INTEL_REPORT_COST_CP;
                let mut foreign_targets: Vec<(String, String, f64)> = economies
                    .iter()
                    .filter(|(n, _)| n.iso_num != player_iso())
                    .map(|(n, e)| (n.iso_num.clone(), n.name.clone(), e.gdp_b))
                    .collect();
                foreign_targets.sort_by(|a, b| b.2.total_cmp(&a.2));
                if !foreign_targets
                    .iter()
                    .any(|(iso, _, _)| iso == &gov_ui.intel_report_target)
                {
                    if let Some((first_iso, _, _)) = foreign_targets.first() {
                        gov_ui.intel_report_target = first_iso.clone();
                    }
                }
                let selected_target_name = foreign_targets
                    .iter()
                    .find(|(iso, _, _)| iso == &gov_ui.intel_report_target)
                    .map(|(_, name, _)| name.as_str())
                    .unwrap_or("Seleziona nazione");
                let can_report = is_gov
                    && !intel_on_cooldown
                    && intel_enough_cp
                    && !gov_ui.intel_report_target.is_empty();
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if intel_on_cooldown {
                            crate::theme::BORDER_SUBTLE
                        } else {
                            crate::theme::BORDER_STRONG
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(7))
                    .inner_margin(egui::Margin::same(9))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.label(
                                    egui::RichText::new("Rapporto Intelligence Estero")
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 16.0))
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        "Briefing riservato dal Ministro Intelligence su stabilità, conflitti, sanzioni, blocco e dossier.",
                                    )
                                    .size(13.0)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{:.0} CP",
                                            cabinet::INTEL_REPORT_COST_CP
                                        ))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                        .color(if intel_enough_cp {
                                            crate::theme::ACCENT_BRASS
                                        } else {
                                            crate::theme::LAFFER_OVER_VALUE
                                        }),
                                    );
                                },
                            );
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            egui::ComboBox::from_id_salt("gov_intel_report_target")
                                .width(205.0)
                                .selected_text(selected_target_name)
                                .show_ui(ui, |ui| {
                                    for (iso, name, _) in &foreign_targets {
                                        ui.selectable_value(
                                            &mut gov_ui.intel_report_target,
                                            iso.clone(),
                                            name,
                                        );
                                    }
                                });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    let btn_label = if intel_on_cooldown {
                                        format!("Attendi {intel_cooldown}g")
                                    } else {
                                        "Richiedi Rapporto".to_string()
                                    };
                                    if ui
                                        .add_enabled(can_report, egui::Button::new(btn_label))
                                        .on_disabled_hover_text(if !is_gov {
                                            "Azione riservata al Governo in carica (sei all’Opposizione)"
                                        } else if intel_on_cooldown {
                                            "Rapporto Intelligence in ricarica"
                                        } else {
                                            "Capitale Politico insufficiente"
                                        })
                                        .clicked()
                                    {
                                        pending = Some(GovAction::IntelReport(
                                            gov_ui.intel_report_target.clone(),
                                        ));
                                    }
                                },
                            );
                        });
                        if let Some(report) = &gov_ui.last_intel_report {
                            ui.add_space(4.0);
                            egui::Frame::new()
                                .fill(crate::theme::BG_INPUT_DARK)
                                .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                                .corner_radius(egui::CornerRadius::same(5))
                                .inner_margin(egui::Margin::symmetric(7, 5))
                                .show(ui, |ui| {
                                    ui.label(
                                        egui::RichText::new(report)
                                            .size(13.0)
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                });
                        }
                    });
                ui.add_space(5.0);
            }
            // Recruit independent technocrat card.
            egui::Frame::new()
                .fill(crate::theme::BG_CARD)
                .stroke(egui::Stroke::new(
                    1.0,
                    egui::Color32::from_rgba_unmultiplied(125, 156, 181, 97),
                ))
                .corner_radius(egui::CornerRadius::same(7))
                .inner_margin(egui::Margin::same(9))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("Recluta Tecnico Indipendente")
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 16.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(
                                    "Inserisce nell’Archivio Politici un profilo tecnico ad alta competenza (accademia, banche centrali, alta amministrazione) pronto per la nomina ministeriale.",
                                )
                                .size(13.0)
                                .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.label(
                                egui::RichText::new("12 CP")
                                    .size(10.5)
                                    .strong()
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                        });
                    });
                    ui.horizontal(|ui| {
                        egui::ComboBox::from_id_salt("recruit_ministry")
                            .width(240.0)
                            .selected_text(match gov_ui.recruit_ministry {
                                Some(ministry) => {
                                    format!("Specialista: {}", ministry_meta(ministry).label)
                                }
                                None => "Profilo trasversale (qualsiasi dicastero)".to_string(),
                            })
                            .show_ui(ui, |ui| {
                                ui.selectable_value(
                                    &mut gov_ui.recruit_ministry,
                                    None,
                                    "Profilo trasversale (qualsiasi dicastero)",
                                );
                                for ministry in
                                    crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1)
                                {
                                    ui.selectable_value(
                                        &mut gov_ui.recruit_ministry,
                                        Some(ministry),
                                        format!("Specialista: {}", ministry_meta(ministry).label),
                                    );
                                }
                            });
                        let enabled = is_gov && player.political_capital >= 12.0;
                        if ui
                            .add_enabled(enabled, egui::Button::new("Recluta"))
                            .on_disabled_hover_text(if !is_gov {
                                "Azione riservata al Governo in carica (sei all’Opposizione)"
                            } else {
                                "Servono almeno 12 CP per reclutare un tecnico"
                            })
                            .clicked()
                        {
                            pending = Some(GovAction::Recruit(gov_ui.recruit_ministry));
                        }
                    });
                });
        }
        GovTab::Archive => {
            ui.add(
                egui::TextEdit::singleline(&mut gov_ui.archive_search)
                    .hint_text("Cerca per nome, partito, ideologia o città...")
                    .desired_width(f32::INFINITY),
            );
            let mut counts = [0usize; 4];
            for person in &player.politicians {
                let party = player
                    .parties
                    .iter()
                    .find(|party| party.id == person.party_id);
                if person.party_id == "independent" {
                    counts[3] += 1;
                } else if party.is_some_and(|party| party.in_coalition) || person.ministry.is_some()
                {
                    counts[1] += 1;
                } else {
                    counts[2] += 1;
                }
                counts[0] += 1;
            }
            ui.horizontal_wrapped(|ui| {
                for (index, filter) in [
                    ArchiveFilter::All,
                    ArchiveFilter::Government,
                    ArchiveFilter::Opposition,
                    ArchiveFilter::Technocrat,
                ]
                .into_iter()
                .enumerate()
                {
                    let label = format!("{} {}", filter.label(), counts[index]);
                    if draw_segment_button(ui, &label, gov_ui.archive_filter == filter) {
                        gov_ui.archive_filter = filter;
                    }
                }
            });
            let query = gov_ui.archive_search.trim().to_lowercase();
            let mut filtered: Vec<&crate::cabinet::Politician> = player
                .politicians
                .iter()
                .filter(|person| {
                    let party = player
                        .parties
                        .iter()
                        .find(|party| party.id == person.party_id);
                    match gov_ui.archive_filter {
                        ArchiveFilter::Technocrat if person.party_id != "independent" => {
                            return false;
                        }
                        ArchiveFilter::Government
                            if !(person.ministry.is_some()
                                || party.is_some_and(|party| party.in_coalition)) =>
                        {
                            return false;
                        }
                        ArchiveFilter::Opposition
                            if !(person.party_id != "independent"
                                && party.is_some_and(|party| !party.in_coalition)) =>
                        {
                            return false;
                        }
                        _ => {}
                    }
                    if query.is_empty() {
                        return true;
                    }
                    let party_text = party
                        .map(|party| format!("{} {}", party.name, party.short_label()))
                        .unwrap_or_else(|| "tecnico indipendente".into())
                        .to_lowercase();
                    person.full_name().to_lowercase().contains(&query)
                        || person.ideology_label.to_lowercase().contains(&query)
                        || person.role_title.to_lowercase().contains(&query)
                        || person.birthplace.to_lowercase().contains(&query)
                        || party_text.contains(&query)
                })
                .collect();
            filtered.sort_by(|left, right| {
                let rank = |person: &crate::cabinet::Politician| -> u8 {
                    if person.ministry == Some(Ministry::HeadOfGovernment) {
                        0
                    } else if person.ministry.is_some() {
                        1
                    } else {
                        2
                    }
                };
                rank(left).cmp(&rank(right)).then_with(|| {
                    right
                        .competence
                        .partial_cmp(&left.competence)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
            });
            if filtered.is_empty() {
                ui.label(
                    egui::RichText::new(
                        "Nessun profilo politico corrisponde ai filtri selezionati.",
                    )
                    .size(11.0)
                    .color(crate::theme::TEXT_MUTED),
                );
            }
            for person in filtered {
                let role_badge = person
                    .ministry
                    .map(|ministry| ministry.short_label().to_string())
                    .unwrap_or_else(|| person.role_title.clone());
                let in_cabinet = person.ministry.is_some();
                egui::Frame::new()
                    .fill(crate::theme::BG_CARD)
                    .stroke(egui::Stroke::new(
                        1.0,
                        if person.in_scandal {
                            crate::theme::ACCENT_CRIMSON
                        } else if in_cabinet {
                            crate::theme::BORDER_STRONG
                        } else {
                            crate::theme::BORDER_SUBTLE
                        },
                    ))
                    .corner_radius(egui::CornerRadius::same(6))
                    .inner_margin(egui::Margin::symmetric(7, 5))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 12.0;
                            draw_politician_portrait_in_roster(
                                ui,
                                person,
                                &player.politicians,
                                Some(&player.iso_num),
                                82.0,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 3.0;
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 16.5))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    draw_party_pill(ui, &player, person);
                                });
                                ui.horizontal_wrapped(|ui| {
                                    ui.label(
                                        egui::RichText::new(role_badge)
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                            .color(if in_cabinet {
                                                crate::theme::ACCENT_BRASS
                                            } else {
                                                crate::theme::TEXT_SECONDARY
                                            }),
                                    );
                                    ui.label(
                                        egui::RichText::new("·")
                                            .size(13.0)
                                            .color(crate::theme::TEXT_MUTED),
                                    );
                                    ui.label(
                                        egui::RichText::new(&person.ideology_label)
                                            .size(13.0)
                                            .color(crate::theme::TEXT_SECONDARY),
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Comp {:.0} · Car {:.0} · Int {:.0} · Lealtà {:.0}",
                                        person.competence,
                                        person.charisma,
                                        person.integrity,
                                        person.loyalty
                                    ))
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 12.5))
                                    .color(crate::theme::TEXT_MUTED),
                                );
                                if theme::button(
                                    ui,
                                    "Apri Dossier",
                                    ButtonVariant::Secondary,
                                    ButtonSize::Small,
                                )
                                .clicked()
                                {
                                    gov_ui.dossier = Some(person.id.clone());
                                }
                            });
                        });
                    });
                ui.add_space(3.0);
            }
        }
    }

    // Replacement / appointment modal with web candidate scoring.
    if let Some(ministry) = gov_ui.replace_ministry {
        let cost = cabinet::appoint_cost(&player.politicians, &player.parties, ministry);
        let incumbent = player
            .politicians
            .iter()
            .find(|person| person.ministry == Some(ministry))
            .cloned();
        let query = gov_ui.candidate_search.trim().to_lowercase();
        let candidates: Vec<crate::cabinet::Politician> =
            cabinet::replacement_candidates(&player.politicians, &player.parties, ministry)
                .into_iter()
                .filter(|person| {
                    if query.is_empty() {
                        return true;
                    }
                    let party_text = player
                        .parties
                        .iter()
                        .find(|party| party.id == person.party_id)
                        .map(|party| format!("{} {}", party.name, party.short_label()))
                        .unwrap_or_else(|| "tecnico indipendente".into())
                        .to_lowercase();
                    person.full_name().to_lowercase().contains(&query)
                        || person.ideology_label.to_lowercase().contains(&query)
                        || party_text.contains(&query)
                })
                .cloned()
                .collect();
        let mut close_modal = false;
        let ctx = ui.ctx().clone();
        let screen = ctx.viewport_rect();
        let width = 640.0_f32.min(screen.width() - 32.0).max(340.0);
        let scroll_h = (screen.height() - 240.0).max(160.0);
        let backdrop_resp = backdrop(&ctx, "appoint-backdrop", 176);
        if backdrop_resp.clicked() {
            close_modal = true;
        }
        egui::Window::new(format!("Nomina Ministeriale · {}", ministry.label()))
            .id(egui::Id::new("appoint-ministry-modal"))
            .title_bar(false)
            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
            .order(egui::Order::Foreground)
            .collapsible(false)
            .resizable(false)
            .movable(false)
            .frame(modal_frame(
                egui::Color32::from_rgba_unmultiplied(18, 23, 29, 250),
                egui::Color32::from_rgba_unmultiplied(200, 174, 116, 122),
            ))
            .min_width(width)
            .max_width(width)
            .show(&ctx, |ui| {
                ui.set_width(width);
                let bg_idx = ui.painter().add(egui::Shape::Noop);
                let header = egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 20,
                        right: 16,
                        top: 15,
                        bottom: 13,
                    })
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 10.0;
                            let (icon_box, _) = ui
                                .allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                            ui.painter().rect(
                                icon_box,
                                egui::CornerRadius::same(6),
                                crate::theme::BRASS_SOFT,
                                egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                                egui::StrokeKind::Inside,
                            );
                            let glyph_rect = egui::Rect::from_center_size(
                                icon_box.center(),
                                egui::vec2(17.0, 17.0),
                            );
                            crate::icons::paint(
                                ui.painter(),
                                Icon::Users,
                                glyph_rect,
                                crate::theme::ACCENT_BRASS,
                            );
                            ui.vertical(|ui| {
                                ui.spacing_mut().item_spacing.y = 1.0;
                                ui.label(
                                    egui::RichText::new("NOMINA MINISTERIALE")
                                        .size(9.5)
                                        .strong()
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                ui.label(
                                    egui::RichText::new(ministry.label())
                                        .size(16.0)
                                        .strong()
                                        .color(crate::theme::TEXT_PRIMARY),
                                );
                            });
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::icon_button(
                                        ui,
                                        Icon::Close,
                                        ButtonVariant::Ghost,
                                        ButtonSize::Medium,
                                        Some("Chiudi (Esc)"),
                                    )
                                    .clicked()
                                    {
                                        close_modal = true;
                                    }
                                },
                            );
                        });
                    });
                let header_rect = header.response.rect;
                ui.painter().set(
                    bg_idx,
                    theme::vertical_gradient_shape(
                        header_rect,
                        egui::CornerRadius {
                            nw: 8,
                            ne: 8,
                            sw: 0,
                            se: 0,
                        },
                        egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28),
                        egui::Color32::from_rgba_unmultiplied(18, 23, 29, 26),
                    ),
                );
                ui.painter().hline(
                    header_rect.x_range(),
                    header_rect.bottom() - 0.5,
                    egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
                );
                egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(18, 12))
                    .show(ui, |ui| {
                        ui.set_width(width - 36.0);
                        egui::ScrollArea::vertical()
                            .id_salt("appoint-modal-scroll")
                            .max_height(scroll_h)
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(format!("Costo nomina: {:.0} CP", cost))
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 14.0))
                                        .color(crate::theme::ACCENT_BRASS),
                                );
                                if let Some(incumbent) = &incumbent {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing.x = 12.0;
                                        draw_politician_portrait_in_roster(
                                            ui,
                                            incumbent,
                                            &player.politicians,
                                            Some(&player.iso_num),
                                            76.0,
                                        );
                                        ui.vertical(|ui| {
                                            ui.label(
                                                egui::RichText::new(incumbent.full_name())
                                                    .font(crate::theme::font_ui_bold(ui.ctx(), 16.5))
                                                    .color(crate::theme::TEXT_PRIMARY),
                                            );
                                            ui.label(
                                                egui::RichText::new(format!(
                                                    "Comp {:.0} · Lealtà {:.0}",
                                                    incumbent.competence, incumbent.loyalty
                                                ))
                                                .size(13.0)
                                                .color(crate::theme::TEXT_SECONDARY),
                                            );
                                        });
                                        let remove_cost = if incumbent.in_scandal {
                                            2.0
                                        } else if player
                                            .parties
                                            .iter()
                                            .find(|party| party.id == incumbent.party_id)
                                            .is_some_and(|party| {
                                                party.in_coalition && incumbent.loyalty >= 65.0
                                            })
                                        {
                                            6.0
                                        } else {
                                            4.0
                                        };
                                        let dismiss_label =
                                            format!("Rimuovi Attuale ({remove_cost:.0} CP)");
                                        let dismiss_response = themed_tooltip(
                                            theme::button_enabled(
                                                ui,
                                                &dismiss_label,
                                                ButtonVariant::Secondary,
                                                ButtonSize::Small,
                                                is_gov,
                                            ),
                                            is_gov,
                                            "Rimuovi l'attuale ministro e apri la nomina",
                                        );
                                        if dismiss_response.clicked() && is_gov {
                                            pending = Some(GovAction::Dismiss(ministry));
                                            close_modal = true;
                                        }
                                    });
                                }
                                ui.separator();
                                theme::text_input(
                                    ui,
                                    "appoint_candidate_search",
                                    &mut gov_ui.candidate_search,
                                    "Cerca candidato per nome, ideologia o partito...",
                                    0.0,
                                    30.0,
                                    Some(Icon::Search),
                                );
                                ui.add_space(4.0);
                                ui.vertical(|ui| {
                                    for person in &candidates {
                                        let score = cabinet::replacement_candidate_score(
                                            person,
                                            &player.parties,
                                        );
                                        egui::Frame::new()
                                            .fill(crate::theme::BG_INPUT)
                                            .stroke(egui::Stroke::new(
                                                1.0,
                                                crate::theme::BORDER_SUBTLE,
                                            ))
                                            .corner_radius(egui::CornerRadius::same(5))
                                            .inner_margin(egui::Margin::symmetric(6, 4))
                                            .show(ui, |ui| {
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing.x = 12.0;
                                                    draw_politician_portrait_in_roster(
                                                        ui,
                                                        person,
                                                        &player.politicians,
                                                        Some(&player.iso_num),
                                                        72.0,
                                                    );
                                                    ui.vertical(|ui| {
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                egui::RichText::new(
                                                                    person.full_name(),
                                                                )
                                                                .font(crate::theme::font_ui_bold(
                                                                    ui.ctx(),
                                                                    15.5,
                                                                ))
                                                                .color(crate::theme::TEXT_PRIMARY),
                                                            );
                                                            draw_party_pill(ui, &player, person);
                                                            if person.in_scandal {
                                                                ui.label(
                                                                    egui::RichText::new("Scandalo")
                                                                        .font(crate::theme::font_ui_bold(
                                                                            ui.ctx(),
                                                                            12.0,
                                                                        ))
                                                                        .color(
                                                                            crate::theme::ACCENT_CRIMSON,
                                                                        ),
                                                                );
                                                            }
                                                        });
                                                        ui.label(
                                                            egui::RichText::new(format!(
                                                                "{} · Comp {:.0} · Score {:.1}",
                                                                person.ideology_label,
                                                                person.competence,
                                                                score
                                                            ))
                                                            .size(13.0)
                                                            .color(crate::theme::TEXT_SECONDARY),
                                                        );
                                                        ui.horizontal_wrapped(|ui| {
                                                            for trait_id in &person.traits {
                                                                draw_trait_pill(ui, *trait_id);
                                                            }
                                                        });
                                                    });
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            let nomina_label =
                                                                format!("Nomina ({:.0} CP)", cost);
                                                            if theme::button_enabled(
                                                                ui,
                                                                &nomina_label,
                                                                ButtonVariant::Primary,
                                                                ButtonSize::Small,
                                                                is_gov,
                                                            )
                                                            .clicked()
                                                                && is_gov
                                                            {
                                                                pending = Some(GovAction::Appoint(
                                                                    ministry,
                                                                    person.id.clone(),
                                                                ));
                                                                close_modal = true;
                                                            }
                                                        },
                                                    );
                                                });
                                            });
                                        ui.add_space(3.0);
                                    }
                                });
                            });
                    });
                let footer_idx = ui.painter().add(egui::Shape::Noop);
                let footer = egui::Frame::new()
                    .inner_margin(egui::Margin::symmetric(20, 12))
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0);
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::button_sized_surface(
                                ui,
                                "Chiudi",
                                ButtonVariant::Primary,
                                ButtonSize::Medium,
                                egui::vec2(96.0, 32.0),
                                ButtonSurface::Standard,
                                true,
                            )
                            .clicked()
                            {
                                close_modal = true;
                            }
                        });
                    });
                let footer_rect = footer.response.rect;
                ui.painter().set(
                    footer_idx,
                    egui::Shape::rect_filled(
                        footer_rect,
                        egui::CornerRadius {
                            nw: 0,
                            ne: 0,
                            sw: 8,
                            se: 8,
                        },
                        egui::Color32::from_rgba_unmultiplied(13, 17, 22, 240),
                    ),
                );
                ui.painter().hline(
                    footer_rect.x_range(),
                    footer_rect.top() + 0.5,
                    egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
                );
            });
        if close_modal {
            gov_ui.replace_ministry = None;
        }
    }

    // Dossier modal.
    if let Some(person_id) = gov_ui.dossier.clone() {
        if let Some(person) = player
            .politicians
            .iter()
            .find(|person| person.id == person_id)
            .cloned()
        {
            let role_heading = if person.ministry == Some(Ministry::HeadOfGovernment) {
                player.leader_title.clone()
            } else if let Some(ministry) = person.ministry {
                ministry.label().to_string()
            } else {
                person.role_title.clone()
            };
            let party_name = player
                .parties
                .iter()
                .find(|party| party.id == person.party_id)
                .map(|party| party.name.clone())
                .unwrap_or_else(|| "Tecnico Indipendente".into());
            let mut close_dossier = false;
            let mut open_replace = None;
            let ctx = ui.ctx().clone();
            let screen = ctx.viewport_rect();
            let width = 720.0_f32.min(screen.width() - 32.0).max(360.0);
            let scroll_h = (screen.height() - 200.0).max(160.0);
            let backdrop_resp = backdrop(&ctx, "dossier-backdrop", 176);
            if backdrop_resp.clicked() {
                close_dossier = true;
            }
            egui::Window::new("Dossier Istituzionale")
                .id(egui::Id::new("dossier-modal"))
                .title_bar(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .order(egui::Order::Foreground)
                .collapsible(false)
                .resizable(false)
                .movable(false)
                .frame(modal_frame(
                    egui::Color32::from_rgba_unmultiplied(18, 23, 29, 250),
                    egui::Color32::from_rgba_unmultiplied(200, 174, 116, 122),
                ))
                .min_width(width)
                .max_width(width)
                .show(&ctx, |ui| {
                    ui.set_width(width);
                    let bg_idx = ui.painter().add(egui::Shape::Noop);
                    let header = egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 20,
                            right: 16,
                            top: 15,
                            bottom: 13,
                        })
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 10.0;
                                let (icon_box, _) = ui.allocate_exact_size(
                                    egui::vec2(34.0, 34.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect(
                                    icon_box,
                                    egui::CornerRadius::same(6),
                                    crate::theme::BRASS_SOFT,
                                    egui::Stroke::new(1.0, crate::theme::BORDER_STRONG),
                                    egui::StrokeKind::Inside,
                                );
                                let glyph_rect = egui::Rect::from_center_size(
                                    icon_box.center(),
                                    egui::vec2(17.0, 17.0),
                                );
                                crate::icons::paint(
                                    ui.painter(),
                                    Icon::FileText,
                                    glyph_rect,
                                    crate::theme::ACCENT_BRASS,
                                );
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        egui::RichText::new("DOSSIER ISTITUZIONALE")
                                            .size(9.5)
                                            .strong()
                                            .color(crate::theme::ACCENT_BRASS),
                                    );
                                    ui.label(
                                        egui::RichText::new(person.full_name())
                                            .size(16.0)
                                            .strong()
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if theme::icon_button(
                                            ui,
                                            Icon::Close,
                                            ButtonVariant::Ghost,
                                            ButtonSize::Medium,
                                            Some("Chiudi (Esc)"),
                                        )
                                        .clicked()
                                        {
                                            close_dossier = true;
                                        }
                                    },
                                );
                            });
                        });
                    let header_rect = header.response.rect;
                    ui.painter().set(
                        bg_idx,
                        theme::vertical_gradient_shape(
                            header_rect,
                            egui::CornerRadius {
                                nw: 8,
                                ne: 8,
                                sw: 0,
                                se: 0,
                            },
                            egui::Color32::from_rgba_unmultiplied(200, 174, 116, 28),
                            egui::Color32::from_rgba_unmultiplied(18, 23, 29, 26),
                        ),
                    );
                    ui.painter().hline(
                        header_rect.x_range(),
                        header_rect.bottom() - 0.5,
                        egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
                    );
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(18, 12))
                        .show(ui, |ui| {
                            ui.set_width(width - 36.0);
                            egui::ScrollArea::vertical()
                                .id_salt("dossier-modal-scroll")
                                .max_height(scroll_h)
                                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 16.0;
                        draw_politician_portrait_in_roster(
                            ui,
                            &person,
                            &player.politicians,
                            Some(&player.iso_num),
                            160.0,
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 4.0;
                            ui.label(
                                egui::RichText::new(person.full_name())
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 23.0))
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.label(
                                egui::RichText::new(role_heading)
                                    .font(crate::theme::font_ui_bold(ui.ctx(), 15.5))
                                    .color(crate::theme::ACCENT_BRASS),
                            );
                            ui.horizontal_wrapped(|ui| {
                                ui.label(
                                    egui::RichText::new(party_name)
                                        .size(13.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                draw_ideology_pill(ui, &person.ideology_label);
                            });
                            if person.ministry.is_some() || person.tenure_days > 0 {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {} · In carica: {}g",
                                        person.age, person.birthplace, person.tenure_days
                                    ))
                                    .size(13.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "Età: {} anni · {}",
                                        person.age, person.birthplace
                                    ))
                                    .size(13.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                                );
                            }
                        });
                    });
                    if person.in_scandal {
                        egui::Frame::new()
                            .fill(crate::theme::CRIMSON_SOFT)
                            .stroke(egui::Stroke::new(1.0, crate::theme::ACCENT_CRIMSON))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::same(7))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new("SCANDALO IN CORSO")
                                        .size(10.0)
                                        .strong()
                                        .color(crate::theme::ACCENT_CRIMSON),
                                );
                                ui.label(
                                    egui::RichText::new(
                                        person.scandal_headline.clone().unwrap_or_else(|| {
                                            "Procedimento pubblico in corso sulla gestione dell’incarico.".into()
                                        }),
                                    )
                                    .size(11.0)
                                    .color(egui::Color32::from_rgb(229, 204, 204)),
                                );
                                if is_gov && person.ministry.is_some() {
                                    ui.horizontal_wrapped(|ui| {
                                        if theme::button(
                                            ui,
                                            "Chiedi Dimissioni",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Dismiss,
                                            ));
                                        }
                                        if theme::button(
                                            ui,
                                            "Difendi in TV",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Defend,
                                            ));
                                        }
                                        if theme::button(
                                            ui,
                                            "Commissione d’Inchiesta",
                                            ButtonVariant::Secondary,
                                            ButtonSize::Small,
                                        )
                                        .clicked()
                                        {
                                            pending = Some(GovAction::Scandal(
                                                person.id.clone(),
                                                ScandalChoice::Inquiry,
                                            ));
                                        }
                                    });
                                }
                            });
                    }
                    egui::Frame::new()
                        .fill(crate::theme::BG_INPUT)
                        .stroke(egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE))
                        .corner_radius(egui::CornerRadius::same(6))
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(&person.bio)
                                    .size(14.0)
                                    .color(crate::theme::TEXT_PRIMARY),
                            );
                            ui.add_space(4.0);
                            ui.label(
                                egui::RichText::new(&person.background)
                                    .size(13.5)
                                    .color(crate::theme::TEXT_SECONDARY),
                            );
                        });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("VALUTAZIONE PROFILO ISTITUZIONALE")
                            .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                            .color(crate::theme::ACCENT_BRASS),
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Competenza",
                        person.competence,
                        "Efficacia tecnica e gestione del dicastero",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Lealtà",
                        person.loyalty,
                        "Coesione con la linea dell’Esecutivo",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Carisma",
                        person.charisma,
                        "Impatto mediatico e consenso pubblico",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Integrità",
                        person.integrity,
                        "Resistenza a scandali e pressioni",
                        false,
                    );
                    draw_dossier_stat_row(
                        ui,
                        "Ambizione",
                        person.ambition,
                        "Spinta personale e peso politico",
                        true,
                    );
                    for trait_id in &person.traits {
                        let meta = trait_meta(*trait_id);
                        let (bg, border, color, tone_label) = trait_style(meta.tone);
                        egui::Frame::new()
                            .fill(crate::theme::BG_INPUT)
                            .stroke(egui::Stroke::new(1.0, border))
                            .corner_radius(egui::CornerRadius::same(5))
                            .inner_margin(egui::Margin::symmetric(7, 5))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(meta.label)
                                            .font(crate::theme::font_ui_bold(ui.ctx(), 15.0))
                                            .color(crate::theme::TEXT_PRIMARY),
                                    );
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            egui::Frame::new()
                                                .fill(bg)
                                                .corner_radius(egui::CornerRadius::same(4))
                                                .inner_margin(egui::Margin::symmetric(6, 2))
                                                .show(ui, |ui| {
                                                    ui.label(
                                                        egui::RichText::new(tone_label)
                                                            .font(crate::theme::font_ui_bold(
                                                                ui.ctx(),
                                                                11.5,
                                                            ))
                                                            .color(color),
                                                    );
                                                });
                                        },
                                    );
                                });
                                ui.label(
                                    egui::RichText::new(meta.description)
                                        .size(13.5)
                                        .color(crate::theme::TEXT_SECONDARY),
                                );
                                ui.label(
                                    egui::RichText::new(meta.effects_summary)
                                        .font(crate::theme::font_ui_bold(ui.ctx(), 13.0))
                                        .color(color),
                                );
                            });
                    }
                    ui.separator();
                    ui.horizontal_wrapped(|ui| {
                        let gov_ministry = if is_gov {
                            person
                                .ministry
                                .filter(|m| *m != Ministry::HeadOfGovernment)
                        } else {
                            None
                        };
                        if let Some(ministry) = gov_ministry {
                            if theme::button(
                                ui,
                                "Revoca Incarico",
                                ButtonVariant::Danger,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                pending = Some(GovAction::Dismiss(ministry));
                            }
                            if theme::button(
                                ui,
                                "Sostituisci",
                                ButtonVariant::Secondary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                open_replace = person.ministry;
                            }
                        }
                        if is_gov && person.ministry.is_none() {
                            egui::ComboBox::from_id_salt("dossier_quick_ministry")
                                .selected_text(
                                    ministry_meta(gov_ui.dossier_ministry).short_label,
                                )
                                .show_ui(ui, |ui| {
                                    for ministry in
                                        crate::cabinet::MINISTRY_ORDER.iter().copied().skip(1)
                                    {
                                        ui.selectable_value(
                                            &mut gov_ui.dossier_ministry,
                                            ministry,
                                            ministry_meta(ministry).short_label,
                                        );
                                    }
                                });
                            if theme::button(
                                ui,
                                "Nomina",
                                ButtonVariant::Primary,
                                ButtonSize::Small,
                            )
                            .clicked()
                            {
                                pending = Some(GovAction::Appoint(
                                    gov_ui.dossier_ministry,
                                    person.id.clone(),
                                ));
                            }
                        }
                    });
                            });
                    });
                    let footer_idx = ui.painter().add(egui::Shape::Noop);
                    let footer = egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(20, 12))
                        .show(ui, |ui| {
                            ui.set_width(width - 40.0);
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button_sized_surface(
                                        ui,
                                        "Chiudi Dossier",
                                        ButtonVariant::Primary,
                                        ButtonSize::Medium,
                                        egui::vec2(124.0, 32.0),
                                        ButtonSurface::Standard,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        close_dossier = true;
                                    }
                                },
                            );
                        });
                    let footer_rect = footer.response.rect;
                    ui.painter().set(
                        footer_idx,
                        egui::Shape::rect_filled(
                            footer_rect,
                            egui::CornerRadius {
                                nw: 0,
                                ne: 0,
                                sw: 8,
                                se: 8,
                            },
                            egui::Color32::from_rgba_unmultiplied(13, 17, 22, 240),
                        ),
                    );
                    ui.painter().hline(
                        footer_rect.x_range(),
                        footer_rect.top() + 0.5,
                        egui::Stroke::new(1.0, crate::theme::BORDER_SUBTLE),
                    );
                });
            if let Some(ministry) = open_replace {
                gov_ui.candidate_search.clear();
                gov_ui.replace_ministry = Some(ministry);
                close_dossier = true;
            }
            if close_dossier {
                gov_ui.dossier = None;
            }
        }
    }

    if let Some(action) = pending {
        let message = match action {
            GovAction::Appoint(ministry, id) => {
                let message = run_cabinet(&world.5, day, economies, Some(ministry), Some(id), news);
                gov_ui.replace_ministry = None;
                message
            }
            GovAction::Dismiss(ministry) => {
                let message = run_cabinet(&world.5, day, economies, Some(ministry), None, news);
                gov_ui.replace_ministry = None;
                message
            }
            GovAction::Recruit(preferred) => run_recruit(&world.5, day, economies, preferred, news),
            GovAction::Directive(directive) => {
                run_directive(&world.5, day, economies, directive, news)
            }
            GovAction::IntelReport(target_iso) => {
                let mut nations = nation_slice(economies);
                match cabinet::intelligence_report(
                    &mut nations,
                    &world.3,
                    &world.2,
                    &target_iso,
                    world.5.player_government,
                    day,
                ) {
                    Ok((report, drafts)) => {
                        write_back(economies, &nations);
                        news.push_drafts(&drafts);
                        gov_ui.last_intel_report = Some(report.clone());
                        report
                    }
                    Err(err) => err,
                }
            }
            GovAction::Scandal(id, choice) => {
                run_scandal(&world.5, day, economies, &id, choice, news)
            }
        };
        notice.message = message;
    }
}
