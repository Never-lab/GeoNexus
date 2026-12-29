//! egui modals: Pause Menu, Settings & Controls, Save / Load, plus the
//! optional FPS badge. Function bodies return an outcome enum so `ui.rs`
//! keeps the ownership of world/save/audio side effects.
//!
//! Layout follows `src/styles/theme.css` and `layout.css`: `.pause-menu-dialog`,
//! `.modal-panel`, `.save-slot-card`, `.settings-modal .panel-card`, `.tabs`,
//! `.crisis-choice-btn` and the shared `.btn` variants from `theme`.

use bevy_egui::egui::{self, Color32, CornerRadius, FontId, Stroke, StrokeKind};

use crate::audio::{queue_test_sound, test_sound_allowed, SfxKind, SfxRequests};
use crate::economy::format_billions;
use crate::icons::{self, Icon};
use crate::overlay::{PauseConfirm, SettingsTab, UiOverlayState};
use crate::settings::{DisplayMode, FpsMeter, GameSettings, GraphicsQuality, GraphicsSettings};
use crate::theme::{self, ButtonSize, ButtonSurface, ButtonVariant, CommandButton};

const PAUSE_BG: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 250);
const SETTINGS_BG: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 250);
const MODAL_BG: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 247);
const MODAL_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 122);
const PANEL_CARD_BG: Color32 = Color32::from_rgba_unmultiplied_const(24, 30, 38, 240);
const PANEL_CARD_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(154, 165, 177, 48);
const SAVE_SLOT_BG: Color32 = Color32::from_rgba_unmultiplied_const(24, 30, 38, 230);
const SLIDER_GROUP_BG: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 209);
const MUTED_TEXT: Color32 = Color32::from_rgb(158, 168, 179);
const FAINT_TEXT: Color32 = Color32::from_rgb(112, 123, 135);
const BRASS_LIGHT: Color32 = Color32::from_rgb(223, 208, 166);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseOutcome {
    None,
    Resume,
    OpenSaveLoad,
    OpenSettings,
    OpenControls,
    ReturnToMenu,
    Quit,
}

pub struct PauseInfo {
    pub nation_name: String,
    pub nation_iso: String,
    pub date_str: String,
    pub role_government: bool,
    pub saves_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveOutcome {
    None,
    Close,
    Save(String),
    Load(String),
    Delete(String),
    Export(String),
    Import(String),
    DeleteCorrupted(String),
    ReturnToMenu,
}

fn modal_shadow() -> egui::Shadow {
    egui::Shadow {
        offset: [0, 22],
        blur: 58,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 199),
    }
}

pub(crate) fn modal_frame(fill: Color32, border: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(theme::RADIUS_LG))
        .inner_margin(egui::Margin::same(0))
        .shadow(modal_shadow())
}

pub(crate) fn backdrop(ctx: &egui::Context, id: &str, alpha: u8) -> egui::Response {
    let screen = ctx.viewport_rect();
    // Backdrops live in `Order::Middle` (above the map/shell cards, below the
    // `Order::Foreground` modal windows). A click on the backdrop moves its
    // area to the top of its own order; keeping it below Foreground ensures
    // the modal window never ends up buried under its own backdrop (which
    // would make every following click hit the backdrop instead of buttons).
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Middle)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(alpha));
            response
        })
        .inner
}

fn letter_spaced(text: &str, size: f32, color: Color32, spacing: f32) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    job.append(
        text,
        0.0,
        egui::TextFormat {
            font_id: FontId::proportional(size),
            color,
            extra_letter_spacing: spacing,
            ..Default::default()
        },
    );
    job
}

pub(crate) fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32, border: Color32) {
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(theme::RADIUS_PILL))
        .inner_margin(egui::Margin::symmetric(8, 3))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.5).strong().color(fg));
        });
}

fn panel_card_frame(stroke: Color32) -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL_CARD_BG)
        .stroke(Stroke::new(1.0, stroke))
        .corner_radius(CornerRadius::same(theme::RADIUS_MD))
        .inner_margin(egui::Margin::symmetric(14, 12))
}

/// Left text column of a settings card constrained to `width`, so wrapped
/// descriptions never starve the right-hand control.
fn card_text_column(ui: &mut egui::Ui, width: f32, title: &str, desc: &str) {
    ui.allocate_ui(egui::vec2(width, 0.0), |ui| {
        ui.set_width(width);
        ui.spacing_mut().item_spacing.y = 2.0;
        ui.label(
            egui::RichText::new(title)
                .size(13.0)
                .strong()
                .color(theme::TEXT_PRIMARY),
        );
        ui.add(egui::Label::new(egui::RichText::new(desc).size(11.5).color(MUTED_TEXT)).wrap());
    });
}

fn divider(ui: &mut egui::Ui, vertical_pad: f32) {
    ui.add_space(vertical_pad);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::BORDER_SUBTLE);
    ui.add_space(vertical_pad);
}

#[allow(clippy::too_many_arguments)]
fn confirm_box(
    ui: &mut egui::Ui,
    accent: Color32,
    fill: Color32,
    border: Color32,
    message: &str,
    confirm_label: &str,
    confirm_variant: ButtonVariant,
    sfx: &mut SfxRequests,
    cancel: &mut bool,
) -> bool {
    let mut confirmed = false;
    egui::Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                let (icon_rect, _) =
                    ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                icons::paint(ui.painter(), Icon::AlertTriangle, icon_rect, accent);
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(message)
                            .size(12.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    )
                    .wrap(),
                );
            });
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                let total = ui.available_width();
                let confirm_w = ((total - 8.0) * 0.66).max(90.0);
                let cancel_w = (total - confirm_w - 8.0).max(60.0);
                if theme::button_sized_surface(
                    ui,
                    confirm_label,
                    confirm_variant,
                    ButtonSize::Medium,
                    egui::vec2(confirm_w, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    confirmed = true;
                }
                if theme::button_sized_surface(
                    ui,
                    "Annulla",
                    ButtonVariant::Ghost,
                    ButtonSize::Medium,
                    egui::vec2(cancel_w, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    *cancel = true;
                }
            });
        });
    confirmed
}

// ---------------------------------------------------------------------------
// Pause Menu (`.pause-menu-dialog`, layout.css:1138-1155)
// ---------------------------------------------------------------------------

pub fn draw_pause_modal(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    info: &PauseInfo,
    sfx: &mut SfxRequests,
) -> PauseOutcome {
    let mut confirm = overlay.pause_confirm;
    let mut outcome = PauseOutcome::None;
    let backdrop_response = backdrop(ctx, "pause-backdrop", 168);
    if backdrop_response.clicked() && confirm == PauseConfirm::None {
        outcome = PauseOutcome::Resume;
    }
    let width = (ctx.viewport_rect().width() - 32.0).clamp(280.0, 430.0);
    egui::Window::new("Menu di Pausa")
        .id(egui::Id::new("pause-menu"))
        .title_bar(false)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .frame(modal_frame(
            PAUSE_BG,
            Color32::from_rgba_unmultiplied(200, 174, 116, 122),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header: brass gradient band + brass .22 bottom border.
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let header = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 18,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let (dot_rect, _) =
                            ui.allocate_exact_size(egui::vec2(9.0, 9.0), egui::Sense::hover());
                        ui.painter().circle_filled(
                            dot_rect.center(),
                            5.5,
                            Color32::from_rgba_unmultiplied(201, 157, 80, 46),
                        );
                        ui.painter()
                            .circle_filled(dot_rect.center(), 3.5, theme::ACCENT_AMBER);
                        ui.label(letter_spaced(
                            "SIMULAZIONE IN PAUSA",
                            10.0,
                            theme::ACCENT_BRASS,
                            1.3,
                        ));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            badge(
                                ui,
                                &info.date_str,
                                Color32::from_rgb(223, 208, 166),
                                theme::BRASS_SOFT,
                                Color32::from_rgba_unmultiplied(200, 174, 116, 107),
                            );
                        });
                    });
                    ui.add_space(8.0);
                    ui.label(
                        egui::RichText::new("Menu di Pausa")
                            .size(22.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(13, 17, 22, 214))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                        ))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 7.0;
                                crate::flags::draw_flag(ui, &info.nation_iso, 16.0);
                                ui.label(
                                    egui::RichText::new(&info.nation_name)
                                        .size(13.0)
                                        .strong()
                                        .color(theme::TEXT_PRIMARY),
                                );
                                ui.label(
                                    egui::RichText::new(format!("({})", info.nation_iso))
                                        .size(10.5)
                                        .color(theme::TEXT_MUTED),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if info.role_government {
                                            badge(
                                                ui,
                                                "GOVERNO",
                                                theme::ACCENT_EMERALD,
                                                theme::EMERALD_SOFT,
                                                Color32::from_rgba_unmultiplied(110, 168, 125, 107),
                                            );
                                        } else {
                                            badge(
                                                ui,
                                                "OPPOSIZIONE",
                                                theme::ACCENT_AMBER,
                                                theme::AMBER_SOFT,
                                                Color32::from_rgba_unmultiplied(201, 157, 80, 107),
                                            );
                                        }
                                    },
                                );
                            });
                        });
                });
            let header_rect = header.response.rect;
            ui.painter().set(
                bg_idx,
                theme::vertical_gradient_shape(
                    header_rect,
                    CornerRadius {
                        nw: 8,
                        ne: 8,
                        sw: 0,
                        se: 0,
                    },
                    Color32::from_rgba_unmultiplied(200, 174, 116, 31),
                    Color32::from_rgba_unmultiplied(18, 23, 29, 13),
                ),
            );
            ui.painter().hline(
                header_rect.x_range(),
                header_rect.bottom() - 0.5,
                Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 56)),
            );

            // Command actions
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 16,
                    bottom: 18,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.spacing_mut().item_spacing.y = 8.0;
                    if CommandButton::new("Riprendi Partita", ButtonVariant::Primary)
                        .icon(Icon::Play)
                        .hint("ESC")
                        .show(ui)
                        .clicked()
                    {
                        outcome = PauseOutcome::Resume;
                    }
                    let saves_label = if info.saves_count > 0 {
                        format!("{} slot", info.saves_count)
                    } else {
                        "Nuovo slot".into()
                    };
                    if CommandButton::new("Salva / Carica Partita", ButtonVariant::Secondary)
                        .surface(ButtonSurface::PauseMenu)
                        .icon(Icon::Save)
                        .hint(&saves_label)
                        .show(ui)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenSaveLoad;
                    }
                    if CommandButton::new("Impostazioni", ButtonVariant::Secondary)
                        .surface(ButtonSurface::PauseMenu)
                        .icon(Icon::Sliders)
                        .hint("Audio & Grafica")
                        .show(ui)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenSettings;
                    }
                    if CommandButton::new("Comandi", ButtonVariant::Secondary)
                        .surface(ButtonSurface::PauseMenu)
                        .icon(Icon::Keyboard)
                        .hint("Tasti & Mappa")
                        .show(ui)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenControls;
                    }
                    divider(ui, 2.0);
                    if confirm == PauseConfirm::MainMenu {
                        let mut cancel = false;
                        if confirm_box(
                            ui,
                            theme::ACCENT_AMBER,
                            Color32::from_rgba_unmultiplied(201, 157, 80, 31),
                            Color32::from_rgba_unmultiplied(201, 157, 80, 115),
                            "Tornare al Menu Iniziale? I progressi non salvati andranno persi.",
                            "Conferma Ritorno",
                            ButtonVariant::Amber,
                            sfx,
                            &mut cancel,
                        ) {
                            outcome = PauseOutcome::ReturnToMenu;
                        }
                        if cancel {
                            confirm = PauseConfirm::None;
                        }
                    } else if CommandButton::new("Torna al Menu Iniziale", ButtonVariant::Secondary)
                        .surface(ButtonSurface::PauseMenu)
                        .icon(Icon::Home)
                        .icon_color(theme::ACCENT_AMBER)
                        .show(ui)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::MainMenu;
                    }
                    if confirm == PauseConfirm::Quit {
                        let mut cancel = false;
                        if confirm_box(
                            ui,
                            theme::ACCENT_CRIMSON,
                            Color32::from_rgba_unmultiplied(194, 93, 93, 36),
                            Color32::from_rgba_unmultiplied(194, 93, 93, 128),
                            "Uscire da GeoNexus 2026? I progressi non salvati andranno persi.",
                            "Conferma Uscita",
                            ButtonVariant::Danger,
                            sfx,
                            &mut cancel,
                        ) {
                            outcome = PauseOutcome::Quit;
                        }
                        if cancel {
                            confirm = PauseConfirm::None;
                        }
                    } else if CommandButton::new("Esci dal Gioco", ButtonVariant::Danger)
                        .surface(ButtonSurface::PauseMenu)
                        .icon(Icon::Power)
                        .show(ui)
                        .clicked()
                    {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::Quit;
                    }
                });
        });
    overlay.pause_confirm = confirm;
    outcome
}

// ---------------------------------------------------------------------------
// Settings & Controls
// ---------------------------------------------------------------------------

const DISPLAY_MODES: [(DisplayMode, &str, &str, &str); 3] = [
    (
        DisplayMode::Fullscreen,
        "Schermo Intero",
        "Predefinita",
        "Occupa tutto il monitor a schermo intero per la massima immersione.",
    ),
    (
        DisplayMode::Borderless,
        "Finestra Senza Bordi",
        "Alt+Tab Rapido",
        "Copre l’intero schermo senza bordi per passare subito ad altre app.",
    ),
    (
        DisplayMode::Windowed,
        "In Finestra",
        "Ridimensionabile",
        "Finestra desktop ridimensionabile con barra di controllo in alto.",
    ),
];

const QUALITIES: [(GraphicsQuality, &str, &str, &str); 3] = [
    (
        GraphicsQuality::High,
        "Alta",
        "Dettaglio Max",
        "Rilievi, vignettatura e confini vettoriali nitidi ad alta definizione.",
    ),
    (
        GraphicsQuality::Balanced,
        "Bilanciata",
        "Consigliata",
        "Ottimo equilibrio tra nitidezza cartografica e fluidità (DPR fino a 1.25x).",
    ),
    (
        GraphicsQuality::Performance,
        "Prestazioni Max",
        "Max FPS",
        "Priorità assoluta al frame rate: DPR 1x, effetti decorativi disattivati.",
    ),
];

const MAP_CONTROLS: [(&[&str], &str, &str); 6] = [
    (
        &["Trascina Sx"],
        "Sposta Mappa / Ruota Globo",
        "Trascina con il tasto sinistro del mouse per esplorare il mondo.",
    ),
    (
        &["Rotella"],
        "Zoom sul Cursore",
        "Avvicina o allontana la visuale mantenendo il punto sotto il cursore.",
    ),
    (
        &["Doppio Clic"],
        "Zoom Rapido",
        "Centra e ingrandisce rapidamente sull’area selezionata.",
    ),
    (
        &["W", "A", "S", "D"],
        "Navigazione Tastiera",
        "Scorrimento fluido della mappa (funziona anche con le Frecce).",
    ),
    (
        &["Frecce"],
        "Scorrimento Direzionale",
        "Alternativa a WASD per spostare la camera sulla mappa.",
    ),
    (
        &["Clic Nazione"],
        "Ispezione & Dossier",
        "Apre la scheda diplomatica estera o il pannello della tua nazione.",
    ),
];

const SIM_CONTROLS: [(&[&str], &str, &str); 5] = [
    (
        &["Spazio"],
        "Pausa / Riprendi",
        "Ferma o riavvia istantaneamente lo scorrimento dei giorni.",
    ),
    (
        &["1", "2", "3", "4"],
        "Velocità 1x – 8x",
        "Imposta la velocità della simulazione (1=1x, 2=2x, 3=4x, 4=8x).",
    ),
    (
        &["Esc"],
        "Chiudi Pannelli / Menu Pausa",
        "Chiude le finestre aperte oppure apre/chiude il Menu di Pausa.",
    ),
    (
        &["F11", "Alt+Invio"],
        "Schermo Intero / Finestra",
        "Alterna rapidamente tra modalità Schermo Intero e In Finestra.",
    ),
    (
        &["Alt+1…9"],
        "Pannello Comandi (hotkey nativa)",
        "Apre i tab della rail: 1 Stato, 2 Governo, 3 Economia, 4 Energia, 5 Politica, 6 Mondo, 7 Guerra, 8 Intelligence, 9 Notizie. Aggiunta nativa: il web non ha hotkey per i tab.",
    ),
];

const TEST_NOTICE_DEFAULT: &str =
    "Motore audio offline (sintesi PCM in memoria) attivo — nessun file esterno richiesto.";
pub const TEST_NOTICE_GUARD: &str =
    "Audio silenziato: disattiva il Muto o alza il volume per ascoltare.";
pub const TEST_NOTICE_SUCCESS: &str = "Segnale acustico sala operativa riprodotto.";

struct SettingsTabSpec {
    label: &'static str,
    icon: Icon,
}

fn settings_tab_spec(tab: SettingsTab) -> SettingsTabSpec {
    let icon = match tab {
        SettingsTab::Audio => Icon::Volume,
        SettingsTab::Graphics => Icon::Monitor,
        SettingsTab::Controls => Icon::Keyboard,
        SettingsTab::Credits => Icon::FileText,
    };
    SettingsTabSpec {
        label: tab.label(),
        icon,
    }
}

fn tab_button(
    ui: &mut egui::Ui,
    width: f32,
    label: &str,
    glyph: Icon,
    active: bool,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 30.0), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, CornerRadius::same(4), theme::SELECTED_BG);
        painter.rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 115)),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(
            rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(154, 165, 177, 20),
        );
    }
    let color = if active {
        theme::SELECTED_TEXT
    } else if hovered {
        theme::TEXT_PRIMARY
    } else {
        theme::TEXT_SECONDARY
    };
    let galley = painter.layout_no_wrap(
        label.to_string(),
        theme::font_ui_regular(ui.ctx(), 12.0),
        color,
    );
    let group_w = 14.0 + 7.0 + galley.size().x;
    let x = rect.center().x - group_w * 0.5;
    let icon_rect =
        egui::Rect::from_center_size(egui::pos2(x + 7.0, rect.center().y), egui::vec2(14.0, 14.0));
    icons::paint(painter, glyph, icon_rect, color);
    painter.galley(
        egui::pos2(x + 21.0, rect.center().y - galley.size().y * 0.5),
        galley,
        color,
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

pub fn draw_settings_modal(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
) -> bool {
    let mut close = false;
    let mut tab = overlay.settings_tab;
    let mut notice = overlay.settings_test_notice.clone();
    let mut notice_timer = overlay.settings_test_notice_timer;
    let reset_confirm_id = egui::Id::new("settings-reset-confirm");
    let mut reset_armed =
        ctx.memory(|m| m.data.get_temp::<bool>(reset_confirm_id).unwrap_or(false));

    // Backdrop click closes Settings (web SettingsModal z 92), with click sound.
    let backdrop_response = backdrop(ctx, "settings-backdrop", 176);
    if backdrop_response.clicked() {
        sfx.play(SfxKind::UiClick);
        close = true;
        reset_armed = false;
    }
    let width = 680.0_f32.min(ctx.viewport_rect().width() - 32.0).max(320.0);
    egui::Window::new("Impostazioni e Comandi")
        .id(egui::Id::new("settings-modal"))
        .title_bar(false)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .frame(modal_frame(SETTINGS_BG, MODAL_BORDER))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header: brass gradient band, icon box, kicker + title, ghost X.
            let bg_idx = ui.painter().add(egui::Shape::Noop);
            let header = egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 15,
                    bottom: 13,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 11.0;
                        let (icon_box, _) =
                            ui.allocate_exact_size(egui::vec2(34.0, 34.0), egui::Sense::hover());
                        ui.painter().rect(
                            icon_box,
                            CornerRadius::same(6),
                            Color32::from_rgba_unmultiplied(200, 174, 116, 36),
                            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 107)),
                            StrokeKind::Inside,
                        );
                        let glyph_rect =
                            egui::Rect::from_center_size(icon_box.center(), egui::vec2(17.0, 17.0));
                        icons::paint(
                            ui.painter(),
                            Icon::Sliders,
                            glyph_rect,
                            Color32::from_rgb(212, 189, 133),
                        );
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            ui.label(letter_spaced(
                                "CONFIGURAZIONE COMANDO",
                                10.0,
                                theme::ACCENT_BRASS,
                                1.2,
                            ));
                            ui.label(
                                egui::RichText::new("Impostazioni & Comandi")
                                    .size(18.0)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if theme::icon_button(
                                ui,
                                Icon::Close,
                                ButtonVariant::Ghost,
                                ButtonSize::Medium,
                                Some("Chiudi Impostazioni (Esc)"),
                            )
                            .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                close = true;
                            }
                        });
                    });
                });
            let header_rect = header.response.rect;
            ui.painter().set(
                bg_idx,
                theme::vertical_gradient_shape(
                    header_rect,
                    CornerRadius {
                        nw: 8,
                        ne: 8,
                        sw: 0,
                        se: 0,
                    },
                    Color32::from_rgba_unmultiplied(200, 174, 116, 28),
                    Color32::from_rgba_unmultiplied(18, 23, 29, 26),
                ),
            );
            ui.painter().hline(
                header_rect.x_range(),
                header_rect.bottom() - 0.5,
                Stroke::new(1.0, theme::BORDER_SUBTLE),
            );

            // Tabs (`.tabs` + `.tab-btn`).
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(15, 19, 24, 140))
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 12,
                    bottom: 0,
                })
                .show(ui, |ui| {
                    let tabs_w = ui.available_width();
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(14, 18, 23, 230))
                        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                        .corner_radius(CornerRadius::same(theme::RADIUS_SM))
                        .inner_margin(egui::Margin::same(4))
                        .show(ui, |ui| {
                            ui.set_width(tabs_w - 10.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let total = ui.available_width();
                                let tab_w = ((total - 12.0) / 4.0).max(70.0);
                                for candidate in SettingsTab::ALL {
                                    let spec = settings_tab_spec(candidate);
                                    let glyph = match candidate {
                                        SettingsTab::Audio => {
                                            if settings.audio.muted {
                                                Icon::Mute
                                            } else {
                                                Icon::Volume
                                            }
                                        }
                                        _ => spec.icon,
                                    };
                                    if tab_button(ui, tab_w, spec.label, glyph, tab == candidate)
                                        .clicked()
                                    {
                                        sfx.play(SfxKind::UiClick);
                                        tab = candidate;
                                    }
                                }
                            });
                        });
                });

            // Body
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 14,
                    bottom: 16,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    egui::ScrollArea::vertical()
                        .id_salt("settings-body")
                        .max_height((ctx.viewport_rect().height() - 250.0).max(220.0))
                        .show(ui, |ui| match tab {
                            SettingsTab::Audio => {
                                draw_audio_tab(ui, settings, sfx, &mut notice, &mut notice_timer)
                            }
                            SettingsTab::Graphics => draw_graphics_tab(ui, settings, sfx),
                            SettingsTab::Controls => draw_controls_tab(ui),
                            SettingsTab::Credits => crate::credits::draw_credits_tab(ui),
                        });
                });

            // Footer (`.modal-footer`, inline layout.css override bg rgba(13,17,22,0.94))
            let footer_idx = ui.painter().add(egui::Shape::Noop);
            let footer = egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let reset_label = if reset_armed {
                            "Conferma Ripristino"
                        } else {
                            "Ripristina Predefiniti"
                        };
                        let reset_variant = if reset_armed {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Ghost
                        };
                        let reset = theme::button_sized_surface(
                            ui,
                            reset_label,
                            reset_variant,
                            ButtonSize::Medium,
                            egui::vec2(190.0, 32.0),
                            ButtonSurface::Standard,
                            true,
                        );
                        let reset = if reset_armed {
                            reset.on_hover_text(
                                "Clicca di nuovo per ripristinare audio, grafica e comandi",
                            )
                        } else {
                            reset.on_hover_text(
                                "Riporta audio, grafica e comandi ai valori di fabbrica",
                            )
                        };
                        if reset.clicked() {
                            sfx.play(SfxKind::UiClick);
                            if reset_armed {
                                *settings = GameSettings::default();
                                reset_armed = false;
                            } else {
                                reset_armed = true;
                            }
                        }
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
                                sfx.play(SfxKind::UiClick);
                                close = true;
                                reset_armed = false;
                            }
                        });
                    });
                });
            let footer_rect = footer.response.rect;
            ui.painter().set(
                footer_idx,
                egui::Shape::rect_filled(
                    footer_rect,
                    CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: 8,
                        se: 8,
                    },
                    Color32::from_rgba_unmultiplied(13, 17, 22, 240),
                ),
            );
            ui.painter().hline(
                footer_rect.x_range(),
                footer_rect.top() + 0.5,
                Stroke::new(1.0, theme::BORDER_SUBTLE),
            );
        });
    if reset_armed && !close {
        ctx.memory_mut(|m| m.data.insert_temp(reset_confirm_id, true));
    } else {
        ctx.memory_mut(|m| m.data.remove::<bool>(reset_confirm_id));
    }
    overlay.settings_tab = tab;
    overlay.settings_test_notice = notice;
    overlay.settings_test_notice_timer = notice_timer;
    close
}

fn draw_audio_tab(
    ui: &mut egui::Ui,
    settings: &mut GameSettings,
    sfx: &mut SfxRequests,
    notice: &mut Option<String>,
    notice_timer: &mut f32,
) {
    let muted = settings.audio.muted;
    panel_card_frame(if muted {
        Color32::from_rgba_unmultiplied(194, 93, 93, 115)
    } else {
        Color32::from_rgba_unmultiplied(110, 168, 125, 89)
    })
    .show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let total = ui.available_width();
            let btn_w = 136.0;
            let text_w = (total - btn_w - 12.0).max(120.0);
            card_text_column(
                ui,
                text_w,
                "Muto Totale",
                "Silenzia immediatamente musica ambientale ed effetti tattici dell’interfaccia.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (label, glyph, variant) = if muted {
                    ("Muto Attivo", Icon::Mute, ButtonVariant::Danger)
                } else {
                    ("Audio Attivo", Icon::Volume, ButtonVariant::Emerald)
                };
                if theme::button_with_icon_sized(
                    ui,
                    label,
                    glyph,
                    variant,
                    ButtonSize::Medium,
                    egui::vec2(btn_w, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    let next_muted = !muted;
                    settings.audio.muted = next_muted;
                    if !next_muted {
                        sfx.play_delayed(SfxKind::UiClick, 0.02);
                    }
                }
            });
        });
    });
    ui.add_space(10.0);
    // Volume sliders (still enabled while muted, faded to 0.52 like web).
    ui.scope(|ui| {
        ui.set_opacity(if settings.audio.muted { 0.52 } else { 1.0 });
        ui.spacing_mut().item_spacing.y = 10.0;
        volume_slider(
            ui,
            "Volume Generale",
            "Controlla l’uscita complessiva di GeoNexus 2026",
            &mut settings.audio.master_volume,
        );
        volume_slider(
            ui,
            "Musica / Ambience",
            "Sottofondo armonico da sala operativa (sintesi locale offline)",
            &mut settings.audio.music_volume,
        );
        volume_slider(
            ui,
            "Effetti UI",
            "Click tattici, selezione nazioni, pausa e notifiche di crisi",
            &mut settings.audio.sfx_volume,
        );
    });
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 10.0;
        let total = ui.available_width();
        let btn_w = 132.0;
        let text_w = (total - btn_w - 10.0).max(120.0);
        let active_notice = notice.is_some();
        let text = notice.clone().unwrap_or_else(|| TEST_NOTICE_DEFAULT.into());
        let color = if active_notice {
            BRASS_LIGHT
        } else {
            FAINT_TEXT
        };
        ui.allocate_ui(egui::vec2(text_w, 0.0), |ui| {
            ui.set_width(text_w);
            ui.add(egui::Label::new(egui::RichText::new(text).size(11.5).color(color)).wrap());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::button_with_icon_sized(
                ui,
                "Test Suono",
                Icon::Volume,
                ButtonVariant::Secondary,
                ButtonSize::Medium,
                egui::vec2(btn_w, 32.0),
                ButtonSurface::Standard,
                true,
            )
            .clicked()
            {
                if !test_sound_allowed(&settings.audio) {
                    *notice = Some(TEST_NOTICE_GUARD.into());
                    *notice_timer = 0.0;
                } else {
                    queue_test_sound(sfx);
                    *notice = Some(TEST_NOTICE_SUCCESS.into());
                    *notice_timer = 2.4;
                }
            }
        });
    });
}

fn volume_slider(ui: &mut egui::Ui, label: &str, hint: &str, volume: &mut f32) {
    let mut pct = (volume.clamp(0.0, 1.0) * 100.0).round() as i32;
    egui::Frame::new()
        .fill(SLIDER_GROUP_BG)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(theme::RADIUS_SM))
        .inner_margin(egui::Margin::symmetric(11, 9))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(label)
                        .size(12.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(
                        egui::RichText::new(format!("{pct}%"))
                            .size(12.5)
                            .strong()
                            .color(theme::ACCENT_BRASS),
                    );
                });
            });
            ui.label(
                egui::RichText::new(hint)
                    .size(11.5)
                    .color(theme::TEXT_MUTED),
            );
            ui.add_space(4.0);
            let width = ui.available_width();
            if ui
                .add_sized(
                    [width, 20.0],
                    egui::Slider::new(&mut pct, 0..=100)
                        .show_value(false)
                        .suffix("%"),
                )
                .changed()
            {
                *volume = (pct as f32 / 100.0).clamp(0.0, 1.0);
            }
        });
}

/// Clickable option card with wrapped description (display modes / quality).
fn option_card(
    ui: &mut egui::Ui,
    width: f32,
    active: bool,
    is_quality: bool,
    label: &str,
    tag: &str,
    desc: &str,
) -> bool {
    let painter = ui.painter();
    let tag_galley = painter.layout_no_wrap(
        tag.to_uppercase(),
        theme::font_ui_regular(ui.ctx(), 9.5),
        if active {
            Color32::from_rgb(229, 212, 166)
        } else {
            Color32::from_rgb(124, 134, 145)
        },
    );
    let desc_galley = painter.layout(
        desc.to_string(),
        theme::font_ui_regular(ui.ctx(), 11.0),
        Color32::from_rgb(158, 168, 179),
        (width - 22.0).max(40.0),
    );
    let height = 10.0 + 17.0 + 4.0 + tag_galley.size().y + 4.0 + desc_galley.size().y + 10.0;
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::click());
    let hovered = response.hovered();
    let fill = if active {
        Color32::from_rgba_unmultiplied(200, 174, 116, 41)
    } else if hovered {
        theme::BG_CARD_HOVER
    } else {
        Color32::from_rgba_unmultiplied(15, 19, 24, 217)
    };
    let border = if active {
        Color32::from_rgba_unmultiplied(200, 174, 116, 166)
    } else if hovered {
        theme::BORDER_MEDIUM
    } else {
        Color32::from_rgba_unmultiplied(154, 165, 177, 46)
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(6),
        fill,
        Stroke::new(1.0, border),
        StrokeKind::Inside,
    );
    let origin = rect.left_top();
    painter.text(
        origin + egui::vec2(11.0, 10.0),
        egui::Align2::LEFT_TOP,
        label,
        theme::font_ui_regular(ui.ctx(), 12.5),
        theme::TEXT_PRIMARY,
    );
    if is_quality {
        painter.galley(
            egui::pos2(
                rect.right() - 11.0 - tag_galley.size().x,
                origin.y + 10.0 + 2.0,
            ),
            tag_galley,
            Color32::PLACEHOLDER,
        );
        painter.galley(
            egui::pos2(origin.x + 11.0, origin.y + 31.0),
            desc_galley,
            Color32::PLACEHOLDER,
        );
    } else {
        painter.galley(
            origin + egui::vec2(11.0, 31.0),
            tag_galley,
            Color32::PLACEHOLDER,
        );
        painter.galley(
            egui::pos2(origin.x + 11.0, origin.y + 31.0 + 14.0),
            desc_galley,
            Color32::PLACEHOLDER,
        );
    }
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn draw_graphics_tab(ui: &mut egui::Ui, settings: &mut GameSettings, sfx: &mut SfxRequests) {
    let graphics: &mut GraphicsSettings = &mut settings.graphics;
    ui.spacing_mut().item_spacing.y = 10.0;
    // Display mode
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Modalità Schermo")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Scegli come visualizzare il gioco all’avvio e durante la partita.",
                    )
                    .size(11.5)
                    .color(MUTED_TEXT),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(
                    ui,
                    "F11 / Alt+Invio",
                    BRASS_LIGHT,
                    theme::BRASS_SOFT,
                    Color32::from_rgba_unmultiplied(200, 174, 116, 107),
                );
            });
        });
        ui.add_space(10.0);
        three_cards(ui, |ui, index, width| {
            let (mode, label, tag, desc) = DISPLAY_MODES[index];
            if option_card(
                ui,
                width,
                graphics.display_mode == mode,
                false,
                label,
                tag,
                desc,
            ) {
                sfx.play(SfxKind::UiClick);
                graphics.display_mode = mode;
            }
        });
    });
    // Quality
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Qualità Mappa")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Bilancia fedeltà visiva e fluidità durante scorrimento e zoom.",
                    )
                    .size(11.5)
                    .color(MUTED_TEXT),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(
                    ui,
                    "Applicazione istantanea",
                    BRASS_LIGHT,
                    theme::BRASS_SOFT,
                    Color32::from_rgba_unmultiplied(200, 174, 116, 107),
                );
            });
        });
        ui.add_space(10.0);
        three_cards(ui, |ui, index, width| {
            let (quality, label, tag, desc) = QUALITIES[index];
            if option_card(
                ui,
                width,
                graphics.quality == quality,
                true,
                label,
                tag,
                desc,
            ) {
                sfx.play(SfxKind::UiClick);
                graphics.quality = quality;
            }
        });
    });
    // DPR segmented card
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let total = ui.available_width();
            let control_w = 228.0;
            let text_w = (total - control_w - 12.0).max(120.0);
            card_text_column(
                ui,
                text_w,
                "Risoluzione DPR",
                "Limita la densità pixel a 1x per massimizzare gli FPS su monitor Retina/HiDPI.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Segmented control: 1x Max FPS | Auto Retina.
                egui::Frame::new()
                    .fill(Color32::from_rgba_unmultiplied(14, 18, 23, 230))
                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                    .corner_radius(CornerRadius::same(theme::RADIUS_SM))
                    .inner_margin(egui::Margin::same(4))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 4.0;
                            if segment_button(ui, "1x Max FPS", 104.0, graphics.cap_dpr) {
                                sfx.play(SfxKind::UiClick);
                                graphics.cap_dpr = true;
                            }
                            if segment_button(ui, "Auto Retina", 104.0, !graphics.cap_dpr) {
                                sfx.play(SfxKind::UiClick);
                                graphics.cap_dpr = false;
                            }
                        });
                    });
            });
        });
    });
    // Reduced animations
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let total = ui.available_width();
            let control_w = 112.0;
            let text_w = (total - control_w - 12.0).max(120.0);
            card_text_column(
                ui,
                text_w,
                "Animazioni Mappa Ridotte",
                "Rende statiche le rotte diplomatiche e gli indicatori pulsanti per una visuale più stabile.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = graphics.reduced_animations;
                let variant = if active {
                    ButtonVariant::Primary
                } else {
                    ButtonVariant::Secondary
                };
                if theme::button_sized_surface(
                    ui,
                    if active { "Attive" } else { "Disattive" },
                    variant,
                    ButtonSize::Medium,
                    egui::vec2(112.0, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    graphics.reduced_animations = !active;
                }
            });
        });
    });
    // Show FPS
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let total = ui.available_width();
            let control_w = 112.0;
            let text_w = (total - control_w - 12.0).max(120.0);
            card_text_column(
                ui,
                text_w,
                "Mostra Contatore FPS",
                "Visualizza un indicatore live dei fotogrammi al secondo nell’angolo in alto.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = graphics.show_fps;
                let variant = if active {
                    ButtonVariant::Emerald
                } else {
                    ButtonVariant::Secondary
                };
                if theme::button_sized_surface(
                    ui,
                    if active { "Visibile" } else { "Nascosto" },
                    variant,
                    ButtonSize::Medium,
                    egui::vec2(112.0, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    graphics.show_fps = !active;
                }
            });
        });
    });
    // Quarterly Briefing toggle (Issue #38)
    panel_card_frame(PANEL_CARD_BORDER).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 12.0;
            let total = ui.available_width();
            let control_w = 112.0;
            let text_w = (total - control_w - 12.0).max(120.0);
            card_text_column(
                ui,
                text_w,
                "Rapporto Trimestrale (90 giorni)",
                "Mostra un riepilogo di PIL, debito, spread, promesse ed eventi ogni trimestre.",
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = settings.show_quarterly_briefing;
                let variant = if active {
                    ButtonVariant::Emerald
                } else {
                    ButtonVariant::Secondary
                };
                if theme::button_sized_surface(
                    ui,
                    if active { "Attivo" } else { "Disattivo" },
                    variant,
                    ButtonSize::Medium,
                    egui::vec2(112.0, 32.0),
                    ButtonSurface::Standard,
                    true,
                )
                .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    settings.show_quarterly_briefing = !active;
                }
            });
        });
    });
}

fn three_cards(ui: &mut egui::Ui, mut draw: impl FnMut(&mut egui::Ui, usize, f32)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let total = ui.available_width();
        let width = ((total - 16.0) / 3.0).max(80.0);
        for index in 0..3 {
            ui.allocate_ui(egui::vec2(width, 0.0), |ui| {
                ui.set_width(width);
                draw(ui, index, width);
            });
        }
    });
}

fn segment_button(ui: &mut egui::Ui, label: &str, width: f32, active: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 28.0), egui::Sense::click());
    let hovered = response.hovered();
    let painter = ui.painter();
    if active {
        painter.rect_filled(rect, CornerRadius::same(4), theme::SELECTED_BG);
        painter.rect_stroke(
            rect,
            CornerRadius::same(4),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 115)),
            StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(
            rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(154, 165, 177, 20),
        );
    }
    let color = if active {
        theme::SELECTED_TEXT
    } else if hovered {
        theme::TEXT_PRIMARY
    } else {
        theme::TEXT_SECONDARY
    };
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        theme::font_ui_regular(ui.ctx(), 11.5),
        color,
    );
    response
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .clicked()
}

fn draw_controls_tab(ui: &mut egui::Ui) {
    section_title(ui, "NAVIGAZIONE MAPPA & GLOBO");
    controls_grid(ui, &MAP_CONTROLS);
    ui.add_space(14.0);
    section_title(ui, "SIMULAZIONE & COMANDI RAPIDI");
    controls_grid(ui, &SIM_CONTROLS);
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(letter_spaced(title, 10.5, theme::ACCENT_BRASS, 0.9));
    ui.add_space(8.0);
}

fn controls_grid(ui: &mut egui::Ui, entries: &[(&[&str], &str, &str)]) {
    let width = ((ui.available_width() - 8.0) / 2.0).max(120.0);
    let mut index = 0;
    while index < entries.len() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            let first = entries[index];
            control_card(ui, width, first.0, first.1, first.2);
            if let Some(second) = entries.get(index + 1) {
                control_card(ui, width, second.0, second.1, second.2);
            }
        });
        ui.add_space(8.0);
        index += 2;
    }
}

fn control_card(ui: &mut egui::Ui, width: f32, keys: &[&str], action: &str, detail: &str) {
    let painter = ui.painter();
    let detail_galley = painter.layout(
        detail.to_string(),
        theme::font_ui_regular(ui.ctx(), 11.0),
        Color32::from_rgb(158, 168, 179),
        (width - 24.0).max(60.0),
    );
    let kbd_font = FontId::monospace(11.0);
    let kbd_color = Color32::from_rgb(229, 212, 166);
    let kbd_galleys: Vec<_> = keys
        .iter()
        .map(|key| painter.layout_no_wrap((*key).to_string(), kbd_font.clone(), kbd_color))
        .collect();
    let kbd_total: f32 = kbd_galleys
        .iter()
        .map(|galley| (galley.size().x + 14.0).max(26.0))
        .sum::<f32>()
        + (keys.len().saturating_sub(1) as f32) * 4.0;
    let action_galley = painter.layout_no_wrap(
        action.to_string(),
        theme::font_ui_regular(ui.ctx(), 12.5),
        theme::TEXT_PRIMARY,
    );
    let row_height = action_galley.size().y.max(
        kbd_galleys
            .iter()
            .map(|g| g.size().y + 7.0)
            .fold(0.0, f32::max),
    );
    let height = 9.0 + row_height + 5.0 + detail_galley.size().y + 9.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(theme::RADIUS_MD),
        Color32::from_rgba_unmultiplied(21, 27, 34, 240),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(154, 165, 177, 46)),
        StrokeKind::Inside,
    );
    let origin = rect.left_top();
    painter.galley(
        origin + egui::vec2(12.0, 9.0 + 1.0),
        action_galley,
        theme::TEXT_PRIMARY,
    );
    let mut x = rect.right() - 12.0 - kbd_total;
    for galley in kbd_galleys {
        let chip_w = (galley.size().x + 14.0).max(26.0);
        let chip_h = galley.size().y + 7.0;
        let chip = egui::Rect::from_min_size(
            egui::pos2(x, origin.y + 9.0 - 1.0),
            egui::vec2(chip_w, chip_h),
        );
        painter.rect(
            chip,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(14, 18, 24, 245),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 112)),
            StrokeKind::Inside,
        );
        painter.galley(chip.center() - galley.size() * 0.5, galley, kbd_color);
        x += chip_w + 4.0;
    }
    painter.galley(
        origin + egui::vec2(12.0, 9.0 + row_height + 5.0),
        detail_galley,
        Color32::PLACEHOLDER,
    );
}

// ---------------------------------------------------------------------------
// Save / Load (`.modal-panel`, `.save-slot-card`)
// ---------------------------------------------------------------------------

pub fn draw_save_load_modal(
    ctx: &egui::Context,
    overlay: &mut UiOverlayState,
    in_game: bool,
    saves_dir_label: &str,
) -> SaveOutcome {
    let mut outcome = SaveOutcome::None;
    // Backdrop does not close Save/Load (web parity).
    let _ = backdrop(ctx, "saveload-backdrop", 176);
    let width = 560.0_f32.min(ctx.viewport_rect().width() - 32.0).max(320.0);
    let UiOverlayState {
        save_slot_name,
        save_slots,
        invalid_save_slots,
        backup_files,
        import_backup_input,
        save_notice,
        save_notice_is_error,
        save_delete_confirm,
        ..
    } = overlay;
    egui::Window::new("Salvataggi Locali")
        .id(egui::Id::new("saveload-modal"))
        .title_bar(false)
        .order(egui::Order::Foreground)
        .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
        .collapsible(false)
        .resizable(false)
        .movable(false)
        .frame(modal_frame(
            MODAL_BG,
            Color32::from_rgba_unmultiplied(200, 174, 116, 115),
        ))
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(22, 20))
                .show(ui, |ui| {
                    ui.set_width(width - 44.0);
                    ui.horizontal(|ui| {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                            if theme::icon_button(
                                ui,
                                Icon::Close,
                                ButtonVariant::Ghost,
                                ButtonSize::Medium,
                                Some("Chiudi"),
                            )
                            .clicked()
                            {
                                outcome = SaveOutcome::Close;
                            }
                            ui.with_layout(egui::Layout::left_to_right(egui::Align::Min), |ui| {
                                let text_w = ui.available_width();
                                ui.set_max_width(text_w);
                                ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    ui.label(
                                        egui::RichText::new("Salvataggi Locali")
                                            .size(17.0)
                                            .strong()
                                            .color(theme::TEXT_PRIMARY),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            egui::RichText::new(saves_dir_label)
                                                .size(10.0)
                                                .color(theme::TEXT_MUTED),
                                        )
                                        .truncate(),
                                    )
                                    .on_hover_text(saves_dir_label);
                                });
                            });
                        });
                    });
                    ui.add_space(14.0);
                    if in_game {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            let save_btn_w = 116.0;
                            let input_w = (ui.available_width() - save_btn_w - 8.0).max(80.0);
                            theme::text_input(
                                ui,
                                "save-slot-name",
                                save_slot_name,
                                "Nome salvataggio (es. italia_2028)",
                                input_w,
                                34.0,
                                None,
                            );
                            let can_save = !save_slot_name.trim().is_empty();
                            if theme::button_with_icon_sized(
                                ui,
                                "Salva Ora",
                                Icon::Save,
                                ButtonVariant::Primary,
                                ButtonSize::Medium,
                                egui::vec2(save_btn_w, 34.0),
                                ButtonSurface::Standard,
                                can_save,
                            )
                            .clicked()
                                && can_save
                            {
                                outcome = SaveOutcome::Save(save_slot_name.trim().to_string());
                            }
                        });
                        ui.add_space(14.0);
                    }
                    ui.label(letter_spaced(
                        &format!("PARTITE SALVATE ({})", save_slots.len()),
                        11.5,
                        Color32::from_rgb(148, 163, 184),
                        0.2,
                    ));
                    ui.add_space(7.0);
                    egui::ScrollArea::vertical()
                        .id_salt("saveload-list")
                        .max_height(260.0)
                        .show(ui, |ui| {
                            if save_slots.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(16.0);
                                    ui.label(
                                        egui::RichText::new("Nessun salvataggio locale presente.")
                                            .size(12.5)
                                            .color(Color32::from_rgb(100, 116, 139)),
                                    );
                                    ui.add_space(16.0);
                                });
                            }
                            for slot in save_slots.iter() {
                                let nation_name = if slot.meta.nation_name.is_empty() {
                                    "Partita"
                                } else {
                                    slot.meta.nation_name.as_str()
                                };
                                let mut meta_parts: Vec<String> = Vec::new();
                                if !slot.meta.date_str.is_empty() {
                                    meta_parts.push(slot.meta.date_str.clone());
                                }
                                if slot.meta.gdp_b != 0.0 {
                                    meta_parts
                                        .push(format!("PIL {}", format_billions(slot.meta.gdp_b)));
                                }
                                meta_parts.push(
                                    if slot.meta.role == "opposition" {
                                        "Opposizione"
                                    } else {
                                        "Governo"
                                    }
                                    .into(),
                                );
                                if !slot.saved_at.is_empty() {
                                    meta_parts.push(format!(
                                        "Salvato {}",
                                        crate::save::format_saved_timestamp(&slot.saved_at)
                                    ));
                                }
                                let meta_line = meta_parts.join(" · ");
                                egui::Frame::new()
                                    .fill(SAVE_SLOT_BG)
                                    .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
                                    .corner_radius(CornerRadius::same(theme::RADIUS_MD))
                                    .inner_margin(egui::Margin::symmetric(12, 10))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 7.0;
                                            if let Some(iso) = slot.meta.nation_iso.as_deref() {
                                                crate::flags::draw_flag(ui, iso, 16.0);
                                            }
                                            ui.vertical(|ui| {
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} — {}",
                                                        slot.slot, nation_name
                                                    ))
                                                    .size(13.0)
                                                    .strong()
                                                    .color(theme::TEXT_PRIMARY),
                                                );
                                                ui.label(
                                                    egui::RichText::new(meta_line)
                                                        .size(10.5)
                                                        .color(Color32::from_rgb(148, 163, 184)),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    let armed = save_delete_confirm.as_deref()
                                                        == Some(slot.slot.as_str());
                                                    if armed {
                                                        if theme::button_sized_surface(
                                                            ui,
                                                            "Elimina",
                                                            ButtonVariant::Danger,
                                                            ButtonSize::Small,
                                                            egui::vec2(62.0, 28.0),
                                                            ButtonSurface::Standard,
                                                            true,
                                                        )
                                                        .on_hover_text(
                                                            "Conferma eliminazione definitiva",
                                                        )
                                                        .clicked()
                                                        {
                                                            outcome = SaveOutcome::Delete(
                                                                slot.slot.clone(),
                                                            );
                                                            *save_delete_confirm = None;
                                                        }
                                                        if theme::button_sized_surface(
                                                            ui,
                                                            "Annulla",
                                                            ButtonVariant::Ghost,
                                                            ButtonSize::Small,
                                                            egui::vec2(58.0, 28.0),
                                                            ButtonSurface::Standard,
                                                            true,
                                                        )
                                                        .clicked()
                                                        {
                                                            *save_delete_confirm = None;
                                                        }
                                                    } else {
                                                        if theme::button_with_icon_colored(
                                                            ui,
                                                            "",
                                                            Icon::Trash,
                                                            ButtonVariant::Ghost,
                                                            ButtonSize::Small,
                                                            ButtonSurface::Standard,
                                                            theme::BUTTON_DANGER_TEXT,
                                                            theme::BUTTON_DANGER_TEXT,
                                                        )
                                                        .on_hover_text("Elimina slot")
                                                        .clicked()
                                                        {
                                                            *save_delete_confirm =
                                                                Some(slot.slot.clone());
                                                        }
                                                        if theme::button_sized_surface(
                                                            ui,
                                                            "Backup",
                                                            ButtonVariant::Secondary,
                                                            ButtonSize::Small,
                                                            egui::vec2(62.0, 28.0),
                                                            ButtonSurface::Standard,
                                                            true,
                                                        )
                                                        .on_hover_text(
                                                            "Esporta copia JSON di backup in saves/backups/",
                                                        )
                                                        .clicked()
                                                        {
                                                            *save_delete_confirm = None;
                                                            outcome = SaveOutcome::Export(
                                                                slot.slot.clone(),
                                                            );
                                                        }
                                                    }
                                                    if theme::button_with_icon_sized(
                                                        ui,
                                                        "Carica",
                                                        Icon::FolderOpen,
                                                        ButtonVariant::Primary,
                                                        ButtonSize::Small,
                                                        egui::vec2(76.0, 28.0),
                                                        ButtonSurface::Standard,
                                                        true,
                                                    )
                                                    .clicked()
                                                    {
                                                        *save_delete_confirm = None;
                                                        outcome =
                                                            SaveOutcome::Load(slot.slot.clone());
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(6.0);
                            }

                            // Corrupted / incompatible save file diagnostics (#61)
                            if !invalid_save_slots.is_empty() {
                                ui.add_space(6.0);
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(194, 93, 93, 28))
                                    .stroke(Stroke::new(
                                        1.0,
                                        Color32::from_rgba_unmultiplied(194, 93, 93, 125),
                                    ))
                                    .corner_radius(CornerRadius::same(theme::RADIUS_MD))
                                    .inner_margin(egui::Margin::symmetric(10, 8))
                                    .show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "File danneggiati o incompatibili ({})",
                                                invalid_save_slots.len()
                                            ))
                                            .size(11.0)
                                            .strong()
                                            .color(Color32::from_rgb(251, 113, 133)),
                                        );
                                        for diag in invalid_save_slots.iter() {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(&diag.file_name)
                                                            .size(11.0)
                                                            .strong()
                                                            .color(theme::TEXT_PRIMARY),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(&diag.error)
                                                                .size(10.0)
                                                                .color(theme::TEXT_SECONDARY),
                                                        )
                                                        .wrap(),
                                                    );
                                                });
                                                ui.with_layout(
                                                    egui::Layout::right_to_left(
                                                        egui::Align::Center,
                                                    ),
                                                    |ui| {
                                                        if theme::button(
                                                            ui,
                                                            "Rimuovi",
                                                            ButtonVariant::Danger,
                                                            ButtonSize::Small,
                                                        )
                                                        .on_hover_text(
                                                            "Elimina questo file danneggiato",
                                                        )
                                                        .clicked()
                                                        {
                                                            outcome = SaveOutcome::DeleteCorrupted(
                                                                diag.file_name.clone(),
                                                            );
                                                        }
                                                    },
                                                );
                                            });
                                        }
                                    });
                            }
                        });
                    // Backup import bar (#61)
                    ui.add_space(10.0);
                    ui.label(letter_spaced(
                        &format!("IMPORTA BACKUP JSON ({} in backups/)", backup_files.len()),
                        10.5,
                        Color32::from_rgb(148, 163, 184),
                        0.2,
                    ));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let import_btn_w = 104.0;
                        let input_w = (ui.available_width() - import_btn_w - 6.0).max(80.0);
                        theme::text_input(
                            ui,
                            "import-backup-path",
                            import_backup_input,
                            "Nome file in saves/backups/ o percorso .json...",
                            input_w,
                            30.0,
                            None,
                        );
                        let can_import = !import_backup_input.trim().is_empty();
                        if theme::button_sized_surface(
                            ui,
                            "Importa",
                            ButtonVariant::Secondary,
                            ButtonSize::Small,
                            egui::vec2(import_btn_w, 30.0),
                            ButtonSurface::Standard,
                            can_import,
                        )
                        .clicked()
                            && can_import
                        {
                            outcome = SaveOutcome::Import(import_backup_input.trim().to_string());
                        }
                    });
                    if !backup_files.is_empty() {
                        ui.add_space(4.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = egui::vec2(5.0, 4.0);
                            for file in backup_files.iter().take(4) {
                                if theme::button(
                                    ui,
                                    file,
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                )
                                .on_hover_text("Clicca per importare questo backup negli slot")
                                .clicked()
                                {
                                    outcome = SaveOutcome::Import(file.clone());
                                }
                            }
                        });
                    }
                    if !save_notice.is_empty() {
                        ui.add_space(8.0);
                        ui.label(
                            egui::RichText::new(save_notice.as_str())
                                .size(11.5)
                                .strong()
                                .color(if *save_notice_is_error {
                                    Color32::from_rgb(251, 113, 133)
                                } else {
                                    theme::ACCENT_EMERALD
                                }),
                        );
                    }
                    if in_game {
                        ui.add_space(14.0);
                        divider(ui, 2.0);
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if theme::button_sized_surface(
                                ui,
                                "Torna al Menu Iniziale",
                                ButtonVariant::Danger,
                                ButtonSize::Medium,
                                egui::vec2(190.0, 32.0),
                                ButtonSurface::Standard,
                                true,
                            )
                            .clicked()
                            {
                                outcome = SaveOutcome::ReturnToMenu;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if theme::button_sized_surface(
                                        ui,
                                        "Continua Partita",
                                        ButtonVariant::Ghost,
                                        ButtonSize::Medium,
                                        egui::vec2(130.0, 32.0),
                                        ButtonSurface::Standard,
                                        true,
                                    )
                                    .clicked()
                                    {
                                        outcome = SaveOutcome::Close;
                                    }
                                },
                            );
                        });
                    }
                });
        });
    outcome
}

// ---------------------------------------------------------------------------
// FPS badge
// ---------------------------------------------------------------------------

pub fn draw_fps_badge(
    ctx: &egui::Context,
    settings: &GameSettings,
    meter: &FpsMeter,
    in_menu: bool,
    foreign_inspector: bool,
) {
    if !settings.graphics.show_fps {
        return;
    }
    let right = if !in_menu && foreign_inspector {
        428.0
    } else {
        14.0
    };
    let top = if in_menu { 14.0 } else { 76.0 };
    egui::Area::new(egui::Id::new("fps-badge"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .sense(egui::Sense::empty())
        .anchor(egui::Align2::RIGHT_TOP, [-right, top])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(16, 21, 27, 245))
                .stroke(Stroke::new(1.0, theme::BORDER_STRONG))
                .corner_radius(CornerRadius::same(theme::RADIUS_SM))
                .inner_margin(egui::Margin::symmetric(9, 4))
                .shadow(egui::Shadow {
                    offset: [0, 4],
                    blur: 14,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 122),
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let value = meter.value;
                        let color = match value {
                            Some(fps) if fps >= 50 => theme::ACCENT_EMERALD,
                            Some(fps) if fps >= 30 => theme::ACCENT_AMBER,
                            Some(_) => theme::ACCENT_CRIMSON,
                            None => theme::ACCENT_EMERALD,
                        };
                        let (dot_rect, _) =
                            ui.allocate_exact_size(egui::vec2(7.0, 7.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot_rect.center(), 3.5, color);
                        let text = match value {
                            Some(fps) => format!("{fps} FPS"),
                            None => "-- FPS".into(),
                        };
                        ui.label(
                            egui::RichText::new(text)
                                .size(11.5)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                    });
                });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_control_cards_texts_are_preserved() {
        assert_eq!(MAP_CONTROLS.len(), 6);
        assert_eq!(MAP_CONTROLS[0].1, "Sposta Mappa / Ruota Globo");
        assert_eq!(MAP_CONTROLS[3].0, &["W", "A", "S", "D"]);
        assert_eq!(MAP_CONTROLS[5].1, "Ispezione & Dossier");
        assert_eq!(SIM_CONTROLS[0].1, "Pausa / Riprendi");
        assert_eq!(SIM_CONTROLS[1].1, "Velocità 1x – 8x");
        assert_eq!(SIM_CONTROLS[2].1, "Chiudi Pannelli / Menu Pausa");
        assert_eq!(SIM_CONTROLS[3].0, &["F11", "Alt+Invio"]);
        // Native extension row documents the Alt+1..9 tab hotkeys.
        assert_eq!(SIM_CONTROLS[4].0, &["Alt+1…9"]);
    }

    #[test]
    fn display_and_quality_options_match_web_labels() {
        assert_eq!(DISPLAY_MODES[0].1, "Schermo Intero");
        assert_eq!(DISPLAY_MODES[1].1, "Finestra Senza Bordi");
        assert_eq!(DISPLAY_MODES[2].1, "In Finestra");
        assert_eq!(QUALITIES[0].1, "Alta");
        assert_eq!(QUALITIES[1].1, "Bilanciata");
        assert_eq!(QUALITIES[2].1, "Prestazioni Max");
    }

    #[test]
    fn settings_tabs_keep_web_labels() {
        assert_eq!(settings_tab_spec(SettingsTab::Audio).label, "Audio");
        assert_eq!(
            settings_tab_spec(SettingsTab::Graphics).label,
            "Grafica & FPS"
        );
        assert_eq!(settings_tab_spec(SettingsTab::Controls).label, "Comandi");
        assert_eq!(settings_tab_spec(SettingsTab::Credits).label, "Crediti");
    }
}
