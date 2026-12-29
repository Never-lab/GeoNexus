//! Credits & licences shown in the "Crediti" settings tab.
//!
//! The crate notices are generated from `Cargo.lock` by
//! `tools/generate_third_party_licenses.py`; rerun it when dependencies change.

use std::sync::OnceLock;

use bevy_egui::egui;

use crate::theme;

const THIRD_PARTY: &str = include_str!("../assets/licenses/THIRD-PARTY-LICENSES.txt");
const OFL: &str = include_str!("../assets/licenses/OFL-1.1.txt");
const CC0: &str = include_str!("assets/models/LICENSE-CC0-1.0.txt");

/// `(section, [(what, who / licence)])`.
const SECTIONS: &[(&str, &[(&str, &str)])] = &[
    (
        "GEONEXUS",
        &[
            (
                "Sviluppo",
                "JustKaneki (Never-lab) e andreimariocojocaru.",
            ),
            (
                "Opera di fantasia",
                "Politici, ritratti, scenari ed eventi sono inventati. Ogni somiglianza con persone reali è puramente casuale.",
            ),
        ],
    ),
    (
        "ILLUSTRAZIONI",
        &[
            (
                "Ritratti, banner, scenari e miniature",
                "Immagini originali GeoNexus, create con l'assistenza dell'IA. Non ritraggono persone, luoghi o marchi reali.",
            ),
            (
                "Texture della Terra",
                "Blue Marble: Next Generation, Reto Stöckli / NASA Earth Observatory (pubblico dominio). La NASA non sponsorizza né approva questo gioco.",
            ),
            (
                "Confini e regioni",
                "Made with Natural Earth (pubblico dominio).",
            ),
        ],
    ),
    (
        "MODELLI 3D",
        &[
            (
                "Centrali, città, data center, porto, cantiere, portaerei, aereo di linea e droni",
                "Modelli originali GeoNexus.",
            ),
            (
                "Kenney (kenney.nl)",
                "Watercraft Kit, Space Kit. CC0 1.0.",
            ),
            ("Quaternius", "Animated Tanks. CC0 1.0."),
        ],
    ),
    (
        "CARATTERI E MOTORE",
        &[
            (
                "Inter",
                "Copyright 2016 The Inter Project Authors. SIL Open Font License 1.1.",
            ),
            (
                "Noto Serif",
                "Copyright 2022 The Noto Project Authors. SIL Open Font License 1.1.",
            ),
            (
                "Bevy, egui e librerie Rust",
                "Elenco completo e testi delle licenze qui sotto.",
            ),
        ],
    ),
];

/// Every licence text, split into lines once so the viewer can virtualise them.
fn license_lines() -> &'static [&'static str] {
    static LINES: OnceLock<Vec<&'static str>> = OnceLock::new();
    LINES.get_or_init(|| {
        THIRD_PARTY
            .lines()
            .chain(["", "INTER, NOTO SERIF", ""])
            .chain(OFL.lines())
            .chain(["", "KENNEY, KAYKIT, QUATERNIUS", ""])
            .chain(CC0.lines())
            .collect()
    })
}

pub fn draw_credits_tab(ui: &mut egui::Ui) {
    let heading = |ui: &mut egui::Ui, text: &str| {
        ui.label(
            egui::RichText::new(text)
                .font(theme::font_ui_bold(ui.ctx(), 11.0))
                .color(theme::ACCENT_BRASS),
        );
        ui.add_space(4.0);
    };
    for (section, entries) in SECTIONS {
        heading(ui, section);
        for (what, detail) in *entries {
            ui.label(
                egui::RichText::new(*what)
                    .font(theme::font_ui_bold(ui.ctx(), 12.5))
                    .color(theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(*detail)
                    .font(theme::font_ui_regular(ui.ctx(), 12.0))
                    .color(theme::TEXT_SECONDARY),
            );
            ui.add_space(5.0);
        }
        ui.add_space(8.0);
    }

    heading(ui, "TESTI DELLE LICENZE");
    let lines = license_lines();
    egui::Frame::new()
        .fill(theme::BG_INPUT)
        .stroke(egui::Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(egui::CornerRadius::same(theme::RADIUS_SM))
        .inner_margin(egui::Margin::same(8))
        .show(ui, |ui| {
            let font = egui::FontId::monospace(10.0);
            let row_height = ui
                .painter()
                .layout_no_wrap("X".into(), font.clone(), theme::TEXT_MUTED)
                .size()
                .y;
            egui::ScrollArea::both()
                .id_salt("credits-licenses")
                .max_height(240.0)
                .auto_shrink([false, false])
                .show_rows(ui, row_height, lines.len(), |ui, range| {
                    for line in &lines[range] {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(*line)
                                    .font(font.clone())
                                    .color(theme::TEXT_SECONDARY),
                            )
                            .extend(),
                        );
                    }
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notices_cover_every_direct_dependency_and_asset_license() {
        for name in [
            "bevy",
            "bevy_egui",
            "egui",
            "geo",
            "geojson",
            "serde",
            "serde_json",
        ] {
            assert!(
                THIRD_PARTY
                    .lines()
                    .any(|l| l.starts_with(&format!("{name} ")) && l.contains(" - ")),
                "{name} missing: rerun tools/generate_third_party_licenses.py"
            );
        }
        assert!(OFL.contains("SIL OPEN FONT LICENSE Version 1.1"));
        assert!(CC0.contains("CC0 1.0 Universal"));
        assert!(license_lines().len() > 1000);
    }

    #[test]
    fn credits_tab_draws_only_the_visible_license_rows() {
        let ctx = egui::Context::default();
        theme::ensure_cartographic_fonts(&ctx);
        let mut shapes = 0;
        for _ in 0..2 {
            let mut output = ctx.run_ui(egui::RawInput::default(), draw_credits_tab);
            output.textures_delta.clear();
            shapes = output.shapes.len();
        }
        assert!(shapes > 20 && shapes < 1000, "{shapes} shapes");
    }
}
