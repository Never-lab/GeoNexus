//! War-room egui theme ported from `src/styles/theme.css` / `layout.css`.
//!
//! `apply_theme` is the single source of truth for the egui style and is
//! re-applied once per frame before the panels are drawn (`ui.rs`). Tokens
//! and the reusable button/input API below are consumed by `ui.rs` and
//! `modals.rs` so menu, modals and HUD share the same `.btn` system.
//!
//! egui `Visuals` limits vs CSS, applied faithfully where possible:
//! - Buttons are flat: one brass primary action, one neutral surface for all
//!   the others. The button API shades pressed fills and shifts the content
//!   down 1px; `active.weak_bg_fill` is the darker fill for `ui.button`.
//! - Slider rail and handle share `WidgetVisuals::bg_fill` in egui: the
//!   inactive fill is the brass rail tint (CSS gradient start), hovered is
//!   the CSS thumb-hover colour and active is solid brass. The same fill
//!   tints checkbox/radio boxes and the thin scrollbar handle.
//! - Selectable-label selected text/border share `selection.stroke`:
//!   solid brass is used (CSS inset border is brass at 0.45 alpha and its
//!   text is #f0e6cc, exposed as `SELECTED_TEXT` for rich-text overrides).
//! - CSS shadows/bevel (`--shadow-glass`, `--shadow-modal`, `--bevel-top`)
//!   map approximately to egui `window_shadow`/`popup_shadow` and
//!   the inset top bevel has no egui equivalent and is dropped.

use bevy_egui::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};

use crate::icons::{self, Icon};
use crate::skin::{self, Skin};

// --- Backgrounds (theme.css:7-15) -------------------------------------------

/// `--bg-void` #12171d (theme.css:7).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BG_VOID: Color32 = Color32::from_rgb(18, 23, 29);
/// `--bg-deep` #151b22 (theme.css:8).
pub const BG_DEEP: Color32 = Color32::from_rgb(21, 27, 34);
/// Panel surface #12171d, opaque so the map never reads through text.
pub const BG_PANEL: Color32 = Color32::from_rgb(18, 23, 29);
/// `--bg-panel-solid` #161b22 (theme.css:10).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BG_PANEL_SOLID: Color32 = Color32::from_rgb(22, 27, 34);
/// `--bg-card` rgba(25,31,39,0.94) (theme.css:12).
pub const BG_CARD: Color32 = Color32::from_rgba_unmultiplied_const(25, 31, 39, 240);
/// `--bg-card-hover` rgba(34,41,51,0.97) (theme.css:13).
pub const BG_CARD_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(34, 41, 51, 247);
/// `--bg-input` rgba(15,19,24,0.96) (theme.css:14).
pub const BG_INPUT: Color32 = Color32::from_rgba_unmultiplied_const(15, 19, 24, 245);
/// `--bg-glass-subtle` rgba(20,25,32,0.94) (theme.css:15).
#[allow(dead_code)]
pub const BG_GLASS_SUBTLE: Color32 = Color32::from_rgba_unmultiplied_const(20, 25, 32, 240);

// --- Borders (theme.css:18-20) ----------------------------------------------

/// Hairline between ledger rows and sections, rgba(154,165,177,0.12).
pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 30);
/// `--border-medium` rgba(170,180,192,0.28) (theme.css:19).
pub const BORDER_MEDIUM: Color32 = Color32::from_rgba_unmultiplied_const(170, 180, 192, 71);
/// `--border-strong` rgba(200,174,116,0.45), antique brass (theme.css:20).
pub const BORDER_STRONG: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 115);

// --- Text (theme.css:23-25) -------------------------------------------------

/// `--text-primary` #ece7da (theme.css:23).
pub const TEXT_PRIMARY: Color32 = Color32::from_rgb(236, 231, 218);
/// `--text-secondary` #b4bfcb (theme.css:24).
pub const TEXT_SECONDARY: Color32 = Color32::from_rgb(180, 191, 203);
/// `--text-muted` #94a1af (theme.css:25).
pub const TEXT_MUTED: Color32 = Color32::from_rgb(148, 161, 175);

// --- Accents (theme.css:28-33) ----------------------------------------------

/// `--accent-cyan` #c8ae74, primary command brass (theme.css:28).
pub const ACCENT_BRASS: Color32 = Color32::from_rgb(200, 174, 116);
/// `--accent-steel` #7d9cb5 (theme.css:29).
pub const ACCENT_STEEL: Color32 = Color32::from_rgb(125, 156, 181);
/// Meter fill when nothing needs attention; colour is reserved for problems.
pub const METER_NEUTRAL: Color32 = Color32::from_rgb(138, 151, 165);
/// `--accent-emerald` #6ea87d (theme.css:30).
pub const ACCENT_EMERALD: Color32 = Color32::from_rgb(110, 168, 125);
/// `--accent-amber` #c99d50 (theme.css:31).
pub const ACCENT_AMBER: Color32 = Color32::from_rgb(201, 157, 80);
/// `--accent-crimson` #c25d5d (theme.css:32).
pub const ACCENT_CRIMSON: Color32 = Color32::from_rgb(194, 93, 93);
/// `--accent-violet` #9588a8 (theme.css:33).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const ACCENT_VIOLET: Color32 = Color32::from_rgb(149, 136, 168);

// --- Soft alpha tints (theme.css:36-40) -------------------------------------

/// `--violet-soft` rgba(149,136,168,0.15) (theme.css:40).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const VIOLET_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(149, 136, 168, 38);

// --- Buttons (theme.css:245-330) --------------------------------------------

/// Neutral button surface shared by every non-primary variant.
pub const BUTTON_BG: Color32 = Color32::from_rgb(33, 40, 49);
/// Hovered neutral button surface.
pub const BUTTON_BG_HOVER: Color32 = Color32::from_rgb(45, 54, 65);
/// `.button:hover` border rgba(170,180,192,0.50).
#[allow(dead_code)]
pub const BUTTON_HOVER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(170, 180, 192, 128);
/// Pressed `.btn` fill (CSS only translates 1px; we also darken the surface).
pub const BUTTON_BG_PRESSED: Color32 = Color32::from_rgba_unmultiplied_const(22, 27, 34, 245);
/// `.btn-danger` text #dfa0a0 (theme.css:323).
pub const BUTTON_DANGER_TEXT: Color32 = Color32::from_rgb(223, 160, 160);
/// Dark label on the brass primary action (contrast above 8:1).
pub const BUTTON_PRIMARY_TEXT: Color32 = Color32::from_rgb(23, 18, 8);

// --- Selection, slider, scrollbar (theme.css:543-567, 699-702; 159-181) -----

/// Active tab/segment background rgba(200,174,116,0.18) (theme.css:699).
pub const SELECTED_BG: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 46);
/// Active tab text #f0e6cc (theme.css:700).
pub const SELECTED_TEXT: Color32 = Color32::from_rgb(240, 230, 204);
/// Slider rail gradient start rgba(200,174,116,0.36) (theme.css:543).
pub const SLIDER_TRACK: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 92);
/// Slider thumb hover #dfd0a6 (theme.css:566).
pub const SLIDER_HANDLE_HOVER: Color32 = Color32::from_rgb(223, 208, 166);
/// Scrollbar thumb rgba(148,163,184,0.24) (theme.css:175), for custom scroll areas.
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const SCROLLBAR_THUMB: Color32 = Color32::from_rgba_unmultiplied_const(148, 163, 184, 61);
/// Scrollbar thumb hover rgba(200,174,116,0.48) (theme.css:180).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const SCROLLBAR_THUMB_HOVER: Color32 =
    Color32::from_rgba_unmultiplied_const(200, 174, 116, 122);

// --- Semantic status, HUD chrome and rail/ticker tokens --------------------
// Sources: layout.css:323-545 (HUD chips, date box, speed controls),
// 548-628 (nav rail), 630-720 (command drawer), 907-1106 (dock, ticker).

/// Chrome surface #12171d (HUD, rail, drawer, ticker), opaque like `BG_PANEL`.
pub const BG_CHROME: Color32 = Color32::from_rgb(18, 23, 29);
/// Active pill/segment outline rgba(200,174,116,0.50) (`.nav-rail-btn.active`).
pub const SELECTED_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 128);

/// Positive KPI/feedback text #84c294 (`.tone-positive`).
pub const TEXT_OK: Color32 = Color32::from_rgb(0x84, 0xc2, 0x94);
/// Neutral/caution KPI text #dec084 (`.tone-neutral`).
pub const TEXT_WARN: Color32 = Color32::from_rgb(0xde, 0xc0, 0x84);
/// Negative KPI/feedback text #e07b7b (`.tone-negative`).
pub const TEXT_DANGER: Color32 = Color32::from_rgb(0xe0, 0x7b, 0x7b);
/// Critical ticker/title text #fda4af (`.severity-critical`).
pub const TEXT_CRITICAL: Color32 = Color32::from_rgb(0xfd, 0xa4, 0xaf);
/// Crimson accent legible on dark surfaces #f0b8b8.
pub const ACCENT_CRIMSON_TEXT: Color32 = Color32::from_rgb(0xf0, 0xb8, 0xb8);

/// Floating card outline rgba(170,180,192,0.14).
pub const BORDER_GLASS: Color32 = Color32::from_rgba_unmultiplied_const(170, 180, 192, 36);
/// Map legend label #d8d2c3 (`.map-legend` inline label).
pub const MAP_LEGEND_LABEL: Color32 = Color32::from_rgb(0xd8, 0xd2, 0xc3);
/// Province labels: translucent dark ink, readable on every map fill and
/// visually below the gold nation labels.
pub const MAP_LABEL_PROVINCE: Color32 = Color32::from_rgba_unmultiplied_const(16, 21, 28, 190);
/// Drawer footer surface rgba(7,12,24,0.78) (`.drawer-footer`).
pub const DRAWER_FOOTER_BG: Color32 = Color32::from_rgba_unmultiplied_const(7, 12, 24, 199);
/// Foreign inspector border while at war rgba(194,93,93,0.65).
pub const INSPECTOR_AT_WAR_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(194, 93, 93, 166);

/// Neutral shadow for cards floating over the map.
pub fn shadow_glass() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 16,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(5, 8, 12, 110),
    }
}

/// `.ticker-item:hover` wash rgba(148,163,184,0.10).
pub const TICKER_HOVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(148, 163, 184, 26);

// --- Laffer, votes, rows and special state tokens -----------------------------
// Sources: EconomyPanel.tsx, ParliamentHemicycle.tsx, PoliticsPanel.tsx and
// CampaignPanel.tsx inline colours (web `573eaa5`).

/// Laffer badge text beyond the peak #f0a6a6.
pub const LAFFER_OVER_TEXT: Color32 = Color32::from_rgb(0xf0, 0xa6, 0xa6);
/// Laffer badge text within the peak #9ea8b3.
pub const LAFFER_OK_TEXT: Color32 = Color32::from_rgb(0x9e, 0xa8, 0xb3);
/// Current tax value colour beyond the peak #e69494.
pub const LAFFER_OVER_VALUE: Color32 = Color32::from_rgb(0xe6, 0x94, 0x94);
/// Current tax value colour within the peak #e5d4a6.
pub const LAFFER_OK_VALUE: Color32 = Color32::from_rgb(0xe5, 0xd4, 0xa6);
/// Laffer zone bar optimal fill rgba(110,168,125,0.34).
pub const LAFFER_BAR_OK: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 87);
/// Laffer zone bar diminishing-returns end rgba(194,93,93,0.58).
pub const LAFFER_BAR_OVER_END: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 148);
/// Laffer peak tick #e5d4a6.
pub const LAFFER_BAR_TICK: Color32 = Color32::from_rgb(0xe5, 0xd4, 0xa6);
/// Over-Laffer warning line text #eb9b9b.
pub const LAFFER_WARNING_TEXT: Color32 = Color32::from_rgb(0xeb, 0x9b, 0x9b);

/// Favorable vote text #8fd1a0.
pub const VOTE_YES_TEXT: Color32 = Color32::from_rgb(0x8f, 0xd1, 0xa0);
/// Contrary vote text #e69494.
pub const VOTE_NO_TEXT: Color32 = Color32::from_rgb(0xe6, 0x94, 0x94);
/// Abstain vote text #b4bfcb.
pub const VOTE_ABSTAIN_TEXT: Color32 = Color32::from_rgb(0xb4, 0xbf, 0xcb);

/// Warm brass heading text #e5cf99.
pub const TEXT_SOFT_BRASS: Color32 = Color32::from_rgb(0xe5, 0xcf, 0x99);
/// Cool gray action description #9aa4ae.
pub const TEXT_MUTED_COOL: Color32 = Color32::from_rgb(0x9a, 0xa4, 0xae);
/// Vote reason grid text #cbd5e1.
pub const TEXT_REASON: Color32 = Color32::from_rgb(0xcb, 0xd5, 0xe1);

// --- Corner radii (theme.css:52-57) -----------------------------------------

/// `--radius-sm` 4px.
pub const RADIUS_SM: u8 = 4;
/// `--radius-md` 6px.
pub const RADIUS_MD: u8 = 6;
/// `--radius-lg` 8px.
pub const RADIUS_LG: u8 = 8;

/// Custom egui font family for atlas-style 3D embossed uppercase country names.
pub const FONT_FAMILY_CARTO_COUNTRY: &str = "atlas_country";
/// Custom egui font family for atlas-style italic ocean & sea labels.
pub const FONT_FAMILY_CARTO_SEA: &str = "atlas_sea";
/// Custom egui font family for major city (capoluoghi) labels.
pub const FONT_FAMILY_CARTO_CITY: &str = "atlas_city";
/// Custom egui font family for bold geometric-square UI headings, KPIs & rail.
pub const FONT_FAMILY_UI_BOLD: &str = "ui_bold";
/// Custom egui font family for regular geometric-square UI body text (Inter Regular).
pub const FONT_FAMILY_UI_REGULAR: &str = "ui_regular";

fn resolved_carto_family(ctx: &egui::Context, family: &'static str) -> egui::FontFamily {
    let target = egui::FontFamily::Name(family.into());
    // `ctx.set_fonts` activates at the next frame's `begin_pass()`. Check the
    // active `FontsView` definitions so Frame 1 falls back safely to
    // `Proportional` instead of panicking inside `epaint`.
    let ready = ctx.fonts(|f| f.definitions().families.contains_key(&target));
    if ready {
        target
    } else {
        egui::FontFamily::Proportional
    }
}

pub fn font_carto_country(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_CARTO_COUNTRY))
}

pub fn font_carto_sea(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_CARTO_SEA))
}

#[allow(dead_code)]
pub fn font_carto_city(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_CARTO_CITY))
}

/// Large panel titles: the serif of the map labels.
pub fn font_title(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_CARTO_CITY))
}

pub fn font_ui_bold(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_UI_BOLD))
}

pub fn font_ui_regular(ctx: &egui::Context, size: f32) -> egui::FontId {
    egui::FontId::new(size, resolved_carto_family(ctx, FONT_FAMILY_UI_REGULAR))
}

struct CartoFontBlobs {
    ui_body: Option<std::sync::Arc<[u8]>>,
    ui_bold: Option<std::sync::Arc<[u8]>>,
    country: Option<std::sync::Arc<[u8]>>,
    sea: Option<std::sync::Arc<[u8]>>,
    city: Option<std::sync::Arc<[u8]>>,
}

/// Carica un font embeddato nel binario tramite `include_bytes!`.
/// Nessuna lettura dai font di sistema Windows/Linux/macOS.
fn embedded_font(bytes: &'static [u8]) -> Option<std::sync::Arc<[u8]>> {
    Some(std::sync::Arc::from(bytes))
}

fn carto_font_blobs() -> &'static CartoFontBlobs {
    static BLOBS: std::sync::OnceLock<CartoFontBlobs> = std::sync::OnceLock::new();
    BLOBS.get_or_init(|| CartoFontBlobs {
        // UI: Inter (sans geometrico, licenza SIL OFL) — embeddato nel binario.
        ui_body: embedded_font(include_bytes!("../assets/fonts/Inter-Regular.ttf")),
        ui_bold: embedded_font(include_bytes!("../assets/fonts/Inter-Bold.ttf")),
        // Cartografia: Noto Serif (serif, licenza SIL OFL) — embeddato nel binario.
        country: embedded_font(include_bytes!("../assets/fonts/NotoSerif-Bold.ttf")),
        sea: embedded_font(include_bytes!("../assets/fonts/NotoSerif-Regular.ttf")),
        city: embedded_font(include_bytes!("../assets/fonts/NotoSerif-Regular.ttf")),
    })
}

/// Register the geometric UI & cartographic font families once per `egui::Context`.
pub fn ensure_cartographic_fonts(ctx: &egui::Context) {
    let guard_id = egui::Id::new("geonexus_carto_fonts_v2");
    let already = ctx.data_mut(|d| {
        if d.get_temp::<bool>(guard_id).unwrap_or(false) {
            true
        } else {
            d.insert_temp(guard_id, true);
            false
        }
    });
    if already {
        return;
    }

    let mut defs = egui::FontDefinitions::default();
    let fallback_chain = defs
        .families
        .get(&egui::FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let blobs = carto_font_blobs();

    // Upgrade the default Proportional family to our crisp geometric-square UI font.
    if let Some(bytes) = &blobs.ui_body {
        defs.font_data.insert(
            "ui_geometric_body".to_owned(),
            std::sync::Arc::new(egui::FontData::from_owned(bytes.to_vec())),
        );
        let mut prop_chain = Vec::with_capacity(fallback_chain.len() + 1);
        prop_chain.push("ui_geometric_body".to_owned());
        prop_chain.extend(fallback_chain.iter().cloned());
        defs.families
            .insert(egui::FontFamily::Proportional, prop_chain);
    }

    let mut register = |family_name: &str, font_key: &str, blob: &Option<std::sync::Arc<[u8]>>| {
        let mut chain = Vec::with_capacity(fallback_chain.len() + 1);
        if let Some(bytes) = blob {
            defs.font_data.insert(
                font_key.to_owned(),
                std::sync::Arc::new(egui::FontData::from_owned(bytes.to_vec())),
            );
            chain.push(font_key.to_owned());
        }
        chain.extend(fallback_chain.iter().cloned());
        defs.families
            .insert(egui::FontFamily::Name(family_name.into()), chain);
    };

    register(FONT_FAMILY_UI_BOLD, "ui_geometric_bold", &blobs.ui_bold);
    register(FONT_FAMILY_UI_REGULAR, "ui_geometric_body", &blobs.ui_body);
    register(
        FONT_FAMILY_CARTO_COUNTRY,
        "carto_country_serif",
        &blobs.country,
    );
    register(FONT_FAMILY_CARTO_SEA, "carto_sea_italic", &blobs.sea);
    register(FONT_FAMILY_CARTO_CITY, "carto_city_serif", &blobs.city);
    ctx.set_fonts(defs);
    ctx.request_repaint();
}

/// Apply the war-room theme once per `egui::Context` (skipping redundant
/// per-frame `Visuals` rebuilds and `style_mut` writes to maximize FPS).
pub fn apply_theme(ctx: &egui::Context) {
    ensure_cartographic_fonts(ctx);
    let applied_id = egui::Id::new("geonexus_war_room_theme_applied_v2");
    let already_applied = ctx.data_mut(|d| {
        if d.get_temp::<bool>(applied_id).unwrap_or(false) {
            true
        } else {
            d.insert_temp(applied_id, true);
            false
        }
    });
    if already_applied {
        return;
    }
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.visuals = war_room_visuals();
        // CSS spacing: button_padding 8x13, item_spacing 7x4 (theme.css:250).
        style.spacing.button_padding = egui::vec2(13.0, 8.0);
        style.spacing.item_spacing = egui::vec2(7.0, 4.0);
        // Range rail 5px (theme.css:541); thumb is a brass circle (theme.css:548-557).
        style.spacing.slider_rail_height = 5.0;
        // Thin 6px scrollbars (theme.css:165-168).
        let mut scroll = egui::style::ScrollStyle::thin();
        scroll.bar_width = 6.0;
        scroll.floating_width = 6.0;
        // Content stops 8px short of the bar.
        scroll.floating_allocated_width = SCROLL_GUTTER;
        style.spacing.scroll = scroll;
        // Enlarged, high-legibility grand-strategy typography scale across all panels.
        // `Proportional` family was already swapped to Inter-Regular by
        // `ensure_cartographic_fonts` above, so `FontId::proportional` resolves
        // to Inter without another `ctx.fonts()` read-lock (avoids RwLock
        // deadlock with the `set_fonts` write-lock just acquired).
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(23.0));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(13.5));
    });
}

fn war_room_visuals() -> Visuals {
    let mut visuals = Visuals::dark();
    visuals.dark_mode = true;
    visuals.weak_text_color = Some(TEXT_MUTED);
    visuals.hyperlink_color = ACCENT_STEEL;
    visuals.faint_bg_color = BG_DEEP;
    visuals.extreme_bg_color = BG_INPUT;
    visuals.text_edit_bg_color = Some(BG_INPUT);
    visuals.code_bg_color = BG_DEEP;
    visuals.warn_fg_color = ACCENT_AMBER;
    visuals.error_fg_color = ACCENT_CRIMSON;

    // Window: panel fill, brass-strong stroke, --radius-lg (drawers/modals),
    // --shadow-glass offset/blur/colour (theme.css:46, 55).
    visuals.window_corner_radius = CornerRadius::same(RADIUS_LG);
    visuals.window_shadow = shadow_glass();
    visuals.window_fill = BG_PANEL;
    visuals.window_stroke = Stroke::new(1.0, BORDER_GLASS);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_MD);
    // Panels sit on --bg-panel (layout.css:241, 440, 518).
    visuals.panel_fill = BG_PANEL;
    // --shadow-modal (theme.css:47) approximated for popups.
    visuals.popup_shadow = Shadow {
        offset: [0, 22],
        blur: 58,
        spread: 0,
        color: Color32::from_rgba_unmultiplied_const(0, 0, 0, 199),
    };

    // Selected/segmented active: brass tint background, brass stroke
    // (theme.css:697-702). Egui reuses the stroke colour as selected text.
    visuals.selection.bg_fill = SELECTED_BG;
    visuals.selection.stroke = Stroke::new(1.0, ACCENT_BRASS);

    // CSS thumb is a circle (theme.css:553-557).
    visuals.handle_shape = egui::style::HandleShape::Circle;

    let widgets = &mut visuals.widgets;
    // Non-interactive: card surface, subtle border, secondary text.
    widgets.noninteractive.bg_fill = BG_CARD;
    widgets.noninteractive.weak_bg_fill = BG_PANEL;
    widgets.noninteractive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
    widgets.noninteractive.fg_stroke = Stroke::new(1.0, TEXT_SECONDARY);
    widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.noninteractive.expansion = 0.0;

    // Buttons at rest: .btn gunmetal (theme.css:255-257). bg_fill doubles as
    // the slider rail/handle and checkbox box fill in egui (see module docs).
    widgets.inactive.bg_fill = SLIDER_TRACK;
    widgets.inactive.weak_bg_fill = BUTTON_BG;
    widgets.inactive.bg_stroke = Stroke::NONE;
    widgets.inactive.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.inactive.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.inactive.expansion = 0.0;

    // Hover: lighter .btn fill + medium border (theme.css:263-266);
    // slider thumb hover colour (theme.css:562-567).
    widgets.hovered.bg_fill = SLIDER_HANDLE_HOVER;
    widgets.hovered.weak_bg_fill = BUTTON_BG_HOVER;
    widgets.hovered.bg_stroke = Stroke::new(1.0, BORDER_MEDIUM);
    widgets.hovered.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.hovered.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.hovered.expansion = 0.0;

    // Active/pressed: darker .btn fill (CSS only shifts 1px, theme.css:268-270);
    // slider handle solid brass while dragging.
    widgets.active.bg_fill = ACCENT_BRASS;
    widgets.active.weak_bg_fill = BUTTON_BG_PRESSED;
    widgets.active.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.active.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.active.expansion = 0.0;

    // Open (e.g. combo box): card-hover surface with brass-strong border.
    widgets.open.bg_fill = BG_CARD_HOVER;
    widgets.open.weak_bg_fill = BG_CARD_HOVER;
    widgets.open.bg_stroke = Stroke::new(1.0, BORDER_MEDIUM);
    widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.open.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.open.expansion = 0.0;

    visuals
}

// --- Gradient helpers -------------------------------------------------------

/// Returns `color` with its alpha scaled by `factor` (for disabled/opacity states).
pub fn with_opacity(color: Color32, factor: f32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let alpha = (f32::from(a) * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

// --- Reusable button API (.btn / theme.css:245-364) ------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Ghost,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
}

impl ButtonSize {
    /// CSS padding (x horizontal, y vertical): `.btn` 13x8`, `.btn-sm` 9x5.
    fn padding(self) -> egui::Vec2 {
        match self {
            Self::Small => egui::vec2(9.0, 5.0),
            Self::Medium => egui::vec2(13.0, 8.0),
        }
    }

    fn font_size(self) -> f32 {
        match self {
            Self::Small => 12.0,
            Self::Medium => 13.0,
        }
    }

    fn icon_size(self) -> f32 {
        match self {
            Self::Small => 13.0,
            Self::Medium => 15.0,
        }
    }

    fn min_height(self) -> f32 {
        match self {
            Self::Small => 24.0,
            Self::Medium => 30.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonPalette {
    /// Plate and tint; ghost buttons have none until hovered.
    pub plate: Option<(Skin, Color32)>,
    pub text: Color32,
    pub icon: Color32,
}

/// Pure colour resolution for a button variant/surface/hover state. Exposed
/// for tests and reused by the painter.
pub fn button_palette(variant: ButtonVariant, hovered: bool) -> ButtonPalette {
    // Every non-primary button shares one neutral plate: meaning is carried
    // by the label colour alone, so rows of actions stay quiet.
    let tint = if hovered { skin::HOVER } else { skin::REST };
    let neutral = Some((Skin::Button, tint));
    let (plate, text, icon) = match variant {
        ButtonVariant::Primary => (
            Some((Skin::Primary, tint)),
            BUTTON_PRIMARY_TEXT,
            BUTTON_PRIMARY_TEXT,
        ),
        ButtonVariant::Secondary => (neutral, TEXT_PRIMARY, TEXT_SECONDARY),
        ButtonVariant::Danger => (neutral, BUTTON_DANGER_TEXT, BUTTON_DANGER_TEXT),
        ButtonVariant::Ghost if hovered => (neutral, TEXT_PRIMARY, TEXT_PRIMARY),
        ButtonVariant::Ghost => (None, TEXT_SECONDARY, TEXT_SECONDARY),
    };
    ButtonPalette { plate, text, icon }
}

fn button_galley(
    ui: &egui::Ui,
    label: &str,
    font_size: f32,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    ui.painter().layout_no_wrap(
        label.to_string(),
        egui::FontId::proportional(font_size),
        color,
    )
}

/// Low-level button painter shared by all public helpers.
#[allow(clippy::too_many_arguments)]
fn paint_button(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<Icon>,
    icon_override: Option<Color32>,
    label_override: Option<Color32>,
    hint: Option<&str>,
    command: bool,
    block: bool,
    min_size: Option<egui::Vec2>,
    enabled: bool,
) -> egui::Response {
    let padding = size.padding();
    let font_size = size.font_size();
    let icon_size = if label.is_empty() && icon.is_some() {
        size.icon_size() + 1.0
    } else {
        size.icon_size()
    };
    let probe = button_palette(variant, false);
    let text_galley = if label.is_empty() {
        None
    } else {
        Some(button_galley(ui, label, font_size, probe.text))
    };
    let text_size = text_galley.as_ref().map_or(egui::Vec2::ZERO, |g| g.size());
    let gap = 7.0;
    let hint_galley = if command {
        hint.map(|h| button_galley(ui, h, 12.0, TEXT_SECONDARY))
    } else {
        None
    };
    let hint_width = if command {
        hint_galley.as_ref().map_or(0.0, |g| g.size().x)
    } else {
        0.0
    };
    let icon_slot = if icon.is_some() {
        if command {
            icon_size + 9.0
        } else if label.is_empty() {
            0.0
        } else {
            icon_size + gap
        }
    } else {
        0.0
    };
    let content_width = if command {
        padding.x
            + icon_slot
            + text_size.x
            + if hint.is_some() {
                12.0 + hint_width
            } else {
                0.0
            }
            + padding.x
    } else {
        let icon_only_extra = if icon.is_some() && label.is_empty() {
            icon_size
        } else {
            0.0
        };
        padding.x * 2.0 + icon_slot + icon_only_extra + text_size.x
    };
    let content_height = (padding.y * 2.0 + text_size.y.max(icon_size)).max(size.min_height());
    let width = if block {
        ui.available_width().max(content_width)
    } else {
        min_size.map_or(content_width, |m| m.x.max(content_width))
    };
    let height = min_size.map_or(content_height, |m| m.y.max(content_height));
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    let palette = button_palette(variant, hovered);
    let opacity = if enabled { 1.0 } else { 0.45 };
    let fade = |color: Color32| -> Color32 {
        if enabled {
            color
        } else {
            with_opacity(color, opacity)
        }
    };
    let painter = ui.painter().clone();
    let press_dy = if pressed { 1.0 } else { 0.0 };

    if let Some((plate, tint)) = palette.plate {
        let tint = if pressed { skin::PRESSED } else { tint };
        skin::plate(&painter, plate, rect, fade(tint));
    }
    // Keyboard-focus ring (#52): brass outline just outside the button so
    // tab/arrow navigation stays visible without shifting the layout.
    if enabled && response.has_focus() {
        painter.rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(RADIUS_SM.saturating_add(2)),
            Stroke::new(1.5, SELECTED_BORDER),
            egui::StrokeKind::Inside,
        );
    }

    let base_label_color = label_override.unwrap_or(match (command, variant) {
        (true, ButtonVariant::Secondary | ButtonVariant::Ghost) => TEXT_PRIMARY,
        _ => palette.text,
    });
    let label_color = fade(base_label_color);
    let icon_color = fade(icon_override.unwrap_or(palette.icon));
    let center_y = rect.center().y + press_dy;

    if command {
        let mut x = rect.left() + padding.x;
        if let Some(glyph) = icon {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(x + icon_size * 0.5, center_y),
                egui::vec2(icon_size, icon_size),
            );
            icons::paint(&painter, glyph, icon_rect, icon_color);
            x += icon_size + 9.0;
        }
        if text_galley.is_some() {
            let galley = button_galley(ui, label, font_size, label_color);
            painter.galley(
                egui::pos2(x, center_y - galley.size().y * 0.5),
                galley,
                label_color,
            );
        }
        if let Some(hint_text) = hint {
            let color = if variant == ButtonVariant::Primary {
                fade(with_opacity(BUTTON_PRIMARY_TEXT, 0.85))
            } else {
                fade(Color32::from_rgb(158, 168, 179))
            };
            let galley = ui.painter().layout_no_wrap(
                hint_text.to_string(),
                egui::FontId::proportional(12.0),
                color,
            );
            painter.galley(
                egui::pos2(
                    rect.right() - padding.x - galley.size().x,
                    center_y - galley.size().y * 0.5,
                ),
                galley,
                color,
            );
        }
    } else {
        let mut x = rect.center().x - content_width * 0.5 + padding.x;
        if let Some(glyph) = icon {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(x + icon_size * 0.5, center_y),
                egui::vec2(icon_size, icon_size),
            );
            icons::paint(&painter, glyph, icon_rect, icon_color);
            x += icon_size + if label.is_empty() { 0.0 } else { gap };
        }
        if text_galley.is_some() {
            let galley = button_galley(ui, label, font_size, label_color);
            painter.galley(
                egui::pos2(x, center_y - galley.size().y * 0.5),
                galley,
                label_color,
            );
        }
    }

    if enabled {
        response.on_hover_cursor(egui::CursorIcon::PointingHand)
    } else {
        response.on_hover_cursor(egui::CursorIcon::NotAllowed)
    }
}

/// Standard centered `.btn` variant at the default size.
// Public button API kept for reuse across panels (covered by theme tests).
#[allow(dead_code)]
pub fn button(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
) -> egui::Response {
    paint_button(
        ui, label, variant, size, None, None, None, None, false, false, None, true,
    )
}

/// Centered button with an explicit enabled state (disabled = opacity .45).
#[allow(dead_code)]
pub fn button_enabled(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    enabled: bool,
) -> egui::Response {
    paint_button(
        ui, label, variant, size, None, None, None, None, false, false, None, enabled,
    )
}

/// Fixed-size button with an explicit surface and enabled state.
pub fn button_sized_surface(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    min_size: egui::Vec2,
    enabled: bool,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        None,
        None,
        None,
        None,
        false,
        false,
        Some(min_size),
        enabled,
    )
}

/// `.btn-block`: fills the available width.
// Public button API kept for reuse across panels (covered by theme tests).
#[allow(dead_code)]
pub fn button_block(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
) -> egui::Response {
    paint_button(
        ui, label, variant, size, None, None, None, None, false, true, None, true,
    )
}

/// Computed outer size of a button (content + CSS padding + optional icon).
pub fn button_auto_size(
    ui: &egui::Ui,
    label: &str,
    icon: Option<Icon>,
    size: ButtonSize,
) -> egui::Vec2 {
    let padding = size.padding();
    let galley = button_galley(ui, label, size.font_size(), TEXT_PRIMARY);
    let icon_slot = if icon.is_some() {
        if label.is_empty() {
            size.icon_size()
        } else {
            size.icon_size() + 7.0
        }
    } else {
        0.0
    };
    let content_width = padding.x * 2.0 + icon_slot + galley.size().x;
    let content_height =
        (padding.y * 2.0 + galley.size().y.max(size.icon_size())).max(size.min_height());
    egui::vec2(content_width, content_height)
}

/// Centered button with a leading vector icon.
pub fn button_with_icon(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    variant: ButtonVariant,
    size: ButtonSize,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        Some(glyph),
        None,
        None,
        None,
        false,
        false,
        None,
        true,
    )
}

/// Centered icon button with explicit surface and colours (ghost links).
#[allow(clippy::too_many_arguments)]
pub fn button_with_icon_colored(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    variant: ButtonVariant,
    size: ButtonSize,
    text_color: Color32,
    icon_color: Color32,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        Some(glyph),
        Some(icon_color),
        Some(text_color),
        None,
        false,
        false,
        None,
        true,
    )
}

/// Fixed-size icon button used by start-actions and HUD rows.
#[allow(clippy::too_many_arguments)]
pub fn button_with_icon_sized(
    ui: &mut egui::Ui,
    label: &str,
    glyph: Icon,
    variant: ButtonVariant,
    size: ButtonSize,
    min_size: egui::Vec2,
    enabled: bool,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        Some(glyph),
        None,
        None,
        None,
        false,
        false,
        Some(min_size),
        enabled,
    )
}

/// `.btn-icon`: square button showing only a vector icon.
pub fn icon_button(
    ui: &mut egui::Ui,
    glyph: Icon,
    variant: ButtonVariant,
    size: ButtonSize,
    tooltip: Option<&str>,
) -> egui::Response {
    let side = match size {
        ButtonSize::Small => 26.0,
        ButtonSize::Medium => 32.0,
    };
    let response = paint_button(
        ui,
        "",
        variant,
        size,
        Some(glyph),
        None,
        None,
        None,
        false,
        false,
        Some(egui::vec2(side, side)),
        true,
    );
    if let Some(text) = tooltip {
        response.on_hover_text(text)
    } else {
        response
    }
}

/// Full-width command row: icon + label left, hint right (Pause menu,
/// Save/Load footer, Start screen actions).
pub struct CommandButton<'a> {
    label: &'a str,
    variant: ButtonVariant,
    size: ButtonSize,
    icon: Option<Icon>,
    hint: Option<&'a str>,
    enabled: bool,
}

impl<'a> CommandButton<'a> {
    pub fn new(label: &'a str, variant: ButtonVariant) -> Self {
        Self {
            label,
            variant,
            size: ButtonSize::Medium,
            icon: None,
            hint: None,
            enabled: true,
        }
    }

    pub fn icon(mut self, glyph: Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Some(hint);
        self
    }

    pub fn show(self, ui: &mut egui::Ui) -> egui::Response {
        paint_button(
            ui,
            self.label,
            self.variant,
            self.size,
            self.icon,
            None,
            None,
            self.hint,
            true,
            true,
            None,
            self.enabled,
        )
    }
}

// --- Inputs (.input / theme.css:475-494) ------------------------------------

/// Styled `.input` text field (BG_INPUT, subtle border, brass focus border and
/// 2px brass ring). `desired_width <= 0.0` fills the available width.
pub fn text_input(
    ui: &mut egui::Ui,
    id_salt: &str,
    value: &mut String,
    hint: &str,
    desired_width: f32,
    height: f32,
    icon: Option<Icon>,
) -> egui::Response {
    let width = if desired_width > 0.0 {
        desired_width
    } else {
        ui.available_width()
    }
    .max(60.0);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter().clone();
    skin::plate(&painter, Skin::Field, rect, Color32::WHITE);
    let left_pad = if icon.is_some() { 30.0 } else { 11.0 };
    let right_pad = 10.0;
    if let Some(glyph) = icon {
        let icon_rect = egui::Rect::from_center_size(
            egui::pos2(rect.left() + 17.0, rect.center().y),
            egui::vec2(14.0, 14.0),
        );
        icons::paint(&painter, glyph, icon_rect, TEXT_MUTED);
    }
    let inner = egui::Rect::from_min_max(
        egui::pos2(rect.left() + left_pad, rect.top() + 3.0),
        egui::pos2(rect.right() - right_pad, rect.bottom() - 3.0),
    );
    let edit = egui::TextEdit::singleline(value)
        .id(egui::Id::new(("theme_input", id_salt)))
        .hint_text(egui::RichText::new(hint).size(13.0).color(TEXT_MUTED))
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::ZERO)
        .min_size(inner.size())
        .vertical_align(egui::Align::Center)
        .font(egui::FontId::proportional(13.0))
        .text_color(TEXT_PRIMARY)
        .desired_width(inner.width());
    // A detached child keeps the caller's cursor right after the field.
    let response = ui
        .new_child(egui::UiBuilder::new().max_rect(inner))
        .add(edit);
    if response.has_focus() {
        painter.rect_stroke(
            rect,
            RADIUS_SM,
            Stroke::new(1.0, ACCENT_BRASS),
            egui::StrokeKind::Inside,
        );
    }
    response
}

// --- Shared widget helpers (segmented pills, meters) ------------------------

/// Segmented option (filters, levels): active is one surface step up, idle is
/// transparent with a muted hover wash, disabled fades to 45%.
pub fn segmented_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    enabled: bool,
) -> egui::Response {
    segmented_icon_button(ui, label, None, active, enabled)
}

/// [`segmented_button`] with a leading icon.
pub fn segmented_icon_button(
    ui: &mut egui::Ui,
    label: &str,
    icon: Option<Icon>,
    active: bool,
    enabled: bool,
) -> egui::Response {
    let icon_slot = if icon.is_some() { 20.0 } else { 0.0 };
    let font = egui::FontId::proportional(13.0);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), TEXT_SECONDARY);
    let size = egui::vec2((probe.size().x + 20.0 + icon_slot).max(40.0), 28.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let (plate, text) = if active {
            (Some(skin::HOVER), TEXT_PRIMARY)
        } else if pressed {
            (Some(skin::PRESSED), TEXT_PRIMARY)
        } else if hovered {
            (Some(skin::REST), TEXT_PRIMARY)
        } else {
            (None, TEXT_SECONDARY)
        };
        let alpha = if enabled { 1.0 } else { 0.45 };
        let painter = ui.painter();
        if let Some(tint) = plate {
            skin::plate(painter, Skin::Button, rect, with_opacity(tint, alpha));
        }
        let galley = painter.layout_no_wrap(label.to_string(), font, with_opacity(text, alpha));
        let origin = rect.center() - (galley.size() + egui::vec2(icon_slot, 0.0)) * 0.5;
        if let Some(glyph) = icon {
            let icon_rect = egui::Rect::from_center_size(
                egui::pos2(origin.x + 7.0, rect.center().y),
                egui::vec2(14.0, 14.0),
            );
            icons::paint(painter, glyph, icon_rect, with_opacity(text, alpha));
        }
        painter.galley(origin + egui::vec2(icon_slot, 0.0), galley, text);
    }
    response
}

/// Drop-down list, same surface and height as the other controls.
pub fn combo(
    ui: &mut egui::Ui,
    id_salt: &str,
    selected: &str,
    width: f32,
    options: impl FnOnce(&mut egui::Ui),
) {
    ui.scope(|ui| {
        let plate = ui.painter().add(egui::Shape::Noop);
        let widgets = &mut ui.visuals_mut().widgets;
        for state in [
            &mut widgets.inactive,
            &mut widgets.hovered,
            &mut widgets.open,
        ] {
            state.weak_bg_fill = Color32::TRANSPARENT;
            state.bg_stroke = Stroke::NONE;
            state.corner_radius = CornerRadius::same(RADIUS_SM);
            state.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
        }
        ui.spacing_mut().interact_size.y = 28.0;
        ui.spacing_mut().button_padding = egui::vec2(12.0, 5.0);
        ui.spacing_mut().icon_width = 10.0;
        let response = egui::ComboBox::from_id_salt(id_salt)
            .selected_text(egui::RichText::new(selected).size(13.0))
            .width(width)
            .show_ui(ui, options)
            .response;
        let tint = if response.hovered() {
            skin::HOVER
        } else {
            skin::REST
        };
        let shape = skin::plate_shape(ui.ctx(), Skin::Button, response.rect, tint);
        ui.painter().set(plate, shape);
    });
}

/// Compact rounded meter (replaces raw egui `ProgressBar`): rounded track,
/// rounded coloured fill clamped to 0..=1. `width <= 0` fills available width.
pub fn meter(
    ui: &mut egui::Ui,
    progress: f32,
    color: Color32,
    width: f32,
    height: f32,
) -> egui::Response {
    let width = if width > 0.0 {
        width
    } else {
        ui.available_width()
    }
    .max(4.0);
    let height = height.max(2.0);
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    if ui.is_rect_visible(rect) {
        let radius = CornerRadius::same((height * 0.5).round().clamp(1.0, 255.0) as u8);
        let painter = ui.painter();
        painter.rect_filled(
            rect,
            radius,
            Color32::from_rgba_unmultiplied(154, 165, 177, 38),
        );
        let progress = if progress.is_finite() {
            progress.clamp(0.0, 1.0)
        } else {
            0.0
        };
        if progress > 0.0 {
            let fill_w = (rect.width() * progress).max(height.min(rect.width()));
            let fill_rect = egui::Rect::from_min_size(rect.min, egui::vec2(fill_w, rect.height()));
            painter.rect_filled(fill_rect, radius, color);
        }
    }
    response
}

// --- Ledger layout (sections, rows, notices, tabs) --------------------------

/// Horizontal overhang of row washes past the text column.
pub const LEDGER_BLEED: f32 = 8.0;

/// Building block of every panel: content sits directly on the panel surface,
/// on one text column, and hairlines do the grouping instead of nested boxes.
#[derive(Clone, Copy)]
pub struct Ledger {
    pad_y: i8,
    line_above: bool,
    line_below: bool,
    wash: Color32,
}

/// Top-level block of a panel: hairline above, generous padding.
pub fn section() -> Ledger {
    Ledger {
        pad_y: 14,
        line_above: true,
        line_below: false,
        wash: Color32::TRANSPARENT,
    }
}

/// Entry of a list inside a section: hairline below, compact padding.
pub fn row() -> Ledger {
    Ledger {
        pad_y: 10,
        line_above: false,
        line_below: true,
        wash: Color32::TRANSPARENT,
    }
}

/// Message that needs attention: soft wash of its semantic colour, no outline.
pub fn notice(color: Color32) -> Ledger {
    Ledger {
        pad_y: 10,
        line_above: false,
        line_below: false,
        wash: with_opacity(color, 0.13),
    }
}

impl Ledger {
    /// Highlights the row as the current choice.
    pub fn selected(mut self, selected: bool) -> Self {
        if selected {
            self.wash = SELECTED_BG;
        }
        self
    }

    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        add_contents: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        let wash = ui.painter().add(egui::Shape::Noop);
        let output = egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(0, self.pad_y))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                add_contents(ui)
            });
        let rect = output.response.rect;
        if self.wash != Color32::TRANSPARENT {
            ui.painter().set(
                wash,
                egui::Shape::rect_filled(
                    rect.expand2(egui::vec2(LEDGER_BLEED, 0.0)),
                    CornerRadius::same(RADIUS_SM),
                    self.wash,
                ),
            );
        }
        let hairline = Stroke::new(1.0, BORDER_SUBTLE);
        if self.line_above {
            ui.painter().hline(rect.x_range(), rect.top(), hairline);
        }
        if self.line_below {
            ui.painter().hline(rect.x_range(), rect.bottom(), hairline);
        }
        output
    }
}

/// Pressable surface for composite content (tiles, shortcuts): same fill,
/// hover, radius and focus ring as the neutral button. The caller paints the
/// content on top of the returned rect.
pub fn tile(ui: &mut egui::Ui, size: egui::Vec2) -> (egui::Rect, egui::Response) {
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let tint = if response.is_pointer_button_down_on() {
            skin::PRESSED
        } else if response.hovered() {
            skin::HOVER
        } else {
            skin::REST
        };
        skin::plate(ui.painter(), Skin::Button, rect, tint);
        if response.has_focus() {
            ui.painter().rect_stroke(
                rect,
                RADIUS_SM,
                Stroke::new(1.0, ACCENT_BRASS),
                egui::StrokeKind::Inside,
            );
        }
    }
    (
        rect,
        response.on_hover_cursor(egui::CursorIcon::PointingHand),
    )
}

/// [`tile`] that is one of several alternatives: the chosen one is outlined.
pub fn choice_tile(
    ui: &mut egui::Ui,
    size: egui::Vec2,
    active: bool,
) -> (egui::Rect, egui::Response) {
    let (rect, response) = tile(ui, size);
    if active && ui.is_rect_visible(rect) {
        ui.painter().rect(
            rect,
            CornerRadius::same(RADIUS_SM),
            SELECTED_BG,
            Stroke::new(1.0, ACCENT_BRASS),
            egui::StrokeKind::Inside,
        );
    }
    (rect, response)
}

/// On/off switch, the only boolean control of the interface.
pub fn switch(ui: &mut egui::Ui, on: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(40.0, 20.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        let skin = if on { Skin::SwitchOn } else { Skin::SwitchOff };
        let whole = egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
        skin::image(painter, skin, rect, whole, Color32::WHITE);
        if response.has_focus() {
            painter.rect_stroke(
                rect.expand(2.0),
                12.0,
                Stroke::new(1.0, ACCENT_BRASS),
                egui::StrokeKind::Outside,
            );
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// [`stat`] with a note that may be empty.
pub fn stat_note(ui: &mut egui::Ui, label: &str, value: &str, note: &str, color: Color32) {
    stat(ui, label, value, color, (!note.is_empty()).then_some(note));
}

/// Legend entry: colour dot followed by short texts. Allocated as one item, so
/// it wraps correctly inside `horizontal_wrapped`.
pub fn legend_chip(ui: &mut egui::Ui, dot: Color32, parts: &[(&str, Color32)]) -> egui::Response {
    const DOT_COLUMN: f32 = 12.0;
    const GAP: f32 = 6.0;
    let galleys: Vec<_> = parts
        .iter()
        .map(|(text, color)| {
            let font = egui::FontId::proportional(12.0);
            (
                ui.painter()
                    .layout_no_wrap((*text).to_string(), font, *color),
                *color,
            )
        })
        .collect();
    let width = DOT_COLUMN + galleys.iter().map(|(g, _)| g.size().x + GAP).sum::<f32>();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 20.0), egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.circle_filled(egui::pos2(rect.left() + 4.0, rect.center().y), 4.0, dot);
        let mut x = rect.left() + DOT_COLUMN;
        for (galley, color) in galleys {
            let size = galley.size();
            painter.galley(egui::pos2(x, rect.center().y - size.y * 0.5), galley, color);
            x += size.x + GAP;
        }
    }
    response
}

/// Width a scroll area reserves for its bar when the content overflows.
pub const SCROLL_GUTTER: f32 = 14.0;

/// Frame whose surface is the panel material of [`crate::skin`].
pub struct Surface(egui::Frame);

impl Surface {
    pub fn stroke(self, stroke: Stroke) -> Self {
        Self(self.0.stroke(stroke))
    }

    pub fn inner_margin(self, margin: impl Into<egui::Margin>) -> Self {
        Self(self.0.inner_margin(margin))
    }

    pub fn show<R>(
        self,
        ui: &mut egui::Ui,
        content: impl FnOnce(&mut egui::Ui) -> R,
    ) -> egui::InnerResponse<R> {
        self.0.show(ui, skin::surface(self.0.inner_margin, content))
    }
}

/// Floating chrome over the map: rail, drawer, dock, legend, inspector.
pub fn chrome_frame() -> Surface {
    Surface(
        egui::Frame::new()
            .fill(BG_CHROME)
            .corner_radius(CornerRadius::same(RADIUS_LG))
            .shadow(shadow_glass()),
    )
}

/// Frame of every floating card (popover, tooltip, guide).
pub fn popover_frame() -> Surface {
    chrome_frame().inner_margin(egui::Margin::symmetric(16, 12))
}

/// Colour of a 0..=100 quality: neutral when fine, coloured only when low.
pub fn quality_color(value: f64) -> Color32 {
    if value < 35.0 {
        ACCENT_CRIMSON
    } else if value < 52.0 {
        ACCENT_AMBER
    } else {
        METER_NEUTRAL
    }
}

/// Labelled 0..=100 meter: label left, figure right, bar below.
pub fn stat_meter(ui: &mut egui::Ui, label: &str, value: f64) {
    ui.vertical(|ui| {
        title_with_status(ui, label, 12.0, &format!("{value:.0}"), TEXT_PRIMARY);
        meter(
            ui,
            (value / 100.0) as f32,
            quality_color(value),
            0.0,
            METER_HEIGHT,
        );
    });
}

/// Height of every meter in the interface.
pub const METER_HEIGHT: f32 = 4.0;

/// One line with a title on the left and a short coloured state on the right.
pub fn title_with_status(
    ui: &mut egui::Ui,
    title: &str,
    size: f32,
    status: &str,
    status_color: Color32,
) {
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(status).size(12.0).color(status_color));
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let color = if size < 13.0 {
                    TEXT_MUTED
                } else {
                    TEXT_PRIMARY
                };
                ui.add(
                    egui::Label::new(egui::RichText::new(title).size(size).color(color)).truncate(),
                );
            });
        });
    });
}

/// Quiet label for a state or a category: neutral fill, coloured text only.
pub fn tag_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(TICKER_HOVER_BG)
        .corner_radius(CornerRadius::same(RADIUS_SM))
        .inner_margin(egui::Margin::symmetric(8, 2))
}

/// Section title: sentence case, one size and one colour everywhere.
pub fn section_title(ui: &mut egui::Ui, text: impl Into<String>) -> egui::Response {
    ui.label(
        egui::RichText::new(text)
            .font(font_ui_bold(ui.ctx(), 14.0))
            .color(TEXT_PRIMARY),
    )
}

/// Section title with a muted remark aligned to the right edge.
pub fn section_title_with(ui: &mut egui::Ui, text: impl Into<String>, remark: impl Into<String>) {
    ui.horizontal(|ui| {
        section_title(ui, text);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(egui::RichText::new(remark).size(12.0).color(TEXT_MUTED));
        });
    });
}

/// One figure: muted label, large value, optional note below.
pub fn stat(ui: &mut egui::Ui, label: &str, value: &str, color: Color32, note: Option<&str>) {
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.add(
            egui::Label::new(egui::RichText::new(label).size(12.0).color(TEXT_MUTED)).truncate(),
        );
        ui.add(egui::Label::new(egui::RichText::new(value).size(20.0).color(color)).truncate());
        if let Some(note) = note {
            ui.add(
                egui::Label::new(egui::RichText::new(note).size(12.0).color(TEXT_SECONDARY))
                    .truncate(),
            );
        }
    });
}

/// Sub-tab strip of a panel. Returns the index of the clicked tab.
pub fn tab_bar<S: AsRef<str>>(ui: &mut egui::Ui, labels: &[S], active: usize) -> Option<usize> {
    let mut clicked = None;
    let strip = ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        for (index, label) in labels.iter().enumerate() {
            if tab_button(ui, label.as_ref(), index == active).clicked() {
                clicked = Some(index);
            }
        }
    });
    let bottom = strip.response.rect.bottom();
    ui.painter().hline(
        ui.max_rect().x_range(),
        bottom,
        Stroke::new(1.0, BORDER_SUBTLE),
    );
    // The next section draws its own hairline exactly on this one.
    ui.add_space(-ui.spacing().item_spacing.y);
    clicked
}

/// Sub-tab of a panel: plain text, brass underline on the current one.
fn tab_button(ui: &mut egui::Ui, label: &str, active: bool) -> egui::Response {
    let font = egui::FontId::proportional(14.0);
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_string(), font, Color32::PLACEHOLDER);
    let size = egui::vec2(galley.size().x, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    if ui.is_rect_visible(rect) {
        let color = if active || response.hovered() || response.has_focus() {
            TEXT_PRIMARY
        } else {
            TEXT_MUTED
        };
        let painter = ui.painter();
        painter.galley(rect.center() - galley.size() * 0.5, galley, color);
        if active || response.has_focus() {
            painter.hline(
                rect.x_range(),
                rect.bottom() - 1.0,
                Stroke::new(2.0, ACCENT_BRASS),
            );
        }
    }
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32
    }

    /// Semi-transparent tokens round-trip through premultiplied storage with
    /// at most +/-2 per RGB channel; alpha stays exact.
    fn approx_rgba(color: Color32, expected: [u8; 4]) {
        let got = color.to_srgba_unmultiplied();
        assert_eq!(got[3], expected[3], "{got:?} vs {expected:?}");
        let tolerance = if expected[3] < 64 { 5 } else { 2 };
        for channel in 0..3 {
            let delta = (i16::from(got[channel]) - i16::from(expected[channel])).abs();
            assert!(delta <= tolerance, "{got:?} vs {expected:?}");
        }
    }

    #[test]
    fn brass_token_is_c8ae74() {
        assert_eq!(ACCENT_BRASS, Color32::from_rgb(0xc8, 0xae, 0x74));
        assert_eq!(ACCENT_BRASS.to_srgba_unmultiplied(), [200, 174, 116, 255]);
    }

    #[test]
    fn bg_void_token_is_12171d() {
        assert_eq!(BG_VOID, Color32::from_rgb(0x12, 0x17, 0x1d));
        assert_eq!(BG_VOID.to_srgba_unmultiplied(), [18, 23, 29, 255]);
    }

    #[test]
    fn text_primary_token_is_ece7da() {
        assert_eq!(TEXT_PRIMARY, Color32::from_rgb(0xec, 0xe7, 0xda));
        assert_eq!(TEXT_PRIMARY.to_srgba_unmultiplied(), [236, 231, 218, 255]);
    }

    #[test]
    fn panel_token_is_opaque() {
        // Panels are opaque: the map must not show through the text.
        assert_eq!(BG_PANEL.to_srgba_unmultiplied(), [18, 23, 29, 255]);
        // Semi-transparent colours round-trip through premultiplied storage
        // with at most +/-1 per channel, so only the alpha is exact here.
        assert_eq!(BORDER_STRONG.to_srgba_unmultiplied()[3], 115);
    }

    #[test]
    fn hover_is_lighter_than_normal() {
        assert!(luminance(BG_CARD_HOVER) > luminance(BG_CARD));
        assert!(luminance(BUTTON_BG_HOVER) > luminance(BUTTON_BG));
    }

    #[test]
    fn button_variants_share_one_surface_and_primary_alone_is_brass() {
        let rest = |variant| button_palette(variant, false);
        let hover = |variant| button_palette(variant, true);
        let plate = |palette: ButtonPalette| palette.plate.map(|(skin, _)| skin);
        assert_eq!(plate(rest(ButtonVariant::Primary)), Some(Skin::Primary));
        assert_eq!(rest(ButtonVariant::Primary).text, BUTTON_PRIMARY_TEXT);
        for variant in [ButtonVariant::Secondary, ButtonVariant::Danger] {
            assert_eq!(plate(rest(variant)), Some(Skin::Button));
            assert_ne!(rest(variant).plate, hover(variant).plate);
        }
        assert_eq!(rest(ButtonVariant::Danger).text, BUTTON_DANGER_TEXT);
        assert_eq!(rest(ButtonVariant::Ghost).plate, None);
    }

    #[test]
    fn quality_is_coloured_only_when_low() {
        assert_eq!(quality_color(80.0), METER_NEUTRAL);
        assert_eq!(quality_color(45.0), ACCENT_AMBER);
        assert_eq!(quality_color(20.0), ACCENT_CRIMSON);
    }

    #[test]
    fn with_opacity_scales_alpha() {
        let faded = with_opacity(Color32::from_rgba_unmultiplied(10, 20, 30, 200), 0.45);
        assert_eq!(faded.to_srgba_unmultiplied()[3], 90);
    }

    #[test]
    fn apply_theme_sets_css_spacing_and_text_styles() {
        let ctx = egui::Context::default();
        apply_theme(&ctx);
        let style = ctx.style_of(egui::Theme::Dark);
        assert_eq!(style.spacing.button_padding, egui::vec2(13.0, 8.0));
        assert_eq!(style.spacing.item_spacing, egui::vec2(7.0, 4.0));
        assert_eq!(style.spacing.slider_rail_height, 5.0);
        assert_eq!(style.spacing.scroll.bar_width, 6.0);
        assert_eq!(
            style.text_styles.get(&egui::TextStyle::Body).unwrap().size,
            14.0
        );
        assert_eq!(
            style
                .text_styles
                .get(&egui::TextStyle::Button)
                .unwrap()
                .size,
            14.0
        );
        assert_eq!(
            style.text_styles.get(&egui::TextStyle::Small).unwrap().size,
            12.0
        );
        assert_eq!(
            style
                .text_styles
                .get(&egui::TextStyle::Heading)
                .unwrap()
                .size,
            23.0
        );
        assert_eq!(
            style
                .text_styles
                .get(&egui::TextStyle::Monospace)
                .unwrap()
                .size,
            13.5
        );
        let widgets = &style.visuals.widgets;
        assert_eq!(widgets.inactive.weak_bg_fill, BUTTON_BG);
        assert_eq!(widgets.inactive.bg_fill, SLIDER_TRACK);
        assert_eq!(widgets.hovered.weak_bg_fill, BUTTON_BG_HOVER);
        assert_eq!(widgets.hovered.bg_fill, SLIDER_HANDLE_HOVER);
        assert_eq!(widgets.active.weak_bg_fill, BUTTON_BG_PRESSED);
        assert_eq!(widgets.active.bg_fill, ACCENT_BRASS);
        assert_eq!(
            widgets.inactive.corner_radius,
            CornerRadius::same(RADIUS_SM)
        );
        assert_eq!(style.visuals.selection.bg_fill, SELECTED_BG);
        assert_eq!(style.visuals.selection.stroke.color, ACCENT_BRASS);
    }

    #[test]
    fn buttons_paint_headless_in_every_variant_and_state() {
        let ctx = egui::Context::default();
        apply_theme(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_width(720.0);
            ui.vertical(|ui| {
                for variant in [
                    ButtonVariant::Primary,
                    ButtonVariant::Secondary,
                    ButtonVariant::Ghost,
                    ButtonVariant::Danger,
                ] {
                    for size in [ButtonSize::Small, ButtonSize::Medium] {
                        let _ = button(ui, "Etichetta", variant, size);
                        let _ = button_enabled(ui, "Disabilitato", variant, size, false);
                        let _ = CommandButton::new("Riga", variant)
                            .icon(Icon::Play)
                            .hint("ESC")
                            .show(ui);
                        let _ = CommandButton::new("Riga", variant)
                            .icon(Icon::Save)
                            .hint("3 slot")
                            .show(ui);
                    }
                }
                let _ = icon_button(
                    ui,
                    Icon::Close,
                    ButtonVariant::Ghost,
                    ButtonSize::Medium,
                    Some("Chiudi"),
                );
                let _ = button_block(ui, "Blocco", ButtonVariant::Primary, ButtonSize::Medium);
                let mut value = String::from("partita_1");
                let _ = text_input(
                    ui,
                    "test",
                    &mut value,
                    "Nome",
                    180.0,
                    32.0,
                    Some(Icon::Search),
                );
            });
        });
        output.textures_delta.clear();
    }

    #[test]
    fn semantic_status_and_chrome_tokens_match_layout_css() {
        assert_eq!(TEXT_OK, Color32::from_rgb(0x84, 0xc2, 0x94));
        assert_eq!(TEXT_WARN, Color32::from_rgb(0xde, 0xc0, 0x84));
        assert_eq!(TEXT_DANGER, Color32::from_rgb(0xe0, 0x7b, 0x7b));
        assert_eq!(TEXT_CRITICAL, Color32::from_rgb(0xfd, 0xa4, 0xaf));
        assert_eq!(SELECTED_BORDER.to_srgba_unmultiplied()[3], 128);
        approx_rgba(BG_CHROME, [18, 23, 29, 255]);
    }

    #[test]
    fn laffer_and_vote_tokens_match_web_inline_styles() {
        assert_eq!(LAFFER_OVER_TEXT, Color32::from_rgb(240, 166, 166));
        assert_eq!(LAFFER_OK_TEXT, Color32::from_rgb(158, 168, 179));
        assert_eq!(LAFFER_OVER_VALUE, Color32::from_rgb(230, 148, 148));
        assert_eq!(LAFFER_OK_VALUE, Color32::from_rgb(229, 212, 166));
        assert_eq!(LAFFER_BAR_TICK, Color32::from_rgb(229, 212, 166));
        assert_eq!(LAFFER_WARNING_TEXT, Color32::from_rgb(235, 155, 155));
        approx_rgba(LAFFER_BAR_OK, [110, 168, 125, 87]);
        approx_rgba(LAFFER_BAR_OVER_END, [194, 93, 93, 148]);
        assert_eq!(VOTE_YES_TEXT, Color32::from_rgb(143, 209, 160));
        assert_eq!(VOTE_NO_TEXT, Color32::from_rgb(230, 148, 148));
        assert_eq!(VOTE_ABSTAIN_TEXT, Color32::from_rgb(180, 191, 203));
        assert_eq!(TEXT_SOFT_BRASS, Color32::from_rgb(229, 207, 153));
    }

    #[test]
    fn floating_shell_tokens_and_shadows_match_layout_css() {
        approx_rgba(BORDER_GLASS, [170, 180, 192, 36]);
        assert_eq!(MAP_LEGEND_LABEL, Color32::from_rgb(0xd8, 0xd2, 0xc3));
        approx_rgba(MAP_LABEL_PROVINCE, [16, 21, 28, 190]);
        approx_rgba(DRAWER_FOOTER_BG, [7, 12, 24, 199]);
        approx_rgba(INSPECTOR_AT_WAR_BORDER, [194, 93, 93, 166]);
        let glass = shadow_glass();
        assert_eq!(glass.offset, [0, 4]);
        assert_eq!(glass.blur, 16);
        approx_rgba(glass.color, [5, 8, 12, 110]);
        let visuals = war_room_visuals();
        assert_eq!(visuals.window_shadow.offset, glass.offset);
        assert_eq!(visuals.window_shadow.blur, glass.blur);
    }

    #[test]
    fn segmented_button_and_meter_paint_headless_in_every_state() {
        let ctx = egui::Context::default();
        apply_theme(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            ui.set_width(360.0);
            ui.horizontal_wrapped(|ui| {
                let _ = segmented_button(ui, "Attivo", true, true);
                let _ = segmented_button(ui, "Idle", false, true);
                let _ = segmented_button(ui, "Disabilitato", false, false);
            });
            let _ = switch(ui, true);
            let _ = switch(ui, false);
            let _ = tile(ui, egui::vec2(120.0, 40.0));
            let _ = choice_tile(ui, egui::vec2(120.0, 40.0), true);
            let _ = tab_bar(ui, &["Uno", "Due"], 0);
            combo(ui, "test-combo", "Voce", 120.0, |_| {});
            let _ = meter(ui, 0.0, ACCENT_EMERALD, 200.0, 5.0);
            let _ = meter(ui, 0.5, ACCENT_AMBER, 200.0, 5.0);
            let _ = meter(ui, 1.4, ACCENT_CRIMSON, 200.0, 5.0);
            let _ = meter(ui, f32::NAN, TEXT_DANGER, 0.0, 4.0);
        });
        output.textures_delta.clear();
    }
}
