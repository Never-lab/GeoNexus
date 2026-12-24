//! egui modals for Blocco 4: Pause Menu, Settings & Controls, Save / Load,
//! plus the optional FPS badge. Function bodies return an outcome enum so
//! `ui.rs` keeps the ownership of world/save/audio side effects.

use bevy_egui::egui::{self, Color32, CornerRadius, FontId, Stroke, StrokeKind};

use crate::audio::{queue_test_sound, test_sound_allowed, SfxKind, SfxRequests};
use crate::economy::format_billions;
use crate::overlay::{PauseConfirm, SettingsTab, UiOverlayState};
use crate::settings::{DisplayMode, FpsMeter, GameSettings, GraphicsQuality, GraphicsSettings};
use crate::theme;

const PANEL_BG: Color32 = Color32::from_rgba_unmultiplied_const(18, 23, 29, 250);
const PANEL_BORDER: Color32 = Color32::from_rgba_unmultiplied_const(200, 174, 116, 122);
const BTN_PRIMARY_FILL: Color32 = theme::BUTTON_PRIMARY_TOP;
const BTN_PRIMARY_BORDER: Color32 = theme::BUTTON_PRIMARY_BORDER;
const BTN_DANGER_FILL: Color32 = Color32::from_rgba_unmultiplied_const(194, 93, 93, 64);
const BTN_GREEN_FILL: Color32 = Color32::from_rgba_unmultiplied_const(110, 168, 125, 52);
const BTN_AMBER_FILL: Color32 = Color32::from_rgba_unmultiplied_const(201, 157, 80, 54);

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
    ReturnToMenu,
}

fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(PANEL_BG)
        .stroke(Stroke::new(1.0, PANEL_BORDER))
        .corner_radius(CornerRadius::same(9))
        .inner_margin(egui::Margin::same(0))
}

fn backdrop(ctx: &egui::Context, id: &str, alpha: u8) -> egui::Response {
    let screen = ctx.viewport_rect();
    egui::Area::new(egui::Id::new(id))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (rect, response) = ui.allocate_exact_size(screen.size(), egui::Sense::click());
            ui.painter()
                .rect_filled(rect, 0.0, Color32::from_black_alpha(alpha));
            response
        })
        .inner
}

fn text_button(
    ui: &mut egui::Ui,
    label: &str,
    size: egui::Vec2,
    fill: Color32,
    stroke: Color32,
    text_color: Color32,
) -> bool {
    let text = egui::RichText::new(label).size(13.0).color(text_color);
    ui.add_sized(
        size,
        egui::Button::new(text)
            .fill(fill)
            .stroke(Stroke::new(1.0, stroke)),
    )
    .clicked()
}

fn secondary_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    text_button(
        ui,
        label,
        size,
        theme::BUTTON_BG,
        theme::BORDER_SUBTLE,
        theme::TEXT_PRIMARY,
    )
}

fn primary_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    text_button(
        ui,
        label,
        size,
        BTN_PRIMARY_FILL,
        BTN_PRIMARY_BORDER,
        theme::BUTTON_PRIMARY_TEXT,
    )
}

fn danger_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    text_button(
        ui,
        label,
        size,
        BTN_DANGER_FILL,
        Color32::from_rgba_unmultiplied(194, 93, 93, 140),
        Color32::from_rgb(250, 210, 210),
    )
}

fn amber_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    text_button(
        ui,
        label,
        size,
        BTN_AMBER_FILL,
        Color32::from_rgba_unmultiplied(201, 157, 80, 150),
        theme::TEXT_PRIMARY,
    )
}

#[derive(Clone, Copy)]
enum ActionStyle {
    Primary,
    Secondary,
    Danger,
}

/// Full-width command row with the label on the left and the hint chip text
/// on the right (web PauseMenuModal `.btn-block` + right span parity).
fn action_row(ui: &mut egui::Ui, label: &str, hint: &str, style: ActionStyle) -> bool {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, 36.0), egui::Sense::click());
    let hovered = response.hovered();
    let (fill, stroke, text_color, hint_color) = match style {
        ActionStyle::Primary => (
            if hovered {
                theme::BUTTON_PRIMARY_HOVER_TOP
            } else {
                BTN_PRIMARY_FILL
            },
            BTN_PRIMARY_BORDER,
            theme::BUTTON_PRIMARY_TEXT,
            Color32::from_rgb(243, 238, 224),
        ),
        ActionStyle::Secondary => (
            if hovered {
                theme::BUTTON_BG_HOVER
            } else {
                theme::BUTTON_BG
            },
            theme::BORDER_SUBTLE,
            theme::TEXT_PRIMARY,
            theme::TEXT_SECONDARY,
        ),
        ActionStyle::Danger => (
            if hovered {
                Color32::from_rgba_unmultiplied(194, 93, 93, 100)
            } else {
                BTN_DANGER_FILL
            },
            Color32::from_rgba_unmultiplied(194, 93, 93, 150),
            Color32::from_rgb(250, 210, 210),
            Color32::from_rgb(250, 210, 210),
        ),
    };
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(5),
        fill,
        Stroke::new(1.0, stroke),
        StrokeKind::Inside,
    );
    painter.text(
        rect.left_center() + egui::vec2(14.0, 0.0),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(13.0),
        text_color,
    );
    if !hint.is_empty() {
        painter.text(
            rect.right_center() - egui::vec2(14.0, 0.0),
            egui::Align2::RIGHT_CENTER,
            hint,
            FontId::proportional(11.0),
            hint_color,
        );
    }
    response.clicked()
}

fn ghost_button(ui: &mut egui::Ui, label: &str, size: egui::Vec2) -> bool {
    text_button(
        ui,
        label,
        size,
        Color32::TRANSPARENT,
        Color32::TRANSPARENT,
        theme::TEXT_SECONDARY,
    )
}

fn badge(ui: &mut egui::Ui, text: &str, fg: Color32, bg: Color32, border: Color32) {
    egui::Frame::new()
        .fill(bg)
        .stroke(Stroke::new(1.0, border))
        .corner_radius(CornerRadius::same(5))
        .inner_margin(egui::Margin::symmetric(7, 2))
        .show(ui, |ui| {
            ui.label(egui::RichText::new(text).size(10.0).strong().color(fg));
        });
}

fn card_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(Stroke::new(1.0, theme::BORDER_SUBTLE))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(12, 10))
}

// ---------------------------------------------------------------------------
// Pause Menu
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header
            egui::Frame::new()
                .fill(Color32::from_rgb(38, 40, 38))
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 18,
                    bottom: 14,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("● SIMULAZIONE IN PAUSA")
                                .size(10.0)
                                .strong()
                                .color(theme::ACCENT_BRASS),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            badge(
                                ui,
                                &info.date_str,
                                theme::ACCENT_BRASS,
                                theme::BRASS_SOFT,
                                theme::BORDER_STRONG,
                            );
                        });
                    });
                    ui.add_space(4.0);
                    ui.label(
                        egui::RichText::new("Menu di Pausa")
                            .size(22.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.add_space(8.0);
                    egui::Frame::new()
                        .fill(Color32::from_rgba_unmultiplied(13, 17, 22, 214))
                        .stroke(Stroke::new(
                            1.0,
                            Color32::from_rgba_unmultiplied(154, 165, 177, 41),
                        ))
                        .corner_radius(CornerRadius::same(6))
                        .inner_margin(egui::Margin::symmetric(10, 8))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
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
                                                Color32::from_rgba_unmultiplied(110, 168, 125, 90),
                                            );
                                        } else {
                                            badge(
                                                ui,
                                                "OPPOSIZIONE",
                                                theme::ACCENT_AMBER,
                                                theme::AMBER_SOFT,
                                                Color32::from_rgba_unmultiplied(201, 157, 80, 90),
                                            );
                                        }
                                    },
                                );
                            });
                        });
                });
            // Actions
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 16,
                    bottom: 18,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    if action_row(ui, "▶  Riprendi Partita", "ESC", ActionStyle::Primary) {
                        outcome = PauseOutcome::Resume;
                    }
                    ui.add_space(4.0);
                    let saves_label = if info.saves_count > 0 {
                        format!("{} slot", info.saves_count)
                    } else {
                        "Nuovo slot".into()
                    };
                    if action_row(
                        ui,
                        "💾  Salva / Carica Partita",
                        &saves_label,
                        ActionStyle::Secondary,
                    ) {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenSaveLoad;
                    }
                    if action_row(
                        ui,
                        "⚙  Impostazioni",
                        "Audio & Grafica",
                        ActionStyle::Secondary,
                    ) {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenSettings;
                    }
                    if action_row(ui, "⌨  Comandi", "Tasti & Mappa", ActionStyle::Secondary) {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::None;
                        outcome = PauseOutcome::OpenControls;
                    }
                    ui.add_space(6.0);
                    ui.separator();
                    ui.add_space(4.0);
                    if confirm == PauseConfirm::MainMenu {
                        egui::Frame::new()
                            .fill(theme::AMBER_SOFT)
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(201, 157, 80, 115),
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(
                                        "⚠  Tornare al Menu Iniziale? I progressi non salvati andranno persi.",
                                    )
                                    .size(12.0)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    let btn = egui::vec2((ui.available_width() - 8.0) * 0.66, 32.0);
                                    if amber_button(ui, "Conferma Ritorno", btn) {
                                        sfx.play(SfxKind::UiClick);
                                        outcome = PauseOutcome::ReturnToMenu;
                                    }
                                    if ghost_button(
                                        ui,
                                        "Annulla",
                                        egui::vec2(ui.available_width(), 32.0),
                                    ) {
                                        sfx.play(SfxKind::UiClick);
                                        confirm = PauseConfirm::None;
                                    }
                                });
                            });
                    } else if action_row(
                        ui,
                        "⌂  Torna al Menu Iniziale",
                        "",
                        ActionStyle::Secondary,
                    ) {
                        sfx.play(SfxKind::UiClick);
                        confirm = PauseConfirm::MainMenu;
                    }
                    if confirm == PauseConfirm::Quit {
                        egui::Frame::new()
                            .fill(Color32::from_rgba_unmultiplied(194, 93, 93, 36))
                            .stroke(Stroke::new(
                                1.0,
                                Color32::from_rgba_unmultiplied(194, 93, 93, 128),
                            ))
                            .corner_radius(CornerRadius::same(6))
                            .inner_margin(egui::Margin::symmetric(12, 10))
                            .show(ui, |ui| {
                                ui.label(
                                    egui::RichText::new(
                                        "⚠  Uscire da GeoNexus 2026? I progressi non salvati andranno persi.",
                                    )
                                    .size(12.0)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                                );
                                ui.add_space(6.0);
                                ui.horizontal(|ui| {
                                    let btn = egui::vec2((ui.available_width() - 8.0) * 0.66, 32.0);
                                    if danger_button(ui, "Conferma Uscita", btn) {
                                        sfx.play(SfxKind::UiClick);
                                        outcome = PauseOutcome::Quit;
                                    }
                                    if ghost_button(
                                        ui,
                                        "Annulla",
                                        egui::vec2(ui.available_width(), 32.0),
                                    ) {
                                        sfx.play(SfxKind::UiClick);
                                        confirm = PauseConfirm::None;
                                    }
                                });
                            });
                    } else if action_row(ui, "⏻  Esci dal Gioco", "", ActionStyle::Danger) {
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

    // Backdrop click closes Settings (web SettingsModal z 92), with click sound.
    let backdrop_response = backdrop(ctx, "settings-backdrop", 176);
    if backdrop_response.clicked() {
        sfx.play(SfxKind::UiClick);
        close = true;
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            // Header
            egui::Frame::new()
                .fill(Color32::from_rgb(37, 40, 39))
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 15,
                    bottom: 13,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("⚙")
                                .size(22.0)
                                .color(theme::ACCENT_BRASS),
                        );
                        ui.vertical(|ui| {
                            ui.label(
                                egui::RichText::new("CONFIGURAZIONE COMANDO")
                                    .size(10.0)
                                    .strong()
                                    .color(theme::ACCENT_BRASS),
                            );
                            ui.label(
                                egui::RichText::new("Impostazioni & Comandi")
                                    .size(18.0)
                                    .strong()
                                    .color(theme::TEXT_PRIMARY),
                            );
                        });
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new("✕").size(15.0))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                )
                                .on_hover_text("Chiudi Impostazioni (Esc)")
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                close = true;
                            }
                        });
                    });
                });
            // Tabs
            egui::Frame::new()
                .fill(Color32::from_rgb(17, 21, 26))
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 12,
                    bottom: 0,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        for candidate in SettingsTab::ALL {
                            let active = tab == candidate;
                            let icon = match candidate {
                                SettingsTab::Audio => {
                                    if settings.audio.muted {
                                        "🔇"
                                    } else {
                                        "🔊"
                                    }
                                }
                                SettingsTab::Graphics => "🖥",
                                SettingsTab::Controls => "⌨",
                            };
                            let label = format!("{icon} {}", candidate.label());
                            let text = egui::RichText::new(label).size(12.0).color(if active {
                                theme::SELECTED_TEXT
                            } else {
                                theme::TEXT_SECONDARY
                            });
                            let fill = if active {
                                theme::SELECTED_BG
                            } else {
                                Color32::TRANSPARENT
                            };
                            let stroke = Stroke::new(
                                1.0,
                                if active {
                                    theme::BORDER_STRONG
                                } else {
                                    Color32::TRANSPARENT
                                },
                            );
                            if ui
                                .add(egui::Button::new(text).fill(fill).stroke(stroke))
                                .clicked()
                            {
                                sfx.play(SfxKind::UiClick);
                                tab = candidate;
                            }
                        }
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
                        });
                });
            // Footer
            ui.separator();
            egui::Frame::new()
                .fill(Color32::from_rgb(16, 20, 25))
                .inner_margin(egui::Margin::symmetric(20, 12))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        if ghost_button(ui, "↺  Ripristina Predefiniti", egui::vec2(200.0, 32.0))
                        {
                            sfx.play(SfxKind::UiClick);
                            *settings = GameSettings::default();
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if primary_button(ui, "Chiudi", egui::vec2(96.0, 32.0)) {
                                sfx.play(SfxKind::UiClick);
                                close = true;
                            }
                        });
                    });
                });
        });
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
    // Master mute card
    let muted = settings.audio.muted;
    egui::Frame::new()
        .fill(theme::BG_CARD)
        .stroke(Stroke::new(
            1.0,
            if muted {
                Color32::from_rgba_unmultiplied(194, 93, 93, 115)
            } else {
                Color32::from_rgba_unmultiplied(110, 168, 125, 89)
            },
        ))
        .corner_radius(CornerRadius::same(7))
        .inner_margin(egui::Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.label(
                        egui::RichText::new("Muto Totale")
                            .size(13.0)
                            .strong()
                            .color(theme::TEXT_PRIMARY),
                    );
                    ui.label(
                        egui::RichText::new(
                            "Silenzia immediatamente musica ambientale ed effetti tattici dell’interfaccia.",
                        )
                        .size(11.5)
                        .color(theme::TEXT_SECONDARY),
                    );
                });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let (fill, border, color, label) = if muted {
                        (
                            BTN_DANGER_FILL,
                            Color32::from_rgba_unmultiplied(194, 93, 93, 140),
                            Color32::from_rgb(250, 210, 210),
                            "🔇 Muto Attivo",
                        )
                    } else {
                        (
                            BTN_GREEN_FILL,
                            Color32::from_rgba_unmultiplied(110, 168, 125, 120),
                            Color32::from_rgb(206, 238, 214),
                            "🔊 Audio Attivo",
                        )
                    };
                    if text_button(ui, label, egui::vec2(132.0, 32.0), fill, border, color) {
                        let next_muted = !muted;
                        settings.audio.muted = next_muted;
                        if !next_muted {
                            sfx.play_delayed(SfxKind::UiClick, 0.02);
                        }
                    }
                });
            });
        });
    ui.add_space(8.0);
    // Volume sliders (still enabled while muted, faded to 0.52 like web).
    ui.scope(|ui| {
        ui.set_opacity(if settings.audio.muted { 0.52 } else { 1.0 });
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
    ui.add_space(6.0);
    // Sound test row
    ui.horizontal(|ui| {
        let text = notice.clone().unwrap_or_else(|| TEST_NOTICE_DEFAULT.into());
        let color = if notice.is_some() {
            Color32::from_rgb(223, 208, 166)
        } else {
            Color32::from_rgb(112, 123, 135)
        };
        ui.label(egui::RichText::new(text).size(11.5).color(color));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if secondary_button(ui, "🔊 Test Suono", egui::vec2(132.0, 32.0)) {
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
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(
                egui::RichText::new(label)
                    .size(12.5)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            );
            ui.label(
                egui::RichText::new(hint)
                    .size(10.5)
                    .color(theme::TEXT_MUTED),
            );
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(format!("{pct}%"))
                    .size(11.5)
                    .strong()
                    .color(theme::TEXT_SECONDARY),
            );
        });
    });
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
    ui.add_space(6.0);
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
        FontId::proportional(9.5),
        if active {
            Color32::from_rgb(229, 212, 166)
        } else {
            Color32::from_rgb(124, 134, 145)
        },
    );
    let desc_galley = painter.layout(
        desc.to_string(),
        FontId::proportional(11.0),
        theme::TEXT_SECONDARY,
        (width - 22.0).max(40.0),
    );
    let height = 16.0 + 18.0 + 4.0 + tag_galley.size().y + 5.0 + desc_galley.size().y + 10.0;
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
        FontId::proportional(12.5),
        theme::TEXT_PRIMARY,
    );
    if is_quality {
        // Quality card shows tag right-aligned on the title row.
        painter.galley(
            egui::pos2(
                rect.right() - 11.0 - tag_galley.size().x,
                origin.y + 10.0 + 2.0,
            ),
            tag_galley,
            Color32::PLACEHOLDER,
        );
    } else {
        painter.galley(
            origin + egui::vec2(11.0, 10.0 + 18.0 + 4.0),
            tag_galley,
            Color32::PLACEHOLDER,
        );
    }
    let desc_y = if is_quality {
        origin.y + 10.0 + 18.0 + 4.0
    } else {
        origin.y + 10.0 + 18.0 + 4.0 + 14.0
    };
    painter.galley(
        egui::pos2(origin.x + 11.0, desc_y),
        desc_galley,
        theme::TEXT_SECONDARY,
    );
    response.clicked()
}

fn draw_graphics_tab(ui: &mut egui::Ui, settings: &mut GameSettings, sfx: &mut SfxRequests) {
    let graphics: &mut GraphicsSettings = &mut settings.graphics;
    // Display mode
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Modalità Schermo")
                    .size(13.0)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(
                    ui,
                    "F11 / Alt+Invio",
                    theme::ACCENT_BRASS,
                    theme::BRASS_SOFT,
                    theme::BORDER_STRONG,
                );
            });
        });
        ui.label(
            egui::RichText::new(
                "Scegli come visualizzare il gioco all’avvio e durante la partita.",
            )
            .size(11.5)
            .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(6.0);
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
    ui.add_space(8.0);
    // Quality
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.label(
                egui::RichText::new("Qualità Mappa")
                    .size(13.0)
                    .strong()
                    .color(theme::TEXT_PRIMARY),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(
                    ui,
                    "Applicazione istantanea",
                    theme::ACCENT_BRASS,
                    theme::BRASS_SOFT,
                    theme::BORDER_STRONG,
                );
            });
        });
        ui.label(
            egui::RichText::new("Bilancia fedeltà visiva e fluidità durante scorrimento e zoom.")
                .size(11.5)
                .color(theme::TEXT_SECONDARY),
        );
        ui.add_space(6.0);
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
    ui.add_space(8.0);
    // DPR segmented card
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Risoluzione DPR")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Limita la densità pixel a 1x per massimizzare gli FPS su monitor Retina/HiDPI.",
                    )
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let seg_w = 108.0;
                if segment_button(ui, "Auto Retina", seg_w, !graphics.cap_dpr) {
                    sfx.play(SfxKind::UiClick);
                    graphics.cap_dpr = false;
                }
                if segment_button(ui, "1x Max FPS", seg_w, graphics.cap_dpr) {
                    sfx.play(SfxKind::UiClick);
                    graphics.cap_dpr = true;
                }
            });
        });
    });
    ui.add_space(8.0);
    // Reduced animations
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Animazioni Mappa Ridotte")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Rende statiche le rotte diplomatiche e gli indicatori pulsanti per una visuale più stabile.",
                    )
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = graphics.reduced_animations;
                let clicked = if active {
                    primary_button(ui, "Attive", egui::vec2(112.0, 32.0))
                } else {
                    secondary_button(ui, "Disattive", egui::vec2(112.0, 32.0))
                };
                if clicked {
                    sfx.play(SfxKind::UiClick);
                    graphics.reduced_animations = !active;
                }
            });
        });
    });
    ui.add_space(8.0);
    // Show FPS
    card_frame().show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    egui::RichText::new("Mostra Contatore FPS")
                        .size(13.0)
                        .strong()
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Visualizza un indicatore live dei fotogrammi al secondo nell’angolo in alto.",
                    )
                    .size(11.5)
                    .color(theme::TEXT_SECONDARY),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let active = graphics.show_fps;
                let clicked = if active {
                    text_button(
                        ui,
                        "Visibile",
                        egui::vec2(112.0, 32.0),
                        BTN_GREEN_FILL,
                        Color32::from_rgba_unmultiplied(110, 168, 125, 120),
                        Color32::from_rgb(206, 238, 214),
                    )
                } else {
                    secondary_button(ui, "Nascosto", egui::vec2(112.0, 32.0))
                };
                if clicked {
                    sfx.play(SfxKind::UiClick);
                    graphics.show_fps = !active;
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
    let text = egui::RichText::new(label).size(11.5).color(if active {
        theme::SELECTED_TEXT
    } else {
        theme::TEXT_SECONDARY
    });
    let fill = if active {
        theme::SELECTED_BG
    } else {
        Color32::from_rgb(15, 19, 24)
    };
    let stroke = Stroke::new(
        1.0,
        if active {
            theme::BORDER_STRONG
        } else {
            theme::BORDER_SUBTLE
        },
    );
    ui.add_sized(
        [width, 30.0],
        egui::Button::new(text).fill(fill).stroke(stroke),
    )
    .clicked()
}

fn draw_controls_tab(ui: &mut egui::Ui) {
    section_title(ui, "Navigazione Mappa & Globo");
    controls_grid(ui, &MAP_CONTROLS);
    ui.add_space(12.0);
    section_title(ui, "Simulazione & Comandi Rapidi");
    controls_grid(ui, &SIM_CONTROLS);
}

fn section_title(ui: &mut egui::Ui, title: &str) {
    ui.label(
        egui::RichText::new(title.to_uppercase())
            .size(10.5)
            .strong()
            .color(theme::ACCENT_BRASS),
    );
    ui.add_space(6.0);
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
        FontId::proportional(11.0),
        theme::TEXT_SECONDARY,
        (width - 24.0).max(60.0),
    );
    let kbd_font = FontId::monospace(10.5);
    let kbd_color = Color32::from_rgb(229, 212, 166);
    let kbd_galleys: Vec<_> = keys
        .iter()
        .map(|key| painter.layout_no_wrap((*key).to_string(), kbd_font.clone(), kbd_color))
        .collect();
    let kbd_total: f32 = kbd_galleys
        .iter()
        .map(|galley| galley.size().x + 14.0)
        .sum::<f32>()
        + (keys.len().saturating_sub(1) as f32) * 4.0;
    let action_galley = painter.layout_no_wrap(
        action.to_string(),
        FontId::proportional(12.5),
        theme::TEXT_PRIMARY,
    );
    let row_height = action_galley.size().y.max(
        kbd_galleys
            .iter()
            .map(|g| g.size().y + 6.0)
            .fold(0.0, f32::max),
    );
    let height = 10.0 + row_height + 5.0 + detail_galley.size().y + 10.0;
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, height), egui::Sense::hover());
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(6),
        theme::BG_CARD,
        Stroke::new(1.0, theme::BORDER_SUBTLE),
        StrokeKind::Inside,
    );
    let origin = rect.left_top();
    painter.galley(
        origin + egui::vec2(12.0, 10.0 + 2.0),
        action_galley,
        theme::TEXT_PRIMARY,
    );
    // Keys right-aligned on the title row (wrap not needed: short combos).
    let mut x = rect.right() - 12.0 - kbd_total;
    for galley in kbd_galleys {
        let chip_w = galley.size().x + 14.0;
        let chip_h = galley.size().y + 6.0;
        let chip =
            egui::Rect::from_min_size(egui::pos2(x, origin.y + 10.0), egui::vec2(chip_w, chip_h));
        painter.rect(
            chip,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(14, 18, 24, 245),
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(200, 174, 116, 107)),
            StrokeKind::Inside,
        );
        painter.galley(chip.left_top() + egui::vec2(7.0, 3.0), galley, kbd_color);
        x += chip_w + 4.0;
    }
    painter.galley(
        origin + egui::vec2(12.0, 10.0 + row_height + 5.0),
        detail_galley,
        theme::TEXT_SECONDARY,
    );
}

// ---------------------------------------------------------------------------
// Save / Load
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
    let width = 520.0_f32.min(ctx.viewport_rect().width() - 32.0).max(320.0);
    let UiOverlayState {
        save_slot_name,
        save_slots,
        save_notice,
        save_notice_is_error,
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, |ui| {
            ui.set_width(width);
            egui::Frame::new()
                .inner_margin(egui::Margin {
                    left: 20,
                    right: 20,
                    top: 16,
                    bottom: 18,
                })
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Salvataggi Locali ({saves_dir_label})"))
                                .size(17.0)
                                .strong()
                                .color(theme::TEXT_PRIMARY),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .add(
                                    egui::Button::new(egui::RichText::new("✕").size(15.0))
                                        .fill(Color32::TRANSPARENT)
                                        .stroke(Stroke::NONE),
                                )
                                .clicked()
                            {
                                outcome = SaveOutcome::Close;
                            }
                        });
                    });
                    ui.add_space(12.0);
                    if in_game {
                        ui.horizontal(|ui| {
                            let save_btn_w = 116.0;
                            let input_w = (ui.available_width() - save_btn_w - 8.0).max(80.0);
                            ui.add_sized(
                                [input_w, 30.0],
                                egui::TextEdit::singleline(save_slot_name)
                                    .hint_text("Nome salvataggio (es. italia_2028)")
                                    .desired_width(input_w),
                            );
                            let can_save = !save_slot_name.trim().is_empty();
                            if ui
                                .add_enabled_ui(can_save, |ui| {
                                    primary_button(ui, "💾 Salva Ora", egui::vec2(save_btn_w, 30.0))
                                })
                                .inner
                            {
                                outcome = SaveOutcome::Save(save_slot_name.trim().to_string());
                            }
                        });
                        ui.add_space(12.0);
                    }
                    ui.label(
                        egui::RichText::new(format!("PARTITE SALVATE ({})", save_slots.len()))
                            .size(11.5)
                            .strong()
                            .color(theme::TEXT_SECONDARY),
                    );
                    ui.add_space(6.0);
                    egui::ScrollArea::vertical()
                        .id_salt("saveload-list")
                        .max_height(280.0)
                        .show(ui, |ui| {
                            if save_slots.is_empty() {
                                ui.vertical_centered(|ui| {
                                    ui.add_space(14.0);
                                    ui.label(
                                        egui::RichText::new("Nessun salvataggio locale presente.")
                                            .size(12.5)
                                            .color(Color32::from_rgb(100, 116, 139)),
                                    );
                                    ui.add_space(14.0);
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
                                let meta_line = meta_parts.join(" · ");
                                egui::Frame::new()
                                    .fill(Color32::from_rgba_unmultiplied(15, 24, 44, 204))
                                    .stroke(Stroke::new(
                                        1.0,
                                        Color32::from_rgba_unmultiplied(148, 163, 184, 41),
                                    ))
                                    .corner_radius(CornerRadius::same(8))
                                    .inner_margin(egui::Margin::symmetric(11, 9))
                                    .show(ui, |ui| {
                                        ui.horizontal(|ui| {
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
                                                        .size(11.0)
                                                        .color(theme::TEXT_MUTED),
                                                );
                                            });
                                            ui.with_layout(
                                                egui::Layout::right_to_left(egui::Align::Center),
                                                |ui| {
                                                    if ui
                                                        .add(
                                                            egui::Button::new(
                                                                egui::RichText::new("🗑").size(12.0),
                                                            )
                                                            .fill(Color32::TRANSPARENT)
                                                            .stroke(Stroke::new(
                                                                1.0,
                                                                Color32::TRANSPARENT,
                                                            )),
                                                        )
                                                        .on_hover_text("Elimina")
                                                        .clicked()
                                                    {
                                                        outcome =
                                                            SaveOutcome::Delete(slot.slot.clone());
                                                    }
                                                    if primary_button(
                                                        ui,
                                                        "Carica",
                                                        egui::vec2(74.0, 28.0),
                                                    ) {
                                                        outcome =
                                                            SaveOutcome::Load(slot.slot.clone());
                                                    }
                                                },
                                            );
                                        });
                                    });
                                ui.add_space(5.0);
                            }
                        });
                    if !save_notice.is_empty() {
                        ui.add_space(6.0);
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
                        ui.add_space(12.0);
                        ui.separator();
                        ui.add_space(10.0);
                        ui.horizontal(|ui| {
                            if danger_button(ui, "Torna al Menu Iniziale", egui::vec2(190.0, 32.0))
                            {
                                outcome = SaveOutcome::ReturnToMenu;
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    if ghost_button(ui, "Continua Partita", egui::vec2(130.0, 32.0))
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
        356.0
    } else {
        14.0
    };
    let top = if in_menu { 14.0 } else { 68.0 };
    egui::Area::new(egui::Id::new("fps-badge"))
        .order(egui::Order::Foreground)
        .interactable(false)
        .sense(egui::Sense::empty())
        .anchor(egui::Align2::RIGHT_TOP, [-right, top])
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(Color32::from_rgba_unmultiplied(16, 21, 27, 235))
                .stroke(Stroke::new(
                    1.0,
                    Color32::from_rgba_unmultiplied(200, 174, 116, 92),
                ))
                .corner_radius(CornerRadius::same(5))
                .inner_margin(egui::Margin::symmetric(9, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let value = meter.value;
                        let color = match value {
                            Some(fps) if fps >= 50 => Color32::from_rgb(110, 168, 125),
                            Some(fps) if fps >= 30 => Color32::from_rgb(201, 157, 80),
                            Some(_) => Color32::from_rgb(194, 93, 93),
                            None => Color32::from_rgb(110, 168, 125),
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
}
