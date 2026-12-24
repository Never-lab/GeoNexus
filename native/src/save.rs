use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    campaign::CampaignState,
    countries::Nation,
    diplomacy::DiplomacyState,
    economy::{world_isos, ClimateState, GlobalMarket, NationEconomy},
    events::EventState,
    game::GameClock,
    intel::IntelState,
    mandate::MandateState,
    news::NewsLog,
    war::ActiveWars,
};

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SaveNotice>();
    }
}

#[derive(Resource, Default)]
pub struct SaveNotice {
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeSave {
    pub day: u32,
    pub market: GlobalMarket,
    pub climate: SavedClimate,
    pub wars: ActiveWars,
    pub intel: IntelState,
    pub diplomacy: DiplomacyState,
    pub campaign: CampaignState,
    #[serde(default)]
    pub events: EventState,
    #[serde(default)]
    pub mandate: MandateState,
    #[serde(default = "default_player_iso")]
    pub player_iso: String,
    #[serde(default)]
    pub news: Vec<(u32, String)>,
    pub nations: Vec<NationEconomy>,
}

fn default_player_iso() -> String {
    "380".into()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedClimate {
    pub co2_ppm: f64,
    pub warming_c: f64,
    pub reference_emission_mt: f64,
}

impl NativeSave {
    #[allow(clippy::too_many_arguments)]
    pub fn capture(
        clock: &GameClock,
        market: &GlobalMarket,
        climate: &ClimateState,
        wars: &ActiveWars,
        intel: &IntelState,
        diplomacy: &DiplomacyState,
        campaign: &CampaignState,
        events: &EventState,
        mandate: &MandateState,
        news_log: &NewsLog,
        nations: &Query<(&Nation, &mut NationEconomy)>,
    ) -> Self {
        let mut saved: Vec<NationEconomy> =
            nations.iter().map(|(_, economy)| economy.clone()).collect();
        saved.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
        Self {
            day: clock.day,
            market: market.clone(),
            climate: SavedClimate {
                co2_ppm: climate.co2_ppm,
                warming_c: climate.warming_c,
                reference_emission_mt: climate.reference_emission_mt,
            },
            wars: wars.clone(),
            intel: intel.clone(),
            diplomacy: diplomacy.clone(),
            campaign: campaign.clone(),
            events: events.clone(),
            mandate: mandate.clone(),
            player_iso: crate::economy::player_iso().to_string(),
            news: news_log.to_save_items(),
            nations: saved,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &self,
        clock: &mut GameClock,
        market: &mut GlobalMarket,
        climate: &mut ClimateState,
        wars: &mut ActiveWars,
        intel: &mut IntelState,
        diplomacy: &mut DiplomacyState,
        campaign: &mut CampaignState,
        events: &mut EventState,
        mandate: &mut MandateState,
        news_log: &mut NewsLog,
        nations: &mut Query<(&Nation, &mut NationEconomy)>,
    ) -> Result<(), String> {
        self.validate()?;
        for iso in world_isos() {
            if !nations.iter().any(|(nation, _)| nation.iso_num == iso) {
                return Err(format!("missing economy for {iso}"));
            }
        }
        if !crate::economy::set_player_iso(&self.player_iso) {
            return Err(format!("unknown player {}", self.player_iso));
        }
        clock.day = self.day;
        *market = self.market.clone();
        climate.co2_ppm = self.climate.co2_ppm;
        climate.warming_c = self.climate.warming_c;
        climate.reference_emission_mt = self.climate.reference_emission_mt;
        *wars = self.wars.clone();
        for war in &mut wars.fronts {
            war.sync_phase();
        }
        crate::war::allocate_player_fronts(wars, crate::economy::player_iso());
        *intel = self.intel.clone();
        *diplomacy = self.diplomacy.clone();
        *campaign = self.campaign.clone();
        *events = self.events.clone();
        *mandate = self.mandate.clone();
        *news_log = NewsLog::from_save_items(self.news.clone());
        for (nation, mut economy) in nations.iter_mut() {
            let Some(saved) = self
                .nations
                .iter()
                .find(|entry| entry.iso_num == nation.iso_num)
            else {
                return Err(format!("missing economy for {}", nation.iso_num));
            };
            *economy = saved.clone();
            crate::economy::ensure_politicians(&mut economy);
        }
        let player = crate::economy::player_iso();
        let missing_party = nations.iter().any(|(nation, economy)| {
            nation.iso_num == player && !economy.parties.iter().any(|party| party.is_player_party)
        });
        if missing_party {
            for (_, mut economy) in nations.iter_mut() {
                crate::economy::reseat_player_party(&mut economy, player);
            }
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if self.day > 200_000 {
            return Err(format!("day {} is outside the supported clock", self.day));
        }
        if crate::economy::nation_name(&self.player_iso).is_none() {
            return Err(format!("unknown player {}", self.player_iso));
        }
        if !self.market.oil_shock.is_finite()
            || !(0.0..=8.0).contains(&self.market.oil_shock)
            || self
                .market
                .prices
                .iter()
                .any(|price| !price.is_finite() || *price <= 0.0)
        {
            return Err("market is out of range".into());
        }
        if !self.climate.co2_ppm.is_finite()
            || !self.climate.warming_c.is_finite()
            || !self.climate.reference_emission_mt.is_finite()
        {
            return Err("climate is out of range".into());
        }
        let mut seen = Vec::new();
        for nation in &self.nations {
            if world_isos().all(|iso| iso != nation.iso_num) {
                return Err(format!("unknown nation {}", nation.iso_num));
            }
            if seen.iter().any(|iso| iso == &nation.iso_num) {
                return Err(format!("duplicate nation {}", nation.iso_num));
            }
            if !nation.population_m.is_finite()
                || !nation.gdp_b.is_finite()
                || !nation.gdp_growth_pct.is_finite()
                || !nation.debt_to_gdp_pct.is_finite()
                || !nation.spread_bps.is_finite()
                || !nation.inflation_pct.is_finite()
                || !nation.unemployment_pct.is_finite()
                || !nation.treasury_b.is_finite()
                || !nation.monthly_balance_b.is_finite()
            {
                return Err(format!("non-finite economy for {}", nation.iso_num));
            }
            if nation.population_m <= 0.0
                || nation.gdp_b < 0.5
                || !(-9.5..=11.0).contains(&nation.gdp_growth_pct)
                // Opening seeds can sit outside the monthly clamps: Qatar unemployment 0.4, Sudan inflation 42.
                || !(-1.0..=42.0).contains(&nation.inflation_pct)
                || !(0.4..=35.0).contains(&nation.unemployment_pct)
                || !(0.0..=320.0).contains(&nation.debt_to_gdp_pct)
                || nation.spread_bps < 0.0
                || !(-250.0..=2500.0).contains(&nation.treasury_b)
            {
                return Err(format!("economy out of range for {}", nation.iso_num));
            }
            seen.push(nation.iso_num.clone());
        }
        for iso in world_isos() {
            if !seen.iter().any(|saved| saved == iso) {
                return Err(format!("save is missing nation {iso}"));
            }
        }
        Ok(())
    }
}

pub fn save_path() -> PathBuf {
    // shortcut: write beside the crate, move the file next to the shipped binary later
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("saves/slot.json")
}

pub fn write_save(path: &Path, save: &NativeSave) -> Result<(), String> {
    save.validate()?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let text = serde_json::to_string_pretty(save).map_err(|err| err.to_string())?;
    std::fs::write(path, text).map_err(|err| err.to_string())
}

pub fn read_save(path: &Path) -> Result<NativeSave, String> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            "nessun salvataggio".into()
        } else {
            err.to_string()
        }
    })?;
    let save: NativeSave = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    save.validate()?;
    Ok(save)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, world_isos, ClimateState, GlobalMarket};

    fn sample_save() -> NativeSave {
        NativeSave {
            day: 31,
            market: GlobalMarket::default(),
            climate: SavedClimate {
                co2_ppm: 427.2,
                warming_c: 0.0,
                reference_emission_mt: 0.0,
            },
            wars: ActiveWars::default(),
            intel: IntelState::default(),
            diplomacy: DiplomacyState::default(),
            campaign: CampaignState::default(),
            events: EventState::default(),
            mandate: MandateState::default(),
            player_iso: "380".into(),
            news: Vec::new(),
            nations: world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        }
    }

    #[test]
    fn save_roundtrip_keeps_clock_and_brazil_gdp() {
        let mut save = sample_save();
        let brazil = save
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "076")
            .expect("Brazil");
        brazil.gdp_b = 2344.02;
        brazil.treasury_b = 26.65;
        let text = serde_json::to_string(&save).expect("encode");
        let loaded: NativeSave = serde_json::from_str(&text).expect("decode");
        loaded.validate().expect("valid save");
        assert_eq!(loaded.day, 31);
        let brazil = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "076")
            .expect("Brazil");
        assert_eq!(brazil.gdp_b, 2344.02);
        assert_eq!(brazil.treasury_b, 26.65);
    }

    #[test]
    fn save_roundtrip_keeps_news_items() {
        let mut save = sample_save();
        save.news =
            NewsLog::from_save_items((0..105).map(|day| (day, format!("news {day}"))).collect())
                .to_save_items();
        let text = serde_json::to_string(&save).expect("encode");
        let loaded: NativeSave = serde_json::from_str(&text).expect("decode");
        loaded.validate().expect("valid save");
        assert_eq!(loaded.news.len(), 100);
        assert_eq!(loaded.news, save.news);
        assert_eq!(
            NewsLog::from_save_items(loaded.news.clone()).items,
            save.news
        );
    }

    #[test]
    fn old_save_without_news_loads_with_empty_log() {
        let mut value = serde_json::to_value(sample_save()).expect("encode");
        value
            .as_object_mut()
            .expect("object")
            .remove("news")
            .expect("news field present in current format");
        let loaded: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded.validate().expect("valid save");
        assert!(loaded.news.is_empty());
        assert!(NewsLog::from_save_items(loaded.news.clone())
            .items
            .is_empty());
    }

    #[test]
    fn save_rejects_a_bad_day() {
        let mut save = sample_save();
        save.day = 200_001;
        assert!(save.validate().is_err());
    }

    #[test]
    fn save_rejects_truncated_json() {
        assert!(serde_json::from_str::<NativeSave>("{\"day\":1").is_err());
    }

    #[test]
    fn save_rejects_growth_outside_the_settlement_clamp() {
        let mut save = sample_save();
        save.nations[0].gdp_growth_pct = 12.0;
        assert!(save.validate().is_err());
    }

    #[test]
    fn missing_save_file_has_a_short_error() {
        let path = std::env::temp_dir().join("geonexus-native-missing-slot.json");
        let _ = std::fs::remove_file(&path);
        assert_eq!(read_save(&path).unwrap_err(), "nessun salvataggio");
    }

    #[test]
    fn old_save_without_war_orders_loads_with_web_defaults() {
        let mut save = sample_save();
        let ukraine = save
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "804")
            .expect("Ukraine");
        ukraine.occupied = true;
        ukraine.controller_iso = "643".into();
        let mut value = serde_json::to_value(&save).expect("encode");
        let object = value.as_object_mut().expect("object");
        let fronts = object
            .get_mut("wars")
            .and_then(|wars| wars.get_mut("fronts"))
            .and_then(|fronts| fronts.as_array_mut())
            .expect("war fronts");
        let front = fronts[0].as_object_mut().expect("front object");
        for key in [
            "start_day",
            "attacker_directive",
            "defender_directive",
            "attacker_priority",
            "defender_priority",
            "phase",
        ] {
            front
                .remove(key)
                .expect("new field present in current save");
        }
        let nations = object
            .get_mut("nations")
            .and_then(|nations| nations.as_array_mut())
            .expect("nations");
        for nation in nations.iter_mut() {
            if nation.get("iso_num").and_then(|iso| iso.as_str()) == Some("804") {
                nation
                    .as_object_mut()
                    .expect("nation object")
                    .remove("occupation");
            }
        }
        let loaded: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded.validate().expect("valid old save");
        let front = &loaded.wars.fronts[0];
        assert_eq!(front.start_day, 0);
        assert_eq!(
            front.attacker_directive,
            crate::war::CampaignDirective::Limited
        );
        assert_eq!(
            front.defender_directive,
            crate::war::CampaignDirective::Limited
        );
        assert_eq!(
            front.attacker_priority,
            crate::war::ReinforcementPriority::Auto
        );
        assert_eq!(
            front.defender_priority,
            crate::war::ReinforcementPriority::Auto
        );
        assert_eq!(front.phase, crate::war::WarPhase::Fighting);
        let ukraine = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "804")
            .expect("Ukraine");
        assert_eq!(ukraine.occupation, None);
        assert!(ukraine.occupied);
        assert!(!ukraine.is_annexed());
        assert!(ukraine.occupation_kind().is_some());
    }

    #[test]
    fn save_roundtrip_keeps_politician_identity_and_cabinet_cooldowns() {
        let mut save = sample_save();
        let italy = save
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        italy
            .last_cabinet_action_day
            .insert("fast_track_energy".into(), 42);
        let head = italy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("PM");
        assert_eq!(head.full_name(), "Chiara Bellini");
        assert!(!head.portrait.is_empty());
        let text = serde_json::to_string(&save).expect("encode");
        let loaded: NativeSave = serde_json::from_str(&text).expect("decode");
        loaded.validate().expect("valid save");
        let italy = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(
            italy
                .last_cabinet_action_day
                .get("fast_track_energy")
                .copied(),
            Some(42)
        );
        let head = italy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("PM");
        assert_eq!(head.full_name(), "Chiara Bellini");
        assert_eq!(head.role_title, "Presidente del Consiglio");
        assert_eq!(head.portrait_key.as_deref(), Some("it_premier"));
        assert_eq!(head.tenure_days, 420);
        assert!(!head.portrait.is_empty());
    }

    #[test]
    fn old_save_without_politician_identity_and_cabinet_cooldowns_hydrates() {
        let mut value = serde_json::to_value(sample_save()).expect("encode");
        let nations = value
            .as_object_mut()
            .expect("object")
            .get_mut("nations")
            .and_then(|nations| nations.as_array_mut())
            .expect("nations");
        for nation in nations {
            let nation_obj = nation.as_object_mut().expect("nation");
            for key in [
                "last_cabinet_action_day",
                "capital",
                "continent",
                "leader_title",
            ] {
                nation_obj.remove(key);
            }
            let politicians = nation_obj
                .get_mut("politicians")
                .and_then(|politicians| politicians.as_array_mut())
                .expect("politicians");
            for person in politicians {
                let person_obj = person.as_object_mut().expect("person");
                for key in [
                    "first_name",
                    "last_name",
                    "age",
                    "gender",
                    "birthplace",
                    "role_title",
                    "ideology_label",
                    "bio",
                    "background",
                    "portrait",
                    "portrait_key",
                    "tenure_days",
                    "scandal_headline",
                ] {
                    person_obj.remove(key);
                }
            }
        }
        let mut loaded: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded.validate().expect("valid old save");
        let italy = loaded
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert!(italy
            .politicians
            .iter()
            .all(|person| person.first_name.is_empty()));
        assert!(italy.last_cabinet_action_day.is_empty());
        crate::economy::ensure_politicians(italy);
        let head = italy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment))
            .expect("PM");
        assert_eq!(head.full_name(), "Chiara Bellini");
        assert_eq!(head.portrait_key.as_deref(), Some("it_premier"));
        assert!(!head.ideology_label.is_empty());
        assert!(!head.portrait.is_empty());
        assert!(!head.role_title.is_empty());
        assert_eq!(italy.leader_title, "Presidente del Consiglio");
        assert_eq!(italy.capital, "Roma");
        assert_eq!(italy.continent, "Europa");
    }

    #[test]
    fn old_save_without_politicians_hydrates_full_roster() {
        let mut value = serde_json::to_value(sample_save()).expect("encode");
        let nations = value
            .as_object_mut()
            .expect("object")
            .get_mut("nations")
            .and_then(|nations| nations.as_array_mut())
            .expect("nations");
        for nation in nations {
            if nation.get("iso_num").and_then(|iso| iso.as_str()) == Some("380") {
                nation
                    .as_object_mut()
                    .expect("nation")
                    .remove("politicians");
            }
        }
        let mut loaded: NativeSave = serde_json::from_value(value).expect("decode legacy save");
        loaded.validate().expect("valid legacy save");
        let italy = loaded
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert!(italy.politicians.is_empty());
        crate::economy::ensure_politicians(italy);
        assert!(italy.politicians.len() >= 13);
        for ministry in crate::cabinet::MINISTRY_ORDER {
            assert!(italy
                .politicians
                .iter()
                .any(|person| person.ministry == Some(ministry)));
        }
        assert!(italy
            .politicians
            .iter()
            .all(|person| !person.first_name.is_empty() && !person.portrait.is_empty()));
        let map = crate::cabinet::cabinet_map(&italy.politicians);
        assert_eq!(map[0].unwrap().full_name(), "Chiara Bellini");
        let mods = crate::cabinet::compute_modifiers(italy);
        assert_eq!(mods.filled_ministries, 9);
    }

    #[test]
    fn opening_world_is_a_valid_save() {
        let _ = (ClimateState::default(), economy_for("380"));
        sample_save().validate().expect("opening save");
    }
}
