use std::path::{Path, PathBuf};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    campaign::CampaignState,
    countries::Nation,
    diplomacy::DiplomacyState,
    economy::{world_isos, ClimateState, GlobalMarket, IsoCode, NationEconomy, PlayerNation},
    events::EventState,
    game::{ClockSpeed, GameClock},
    intel::IntelState,
    mandate::MandateState,
    news::{NewsItem, NewsLog},
    nexus::NexusState,
    rng::SimRng,
    war::ActiveWars,
};

pub struct SavePlugin;

impl Plugin for SavePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SaveNotice>()
            .add_systems(Startup, migrate_legacy_on_startup);
    }
}

pub const AUTOSAVE_SLOT_COUNT: usize = 3;

/// Rotating autosave slot name (`autosave_1..=autosave_3`) that never overwrites
/// manual player slots (#91).
pub fn autosave_slot_for_day(day: u32) -> String {
    let idx = ((day / 30) as usize % AUTOSAVE_SLOT_COUNT) + 1;
    format!("autosave_{idx}")
}

fn migrate_legacy_on_startup() {
    let target = save_dir();
    let legacy_dir = runtime_base_dir().join("saves");
    if legacy_dir != target && legacy_dir.is_dir() {
        migrate_saves_from_dir(&legacy_dir, &target);
    }
    if let Err(err) = migrate_legacy_slot(&target) {
        warn!("Legacy save migration failed: {err}");
    }
}

/// Non-destructive copy of legacy `.json` save files into the persistent user
/// data directory (`#184`). Existing files in `dest` are never overwritten.
pub fn migrate_saves_from_dir(src: &Path, dest: &Path) -> usize {
    let Ok(entries) = std::fs::read_dir(src) else {
        return 0;
    };
    let mut copied = 0usize;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }
        let Some(name) = path.file_name() else {
            continue;
        };
        let target = dest.join(name);
        if target.exists() {
            continue;
        }
        if std::fs::create_dir_all(dest).is_err() {
            return copied;
        }
        if std::fs::copy(&path, &target).is_ok() {
            copied += 1;
        }
    }
    copied
}

#[derive(Resource, Default)]
pub struct SaveNotice {
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct NativeSave {
    pub day: u32,
    /// Hour shown in the HUD. The part of an hour in `ClockSpeed::carry_secs` is
    /// not saved: a loaded game is paused, and every change of speed drops it.
    #[serde(default)]
    pub hour: u8,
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
    #[serde(default)]
    pub nexus: NexusState,
    /// Zero in saves older than 1.6.0: loading them draws a fresh seed.
    #[serde(default)]
    pub rng_state: u64,
    #[serde(default = "default_player_iso")]
    pub player_iso: String,
    #[serde(default)]
    pub news: Vec<(u32, String)>,
    #[serde(default)]
    pub news_items: Vec<NewsItem>,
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
        player: PlayerNation,
        clock: &GameClock,
        hour: u8,
        market: &GlobalMarket,
        climate: &ClimateState,
        wars: &ActiveWars,
        intel: &IntelState,
        diplomacy: &DiplomacyState,
        campaign: &CampaignState,
        events: &EventState,
        mandate: &MandateState,
        nexus: &NexusState,
        rng: &SimRng,
        news_log: &NewsLog,
        nations: &Query<(&Nation, &mut NationEconomy)>,
    ) -> Self {
        let mut saved: Vec<NationEconomy> =
            nations.iter().map(|(_, economy)| economy.clone()).collect();
        saved.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
        Self {
            day: clock.day,
            hour,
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
            nexus: nexus.clone(),
            rng_state: rng.state(),
            player_iso: player.iso().to_string(),
            news: news_log.to_save_items(),
            news_items: news_log.structured_items().to_vec(),
            nations: saved,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn apply(
        &self,
        player_nation: &mut PlayerNation,
        clock: &mut GameClock,
        market: &mut GlobalMarket,
        climate: &mut ClimateState,
        wars: &mut ActiveWars,
        intel: &mut IntelState,
        diplomacy: &mut DiplomacyState,
        campaign: &mut CampaignState,
        events: &mut EventState,
        mandate: &mut MandateState,
        nexus: &mut NexusState,
        rng: &mut SimRng,
        news_log: &mut NewsLog,
        nations: &mut Query<(&Nation, &mut NationEconomy)>,
    ) -> Result<(), String> {
        self.validate()?;
        // Every check comes before the first write: a load that fails changes nothing.
        let chosen = IsoCode::known(&self.player_iso)
            .ok_or_else(|| format!("nazione del giocatore sconosciuta ({})", self.player_iso))?;
        for iso in world_isos() {
            if !nations.iter().any(|(nation, _)| nation.iso_num == iso) {
                return Err(format!("manca l'economia di {}", nation_label(iso)));
            }
        }
        for (nation, _) in nations.iter() {
            if self
                .nations
                .iter()
                .all(|saved| saved.iso_num != nation.iso_num)
            {
                return Err(format!(
                    "manca l'economia di {}",
                    nation_label(&nation.iso_num)
                ));
            }
        }
        *player_nation = PlayerNation(chosen);
        let player = player_nation.iso();
        clock.day = self.day;
        *market = self.market.clone();
        climate.co2_ppm = self.climate.co2_ppm;
        climate.warming_c = self.climate.warming_c;
        climate.reference_emission_mt = self.climate.reference_emission_mt;
        *wars = self.wars.clone();
        for war in &mut wars.fronts {
            war.sync_phase();
        }
        crate::war::allocate_player_fronts(wars, player);
        *intel = self.intel.clone();
        *diplomacy = self.diplomacy.clone();
        *campaign = self.campaign.clone();
        *events = self.events.clone();
        *mandate = self.mandate.clone();
        *nexus = self.nexus.clone();
        nexus.ensure_chokepoints();
        *rng = SimRng::from_state(self.rng_state);
        *news_log = NewsLog::restore(self.news.clone(), self.news_items.clone());
        for (nation, mut economy) in nations.iter_mut() {
            let Some(saved) = self
                .nations
                .iter()
                .find(|entry| entry.iso_num == nation.iso_num)
            else {
                continue;
            };
            *economy = saved.clone();
            if !economy.is_annexed() {
                crate::economy::ensure_politicians(&mut economy);
            }
        }
        let missing_party = nations.iter().any(|(nation, economy)| {
            nation.iso_num == player && !economy.parties.iter().any(|party| party.is_player_party)
        });
        if missing_party {
            for (_, mut economy) in nations.iter_mut() {
                if campaign.player_government {
                    crate::economy::reseat_player_party(&mut economy, player);
                } else {
                    crate::economy::reseat_player_party_for_role(&mut economy, player, false);
                }
            }
        }
        // Issue #119: reconcile saves where the open mandate does not match the
        // player's current Government / Opposition role.
        if let Some((_, player_econ)) = nations.iter().find(|(nation, _)| nation.iso_num == player)
        {
            let strategic = crate::choices::strategic(player, nexus, diplomacy);
            crate::mandate::reconcile_loaded_mandate(
                mandate,
                player_econ,
                campaign,
                &strategic,
                clock.day,
            );
        }
        Ok(())
    }

    fn validate(&self) -> Result<(), String> {
        if self.day > 200_000 {
            return Err(format!(
                "giorno {} oltre il limite del calendario",
                self.day
            ));
        }
        if crate::economy::nation_name(&self.player_iso).is_none() {
            return Err(format!(
                "nazione del giocatore sconosciuta ({})",
                self.player_iso
            ));
        }
        if !self.market.oil_shock.is_finite()
            || !(0.0..=8.0).contains(&self.market.oil_shock)
            || self
                .market
                .prices
                .iter()
                .any(|price| !price.is_finite() || *price <= 0.0)
        {
            return Err("mercato con valori fuori scala".into());
        }
        if !self.climate.co2_ppm.is_finite()
            || !self.climate.warming_c.is_finite()
            || !self.climate.reference_emission_mt.is_finite()
        {
            return Err("clima con valori non validi".into());
        }
        let mut seen = Vec::new();
        for nation in &self.nations {
            if world_isos().all(|iso| iso != nation.iso_num) {
                return Err(format!("nazione sconosciuta ({})", nation.iso_num));
            }
            if seen.iter().any(|iso| iso == &nation.iso_num) {
                return Err(format!(
                    "nazione duplicata: {}",
                    nation_label(&nation.iso_num)
                ));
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
                return Err(format!(
                    "economia con valori non numerici: {}",
                    nation_label(&nation.iso_num)
                ));
            }
            // An annexed state is emptied into its winner: zero is its legal value.
            let vanished = nation.is_annexed();
            let (treasury_floor, treasury_cap) =
                crate::economy::treasury_bounds_for_gdp(nation.gdp_b);
            if (nation.population_m <= 0.0 && !vanished)
                || nation.population_m < 0.0
                || nation.gdp_b < if vanished { 0.0 } else { 0.5 }
                || !(-9.5..=11.0).contains(&nation.gdp_growth_pct)
                // Opening seeds can sit outside the monthly clamps: Qatar unemployment 0.4, Sudan inflation 42.
                || !(-1.0..=42.0).contains(&nation.inflation_pct)
                || !(0.4..=35.0).contains(&nation.unemployment_pct)
                || !(0.0..=320.0).contains(&nation.debt_to_gdp_pct)
                || nation.spread_bps < 0.0
                || !((treasury_floor - 1.0)..=(treasury_cap + 1.0)).contains(&nation.treasury_b)
            {
                return Err(format!(
                    "economia con valori fuori scala: {}",
                    nation_label(&nation.iso_num)
                ));
            }
            seen.push(nation.iso_num.clone());
        }
        for iso in world_isos() {
            if !seen.iter().any(|saved| saved == iso) {
                return Err(format!("nazione mancante: {}", nation_label(iso)));
            }
        }
        Ok(())
    }
}

/// Nation name for player-facing errors, ISO code when unknown.
fn nation_label(iso: &str) -> &str {
    crate::economy::nation_name(iso).unwrap_or(iso)
}

/// Base folder for writable runtime files. Debug builds keep the historic
/// crate folder (`native/saves`, `native/_userdata`); release builds use the
/// folder that contains the portable EXE (and fall back to the crate folder
/// only if the executable path is unavailable).
pub fn runtime_base_dir() -> PathBuf {
    if cfg!(debug_assertions) {
        return PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    }
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(Path::to_path_buf))
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")))
}

// ---------------------------------------------------------------------------
// Multi-slot saves (web `storage.ts` + `electron/main.cjs` parity)
// ---------------------------------------------------------------------------

pub const SAVE_VERSION: &str = "1.1.0";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveMeta {
    #[serde(default)]
    pub nation_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nation_iso: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nation_flag: Option<String>,
    #[serde(default)]
    pub date_str: String,
    #[serde(default)]
    pub gdp_b: f64,
    #[serde(default)]
    pub role: String,
}

/// Diagnostic info for a corrupted or incompatible `.json` file inside `saves/` (#61).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveSlotDiagnostic {
    pub file_name: String,
    pub slot: String,
    pub error: String,
}

/// Combined scan of `saves/`: valid slots sorted newest-first + corrupted diagnostics.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SaveScanReport {
    pub valid: Vec<SaveSlotMeta>,
    pub invalid: Vec<SaveSlotDiagnostic>,
}

/// Directory for exported/imported backup saves (`saves/backups`), consistent
/// across dev (`native/saves/backups`) and release (`<exe_dir>/saves/backups`).
pub fn backup_dir() -> PathBuf {
    save_dir().join("backups")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveFile {
    pub version: String,
    pub slot: String,
    pub saved_at: String,
    #[serde(default)]
    pub meta: SaveMeta,
    pub data: NativeSave,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveSlotMeta {
    pub slot: String,
    pub saved_at: String,
    pub meta: SaveMeta,
}

/// `SaveFile` without its payload: serde checks the JSON syntax of `data` but
/// builds nothing, which is what makes listing slots cheap (#104).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveEnvelope {
    version: String,
    #[expect(
        dead_code,
        reason = "required by the format; the file name wins in the list"
    )]
    slot: String,
    saved_at: String,
    #[serde(default)]
    meta: SaveMeta,
    #[expect(dead_code, reason = "required by the format, checked but not built")]
    data: serde::de::IgnoredAny,
}

/// Persistent per-user data directory for player saves, outside `native/target/`
/// and build artifacts (`#184`).
pub fn user_data_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("GeoNexus");
        }
        if let Some(dir) = std::env::var_os("APPDATA").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("GeoNexus");
        }
        if let Some(dir) = std::env::var_os("USERPROFILE").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join(".geonexus");
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Some(dir) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir)
                .join("Library")
                .join("Application Support")
                .join("GeoNexus");
        }
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(dir) = std::env::var_os("XDG_DATA_HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir).join("GeoNexus");
        }
        if let Some(dir) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return PathBuf::from(dir)
                .join(".local")
                .join("share")
                .join("GeoNexus");
        }
    }
    runtime_base_dir()
}

/// Directory for multi-slot saves (`<user_data_dir>/saves`), outside `target/` (#184).
pub fn save_dir() -> PathBuf {
    user_data_dir().join("saves")
}

/// Parametric opening reset for `begin_run` (player nation and Government /
/// Opposition role chosen on StartScreen).
#[allow(clippy::too_many_arguments)]
pub fn reset_opening_world_as(
    player_iso: &str,
    role_government: bool,
    clock: &mut GameClock,
    time_speed: &mut ClockSpeed,
    market: &mut GlobalMarket,
    climate: &mut ClimateState,
    wars: &mut ActiveWars,
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    campaign: &mut CampaignState,
    events: &mut EventState,
    mandate: &mut MandateState,
    news: &mut NewsLog,
    nations: &mut [NationEconomy],
) {
    let player = if crate::economy::world_isos().any(|iso| iso == player_iso) {
        player_iso
    } else {
        "380"
    };
    let snapshot = crate::economy::opening_snapshot(player, role_government);
    clock.day = 0;
    *time_speed = ClockSpeed::default();
    *market = snapshot.market;
    *climate = ClimateState::default();
    *wars = ActiveWars::default();
    *intel = IntelState::default();
    *diplomacy = DiplomacyState::default();
    *campaign = CampaignState::default();
    *events = EventState::default();
    *mandate = MandateState::default();
    news.clear();
    for draft in snapshot.news.iter().rev() {
        news.push_draft(draft);
    }
    for nation in nations.iter_mut() {
        if let Some(fresh) = snapshot
            .nations
            .iter()
            .find(|fresh| fresh.iso_num == nation.iso_num)
        {
            *nation = fresh.clone();
        }
    }
    crate::diplomacy::reseat_opening(player, diplomacy, intel, wars, nations);
}

/// Sanitize a slot name like web `sanitizeSlot`: every char outside
/// `[a-zA-Z0-9_-]` becomes `_`, max 64 chars, empty falls back to `autosave`.
/// Windows reserved device names are prefixed with `_` as documented hardening.
pub fn sanitize_slot(raw: &str) -> String {
    let source = if raw.is_empty() { "autosave" } else { raw };
    let mut cleaned: String = source
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
                ch
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    if cleaned.is_empty() {
        cleaned = "autosave".into();
    }
    let upper = cleaned.to_ascii_uppercase();
    let reserved = matches!(upper.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (upper.len() == 4
            && (upper.starts_with("COM") || upper.starts_with("LPT"))
            && matches!(upper.as_bytes()[3], b'1'..=b'9'));
    if reserved {
        cleaned = format!("_{cleaned}");
        cleaned.truncate(64);
    }
    cleaned
}

/// Whether two slot names are the same file.
pub fn same_slot(left: &str, right: &str) -> bool {
    // Windows file names ignore case: `Test` overwrites `test.json`.
    if cfg!(windows) {
        left.eq_ignore_ascii_case(right)
    } else {
        left == right
    }
}

/// Free slot name for a new game, e.g. `costa_d_avorio_2026-07-02`, with a
/// number at the end when nation and date are already taken.
pub fn free_slot_name(nation_name: &str, day: u32, taken: impl Fn(&str) -> bool) -> String {
    let plain: String = nation_name
        .to_lowercase()
        .chars()
        .map(|ch| match ch {
            'à' => 'a',
            'ù' => 'u',
            other => other,
        })
        .collect();
    let (year, month, date) = GameClock { day }.date_parts();
    let base = sanitize_slot(&format!("{plain}_{year}-{month:02}-{date:02}"));
    let mut name = base.clone();
    let mut copy = 2;
    while taken(&name) {
        name = format!("{base}_{copy}");
        copy += 1;
    }
    name
}

pub fn save_path_for(dir: &Path, slot: &str) -> PathBuf {
    dir.join(format!("{slot}.json"))
}

pub fn format_sim_date(day: u32) -> String {
    let (year, month, date) = GameClock { day }.date_parts();
    format!(
        "{:02} {} {}",
        date,
        crate::economy::MONTHS_IT[(month as usize).saturating_sub(1) % 12],
        year
    )
}

pub fn save_meta_from_native(save: &NativeSave) -> SaveMeta {
    let nation = save
        .nations
        .iter()
        .find(|nation| nation.iso_num == save.player_iso);
    let nation_name = nation
        .map(|nation| nation.name.clone())
        .filter(|name| !name.trim().is_empty())
        .or_else(|| crate::economy::nation_name(&save.player_iso).map(str::to_string))
        .unwrap_or_else(|| save.player_iso.clone());
    let gdp_b = nation.map(|nation| nation.gdp_b).unwrap_or(0.0);
    SaveMeta {
        nation_name,
        nation_iso: Some(save.player_iso.clone()),
        nation_flag: None,
        date_str: format_sim_date(save.day),
        gdp_b,
        role: if save.campaign.player_government {
            "government".into()
        } else {
            "opposition".into()
        },
    }
}

fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let year = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = if month <= 2 { year + 1 } else { year };
    (year, month, day)
}

/// ISO-8601 UTC timestamp `YYYY-MM-DDTHH:MM:SSZ` from Unix seconds.
pub fn iso8601_from_unix(secs: u64) -> String {
    let days = (secs / 86_400) as i64;
    let rem = secs % 86_400;
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3600;
    let minute = (rem % 3600) / 60;
    let second = rem % 60;
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}Z")
}

pub fn iso8601_now() -> String {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => iso8601_from_unix(duration.as_secs()),
        Err(_) => iso8601_from_unix(0),
    }
}

fn file_modified_iso(path: &Path) -> String {
    std::fs::metadata(path)
        .and_then(|meta| meta.modified())
        .ok()
        .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|duration| iso8601_from_unix(duration.as_secs()))
        .unwrap_or_default()
}

fn meta_is_empty(meta: &SaveMeta) -> bool {
    meta.nation_name.is_empty()
        && meta.nation_flag.is_none()
        && meta.date_str.is_empty()
        && meta.gdp_b == 0.0
        && meta.role.is_empty()
}

fn atomic_write(path: &Path, text: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    let tmp = path.with_extension("json.tmp");
    std::fs::write(&tmp, text.as_bytes()).map_err(|err| err.to_string())?;
    if std::fs::rename(&tmp, path).is_ok() {
        return Ok(());
    }
    if std::fs::copy(&tmp, path).is_ok() {
        let _ = std::fs::remove_file(&tmp);
        return Ok(());
    }
    let _ = std::fs::remove_file(&tmp);
    Err(format!("impossibile scrivere {}", path.display()))
}

fn slot_from_path(path: &Path) -> String {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or("autosave")
        .to_string()
}

/// Path of a slot as listed by `scan_save_slots`: the file on disk wins when it
/// exists under that exact name (e.g. an Explorer copy `x - Copia.json`),
/// otherwise the sanitized slot name is used. Never leaves `dir`.
pub fn existing_slot_path(dir: &Path, raw_slot: &str) -> PathBuf {
    let is_plain_name = Path::new(raw_slot)
        .file_name()
        .is_some_and(|name| name == raw_slot);
    let exact = save_path_for(dir, raw_slot);
    if is_plain_name && exact.is_file() {
        exact
    } else {
        save_path_for(dir, &sanitize_slot(raw_slot))
    }
}

/// Write a validated save into `<dir>/<slot>.json` using the web wrapper
/// `{version, slot, savedAt, meta, data}`. Overwrites existing slots.
pub fn write_save_slot(
    dir: &Path,
    raw_slot: &str,
    save: &NativeSave,
) -> Result<SaveSlotMeta, String> {
    let slot = sanitize_slot(raw_slot);
    save.validate()
        .map_err(|err| format!("Salvataggio non valido: {err}"))?;
    let saved_at = iso8601_now();
    let meta = save_meta_from_native(save);
    let file = SaveFile {
        version: SAVE_VERSION.into(),
        slot: slot.clone(),
        saved_at: saved_at.clone(),
        meta: meta.clone(),
        data: save.clone(),
    };
    let text = serde_json::to_string(&file).map_err(|err| err.to_string())?;
    atomic_write(&save_path_for(dir, &slot), &text)?;
    Ok(SaveSlotMeta {
        slot,
        saved_at,
        meta,
    })
}

fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = year - i64::from(month <= 2);
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64;
    let m = month as i64;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + i64::from(day) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy as u64;
    era * 146_097 + doe as i64 - 719_468
}

#[cfg(any(windows, unix))]
#[repr(C)]
struct CTm {
    tm_sec: std::ffi::c_int,
    tm_min: std::ffi::c_int,
    tm_hour: std::ffi::c_int,
    tm_mday: std::ffi::c_int,
    tm_mon: std::ffi::c_int,
    tm_year: std::ffi::c_int,
    tm_wday: std::ffi::c_int,
    tm_yday: std::ffi::c_int,
    tm_isdst: std::ffi::c_int,
}

#[cfg(any(windows, unix))]
fn unix_secs_from_tm(tm: &CTm) -> i64 {
    let days = days_from_civil(
        i64::from(tm.tm_year) + 1900,
        (tm.tm_mon + 1) as u32,
        tm.tm_mday as u32,
    );
    days * 86_400 + i64::from(tm.tm_hour) * 3_600 + i64::from(tm.tm_min) * 60 + i64::from(tm.tm_sec)
}

/// System UTC offset in seconds for `unix_secs` (positive east of UTC, e.g. +3600 CET).
fn local_utc_offset_secs_at(unix_secs: i64) -> i64 {
    #[cfg(windows)]
    {
        extern "C" {
            fn _localtime64_s(tm: *mut CTm, time: *const i64) -> std::ffi::c_int;
            fn _gmtime64_s(tm: *mut CTm, time: *const i64) -> std::ffi::c_int;
        }
        let mut local_tm = CTm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
        };
        let mut utc_tm = CTm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
        };
        // Safety: both structs are valid writable out-parameters and `unix_secs` is initialized.
        unsafe {
            if _localtime64_s(&mut local_tm, &unix_secs) != 0
                || _gmtime64_s(&mut utc_tm, &unix_secs) != 0
            {
                return 0;
            }
        }
        unix_secs_from_tm(&local_tm) - unix_secs_from_tm(&utc_tm)
    }
    #[cfg(unix)]
    {
        extern "C" {
            fn localtime_r(time: *const i64, tm: *mut CTm) -> *mut CTm;
            fn gmtime_r(time: *const i64, tm: *mut CTm) -> *mut CTm;
        }
        let mut local_tm = CTm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
        };
        let mut utc_tm = CTm {
            tm_sec: 0,
            tm_min: 0,
            tm_hour: 0,
            tm_mday: 0,
            tm_mon: 0,
            tm_year: 0,
            tm_wday: 0,
            tm_yday: 0,
            tm_isdst: 0,
        };
        // Safety: both structs are valid writable out-parameters and `unix_secs` is initialized.
        unsafe {
            if localtime_r(&unix_secs, &mut local_tm).is_null()
                || gmtime_r(&unix_secs, &mut utc_tm).is_null()
            {
                return 0;
            }
        }
        unix_secs_from_tm(&local_tm) - unix_secs_from_tm(&utc_tm)
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = unix_secs;
        0
    }
}

fn parse_iso_utc_unix(iso: &str) -> Option<i64> {
    let bytes = iso.as_bytes();
    if !iso.is_ascii()
        || bytes.len() < 16
        || bytes[4] != b'-'
        || bytes[7] != b'-'
        || bytes[10] != b'T'
        || bytes[13] != b':'
    {
        return None;
    }
    let year: i64 = iso[0..4].parse().ok()?;
    let month: u32 = iso[5..7].parse().ok()?;
    let day: u32 = iso[8..10].parse().ok()?;
    let hour: i64 = iso[11..13].parse().ok()?;
    let minute: i64 = iso[14..16].parse().ok()?;
    let second: i64 = if bytes.len() >= 19 && bytes[16] == b':' {
        iso[17..19].parse().ok()?
    } else {
        0
    };
    if !(1..=12).contains(&month)
        || !(1..=31).contains(&day)
        || !(0..=23).contains(&hour)
        || !(0..=59).contains(&minute)
        || !(0..=59).contains(&second)
    {
        return None;
    }
    Some(days_from_civil(year, month, day) * 86_400 + hour * 3_600 + minute * 60 + second)
}

/// Formats an ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`) shifted by
/// `offset_secs` into a compact Italian date/time (`DD/MM/YYYY HH:MM`).
pub fn format_saved_timestamp_with_offset(iso: &str, offset_secs: i64) -> String {
    let Some(utc_secs) = parse_iso_utc_unix(iso) else {
        return iso.to_string();
    };
    let local_secs = utc_secs.saturating_add(offset_secs);
    let days = local_secs.div_euclid(86_400);
    let rem = local_secs.rem_euclid(86_400);
    let (year, month, day) = civil_from_days(days);
    let hour = rem / 3_600;
    let minute = (rem % 3_600) / 60;
    format!("{day:02}/{month:02}/{year:04} {hour:02}:{minute:02}")
}

/// Formats an ISO-8601 UTC timestamp (`YYYY-MM-DDTHH:MM:SSZ`) in the system
/// local timezone as `DD/MM/YYYY HH:MM` for the Save/Load UI (`#184`).
pub fn format_saved_timestamp(iso: &str) -> String {
    let Some(utc_secs) = parse_iso_utc_unix(iso) else {
        return iso.to_string();
    };
    format_saved_timestamp_with_offset(iso, local_utc_offset_secs_at(utc_secs))
}

/// Check schema major version compatibility: accepts empty/legacy or `1.x.y`.
fn check_save_version(version: &str) -> Result<(), String> {
    let trimmed = version.trim();
    if trimmed.is_empty() {
        return Ok(());
    }
    let major = trimmed.split('.').next().unwrap_or("");
    match major.parse::<u32>() {
        Ok(1) => Ok(()),
        Ok(other) => Err(format!(
            "Versione salvataggio incompatibile (v{trimmed}, major {other}; supportata 1.x)"
        )),
        Err(_) => Err(format!("Versione salvataggio non riconosciuta ({trimmed})")),
    }
}

/// Read one save file: wrapper first, bare legacy `NativeSave` fallback.
/// Produces user-facing Italian diagnostics distinguishing JSON syntax errors,
/// version incompatibilities, and out-of-range simulation data (#61).
pub fn read_save_entry(path: &Path) -> Result<(SaveSlotMeta, NativeSave), String> {
    let text = std::fs::read_to_string(path).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            "Salvataggio non trovato".into()
        } else {
            format!("Impossibile leggere il file: {err}")
        }
    })?;
    let stem = slot_from_path(path);
    let parsed_value: serde_json::Value = serde_json::from_str(&text)
        .map_err(|_| "Salvataggio danneggiato: JSON non valido".to_string())?;
    // Check wrapper version explicitly if this looks like a SaveFile wrapper.
    if let Some(version) = parsed_value.get("version").and_then(|v| v.as_str()) {
        check_save_version(version)?;
    }
    if parsed_value.get("data").is_some() {
        let file: SaveFile = serde_json::from_value(parsed_value)
            .map_err(|err| format!("Salvataggio danneggiato: struttura incompatibile ({err})"))?;
        check_save_version(&file.version)?;
        file.data
            .validate()
            .map_err(|err| format!("Salvataggio danneggiato: {err}"))?;
        let slot = if file.slot.trim().is_empty() {
            stem
        } else {
            file.slot
        };
        let mut meta = if meta_is_empty(&file.meta) {
            save_meta_from_native(&file.data)
        } else {
            file.meta
        };
        if meta.nation_iso.is_none() {
            meta.nation_iso = Some(file.data.player_iso.clone());
        }
        return Ok((
            SaveSlotMeta {
                slot,
                saved_at: file.saved_at,
                meta,
            },
            file.data,
        ));
    }
    match serde_json::from_value::<NativeSave>(parsed_value) {
        Ok(save) => {
            save.validate()
                .map_err(|err| format!("Salvataggio danneggiato: {err}"))?;
            let meta = save_meta_from_native(&save);
            Ok((
                SaveSlotMeta {
                    slot: stem,
                    saved_at: file_modified_iso(path),
                    meta,
                },
                save,
            ))
        }
        Err(err) => Err(format!(
            "Salvataggio danneggiato: formato non riconosciuto ({err})"
        )),
    }
}

/// Metadata of one save for the slot list. Reads only the envelope; the payload
/// is validated by `read_save_entry` on load. Files without a complete envelope
/// (legacy, truncated, unknown) take the full path and keep its diagnostics.
fn read_slot_meta(path: &Path) -> Result<SaveSlotMeta, String> {
    let envelope = std::fs::read_to_string(path)
        .ok()
        .and_then(|text| serde_json::from_str::<SaveEnvelope>(&text).ok());
    let mut entry = match envelope {
        Some(file) if !meta_is_empty(&file.meta) && file.meta.nation_iso.is_some() => {
            check_save_version(&file.version)?;
            SaveSlotMeta {
                slot: String::new(),
                saved_at: file.saved_at,
                meta: file.meta,
            }
        }
        _ => read_save_entry(path)?.0,
    };
    // Load/delete/export address the file on disk: a copied or renamed save
    // must not be listed under the slot name stored inside it.
    entry.slot = slot_from_path(path);
    Ok(entry)
}

/// Slot list order: newest first, then by name.
pub fn sort_save_slots(slots: &mut [SaveSlotMeta]) {
    slots.sort_by(|left, right| {
        right
            .saved_at
            .cmp(&left.saved_at)
            .then_with(|| left.slot.cmp(&right.slot))
    });
}

/// Scan `dir` for all `*.json` saves, separating valid slots (sorted newest
/// first) from corrupted/incompatible files with user-facing diagnostics (#61).
/// Out-of-range values are reported on load, not here (#104).
pub fn scan_save_slots(dir: &Path) -> SaveScanReport {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return SaveScanReport::default();
    };
    let mut valid = Vec::new();
    let mut invalid = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let is_json = path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
        if !is_json {
            continue;
        }
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("unknown.json")
            .to_string();
        match read_slot_meta(&path) {
            Ok(meta) => valid.push(meta),
            Err(err) => {
                warn!("Corrupted or incompatible save {}: {err}", path.display());
                invalid.push(SaveSlotDiagnostic {
                    slot: slot_from_path(&path),
                    file_name,
                    error: err,
                });
            }
        }
    }
    sort_save_slots(&mut valid);
    invalid.sort_by(|a, b| a.file_name.cmp(&b.file_name));
    SaveScanReport { valid, invalid }
}

/// List all readable `*.json` slots, newest first (ISO timestamp desc, slot asc).
#[cfg(test)]
pub fn list_save_slots(dir: &Path) -> Vec<SaveSlotMeta> {
    scan_save_slots(dir).valid
}

/// Safely delete a single corrupted `.json` filename located directly inside `dir`.
pub fn delete_corrupted_file(dir: &Path, file_name: &str) -> Result<(), String> {
    if file_name.is_empty()
        || file_name.contains('/')
        || file_name.contains('\\')
        || file_name.contains("..")
        || !file_name.to_ascii_lowercase().ends_with(".json")
    {
        return Err("Nome file non valido".into());
    }
    let path = dir.join(file_name);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

/// Export a validated save slot into `backups_dir` as a timestamped backup JSON (#61).
pub fn export_save_backup(
    saves_dir: &Path,
    backups_dir: &Path,
    raw_slot: &str,
) -> Result<PathBuf, String> {
    let slot = sanitize_slot(raw_slot);
    let src = existing_slot_path(saves_dir, raw_slot);
    let (meta, save) = read_save_entry(&src)?;
    let stamp: String = iso8601_now()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .collect();
    let file_name = format!("{slot}_backup_{stamp}.json");
    let dest = backups_dir.join(file_name);
    let wrapped = SaveFile {
        version: SAVE_VERSION.into(),
        slot: meta.slot,
        saved_at: if meta.saved_at.is_empty() {
            iso8601_now()
        } else {
            meta.saved_at
        },
        meta: meta.meta,
        data: save,
    };
    let text = serde_json::to_string_pretty(&wrapped).map_err(|err| err.to_string())?;
    atomic_write(&dest, &text)?;
    Ok(dest)
}

/// List available `.json` backup filenames inside `backups_dir`, newest first.
pub fn list_backup_files(backups_dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(backups_dir) else {
        return Vec::new();
    };
    let mut files: Vec<String> = entries
        .flatten()
        .filter_map(|e| {
            let p = e.path();
            if !p.is_file() {
                return None;
            }
            let is_json = p
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| ext.eq_ignore_ascii_case("json"));
            if !is_json {
                return None;
            }
            p.file_name()?.to_str().map(str::to_string)
        })
        .collect();
    files.sort_by(|a, b| b.cmp(a));
    files
}

/// Import and validate a backup `.json` (from an explicit file path or filename
/// inside `backups_dir`) into `saves_dir` as a multi-slot save (#61).
pub fn import_save_backup(
    source_input: &str,
    backups_dir: &Path,
    saves_dir: &Path,
) -> Result<SaveSlotMeta, String> {
    let trimmed = source_input.trim().trim_matches('"');
    if trimmed.is_empty() {
        return Err("Inserisci il nome di un backup o un percorso file .json".into());
    }
    let direct = PathBuf::from(trimmed);
    let source = if direct.is_file() {
        direct
    } else {
        let in_backups = backups_dir.join(trimmed);
        if in_backups.is_file() {
            in_backups
        } else {
            return Err(format!("File backup non trovato: {trimmed}"));
        }
    };
    let (meta, save) = read_save_entry(&source)?;
    let base_slot = sanitize_slot(&meta.slot);
    // Never clobber an existing slot: append `_imported`, `_imported2`, … on a
    // stem short enough to survive the 64-character slot limit.
    let stem: String = base_slot.chars().take(48).collect();
    let mut target_slot = base_slot;
    let mut attempt = 1u32;
    while save_path_for(saves_dir, &target_slot).exists() {
        target_slot = if attempt == 1 {
            format!("{stem}_imported")
        } else {
            format!("{stem}_imported{attempt}")
        };
        attempt += 1;
    }
    write_save_slot(saves_dir, &target_slot, &save)
}

/// Delete `<dir>/<sanitized slot>.json`. Missing file is not an error (web parity).
pub fn delete_save_slot(dir: &Path, raw_slot: &str) -> Result<(), String> {
    let path = existing_slot_path(dir, raw_slot);
    match std::fs::remove_file(&path) {
        Ok(()) => Ok(()),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(err) => Err(err.to_string()),
    }
}

/// One-time legacy migration of a bare `slot.json` into the wrapper format.
/// Keeps a `.bak` copy; invalid files are left untouched and return `Ok(false)`.
pub fn migrate_legacy_slot(dir: &Path) -> Result<bool, String> {
    let path = dir.join("slot.json");
    if !path.exists() {
        return Ok(false);
    }
    let text = std::fs::read_to_string(&path).map_err(|err| err.to_string())?;
    if serde_json::from_str::<SaveFile>(&text).is_ok() {
        return Ok(false);
    }
    let Ok(save) = serde_json::from_str::<NativeSave>(&text) else {
        warn!(
            "Legacy save {} is not valid JSON; left untouched",
            path.display()
        );
        return Ok(false);
    };
    if let Err(err) = save.validate() {
        warn!(
            "Legacy save {} failed validation ({err}); left untouched",
            path.display()
        );
        return Ok(false);
    }
    let backup = dir.join("slot.json.bak");
    std::fs::copy(&path, &backup).map_err(|err| format!("backup fallito: {err}"))?;
    let saved_at = {
        let mtime = file_modified_iso(&path);
        if mtime.is_empty() {
            iso8601_now()
        } else {
            mtime
        }
    };
    let file = SaveFile {
        version: SAVE_VERSION.into(),
        slot: "slot".into(),
        saved_at,
        meta: save_meta_from_native(&save),
        data: save,
    };
    let wrapped = serde_json::to_string(&file).map_err(|err| err.to_string())?;
    atomic_write(&path, &wrapped)?;
    Ok(true)
}

#[cfg(test)]
mod slot_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    /// Before #244 a dam could stand anywhere on land: those saves still load.
    #[test]
    fn dams_far_from_any_river_survive_in_old_saves() {
        let mut save = sample_save();
        let italy = save.nations.iter_mut().find(|n| n.iso_num == "380");
        let mut data = serde_json::to_value(&*italy.expect("Italy")).expect("json");
        data["plants"].as_array_mut().expect("plants").push(
            serde_json::json!({"kind": "hydro", "capacity_gw": 2.0, "lat": 40.63, "lon": 17.93}),
        );
        let old: NationEconomy = serde_json::from_value(data).expect("old plant");
        *save
            .nations
            .iter_mut()
            .find(|n| n.iso_num == "380")
            .unwrap() = old.clone();
        let text = serde_json::to_string(&save).expect("write");
        let loaded: NativeSave = serde_json::from_str(&text).expect("read");
        loaded.validate().expect("still valid");
        let dam = loaded.nations.iter().find(|n| n.iso_num == "380").unwrap();
        assert_eq!(dam, &old);
        let dam = dam.plant_infos().pop().expect("dam");
        assert_eq!((dam.lat, dam.lon), (Some(40.63), Some(17.93)));
        assert_eq!(
            crate::rivers::nearest_river(40.63, 17.93, crate::rivers::HYDRO_RANGE_KM, |_, _| true),
            None
        );
    }

    fn sample_save() -> NativeSave {
        NativeSave {
            day: 30,
            hour: 0,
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
            nexus: NexusState::default(),
            rng_state: 7,
            player_iso: "380".into(),
            news: Vec::new(),
            news_items: Vec::new(),
            nations: world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        }
    }

    fn temp_dir(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("geonexus-saves-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    /// Issue #101: reloading continues the sequence, it does not restart or reroll it.
    #[test]
    fn loading_continues_the_random_sequence_and_old_saves_get_a_seed() {
        let dir = temp_dir("rng");
        let mut live = SimRng::from_state(2026);
        for _ in 0..50 {
            live.roll();
        }
        let mut save = sample_save();
        save.rng_state = live.state();
        write_save_slot(&dir, "rng", &save).expect("write");
        let (_, loaded) = read_save_entry(&save_path_for(&dir, "rng")).expect("read");
        let mut resumed = SimRng::from_state(loaded.rng_state);
        for _ in 0..200 {
            assert_eq!(live.roll(), resumed.roll());
        }
        let mut old = serde_json::to_value(&save).expect("json");
        old.as_object_mut().expect("object").remove("rng_state");
        let old: NativeSave = serde_json::from_value(old).expect("old save");
        assert_eq!(old.rng_state, 0);
        assert_ne!(SimRng::from_state(old.rng_state).state(), 0);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Annex Austria and live through two month-ends: the vanished state must stay
    /// empty and the game must still be saveable.
    #[test]
    fn game_stays_saveable_after_an_annexation() {
        let dir = temp_dir("annexed");
        let mut save = sample_save();
        let mut clock = GameClock { day: 0 };
        let mut climate = ClimateState::default();
        crate::war::apply_treaty_to_nations(
            &mut save.nations,
            &mut save.intel,
            &mut save.wars.aftermath,
            "380",
            "040",
            crate::war::TreatyTerm::Annexation,
            true,
        );
        for _ in 0..61 {
            crate::economy::advance_world(
                "380",
                &mut clock,
                &mut save.market,
                &mut climate,
                &mut save.wars,
                &mut save.nations,
                &mut save.intel,
                &mut save.diplomacy,
                &mut save.campaign,
                &mut save.events,
                &mut || 0.5,
            );
        }
        save.day = clock.day;
        // Halfway through the integration, then once nothing is left to move.
        write_save_slot(&dir, "integrating", &save).expect("save while integrating");
        read_save_entry(&save_path_for(&dir, "integrating")).expect("load");
        let left = save.wars.aftermath.held[0].months_left;
        assert!(left > 0);
        for _ in 0..left {
            crate::peace::settle_month(
                &mut save.wars,
                &mut save.nations,
                &mut save.intel,
                "380",
                clock.day,
            );
        }
        let austria = save
            .nations
            .iter()
            .find(|nation| nation.iso_num == "040")
            .expect("Austria");
        assert!(austria.is_annexed());
        assert_eq!(austria.gdp_b, 0.0);
        assert_eq!(austria.population_m, 0.0);
        assert!(austria.politicians.is_empty());

        write_save_slot(&dir, "annexed", &save).expect("save after annexation");
        let (_, loaded) = read_save_entry(&save_path_for(&dir, "annexed")).expect("load");
        assert_eq!(loaded.day, 61);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn importing_twice_never_overwrites_a_slot() {
        let dir = temp_dir("import-twice");
        let backups = dir.join("backups");
        let long = "x".repeat(64);
        for slot in ["partita", long.as_str()] {
            write_save_slot(&dir, slot, &sample_save()).expect("write");
            let backup = export_save_backup(&dir, &backups, slot).expect("export");
            let source = backup.to_str().expect("utf8 path");
            let first = import_save_backup(source, &backups, &dir).expect("first");
            let second = import_save_backup(source, &backups, &dir).expect("second");
            assert_ne!(first.slot, slot);
            assert_ne!(second.slot, slot);
            assert_ne!(first.slot, second.slot);
        }
        assert_eq!(list_save_slots(&dir).len(), 6);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn copied_save_is_listed_under_its_own_file_name() {
        let dir = temp_dir("copied");
        write_save_slot(&dir, "originale", &sample_save()).expect("write");
        std::fs::copy(
            save_path_for(&dir, "originale"),
            save_path_for(&dir, "copia"),
        )
        .expect("copy");
        let mut slots: Vec<String> = list_save_slots(&dir).into_iter().map(|m| m.slot).collect();
        slots.sort();
        assert_eq!(slots, ["copia", "originale"]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn explorer_copy_can_be_read_and_deleted_without_touching_the_original() {
        let dir = temp_dir("explorer_copy");
        write_save_slot(&dir, "originale", &sample_save()).expect("write");
        let copy = dir.join("originale - Copia.json");
        std::fs::copy(save_path_for(&dir, "originale"), &copy).expect("copy");

        let path = existing_slot_path(&dir, "originale - Copia");
        assert_eq!(path, copy);
        assert!(read_save_entry(&path).is_ok());
        delete_save_slot(&dir, "originale - Copia").expect("delete");
        assert!(!copy.exists());
        assert!(save_path_for(&dir, "originale").exists());

        // A slot name can never address a file outside the saves folder.
        let nested = dir.join("saves");
        std::fs::create_dir_all(&nested).expect("nested");
        assert_eq!(
            existing_slot_path(&nested, "../originale"),
            save_path_for(&nested, "___originale")
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saved_timestamp_survives_non_ascii_text() {
        // Byte 11 falls inside the two-byte `è`.
        let odd = "2026-12-25Tèè:45:10Z";
        assert_eq!(format_saved_timestamp(odd), odd);
        let shifted = "2026-12-25T1è3:45:10Z";
        assert_eq!(format_saved_timestamp(shifted), shifted);
    }

    #[test]
    fn sanitize_slot_matches_web_cases() {
        assert_eq!(sanitize_slot("italia_2028"), "italia_2028");
        assert_eq!(sanitize_slot("a/b c"), "a_b_c");
        assert_eq!(sanitize_slot("../x"), "___x");
        assert_eq!(sanitize_slot(""), "autosave");
        assert_eq!(sanitize_slot(&"x".repeat(100)).len(), 64);
        assert_eq!(sanitize_slot(&"x".repeat(100)), "x".repeat(64));
        // Windows reserved device names are hardened with a leading underscore.
        assert_eq!(sanitize_slot("CON"), "_CON");
        assert_eq!(sanitize_slot("com1"), "_com1");
        assert_eq!(sanitize_slot("LPT9"), "_LPT9");
        assert_eq!(sanitize_slot("CONSOLE"), "CONSOLE");
    }

    #[test]
    fn meta_matches_web_build_save_meta() {
        let mut save = sample_save();
        save.campaign.player_government = false;
        let meta = save_meta_from_native(&save);
        let italy = save
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(meta.nation_name, italy.name);
        assert_eq!(meta.nation_flag, None);
        assert_eq!(meta.date_str, "31 Gen 2026");
        assert_eq!(meta.gdp_b, italy.gdp_b);
        assert_eq!(meta.role, "opposition");

        save.day = 0;
        save.campaign.player_government = true;
        let meta = save_meta_from_native(&save);
        assert_eq!(meta.date_str, "01 Gen 2026");
        assert_eq!(meta.role, "government");

        let json = serde_json::to_value(&meta).expect("meta json");
        assert!(json.get("nationFlag").is_none());
        assert!(json.get("dateStr").is_some());
        assert!(json.get("gdpB").is_some());
    }

    #[test]
    fn iso_timestamps_match_known_dates() {
        assert_eq!(iso8601_from_unix(0), "1970-01-01T00:00:00Z");
        assert_eq!(iso8601_from_unix(1_767_225_600), "2026-01-01T00:00:00Z");
        assert_eq!(
            iso8601_from_unix(1_767_225_600 + 357 * 86_400 + 12 * 3600 + 34 * 60 + 56),
            "2026-12-24T12:34:56Z"
        );
        let now = iso8601_now();
        assert!(now.ends_with('Z') && now.len() == 20, "{now}");
    }

    #[test]
    fn write_list_load_roundtrip_and_order_by_saved_at() {
        let dir = temp_dir("roundtrip");
        let mut first = sample_save();
        first.day = 10;
        let mut second = sample_save();
        second.day = 42;
        let one = write_save_slot(&dir, "partita_1", &first).expect("write 1");
        std::thread::sleep(std::time::Duration::from_millis(1100));
        let two = write_save_slot(&dir, "a/b c", &second).expect("write 2");
        assert_eq!(one.slot, "partita_1");
        assert_eq!(two.slot, "a_b_c");
        assert_eq!(two.meta.date_str, "12 Feb 2026");
        assert!(save_path_for(&dir, "partita_1").exists());
        assert!(save_path_for(&dir, "a_b_c").exists());

        let list = list_save_slots(&dir);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].slot, "a_b_c", "newest first");
        assert_eq!(list[1].slot, "partita_1");
        assert_eq!(list[0].meta.nation_name, "Italia");

        let path = save_path_for(&dir, "partita_1");
        let (meta, loaded) = read_save_entry(&path).expect("read");
        assert_eq!(meta.slot, "partita_1");
        assert_eq!(meta.meta.date_str, "11 Gen 2026");
        assert_eq!(loaded.day, 10);
        assert_eq!(loaded.nations.len(), first.nations.len());
        assert_eq!(loaded.player_iso, first.player_iso);
        let italy_loaded = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        let italy_first = first
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy_loaded.gdp_b, italy_first.gdp_b);
        assert_eq!(
            italy_loaded.politicians.len(),
            italy_first.politicians.len()
        );
        assert_eq!(loaded.market.prices, first.market.prices);
        assert_eq!(loaded.wars.fronts.len(), first.wars.fronts.len());

        // The on-disk payload is the web wrapper, compact JSON.
        let raw = std::fs::read_to_string(&path).expect("raw");
        let value: serde_json::Value = serde_json::from_str(&raw).expect("json");
        assert_eq!(value["version"], "1.1.0");
        assert_eq!(value["slot"], "partita_1");
        assert_eq!(value["meta"]["nationName"], "Italia");
        assert!(value["data"]["nations"].is_array());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn overwrite_same_slot_and_delete() {
        let dir = temp_dir("overwrite");
        let mut save = sample_save();
        write_save_slot(&dir, "slot_a", &save).expect("write");
        save.day = 99;
        let updated = write_save_slot(&dir, "slot_a", &save).expect("overwrite");
        assert_eq!(updated.meta.date_str, "10 Apr 2026");
        let list = list_save_slots(&dir);
        assert_eq!(list.len(), 1);
        let (_, loaded) = read_save_entry(&save_path_for(&dir, "slot_a")).expect("read");
        assert_eq!(loaded.day, 99);

        delete_save_slot(&dir, "slot_a").expect("delete");
        assert!(!save_path_for(&dir, "slot_a").exists());
        assert!(list_save_slots(&dir).is_empty());
        // Deleting a missing slot is not an error.
        delete_save_slot(&dir, "slot_a").expect("delete missing");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn corrupted_and_invalid_saves_are_skipped_or_rejected() {
        let dir = temp_dir("corrupt");
        std::fs::write(dir.join("broken.json"), "{not json").expect("write broken");
        let mut invalid = sample_save();
        invalid.day = 200_001;
        let text = serde_json::to_string(&invalid).expect("encode invalid");
        std::fs::write(dir.join("invalid.json"), text).expect("write invalid");
        let good = write_save_slot(&dir, "good", &sample_save()).expect("write good");

        let list = list_save_slots(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], good);

        let err = read_save_entry(&dir.join("broken.json")).unwrap_err();
        assert_eq!(err, "Salvataggio danneggiato: JSON non valido");
        let err = read_save_entry(&dir.join("invalid.json")).unwrap_err();
        assert!(err.starts_with("Salvataggio danneggiato:"), "{err}");
        let err = read_save_entry(&dir.join("missing.json")).unwrap_err();
        assert_eq!(err, "Salvataggio non trovato");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tampered_wrapper_fails_validation_before_writing() {
        let dir = temp_dir("tampered");
        let mut save = sample_save();
        save.day = 200_001;
        let err = write_save_slot(&dir, "bad", &save).unwrap_err();
        assert!(err.starts_with("Salvataggio non valido:"), "{err}");
        assert!(!save_path_for(&dir, "bad").exists());

        let mut valid = sample_save();
        let meta = write_save_slot(&dir, "wrapped", &valid).expect("write");
        let path = save_path_for(&dir, &meta.slot);
        let raw = std::fs::read_to_string(&path).expect("read");
        let mut value: serde_json::Value = serde_json::from_str(&raw).expect("json");
        value["data"]["day"] = serde_json::json!(200_001);
        std::fs::write(&path, serde_json::to_string(&value).expect("encode")).expect("write");
        let err = read_save_entry(&path).unwrap_err();
        assert!(err.starts_with("Salvataggio danneggiato:"), "{err}");
        // The list reads the envelope only: the bad value is reported on load.
        assert_eq!(list_save_slots(&dir), vec![meta]);
        valid.day = 1;
        let _ = valid;
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn slot_list_reports_truncated_and_incompatible_wrappers() {
        let dir = temp_dir("envelope");
        let good = write_save_slot(&dir, "good", &sample_save()).expect("write");
        let text = std::fs::read_to_string(save_path_for(&dir, "good")).expect("read");
        // Cut inside `data`: the envelope fields themselves are intact.
        std::fs::write(dir.join("cut.json"), &text[..text.len() - 40]).expect("cut");
        let future = text.replacen(SAVE_VERSION, "2.0.0", 1);
        std::fs::write(dir.join("future.json"), future).expect("future");
        // Bare pre-wrapper file and wrapper without metadata: full read as before.
        let bare = serde_json::to_string(&sample_save()).expect("bare");
        std::fs::write(dir.join("bare.json"), bare).expect("bare");
        let mut no_meta: serde_json::Value = serde_json::from_str(&text).expect("json");
        no_meta.as_object_mut().expect("object").remove("meta");
        std::fs::write(dir.join("no_meta.json"), no_meta.to_string()).expect("no meta");

        // Out-of-range values: the player reads the reason in Italian.
        let mut broken = sample_save();
        let italy = broken.nations.iter_mut().find(|n| n.iso_num == "380");
        italy.expect("italy").unemployment_pct = 90.0;
        let broken_path = dir.join("broken.json");
        std::fs::write(&broken_path, serde_json::to_string(&broken).expect("json"))
            .expect("broken");
        assert_eq!(
            read_save_entry(&broken_path).expect_err("out of range"),
            "Salvataggio danneggiato: economia con valori fuori scala: Italia"
        );
        std::fs::remove_file(&broken_path).expect("remove broken");

        let report = scan_save_slots(&dir);
        assert_eq!(report.valid.len(), 3);
        for slot in &report.valid {
            assert_eq!(slot.meta, good.meta, "{}", slot.slot);
        }
        let errors: Vec<_> = report
            .invalid
            .iter()
            .map(|diag| (diag.file_name.as_str(), diag.error.as_str()))
            .collect();
        assert_eq!(errors.len(), 2);
        assert_eq!(
            errors[0],
            ("cut.json", "Salvataggio danneggiato: JSON non valido")
        );
        assert_eq!(errors[1].0, "future.json");
        assert!(errors[1].1.contains("incompatibile"), "{}", errors[1].1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Timing for #104, same process and files: `cargo test --release -- --ignored
    /// --nocapture listing_ten_slots`.
    #[test]
    #[ignore = "manual timing"]
    fn listing_ten_slots_timing() {
        let dir = temp_dir("timing");
        for index in 0..10 {
            write_save_slot(&dir, &format!("slot{index}"), &sample_save()).expect("write");
        }
        let bytes = std::fs::metadata(save_path_for(&dir, "slot0"))
            .expect("metadata")
            .len();
        let median = |run: &dyn Fn()| {
            let mut times: Vec<f64> = (0..15)
                .map(|_| {
                    let start = std::time::Instant::now();
                    run();
                    start.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            times.sort_by(f64::total_cmp);
            (times[7], times[14])
        };
        let full = median(&|| {
            for index in 0..10 {
                read_save_entry(&save_path_for(&dir, &format!("slot{index}"))).expect("read");
            }
        });
        let light = median(&|| assert_eq!(scan_save_slots(&dir).valid.len(), 10));
        println!("10 slots of {bytes} bytes, median/max ms: full {full:?}, envelope {light:?}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn legacy_slot_json_is_read_and_migrated_idempotently() {
        let dir = temp_dir("legacy");
        let save = sample_save();
        let bare = serde_json::to_string_pretty(&save).expect("encode");
        std::fs::write(dir.join("slot.json"), &bare).expect("write legacy");

        // Bare legacy save is listed and loadable even before migration.
        let list = list_save_slots(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].slot, "slot");
        assert_eq!(list[0].meta.nation_name, "Italia");
        let (_, loaded) = read_save_entry(&dir.join("slot.json")).expect("read legacy");
        assert_eq!(loaded.day, save.day);

        assert!(migrate_legacy_slot(&dir).expect("migrate"));
        assert!(dir.join("slot.json.bak").exists());
        let wrapped_text = std::fs::read_to_string(dir.join("slot.json")).expect("wrapped");
        let wrapped: SaveFile = serde_json::from_str(&wrapped_text).expect("wrapper json");
        assert_eq!(wrapped.version, "1.1.0");
        assert_eq!(wrapped.slot, "slot");
        assert_eq!(wrapped.data.day, save.day);
        assert!(!wrapped.saved_at.is_empty());
        let list = list_save_slots(&dir);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].slot, "slot");

        // Idempotent: already wrapped is left untouched.
        assert!(!migrate_legacy_slot(&dir).expect("second migrate"));
        assert_eq!(
            std::fs::read_to_string(dir.join("slot.json")).expect("unchanged"),
            wrapped_text
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_legacy_slot_is_left_untouched() {
        let dir = temp_dir("legacy-invalid");
        let path = dir.join("slot.json");
        let broken = "{\"day\": 200001}";
        std::fs::write(&path, broken).expect("write");
        assert!(!migrate_legacy_slot(&dir).expect("migrate invalid"));
        assert_eq!(std::fs::read_to_string(&path).expect("untouched"), broken);
        assert!(!dir.join("slot.json.bak").exists());

        let mut invalid = sample_save();
        invalid.player_iso = "999".into();
        let text = serde_json::to_string(&invalid).expect("encode");
        std::fs::write(&path, &text).expect("write invalid");
        assert!(!migrate_legacy_slot(&dir).expect("migrate invalid save"));
        assert_eq!(std::fs::read_to_string(&path).expect("untouched"), text);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_directory_lists_nothing_and_migration_is_noop() {
        let dir = temp_dir("missing").join("nested");
        assert!(list_save_slots(&dir).is_empty());
        assert!(!migrate_legacy_slot(&dir).expect("noop migration"));
    }

    #[test]
    fn reset_opening_world_restores_fresh_2026_state() {
        use crate::game::{ClockSpeed, GameClock, GameSpeed};
        use crate::news::NewsLog;

        let mut clock = GameClock { day: 137 };
        let mut time_speed = ClockSpeed {
            speed: GameSpeed::X8,
            hour: 14,
            carry_secs: 0.06,
        };
        let mut market = GlobalMarket {
            prices: [250.0, 108.0, 104.0, 103.0, 100.0, 105.0, 100.0, 112.0],
            oil_shock: 1.15,
            ..GlobalMarket::default()
        };
        let mut climate = ClimateState {
            co2_ppm: 512.0,
            warming_c: 1.8,
            reference_emission_mt: 44.0,
        };
        let mut wars = ActiveWars::with_fronts(Vec::new());
        let mut intel = IntelState::default();
        intel.add_sanction("380", "840");
        intel.shift_relation("380", "840", -70.0);
        let mut diplomacy = DiplomacyState {
            treaties: Vec::new(),
            proposals: Vec::new(),
            exchanges: 0,
            exchange_log: Vec::new(),
            summit_cooldowns: Default::default(),
            aid_ready: Default::default(),
            eu_federation_progress: 88.0,
            eu_federated: true,
            initiative: Default::default(),
        };
        let mut campaign = CampaignState {
            player_government: false,
            active: true,
            funds_m: 0.5,
            momentum: 9.0,
            ..Default::default()
        };
        let mut events = EventState {
            last_event_day: 95,
            solar_storm_days: 3,
            recent_ids: vec!["old".into()],
            pending: None,
            ..Default::default()
        };
        let mut mandate = MandateState {
            baseline_plants: 9,
            streak: 4,
            outcome: Some("vecchio esito".into()),
            ..Default::default()
        };
        let mut news = NewsLog::default();
        news.push(120, "notizia vecchia".into());

        let mut nations: Vec<NationEconomy> = world_isos().filter_map(economy_for).collect();
        for nation in nations.iter_mut() {
            if nation.iso_num == "380" {
                nation.gdp_b = 9999.0;
                nation.treasury_b = 1234.5;
                nation.occupied = true;
                nation.occupation = Some(crate::war::OccupationKind::Occupied);
                nation.controller_iso = "840".into();
                nation.alliances.clear();
                nation.law_ids.push("old_law".into());
                nation.politicians.clear();
            }
            if nation.iso_num == "804" {
                nation.occupied = false;
                nation.occupation = None;
                nation.controller_iso.clear();
            }
        }

        reset_opening_world_as(
            "380",
            true,
            &mut clock,
            &mut time_speed,
            &mut market,
            &mut climate,
            &mut wars,
            &mut intel,
            &mut diplomacy,
            &mut campaign,
            &mut events,
            &mut mandate,
            &mut news,
            &mut nations,
        );

        assert_eq!(clock.day, 0);
        assert_eq!(time_speed, ClockSpeed::default());
        assert_eq!(news.items.len(), 5);
        assert_eq!(news.structured_items().len(), 5);
        assert_eq!(news.structured_items().last().unwrap().category, "energy");
        assert_eq!(news.structured_items().last().unwrap().severity, "warning");
        assert!(news.items.last().unwrap().1.contains("98%"));
        assert!(news.items[3].1.contains("113 punti"));
        assert_eq!(market, GlobalMarket::default());
        assert_eq!(market.oil_shock, 5.0);
        assert_eq!(climate, ClimateState::default());
        assert_eq!(wars, ActiveWars::default());
        assert_eq!(intel, IntelState::default());
        assert_eq!(campaign, CampaignState::default());
        assert_eq!(events, EventState::default());
        assert_eq!(mandate, MandateState::default());

        // Diplomacy opening restored: EU 22% / not federated, 12 treaties,
        // proposal rebuilt for the default player.
        assert_eq!(diplomacy.eu_federation_progress, 22.0);
        assert!(!diplomacy.eu_federated);
        assert_eq!(diplomacy.treaties.len(), 12);
        assert_eq!(diplomacy.proposals.len(), 1);
        assert_eq!(diplomacy.proposals[0].to_iso, "380");
        assert_eq!(diplomacy.proposals[0].expires_day, 90);

        // RU-UA opening front is back with the web start day.
        let front = wars
            .fronts
            .iter()
            .find(|front| front.attacker == "643" && front.defender == "804")
            .expect("opening RU-UA front");
        assert_eq!(front.start_day, -1407);

        // Economies are re-seeded from the 2026 asset (no carried-over values).
        assert_eq!(nations.len(), world_isos().count());
        let italy_seed = economy_for("380").expect("Italy seed");
        let italy = nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy.gdp_b, italy_seed.gdp_b);
        assert_ne!(italy.gdp_b, 9999.0);
        assert_eq!(italy.treasury_b, italy_seed.treasury_b);
        assert_eq!(italy.controller_iso, italy_seed.controller_iso);
        assert_eq!(italy.alliances, italy_seed.alliances);
        assert_eq!(italy.law_ids, italy_seed.law_ids);
        assert_eq!(italy.politicians.len(), italy_seed.politicians.len());
        assert!(!italy.occupied);
        // Day-0 synced pipeline (not the raw seed): live KPIs match the web.
        assert_eq!(italy.energy_reserve_ratio, 0.98);
        assert_eq!(italy.spread_bps, 113.37);
        assert_eq!(italy.monthly_balance_b, -7.28);
        assert_eq!(italy.electricity_price_idx, 120.95);
        let last_history = italy.history.last().expect("history");
        assert_eq!(last_history.energy_ratio_pct, 98.0);
        assert_eq!(last_history.monthly_balance_b, -7.28);
        let ukraine = nations
            .iter()
            .find(|nation| nation.iso_num == "804")
            .expect("Ukraine");
        let ukraine_seed = economy_for("804").expect("Ukraine seed");
        assert_eq!(ukraine.controller_iso, ukraine_seed.controller_iso);
        assert_eq!(ukraine.occupied, ukraine_seed.occupied);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, world_isos, ClimateState, GlobalMarket};

    #[test]
    fn autosave_slots_rotate_without_touching_manual_slots() {
        assert_eq!(autosave_slot_for_day(0), "autosave_1");
        assert_eq!(autosave_slot_for_day(30), "autosave_2");
        assert_eq!(autosave_slot_for_day(60), "autosave_3");
        assert_eq!(autosave_slot_for_day(90), "autosave_1");
        assert_ne!(autosave_slot_for_day(30), "partita_1");
    }

    fn sample_save() -> NativeSave {
        NativeSave {
            day: 31,
            hour: 0,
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
            nexus: NexusState::default(),
            rng_state: 7,
            player_iso: "380".into(),
            news: Vec::new(),
            news_items: Vec::new(),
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

#[cfg(test)]
mod b3_save_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    fn sample_save() -> NativeSave {
        NativeSave {
            day: 31,
            hour: 0,
            market: GlobalMarket::default(),
            climate: SavedClimate {
                co2_ppm: 427.2,
                warming_c: 0.0,
                reference_emission_mt: 0.0,
            },
            wars: crate::war::ActiveWars::default(),
            intel: IntelState::default(),
            diplomacy: crate::diplomacy::DiplomacyState::default(),
            campaign: crate::campaign::CampaignState::default(),
            events: EventState::default(),
            mandate: MandateState::default(),
            nexus: NexusState::default(),
            rng_state: 7,
            player_iso: "380".into(),
            news: Vec::new(),
            news_items: Vec::new(),
            nations: world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        }
    }

    #[test]
    fn old_save_without_eu_history_and_instrument_fields_gets_web_defaults() {
        let save = sample_save();
        let mut value = serde_json::to_value(&save).expect("encode");
        let object = value.as_object_mut().expect("object");
        let diplomacy = object
            .get_mut("diplomacy")
            .and_then(|value| value.as_object_mut())
            .expect("diplomacy");
        diplomacy.remove("eu_federation_progress");
        diplomacy.remove("eu_federated");
        let campaign = object
            .get_mut("campaign")
            .and_then(|value| value.as_object_mut())
            .expect("campaign");
        campaign.remove("player_government");
        let nations = object
            .get_mut("nations")
            .and_then(|value| value.as_array_mut())
            .expect("nations");
        for nation in nations {
            let nation = nation.as_object_mut().expect("nation");
            for key in [
                "monthly_revenue_b",
                "monthly_expense_b",
                "monthly_interest_b",
                "history",
                "causal_log",
            ] {
                nation.remove(key);
            }
            let parties = nation
                .get_mut("parties")
                .and_then(|value| value.as_array_mut())
                .expect("parties");
            for party in parties {
                party.as_object_mut().expect("party").remove("color");
            }
        }
        let loaded: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded.validate().expect("valid old save");
        assert_eq!(
            loaded.diplomacy.eu_federation_progress,
            crate::diplomacy::opening_eu_progress()
        );
        assert_eq!(loaded.diplomacy.eu_federation_progress, 22.0);
        assert!(!loaded.diplomacy.eu_federated);
        assert!(loaded.campaign.player_government);
        let italy = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert!(italy.history.is_empty());
        assert!(italy.causal_log.is_empty());
        assert_eq!(italy.monthly_revenue_b, 0.0);
        assert_eq!(italy.active_research, 0);
        assert!(loaded.wars.fronts.iter().all(|f| f.allies.is_empty()));
        assert_eq!(italy.parties[0].display_color(), "#84cc16");
        assert!(loaded.intel.instruments_from("380", "250").is_empty());
    }

    #[test]
    fn save_roundtrip_keeps_eu_progress_sanction_instruments_history_and_causal_log() {
        let mut save = sample_save();
        save.diplomacy.eu_federation_progress = 61.5;
        save.diplomacy.eu_federated = true;
        save.campaign.player_government = false;
        if let Some(italy) = save.nations.iter_mut().find(|n| n.iso_num == "380") {
            italy.active_research = 2;
        }
        if let Some(front) = save.wars.fronts.first_mut() {
            front.allies = vec!["156".into()];
        }
        save.intel.add_sanction("380", "250");
        save.intel.set_sanction_instruments(
            "380",
            "380",
            "250",
            &[
                crate::intel::SanctionInstrument::Trade,
                crate::intel::SanctionInstrument::Finance,
            ],
        );
        let text = serde_json::to_string(&save).expect("encode");
        let loaded: NativeSave = serde_json::from_str(&text).expect("decode");
        loaded.validate().expect("valid save");
        assert_eq!(loaded.diplomacy.eu_federation_progress, 61.5);
        assert!(loaded.diplomacy.eu_federated);
        assert!(!loaded.campaign.player_government);
        assert_eq!(
            loaded.intel.instruments_from("380", "250"),
            vec![
                crate::intel::SanctionInstrument::Trade,
                crate::intel::SanctionInstrument::Finance
            ]
        );
        let italy = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy.history.len(), 6);
        assert_eq!(italy.causal_log.len(), 3);
        assert_eq!(italy.monthly_revenue_b, 88.01);
        assert_eq!(italy.active_research, 2);
        assert_eq!(
            loaded.wars.fronts.first().map(|f| f.allies.clone()),
            Some(vec!["156".into()])
        );
    }

    /// Games where the old alliance action gave a bloc away load as they are, and
    /// a new bilateral alliance survives a save (#129).
    #[test]
    fn blocs_of_old_saves_and_new_alliances_survive_loading() {
        let mut save = sample_save();
        for nation in &mut save.nations {
            if nation.iso_num == "840" {
                nation.add_alliance("UE");
            }
        }
        save.diplomacy.treaties.push(crate::diplomacy::Treaty {
            kind: crate::diplomacy::TreatyKind::Alliance,
            a: "380".into(),
            b: "840".into(),
            level: 1,
            expires_day: 1080,
            active: true,
        });
        let text = serde_json::to_string(&save).expect("encode");
        let loaded: NativeSave = serde_json::from_str(&text).expect("decode");
        loaded.validate().expect("valid");
        let usa = loaded.nations.iter().find(|n| n.iso_num == "840").unwrap();
        assert!(usa.has_alliance("UE"));
        assert!(crate::diplomacy::are_allied(
            &loaded.diplomacy,
            "840",
            "380"
        ));
    }

    #[test]
    fn old_save_without_defense_fields_defaults_posture_and_priority() {
        let mut save = sample_save();
        for nation in &mut save.nations {
            if nation.iso_num == "380" {
                nation.defense_posture = crate::war::DefensePosture::Readiness;
                nation.defense_priority = crate::war::DefensePriority::Sea;
            }
        }
        let mut value = serde_json::to_value(&save).expect("encode");
        let nations = value
            .as_object_mut()
            .expect("object")
            .get_mut("nations")
            .and_then(|value| value.as_array_mut())
            .expect("nations");
        for nation in nations {
            let nation = nation.as_object_mut().expect("nation");
            nation.remove("defense_posture").expect("posture field");
            nation.remove("defense_priority").expect("priority field");
            nation.remove("pending_posture").expect("pending field");
        }
        value["diplomacy"]
            .as_object_mut()
            .expect("diplomacy")
            .remove("aid_ready")
            .expect("aid wait field");
        let loaded: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded.validate().expect("valid old save");
        let italy = loaded
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(
            italy.defense_posture,
            <crate::war::DefensePosture as Default>::default()
        );
        assert_eq!(
            italy.defense_priority,
            <crate::war::DefensePriority as Default>::default()
        );

        let text = serde_json::to_string(&save).expect("encode current save");
        let roundtrip: NativeSave = serde_json::from_str(&text).expect("decode current save");
        let italy = roundtrip
            .nations
            .iter()
            .find(|nation| nation.iso_num == "380")
            .expect("Italy");
        assert_eq!(italy.defense_posture, crate::war::DefensePosture::Readiness);
        assert_eq!(italy.defense_priority, crate::war::DefensePriority::Sea);
    }

    #[test]
    fn old_save_without_p3_fields_defaults_and_roundtrips() {
        let mut save = sample_save();
        if let Some(italy) = save.nations.iter_mut().find(|n| n.iso_num == "380") {
            italy.coalition_cohesion = 62.5;
            italy.active_bill = Some(crate::laws::ActiveBill {
                full_cp: 0.0,
                law_id: "tax_wedge_cut".into(),
                started_day: 10,
                days_left: 12,
                total_days: 16,
                concessions: false,
                negotiated_parties: vec!["it_pd".into()],
                seed: 77,
                deposit_cp: 6.0,
            });
        }
        save.mandate.promises = crate::mandate::preview_opening_promises(
            save.nations.iter().find(|n| n.iso_num == "380").unwrap(),
            true,
        );

        let mut value = serde_json::to_value(&save).expect("encode");
        let object = value.as_object_mut().expect("object");
        if let Some(mandate) = object.get_mut("mandate").and_then(|v| v.as_object_mut()) {
            for key in [
                "promises",
                "baseline_spread",
                "baseline_unemployment",
                "baseline_services",
                "pending_quarterly_report",
                "quarterly_baseline",
                "last_quarterly_day",
            ] {
                mandate.remove(key);
            }
        }
        for nation in object
            .get_mut("nations")
            .and_then(|v| v.as_array_mut())
            .expect("nations")
        {
            let map = nation.as_object_mut().expect("nation");
            map.remove("coalition_cohesion");
            map.remove("active_bill");
        }
        let loaded_old: NativeSave = serde_json::from_value(value).expect("decode old save");
        loaded_old.validate().expect("valid old save");
        let italy_old = loaded_old
            .nations
            .iter()
            .find(|n| n.iso_num == "380")
            .expect("italy");
        assert_eq!(italy_old.coalition_cohesion, 78.0);
        assert!(italy_old.active_bill.is_none());
        assert!(loaded_old.mandate.promises.is_empty());

        let encoded = serde_json::to_string(&save).expect("encode roundtrip");
        let roundtrip: NativeSave = serde_json::from_str(&encoded).expect("decode roundtrip");
        roundtrip.validate().expect("valid roundtrip");
        let italy_rt = roundtrip
            .nations
            .iter()
            .find(|n| n.iso_num == "380")
            .expect("italy");
        assert_eq!(italy_rt.coalition_cohesion, 62.5);
        assert_eq!(
            italy_rt.active_bill.as_ref().map(|b| b.law_id.as_str()),
            Some("tax_wedge_cut")
        );
        assert_eq!(roundtrip.mandate.promises.len(), 3);
    }

    #[test]
    fn scan_reports_corrupted_and_incompatible_saves_while_sorting_valid_ones() {
        let dir = std::env::temp_dir().join(format!("geonexus-scan-diag-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("temp dir");

        let save = NativeSave {
            day: 12,
            hour: 0,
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
            nexus: NexusState::default(),
            rng_state: 7,
            player_iso: "380".into(),
            news: Vec::new(),
            news_items: Vec::new(),
            nations: crate::economy::world_isos()
                .map(|iso| crate::economy::economy_for(iso).expect(iso))
                .collect(),
        };
        let _ = write_save_slot(&dir, "valido", &save).expect("write valid");
        std::fs::write(dir.join("rotto.json"), "{ invalid json").expect("write bad json");
        std::fs::write(
            dir.join("futuro.json"),
            r#"{"version":"2.0.0","slot":"futuro","savedAt":"2026-12-25T10:00:00Z","data":{}}"#,
        )
        .expect("write future version");

        let report = scan_save_slots(&dir);
        assert_eq!(report.valid.len(), 1);
        assert_eq!(report.valid[0].slot, "valido");
        assert_eq!(report.valid[0].meta.nation_iso.as_deref(), Some("380"));
        assert_eq!(report.invalid.len(), 2);
        let future_diag = report
            .invalid
            .iter()
            .find(|d| d.file_name == "futuro.json")
            .expect("future diag");
        assert!(
            future_diag.error.contains("incompatibile"),
            "{}",
            future_diag.error
        );
        let bad_diag = report
            .invalid
            .iter()
            .find(|d| d.file_name == "rotto.json")
            .expect("bad diag");
        assert!(
            bad_diag.error.contains("JSON non valido"),
            "{}",
            bad_diag.error
        );

        // Export and import backup roundtrip (#61)
        let backups = dir.join("backups");
        let exported = export_save_backup(&dir, &backups, "valido").expect("export");
        assert!(exported.is_file());
        let listed = list_backup_files(&backups);
        assert_eq!(listed.len(), 1);
        let imported = import_save_backup(&listed[0], &backups, &dir).expect("import");
        assert_eq!(imported.slot, "valido_imported");
        assert_eq!(
            format_saved_timestamp_with_offset("2026-12-25T23:45:10Z", 0),
            "25/12/2026 23:45"
        );
        assert_eq!(
            format_saved_timestamp_with_offset("2026-12-31T10:57:00Z", 3_600),
            "31/12/2026 11:57"
        );
        assert_eq!(
            format_saved_timestamp_with_offset("2026-12-31T23:30:00Z", 3_600),
            "01/01/2027 00:30"
        );
        assert_eq!(
            format_saved_timestamp_with_offset("2026-01-01T01:15:00Z", -18_000),
            "31/12/2025 20:15"
        );
        // Save dir must live outside native/target/ (#184).
        let dir_str = save_dir().to_string_lossy().replace('\\', "/");
        assert!(
            !dir_str.contains("/target/"),
            "save_dir must not be inside target/: {dir_str}"
        );
        // Shared GDP formatting between HUD and save metadata (#184).
        let mut gdp_save = sample_save();
        if let Some(it) = gdp_save.nations.iter_mut().find(|n| n.iso_num == "380") {
            it.gdp_b = 2374.6;
        }
        let gdp_meta = save_meta_from_native(&gdp_save);
        assert_eq!(crate::economy::format_billions(gdp_meta.gdp_b), "$2.37T");
        assert_eq!(
            crate::economy::format_billions(gdp_meta.gdp_b),
            crate::economy::format_billions(2374.6)
        );
        // Legacy migration copies without overwriting existing slots.
        let leg = dir.join("legacy-src");
        let dst = dir.join("legacy-dst");
        write_save_slot(&leg, "vecchia", &sample_save()).expect("legacy write");
        assert_eq!(migrate_saves_from_dir(&leg, &dst), 1);
        assert_eq!(migrate_saves_from_dir(&leg, &dst), 0);

        // Legacy saves carrying removed CP fields load cleanly and drop them on re-save (#267).
        let legacy_path = save_path_for(&dir, "legacy_cp");
        let base_save = sample_save();
        let mut raw_val = serde_json::to_value(&base_save).expect("to value");
        if let Some(n0) = raw_val["nations"].as_array_mut().and_then(|a| a.get_mut(0)) {
            n0["political_capital"] = serde_json::json!(65.0);
            n0["cab_political_capital"] = serde_json::json!(1.5);
        }
        std::fs::write(
            &legacy_path,
            serde_json::to_string(&raw_val).expect("serialize legacy cp"),
        )
        .expect("write legacy cp");
        let (_, reloaded_cp) = read_save_entry(&legacy_path).expect("load legacy cp save");
        let re_json = serde_json::to_string(&reloaded_cp).expect("re-serialize");
        assert!(!re_json.contains("\"political_capital\""));
        assert!(!re_json.contains("\"cab_political_capital\""));

        delete_corrupted_file(&dir, "rotto.json").expect("delete corrupted");
        assert!(!dir.join("rotto.json").exists());
        assert!(delete_corrupted_file(&dir, "../evil.json").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Issue #103: a loaded game is the same game.
#[cfg(test)]
mod exact_reload_tests {
    use super::*;
    use crate::nexus::ScenarioId;
    use crate::sim::{advance_day, harness::Run, WorldDay};
    use bevy::ecs::system::{RunSystemOnce, SystemParam};
    use serde_json::Value;

    /// Everything a save must hold, as the game keeps it.
    #[derive(SystemParam)]
    struct Live<'w, 's> {
        player: ResMut<'w, PlayerNation>,
        clock: ResMut<'w, GameClock>,
        market: ResMut<'w, GlobalMarket>,
        climate: ResMut<'w, ClimateState>,
        wars: ResMut<'w, ActiveWars>,
        intel: ResMut<'w, IntelState>,
        diplomacy: ResMut<'w, DiplomacyState>,
        campaign: ResMut<'w, CampaignState>,
        events: ResMut<'w, EventState>,
        mandate: ResMut<'w, MandateState>,
        nexus: ResMut<'w, NexusState>,
        rng: ResMut<'w, SimRng>,
        news: ResMut<'w, NewsLog>,
        nations: Query<'w, 's, (&'static Nation, &'static mut NationEconomy)>,
    }

    fn new_world(nations: Vec<NationEconomy>) -> World {
        let mut world = World::new();
        world.init_resource::<PlayerNation>();
        world.init_resource::<GameClock>();
        world.init_resource::<GlobalMarket>();
        world.init_resource::<ClimateState>();
        world.init_resource::<ActiveWars>();
        world.init_resource::<IntelState>();
        world.init_resource::<DiplomacyState>();
        world.init_resource::<CampaignState>();
        world.init_resource::<EventState>();
        world.init_resource::<MandateState>();
        world.init_resource::<NexusState>();
        world.init_resource::<SimRng>();
        world.init_resource::<NewsLog>();
        for economy in nations {
            let nation = Nation {
                iso_num: economy.iso_num.clone(),
                name: economy.name.clone(),
            };
            world.spawn((nation, economy));
        }
        world
    }

    fn capture(world: &mut World) -> NativeSave {
        world
            .run_system_once(|live: Live| {
                NativeSave::capture(
                    *live.player,
                    &live.clock,
                    14,
                    &live.market,
                    &live.climate,
                    &live.wars,
                    &live.intel,
                    &live.diplomacy,
                    &live.campaign,
                    &live.events,
                    &live.mandate,
                    &live.nexus,
                    &live.rng,
                    &live.news,
                    &live.nations,
                )
            })
            .expect("capture")
    }

    fn load_into(world: &mut World, save: NativeSave) -> Result<(), String> {
        world
            .run_system_once(move |mut live: Live| {
                save.apply(
                    &mut live.player,
                    &mut live.clock,
                    &mut live.market,
                    &mut live.climate,
                    &mut live.wars,
                    &mut live.intel,
                    &mut live.diplomacy,
                    &mut live.campaign,
                    &mut live.events,
                    &mut live.mandate,
                    &mut live.nexus,
                    &mut live.rng,
                    &mut live.news,
                    &mut live.nations,
                )
            })
            .expect("system")
    }

    fn load(save: NativeSave) -> World {
        let mut world = new_world(crate::economy::opening_snapshot("380", true).nations);
        load_into(&mut world, save).expect("load");
        world
    }

    /// Days of a passive player who closes every window without choosing.
    fn advance(world: &mut World, days: u32) {
        world
            .run_system_once(move |mut live: Live| {
                let mut nations: Vec<NationEconomy> =
                    live.nations.iter().map(|(_, n)| n.clone()).collect();
                nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
                let rng = &mut *live.rng;
                for _ in 0..days {
                    advance_day(
                        &mut WorldDay {
                            player: live.player.iso(),
                            clock: &mut live.clock,
                            market: &mut live.market,
                            climate: &mut live.climate,
                            wars: &mut live.wars,
                            intel: &mut live.intel,
                            diplomacy: &mut live.diplomacy,
                            campaign: &mut live.campaign,
                            events: &mut live.events,
                            mandate: &mut live.mandate,
                            nexus: &mut live.nexus,
                            nations: &mut nations,
                            news: &mut live.news,
                        },
                        true,
                        &mut || rng.roll(),
                    );
                    live.events.pending = None;
                    live.nexus.pending_call = None;
                    live.mandate.outcome = None;
                }
                for (nation, mut economy) in live.nations.iter_mut() {
                    *economy = nations
                        .iter()
                        .find(|next| next.iso_num == nation.iso_num)
                        .expect("nation")
                        .clone();
                }
            })
            .expect("advance");
    }

    fn differences(path: &str, left: &Value, right: &Value, found: &mut Vec<String>) {
        match (left, right) {
            (Value::Object(a), Value::Object(b)) if a.len() == b.len() => {
                for (key, value) in a {
                    let other = b.get(key).unwrap_or(&Value::Null);
                    differences(&format!("{path}.{key}"), value, other, found);
                }
            }
            (Value::Array(a), Value::Array(b)) if a.len() == b.len() => {
                for (index, (value, other)) in a.iter().zip(b).enumerate() {
                    differences(&format!("{path}[{index}]"), value, other, found);
                }
            }
            _ if left != right => found.push(format!("{path}: {left} -> {right}")),
            _ => {}
        }
    }

    fn assert_same(left: &NativeSave, right: &NativeSave, label: &str) {
        let mut found = Vec::new();
        differences(
            label,
            &serde_json::to_value(left).unwrap(),
            &serde_json::to_value(right).unwrap(),
            &mut found,
        );
        assert!(
            found.is_empty(),
            "{} differences: {:#?}",
            found.len(),
            &found[..found.len().min(12)]
        );
        assert!(left == right, "{label}: a field that is not saved differs");
    }

    #[test]
    fn a_loaded_game_is_equal_and_stays_equal() {
        let dir = std::env::temp_dir().join(format!("geonexus-exact-{}", std::process::id()));
        for iso in ["380", "840", "643"] {
            let run = Run::new(iso, ScenarioId::Sandbox2026, 2026);
            let mut live = new_world(run.nations);
            live.insert_resource(PlayerNation(IsoCode::known(iso).expect("iso")));
            live.insert_resource(run.market);
            live.insert_resource(run.campaign);
            live.insert_resource(run.mandate);
            live.insert_resource(run.nexus);
            live.insert_resource(run.rng);
            advance(&mut live, 75);

            let saved = capture(&mut live);
            write_save_slot(&dir, iso, &saved).expect("write");
            let (_, read) = read_save_entry(&save_path_for(&dir, iso)).expect("read");
            assert_same(&saved, &read, iso);
            assert_eq!(read.hour, 14);

            let mut loaded = load(read);
            assert_same(&saved, &capture(&mut loaded), &format!("{iso} loaded"));
            for days in [1, 14, 60] {
                advance(&mut live, days);
                advance(&mut loaded, days);
                let label = format!("{iso} after {days} more days");
                assert_same(&capture(&mut live), &capture(&mut loaded), &label);
            }
        }
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saves_without_hour_and_structured_news_still_load() {
        let run = Run::new("380", ScenarioId::Sandbox2026, 1);
        let mut live = new_world(run.nations);
        live.insert_resource(run.campaign);
        live.insert_resource(run.mandate);
        advance(&mut live, 31);
        let mut value = serde_json::to_value(capture(&mut live)).unwrap();
        let fields = value.as_object_mut().unwrap();
        assert!(fields.remove("hour").is_some());
        assert!(fields.remove("news_items").is_some());
        let old: NativeSave = serde_json::from_value(value).expect("old save");
        assert_eq!(old.hour, 0);
        let news = old.news.len();
        assert!(news > 0);
        let mut loaded = load(old);
        assert_eq!(loaded.resource::<NewsLog>().structured_items().len(), news);
        assert_eq!(capture(&mut loaded).day, 31);
    }

    /// Issue #108: a load that fails leaves the player and the world as they were.
    #[test]
    fn a_failed_load_changes_neither_the_player_nor_the_world() {
        let run = Run::new("380", ScenarioId::Sandbox2026, 3);
        let mut live = new_world(run.nations);
        live.insert_resource(run.campaign);
        live.insert_resource(run.mandate);
        advance(&mut live, 40);
        let before = capture(&mut live);

        let french = Run::new("250", ScenarioId::Sandbox2026, 4);
        let mut other = new_world(french.nations);
        other.insert_resource(PlayerNation(IsoCode::known("250").expect("France")));
        other.insert_resource(french.campaign);
        other.insert_resource(french.mandate);
        advance(&mut other, 5);
        let good = capture(&mut other);

        let mut unknown_player = good.clone();
        unknown_player.player_iso = "999".into();
        let mut missing_nation = good.clone();
        missing_nation
            .nations
            .retain(|nation| nation.iso_num != "076");
        let mut out_of_range = good.clone();
        out_of_range.nations[0].gdp_b = f64::NAN;
        for (label, broken) in [
            ("unknown player", unknown_player),
            ("missing nation", missing_nation),
            ("out of range", out_of_range),
        ] {
            assert!(load_into(&mut live, broken).is_err(), "{label}");
            assert_eq!(live.resource::<PlayerNation>().iso(), "380", "{label}");
            assert_same(&before, &capture(&mut live), label);
        }
        // An entity the save knows nothing about: found before anything is written.
        let stray = live
            .spawn((
                Nation {
                    iso_num: "999".into(),
                    name: "Test".into(),
                },
                NationEconomy::default(),
            ))
            .id();
        assert!(load_into(&mut live, good.clone()).is_err());
        live.despawn(stray);
        assert_same(&before, &capture(&mut live), "stray entity");

        load_into(&mut live, good.clone()).expect("the same save, intact");
        assert_eq!(live.resource::<PlayerNation>().iso(), "250");
        assert_same(&good, &capture(&mut live), "loaded");
    }
}
