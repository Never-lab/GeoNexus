//! War-room egui theme ported from `src/styles/theme.css` / `layout.css`.
//!
//! `apply_theme` is the single source of truth for the egui style and is
//! re-applied once per frame before the panels are drawn (`ui.rs`). Tokens
//! and the reusable button/input API below are consumed by `ui.rs` and
//! `modals.rs` so menu, modals and HUD share the same `.btn` system.
//!
//! egui `Visuals` limits vs CSS, applied faithfully where possible:
//! - `.btn-primary` is a linear gradient (#5d6e54 -> #485842): drawn as a
//!   per-vertex coloured `Mesh` in `theme::button` (hover stops, border,
//!   text and shadow included); global button visuals use the `.btn` tokens.
//! - `.btn:active` only translates 1px: the button API shades pressed fills
//!   and shifts the content down 1px; `active.weak_bg_fill` is the darker
//!   button fill for standard `ui.button` widgets.
//! - Slider rail and handle share `WidgetVisuals::bg_fill` in egui: the
//!   inactive fill is the brass rail tint (CSS gradient start), hovered is
//!   the CSS thumb-hover colour and active is solid brass. The same fill
//!   tints checkbox/radio boxes and the thin scrollbar handle.
//! - Selectable-label selected text/border share `selection.stroke`:
//!   solid brass is used (CSS inset border is brass at 0.45 alpha and its
//!   text is #f0e6cc, exposed as `SELECTED_TEXT` for rich-text overrides).
//! - CSS shadows/bevel (`--shadow-glass`, `--shadow-modal`, `--bevel-top`)
//!   map approximately to egui `window_shadow`/`popup_shadow` and
//!   `Shadow::as_shape` for the primary button; the inset top bevel has no
//!   egui equivalent and is dropped (primary buttons draw a 1px highlight).

use bevy_egui::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};

use crate::icons::{self, Icon};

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
pub const BRASS_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 36);
/// `--emerald-soft` rgba(110,168,125,0.15) (theme.css:37).
pub const EMERALD_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 38);
/// `--amber-soft` rgba(201,157,80,0.15) (theme.css:38).
pub const AMBER_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 38);
/// `--crimson-soft` rgba(194,93,93,0.16) (theme.css:39).
pub const CRIMSON_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 41);
/// `--violet-soft` rgba(149,136,168,0.15) (theme.css:40).
// Theme token API, consumed progressively by the UI.
#[allow(dead_code)]
pub const VIOLET_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(149, 136, 168, 38);

// --- Buttons (theme.css:245-330) --------------------------------------------

/// `.btn` background rgba(31,38,47,0.88) (theme.css:256).
pub const BUTTON_BG: Color32 = Color32::from_rgba_unmultiplied_const(31, 38, 47, 224);
/// `.btn:hover` background rgba(42,51,62,0.96), lighter (theme.css:264).
pub const BUTTON_BG_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(42, 51, 62, 245);
/// `.button:hover` border rgba(170,180,192,0.50).
#[allow(dead_code)]
pub const BUTTON_HOVER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(170, 180, 192, 128);
/// Pressed `.btn` fill (CSS only translates 1px; we also darken the surface).
pub const BUTTON_BG_PRESSED: Color32 = Color32::from_rgba_unmultiplied_const(22, 27, 34, 245);
/// `.btn-secondary` background rgba(24,29,36,0.9) (theme.css:286).
pub const BUTTON_SECONDARY_BG: Color32 = Color32::from_rgba_unmultiplied_const(24, 29, 36, 230);
/// `.btn-secondary:hover` background rgba(34,41,51,0.96) (theme.css:294).
pub const BUTTON_SECONDARY_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(34, 41, 51, 245);
/// `.main-menu-shell .btn-secondary` background rgba(22,28,35,0.94).
pub const BUTTON_MENU_SECONDARY_BG: Color32 =
    Color32::from_rgba_unmultiplied_const(22, 28, 35, 240);
/// `.main-menu-shell .btn-secondary:hover` rgba(31,39,49,0.98).
pub const BUTTON_MENU_SECONDARY_HOVER: Color32 =
    Color32::from_rgba_unmultiplied_const(31, 39, 49, 250);
/// `.pause-menu-dialog .btn-secondary` background rgba(23,29,36,0.94).
pub const BUTTON_PAUSE_SECONDARY_BG: Color32 =
    Color32::from_rgba_unmultiplied_const(23, 29, 36, 240);
/// `.pause-menu-dialog .btn-secondary:hover` rgba(32,40,50,0.98).
pub const BUTTON_PAUSE_SECONDARY_HOVER: Color32 =
    Color32::from_rgba_unmultiplied_const(32, 40, 50, 250);
/// `.main-menu-shell .btn-secondary` border rgba(154,165,177,0.22).
pub const BUTTON_MENU_SECONDARY_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(154, 165, 177, 56);
/// `.btn-emerald` background rgba(110,168,125,0.16) (theme.css:298).
pub const BUTTON_EMERALD_BG: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 41);
/// `.btn-emerald` border rgba(110,168,125,0.42) (theme.css:299).
pub const BUTTON_EMERALD_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(110, 168, 125, 107);
/// `.btn-emerald` text #a6cfb0 (theme.css:300).
pub const BUTTON_EMERALD_TEXT: Color32 = Color32::from_rgb(166, 207, 176);
/// `.btn-emerald:hover` background rgba(110,168,125,0.26) (theme.css:304).
pub const BUTTON_EMERALD_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 66);
/// `.btn-emerald:hover` border rgba(136,192,150,0.65) (theme.css:305).
pub const BUTTON_EMERALD_HOVER_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(136, 192, 150, 166);
/// `.btn-amber` background rgba(201,157,80,0.16) (theme.css:309).
pub const BUTTON_AMBER_BG: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 41);
/// `.btn-amber` border rgba(201,157,80,0.42) (theme.css:310).
pub const BUTTON_AMBER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 107);
/// `.btn-amber` text #dec084 (theme.css:311).
pub const BUTTON_AMBER_TEXT: Color32 = Color32::from_rgb(222, 192, 132);
/// `.btn-amber:hover` background rgba(201,157,80,0.26) (theme.css:315).
pub const BUTTON_AMBER_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 66);
/// `.btn-amber:hover` border rgba(218,178,102,0.68) (theme.css:316).
pub const BUTTON_AMBER_HOVER_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(218, 178, 102, 173);
/// `.btn-danger`/`.btn-crimson` background rgba(194,93,93,0.16) (theme.css:321).
pub const BUTTON_DANGER_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 41);
/// `.btn-danger` border rgba(194,93,93,0.45) (theme.css:322).
pub const BUTTON_DANGER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 115);
/// `.btn-danger` text #dfa0a0 (theme.css:323).
pub const BUTTON_DANGER_TEXT: Color32 = Color32::from_rgb(223, 160, 160);
/// `.btn-danger:hover` background rgba(194,93,93,0.28) (theme.css:328).
pub const BUTTON_DANGER_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 71);
/// `.btn-danger:hover` border rgba(212,118,118,0.72) (theme.css:329).
pub const BUTTON_DANGER_HOVER_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(212, 118, 118, 184);
/// `.btn-ghost:hover` background rgba(148,163,184,0.12) (theme.css:339).
pub const BUTTON_GHOST_HOVER: Color32 = Color32::from_rgba_unmultiplied_const(148, 163, 184, 31);
/// `.btn-primary` gradient top #5d6e54 (theme.css:273).
pub const BUTTON_PRIMARY_TOP: Color32 = Color32::from_rgb(93, 110, 84);
/// `.btn-primary` gradient bottom #485842 (theme.css:273).
pub const BUTTON_PRIMARY_BOTTOM: Color32 = Color32::from_rgb(72, 88, 66);
/// `.btn-primary:hover` gradient top #697d5f (theme.css:280).
pub const BUTTON_PRIMARY_HOVER_TOP: Color32 = Color32::from_rgb(105, 125, 95);
/// `.btn-primary:hover` gradient bottom #52644b (theme.css:280).
pub const BUTTON_PRIMARY_HOVER_BOTTOM: Color32 = Color32::from_rgb(82, 100, 75);
/// Pressed `.btn-primary` gradient stops (darker than the rest state).
pub const BUTTON_PRIMARY_PRESSED_TOP: Color32 = Color32::from_rgb(64, 79, 58);
/// Pressed `.btn-primary` bottom stop.
pub const BUTTON_PRIMARY_PRESSED_BOTTOM: Color32 = Color32::from_rgb(54, 67, 50);
/// `.btn-primary` border rgba(182,166,122,0.58), brass (theme.css:274).
pub const BUTTON_PRIMARY_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(182, 166, 122, 148);
/// `.btn-primary:hover` border rgba(214,194,140,0.78) (theme.css:281).
pub const BUTTON_PRIMARY_HOVER_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(214, 194, 140, 199);
/// `.btn-primary` text #f3eee0 (theme.css:275).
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

// --- Semantic status, HUD chrome and rail/ticker tokens --------------------
// Sources: layout.css:323-545 (HUD chips, date box, speed controls),
// 548-628 (nav rail), 630-720 (command drawer), 907-1106 (dock, ticker).

/// Deep popover surface rgba(16,21,27,0.98) (`.hud-kpi-popover`, layout.css:349).
pub const BG_POPOVER: Color32 = Color32::from_rgba_unmultiplied_const(16, 21, 27, 250);
/// Chrome surface rgba(18,23,29,0.96) (`.nav-rail`, `.command-drawer`, `.news-ticker`).
pub const BG_CHROME: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 245);
/// Dark select/input surface rgba(14,18,23,0.92) (`.map-mode-select`).
pub const BG_INPUT_DARK: Color32 = Color32::from_rgba_unmultiplied_const(14, 18, 23, 235);
/// Active pill/segment outline rgba(200,174,116,0.50) (`.nav-rail-btn.active`).
pub const SELECTED_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 128);

/// Positive KPI/feedback text #84c294 (`.tone-positive`).
pub const TEXT_OK: Color32 = Color32::from_rgb(0x84, 0xc2, 0x94);
/// Neutral/caution KPI text #dec084 (`.tone-neutral`).
pub const TEXT_WARN: Color32 = Color32::from_rgb(0xde, 0xc0, 0x84);
/// Negative KPI/feedback text #e07b7b (`.tone-negative`).
pub const TEXT_DANGER: Color32 = Color32::from_rgb(0xe0, 0x7b, 0x7b);
/// Warning ticker/title text #fde68a (`.severity-warning`).
pub const TEXT_WARNING_SOFT: Color32 = Color32::from_rgb(0xfd, 0xe6, 0x8a);
/// Critical ticker/title text #fda4af (`.severity-critical`).
pub const TEXT_CRITICAL: Color32 = Color32::from_rgb(0xfd, 0xa4, 0xaf);
/// Crimson accent legible on dark surfaces #f0b8b8.
pub const ACCENT_CRIMSON_TEXT: Color32 = Color32::from_rgb(0xf0, 0xb8, 0xb8);

/// HUD chip idle surface rgba(25,31,39,0.88) (layout.css:329).
pub const HUD_CHIP_BG: Color32 = Color32::from_rgba_unmultiplied_const(25, 31, 39, 224);
/// `.hud-kpi-chip.state-ok` border rgba(110,168,125,0.34).
pub const HUD_CHIP_OK_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 87);
/// `.hud-kpi-chip.state-warn` fill rgba(201,157,80,0.11).
pub const HUD_CHIP_WARN_BG: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 28);
/// `.hud-kpi-chip.state-warn` border rgba(201,157,80,0.44).
pub const HUD_CHIP_WARN_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 112);
/// `.hud-kpi-chip.state-danger` fill rgba(194,93,93,0.15).
pub const HUD_CHIP_DANGER_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 38);
/// `.hud-kpi-chip.state-danger` border rgba(194,93,93,0.54).
pub const HUD_CHIP_DANGER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 138);
/// `.hud-date-box` surface rgba(25,31,39,0.92).
pub const HUD_DATE_BOX_BG: Color32 = Color32::from_rgba_unmultiplied_const(25, 31, 39, 235);
/// `.hud-date-box.is-paused` surface rgba(58,45,22,0.92).
pub const HUD_PAUSED_BG: Color32 = Color32::from_rgba_unmultiplied_const(58, 45, 22, 235);
/// `.hud-date-box.is-paused` border rgba(201,157,80,0.72).
pub const HUD_PAUSED_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 184);
/// `.hud-pause-pill` background #c99d50.
pub const HUD_PAUSE_PILL_BG: Color32 = Color32::from_rgb(0xc9, 0x9d, 0x50);
/// `.hud-pause-pill` text #161107.
pub const HUD_PAUSE_PILL_TEXT: Color32 = Color32::from_rgb(0x16, 0x11, 0x07);
/// `.speed-controls` surface rgba(20,25,32,0.94).
pub const SPEED_BG: Color32 = Color32::from_rgba_unmultiplied_const(20, 25, 32, 240);
/// `.speed-controls.is-paused` border rgba(201,157,80,0.48).
pub const SPEED_CONTROLS_PAUSED_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(201, 157, 80, 122);
/// `.speed-btn.active` background #5b7256.
pub const SPEED_ACTIVE_BG: Color32 = Color32::from_rgb(0x5b, 0x72, 0x56);
/// `.speed-btn.active` text #f3eee0.
pub const SPEED_ACTIVE_TEXT: Color32 = Color32::from_rgb(0xf3, 0xee, 0xe0);
/// `.speed-btn.paused` background #c99d50.
pub const SPEED_PAUSED_BG: Color32 = Color32::from_rgb(0xc9, 0x9d, 0x50);
/// `.speed-btn.paused` text #171208.
pub const SPEED_PAUSED_TEXT: Color32 = Color32::from_rgb(0x17, 0x12, 0x08);
/// `.speed-btn.selected-paused` background rgba(201,157,80,0.20).
pub const SPEED_SELECTED_PAUSED_BG: Color32 =
    Color32::from_rgba_unmultiplied_const(201, 157, 80, 51);
/// `.speed-btn.selected-paused` text #f0dfa8.
pub const SPEED_SELECTED_PAUSED_TEXT: Color32 = Color32::from_rgb(0xf0, 0xdf, 0xa8);
/// `.speed-btn.selected-paused` inset outline rgba(201,157,80,0.62).
pub const SPEED_SELECTED_PAUSED_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(201, 157, 80, 158);
/// `.speed-btn:hover` wash rgba(154,165,177,0.14).
pub const SPEED_HOVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 36);

/// `.nav-rail-btn:hover` background rgba(42,50,61,0.78).
pub const RAIL_HOVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(42, 50, 61, 199);
/// `.nav-rail-btn.active` background rgba(200,174,116,0.15).
pub const RAIL_ACTIVE_BG: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 38);
/// `.nav-rail-btn.active` border rgba(200,174,116,0.50).
pub const RAIL_ACTIVE_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 128);
/// Floating card outline rgba(170,180,192,0.24) (`.command-drawer`, `.map-mode-pill`).
pub const BORDER_GLASS: Color32 = Color32::from_rgba_unmultiplied_const(170, 180, 192, 61);
/// HUD bottom divider rgba(196,174,118,0.26) (`layout.css` `.top-hud`).
pub const HUD_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(196, 174, 118, 66);
/// Map legend label #d8d2c3 (`.map-legend` inline label).
pub const MAP_LEGEND_LABEL: Color32 = Color32::from_rgb(0xd8, 0xd2, 0xc3);
/// Province labels: attenuated secondary text, visually below nation labels.
#[allow(dead_code)]
pub const MAP_LABEL_PROVINCE: Color32 = Color32::from_rgba_unmultiplied_const(180, 191, 203, 168);
/// Drawer header surface rgba(25,31,39,0.85) (`.drawer-header`).
pub const DRAWER_HEADER_BG: Color32 = Color32::from_rgba_unmultiplied_const(25, 31, 39, 217);
/// Drawer header divider rgba(200,174,116,0.22) (`.drawer-header`).
pub const DRAWER_HEADER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 56);
/// Drawer footer surface rgba(7,12,24,0.78) (`.drawer-footer`).
pub const DRAWER_FOOTER_BG: Color32 = Color32::from_rgba_unmultiplied_const(7, 12, 24, 199);
/// Foreign inspector surface rgba(18,23,29,0.97) (`.foreign-inspector`).
pub const BG_INSPECTOR: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 247);
/// Foreign inspector border while at war rgba(194,93,93,0.65).
pub const INSPECTOR_AT_WAR_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(194, 93, 93, 166);

/// `--shadow-glass`: offset [0,10], blur 28, rgba(5,8,12,158) (theme.css:46).
pub fn shadow_glass() -> Shadow {
    Shadow {
        offset: [0, 10],
        blur: 28,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(5, 8, 12, 158),
    }
}

/// `.map-legend` shadow 0 4px 14px rgba(4,7,10,0.5).
pub fn shadow_light() -> Shadow {
    Shadow {
        offset: [0, 4],
        blur: 14,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(4, 7, 10, 128),
    }
}
/// `.news-ticker` top border rgba(196,174,118,0.24).
pub const TICKER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(196, 174, 118, 61);
/// `.ticker-label` wash rgba(200,174,116,0.14).
pub const TICKER_LABEL_BG: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 36);
/// `.ticker-label` divider rgba(200,174,116,0.30).
pub const TICKER_LABEL_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 77);
/// `.ticker-item:hover` wash rgba(148,163,184,0.10).
pub const TICKER_HOVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(148, 163, 184, 26);

// --- Laffer, votes, rows and special state tokens -----------------------------
// Sources: EconomyPanel.tsx, ParliamentHemicycle.tsx, PoliticsPanel.tsx and
// CampaignPanel.tsx inline colours (web `573eaa5`).

/// Laffer badge background beyond the peak (rgba(194,93,93,0.22)).
pub const LAFFER_OVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 56);
/// Laffer badge border beyond the peak (rgba(194,93,93,0.50)).
pub const LAFFER_OVER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 128);
/// Laffer badge text beyond the peak #f0a6a6.
pub const LAFFER_OVER_TEXT: Color32 = Color32::from_rgb(0xf0, 0xa6, 0xa6);
/// Laffer badge background within the peak (rgba(154,165,177,0.14)).
pub const LAFFER_OK_BG: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 36);
/// Laffer badge border within the peak (rgba(154,165,177,0.22)).
pub const LAFFER_OK_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 56);
/// Laffer badge text within the peak #9ea8b3.
pub const LAFFER_OK_TEXT: Color32 = Color32::from_rgb(0x9e, 0xa8, 0xb3);
/// Current tax value colour beyond the peak #e69494.
pub const LAFFER_OVER_VALUE: Color32 = Color32::from_rgb(0xe6, 0x94, 0x94);
/// Current tax value colour within the peak #e5d4a6.
pub const LAFFER_OK_VALUE: Color32 = Color32::from_rgb(0xe5, 0xd4, 0xa6);
/// Highlighted over-Laffer row fill rgba(194,93,93,0.08).
pub const LAFFER_ROW_OVER_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 20);
/// Highlighted over-Laffer row border rgba(194,93,93,0.34).
pub const LAFFER_ROW_OVER_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 87);
/// Laffer zone bar optimal fill rgba(110,168,125,0.34).
pub const LAFFER_BAR_OK: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 87);
/// Laffer zone bar diminishing-returns start rgba(194,93,93,0.45).
pub const LAFFER_BAR_OVER_START: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 115);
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
/// Vote breakdown panel fill rgba(13,17,22,0.84).
pub const VOTE_PANEL_BG: Color32 = Color32::from_rgba_unmultiplied_const(13, 17, 22, 214);
/// Soft vote panel fill rgba(13,17,22,0.65).
pub const VOTE_PANEL_BG_SOFT: Color32 = Color32::from_rgba_unmultiplied_const(13, 17, 22, 166);
/// Vote breakdown panel border rgba(200,174,116,0.38).
pub const VOTE_PANEL_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 97);
/// Soft vote panel border rgba(154,165,177,0.14).
pub const VOTE_PANEL_BORDER_SOFT: Color32 =
    Color32::from_rgba_unmultiplied_const(154, 165, 177, 36);
/// Positive factor chip fill rgba(110,168,125,0.16).
pub const VOTE_FACTOR_POS_BG: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 41);
/// Negative factor chip fill rgba(194,93,93,0.16).
pub const VOTE_FACTOR_NEG_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 41);
/// Neutral factor chip fill rgba(154,165,177,0.12).
pub const VOTE_FACTOR_ZERO_BG: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 31);
/// Inspected party chip fill rgba(200,174,116,0.22).
pub const PARTY_INSPECTED_BG: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 56);
/// Inspected party chip border rgba(200,174,116,0.78).
pub const PARTY_INSPECTED_BORDER: Color32 =
    Color32::from_rgba_unmultiplied_const(200, 174, 116, 199);

/// Dark action row fill rgba(14,18,23,0.72).
pub const ROW_DARK_BG: Color32 = Color32::from_rgba_unmultiplied_const(14, 18, 23, 184);
/// Dark action row fill for campaign cards rgba(13,17,22,0.72).
pub const ROW_DARK_BG_DEEP: Color32 = Color32::from_rgba_unmultiplied_const(13, 17, 22, 184);
/// Dark action row border rgba(154,165,177,0.16).
pub const ROW_DARK_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 41);
/// Opposition card amber border rgba(201,157,80,0.36).
pub const OPPOSITION_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 92);
/// No-confidence row fill rgba(194,93,93,0.12).
pub const DANGER_ROW_BG: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 31);
/// No-confidence row border rgba(194,93,93,0.44).
pub const DANGER_ROW_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 112);
/// Warm brass heading text #e5cf99.
pub const TEXT_SOFT_BRASS: Color32 = Color32::from_rgb(0xe5, 0xcf, 0x99);
/// Pale danger heading text #f3d2d2.
pub const TEXT_DANGER_PALE: Color32 = Color32::from_rgb(0xf3, 0xd2, 0xd2);
/// Muted danger description #c8b3b3.
pub const TEXT_DANGER_MUTED: Color32 = Color32::from_rgb(0xc8, 0xb3, 0xb3);
/// Cool gray action description #9aa4ae.
pub const TEXT_MUTED_COOL: Color32 = Color32::from_rgb(0x9a, 0xa4, 0xae);
/// Vote reason grid text #cbd5e1.
pub const TEXT_REASON: Color32 = Color32::from_rgb(0xcb, 0xd5, 0xe1);

// --- Corner radii (theme.css:52-57) -----------------------------------------

/// `--radius-xs` 3px (theme.css:52).
pub const RADIUS_XS: u8 = 3;
/// `--radius-sm` 5px (theme.css:53).
pub const RADIUS_SM: u8 = 5;
/// `--radius-md` 7px (theme.css:54).
pub const RADIUS_MD: u8 = 7;
/// `--radius-lg` 9px (theme.css:55).
pub const RADIUS_LG: u8 = 9;
/// `--radius-xl` 11px (theme.css:56).
pub const RADIUS_XL: u8 = 11;
/// `--radius-pill` 6px (theme.css:57).
pub const RADIUS_PILL: u8 = 6;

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
        scroll.floating_allocated_width = 6.0;
        style.spacing.scroll = scroll;
        // Enlarged, high-legibility grand-strategy typography scale across all panels.
        // `Proportional` family was already swapped to Inter-Regular by
        // `ensure_cartographic_fonts` above, so `FontId::proportional` resolves
        // to Inter without another `ctx.fonts()` read-lock (avoids RwLock
        // deadlock with the `set_fonts` write-lock just acquired).
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(12.5));
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(14.5));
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
    widgets.open.bg_stroke = Stroke::new(1.0, BORDER_STRONG);
    widgets.open.fg_stroke = Stroke::new(1.0, TEXT_PRIMARY);
    widgets.open.corner_radius = CornerRadius::same(RADIUS_SM);
    widgets.open.expansion = 0.0;

    visuals
}

// --- Gradient helpers -------------------------------------------------------

/// Linear interpolation between two sRGBA colours (unmultiplied channels).
pub fn mix_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let [ar, ag, ab, aa] = a.to_srgba_unmultiplied();
    let [br, bg, bb, ba] = b.to_srgba_unmultiplied();
    let lerp = |x: u8, y: u8| -> u8 {
        (f32::from(x) + (f32::from(y) - f32::from(x)) * t)
            .round()
            .clamp(0.0, 255.0) as u8
    };
    Color32::from_rgba_unmultiplied(lerp(ar, br), lerp(ag, bg), lerp(ab, bb), lerp(aa, ba))
}

/// Returns `color` with its alpha scaled by `factor` (for disabled/opacity states).
pub fn with_opacity(color: Color32, factor: f32) -> Color32 {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let alpha = (f32::from(a) * factor.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(r, g, b, alpha)
}

/// Builds a rounded rectangle filled with a per-vertex coloured triangle-fan
/// mesh: `color_at` is evaluated at each vertex, so linear gradients are
/// interpolated smoothly by the GPU without any texture dependency.
/// Returns `Shape::Noop` for degenerate rects; can be reserved with
/// `Painter::add(Shape::Noop)` and replaced later to paint behind content.
pub fn rounded_gradient_shape<F>(
    rect: egui::Rect,
    corner_radius: CornerRadius,
    color_at: F,
) -> egui::Shape
where
    F: Fn(egui::Pos2) -> Color32,
{
    if rect.width() <= 0.5 || rect.height() <= 0.5 {
        return egui::Shape::Noop;
    }
    let max_r = (rect.width() * 0.5).min(rect.height() * 0.5);
    let nw = f32::from(corner_radius.nw).min(max_r);
    let ne = f32::from(corner_radius.ne).min(max_r);
    let sw = f32::from(corner_radius.sw).min(max_r);
    let se = f32::from(corner_radius.se).min(max_r);
    let mut pts: Vec<egui::Pos2> = Vec::new();
    let mut push = |p: egui::Pos2| {
        if pts.last().is_none_or(|last| last.distance(p) > 0.05) {
            pts.push(p);
        }
    };
    // Clockwise from the top-left edge: top, NE arc, right, SE arc, bottom,
    // SW arc, left, NW arc. Edges are sampled so multi-stop horizontal
    // gradients (crown strip, header glow) interpolate faithfully.
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        push(egui::pos2(
            rect.left() + nw + (rect.width() - nw - ne) * t,
            rect.top(),
        ));
    }
    let arc = |cx: f32, cy: f32, r: f32, start_deg: f32, end_deg: f32| -> Vec<egui::Pos2> {
        if r <= 0.5 {
            return Vec::new();
        }
        (1..=5)
            .map(|i| {
                let a = (start_deg + (end_deg - start_deg) * i as f32 / 5.0).to_radians();
                egui::pos2(cx + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    };
    for p in arc(rect.right() - ne, rect.top() + ne, ne, -90.0, 0.0) {
        push(p);
    }
    for i in 1..=2 {
        let t = i as f32 / 2.0;
        push(egui::pos2(
            rect.right(),
            rect.top() + ne + (rect.height() - ne - se) * t,
        ));
    }
    for p in arc(rect.right() - se, rect.bottom() - se, se, 0.0, 90.0) {
        push(p);
    }
    for i in 0..=8 {
        let t = i as f32 / 8.0;
        push(egui::pos2(
            rect.right() - se - (rect.width() - se - sw) * t,
            rect.bottom(),
        ));
    }
    for p in arc(rect.left() + sw, rect.bottom() - sw, sw, 90.0, 180.0) {
        push(p);
    }
    for i in 1..=2 {
        let t = i as f32 / 2.0;
        push(egui::pos2(
            rect.left(),
            rect.bottom() - sw - (rect.height() - sw - nw) * t,
        ));
    }
    for p in arc(rect.left() + nw, rect.top() + nw, nw, 180.0, 270.0) {
        push(p);
    }
    if pts.len() < 3 {
        return egui::Shape::Noop;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.center(), color_at(rect.center()));
    for &p in &pts {
        mesh.colored_vertex(p, color_at(p));
    }
    let count = pts.len() as u32;
    for i in 1..=count {
        let next = if i == count { 1 } else { i + 1 };
        mesh.add_triangle(0, i, next);
    }
    egui::Shape::mesh(mesh)
}

/// Paints a rounded rectangle filled with a per-vertex coloured gradient.
pub fn paint_rounded_gradient<F>(
    painter: &egui::Painter,
    rect: egui::Rect,
    corner_radius: CornerRadius,
    color_at: F,
) where
    F: Fn(egui::Pos2) -> Color32,
{
    let shape = rounded_gradient_shape(rect, corner_radius, color_at);
    if !matches!(shape, egui::Shape::Noop) {
        painter.add(shape);
    }
}

/// Vertical two-stop gradient shape inside a rounded rect.
pub fn vertical_gradient_shape(
    rect: egui::Rect,
    corner_radius: CornerRadius,
    top: Color32,
    bottom: Color32,
) -> egui::Shape {
    let height = rect.height().max(1.0);
    rounded_gradient_shape(rect, corner_radius, |pos| {
        mix_color(top, bottom, (pos.y - rect.top()) / height)
    })
}

fn sample_stops(stops: &[(f32, Color32)], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    let t = t.clamp(0.0, 1.0);
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if t <= t1 {
            let span = (t1 - t0).max(f32::EPSILON);
            return mix_color(c0, c1, (t - t0) / span);
        }
    }
    stops[stops.len() - 1].1
}

/// Horizontal multi-stop gradient shape inside a rounded rect.
pub fn horizontal_stops_shape(
    rect: egui::Rect,
    corner_radius: CornerRadius,
    stops: &[(f32, Color32)],
) -> egui::Shape {
    let width = rect.width().max(1.0);
    rounded_gradient_shape(rect, corner_radius, |pos| {
        sample_stops(stops, (pos.x - rect.left()) / width)
    })
}

/// Horizontal multi-stop gradient painted into a rounded rect.
pub fn paint_horizontal_stops(
    painter: &egui::Painter,
    rect: egui::Rect,
    corner_radius: CornerRadius,
    stops: &[(f32, Color32)],
) {
    let shape = horizontal_stops_shape(rect, corner_radius, stops);
    if !matches!(shape, egui::Shape::Noop) {
        painter.add(shape);
    }
}

// --- Reusable button API (.btn / theme.css:245-364) ------------------------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ButtonVariant {
    /// Plain `.btn` surface (standard `ui.button` widgets reuse the same tokens).
    #[allow(dead_code)]
    Base,
    Primary,
    Secondary,
    Ghost,
    Emerald,
    Amber,
    Danger,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    /// CSS padding (x horizontal, y vertical): `.btn` 13x8, `.btn-sm` 9x5,
    /// `.btn-lg` 20x11.
    fn padding(self) -> egui::Vec2 {
        match self {
            Self::Small => egui::vec2(9.0, 5.0),
            Self::Medium => egui::vec2(13.0, 8.0),
            Self::Large => egui::vec2(20.0, 11.0),
        }
    }

    fn font_size(self) -> f32 {
        match self {
            Self::Small => 11.5,
            Self::Medium => 12.5,
            Self::Large => 14.0,
        }
    }

    fn radius(self) -> u8 {
        match self {
            Self::Small => 6,
            Self::Medium => 5,
            Self::Large => 10,
        }
    }

    fn icon_size(self) -> f32 {
        match self {
            Self::Small => 13.0,
            Self::Medium => 15.0,
            Self::Large => 16.0,
        }
    }

    fn min_height(self) -> f32 {
        match self {
            Self::Small => 24.0,
            Self::Medium => 30.0,
            Self::Large => 38.0,
        }
    }
}

/// Contextual CSS overrides for `.btn-secondary` (layout.css:1126-1155).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSurface {
    #[default]
    Standard,
    MainMenu,
    PauseMenu,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ButtonPalette {
    pub fill: Color32,
    pub gradient_top: Option<Color32>,
    pub gradient_bottom: Option<Color32>,
    pub border: Color32,
    pub text: Color32,
    pub icon: Color32,
    pub primary_shadow: bool,
}

/// Pure colour resolution for a button variant/surface/hover state. Exposed
/// for tests and reused by the painter.
pub fn button_palette(
    variant: ButtonVariant,
    surface: ButtonSurface,
    hovered: bool,
) -> ButtonPalette {
    match variant {
        ButtonVariant::Primary => ButtonPalette {
            fill: if hovered {
                BUTTON_PRIMARY_HOVER_BOTTOM
            } else {
                BUTTON_PRIMARY_BOTTOM
            },
            gradient_top: Some(if hovered {
                BUTTON_PRIMARY_HOVER_TOP
            } else {
                BUTTON_PRIMARY_TOP
            }),
            gradient_bottom: Some(if hovered {
                BUTTON_PRIMARY_HOVER_BOTTOM
            } else {
                BUTTON_PRIMARY_BOTTOM
            }),
            border: if hovered {
                BUTTON_PRIMARY_HOVER_BORDER
            } else {
                BUTTON_PRIMARY_BORDER
            },
            text: BUTTON_PRIMARY_TEXT,
            icon: BUTTON_PRIMARY_TEXT,
            primary_shadow: true,
        },
        ButtonVariant::Base => ButtonPalette {
            fill: if hovered { BUTTON_BG_HOVER } else { BUTTON_BG },
            gradient_top: None,
            gradient_bottom: None,
            border: if hovered {
                BORDER_MEDIUM
            } else {
                BORDER_SUBTLE
            },
            text: TEXT_PRIMARY,
            icon: TEXT_PRIMARY,
            primary_shadow: false,
        },
        ButtonVariant::Secondary => {
            let (fill, border, text) = match surface {
                ButtonSurface::MainMenu => (
                    if hovered {
                        BUTTON_MENU_SECONDARY_HOVER
                    } else {
                        BUTTON_MENU_SECONDARY_BG
                    },
                    if hovered {
                        BORDER_STRONG
                    } else {
                        BUTTON_MENU_SECONDARY_BORDER
                    },
                    TEXT_PRIMARY,
                ),
                ButtonSurface::PauseMenu => (
                    if hovered {
                        BUTTON_PAUSE_SECONDARY_HOVER
                    } else {
                        BUTTON_PAUSE_SECONDARY_BG
                    },
                    if hovered {
                        BORDER_STRONG
                    } else {
                        BUTTON_MENU_SECONDARY_BORDER
                    },
                    TEXT_PRIMARY,
                ),
                ButtonSurface::Standard => (
                    if hovered {
                        BUTTON_SECONDARY_HOVER
                    } else {
                        BUTTON_SECONDARY_BG
                    },
                    if hovered {
                        BORDER_STRONG
                    } else {
                        BORDER_SUBTLE
                    },
                    if hovered {
                        TEXT_PRIMARY
                    } else {
                        TEXT_SECONDARY
                    },
                ),
            };
            ButtonPalette {
                fill,
                gradient_top: None,
                gradient_bottom: None,
                border,
                text,
                icon: ACCENT_BRASS,
                primary_shadow: false,
            }
        }
        ButtonVariant::Ghost => ButtonPalette {
            fill: if hovered {
                BUTTON_GHOST_HOVER
            } else {
                Color32::TRANSPARENT
            },
            gradient_top: None,
            gradient_bottom: None,
            border: Color32::TRANSPARENT,
            text: if hovered {
                TEXT_PRIMARY
            } else {
                TEXT_SECONDARY
            },
            icon: if hovered {
                TEXT_PRIMARY
            } else {
                TEXT_SECONDARY
            },
            primary_shadow: false,
        },
        ButtonVariant::Emerald => ButtonPalette {
            fill: if hovered {
                BUTTON_EMERALD_HOVER
            } else {
                BUTTON_EMERALD_BG
            },
            gradient_top: None,
            gradient_bottom: None,
            border: if hovered {
                BUTTON_EMERALD_HOVER_BORDER
            } else {
                BUTTON_EMERALD_BORDER
            },
            text: BUTTON_EMERALD_TEXT,
            icon: BUTTON_EMERALD_TEXT,
            primary_shadow: false,
        },
        ButtonVariant::Amber => ButtonPalette {
            fill: if hovered {
                BUTTON_AMBER_HOVER
            } else {
                BUTTON_AMBER_BG
            },
            gradient_top: None,
            gradient_bottom: None,
            border: if hovered {
                BUTTON_AMBER_HOVER_BORDER
            } else {
                BUTTON_AMBER_BORDER
            },
            text: BUTTON_AMBER_TEXT,
            icon: BUTTON_AMBER_TEXT,
            primary_shadow: false,
        },
        ButtonVariant::Danger => ButtonPalette {
            fill: if hovered {
                BUTTON_DANGER_HOVER
            } else {
                BUTTON_DANGER_BG
            },
            gradient_top: None,
            gradient_bottom: None,
            border: if hovered {
                BUTTON_DANGER_HOVER_BORDER
            } else {
                BUTTON_DANGER_BORDER
            },
            text: BUTTON_DANGER_TEXT,
            icon: BUTTON_DANGER_TEXT,
            primary_shadow: false,
        },
    }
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

fn esc_chip_size(ui: &egui::Ui) -> egui::Vec2 {
    let galley = ui.painter().layout_no_wrap(
        "ESC".to_string(),
        egui::FontId::monospace(10.0),
        BUTTON_PRIMARY_TEXT,
    );
    egui::vec2(galley.size().x + 12.0, galley.size().y + 4.0)
}

/// Low-level button painter shared by all public helpers.
#[allow(clippy::too_many_arguments)]
fn paint_button(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    surface: ButtonSurface,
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
    let radius = CornerRadius::same(size.radius());
    let icon_size = if label.is_empty() && icon.is_some() {
        size.icon_size() + 1.0
    } else {
        size.icon_size()
    };
    let probe = button_palette(variant, surface, false);
    let text_galley = if label.is_empty() {
        None
    } else {
        Some(button_galley(ui, label, font_size, probe.text))
    };
    let text_size = text_galley.as_ref().map_or(egui::Vec2::ZERO, |g| g.size());
    let gap = 7.0;
    let hint_galley = if command {
        hint.filter(|h| *h != "ESC")
            .map(|h| button_galley(ui, h, 11.0, TEXT_SECONDARY))
    } else {
        None
    };
    let hint_width = if command {
        match hint {
            Some("ESC") => esc_chip_size(ui).x,
            Some(_) => hint_galley.as_ref().map_or(0.0, |g| g.size().x),
            None => 0.0,
        }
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
    let palette = button_palette(variant, surface, hovered);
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

    if palette.primary_shadow && enabled {
        let shadow = Shadow {
            offset: [0, if hovered { 4 } else { 3 }],
            blur: if hovered { 16 } else { 12 },
            spread: 0,
            color: if hovered {
                Color32::from_rgba_unmultiplied(0, 0, 0, 107)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 89)
            },
        };
        painter.add(shadow.as_shape(rect, radius));
    }

    let (gradient_top, gradient_bottom) = if pressed {
        (
            Some(BUTTON_PRIMARY_PRESSED_TOP),
            Some(BUTTON_PRIMARY_PRESSED_BOTTOM),
        )
    } else {
        (palette.gradient_top, palette.gradient_bottom)
    };
    if let (Some(top), Some(bottom)) = (gradient_top, gradient_bottom) {
        let (top, bottom) = (fade(top), fade(bottom));
        paint_rounded_gradient(&painter, rect, radius, |pos| {
            mix_color(top, bottom, (pos.y - rect.top()) / rect.height().max(1.0))
        });
    } else {
        painter.rect_filled(rect, radius, fade(palette.fill));
    }
    if pressed && !palette.primary_shadow {
        painter.rect_filled(
            rect.shrink(1.0),
            CornerRadius::same(size.radius().saturating_sub(1)),
            Color32::from_rgba_unmultiplied(0, 0, 0, 44),
        );
    }
    if palette.primary_shadow && enabled {
        // inset 0 1px 0 rgba(255, 255, 255, 0.12)
        let y = rect.top() + 1.4;
        let inset = f32::from(size.radius()).max(4.0);
        painter.line_segment(
            [
                egui::pos2(rect.left() + inset, y),
                egui::pos2(rect.right() - inset, y),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 30)),
        );
    }
    if palette.border != Color32::TRANSPARENT {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, fade(palette.border)),
            egui::StrokeKind::Inside,
        );
    }
    // Keyboard-focus ring (#52): brass outline just outside the button so
    // tab/arrow navigation stays visible without shifting the layout.
    if enabled && response.has_focus() {
        painter.rect_stroke(
            rect.expand(1.5),
            CornerRadius::same(size.radius().saturating_add(2)),
            Stroke::new(1.5, SELECTED_BORDER),
            egui::StrokeKind::Inside,
        );
    }

    let base_label_color = label_override.unwrap_or(match (command, variant) {
        (true, ButtonVariant::Secondary | ButtonVariant::Base | ButtonVariant::Ghost) => {
            TEXT_PRIMARY
        }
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
            if hint_text == "ESC" {
                let chip = esc_chip_size(ui);
                let chip_rect = egui::Rect::from_min_size(
                    egui::pos2(rect.right() - padding.x - chip.x, center_y - chip.y * 0.5),
                    chip,
                );
                painter.rect(
                    chip_rect,
                    CornerRadius::same(4),
                    fade(Color32::from_rgba_unmultiplied(12, 16, 12, 89)),
                    Stroke::new(
                        1.0,
                        fade(Color32::from_rgba_unmultiplied(235, 228, 210, 71)),
                    ),
                    egui::StrokeKind::Inside,
                );
                let esc_color = fade(BUTTON_PRIMARY_TEXT);
                let esc = ui.painter().layout_no_wrap(
                    "ESC".to_string(),
                    egui::FontId::monospace(10.0),
                    esc_color,
                );
                painter.galley(chip_rect.center() - esc.size() * 0.5, esc, esc_color);
            } else {
                let color = if variant == ButtonVariant::Primary {
                    fade(with_opacity(BUTTON_PRIMARY_TEXT, 0.85))
                } else {
                    fade(Color32::from_rgb(158, 168, 179))
                };
                let galley = ui.painter().layout_no_wrap(
                    hint_text.to_string(),
                    egui::FontId::proportional(11.0),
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
        ui,
        label,
        variant,
        size,
        ButtonSurface::Standard,
        None,
        None,
        None,
        None,
        false,
        false,
        None,
        true,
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
        ui,
        label,
        variant,
        size,
        ButtonSurface::Standard,
        None,
        None,
        None,
        None,
        false,
        false,
        None,
        enabled,
    )
}

/// Fixed-size button with an explicit surface and enabled state.
pub fn button_sized_surface(
    ui: &mut egui::Ui,
    label: &str,
    variant: ButtonVariant,
    size: ButtonSize,
    min_size: egui::Vec2,
    surface: ButtonSurface,
    enabled: bool,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        surface,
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
        ui,
        label,
        variant,
        size,
        ButtonSurface::Standard,
        None,
        None,
        None,
        None,
        false,
        true,
        None,
        true,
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
        ButtonSurface::Standard,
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
    surface: ButtonSurface,
    text_color: Color32,
    icon_color: Color32,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        surface,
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
    surface: ButtonSurface,
    enabled: bool,
) -> egui::Response {
    paint_button(
        ui,
        label,
        variant,
        size,
        surface,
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
        ButtonSize::Large => 40.0,
    };
    let response = paint_button(
        ui,
        "",
        variant,
        size,
        ButtonSurface::Standard,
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
    surface: ButtonSurface,
    icon: Option<Icon>,
    icon_color: Option<Color32>,
    hint: Option<&'a str>,
    enabled: bool,
}

impl<'a> CommandButton<'a> {
    pub fn new(label: &'a str, variant: ButtonVariant) -> Self {
        Self {
            label,
            variant,
            size: ButtonSize::Medium,
            surface: ButtonSurface::Standard,
            icon: None,
            icon_color: None,
            hint: None,
            enabled: true,
        }
    }

    pub fn large(mut self) -> Self {
        self.size = ButtonSize::Large;
        self
    }

    pub fn surface(mut self, surface: ButtonSurface) -> Self {
        self.surface = surface;
        self
    }

    pub fn icon(mut self, glyph: Icon) -> Self {
        self.icon = Some(glyph);
        self
    }

    pub fn icon_color(mut self, color: Color32) -> Self {
        self.icon_color = Some(color);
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
            self.surface,
            self.icon,
            self.icon_color,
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
    let radius = CornerRadius::same(RADIUS_SM);
    painter.rect_filled(rect, radius, BG_INPUT);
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
    let margin_y = ((inner.height() - 15.0) * 0.5).clamp(0.0, 12.0).round() as i8;
    let edit = egui::TextEdit::singleline(value)
        .id(egui::Id::new(("theme_input", id_salt)))
        .hint_text(hint.to_string())
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::symmetric(0, margin_y))
        .font(egui::FontId::proportional(12.5))
        .text_color(TEXT_PRIMARY)
        .desired_width(inner.width());
    let response = ui.put(inner, edit);
    let focused = response.has_focus();
    if focused {
        painter.rect_stroke(
            rect.expand(1.0),
            CornerRadius::same(RADIUS_SM + 1),
            Stroke::new(2.0, Color32::from_rgba_unmultiplied(200, 174, 116, 46)),
            egui::StrokeKind::Outside,
        );
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(1.0, ACCENT_BRASS),
            egui::StrokeKind::Inside,
        );
    } else {
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(
                1.0,
                if response.hovered() {
                    BORDER_MEDIUM
                } else {
                    BORDER_SUBTLE
                },
            ),
            egui::StrokeKind::Inside,
        );
    }
    response
}

// --- Shared widget helpers (segmented pills, meters) ------------------------

/// Segmented tab / toggle pill: active gets the brass tint + `SELECTED_BORDER`,
/// idle is transparent with a muted hover wash, disabled fades to 45%.
pub fn segmented_button(
    ui: &mut egui::Ui,
    label: &str,
    active: bool,
    enabled: bool,
) -> egui::Response {
    let font = egui::FontId::proportional(11.5);
    let probe = ui
        .painter()
        .layout_no_wrap(label.to_string(), font.clone(), TEXT_SECONDARY);
    let size = egui::vec2((probe.size().x + 20.0).max(40.0), 28.0);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(size, sense);
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let pressed = enabled && response.is_pointer_button_down_on();
        let (fill, stroke, text) = if active {
            (
                SELECTED_BG,
                Stroke::new(1.0, SELECTED_BORDER),
                SELECTED_TEXT,
            )
        } else if pressed {
            (
                BUTTON_BG_PRESSED,
                Stroke::new(1.0, BORDER_SUBTLE),
                TEXT_PRIMARY,
            )
        } else if hovered {
            (
                TICKER_HOVER_BG,
                Stroke::new(1.0, Color32::TRANSPARENT),
                TEXT_PRIMARY,
            )
        } else {
            (
                Color32::TRANSPARENT,
                Stroke::new(1.0, Color32::TRANSPARENT),
                TEXT_SECONDARY,
            )
        };
        let alpha = if enabled { 1.0 } else { 0.45 };
        let painter = ui.painter();
        painter.rect(
            rect,
            CornerRadius::same(RADIUS_XS),
            fill,
            stroke,
            egui::StrokeKind::Inside,
        );
        let galley = painter.layout_no_wrap(label.to_string(), font, with_opacity(text, alpha));
        painter.galley(rect.center() - galley.size() * 0.5, galley, text);
    }
    response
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

    #[test]
    fn primary_button_palette_matches_css_gradient_and_hover() {
        let rest = button_palette(ButtonVariant::Primary, ButtonSurface::Standard, false);
        assert_eq!(rest.gradient_top, Some(Color32::from_rgb(0x5d, 0x6e, 0x54)));
        assert_eq!(
            rest.gradient_bottom,
            Some(Color32::from_rgb(0x48, 0x58, 0x42))
        );
        assert_eq!(rest.text, Color32::from_rgb(0xf3, 0xee, 0xe0));
        assert!(rest.primary_shadow);
        let hover = button_palette(ButtonVariant::Primary, ButtonSurface::Standard, true);
        assert_eq!(
            hover.gradient_top,
            Some(Color32::from_rgb(0x69, 0x7d, 0x5f))
        );
        assert_eq!(
            hover.gradient_bottom,
            Some(Color32::from_rgb(0x52, 0x64, 0x4b))
        );
        assert!(luminance(hover.gradient_top.unwrap()) > luminance(rest.gradient_top.unwrap()));
        assert_eq!(hover.border.to_srgba_unmultiplied()[3], 199);
        assert_eq!(rest.border.to_srgba_unmultiplied()[3], 148);
    }

    #[test]
    fn button_variants_follow_theme_css_tokens() {
        let base = button_palette(ButtonVariant::Base, ButtonSurface::Standard, false);
        assert_eq!(base.fill, BUTTON_BG);
        assert_eq!(base.border, BORDER_SUBTLE);
        let base_hover = button_palette(ButtonVariant::Base, ButtonSurface::Standard, true);
        assert_eq!(base_hover.fill, BUTTON_BG_HOVER);
        assert_eq!(base_hover.border, BORDER_MEDIUM);

        let sec = button_palette(ButtonVariant::Secondary, ButtonSurface::Standard, false);
        approx_rgba(sec.fill, [24, 29, 36, 230]);
        assert_eq!(sec.text, TEXT_SECONDARY);
        let sec_hover = button_palette(ButtonVariant::Secondary, ButtonSurface::Standard, true);
        assert_eq!(sec_hover.text, TEXT_PRIMARY);
        assert_eq!(sec_hover.border, BORDER_STRONG);

        let menu = button_palette(ButtonVariant::Secondary, ButtonSurface::MainMenu, false);
        approx_rgba(menu.fill, [22, 28, 35, 240]);
        let pause = button_palette(ButtonVariant::Secondary, ButtonSurface::PauseMenu, false);
        approx_rgba(pause.fill, [23, 29, 36, 240]);

        let ghost = button_palette(ButtonVariant::Ghost, ButtonSurface::Standard, false);
        assert_eq!(ghost.fill, Color32::TRANSPARENT);
        assert_eq!(ghost.border, Color32::TRANSPARENT);
        let ghost_hover = button_palette(ButtonVariant::Ghost, ButtonSurface::Standard, true);
        approx_rgba(ghost_hover.fill, [148, 163, 184, 31]);

        let emerald = button_palette(ButtonVariant::Emerald, ButtonSurface::Standard, false);
        assert_eq!(emerald.text, Color32::from_rgb(0xa6, 0xcf, 0xb0));
        let amber = button_palette(ButtonVariant::Amber, ButtonSurface::Standard, false);
        assert_eq!(amber.text, Color32::from_rgb(0xde, 0xc0, 0x84));
        let danger = button_palette(ButtonVariant::Danger, ButtonSurface::Standard, false);
        assert_eq!(danger.text, Color32::from_rgb(0xdf, 0xa0, 0xa0));
        assert!(!danger.primary_shadow);
    }

    #[test]
    fn mix_color_interpolates_and_with_opacity_scales_alpha() {
        let mid = mix_color(
            Color32::from_rgb(0, 0, 0),
            Color32::from_rgb(200, 100, 50),
            0.5,
        );
        assert_eq!(mid.to_srgba_unmultiplied(), [100, 50, 25, 255]);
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
            14.5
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
            12.5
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
        assert_eq!(widgets.inactive.corner_radius, CornerRadius::same(5));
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
                    ButtonVariant::Base,
                    ButtonVariant::Primary,
                    ButtonVariant::Secondary,
                    ButtonVariant::Ghost,
                    ButtonVariant::Emerald,
                    ButtonVariant::Amber,
                    ButtonVariant::Danger,
                ] {
                    for size in [ButtonSize::Small, ButtonSize::Medium, ButtonSize::Large] {
                        let _ = button(ui, "Etichetta", variant, size);
                        let _ = button_enabled(ui, "Disabilitato", variant, size, false);
                        let _ = CommandButton::new("Riga", variant)
                            .icon(Icon::Play)
                            .hint("ESC")
                            .surface(ButtonSurface::MainMenu)
                            .show(ui);
                        let _ = CommandButton::new("Riga", variant)
                            .icon(Icon::Save)
                            .hint("3 slot")
                            .surface(ButtonSurface::PauseMenu)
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
                let _ = button_block(ui, "Blocco", ButtonVariant::Primary, ButtonSize::Large);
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
        assert_eq!(TEXT_WARNING_SOFT, Color32::from_rgb(0xfd, 0xe6, 0x8a));
        assert_eq!(TEXT_CRITICAL, Color32::from_rgb(0xfd, 0xa4, 0xaf));
        assert_eq!(SPEED_ACTIVE_BG, Color32::from_rgb(0x5b, 0x72, 0x56));
        assert_eq!(SPEED_PAUSED_BG, Color32::from_rgb(0xc9, 0x9d, 0x50));
        assert_eq!(HUD_PAUSE_PILL_BG, SPEED_PAUSED_BG);
        approx_rgba(HUD_PAUSED_BG, [58, 45, 22, 235]);
        assert_eq!(HUD_PAUSED_BORDER.to_srgba_unmultiplied()[3], 184);
        assert_eq!(SELECTED_BORDER.to_srgba_unmultiplied()[3], 128);
        approx_rgba(BG_CHROME, [18, 23, 29, 245]);
        assert_eq!(RAIL_ACTIVE_BG.to_srgba_unmultiplied()[3], 38);
        assert_eq!(TICKER_BORDER.to_srgba_unmultiplied()[3], 61);
    }

    #[test]
    fn laffer_and_vote_tokens_match_web_inline_styles() {
        assert_eq!(LAFFER_OVER_TEXT, Color32::from_rgb(240, 166, 166));
        assert_eq!(LAFFER_OK_TEXT, Color32::from_rgb(158, 168, 179));
        assert_eq!(LAFFER_OVER_VALUE, Color32::from_rgb(230, 148, 148));
        assert_eq!(LAFFER_OK_VALUE, Color32::from_rgb(229, 212, 166));
        assert_eq!(LAFFER_BAR_TICK, Color32::from_rgb(229, 212, 166));
        assert_eq!(LAFFER_WARNING_TEXT, Color32::from_rgb(235, 155, 155));
        approx_rgba(LAFFER_OVER_BG, [194, 93, 93, 56]);
        approx_rgba(LAFFER_OK_BG, [154, 165, 177, 36]);
        approx_rgba(LAFFER_ROW_OVER_BG, [194, 93, 93, 20]);
        approx_rgba(LAFFER_BAR_OK, [110, 168, 125, 87]);
        approx_rgba(LAFFER_BAR_OVER_START, [194, 93, 93, 115]);
        approx_rgba(LAFFER_BAR_OVER_END, [194, 93, 93, 148]);
        assert_eq!(VOTE_YES_TEXT, Color32::from_rgb(143, 209, 160));
        assert_eq!(VOTE_NO_TEXT, Color32::from_rgb(230, 148, 148));
        assert_eq!(VOTE_ABSTAIN_TEXT, Color32::from_rgb(180, 191, 203));
        approx_rgba(VOTE_PANEL_BG, [13, 17, 22, 214]);
        approx_rgba(VOTE_PANEL_BORDER, [200, 174, 116, 97]);
        approx_rgba(VOTE_FACTOR_POS_BG, [110, 168, 125, 41]);
        approx_rgba(VOTE_FACTOR_NEG_BG, [194, 93, 93, 41]);
        approx_rgba(PARTY_INSPECTED_BG, [200, 174, 116, 56]);
        approx_rgba(PARTY_INSPECTED_BORDER, [200, 174, 116, 199]);
        assert_eq!(TEXT_SOFT_BRASS, Color32::from_rgb(229, 207, 153));
        assert_eq!(TEXT_DANGER_PALE, Color32::from_rgb(243, 210, 210));
        assert_eq!(TEXT_DANGER_MUTED, Color32::from_rgb(200, 179, 179));
    }

    #[test]
    fn floating_shell_tokens_and_shadows_match_layout_css() {
        approx_rgba(BORDER_GLASS, [170, 180, 192, 61]);
        approx_rgba(HUD_BORDER, [196, 174, 118, 66]);
        assert_eq!(MAP_LEGEND_LABEL, Color32::from_rgb(0xd8, 0xd2, 0xc3));
        approx_rgba(MAP_LABEL_PROVINCE, [180, 191, 203, 168]);
        approx_rgba(DRAWER_HEADER_BG, [25, 31, 39, 217]);
        approx_rgba(DRAWER_HEADER_BORDER, [200, 174, 116, 56]);
        approx_rgba(DRAWER_FOOTER_BG, [7, 12, 24, 199]);
        approx_rgba(BG_INSPECTOR, [18, 23, 29, 247]);
        approx_rgba(INSPECTOR_AT_WAR_BORDER, [194, 93, 93, 166]);
        approx_rgba(BG_INPUT_DARK, [14, 18, 23, 235]);
        let glass = shadow_glass();
        assert_eq!(glass.offset, [0, 10]);
        assert_eq!(glass.blur, 28);
        approx_rgba(glass.color, [5, 8, 12, 158]);
        let light = shadow_light();
        assert_eq!(light.offset, [0, 4]);
        assert_eq!(light.blur, 14);
        approx_rgba(light.color, [4, 7, 10, 128]);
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
            let _ = meter(ui, 0.0, ACCENT_EMERALD, 200.0, 5.0);
            let _ = meter(ui, 0.5, ACCENT_AMBER, 200.0, 5.0);
            let _ = meter(ui, 1.4, ACCENT_CRIMSON, 200.0, 5.0);
            let _ = meter(ui, f32::NAN, TEXT_DANGER, 0.0, 4.0);
        });
        output.textures_delta.clear();
    }
}
