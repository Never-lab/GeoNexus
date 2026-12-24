//! War-room egui theme ported from `src/styles/theme.css` / `layout.css`.
//!
//! `apply_theme` is not wired yet: the lead adds `mod theme;` and calls it
//! from the egui context setup in wave 2. Tokens are `pub` so `ui.rs` can
//! reuse them in panels (custom fills, rich text, badges).
//!
//! egui `Visuals` limits vs CSS, applied faithfully where possible:
//! - `.btn-primary` is a linear gradient (#5d6e54 -> #485842): egui fills are
//!   a single `Color32`, so both stops (+ hover stops/borders) are exposed
//!   as constants for a per-widget fill in `ui.rs`; global button visuals
//!   use the plain `.btn` gunmetal tokens.
//! - `.btn:active` only translates 1px: no egui equivalent, the active
//!   `weak_bg_fill` is the darker input fill instead.
//! - Slider rail and handle share `WidgetVisuals::bg_fill` in egui: the
//!   inactive fill is the brass rail tint (CSS gradient start), hovered is
//!   the CSS thumb-hover colour and active is solid brass. The same fill
//!   tints checkbox/radio boxes and the thin scrollbar handle.
//! - Selectable-label selected text/border share `selection.stroke`:
//!   solid brass is used (CSS inset border is brass at 0.45 alpha and its
//!   text is #f0e6cc, exposed as `SELECTED_TEXT` for rich-text overrides).
//! - CSS shadows/bevel (`--shadow-glass`, `--shadow-modal`, `--bevel-top`)
//!   map approximately to egui `window_shadow`/`popup_shadow`; the inset
//!   top bevel has no egui equivalent and is dropped.

use bevy_egui::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};

// --- Backgrounds (theme.css:7-15) -------------------------------------------

/// `--bg-void` #12171d (theme.css:7).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BG_VOID: Color32 = Color32::from_rgb(18, 23, 29);
/// `--bg-deep` #151b22 (theme.css:8).
pub const BG_DEEP: Color32 = Color32::from_rgb(21, 27, 34);
/// `--bg-panel` rgba(18,23,29,0.96) (theme.css:9).
pub const BG_PANEL: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 245);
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
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BG_GLASS_SUBTLE: Color32 = Color32::from_rgba_unmultiplied_const(20, 25, 32, 240);

// --- Borders (theme.css:18-20) ----------------------------------------------

/// `--border-subtle` rgba(154,165,177,0.17) (theme.css:18).
pub const BORDER_SUBTLE: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 43);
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
/// `--accent-emerald` #6ea87d (theme.css:30).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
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

/// `--cyan-soft` rgba(200,174,116,0.14) (theme.css:36).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BRASS_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 36);
/// `--emerald-soft` rgba(110,168,125,0.15) (theme.css:37).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const EMERALD_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 38);
/// `--amber-soft` rgba(201,157,80,0.15) (theme.css:38).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const AMBER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 38);
/// `--crimson-soft` rgba(194,93,93,0.16) (theme.css:39).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const CRIMSON_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 41);
/// `--violet-soft` rgba(149,136,168,0.15) (theme.css:40).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const VIOLET_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(149, 136, 168, 38);

// --- Buttons (theme.css:245-283) --------------------------------------------

/// `.btn` background rgba(31,38,47,0.88) (theme.css:256).
pub const BUTTON_BG: Color32 = Color32::from_rgba_unmultiplied_const(31, 38, 47, 224);
/// `.btn:hover` background rgba(42,51,62,0.96), lighter (theme.css:264).
pub const BUTTON_BG_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(42, 51, 62, 245);
/// `.btn-primary` gradient top #5d6e54 (theme.css:273).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_TOP: Color32 = Color32::from_rgb(93, 110, 84);
/// `.btn-primary` gradient bottom #485842 (theme.css:273).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_BOTTOM: Color32 = Color32::from_rgb(72, 88, 66);
/// `.btn-primary:hover` gradient top #697d5f (theme.css:280).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_HOVER_TOP: Color32 = Color32::from_rgb(105, 125, 95);
/// `.btn-primary:hover` gradient bottom #52644b (theme.css:280).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_HOVER_BOTTOM: Color32 = Color32::from_rgb(82, 100, 75);
/// `.btn-primary` border rgba(182,166,122,0.58), brass (theme.css:274).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(182, 166, 122, 148);
/// `.btn-primary:hover` border rgba(214,194,140,0.78) (theme.css:281).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_HOVER_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(214, 194, 140, 199);
/// `.btn-primary` text #f3eee0 (theme.css:275).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const BUTTON_PRIMARY_TEXT: Color32 = Color32::from_rgb(243, 238, 224);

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

// --- Corner radii (theme.css:52-57) -----------------------------------------

/// `--radius-xs` 3px (theme.css:52).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const RADIUS_XS: u8 = 3;
/// `--radius-sm` 5px (theme.css:53).
pub const RADIUS_SM: u8 = 5;
/// `--radius-md` 7px (theme.css:54).
pub const RADIUS_MD: u8 = 7;
/// `--radius-lg` 9px (theme.css:55).
pub const RADIUS_LG: u8 = 9;
/// `--radius-xl` 11px (theme.css:56).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const RADIUS_XL: u8 = 11;
/// `--radius-pill` 6px (theme.css:57).
pub const RADIUS_PILL: u8 = 6;

/// Apply the war-room theme to the dark egui style of `ctx`.
pub fn apply_theme(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |style| {
        style.visuals = war_room_visuals();
        // Range rail 5px (theme.css:541); thumb is a brass circle (theme.css:548-557).
        style.spacing.slider_rail_height = 5.0;
        // Thin 6px scrollbars (theme.css:165-168).
        let mut scroll = egui::style::ScrollStyle::thin();
        scroll.bar_width = 6.0;
        scroll.floating_width = 6.0;
        scroll.floating_allocated_width = 6.0;
        style.spacing.scroll = scroll;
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
    visuals.window_shadow = Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied_const(5, 8, 12, 158),
    };
    visuals.window_fill = BG_PANEL;
    visuals.window_stroke = Stroke::new(1.0, BORDER_STRONG);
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
    widgets.inactive.bg_stroke = Stroke::new(1.0, BORDER_SUBTLE);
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

    // Active/pressed: darker input fill (CSS only shifts 1px, theme.css:268-270);
    // slider handle solid brass while dragging.
    widgets.active.bg_fill = ACCENT_BRASS;
    widgets.active.weak_bg_fill = BG_INPUT;
    widgets.active.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    widgets.active.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.active.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.active.expansion = 0.0;

    // Open (e.g. combo box): card-hover surface with brass-strong border.
    widgets.open.bg_fill = BG_CARD_HOVER;
    widgets.open.weak_bg_fill = BG_CARD_HOVER;
    widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.open.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.open.expansion = 0.0;

    visuals
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: Color32) -> f32 {
        let [r, g, b, _] = color.to_srgba_unmultiplied();
        0.2126 * r as f32 + 0.7152 * g as f32 + 0.0722 * b as f32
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
    fn panel_token_keeps_css_alpha() {
        // rgba(18,23,29,0.96): 0.96 * 255 rounds to 245.
        assert_eq!(BG_PANEL.to_srgba_unmultiplied(), [18, 23, 29, 245]);
        // Semi-transparent colours round-trip through premultiplied storage
        // with at most +/-1 per channel, so only the alpha is exact here.
        assert_eq!(BORDER_STRONG.to_srgba_unmultiplied()[3], 115);
    }

    #[test]
    fn hover_is_lighter_than_normal() {
        assert!(luminance(BG_CARD_HOVER) > luminance(BG_CARD));
        assert!(luminance(BUTTON_BG_HOVER) > luminance(BUTTON_BG));
    }
}
