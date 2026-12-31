//! Lightweight zero-dependency Italian/English localization table (`#91`).
//!
//! Italian (`Lang::It`) is the default and source of truth; English (`Lang::En`)
//! mirrors every key. A unit test checks that no key is empty or missing in
//! either language.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    It,
    En,
}

impl Lang {
    pub const ALL: [Self; 2] = [Self::It, Self::En];

    pub fn label(self) -> &'static str {
        match self {
            Self::It => "Italiano",
            Self::En => "English",
        }
    }
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TextKey {
    AppTitle,
    NewGame,
    LoadGame,
    Settings,
    Controls,
    Credits,
    Quit,
    Resume,
    Pause,
    Save,
    Menu,
    Close,
    TabState,
    TabGovernment,
    TabEconomy,
    TabEnergy,
    TabPolitics,
    TabWorld,
    TabWar,
    TabIntelligence,
    TabNews,
    LanguageLabel,
    LanguageHint,
    AutoSaveLabel,
    AutoSaveHint,
    TutorialTitle,
    TutorialSkip,
    TutorialResume,
    TutorialDone,
}

impl TextKey {
    #[cfg(test)]
    pub const ALL: [Self; 29] = [
        Self::AppTitle,
        Self::NewGame,
        Self::LoadGame,
        Self::Settings,
        Self::Controls,
        Self::Credits,
        Self::Quit,
        Self::Resume,
        Self::Pause,
        Self::Save,
        Self::Menu,
        Self::Close,
        Self::TabState,
        Self::TabGovernment,
        Self::TabEconomy,
        Self::TabEnergy,
        Self::TabPolitics,
        Self::TabWorld,
        Self::TabWar,
        Self::TabIntelligence,
        Self::TabNews,
        Self::LanguageLabel,
        Self::LanguageHint,
        Self::AutoSaveLabel,
        Self::AutoSaveHint,
        Self::TutorialTitle,
        Self::TutorialSkip,
        Self::TutorialResume,
        Self::TutorialDone,
    ];
}

pub fn tr(lang: Lang, key: TextKey) -> &'static str {
    match (lang, key) {
        (Lang::It, TextKey::AppTitle) | (Lang::En, TextKey::AppTitle) => "GeoNexus 2026",
        (Lang::It, TextKey::NewGame) => "Nuova partita",
        (Lang::En, TextKey::NewGame) => "New Game",
        (Lang::It, TextKey::LoadGame) => "Carica partita",
        (Lang::En, TextKey::LoadGame) => "Load Game",
        (Lang::It, TextKey::Settings) => "Impostazioni",
        (Lang::En, TextKey::Settings) => "Settings",
        (Lang::It, TextKey::Controls) => "Comandi",
        (Lang::En, TextKey::Controls) => "Controls",
        (Lang::It, TextKey::Credits) => "Crediti",
        (Lang::En, TextKey::Credits) => "Credits",
        (Lang::It, TextKey::Quit) => "Esci dal gioco",
        (Lang::En, TextKey::Quit) => "Quit Game",
        (Lang::It, TextKey::Resume) => "Riprendi",
        (Lang::En, TextKey::Resume) => "Resume",
        (Lang::It, TextKey::Pause) => "Pausa",
        (Lang::En, TextKey::Pause) => "Pause",
        (Lang::It, TextKey::Save) => "Salva",
        (Lang::En, TextKey::Save) => "Save",
        (Lang::It, TextKey::Menu) => "Menu",
        (Lang::En, TextKey::Menu) => "Menu",
        (Lang::It, TextKey::Close) => "Chiudi",
        (Lang::En, TextKey::Close) => "Close",
        (Lang::It, TextKey::TabState) => "Stato",
        (Lang::En, TextKey::TabState) => "State",
        (Lang::It, TextKey::TabGovernment) => "Governo",
        (Lang::En, TextKey::TabGovernment) => "Government",
        (Lang::It, TextKey::TabEconomy) => "Economia",
        (Lang::En, TextKey::TabEconomy) => "Economy",
        (Lang::It, TextKey::TabEnergy) => "Energia",
        (Lang::En, TextKey::TabEnergy) => "Energy",
        (Lang::It, TextKey::TabPolitics) => "Politica",
        (Lang::En, TextKey::TabPolitics) => "Politics",
        (Lang::It, TextKey::TabWorld) => "Mondo",
        (Lang::En, TextKey::TabWorld) => "World",
        (Lang::It, TextKey::TabWar) => "Guerra",
        (Lang::En, TextKey::TabWar) => "War",
        (Lang::It, TextKey::TabIntelligence) => "Intelligence",
        (Lang::En, TextKey::TabIntelligence) => "Intelligence",
        (Lang::It, TextKey::TabNews) => "Notizie",
        (Lang::En, TextKey::TabNews) => "News",
        (Lang::It, TextKey::LanguageLabel) => "Lingua",
        (Lang::En, TextKey::LanguageLabel) => "Language",
        (Lang::It, TextKey::LanguageHint) => "Lingua principale dell'interfaccia",
        (Lang::En, TextKey::LanguageHint) => "Primary interface language",
        (Lang::It, TextKey::AutoSaveLabel) => "Salvataggio automatico",
        (Lang::En, TextKey::AutoSaveLabel) => "Auto-save",
        (Lang::It, TextKey::AutoSaveHint) => {
            "Salva automaticamente a fine mese e all'uscita su slot separati"
        }
        (Lang::En, TextKey::AutoSaveHint) => {
            "Automatically saves at month end and on exit using rotating slots"
        }
        (Lang::It, TextKey::TutorialTitle) => "Primo mese guidato",
        (Lang::En, TextKey::TutorialTitle) => "Guided first month",
        (Lang::It, TextKey::TutorialSkip) => "Salta tutorial",
        (Lang::En, TextKey::TutorialSkip) => "Skip tutorial",
        (Lang::It, TextKey::TutorialResume) => "Riprendi tutorial",
        (Lang::En, TextKey::TutorialResume) => "Resume tutorial",
        (Lang::It, TextKey::TutorialDone) => "Tutorial completato",
        (Lang::En, TextKey::TutorialDone) => "Tutorial completed",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_text_key_is_populated_in_italian_and_english() {
        for key in TextKey::ALL {
            for lang in Lang::ALL {
                let text = tr(lang, key);
                assert!(
                    !text.trim().is_empty(),
                    "missing translation for {key:?} in {lang:?}"
                );
            }
        }
    }
}
