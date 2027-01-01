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
use crate::icons::Icon;
use crate::overlay::{PauseConfirm, SettingsTab, UiOverlayState};
use crate::settings::{DisplayMode, FpsMeter, GameSettings, GraphicsQuality, GraphicsSettings};
use crate::theme::{self, ButtonSize, ButtonVariant, CommandButton};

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

/// Frame of every dialog and menu panel; its content goes in [`crate::skin::surface`].
pub(crate) fn modal_frame() -> egui::Frame {
    egui::Frame::new()
        .fill(theme::BG_CHROME)
        .corner_radius(CornerRadius::same(theme::RADIUS_LG))
        .shadow(modal_shadow())
}

/// Title bar of every dialog. Returns true when the close button is pressed;
/// dialogs that need an answer pass no `close_tooltip` and get no button.
pub(crate) fn modal_header(
    ui: &mut egui::Ui,
    width: f32,
    title: &str,
    caption: &str,
    close_tooltip: Option<&str>,
) -> bool {
    let mut close = false;
    let header = egui::Frame::new()
        .inner_margin(egui::Margin {
            left: 20,
            right: 16,
            top: 16,
            bottom: 14,
        })
        .show(ui, |ui| {
            ui.set_width(width - 36.0);
            ui.horizontal(|ui| {
                let reserve = if close_tooltip.is_some() { 40.0 } else { 0.0 };
                ui.vertical(|ui| {
                    ui.set_max_width(ui.available_width() - reserve);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(title)
                                .font(theme::font_title(ui.ctx(), 22.0))
                                .color(theme::TEXT_PRIMARY),
                        )
                        .wrap(),
                    );
                    if !caption.is_empty() {
                        ui.add(
                            egui::Label::new(
                                egui::RichText::new(caption)
                                    .size(12.0)
                                    .color(theme::TEXT_MUTED),
                            )
                            .truncate(),
                        );
                    }
                });
                if let Some(tooltip) = close_tooltip {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                        close = theme::icon_button(
                            ui,
                            Icon::Close,
                            ButtonVariant::Ghost,
                            ButtonSize::Medium,
                            Some(tooltip),
                        )
                        .clicked();
                    });
                }
            });
        })
        .response
        .rect;
    ui.painter().hline(
        header.x_range(),
        header.bottom() - 0.5,
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );
    close
}

/// Action bar at the bottom of a dialog.
pub(crate) fn modal_footer(
    ui: &mut egui::Ui,
    width: f32,
    add_contents: impl FnOnce(&mut egui::Ui),
) {
    let footer = egui::Frame::new()
        .fill(theme::DRAWER_FOOTER_BG)
        .corner_radius(CornerRadius {
            nw: 0,
            ne: 0,
            sw: theme::RADIUS_LG,
            se: theme::RADIUS_LG,
        })
        .inner_margin(egui::Margin::symmetric(20, 12))
        .show(ui, |ui| {
            ui.set_width(width - 40.0);
            add_contents(ui);
        })
        .response
        .rect;
    ui.painter().hline(
        footer.x_range(),
        footer.top() + 0.5,
        Stroke::new(1.0, theme::BORDER_SUBTLE),
    );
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

fn badge(ui: &mut egui::Ui, text: &str) {
    theme::tag_frame().show(ui, |ui| {
        ui.label(
            egui::RichText::new(text)
                .size(12.0)
                .color(theme::TEXT_SECONDARY),
        );
    });
}

/// Left text column of a settings card constrained to `width`, so wrapped
/// descriptions never starve the right-hand control.
/// One line of the settings: name and hint on the left, control on the right.
fn setting_row(ui: &mut egui::Ui, title: &str, hint: &str, control: impl FnOnce(&mut egui::Ui)) {
    theme::row().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    egui::RichText::new(title)
                        .size(14.0)
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(hint)
                        .size(12.0)
                        .color(theme::TEXT_MUTED),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), control);
        });
    });
}

fn divider(ui: &mut egui::Ui, vertical_pad: f32) {
    ui.add_space(vertical_pad);
    let (rect, _) =
        ui.allocate_exact_size(egui::vec2(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rect, 0.0, theme::BORDER_SUBTLE);
    ui.add_space(vertical_pad);
}

/// Inline "are you sure" of every dialog and menu.
pub(crate) fn confirm_box(
    ui: &mut egui::Ui,
    accent: Color32,
    message: &str,
    confirm_label: &str,
    sfx: &mut SfxRequests,
    cancel: &mut bool,
) -> bool {
    let mut confirmed = false;
    theme::notice(accent).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(
            egui::Label::new(
                egui::RichText::new(message)
                    .size(13.0)
                    .color(theme::TEXT_PRIMARY),
            )
            .wrap(),
        );
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if theme::button(ui, confirm_label, ButtonVariant::Danger, ButtonSize::Medium).clicked()
            {
                sfx.play(SfxKind::UiClick);
                confirmed = true;
            }
            if theme::button(ui, "Annulla", ButtonVariant::Ghost, ButtonSize::Medium).clicked() {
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                let role = if info.role_government {
                    "al governo"
                } else {
                    "all'opposizione"
                };
                modal_header(
                    ui,
                    width,
                    "In pausa",
                    &format!("{} {role} · {}", info.nation_name, info.date_str),
                    None,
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
                        if CommandButton::new("Riprendi", ButtonVariant::Primary)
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
                        if CommandButton::new("Salva o carica", ButtonVariant::Secondary)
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
                            .icon(Icon::Sliders)
                            .hint("Audio e grafica")
                            .show(ui)
                            .clicked()
                        {
                            sfx.play(SfxKind::UiClick);
                            confirm = PauseConfirm::None;
                            outcome = PauseOutcome::OpenSettings;
                        }
                        if CommandButton::new("Comandi", ButtonVariant::Secondary)
                            .icon(Icon::Keyboard)
                            .hint("Tasti e mappa")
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
                                "Tornare al menu? I progressi non salvati andranno persi.",
                                "Torna al menu",
                                sfx,
                                &mut cancel,
                            ) {
                                outcome = PauseOutcome::ReturnToMenu;
                            }
                            if cancel {
                                confirm = PauseConfirm::None;
                            }
                        } else if CommandButton::new("Torna al menu", ButtonVariant::Secondary)
                            .icon(Icon::Home)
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
                                "Uscire da GeoNexus 2026? I progressi non salvati andranno persi.",
                                "Esci",
                                sfx,
                                &mut cancel,
                            ) {
                                outcome = PauseOutcome::Quit;
                            }
                            if cancel {
                                confirm = PauseConfirm::None;
                            }
                        } else if CommandButton::new("Esci dal gioco", ButtonVariant::Danger)
                            .icon(Icon::Power)
                            .show(ui)
                            .clicked()
                        {
                            sfx.play(SfxKind::UiClick);
                            confirm = PauseConfirm::Quit;
                        }
                    });
            }),
        );
    overlay.pause_confirm = confirm;
    outcome
}

// ---------------------------------------------------------------------------
// Settings & Controls
// ---------------------------------------------------------------------------

const DISPLAY_MODES: [(DisplayMode, &str, &str, &str); 3] = [
    (
        DisplayMode::Fullscreen,
        "Schermo intero",
        "Predefinita",
        "Occupa tutto il monitor a schermo intero per la massima immersione.",
    ),
    (
        DisplayMode::Borderless,
        "Senza bordi",
        "Alt+Tab rapido",
        "Copre lo schermo e lascia passare subito ad altre app.",
    ),
    (
        DisplayMode::Windowed,
        "In finestra",
        "Ridimensionabile",
        "Finestra desktop ridimensionabile con barra di controllo in alto.",
    ),
];

const QUALITIES: [(GraphicsQuality, &str, &str, &str); 3] = [
    (
        GraphicsQuality::High,
        "Alta",
        "Massimo dettaglio",
        "Rilievi, vignettatura e confini vettoriali nitidi ad alta definizione.",
    ),
    (
        GraphicsQuality::Balanced,
        "Bilanciata",
        "Consigliata",
        "Ottimo equilibrio tra nitidezza cartografica e fluidità (Scala risoluzione fino a 1.25x).",
    ),
    (
        GraphicsQuality::Performance,
        "Prestazioni",
        "Priorità agli FPS",
        "Priorità assoluta al frame rate: Scala risoluzione 1x, effetti decorativi disattivati.",
    ),
];

const MAP_CONTROLS: [(&[&str], &str, &str); 6] = [
    (
        &["Trascina Sx"],
        "Sposta o ruota",
        "Trascina con il tasto sinistro del mouse per esplorare il mondo.",
    ),
    (
        &["Rotella"],
        "Zoom sul cursore",
        "Avvicina o allontana la visuale mantenendo il punto sotto il cursore.",
    ),
    (
        &["Doppio Clic"],
        "Zoom rapido",
        "Centra e ingrandisce rapidamente sull’area selezionata.",
    ),
    (
        &["W", "A", "S", "D"],
        "Scorri la mappa",
        "Scorrimento fluido della mappa (funziona anche con le Frecce).",
    ),
    (
        &["Frecce"],
        "Scorri la mappa",
        "Alternativa a WASD per spostare la camera sulla mappa.",
    ),
    (
        &["Clic Nazione"],
        "Apri la scheda",
        "Apre la scheda diplomatica estera o il pannello della tua nazione.",
    ),
];

const SIM_CONTROLS: [(&[&str], &str, &str); 5] = [
    (
        &["Spazio"],
        "Pausa o riprendi",
        "Ferma o riavvia istantaneamente lo scorrimento dei giorni.",
    ),
    (
        &["0", "1", "2", "3", "4"],
        "Velocità 0.5x – 8x",
        "Imposta la velocità della simulazione (0=0.5x, 1=1x, 2=2x, 3=4x, 4=8x).",
    ),
    (
        &["Esc"],
        "Chiudi o menu di pausa",
        "Chiude le finestre aperte oppure apre/chiude il Menu di Pausa.",
    ),
    (
        &["F11", "Alt+Invio"],
        "Schermo intero o finestra",
        "Alterna rapidamente tra modalità Schermo Intero e In Finestra.",
    ),
    (
        &["Alt+1…9"],
        "Apri un pannello",
        "1 Stato, 2 Governo, 3 Economia, 4 Energia, 5 Politica, 6 Mondo, 7 Guerra, 8 Intelligence, 9 Notizie.",
    ),
];

const TEST_NOTICE_DEFAULT: &str = "Prova il volume con un suono di esempio.";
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(
            ctx,
            crate::skin::surface(egui::Margin::ZERO, |ui| {
                ui.set_width(width);
                if modal_header(
                    ui,
                    width,
                    "Impostazioni",
                    "",
                    Some("Chiudi le impostazioni (Esc)"),
                ) {
                    sfx.play(SfxKind::UiClick);
                    close = true;
                }
                egui::Frame::new()
                    .inner_margin(egui::Margin {
                        left: 20,
                        right: 20,
                        top: 8,
                        bottom: 0,
                    })
                    .show(ui, |ui| {
                        ui.set_width(width - 40.0);
                        let labels = SettingsTab::ALL.map(|candidate| candidate.label());
                        let active = SettingsTab::ALL
                            .iter()
                            .position(|candidate| *candidate == tab)
                            .unwrap_or(0);
                        if let Some(index) = theme::tab_bar(ui, &labels, active) {
                            sfx.play(SfxKind::UiClick);
                            tab = SettingsTab::ALL[index];
                        }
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
                                SettingsTab::Audio => draw_audio_tab(
                                    ui,
                                    settings,
                                    sfx,
                                    &mut notice,
                                    &mut notice_timer,
                                ),
                                SettingsTab::Graphics => draw_graphics_tab(ui, settings, sfx),
                                SettingsTab::Controls => draw_controls_tab(ui),
                                SettingsTab::Credits => crate::credits::draw_credits_tab(ui),
                            });
                    });

                // Footer (`.modal-footer`, inline layout.css override bg rgba(13,17,22,0.94))
                modal_footer(ui, width, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 10.0;
                        let reset_label = if reset_armed {
                            "Conferma ripristino"
                        } else {
                            "Ripristina predefiniti"
                        };
                        let reset_variant = if reset_armed {
                            ButtonVariant::Danger
                        } else {
                            ButtonVariant::Secondary
                        };
                        let reset =
                            theme::button(ui, reset_label, reset_variant, ButtonSize::Medium);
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
            }),
        );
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
    setting_row(ui, "Muto", "Silenzia musica ed effetti", |ui| {
        if theme::switch(ui, muted).clicked() {
            settings.audio.muted = !muted;
            if muted {
                sfx.play_delayed(SfxKind::UiClick, 0.02);
            }
        }
    });
    // Volume sliders (still enabled while muted, faded to 0.52 like web).
    ui.scope(|ui| {
        ui.set_opacity(if settings.audio.muted { 0.52 } else { 1.0 });
        volume_slider(
            ui,
            "Volume generale",
            "Regola insieme musica ed effetti",
            &mut settings.audio.master_volume,
        );
        volume_slider(
            ui,
            "Musica",
            "Sottofondo da sala operativa",
            &mut settings.audio.music_volume,
        );
        volume_slider(
            ui,
            "Effetti",
            "Clic, selezione delle nazioni, pausa e avvisi di crisi",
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
            ui.add(egui::Label::new(egui::RichText::new(text).size(12.0).color(color)).wrap());
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if theme::button_with_icon_sized(
                ui,
                "Prova suono",
                Icon::Volume,
                ButtonVariant::Secondary,
                ButtonSize::Medium,
                egui::vec2(btn_w, 32.0),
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
    setting_row(ui, label, hint, |ui| {
        ui.allocate_ui_with_layout(
            egui::vec2(40.0, 20.0),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_min_width(40.0);
                ui.label(
                    egui::RichText::new(format!("{pct}%"))
                        .size(13.0)
                        .color(theme::TEXT_PRIMARY),
                );
            },
        );
        ui.spacing_mut().slider_width = 240.0;
        if ui
            .add(egui::Slider::new(&mut pct, 0..=100).show_value(false))
            .changed()
        {
            *volume = (pct as f32 / 100.0).clamp(0.0, 1.0);
        }
    });
}

/// Option with a wrapped description (display modes, map quality).
fn option_card(
    ui: &mut egui::Ui,
    width: f32,
    active: bool,
    label: &str,
    tag: &str,
    desc: &str,
) -> bool {
    let regular = |size: f32| theme::font_ui_regular(ui.ctx(), size);
    let painter = ui.painter();
    let wrap = (width - 24.0).max(40.0);
    let label = painter.layout_no_wrap(label.to_string(), regular(14.0), theme::TEXT_PRIMARY);
    let tag = painter.layout_no_wrap(tag.to_string(), regular(12.0), theme::TEXT_MUTED);
    let desc = painter.layout(desc.to_string(), regular(12.0), theme::TEXT_SECONDARY, wrap);
    // Four lines of description, so the three options of a row stay level.
    let height = 56.0 + desc.size().y.max(60.0) + 12.0;
    let (rect, response) = theme::choice_tile(ui, egui::vec2(width, height), active);
    let origin = rect.left_top() + egui::vec2(12.0, 10.0);
    let painter = ui.painter();
    for (offset, galley) in [(0.0, label), (20.0, tag), (44.0, desc)] {
        painter.galley(
            origin + egui::vec2(0.0, offset),
            galley,
            theme::TEXT_PRIMARY,
        );
    }
    response.clicked()
}

fn draw_graphics_tab(ui: &mut egui::Ui, settings: &mut GameSettings, sfx: &mut SfxRequests) {
    let graphics: &mut GraphicsSettings = &mut settings.graphics;
    ui.spacing_mut().item_spacing.y = 10.0;
    // Display mode
    theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    egui::RichText::new("Modalità schermo")
                        .size(14.0)
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Scegli come visualizzare il gioco all’avvio e durante la partita.",
                    )
                    .size(12.0)
                    .color(MUTED_TEXT),
                );
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                badge(ui, "F11 / Alt+Invio");
            });
        });
        ui.add_space(10.0);
        three_cards(ui, |ui, index, width| {
            let (mode, label, tag, desc) = DISPLAY_MODES[index];
            if option_card(ui, width, graphics.display_mode == mode, label, tag, desc) {
                sfx.play(SfxKind::UiClick);
                graphics.display_mode = mode;
            }
        });
    });
    // Quality
    theme::section().show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                ui.label(
                    egui::RichText::new("Qualità mappa")
                        .size(14.0)
                        .color(theme::TEXT_PRIMARY),
                );
                ui.label(
                    egui::RichText::new(
                        "Bilancia fedeltà visiva e fluidità durante scorrimento e zoom.",
                    )
                    .size(12.0)
                    .color(MUTED_TEXT),
                );
            });
        });
        ui.add_space(10.0);
        three_cards(ui, |ui, index, width| {
            let (quality, label, tag, desc) = QUALITIES[index];
            if option_card(ui, width, graphics.quality == quality, label, tag, desc) {
                sfx.play(SfxKind::UiClick);
                graphics.quality = quality;
            }
        });
    });
    setting_row(
        ui,
        "Risoluzione",
        "Più FPS limita la densità dei pixel sui monitor ad alta risoluzione",
        |ui| {
            // Right-to-left: the last option comes first.
            for (label, capped) in [("Automatica", false), ("Più FPS", true)] {
                if theme::segmented_button(ui, label, graphics.cap_dpr == capped, true).clicked() {
                    sfx.play(SfxKind::UiClick);
                    graphics.cap_dpr = capped;
                }
            }
        },
    );
    setting_row(
        ui,
        "Luminosità mappa",
        "Schiarisce o scurisce mappa e globo, senza toccare l’interfaccia",
        |ui| {
            // Right-to-left: the brightest option appears on the right.
            for (label, stops) in [("Chiara", 0.35_f32), ("Normale", 0.0), ("Scura", -0.35)] {
                let active = (graphics.brightness - stops).abs() < 0.1;
                if theme::segmented_button(ui, label, active, true).clicked() {
                    sfx.play(SfxKind::UiClick);
                    graphics.brightness = stops;
                }
            }
        },
    );
    setting_row(
        ui,
        "Bagliore (bloom)",
        "Alone attorno a esplosioni, missili e segnali luminosi",
        |ui| {
            if theme::switch(ui, graphics.bloom).clicked() {
                sfx.play(SfxKind::UiClick);
                graphics.bloom = !graphics.bloom;
            }
        },
    );
    setting_row(
        ui,
        "Animazioni ridotte",
        "Ferma le rotte diplomatiche e gli indicatori pulsanti",
        |ui| {
            if theme::switch(ui, graphics.reduced_animations).clicked() {
                sfx.play(SfxKind::UiClick);
                graphics.reduced_animations = !graphics.reduced_animations;
            }
        },
    );
    setting_row(
        ui,
        "Contatore FPS",
        "Mostra i fotogrammi al secondo in alto",
        |ui| {
            if theme::switch(ui, graphics.show_fps).clicked() {
                sfx.play(SfxKind::UiClick);
                graphics.show_fps = !graphics.show_fps;
            }
        },
    );
    setting_row(
        ui,
        "Scala interfaccia",
        "Ridimensiona pannelli, pulsanti e testi su monitor grandi o piccoli",
        |ui| {
            // Right-to-left: highest scale appears on the right.
            for (label, scale) in [
                ("130%", 1.30_f32),
                ("115%", 1.15),
                ("100%", 1.0),
                ("90%", 0.90),
            ] {
                let active = (graphics.ui_scale - scale).abs() < 0.03;
                if theme::segmented_button(ui, label, active, true).clicked() {
                    sfx.play(SfxKind::UiClick);
                    graphics.ui_scale = scale;
                }
            }
        },
    );
    setting_row(
        ui,
        "Palette per daltonici",
        "Usa contrasti blu/ambra/arancio distinguibili senza rosso-verde",
        |ui| {
            if theme::switch(ui, graphics.colorblind_mode).clicked() {
                sfx.play(SfxKind::UiClick);
                graphics.colorblind_mode = !graphics.colorblind_mode;
            }
        },
    );
    setting_row(
        ui,
        "Monitor",
        "Scegli lo schermo usato in modalità a schermo intero o senza bordi",
        |ui| {
            // Right-to-left.
            for (label, idx) in [
                ("Monitor 2", Some(1usize)),
                ("Monitor 1", Some(0)),
                ("Principale", None),
            ] {
                if theme::segmented_button(ui, label, graphics.monitor_index == idx, true).clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    graphics.monitor_index = idx;
                }
            }
        },
    );
    setting_row(
        ui,
        crate::i18n::tr(settings.language, crate::i18n::TextKey::LanguageLabel),
        crate::i18n::tr(settings.language, crate::i18n::TextKey::LanguageHint),
        |ui| {
            for lang in crate::i18n::Lang::ALL.into_iter().rev() {
                if theme::segmented_button(ui, lang.label(), settings.language == lang, true)
                    .clicked()
                {
                    sfx.play(SfxKind::UiClick);
                    settings.language = lang;
                }
            }
        },
    );
    setting_row(
        ui,
        crate::i18n::tr(settings.language, crate::i18n::TextKey::AutoSaveLabel),
        crate::i18n::tr(settings.language, crate::i18n::TextKey::AutoSaveHint),
        |ui| {
            if theme::switch(ui, settings.auto_save).clicked() {
                sfx.play(SfxKind::UiClick);
                settings.auto_save = !settings.auto_save;
            }
        },
    );
    setting_row(
        ui,
        "Consiglio mensile e rapporto trimestrale",
        "Si aprono da soli. Se spento, il Consiglio resta nella scheda Stato",
        |ui| {
            if theme::switch(ui, settings.show_quarterly_briefing).clicked() {
                sfx.play(SfxKind::UiClick);
                settings.show_quarterly_briefing = !settings.show_quarterly_briefing;
            }
        },
    );
    setting_row(
        ui,
        "Guida iniziale su nuove partite",
        "Mostra lo scopo dello scenario, i rischi e le azioni base a inizio mandato",
        |ui| {
            if theme::switch(ui, settings.show_tutorial_on_new_game).clicked() {
                sfx.play(SfxKind::UiClick);
                settings.show_tutorial_on_new_game = !settings.show_tutorial_on_new_game;
            }
        },
    );
    setting_row(
        ui,
        "Edizione straordinaria",
        "Stacco a schermo intero per guerre, rivolte, attentati, default e cadute",
        |ui| {
            if theme::switch(ui, settings.show_breaking_news).clicked() {
                sfx.play(SfxKind::UiClick);
                settings.show_breaking_news = !settings.show_breaking_news;
            }
        },
    );
}

fn three_cards(ui: &mut egui::Ui, mut draw: impl FnMut(&mut egui::Ui, usize, f32)) {
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        let width = ((ui.available_width() - 16.0) / 3.0).max(80.0);
        for index in 0..3 {
            draw(ui, index, width);
        }
    });
}

fn draw_controls_tab(ui: &mut egui::Ui) {
    theme::section_title(ui, "Mappa e globo");
    controls_grid(ui, &MAP_CONTROLS);
    ui.add_space(14.0);
    theme::section_title(ui, "Simulazione e pannelli");
    controls_grid(ui, &SIM_CONTROLS);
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
        theme::font_ui_regular(ui.ctx(), 12.0),
        Color32::from_rgb(158, 168, 179),
        (width - 24.0).max(60.0),
    );
    let kbd_font = FontId::monospace(11.0);
    let kbd_color = theme::TEXT_PRIMARY;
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
        theme::font_ui_regular(ui.ctx(), 13.0),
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
            theme::BUTTON_BG,
            Stroke::new(1.0, theme::BORDER_MEDIUM),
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

/// Room for the widest button group of a save row (Carica, Annulla, Elimina).
const SLOT_BUTTONS_WIDTH: f32 = 224.0;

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
    let conflict = overlay.slot_conflict(&overlay.save_slot_name);
    let UiOverlayState {
        save_slot_name,
        save_overwrite_confirm,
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
        .frame(modal_frame())
        .min_width(width)
        .max_width(width)
        .show(ctx, crate::skin::surface(egui::Margin::ZERO, |ui| {
            ui.set_width(width);
            if modal_header(ui, width, "Salvataggi", saves_dir_label, Some("Chiudi (Esc)")) {
                outcome = SaveOutcome::Close;
            }
            egui::Frame::new()
                .inner_margin(egui::Margin::symmetric(20, 16))
                .show(ui, |ui| {
                    ui.set_width(width - 40.0);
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
                                "Salva",
                                Icon::Save,
                                ButtonVariant::Primary,
                                ButtonSize::Medium,
                                egui::vec2(save_btn_w, 34.0),
                                can_save,
                            )
                            .clicked()
                                && can_save
                            {
                                if conflict.is_some() {
                                    *save_overwrite_confirm = Some(save_slot_name.clone());
                                } else {
                                    outcome =
                                        SaveOutcome::Save(save_slot_name.trim().to_string());
                                }
                            }
                        });
                        // Typing another name withdraws the request.
                        let armed = save_overwrite_confirm.as_ref() == Some(&*save_slot_name);
                        if let Some(lost) = conflict.as_ref().filter(|_| armed) {
                            ui.add_space(8.0);
                            ui.add(
                                egui::Label::new(
                                    egui::RichText::new(format!(
                                        "Questo nome è già di un’altra partita: {lost}. Se la sostituisci, va persa."
                                    ))
                                    .size(13.0)
                                    .color(theme::ACCENT_AMBER),
                                )
                                .wrap(),
                            );
                            ui.add_space(6.0);
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 8.0;
                                if theme::button_enabled(
                                    ui,
                                    "Sostituisci",
                                    ButtonVariant::Danger,
                                    ButtonSize::Small,
                                    true,
                                )
                                .clicked()
                                {
                                    outcome =
                                        SaveOutcome::Save(save_slot_name.trim().to_string());
                                    *save_overwrite_confirm = None;
                                }
                                if theme::button_enabled(
                                    ui,
                                    "Annulla",
                                    ButtonVariant::Ghost,
                                    ButtonSize::Small,
                                    true,
                                )
                                .clicked()
                                {
                                    *save_overwrite_confirm = None;
                                }
                            });
                        }
                        ui.add_space(14.0);
                    }
                    theme::section_title(ui, format!("Partite salvate ({})", save_slots.len()));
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
                                            .size(13.0)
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
                                theme::row().show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.spacing_mut().item_spacing.x = 7.0;
                                            if let Some(iso) = slot.meta.nation_iso.as_deref() {
                                                crate::flags::draw_flag(ui, iso, 16.0);
                                            }
                                            ui.vertical(|ui| {
                                                // Wrap the text clear of the buttons on the right.
                                                ui.set_max_width(
                                                    ui.available_width() - SLOT_BUTTONS_WIDTH,
                                                );
                                                ui.label(
                                                    egui::RichText::new(format!(
                                                        "{} · {}",
                                                        slot.slot, nation_name
                                                    ))
                                                    .size(13.0)
                                                    .color(theme::TEXT_PRIMARY),
                                                );
                                                ui.label(
                                                    egui::RichText::new(meta_line)
                                                        .size(12.0)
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
                                                        ButtonVariant::Secondary,
                                                        ButtonSize::Small,
                                                        egui::vec2(76.0, 28.0),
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
                                theme::notice(theme::ACCENT_CRIMSON).show(ui, |ui| {
                                        ui.set_width(ui.available_width());
                                        ui.label(
                                            egui::RichText::new(format!(
                                                "File danneggiati o incompatibili ({})",
                                                invalid_save_slots.len()
                                            ))
                                            .size(12.0)
                                            .color(Color32::from_rgb(251, 113, 133)),
                                        );
                                        for diag in invalid_save_slots.iter() {
                                            ui.horizontal(|ui| {
                                                ui.vertical(|ui| {
                                                    ui.label(
                                                        egui::RichText::new(&diag.file_name)
                                                            .size(12.0)
                                                            .color(theme::TEXT_PRIMARY),
                                                    );
                                                    ui.add(
                                                        egui::Label::new(
                                                            egui::RichText::new(&diag.error)
                                                                .size(12.0)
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
                    theme::section_title_with(ui, "Importa un backup", format!("{} in saves/backups", backup_files.len()));
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 6.0;
                        let import_btn_w = 104.0;
                        let input_w = (ui.available_width() - import_btn_w - 6.0).max(80.0);
                        theme::text_input(
                            ui,
                            "import-backup-path",
                            import_backup_input,
                            "Nome file in saves/backups/ o percorso .json",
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
                                .size(12.0)
                                .color(if *save_notice_is_error {
                                    Color32::from_rgb(251, 113, 133)
                                } else {
                                    theme::ACCENT_EMERALD
                                }),
                        );
                    }
                });
            if in_game {
                modal_footer(ui, width, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 8.0;
                            if theme::button_sized_surface(
                                ui,
                                "Torna al menu",
                                ButtonVariant::Danger,
                                ButtonSize::Medium,
                                egui::vec2(190.0, 32.0),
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
                                        "Continua",
                                        ButtonVariant::Secondary,
                                        ButtonSize::Medium,
                                        egui::vec2(130.0, 32.0),
                                        true,
                                    )
                                    .clicked()
                                    {
                                        outcome = SaveOutcome::Close;
                                    }
                                },
                            );
                        });
                });
            }
        }));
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
            theme::popover_frame()
                .inner_margin(egui::Margin::symmetric(8, 4))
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
                                .size(12.0)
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
        assert_eq!(MAP_CONTROLS[0].1, "Sposta o ruota");
        assert_eq!(MAP_CONTROLS[3].0, &["W", "A", "S", "D"]);
        assert_eq!(MAP_CONTROLS[5].1, "Apri la scheda");
        assert_eq!(SIM_CONTROLS[0].1, "Pausa o riprendi");
        assert_eq!(SIM_CONTROLS[1].1, "Velocità 0.5x – 8x");
        assert_eq!(SIM_CONTROLS[2].1, "Chiudi o menu di pausa");
        assert_eq!(SIM_CONTROLS[3].0, &["F11", "Alt+Invio"]);
        // Native extension row documents the Alt+1..9 tab hotkeys.
        assert_eq!(SIM_CONTROLS[4].0, &["Alt+1…9"]);
    }

    #[test]
    fn save_row_text_stays_clear_of_its_buttons() {
        let ctx = egui::Context::default();
        crate::theme::apply_theme(&ctx);
        let mut overlay = UiOverlayState {
            save_slots: vec![crate::save::SaveSlotMeta {
                slot: "italia_opposizione_2028".into(),
                saved_at: "2026-12-30T17:45:10Z".into(),
                meta: crate::save::SaveMeta {
                    nation_iso: Some("380".into()),
                    nation_name: "Italia".into(),
                    date_str: "30 settembre 2028".into(),
                    gdp_b: 2_345.6,
                    role: "opposition".into(),
                    ..Default::default()
                },
            }],
            ..Default::default()
        };
        for armed in [false, true] {
            overlay.save_delete_confirm = armed.then(|| "italia_opposizione_2028".into());
            let mut texts = Vec::new();
            // First pass sizes the window, the second is the visible one.
            for _ in 0..2 {
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(1600.0, 900.0),
                        )),
                        ..Default::default()
                    },
                    |ui| {
                        draw_save_load_modal(ui.ctx(), &mut overlay, true, "saves");
                    },
                );
                texts = output
                    .shapes
                    .iter()
                    .filter_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) => Some((
                            text.galley.text().to_string(),
                            text.galley.rect.translate(text.pos.to_vec2()),
                        )),
                        _ => None,
                    })
                    .collect();
                output.textures_delta.clear();
            }
            let find = |needle: &str| {
                texts
                    .iter()
                    .find(|(text, _)| text.contains(needle))
                    .unwrap_or_else(|| panic!("missing {needle}: {texts:?}"))
                    .1
            };
            let (date, load) = (find("Salvato"), find("Carica"));
            assert!(
                date.right() < load.left() - 8.0,
                "armed {armed}: {date:?} vs {load:?}"
            );
        }
    }

    #[test]
    fn saving_over_another_game_takes_a_second_click() {
        let ctx = egui::Context::default();
        crate::theme::apply_theme(&ctx);
        let mut overlay = UiOverlayState {
            save_slot_name: "partita_1bcd".into(),
            save_slots: vec![crate::save::SaveSlotMeta {
                slot: "partita_1bcd".into(),
                saved_at: String::new(),
                meta: crate::save::SaveMeta {
                    nation_name: "Italia".into(),
                    date_str: "25 febbraio 2028".into(),
                    ..Default::default()
                },
            }],
            ..Default::default()
        };
        // One frame with these events: outcome and centre of each text drawn.
        let frame = |overlay: &mut UiOverlayState, events: Vec<egui::Event>| {
            let mut outcome = SaveOutcome::None;
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(1600.0, 900.0),
                    )),
                    events,
                    ..Default::default()
                },
                |ui| outcome = draw_save_load_modal(ui.ctx(), overlay, true, "saves"),
            );
            output.textures_delta.clear();
            let texts: Vec<(String, egui::Pos2)> = output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) => Some((
                        text.galley.text().to_string(),
                        text.galley.rect.translate(text.pos.to_vec2()).center(),
                    )),
                    _ => None,
                })
                .collect();
            (outcome, texts)
        };
        let click = |overlay: &mut UiOverlayState, label: &str| {
            frame(overlay, vec![]);
            let (_, texts) = frame(overlay, vec![]);
            let pos = texts
                .iter()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| panic!("missing {label}: {texts:?}"))
                .1;
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            };
            frame(overlay, vec![egui::Event::PointerMoved(pos)]);
            frame(overlay, vec![button(true)]);
            frame(overlay, vec![button(false)]).0
        };
        let save = SaveOutcome::Save("partita_1bcd".into());

        assert_eq!(click(&mut overlay, "Salva"), SaveOutcome::None);
        frame(&mut overlay, vec![]);
        let (_, texts) = frame(&mut overlay, vec![]);
        assert!(
            texts
                .iter()
                .any(|(text, _)| text.contains("Italia, 25 febbraio 2028")),
            "{texts:?}"
        );
        assert_eq!(click(&mut overlay, "Sostituisci"), save);

        // The same game goes back to its own slot with one click.
        overlay.claim_slot("partita_1bcd");
        assert_eq!(click(&mut overlay, "Salva"), save);
    }

    #[test]
    fn display_and_quality_options_match_web_labels() {
        assert_eq!(DISPLAY_MODES[0].1, "Schermo intero");
        assert_eq!(DISPLAY_MODES[1].1, "Senza bordi");
        assert_eq!(DISPLAY_MODES[2].1, "In finestra");
        assert_eq!(QUALITIES[0].1, "Alta");
        assert_eq!(QUALITIES[1].1, "Bilanciata");
        assert_eq!(QUALITIES[2].1, "Prestazioni");
    }
}
