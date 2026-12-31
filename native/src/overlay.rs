//! Overlay / modal state (Pause, Settings, Save/Load) and pure keyboard
//! shortcut mappings shared by the UI and game systems.

use bevy::prelude::*;

use crate::audio::{SfxKind, SfxRequests};
use crate::game::{ClockSpeed, GameSpeed};
use crate::picking::NationFocus;
use crate::save::{
    backup_dir, free_slot_name, list_backup_files, same_slot, sanitize_slot, save_dir,
    scan_save_slots, sort_save_slots, SaveSlotDiagnostic, SaveSlotMeta,
};
use crate::settings::DisplayMode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Audio,
    Graphics,
    Controls,
    Credits,
}

impl SettingsTab {
    pub const ALL: [Self; 4] = [Self::Audio, Self::Graphics, Self::Controls, Self::Credits];

    pub fn label(self) -> &'static str {
        match self {
            Self::Audio => "Audio",
            Self::Graphics => "Grafica",
            Self::Controls => "Comandi",
            Self::Credits => "Crediti",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PauseConfirm {
    #[default]
    None,
    MainMenu,
    Quit,
}

/// Tabs of the Treaty Negotiator modal (treaties / summits / history).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TreatyNegotiatorTab {
    #[default]
    Treaties,
    Summits,
    History,
}

impl TreatyNegotiatorTab {
    pub const ALL: [Self; 3] = [Self::Treaties, Self::Summits, Self::History];

    pub fn label(self) -> &'static str {
        match self {
            Self::Treaties => "Trattati",
            Self::Summits => "Vertici",
            Self::History => "Storico",
        }
    }
}

#[derive(Resource)]
pub struct UiOverlayState {
    pub pause_open: bool,
    pub settings_open: bool,
    pub settings_tab: SettingsTab,
    pub save_load_open: bool,
    pub pause_confirm: PauseConfirm,
    /// Clock saved when the pause menu was opened; restored on resume.
    pub saved_clock: Option<ClockSpeed>,
    /// Last non-paused speed, so Space resumes to X1/X2/X4/X8 instead of Paused.
    pub pause_last_running_speed: GameSpeed,
    /// `UiTab` drawer visibility (web `activeTab !== null`).
    pub drawer_open: bool,
    pub save_slot_name: String,
    /// Slots that hold the game being played, the last one used at the end:
    /// saving there again needs no confirmation.
    pub own_slots: Vec<String>,
    /// Name typed for a save that would replace another game (two-step confirm).
    pub save_overwrite_confirm: Option<String>,
    pub save_slots: Vec<SaveSlotMeta>,
    /// Corrupted or incompatible `.json` files discovered in `saves/` (#61).
    pub invalid_save_slots: Vec<SaveSlotDiagnostic>,
    /// Exported `.json` backups present in `saves/backups/` (#61).
    pub backup_files: Vec<String>,
    /// Manual path / filename input for backup import in the Save/Load modal.
    pub import_backup_input: String,
    pub save_notice: String,
    pub save_notice_is_error: bool,
    /// Slot armed for deletion in the Save/Load modal (two-step confirm).
    pub save_delete_confirm: Option<String>,
    pub settings_test_notice: Option<String>,
    pub settings_test_notice_timer: f32,
    pub menu_confirm_quit: bool,
    /// The pending quarterly report was opened, past its introduction (#60).
    pub quarterly_opened: bool,
    /// Bilateral treaty negotiator modal (`None` = closed).
    pub treaty_negotiator_iso: Option<String>,
    pub treaty_negotiator_tab: TreatyNegotiatorTab,
}

impl Default for UiOverlayState {
    fn default() -> Self {
        Self {
            pause_open: false,
            settings_open: false,
            settings_tab: SettingsTab::Audio,
            save_load_open: false,
            pause_confirm: PauseConfirm::None,
            saved_clock: None,
            pause_last_running_speed: GameSpeed::X1,
            drawer_open: false,
            save_slot_name: String::new(),
            own_slots: Vec::new(),
            save_overwrite_confirm: None,
            save_slots: Vec::new(),
            invalid_save_slots: Vec::new(),
            backup_files: Vec::new(),
            import_backup_input: String::new(),
            save_notice: String::new(),
            save_notice_is_error: false,
            save_delete_confirm: None,
            settings_test_notice: None,
            settings_test_notice_timer: 0.0,
            menu_confirm_quit: false,
            quarterly_opened: false,
            treaty_negotiator_iso: None,
            treaty_negotiator_tab: TreatyNegotiatorTab::Treaties,
        }
    }
}

impl UiOverlayState {
    pub fn any_modal_open(&self) -> bool {
        self.pause_open
            || self.settings_open
            || self.save_load_open
            || self.treaty_negotiator_iso.is_some()
    }

    pub fn open_treaty_negotiator(&mut self, iso: impl Into<String>, tab: TreatyNegotiatorTab) {
        self.treaty_negotiator_iso = Some(iso.into());
        self.treaty_negotiator_tab = tab;
    }

    pub fn close_treaty_negotiator(&mut self) {
        self.treaty_negotiator_iso = None;
        self.treaty_negotiator_tab = TreatyNegotiatorTab::Treaties;
    }

    pub fn open_pause(
        &mut self,
        clock: &mut ClockSpeed,
        focus: &mut NationFocus,
        sfx: &mut SfxRequests,
    ) {
        if self.pause_open {
            return;
        }
        focus.hovered = None;
        focus.hovered_province = None;
        self.saved_clock = Some(*clock);
        self.pause_confirm = PauseConfirm::None;
        self.pause_open = true;
        clock.set_speed(GameSpeed::Paused);
        sfx.play(SfxKind::Pause);
    }

    pub fn close_pause(&mut self, clock: &mut ClockSpeed, sfx: &mut SfxRequests) {
        self.pause_open = false;
        self.pause_confirm = PauseConfirm::None;
        let was_paused = self
            .saved_clock
            .map(|saved| saved.speed == GameSpeed::Paused)
            .unwrap_or(false);
        if let Some(saved) = self.saved_clock.take() {
            *clock = saved;
        }
        sfx.play(if was_paused {
            SfxKind::Pause
        } else {
            SfxKind::Resume
        });
    }

    pub fn open_settings(&mut self, tab: SettingsTab) {
        self.settings_tab = tab;
        self.settings_open = true;
    }

    pub fn close_settings(&mut self) {
        self.settings_open = false;
        self.settings_test_notice = None;
        self.settings_test_notice_timer = 0.0;
    }

    pub fn open_save_load(&mut self) {
        self.save_load_open = true;
        self.pause_confirm = PauseConfirm::None;
        self.save_notice.clear();
        self.save_notice_is_error = false;
        self.save_delete_confirm = None;
        self.save_overwrite_confirm = None;
        self.refresh_saves();
    }

    /// Same window during a game: proposes the slot of this game or, before its
    /// first save, a free name with nation and date.
    pub fn open_save_load_in_game(&mut self, nation_name: &str, day: u32) {
        self.open_save_load();
        self.propose_slot_name(nation_name, day);
    }

    fn propose_slot_name(&mut self, nation_name: &str, day: u32) {
        self.save_slot_name = self.own_slots.last().cloned().unwrap_or_else(|| {
            free_slot_name(nation_name, day, |name| {
                self.save_slots.iter().any(|s| same_slot(&s.slot, name))
                    || (self.invalid_save_slots.iter()).any(|s| same_slot(&s.slot, name))
            })
        });
    }

    /// The game being played was just written to this slot.
    pub fn claim_slot(&mut self, slot: &str) {
        self.own_slots.retain(|own| !same_slot(own, slot));
        self.own_slots.push(slot.to_string());
    }

    /// The game being played now comes from this slot. The next autosaves would
    /// overwrite an `autosave_N`, and an Explorer copy (`x - Copia`) is written
    /// back under another name: those games still need a slot of their own.
    pub fn slot_loaded(&mut self, slot: &str) {
        self.own_slots.clear();
        if !slot.starts_with("autosave") && sanitize_slot(slot) == slot {
            self.own_slots.push(slot.to_string());
        }
    }

    /// What saving under this name would destroy, when it is not this game.
    pub fn slot_conflict(&self, raw_slot: &str) -> Option<String> {
        let slot = sanitize_slot(raw_slot.trim());
        if self.own_slots.iter().any(|own| same_slot(own, &slot)) {
            return None;
        }
        if let Some(entry) = self.save_slots.iter().find(|s| same_slot(&s.slot, &slot)) {
            let known = |text: &str, fallback: &str| {
                if text.is_empty() { fallback } else { text }.to_string()
            };
            return Some(format!(
                "{}, {}",
                known(&entry.meta.nation_name, "nazione sconosciuta"),
                known(&entry.meta.date_str, "data sconosciuta")
            ));
        }
        self.invalid_save_slots
            .iter()
            .any(|s| same_slot(&s.slot, &slot))
            .then(|| "un salvataggio che questa versione non riesce a leggere".into())
    }

    pub fn close_save_load(&mut self) {
        self.save_load_open = false;
        self.save_delete_confirm = None;
        self.save_overwrite_confirm = None;
    }

    pub fn refresh_saves(&mut self) {
        let report = scan_save_slots(&save_dir());
        self.save_slots = report.valid;
        self.invalid_save_slots = report.invalid;
        self.backup_files = list_backup_files(&backup_dir());
    }

    /// List update after writing one slot, without rereading the others (#104).
    pub fn slot_written(&mut self, meta: SaveSlotMeta) {
        self.slot_removed(&meta.slot);
        self.save_slots.push(meta);
        sort_save_slots(&mut self.save_slots);
    }

    /// List update after deleting one slot or corrupted file (#104). Whatever
    /// is written there later may be another game, e.g. an imported backup.
    pub fn slot_removed(&mut self, slot: &str) {
        self.save_slots
            .retain(|entry| !same_slot(&entry.slot, slot));
        self.invalid_save_slots
            .retain(|entry| !same_slot(&entry.slot, slot));
        self.own_slots.retain(|own| !same_slot(own, slot));
    }

    pub fn close_all_overlays(&mut self) {
        self.pause_open = false;
        self.settings_open = false;
        self.save_load_open = false;
        self.save_delete_confirm = None;
        self.save_overwrite_confirm = None;
        self.pause_confirm = PauseConfirm::None;
        self.saved_clock = None;
        self.settings_test_notice = None;
        self.settings_test_notice_timer = 0.0;
        self.close_treaty_negotiator();
    }

    /// Reset overlay/drawer state when going back to the main menu. The world
    /// and the save files are left untouched (web `handleReturnToMainMenu`).
    pub fn reset_for_main_menu(&mut self) {
        self.close_all_overlays();
        self.drawer_open = false;
        self.menu_confirm_quit = false;
        self.save_notice.clear();
        self.save_notice_is_error = false;
        self.pause_last_running_speed = GameSpeed::X1;
    }

    /// Space / HUD pause button: toggles Paused vs the last running speed.
    pub fn toggle_pause(&mut self, clock: &mut ClockSpeed, sfx: &mut SfxRequests) {
        if clock.speed == GameSpeed::Paused {
            let target = if self.pause_last_running_speed == GameSpeed::Paused {
                GameSpeed::X1
            } else {
                self.pause_last_running_speed
            };
            clock.set_speed(target);
            sfx.play(SfxKind::Resume);
        } else {
            self.pause_last_running_speed = clock.speed;
            clock.set_speed(GameSpeed::Paused);
            sfx.play(SfxKind::Pause);
        }
    }

    /// HUD / keyboard speed selection (never toggles: Paused button uses
    /// `toggle_pause`). While paused, choosing 1x/2x/4x/8x merely preselects
    /// the speed and the clock stays paused (web `setWorld({speed})` parity).
    pub fn select_speed(
        &mut self,
        clock: &mut ClockSpeed,
        speed: GameSpeed,
        sfx: &mut SfxRequests,
    ) {
        if speed == GameSpeed::Paused {
            self.toggle_pause(clock, sfx);
            return;
        }
        self.pause_last_running_speed = speed;
        if clock.speed != GameSpeed::Paused {
            clock.set_speed(speed);
        }
        sfx.play(SfxKind::UiClick);
    }
}

/// Keyboard speed mapping: 0=0.5x, 1=1x, 2=2x, 3=4x, 4=8x (`#136`).
pub fn speed_for_digit(digit: u8) -> Option<GameSpeed> {
    match digit {
        0 => Some(GameSpeed::X0_5),
        1 => Some(GameSpeed::X1),
        2 => Some(GameSpeed::X2),
        3 => Some(GameSpeed::X4),
        4 => Some(GameSpeed::X8),
        _ => None,
    }
}

/// Native extension (web has no tab hotkeys): Alt+1..9 opens rail tabs.
pub fn tab_index_for_alt_digit(digit: u8) -> Option<usize> {
    (1..=9).contains(&digit).then(|| (digit - 1) as usize)
}

/// F11 / Alt+Enter toggle (web `App.tsx:506-522`): fullscreen <-> windowed;
/// borderless goes to fullscreen.
pub fn next_fullscreen_mode(mode: DisplayMode) -> DisplayMode {
    if mode == DisplayMode::Fullscreen {
        DisplayMode::Windowed
    } else {
        DisplayMode::Fullscreen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::save::format_sim_date;

    fn running_x4() -> ClockSpeed {
        ClockSpeed {
            speed: GameSpeed::X4,
            hour: 0,
            carry_secs: 0.12,
        }
    }

    #[test]
    fn slot_updates_touch_one_entry_and_keep_newest_first() {
        let entry = |slot: &str, saved_at: &str| SaveSlotMeta {
            slot: slot.into(),
            saved_at: saved_at.into(),
            meta: Default::default(),
        };
        let names = |overlay: &UiOverlayState| -> Vec<String> {
            overlay.save_slots.iter().map(|s| s.slot.clone()).collect()
        };
        let mut overlay = UiOverlayState::default();
        overlay.slot_written(entry("a", "2026-01-01T00:00:00Z"));
        overlay.slot_written(entry("b", "2026-01-02T00:00:00Z"));
        overlay.invalid_save_slots.push(SaveSlotDiagnostic {
            file_name: "a.json".into(),
            slot: "a".into(),
            error: "rotto".into(),
        });
        assert_eq!(names(&overlay), ["b", "a"]);
        overlay.slot_written(entry("a", "2026-01-03T00:00:00Z"));
        assert_eq!(names(&overlay), ["a", "b"]);
        assert!(overlay.invalid_save_slots.is_empty());
        overlay.slot_removed("a");
        assert_eq!(names(&overlay), ["b"]);
    }

    /// The example of issue #198.
    #[test]
    fn new_game_never_replaces_another_one_without_asking() {
        let write = |nation: &str, day: u32, slot: &str| SaveSlotMeta {
            slot: slot.into(),
            saved_at: String::new(),
            meta: crate::save::SaveMeta {
                nation_name: nation.into(),
                date_str: format_sim_date(day),
                ..Default::default()
            },
        };
        let mut overlay = UiOverlayState::default();

        // Italy, first save: a free name, then one click on the same slot.
        overlay.propose_slot_name("Italia", 0);
        assert_eq!(overlay.save_slot_name, "italia_2026-01-01");
        overlay.slot_written(write("Italia", 786, "partita_1bcd"));
        overlay.claim_slot("partita_1bcd");
        overlay.propose_slot_name("Italia", 786);
        assert_eq!(overlay.save_slot_name, "partita_1bcd");
        assert_eq!(overlay.slot_conflict("partita_1bcd"), None);

        // New game with Ukraine: free name, and the old one asks first.
        overlay.own_slots.clear();
        overlay.propose_slot_name("Ucraina", 182);
        assert_eq!(overlay.save_slot_name, "ucraina_2026-07-02");
        assert_eq!(overlay.slot_conflict("ucraina_2026-07-02"), None);
        assert_eq!(
            overlay.slot_conflict(" partita_1bcd ").as_deref(),
            Some("Italia, 26 Feb 2028")
        );

        // A new game with the same nation on the same day gets a name of its own.
        overlay.slot_written(write("Ucraina", 182, "ucraina_2026-07-02"));
        overlay.propose_slot_name("Ucraina", 182);
        assert_eq!(overlay.save_slot_name, "ucraina_2026-07-02_2");

        // Once confirmed the slot belongs to this game.
        overlay.slot_written(write("Ucraina", 182, "partita_1bcd"));
        overlay.claim_slot("partita_1bcd");
        assert_eq!(overlay.slot_conflict("partita_1bcd"), None);
        // An import over it, or a deletion, ends that.
        overlay.slot_written(write("Italia", 786, "partita_1bcd"));
        assert!(overlay.slot_conflict("partita_1bcd").is_some());
    }

    #[test]
    fn a_loaded_game_owns_its_slot_unless_it_is_an_autosave_or_a_copy() {
        let mut overlay = UiOverlayState::default();
        overlay.slot_loaded("italia");
        overlay.propose_slot_name("Italia", 40);
        assert_eq!(overlay.save_slot_name, "italia");
        for slot in ["autosave_2", "italia - Copia"] {
            overlay.slot_loaded(slot);
            overlay.propose_slot_name("Italia", 40);
            assert_eq!(overlay.save_slot_name, "italia_2026-02-10", "{slot}");
        }
        overlay.invalid_save_slots.push(SaveSlotDiagnostic {
            file_name: "rotto.json".into(),
            slot: "rotto".into(),
            error: "json".into(),
        });
        assert!(overlay.slot_conflict("rotto").is_some());
    }

    #[test]
    fn open_pause_saves_clock_and_close_restores_it() {
        let mut overlay = UiOverlayState::default();
        let mut clock = running_x4();
        let mut focus = NationFocus {
            hovered: Some("840".into()),
            hovered_province: Some("Lazio".into()),
            hovered_province_index: None,
            selected: Some("380".into()),
        };
        let mut sfx = SfxRequests::default();
        overlay.open_pause(&mut clock, &mut focus, &mut sfx);
        assert!(overlay.pause_open);
        assert_eq!(clock.speed, GameSpeed::Paused);
        assert_eq!(focus.hovered, None);
        assert_eq!(focus.hovered_province, None);
        assert_eq!(overlay.saved_clock, Some(running_x4()));
        assert!(matches!(
            sfx.0.as_slice(),
            [crate::audio::SfxRequest::Play(SfxKind::Pause)]
        ));

        // Re-opening is a no-op (web guard showPauseMenuRef).
        let saved = overlay.saved_clock;
        overlay.open_pause(&mut clock, &mut focus, &mut sfx);
        assert_eq!(overlay.saved_clock, saved);
        assert_eq!(sfx.0.len(), 1);

        sfx.0.clear();
        overlay.close_pause(&mut clock, &mut sfx);
        assert!(!overlay.pause_open);
        assert_eq!(clock, running_x4());
        assert!(matches!(
            sfx.0.as_slice(),
            [crate::audio::SfxRequest::Play(SfxKind::Resume)]
        ));
    }

    #[test]
    fn closing_pause_when_previously_paused_stays_paused_and_plays_pause() {
        let mut overlay = UiOverlayState::default();
        let mut clock = ClockSpeed {
            speed: GameSpeed::Paused,
            hour: 0,
            carry_secs: 0.3,
        };
        let mut focus = NationFocus::default();
        let mut sfx = SfxRequests::default();
        overlay.open_pause(&mut clock, &mut focus, &mut sfx);
        sfx.0.clear();
        overlay.close_pause(&mut clock, &mut sfx);
        assert_eq!(clock.speed, GameSpeed::Paused);
        assert_eq!(clock.carry_secs, 0.3);
        assert!(matches!(
            sfx.0.as_slice(),
            [crate::audio::SfxRequest::Play(SfxKind::Pause)]
        ));
    }

    #[test]
    fn space_toggle_resumes_last_running_speed_and_keeps_it_across_restarts() {
        let mut overlay = UiOverlayState::default();
        let mut clock = running_x4();
        let mut sfx = SfxRequests::default();
        overlay.toggle_pause(&mut clock, &mut sfx);
        assert_eq!(clock.speed, GameSpeed::Paused);
        assert_eq!(overlay.pause_last_running_speed, GameSpeed::X4);
        overlay.toggle_pause(&mut clock, &mut sfx);
        assert_eq!(clock.speed, GameSpeed::X4);
        assert_eq!(clock.carry_secs, 0.0);

        // Fresh default resumes at 1x, never at Paused.
        let mut fresh = UiOverlayState::default();
        let mut paused = ClockSpeed::default();
        fresh.toggle_pause(&mut paused, &mut sfx);
        assert_eq!(paused.speed, GameSpeed::X1);

        // Selecting a speed while running changes the clock and remembers it.
        fresh.select_speed(&mut paused, GameSpeed::X8, &mut sfx);
        assert_eq!(paused.speed, GameSpeed::X8);
        assert_eq!(fresh.pause_last_running_speed, GameSpeed::X8);
    }

    #[test]
    fn select_speed_while_paused_preselects_and_toggle_pause_resumes_it() {
        let mut overlay = UiOverlayState::default();
        let mut clock = ClockSpeed {
            speed: GameSpeed::Paused,
            hour: 0,
            carry_secs: 0.25,
        };
        let mut sfx = SfxRequests::default();
        overlay.pause_last_running_speed = GameSpeed::X2;

        overlay.select_speed(&mut clock, GameSpeed::X8, &mut sfx);
        assert_eq!(clock.speed, GameSpeed::Paused);
        assert_eq!(clock.carry_secs, 0.25);
        assert_eq!(overlay.pause_last_running_speed, GameSpeed::X8);
        assert!(matches!(
            sfx.0.as_slice(),
            [crate::audio::SfxRequest::Play(SfxKind::UiClick)]
        ));

        sfx.0.clear();
        overlay.toggle_pause(&mut clock, &mut sfx);
        assert_eq!(clock.speed, GameSpeed::X8);
        assert!(matches!(
            sfx.0.as_slice(),
            [crate::audio::SfxRequest::Play(SfxKind::Resume)]
        ));
    }

    #[test]
    fn digit_mapping_matches_web_speed_table() {
        assert_eq!(speed_for_digit(0), Some(GameSpeed::X0_5));
        assert_eq!(speed_for_digit(1), Some(GameSpeed::X1));
        assert_eq!(speed_for_digit(2), Some(GameSpeed::X2));
        assert_eq!(speed_for_digit(3), Some(GameSpeed::X4));
        assert_eq!(speed_for_digit(4), Some(GameSpeed::X8));
        assert_eq!(speed_for_digit(5), None);
    }

    #[test]
    fn alt_digit_tab_mapping_covers_nine_tabs() {
        assert_eq!(tab_index_for_alt_digit(1), Some(0));
        assert_eq!(tab_index_for_alt_digit(9), Some(8));
        assert_eq!(tab_index_for_alt_digit(0), None);
        assert_eq!(tab_index_for_alt_digit(10), None);
    }

    #[test]
    fn fullscreen_toggle_matches_web() {
        assert_eq!(
            next_fullscreen_mode(DisplayMode::Fullscreen),
            DisplayMode::Windowed
        );
        assert_eq!(
            next_fullscreen_mode(DisplayMode::Windowed),
            DisplayMode::Fullscreen
        );
        assert_eq!(
            next_fullscreen_mode(DisplayMode::Borderless),
            DisplayMode::Fullscreen
        );
    }

    #[test]
    fn settings_and_save_stay_stacked_above_pause() {
        let mut overlay = UiOverlayState::default();
        overlay.open_pause(
            &mut ClockSpeed::default(),
            &mut NationFocus::default(),
            &mut SfxRequests::default(),
        );
        overlay.open_settings(SettingsTab::Controls);
        assert!(overlay.pause_open && overlay.settings_open);
        assert_eq!(overlay.settings_tab, SettingsTab::Controls);
        overlay.close_settings();
        assert!(overlay.pause_open && !overlay.settings_open);
        overlay.save_load_open = true;
        assert!(overlay.pause_open && overlay.save_load_open);
        overlay.reset_for_main_menu();
        assert!(!overlay.pause_open && !overlay.save_load_open && !overlay.settings_open);
    }

    #[test]
    fn treaty_negotiator_is_a_modal_and_resets_with_overlays() {
        let mut overlay = UiOverlayState::default();
        assert!(!overlay.any_modal_open());
        assert_eq!(
            TreatyNegotiatorTab::ALL.map(TreatyNegotiatorTab::label),
            ["Trattati", "Vertici", "Storico"]
        );

        overlay.open_treaty_negotiator("076", TreatyNegotiatorTab::Summits);
        assert!(overlay.any_modal_open());
        assert_eq!(overlay.treaty_negotiator_iso.as_deref(), Some("076"));
        assert_eq!(overlay.treaty_negotiator_tab, TreatyNegotiatorTab::Summits);

        overlay.close_treaty_negotiator();
        assert!(!overlay.any_modal_open());
        assert_eq!(overlay.treaty_negotiator_iso, None);
        assert_eq!(overlay.treaty_negotiator_tab, TreatyNegotiatorTab::Treaties);

        overlay.open_treaty_negotiator("380", TreatyNegotiatorTab::History);
        overlay.close_all_overlays();
        assert_eq!(overlay.treaty_negotiator_iso, None);
        assert_eq!(overlay.treaty_negotiator_tab, TreatyNegotiatorTab::Treaties);
        assert!(!overlay.any_modal_open());

        overlay.open_treaty_negotiator("380", TreatyNegotiatorTab::Summits);
        overlay.reset_for_main_menu();
        assert_eq!(overlay.treaty_negotiator_iso, None);
        assert!(!overlay.any_modal_open());
    }
}
