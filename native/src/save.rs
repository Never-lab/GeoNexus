use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    countries::Nation,
    economy::{economy_for, featured_isos, NationEconomy},
    game::GameClock,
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
    pub year: u32,
    pub month: u8,
    pub nations: Vec<SavedNation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SavedNation {
    pub iso_num: String,
    pub population_m: f64,
    pub gdp_b: f64,
    pub gdp_growth_pct: f64,
    pub debt_to_gdp_pct: f64,
    pub spread_bps: f64,
    pub inflation_pct: f64,
    pub unemployment_pct: f64,
    pub treasury_b: f64,
    pub monthly_balance_b: f64,
}

impl NativeSave {
    pub fn capture(clock: &GameClock, nations: &Query<(&Nation, &mut NationEconomy)>) -> Self {
        let mut saved = Vec::new();
        for (nation, economy) in nations {
            saved.push(SavedNation {
                iso_num: nation.iso_num.clone(),
                population_m: economy.population_m,
                gdp_b: economy.gdp_b,
                gdp_growth_pct: economy.gdp_growth_pct,
                debt_to_gdp_pct: economy.debt_to_gdp_pct,
                spread_bps: economy.spread_bps,
                inflation_pct: economy.inflation_pct,
                unemployment_pct: economy.unemployment_pct,
                treasury_b: economy.treasury_b,
                monthly_balance_b: economy.monthly_balance_b,
            });
        }
        saved.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
        Self {
            year: clock.year,
            month: clock.month,
            nations: saved,
        }
    }

    pub fn apply(
        &self,
        clock: &mut GameClock,
        nations: &mut Query<(&Nation, &mut NationEconomy)>,
    ) -> Result<(), String> {
        self.validate()?;
        for iso in featured_isos() {
            if !nations.iter().any(|(nation, _)| nation.iso_num == iso) {
                return Err(format!("missing economy for {iso}"));
            }
        }
        clock.year = self.year;
        clock.month = self.month;
        for (nation, mut economy) in nations {
            let Some(saved) = self
                .nations
                .iter()
                .find(|entry| entry.iso_num == nation.iso_num)
            else {
                return Err(format!("missing economy for {}", nation.iso_num));
            };
            let Some(seed) = economy_for(&nation.iso_num) else {
                return Err(format!("missing economy for {}", nation.iso_num));
            };
            *economy = NationEconomy {
                population_m: saved.population_m,
                gdp_b: saved.gdp_b,
                gdp_growth_pct: saved.gdp_growth_pct,
                debt_to_gdp_pct: saved.debt_to_gdp_pct,
                spread_bps: saved.spread_bps,
                inflation_pct: saved.inflation_pct,
                unemployment_pct: saved.unemployment_pct,
                treasury_b: saved.treasury_b,
                monthly_balance_b: saved.monthly_balance_b,
                stability_pct: seed.stability_pct,
                unrest_pct: seed.unrest_pct,
                in_eu: seed.in_eu,
                in_g7: seed.in_g7,
                corporate_tax: seed.corporate_tax,
                education_quality: seed.education_quality,
                vat_tax: seed.vat_tax,
                energy_excise: seed.energy_excise,
                tariffs: seed.tariffs,
                tax_share: seed.tax_share,
                budget_pct: seed.budget_pct,
                plant_maint_b: seed.plant_maint_b,
            };
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if !(1..=12).contains(&self.month) {
            return Err(format!("month {} is outside 1..=12", self.month));
        }
        if self.year < 2026 {
            return Err(format!("year {} is before 2026", self.year));
        }
        let mut seen = Vec::new();
        for nation in &self.nations {
            if featured_isos().all(|iso| iso != nation.iso_num) {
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
                || !(-1.0..=35.0).contains(&nation.inflation_pct)
                || !(1.8..=35.0).contains(&nation.unemployment_pct)
                || !(0.0..=320.0).contains(&nation.debt_to_gdp_pct)
                || nation.spread_bps < 0.0
                || !(-250.0..=2500.0).contains(&nation.treasury_b)
            {
                return Err(format!("economy out of range for {}", nation.iso_num));
            }
            seen.push(nation.iso_num.clone());
        }
        for iso in featured_isos() {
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
    use crate::economy::economy_for;

    fn sample_save() -> NativeSave {
        let nations = featured_isos()
            .map(|iso| {
                let economy = economy_for(iso).expect("featured seed");
                SavedNation {
                    iso_num: iso.to_string(),
                    population_m: economy.population_m,
                    gdp_b: economy.gdp_b,
                    gdp_growth_pct: economy.gdp_growth_pct,
                    debt_to_gdp_pct: economy.debt_to_gdp_pct,
                    spread_bps: economy.spread_bps,
                    inflation_pct: economy.inflation_pct,
                    unemployment_pct: economy.unemployment_pct,
                    treasury_b: economy.treasury_b,
                    monthly_balance_b: economy.monthly_balance_b,
                }
            })
            .collect();
        NativeSave {
            year: 2026,
            month: 2,
            nations,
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
        assert_eq!(loaded.year, 2026);
        assert_eq!(loaded.month, 2);
        let brazil = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "076")
            .expect("Brazil");
        assert_eq!(brazil.gdp_b, 2344.02);
        assert_eq!(brazil.treasury_b, 26.65);
    }

    #[test]
    fn save_rejects_a_bad_month() {
        let mut save = sample_save();
        save.month = 13;
        assert!(save.validate().is_err());
    }

    #[test]
    fn save_rejects_truncated_json() {
        assert!(serde_json::from_str::<NativeSave>("{\"year\":2026").is_err());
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
}
