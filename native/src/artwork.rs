//! Embedded HD War Room photography (banners, role cards, scenario cards) and
//! editorial UI thumbnails (Campaign & News categories).
//!
//! - High-definition banners (`1080×360`) and scenario/role cards (`720×405`)
//!   are embedded as compressed lossless PNGs in `native/assets/art_hd/` and
//!   decoded lazily via Bevy's built-in PNG decoder (zero extra dependencies).
//! - All banner and card rendering uses aspect-ratio-preserving center-crop UV
//!   mapping (`cover_uv`) so photographs stay razor-sharp and NEVER stretch.

use bevy::asset::RenderAssetUsages;
use bevy::image::{CompressedImageFormats, ImageFormat, ImageSampler, ImageType};
use bevy_egui::egui;

pub const BANNER_HD_W: usize = 1080;
pub const BANNER_HD_H: usize = 360;
pub const CARD_HD_W: usize = 720;
pub const CARD_HD_H: usize = 405;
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
    RoleGovernment,
    RoleOpposition,
    ScenarioSandbox,
    ScenarioEnergy,
    ScenarioAi,
    ScenarioDebt,
    ScenarioStorm,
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
    pub const ALL: [Self; 27] = [
        Self::WarBanner,
        Self::IntelBanner,
        Self::PolBanner,
        Self::EconomyBanner,
        Self::EnergyBanner,
        Self::WorldBanner,
        Self::DiplomacyBanner,
        Self::GovernmentBanner,
        Self::StartBanner,
        Self::RoleGovernment,
        Self::RoleOpposition,
        Self::ScenarioSandbox,
        Self::ScenarioEnergy,
        Self::ScenarioAi,
        Self::ScenarioDebt,
        Self::ScenarioStorm,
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

    pub fn for_scenario(scenario: crate::nexus::ScenarioId) -> Self {
        use crate::nexus::ScenarioId;
        match scenario {
            ScenarioId::Sandbox2026 => Self::ScenarioSandbox,
            ScenarioId::EnergyCrisis2026 => Self::ScenarioEnergy,
            ScenarioId::AiSovereigntyRace => Self::ScenarioAi,
            ScenarioId::DebtRescue => Self::ScenarioDebt,
            ScenarioId::GlobalStorm => Self::ScenarioStorm,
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
            | Self::StartBanner => [BANNER_HD_W, BANNER_HD_H],
            Self::RoleGovernment
            | Self::RoleOpposition
            | Self::ScenarioSandbox
            | Self::ScenarioEnergy
            | Self::ScenarioAi
            | Self::ScenarioDebt
            | Self::ScenarioStorm => [CARD_HD_W, CARD_HD_H],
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
            Self::RoleGovernment => "role_government",
            Self::RoleOpposition => "role_opposition",
            Self::ScenarioSandbox => "scenario_sandbox",
            Self::ScenarioEnergy => "scenario_energy",
            Self::ScenarioAi => "scenario_ai",
            Self::ScenarioDebt => "scenario_debt",
            Self::ScenarioStorm => "scenario_storm",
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

    /// Returns embedded HD PNG bytes for crisp photographic banners & cards,
    /// or `None` for legacy raw RGBA thumbnails.
    pub fn hd_png(self) -> Option<&'static [u8]> {
        match self {
            Self::WarBanner => Some(include_bytes!("../assets/art_hd/war_banner.png")),
            Self::IntelBanner => Some(include_bytes!("../assets/art_hd/intel_banner.png")),
            Self::PolBanner => Some(include_bytes!("../assets/art_hd/pol_banner.png")),
            Self::EconomyBanner => Some(include_bytes!("../assets/art_hd/economy_banner.png")),
            Self::EnergyBanner => Some(include_bytes!("../assets/art_hd/energy_banner.png")),
            Self::WorldBanner | Self::DiplomacyBanner => {
                Some(include_bytes!("../assets/art_hd/world_banner.png"))
            }
            Self::GovernmentBanner => {
                Some(include_bytes!("../assets/art_hd/government_banner.png"))
            }
            Self::StartBanner => Some(include_bytes!("../assets/art_hd/start_banner.png")),
            Self::RoleGovernment => Some(include_bytes!("../assets/art_hd/role_government.png")),
            Self::RoleOpposition => Some(include_bytes!("../assets/art_hd/role_opposition.png")),
            Self::ScenarioSandbox => Some(include_bytes!("../assets/art_hd/scenario_sandbox.png")),
            Self::ScenarioEnergy => Some(include_bytes!("../assets/art_hd/scenario_energy.png")),
            Self::ScenarioAi => Some(include_bytes!("../assets/art_hd/scenario_ai.png")),
            Self::ScenarioDebt => Some(include_bytes!("../assets/art_hd/scenario_debt.png")),
            Self::ScenarioStorm => Some(include_bytes!("../assets/art_hd/scenario_storm.png")),
            _ => None,
        }
    }

    pub fn rgba(self) -> &'static [u8] {
        match self {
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
            _ => &[],
        }
    }
}

fn decode_hd_png(png: &[u8]) -> Option<([usize; 2], Vec<u8>)> {
    let image = bevy::image::Image::from_buffer(
        png,
        ImageType::Format(ImageFormat::Png),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::Default,
        RenderAssetUsages::MAIN_WORLD,
    )
    .ok()?;
    let rgba = image.convert(bevy::render::render_resource::TextureFormat::Rgba8UnormSrgb)?;
    let w = rgba.width() as usize;
    let h = rgba.height() as usize;
    let bytes = rgba.data?;
    if bytes.len() == w * h * 4 {
        Some(([w, h], bytes))
    } else {
        None
    }
}

/// Computes aspect-ratio-preserving `object-fit: cover` UV coordinates so a
/// source texture `(src_w, src_h)` fills `(dst_w, dst_h)` without EVER
/// stretching horizontally or vertically.
pub fn cover_uv(src_w: f32, src_h: f32, dst_w: f32, dst_h: f32) -> egui::Rect {
    if src_w <= 0.0 || src_h <= 0.0 || dst_w <= 0.0 || dst_h <= 0.0 {
        return egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0));
    }
    let src_aspect = src_w / src_h;
    let dst_aspect = dst_w / dst_h;
    if dst_aspect > src_aspect {
        // Destination is wider than source -> crop top/bottom symmetrically.
        let v_span = (src_aspect / dst_aspect).clamp(0.05, 1.0);
        let v_pad = (1.0 - v_span) * 0.5;
        egui::Rect::from_min_max(egui::pos2(0.0, v_pad), egui::pos2(1.0, 1.0 - v_pad))
    } else {
        // Destination is taller than source -> crop left/right symmetrically.
        let u_span = (dst_aspect / src_aspect).clamp(0.05, 1.0);
        let u_pad = (1.0 - u_span) * 0.5;
        egui::Rect::from_min_max(egui::pos2(u_pad, 0.0), egui::pos2(1.0 - u_pad, 1.0))
    }
}

/// Returns (or uploads once) the egui texture handle for `key`, cached in `ctx.data`.
pub fn texture_for(ctx: &egui::Context, key: ArtKey) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("geonexus_art_texture", key.id_str()));
    if let Some(handle) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(handle);
    }
    let (dims, bytes) = if let Some(png) = key.hd_png() {
        decode_hd_png(png)?
    } else {
        let dims = key.dimensions();
        let rgba = key.rgba();
        if rgba.len() != dims[0] * dims[1] * 4 {
            return None;
        }
        (dims, rgba.to_vec())
    };
    let image = egui::ColorImage::from_rgba_unmultiplied(dims, &bytes);
    let handle = ctx.load_texture(
        format!("art_{}", key.id_str()),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

/// Paints an embedded artwork inside `rect` with `object-fit: cover` (zero
/// distortion/stretching) and optional rounded border.
pub fn paint_art_cover(
    ctx: &egui::Context,
    painter: &egui::Painter,
    key: ArtKey,
    rect: egui::Rect,
    radius: egui::CornerRadius,
) {
    if let Some(tex) = texture_for(ctx, key) {
        let sz = tex.size_vec2();
        let uv = cover_uv(sz.x, sz.y, rect.width(), rect.height());
        let mut mesh = egui::epaint::Mesh::with_texture(tex.id());
        mesh.add_rect_with_uv(rect, uv, egui::Color32::WHITE);
        // Clip cleanly using painter.image when corners are small or direct image with uv.
        painter.image(tex.id(), rect, uv, egui::Color32::WHITE);
        let _ = (mesh, radius);
    } else {
        painter.rect_filled(rect, radius, crate::theme::BG_CARD);
    }
}

/// Draw a full-width HD framed header banner with aspect-ratio-preserving crop
/// (zero stretching) and overlaid bold title & subtitle over a smooth vignette.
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

    paint_art_cover(ui.ctx(), painter, key, rect, radius);

    // Smooth dark bottom vignette so title & subtitle stay ultra-legible
    // while preserving full clarity of the crisp 1080p-grade photograph above.
    let grad_rect = egui::Rect::from_min_max(
        egui::pos2(rect.left(), rect.top() + rect.height() * 0.20),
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
        egui::Color32::from_rgba_unmultiplied(10, 14, 20, 22),
        egui::Color32::from_rgba_unmultiplied(8, 11, 17, 232),
    ));
    // Subtle top accent sheen hairline uniting all tab banners.
    painter.hline(
        (rect.left() + 8.0)..=(rect.right() - 8.0),
        rect.top() + 1.5,
        egui::Stroke::new(
            1.2,
            egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 150),
        ),
    );
    let tr = egui::pos2(rect.right() - 10.0, rect.top() + 10.0);
    let tick = egui::Stroke::new(
        1.0,
        egui::Color32::from_rgba_unmultiplied(accent.r(), accent.g(), accent.b(), 120),
    );
    painter.line_segment([tr, egui::pos2(tr.x - 10.0, tr.y)], tick);
    painter.line_segment([tr, egui::pos2(tr.x, tr.y + 10.0)], tick);

    // Left brass/accent bar and crisp editorial typography.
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
    paint_art_cover(ui.ctx(), painter, key, rect, radius);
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
            let tex = texture_for(&ctx, key).unwrap_or_else(|| panic!("{key:?} failed to load"));
            assert_eq!(tex.size(), [w, h], "{key:?} decoded size mismatch");
        }
        assert_eq!(ArtKey::news_for_category("ai"), ArtKey::NewsAi);
        assert_eq!(ArtKey::news_for_category("war"), ArtKey::NewsWar);
        assert_eq!(ArtKey::news_for_category("economy"), ArtKey::NewsEconomy);
        // Zero-stretch cover UV stays strictly within [0, 1] and preserves aspect ratio.
        let wide_crop = cover_uv(1080.0, 360.0, 620.0, 122.0);
        assert!(wide_crop.min.y > 0.0 && wide_crop.max.y < 1.0);
        assert!((wide_crop.min.x - 0.0).abs() < 1e-6 && (wide_crop.max.x - 1.0).abs() < 1e-6);
    }
}
