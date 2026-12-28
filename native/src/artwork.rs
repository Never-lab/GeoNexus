//! Embedded AI-generated editorial & tactical UI artwork (War, Intelligence,
//! and News category thumbnails including Intelligenza Artificiale).
//!
//! Stored as raw RGBA8888 buffers in `native/assets/art_rgba/` and embedded
//! via `include_bytes!` so the standalone release EXE needs zero external files
//! or runtime image decoders.

use bevy_egui::egui;

pub const BANNER_W: usize = 360;
pub const BANNER_H: usize = 120;
pub const THUMB_W: usize = 160;
pub const THUMB_H: usize = 90;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ArtKey {
    WarBanner,
    IntelBanner,
    PolBanner,
    EconomyBanner,
    EnergyBanner,
    WorldBanner,
    DiplomacyBanner,
    GovernmentBanner,
    StartBanner,
    PolRally,
    PolTv,
    PolSocial,
    PolParliament,
    NewsWar,
    NewsIntel,
    NewsEconomy,
    NewsPolitics,
    NewsEnergy,
    NewsDiplomacy,
    NewsAi,
}

impl ArtKey {
    #[cfg(test)]
    pub const ALL: [Self; 20] = [
        Self::WarBanner,
        Self::IntelBanner,
        Self::PolBanner,
        Self::EconomyBanner,
        Self::EnergyBanner,
        Self::WorldBanner,
        Self::DiplomacyBanner,
        Self::GovernmentBanner,
        Self::StartBanner,
        Self::PolRally,
        Self::PolTv,
        Self::PolSocial,
        Self::PolParliament,
        Self::NewsWar,
        Self::NewsIntel,
        Self::NewsEconomy,
        Self::NewsPolitics,
        Self::NewsEnergy,
        Self::NewsDiplomacy,
        Self::NewsAi,
    ];

    pub fn news_for_category(category: &str) -> Self {
        match category {
            "war" => Self::NewsWar,
            "intelligence" => Self::NewsIntel,
            "economy" => Self::NewsEconomy,
            "energy" => Self::NewsEnergy,
            "diplomacy" => Self::NewsDiplomacy,
            "ai" => Self::NewsAi,
            _ => Self::NewsPolitics,
        }
    }

    pub fn dimensions(self) -> [usize; 2] {
        match self {
            Self::WarBanner
            | Self::IntelBanner
            | Self::PolBanner
            | Self::EconomyBanner
            | Self::EnergyBanner
            | Self::WorldBanner
            | Self::DiplomacyBanner
            | Self::GovernmentBanner
            | Self::StartBanner => [BANNER_W, BANNER_H],
            _ => [THUMB_W, THUMB_H],
        }
    }

    pub fn id_str(self) -> &'static str {
        match self {
            Self::WarBanner => "war_banner",
            Self::IntelBanner => "intel_banner",
            Self::PolBanner => "pol_banner",
            Self::EconomyBanner => "economy_banner",
            Self::EnergyBanner => "energy_banner",
            Self::WorldBanner => "world_banner",
            Self::DiplomacyBanner => "diplomacy_banner",
            Self::GovernmentBanner => "government_banner",
            Self::StartBanner => "start_banner",
            Self::PolRally => "pol_rally",
            Self::PolTv => "pol_tv",
            Self::PolSocial => "pol_social",
            Self::PolParliament => "pol_parliament",
            Self::NewsWar => "news_war",
            Self::NewsIntel => "news_intel",
            Self::NewsEconomy => "news_economy",
            Self::NewsPolitics => "news_politics",
            Self::NewsEnergy => "news_energy",
            Self::NewsDiplomacy => "news_diplomacy",
            Self::NewsAi => "news_ai",
        }
    }

    pub fn rgba(self) -> &'static [u8] {
        match self {
            Self::WarBanner => include_bytes!("../assets/art_rgba/war_banner.rgba"),
            Self::IntelBanner => include_bytes!("../assets/art_rgba/intel_banner.rgba"),
            Self::PolBanner => include_bytes!("../assets/art_rgba/pol_banner.rgba"),
            Self::EconomyBanner => include_bytes!("../assets/art_rgba/economy_banner.rgba"),
            Self::EnergyBanner => include_bytes!("../assets/art_rgba/energy_banner.rgba"),
            Self::WorldBanner => include_bytes!("../assets/art_rgba/world_banner.rgba"),
            Self::DiplomacyBanner => include_bytes!("../assets/art_rgba/diplomacy_banner.rgba"),
            Self::GovernmentBanner => include_bytes!("../assets/art_rgba/government_banner.rgba"),
            Self::StartBanner => include_bytes!("../assets/art_rgba/start_banner.rgba"),
            Self::PolRally => include_bytes!("../assets/art_rgba/pol_rally.rgba"),
            Self::PolTv => include_bytes!("../assets/art_rgba/pol_tv.rgba"),
            Self::PolSocial => include_bytes!("../assets/art_rgba/pol_social.rgba"),
            Self::PolParliament => include_bytes!("../assets/art_rgba/pol_parliament.rgba"),
            Self::NewsWar => include_bytes!("../assets/art_rgba/news_war.rgba"),
            Self::NewsIntel => include_bytes!("../assets/art_rgba/news_intel.rgba"),
            Self::NewsEconomy => include_bytes!("../assets/art_rgba/news_economy.rgba"),
            Self::NewsPolitics => include_bytes!("../assets/art_rgba/news_politics.rgba"),
            Self::NewsEnergy => include_bytes!("../assets/art_rgba/news_energy.rgba"),
            Self::NewsDiplomacy => include_bytes!("../assets/art_rgba/news_diplomacy.rgba"),
            Self::NewsAi => include_bytes!("../assets/art_rgba/news_ai.rgba"),
        }
    }
}

/// Returns (or uploads once) the egui texture handle for `key`, cached in `ctx.data`.
pub fn texture_for(ctx: &egui::Context, key: ArtKey) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("geonexus_art_texture", key.id_str()));
    if let Some(handle) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(handle);
    }
    let dims = key.dimensions();
    let rgba = key.rgba();
    if rgba.len() != dims[0] * dims[1] * 4 {
        return None;
    }
    let image = egui::ColorImage::from_rgba_unmultiplied(dims, rgba);
    let handle = ctx.load_texture(
        format!("art_{}", key.id_str()),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Draw a full-width widescreen framed header banner with overlaid bold title
/// & subtitle over a dark bottom gradient vignette.
pub fn draw_header_banner(
    ui: &mut egui::Ui,
    key: ArtKey,
    height: f32,
    title: &str,
    subtitle: &str,
    accent: egui::Color32,
) {
    let width = ui.available_width().max(120.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    let radius = egui::CornerRadius::same(crate::theme::RADIUS_LG);

    if let Some(tex) = texture_for(ui.ctx(), key) {
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    } else {
        painter.rect_filled(rect, radius, crate::theme::BG_CARD);
    }

    // Smooth multi-stop dark vignette gradient (no harsh horizontal band seam)
    // so all War Room tab banners share one cohesive editorial frame.
    let grad_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.12),
        rect.max,
    );
    painter.add(crate::theme::vertical_gradient_shape(
        grad_rect,
        egui::CornerRadius {
            nw: 0,
            ne: 0,
            sw: crate::theme::RADIUS_LG,
            se: crate::theme::RADIUS_LG,
        },
        egui::Color32::from_rgba_unmultiplied(11, 15, 22, 42),
        egui::Color32::from_rgba_unmultiplied(8, 12, 18, 228),
    ));
    // Subtle top accent sheen hairline uniting all tab banners.
    painter.hline(
        (rect.left() + 8.0)..=(rect.right() - 8.0),
        rect.top() + 1.5,
        egui::Stroke::new(
            1.2,
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 140),
        ),
    );
    // Subtle corner tactical tick marks in top-right for War Room polish.
    let tr = egui::pos2(rect.right() - 10.0, rect.top() + 10.0);
    let tick = egui::Stroke::new(
        1.0,
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 110),
    );
    painter.line_segment([tr, egui::pos2(tr.x - 10.0, tr.y)], tick);
    painter.line_segment([tr, egui::pos2(tr.x, tr.y + 10.0)], tick);

    // Subtle left brass/accent bar and crisp card border.
    painter.rect_filled(
        egui::Rect::from_min_max(
            egui::pos2(rect.left() + 10.0, rect.bottom() - 46.0),
            egui::pos2(rect.left() + 13.5, rect.bottom() - 10.0),
        ),
        egui::CornerRadius::same(2),
        accent,
    );
    painter.text(
        egui::pos2(rect.left() + 21.0, rect.bottom() - 44.0),
        egui::Align2::LEFT_TOP,
        title,
        crate::theme::font_ui_bold(ui.ctx(), 16.5),
        crate::theme::TEXT_PRIMARY,
    );
    painter.text(
        egui::pos2(rect.left() + 21.0, rect.bottom() - 24.0),
        egui::Align2::LEFT_TOP,
        subtitle,
        crate::theme::font_ui_regular(ui.ctx(), 12.5),
        crate::theme::TEXT_SECONDARY,
    );
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(1.2, crate::theme::BORDER_STRONG),
        egui::StrokeKind::Inside,
    );
}

/// Draw a crisp framed 16:9 editorial thumbnail for any embedded artwork key.
pub fn draw_art_thumbnail(
    ui: &mut egui::Ui,
    key: ArtKey,
    width: f32,
    height: f32,
    border: egui::Color32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    let radius = egui::CornerRadius::same(6);
    if let Some(tex) = texture_for(ui.ctx(), key) {
        painter.image(
            tex.id(),
            rect,
            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
            egui::Color32::WHITE,
        );
    } else {
        painter.rect_filled(rect, radius, crate::theme::BG_INPUT);
    }
    painter.rect_stroke(
        rect,
        radius,
        egui::Stroke::new(1.1, border),
        egui::StrokeKind::Inside,
    );
}

/// Draw a crisp framed 16:9 editorial thumbnail for a News card.
pub fn draw_news_thumbnail(ui: &mut egui::Ui, category: &str, width: f32, height: f32) {
    draw_art_thumbnail(
        ui,
        ArtKey::news_for_category(category),
        width,
        height,
        crate::theme::BORDER_MEDIUM,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_editorial_artwork_has_exact_rgba_dimensions_and_loads_cleanly() {
        let ctx = egui::Context::default();
        for key in ArtKey::ALL {
            let [w, h] = key.dimensions();
            assert_eq!(key.rgba().len(), w * h * 4, "{key:?} RGBA length mismatch");
            assert!(texture_for(&ctx, key).is_some());
        }
        assert_eq!(ArtKey::news_for_category("ai"), ArtKey::NewsAi);
        assert_eq!(ArtKey::news_for_category("war"), ArtKey::NewsWar);
        assert_eq!(ArtKey::news_for_category("economy"), ArtKey::NewsEconomy);
    }
}
