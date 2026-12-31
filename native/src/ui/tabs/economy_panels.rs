//! Economy blocks that sit around the levers: last month's causes (#241),
//! quick packages and the sector investment plans (#243).

use super::*;
use crate::economy::{budget_rate_of, tax_rate_of, MAX_BOOST, PLAN_MONTHS, SECTOR_NAMES};

pub(crate) fn spend_hint(field: &str) -> &'static str {
    match field {
        "healthcare" => "Qualità degli ospedali; pesa su pensionati e famiglie.",
        "pensions" => "Assegni agli anziani: contano soprattutto per i pensionati.",
        "family_welfare" => "Assegni e bonus alle famiglie: famiglie e giovani.",
        "business_aid" => "Bonus e incentivi alle imprese: crescita e imprenditori.",
        "worker_welfare" => "Sostegni a chi lavora: contano per i lavoratori.",
        "education" => "Produttività futura, consenso giovani.",
        "infrastructure" => "Spinge la crescita del PIL e la logistica.",
        "defense" => "Forza militare e industria della difesa.",
        "research" => "Alta tecnologia, meno CO2, ambientalisti.",
        "security" => "Riduce i disordini e stabilizza le istituzioni.",
        _ => "",
    }
}

fn line(ui: &mut egui::Ui, text: impl Into<String>, color: egui::Color32) {
    ui.label(egui::RichText::new(text.into()).size(12.0).color(color));
}

/// What moved each figure at the last month close, heaviest cause first.
pub(crate) fn draw_month_report(ui: &mut egui::Ui, economy: &NationEconomy) {
    if economy.month_report.is_empty() {
        return;
    }
    crate::theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        crate::theme::section_title(ui, "Cosa ha pesato nell’ultimo mese");
        for metric in &economy.month_report {
            let money = metric.name == "Saldo mensile";
            let show = |value: f64| {
                if money {
                    format_signed_billions(value)
                } else {
                    format!("{value:+.1}")
                }
            };
            let level = |value: f64| {
                if money {
                    format_signed_billions(value)
                } else {
                    format!("{value:.1}%")
                }
            };
            line(
                ui,
                format!(
                    "{}: {} → {}",
                    metric.name,
                    level(metric.before),
                    level(metric.after)
                ),
                crate::theme::TEXT_PRIMARY,
            );
            let causes = metric
                .causes
                .iter()
                .take(3)
                .map(|(label, delta)| format!("{label} {}", show(*delta)))
                .collect::<Vec<_>>()
                .join(" · ");
            if !causes.is_empty() {
                line(ui, causes, crate::theme::TEXT_SECONDARY);
            }
        }
    });
}

struct MacroPkg {
    title: &'static str,
    desc: &'static str,
    deltas: &'static [(&'static str, f64, f64, f64)],
}

const PACKAGES: [MacroPkg; 4] = [
    MacroPkg {
        title: "Crescita e imprese",
        desc: "IRPEF -2, imposte sugli utili -2, infrastrutture +0,5",
        deltas: &[
            ("income", -2.0, 10.0, 55.0),
            ("corporate", -2.0, 8.0, 45.0),
            ("infrastructure", 0.5, 1.0, 9.0),
        ],
    },
    MacroPkg {
        title: "Scudo anti-spread",
        desc: "IVA +1, imposte sugli utili +1, pensioni -0,5, famiglie -0,3",
        deltas: &[
            ("vat", 1.0, 5.0, 30.0),
            ("corporate", 1.0, 8.0, 45.0),
            ("pensions", -0.5, 1.0, 16.0),
            ("family_welfare", -0.3, 0.2, 8.0),
        ],
    },
    MacroPkg {
        title: "Scudo bollette",
        desc: "Accise -5, IVA -1, patrimoniale +1,5",
        deltas: &[
            ("excise", -5.0, 0.0, 45.0),
            ("vat", -1.0, 5.0, 30.0),
            ("wealth", 1.5, 0.0, 15.0),
        ],
    },
    MacroPkg {
        title: "Spinta AI e difesa",
        desc: "Ricerca +1, difesa +0,8, accise +2",
        deltas: &[
            ("research", 1.0, 0.5, 7.0),
            ("defense", 0.8, 0.5, 10.0),
            ("excise", 2.0, 0.0, 45.0),
        ],
    },
];

/// A package only fills the draft: the dock lists every item and the total.
pub(crate) fn draw_packages(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    read_only: bool,
    notice: &mut SaveNotice,
    economy_ui: &mut EconomyUiState,
) {
    for pkg in &PACKAGES {
        let width = ui.available_width();
        let (rect, resp) = crate::theme::tile(ui, egui::vec2(width, 52.0));
        let font = |size| crate::theme::font_ui_regular(ui.ctx(), size);
        ui.painter().text(
            rect.left_top() + egui::vec2(12.0, 8.0),
            egui::Align2::LEFT_TOP,
            pkg.title,
            font(14.0),
            crate::theme::TEXT_PRIMARY,
        );
        ui.painter().text(
            rect.left_bottom() + egui::vec2(12.0, -8.0),
            egui::Align2::LEFT_BOTTOM,
            pkg.desc,
            font(12.0),
            crate::theme::TEXT_SECONDARY,
        );
        if !read_only && resp.clicked() {
            economy_ui.draft.clear();
            for &(field, delta, min, max) in pkg.deltas {
                let current = tax_rate_of(economy, field)
                    .or_else(|| budget_rate_of(economy, field))
                    .unwrap_or(0.0);
                let target = apply_quick_package_delta(current, delta, min, max);
                economy_ui.draft.set(field, target);
            }
            notice.message = format!(
                "Pacchetto '{}' caricato in bozza: controlla l'effetto e conferma.",
                pkg.title
            );
        }
        ui.add_space(4.0);
    }
}

pub(crate) fn draw_sectors(
    ui: &mut egui::Ui,
    economy: &NationEconomy,
    clock: &GameClock,
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    notice: &mut SaveNotice,
) {
    let government = world.campaign.player_government;
    // (sector, start it?) chosen this frame.
    let mut action = None;
    for (sector, name) in SECTOR_NAMES.iter().enumerate() {
        let resource = crate::economy::SECTOR_RESOURCES[sector];
        let balance = economy.resource(resource);
        let unit = crate::economy::RESOURCE_META[resource].unit;
        let cover = balance.production / balance.demand.max(0.1);
        let (state, color) = if cover < 0.95 {
            ("Debole", crate::theme::TEXT_DANGER)
        } else if cover > 1.05 {
            ("Forte", crate::theme::TEXT_OK)
        } else {
            ("In equilibrio", crate::theme::TEXT_SECONDARY)
        };
        let effect = match sector {
            0 => "Più prodotto: cibo meno caro e agricoltori più contenti.",
            1 => "Più prodotto: più crescita, occupazione e consenso dei lavoratori.",
            _ => "Più prodotto: bollette più basse e più energia da vendere.",
        };
        crate::theme::row().show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                line(ui, *name, crate::theme::TEXT_PRIMARY);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    line(ui, state, color);
                });
            });
            line(
                ui,
                format!(
                    "Produzione {:.0} {unit} su {:.0} richiesti · occupati circa {:.1} mln (stima) · sviluppo +{:.0}%",
                    balance.production,
                    balance.demand,
                    economy.sector_jobs_m(sector),
                    economy.sector_growth(sector) * 100.0,
                ),
                crate::theme::TEXT_SECONDARY,
            );
            line(ui, effect, crate::theme::TEXT_MUTED);
            let group = ["agricoltori", "lavoratori"].get(sector);
            let approval = group.map_or_else(String::new, |group| {
                format!(
                    " · consenso {group} {:+.1}",
                    economy.sector_approval_points(sector)
                )
            });
            line(
                ui,
                format!(
                    "Dagli investimenti: crescita {:+.2}{approval}",
                    economy.sector_growth_points(sector)
                ),
                crate::theme::TEXT_MUTED,
            );
            let plan = economy.sector_plan(sector);
            if let Some(plan) = plan {
                let steps = plan
                    .production
                    .iter()
                    .enumerate()
                    .map(|(month, value)| {
                        if month == 0 {
                            format!("avvio {value:.0}")
                        } else {
                            format!("m{month} {value:.0}")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" · ");
                line(ui, steps, crate::theme::TEXT_SECONDARY);
            }
            match plan.filter(|plan| plan.months_left > 0) {
                Some(plan) => {
                    line(
                        ui,
                        format!(
                            "Piano in corso: {} al mese, mese {} di {PLAN_MONTHS}",
                            format_billions(plan.monthly_cost_b),
                            PLAN_MONTHS - plan.months_left,
                        ),
                        crate::theme::ACCENT_BRASS,
                    );
                    if theme::button_enabled(
                        ui,
                        "Annulla piano",
                        ButtonVariant::Danger,
                        ButtonSize::Small,
                        government,
                    )
                    .on_hover_text("Le rate si fermano; quanto già costruito resta.")
                    .clicked()
                        && government
                    {
                        action = Some((sector, false));
                    }
                }
                None => {
                    let monthly = economy.sector_plan_cost_b();
                    let can = government
                        && economy.treasury_b >= monthly
                        && economy.sector_growth(sector) < MAX_BOOST;
                    if theme::button_enabled(
                        ui,
                        &format!(
                            "Investi: {} al mese per {PLAN_MONTHS} mesi",
                            format_billions(monthly)
                        ),
                        ButtonVariant::Secondary,
                        ButtonSize::Small,
                        can,
                    )
                    .on_disabled_hover_text(
                        "Serve il Governo, la cassa per la prima rata e margine di sviluppo.",
                    )
                    .clicked()
                        && can
                    {
                        action = Some((sector, true));
                    }
                }
            }
        });
        ui.add_space(4.0);
    }
    if let Some((sector, start)) = action {
        let player = world.player.iso();
        let mut nations = nation_slice(economies);
        match crate::economy::set_sector_plan(
            player,
            &mut nations,
            &world.market,
            &world.wars,
            &world.diplomacy,
            clock.day,
            sector,
            start,
        ) {
            Ok(message) => {
                write_back(economies, &nations);
                notice.message = message;
            }
            Err(message) => notice.message = message,
        }
    }
}
