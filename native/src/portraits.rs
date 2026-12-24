//! Real portrait assets and the native port of `src/data/portraitRegistry.ts`.
//!
//! The 23 web portraits (`src/assets/portraits/*.jpg`, 320x320) are converted
//! to raw RGBA8888 160x160 files in `assets/portraits_rgba/` by
//! `scripts/generate-portraits-rgba.ps1`. They are embedded with
//! `include_bytes!` so the native binary needs no runtime image decoder.
//! Resolution follows the web priority: direct `portrait_key`, curated ID
//! overrides, uniform/intelligence roles, regional/gender pools with home
//! exclusions and deterministic hashing, then a gender fallback. CSS filters
//! (`filterCss`) are dropped: egui does not apply post-process filters.

use bevy_egui::egui;

use crate::cabinet::{Ministry, Politician};
use crate::politicians::{hash_string, Gender};

pub const PORTRAIT_SIZE: usize = 160;
pub const PORTRAIT_RGBA_LEN: usize = PORTRAIT_SIZE * PORTRAIT_SIZE * 4;

pub struct PortraitAsset {
    pub key: &'static str,
    pub rgba: &'static [u8],
}

macro_rules! portrait {
    ($key:literal) => {
        PortraitAsset {
            key: $key,
            rgba: include_bytes!(concat!("../assets/portraits_rgba/", $key, ".rgba")),
        }
    };
}

/// All 23 portrait assets, sorted by key (same order as JS `Object.keys().sort()`).
pub static PORTRAIT_ASSETS: [PortraitAsset; 23] = [
    portrait!("cn_president"),
    portrait!("de_chancellor"),
    portrait!("fr_president"),
    portrait!("it_defense"),
    portrait!("it_economy"),
    portrait!("it_energy"),
    portrait!("it_foreign"),
    portrait!("it_intel"),
    portrait!("it_interior"),
    portrait!("it_opposition"),
    portrait!("it_premier"),
    portrait!("pool_f_1"),
    portrait!("pool_f_2"),
    portrait!("pool_f_3"),
    portrait!("pool_m_1"),
    portrait!("pool_m_2"),
    portrait!("pool_m_3"),
    portrait!("pool_m_4"),
    portrait!("pool_m_5"),
    portrait!("pool_m_6"),
    portrait!("ru_president"),
    portrait!("uk_pm"),
    portrait!("us_president"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ResolvedPortrait {
    pub key: &'static str,
    pub mirror: bool,
}

pub fn asset_for_key(key: &str) -> Option<&'static PortraitAsset> {
    PORTRAIT_ASSETS.iter().find(|asset| asset.key == key)
}

/// Returns (or loads once) the egui texture for `key`, cached in `ctx.data`.
pub fn texture_for(ctx: &egui::Context, key: &str) -> Option<egui::TextureHandle> {
    let id = egui::Id::new(("geonexus_portrait_texture", key));
    if let Some(handle) = ctx.data(|data| data.get_temp::<egui::TextureHandle>(id)) {
        return Some(handle);
    }
    let asset = asset_for_key(key)?;
    if asset.rgba.len() != PORTRAIT_RGBA_LEN {
        return None;
    }
    let image =
        egui::ColorImage::from_rgba_unmultiplied([PORTRAIT_SIZE, PORTRAIT_SIZE], asset.rgba);
    let handle = ctx.load_texture(
        format!("portrait_{key}"),
        image,
        egui::TextureOptions::LINEAR,
    );
    ctx.data_mut(|data| data.insert_temp(id, handle.clone()));
    Some(handle)
}

// --- ISO numeric -> ISO2 and ISO2 -> region tables (web countryCatalog /
// portraitRegistry, 174 entries each) ----------------------------------------

const NUM_TO_ISO2: [(&str, &str); 174] = [
    ("004", "AF"),
    ("008", "AL"),
    ("010", "AQ"),
    ("012", "DZ"),
    ("024", "AO"),
    ("031", "AZ"),
    ("032", "AR"),
    ("036", "AU"),
    ("040", "AT"),
    ("044", "BS"),
    ("050", "BD"),
    ("051", "AM"),
    ("056", "BE"),
    ("064", "BT"),
    ("068", "BO"),
    ("070", "BA"),
    ("072", "BW"),
    ("076", "BR"),
    ("084", "BZ"),
    ("090", "SB"),
    ("096", "BN"),
    ("100", "BG"),
    ("104", "MM"),
    ("108", "BI"),
    ("112", "BY"),
    ("116", "KH"),
    ("120", "CM"),
    ("124", "CA"),
    ("140", "CF"),
    ("144", "LK"),
    ("148", "TD"),
    ("152", "CL"),
    ("156", "CN"),
    ("158", "TW"),
    ("170", "CO"),
    ("178", "CG"),
    ("180", "CD"),
    ("188", "CR"),
    ("191", "HR"),
    ("192", "CU"),
    ("196", "CY"),
    ("203", "CZ"),
    ("204", "BJ"),
    ("208", "DK"),
    ("214", "DO"),
    ("218", "EC"),
    ("222", "SV"),
    ("226", "GQ"),
    ("231", "ET"),
    ("232", "ER"),
    ("233", "EE"),
    ("238", "FK"),
    ("242", "FJ"),
    ("246", "FI"),
    ("250", "FR"),
    ("260", "TF"),
    ("262", "DJ"),
    ("266", "GA"),
    ("268", "GE"),
    ("270", "GM"),
    ("275", "PS"),
    ("276", "DE"),
    ("288", "GH"),
    ("300", "GR"),
    ("304", "GL"),
    ("320", "GT"),
    ("324", "GN"),
    ("328", "GY"),
    ("332", "HT"),
    ("340", "HN"),
    ("348", "HU"),
    ("352", "IS"),
    ("356", "IN"),
    ("360", "ID"),
    ("364", "IR"),
    ("368", "IQ"),
    ("372", "IE"),
    ("376", "IL"),
    ("380", "IT"),
    ("384", "CI"),
    ("388", "JM"),
    ("392", "JP"),
    ("398", "KZ"),
    ("400", "JO"),
    ("404", "KE"),
    ("408", "KP"),
    ("410", "KR"),
    ("414", "KW"),
    ("417", "KG"),
    ("418", "LA"),
    ("422", "LB"),
    ("426", "LS"),
    ("428", "LV"),
    ("430", "LR"),
    ("434", "LY"),
    ("440", "LT"),
    ("442", "LU"),
    ("450", "MG"),
    ("454", "MW"),
    ("458", "MY"),
    ("466", "ML"),
    ("478", "MR"),
    ("484", "MX"),
    ("496", "MN"),
    ("498", "MD"),
    ("499", "ME"),
    ("504", "MA"),
    ("508", "MZ"),
    ("512", "OM"),
    ("516", "NA"),
    ("524", "NP"),
    ("528", "NL"),
    ("540", "NC"),
    ("548", "VU"),
    ("554", "NZ"),
    ("558", "NI"),
    ("562", "NE"),
    ("566", "NG"),
    ("578", "NO"),
    ("586", "PK"),
    ("591", "PA"),
    ("598", "PG"),
    ("600", "PY"),
    ("604", "PE"),
    ("608", "PH"),
    ("616", "PL"),
    ("620", "PT"),
    ("624", "GW"),
    ("626", "TL"),
    ("630", "PR"),
    ("634", "QA"),
    ("642", "RO"),
    ("643", "RU"),
    ("646", "RW"),
    ("682", "SA"),
    ("686", "SN"),
    ("688", "RS"),
    ("694", "SL"),
    ("703", "SK"),
    ("704", "VN"),
    ("705", "SI"),
    ("706", "SO"),
    ("710", "ZA"),
    ("716", "ZW"),
    ("724", "ES"),
    ("728", "SS"),
    ("729", "SD"),
    ("732", "EH"),
    ("740", "SR"),
    ("748", "SZ"),
    ("752", "SE"),
    ("756", "CH"),
    ("760", "SY"),
    ("762", "TJ"),
    ("764", "TH"),
    ("768", "TG"),
    ("780", "TT"),
    ("784", "AE"),
    ("788", "TN"),
    ("792", "TR"),
    ("795", "TM"),
    ("800", "UG"),
    ("804", "UA"),
    ("807", "MK"),
    ("818", "EG"),
    ("826", "GB"),
    ("834", "TZ"),
    ("840", "US"),
    ("854", "BF"),
    ("858", "UY"),
    ("860", "UZ"),
    ("862", "VE"),
    ("887", "YE"),
    ("894", "ZM"),
];

const ISO2_TO_REGION: [(&str, &str); 174] = [
    ("IT", "eu"),
    ("FR", "eu"),
    ("DE", "eu"),
    ("GB", "eu"),
    ("IE", "eu"),
    ("ES", "eu"),
    ("PT", "eu"),
    ("NL", "eu"),
    ("BE", "eu"),
    ("LU", "eu"),
    ("CH", "eu"),
    ("AT", "eu"),
    ("SE", "eu"),
    ("NO", "eu"),
    ("FI", "eu"),
    ("DK", "eu"),
    ("IS", "eu"),
    ("GL", "eu"),
    ("GR", "eu"),
    ("CY", "eu"),
    ("US", "eu"),
    ("CA", "eu"),
    ("AU", "eu"),
    ("NZ", "eu"),
    ("FK", "eu"),
    ("TF", "eu"),
    ("AQ", "eu"),
    ("RU", "slav"),
    ("UA", "slav"),
    ("BY", "slav"),
    ("PL", "slav"),
    ("CZ", "slav"),
    ("SK", "slav"),
    ("HU", "slav"),
    ("RO", "slav"),
    ("BG", "slav"),
    ("RS", "slav"),
    ("HR", "slav"),
    ("SI", "slav"),
    ("BA", "slav"),
    ("ME", "slav"),
    ("MK", "slav"),
    ("AL", "slav"),
    ("MD", "slav"),
    ("EE", "slav"),
    ("LV", "slav"),
    ("LT", "slav"),
    ("GE", "slav"),
    ("AM", "slav"),
    ("CN", "ea"),
    ("JP", "ea"),
    ("KR", "ea"),
    ("KP", "ea"),
    ("TW", "ea"),
    ("MN", "ea"),
    ("VN", "ea"),
    ("TH", "ea"),
    ("KH", "ea"),
    ("LA", "ea"),
    ("MM", "ea"),
    ("MY", "ea"),
    ("ID", "ea"),
    ("BN", "ea"),
    ("PH", "ea"),
    ("TL", "ea"),
    ("PG", "ea"),
    ("FJ", "ea"),
    ("SB", "ea"),
    ("VU", "ea"),
    ("NC", "ea"),
    ("IN", "sa"),
    ("PK", "sa"),
    ("BD", "sa"),
    ("LK", "sa"),
    ("NP", "sa"),
    ("BT", "sa"),
    ("SA", "mena"),
    ("AE", "mena"),
    ("QA", "mena"),
    ("KW", "mena"),
    ("OM", "mena"),
    ("YE", "mena"),
    ("IQ", "mena"),
    ("IR", "mena"),
    ("SY", "mena"),
    ("JO", "mena"),
    ("LB", "mena"),
    ("PS", "mena"),
    ("IL", "mena"),
    ("TR", "mena"),
    ("EG", "mena"),
    ("LY", "mena"),
    ("TN", "mena"),
    ("DZ", "mena"),
    ("MA", "mena"),
    ("EH", "mena"),
    ("MR", "mena"),
    ("SD", "mena"),
    ("DJ", "mena"),
    ("AF", "mena"),
    ("KZ", "mena"),
    ("UZ", "mena"),
    ("TM", "mena"),
    ("KG", "mena"),
    ("TJ", "mena"),
    ("AZ", "mena"),
    ("NG", "af"),
    ("ZA", "af"),
    ("ET", "af"),
    ("KE", "af"),
    ("GH", "af"),
    ("SN", "af"),
    ("CI", "af"),
    ("CM", "af"),
    ("CD", "af"),
    ("CG", "af"),
    ("AO", "af"),
    ("MZ", "af"),
    ("TZ", "af"),
    ("UG", "af"),
    ("RW", "af"),
    ("BI", "af"),
    ("SO", "af"),
    ("ER", "af"),
    ("SS", "af"),
    ("TD", "af"),
    ("NE", "af"),
    ("ML", "af"),
    ("BF", "af"),
    ("GN", "af"),
    ("GW", "af"),
    ("SL", "af"),
    ("LR", "af"),
    ("GM", "af"),
    ("TG", "af"),
    ("BJ", "af"),
    ("GA", "af"),
    ("GQ", "af"),
    ("CF", "af"),
    ("NA", "af"),
    ("BW", "af"),
    ("ZW", "af"),
    ("ZM", "af"),
    ("MW", "af"),
    ("MG", "af"),
    ("LS", "af"),
    ("SZ", "af"),
    ("HT", "af"),
    ("JM", "af"),
    ("BS", "af"),
    ("TT", "af"),
    ("GY", "af"),
    ("SR", "af"),
    ("BZ", "af"),
    ("BR", "lat"),
    ("MX", "lat"),
    ("AR", "lat"),
    ("CO", "lat"),
    ("CL", "lat"),
    ("PE", "lat"),
    ("VE", "lat"),
    ("EC", "lat"),
    ("BO", "lat"),
    ("PY", "lat"),
    ("UY", "lat"),
    ("CU", "lat"),
    ("DO", "lat"),
    ("PR", "lat"),
    ("GT", "lat"),
    ("HN", "lat"),
    ("SV", "lat"),
    ("NI", "lat"),
    ("CR", "lat"),
    ("PA", "lat"),
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Region {
    Eu,
    Slav,
    Ea,
    Sa,
    Mena,
    Af,
    Lat,
}

fn region_from_code(code: &str) -> Option<Region> {
    let code = code.trim().to_ascii_uppercase();
    let region = ISO2_TO_REGION
        .iter()
        .find(|(iso2, _)| *iso2 == code)
        .map(|(_, region)| *region)?;
    Some(match region {
        "eu" => Region::Eu,
        "slav" => Region::Slav,
        "ea" => Region::Ea,
        "sa" => Region::Sa,
        "mena" => Region::Mena,
        "af" => Region::Af,
        "lat" => Region::Lat,
        _ => return None,
    })
}

fn iso2_for_iso_num(iso_num: &str) -> Option<&'static str> {
    NUM_TO_ISO2
        .iter()
        .find(|(num, _)| *num == iso_num)
        .map(|(_, iso2)| *iso2)
}

/// Extracts the 3-digit numeric country code from ids like `pol_380_premier`.
pub fn iso_num_from_politician_id(id: &str) -> Option<&str> {
    let bytes = id.as_bytes();
    if bytes.len() >= 8
        && &bytes[..4] == b"pol_"
        && bytes[4..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'_'
    {
        Some(&id[4..7])
    } else {
        None
    }
}

// --- Web resolver port ------------------------------------------------------

const PINNED_PORTRAIT_KEYS: [&str; 9] = [
    "it_premier",
    "it_economy",
    "it_foreign",
    "it_defense",
    "it_interior",
    "it_energy",
    "it_opposition",
    "us_president",
    "fr_president",
];

const PIN_FREE_FEMALE_DARK_FIRST: [&str; 3] = ["pool_f_1", "pool_f_3", "pool_f_2"];
const PIN_FREE_FEMALE_EURO: [&str; 3] = ["pool_f_2", "pool_f_1", "pool_f_3"];
const PIN_FREE_MALE_WESTERN: [&str; 9] = [
    "pool_m_5",
    "uk_pm",
    "de_chancellor",
    "pool_m_1",
    "pool_m_2",
    "pool_m_3",
    "pool_m_4",
    "pool_m_6",
    "ru_president",
];
const PIN_FREE_MALE_SLAVIC: [&str; 9] = [
    "ru_president",
    "de_chancellor",
    "uk_pm",
    "pool_m_3",
    "pool_m_6",
    "pool_m_2",
    "pool_m_1",
    "pool_m_5",
    "pool_m_4",
];
const PIN_FREE_MALE_DARK_WARM: [&str; 8] = [
    "pool_m_4",
    "pool_m_1",
    "pool_m_2",
    "pool_m_5",
    "uk_pm",
    "pool_m_3",
    "de_chancellor",
    "pool_m_6",
];
const PIN_FREE_MALE_EAST_ASIA: [&str; 8] = [
    "cn_president",
    "pool_m_5",
    "pool_m_2",
    "uk_pm",
    "pool_m_1",
    "de_chancellor",
    "pool_m_3",
    "pool_m_4",
];

fn is_pinned(key: &str) -> bool {
    PINNED_PORTRAIT_KEYS.contains(&key)
}

fn curated_override(id: &str) -> Option<(&'static str, bool)> {
    match id {
        "pol_380_justice" => Some(("de_chancellor", false)),
        "pol_380_health" => Some(("pool_f_3", true)),
        _ => None,
    }
}

fn home_exclusions(iso2: Option<&str>) -> &'static [&'static str] {
    match iso2.unwrap_or("").trim().to_ascii_uppercase().as_str() {
        "IT" => &[
            "pool_f_1", "pool_f_2", "pool_m_1", "pool_m_2", "pool_m_3", "pool_m_4", "it_intel",
        ],
        "US" => &["pool_m_6", "us_president"],
        "FR" => &["pool_m_5", "fr_president"],
        "GB" => &["uk_pm"],
        "DE" => &["de_chancellor"],
        "RU" => &["ru_president"],
        "CN" => &["cn_president"],
        _ => &[],
    }
}

fn keep_allowed(keys: &[&'static str], iso2: Option<&str>) -> Vec<&'static str> {
    let excluded = home_exclusions(iso2);
    let mut out = Vec::new();
    for key in keys {
        if asset_for_key(key).is_some() && !excluded.contains(key) && !out.contains(key) {
            out.push(*key);
        }
    }
    out
}

struct RegionalPools {
    primary: Vec<&'static str>,
    cabinet: Vec<&'static str>,
    military: Vec<&'static str>,
}

/// Port of `buildRegionalPools` for the 23 assets that exist in the native
/// build: regional `eu_*`/`slav_*`/etc. lists are empty, `mil_m_*`/`mil_f_*`
/// are absent, so male uniform roles fall back to `it_intel` and female
/// uniform roles have no military asset.
fn build_regional_pools(region: Region, gender: Gender, iso2: Option<&str>) -> RegionalPools {
    let military = if gender == Gender::F {
        Vec::new()
    } else {
        keep_allowed(&["it_intel"], iso2)
    };

    if gender == Gender::F {
        let keys: Vec<&'static str> = match region {
            Region::Eu | Region::Slav => keep_allowed(&PIN_FREE_FEMALE_EURO, iso2),
            Region::Ea | Region::Af => keep_allowed(&["pool_f_1", "pool_f_3"], iso2),
            Region::Sa | Region::Mena => keep_allowed(&["pool_f_1", "pool_f_3"], iso2),
            Region::Lat => keep_allowed(&["pool_f_3", "pool_f_1"], iso2),
        };
        // cabinet retains the dark-first ordering and wraps the same three
        // female pools (regional women are mirrored across cabinets).
        let cabinet = match region {
            Region::Eu | Region::Slav => keep_allowed(&PIN_FREE_FEMALE_EURO, iso2),
            Region::Ea | Region::Af => keep_allowed(&PIN_FREE_FEMALE_DARK_FIRST, iso2),
            Region::Sa | Region::Mena | Region::Lat => {
                keep_allowed(&PIN_FREE_FEMALE_DARK_FIRST, iso2)
            }
        };
        return RegionalPools {
            primary: keys,
            cabinet,
            military,
        };
    }

    let (primary, cabinet) = match region {
        Region::Eu => (
            keep_allowed(&PIN_FREE_MALE_WESTERN, iso2),
            keep_allowed(&PIN_FREE_MALE_WESTERN, iso2),
        ),
        Region::Slav => (
            keep_allowed(&["ru_president", "de_chancellor", "uk_pm"], iso2),
            keep_allowed(&PIN_FREE_MALE_SLAVIC, iso2),
        ),
        Region::Ea => (
            keep_allowed(&["cn_president"], iso2),
            keep_allowed(&PIN_FREE_MALE_EAST_ASIA, iso2),
        ),
        Region::Sa => (
            keep_allowed(&["pool_m_4", "pool_m_1", "pool_m_2"], iso2),
            keep_allowed(&PIN_FREE_MALE_DARK_WARM, iso2),
        ),
        Region::Mena => (
            keep_allowed(&["pool_m_4", "pool_m_1", "pool_m_2"], iso2),
            keep_allowed(&PIN_FREE_MALE_DARK_WARM, iso2),
        ),
        Region::Af => (
            keep_allowed(&["pool_m_4", "pool_m_1", "pool_m_5"], iso2),
            keep_allowed(&PIN_FREE_MALE_DARK_WARM, iso2),
        ),
        Region::Lat => (
            keep_allowed(&["pool_m_1", "pool_m_4", "pool_m_5", "pool_m_2"], iso2),
            keep_allowed(&PIN_FREE_MALE_DARK_WARM, iso2),
        ),
    };
    RegionalPools {
        primary,
        cabinet,
        military,
    }
}

fn infer_region_from_skin_tone(skin_tone: &str) -> Region {
    let clean = skin_tone.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return Region::Eu;
    }
    let parse = |range: std::ops::Range<usize>| u8::from_str_radix(&clean[range], 16).ok();
    let (Some(r), Some(g), Some(b)) = (parse(0..2), parse(2..4), parse(4..6)) else {
        return Region::Eu;
    };
    let luma = 0.299 * f32::from(r) + 0.587 * f32::from(g) + 0.114 * f32::from(b);
    if luma < 115.0 {
        Region::Af
    } else if luma < 162.0 {
        Region::Sa
    } else if luma < 188.0 {
        Region::Mena
    } else {
        Region::Eu
    }
}

/// Web `MINISTRY_SLOT_INDEX` (note interior=3, energy=4, health=5,
/// justice=6, defense=7, intelligence=8; differs from native Ministry order).
fn ministry_slot_index(ministry: Ministry) -> usize {
    match ministry {
        Ministry::HeadOfGovernment => 0,
        Ministry::Economy => 1,
        Ministry::Foreign => 2,
        Ministry::Interior => 3,
        Ministry::Energy => 4,
        Ministry::Health => 5,
        Ministry::Justice => 6,
        Ministry::Defense => 7,
        Ministry::Intelligence => 8,
    }
}

fn is_female_fallback_key(key: &str) -> bool {
    key.contains("_f_")
        || matches!(
            key,
            "it_premier" | "it_opposition" | "it_energy" | "it_health"
        )
}

fn emergency_fallback_pool(gender: Gender) -> Vec<&'static str> {
    let want_female = gender == Gender::F;
    let matching: Vec<&'static str> = PORTRAIT_ASSETS
        .iter()
        .map(|asset| asset.key)
        .filter(|key| is_female_fallback_key(key) == want_female)
        .collect();
    if matching.is_empty() {
        PORTRAIT_ASSETS.iter().map(|asset| asset.key).collect()
    } else {
        matching
    }
}

/// Resolves a politician to one of the 23 embedded portraits. `iso_num` is the
/// 3-digit ISO numeric code (e.g. `"380"`); when absent it is inferred from
/// ids like `pol_380_*`, mirroring `inferIso2FromPoliticianId` on the web.
pub fn resolve_portrait(person: &Politician, iso_num: Option<&str>) -> ResolvedPortrait {
    // 1. Direct handcrafted `portrait_key` match.
    if let Some(key) = person.portrait_key.as_deref() {
        let key = key.trim();
        if let Some(asset) = asset_for_key(key) {
            return ResolvedPortrait {
                key: asset.key,
                mirror: false,
            };
        }
    }

    // 2. Curated per-character assignment (Italy Justice & Health ministers).
    if let Some((key, mirror)) = curated_override(&person.id) {
        if let Some(asset) = asset_for_key(key) {
            return ResolvedPortrait {
                key: asset.key,
                mirror: mirror && !is_pinned(asset.key),
            };
        }
    }

    let inferred_iso_num = iso_num_from_politician_id(&person.id);
    let effective_iso_num = iso_num.or(inferred_iso_num);
    let effective_iso2 = effective_iso_num
        .and_then(iso2_for_iso_num)
        .map(str::to_string);
    let region = effective_iso2
        .as_deref()
        .and_then(region_from_code)
        .unwrap_or_else(|| infer_region_from_skin_tone(&person.portrait.skin_tone));
    let gender = person.gender;
    let id_hash = hash_string(&format!(
        "{}:{}",
        effective_iso2.as_deref().unwrap_or(""),
        person.id
    ));
    let nation_seed = match effective_iso2.as_deref() {
        Some(iso2) => iso2.to_string(),
        None if !person.birthplace.is_empty() => person.birthplace.clone(),
        None => person.id.clone(),
    };
    let nation_offset = hash_string(&nation_seed);

    let pools = build_regional_pools(region, gender, effective_iso2.as_deref());

    // 3. Uniformed military / intelligence roles.
    let is_uniform_role = if pools.military.len() >= 2 {
        person.ministry == Some(Ministry::Intelligence)
            || person.ministry == Some(Ministry::Defense)
            || person.portrait.uniform
    } else if person.ministry == Some(Ministry::Intelligence) {
        person.portrait.uniform || id_hash.is_multiple_of(2)
    } else {
        person.ministry.is_none() && person.portrait.uniform
    };
    if is_uniform_role && !pools.military.is_empty() {
        let slot_shift: u32 = if person.ministry == Some(Ministry::Intelligence) {
            0
        } else {
            1
        };
        let index = (nation_offset.wrapping_add(slot_shift)) as usize % pools.military.len();
        let key = pools.military[index];
        return ResolvedPortrait {
            key,
            mirror: !is_pinned(key) && (id_hash & 1) == 1,
        };
    }

    // 4. Regional + gender pool with cyclic ministry slot stepping.
    let active_primary: &[&'static str] = if !pools.primary.is_empty() {
        &pools.primary
    } else {
        &pools.cabinet
    };
    let active_cabinet: &[&'static str] = if !pools.cabinet.is_empty() {
        &pools.cabinet
    } else {
        &pools.primary
    };
    if !active_cabinet.is_empty() {
        let head_key = if !active_primary.is_empty() {
            active_primary[nation_offset as usize % active_primary.len()]
        } else {
            active_cabinet[nation_offset as usize % active_cabinet.len()]
        };
        let (chosen_key, should_mirror) = if person.ministry == Some(Ministry::HeadOfGovernment) {
            (head_key, false)
        } else if let Some(ministry) = person.ministry {
            let slot = ministry_slot_index(ministry);
            let len = active_cabinet.len();
            let head_index_in_cabinet = active_cabinet.iter().position(|key| *key == head_key);
            let base_offset = head_index_in_cabinet.unwrap_or(nation_offset as usize % len);
            let index = (base_offset + slot) % len;
            let wrap_count = slot / len;
            (active_cabinet[index], wrap_count % 2 == 1)
        } else {
            let index = nation_offset.wrapping_add(id_hash) as usize % active_cabinet.len();
            (active_cabinet[index], (id_hash & 1) == 1)
        };
        return ResolvedPortrait {
            key: chosen_key,
            mirror: should_mirror && !is_pinned(chosen_key),
        };
    }

    // 5. Guaranteed non-null fallback across available painted assets.
    let emergency = emergency_fallback_pool(gender);
    let fallback_index = nation_offset.wrapping_add(id_hash) as usize % emergency.len();
    let fallback_key = emergency[fallback_index];
    ResolvedPortrait {
        key: fallback_key,
        mirror: !is_pinned(fallback_key) && (id_hash & 1) == 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinet::head_of_government;
    use crate::economy::economy_for;

    const EXPECTED_KEYS: [&str; 23] = [
        "cn_president",
        "de_chancellor",
        "fr_president",
        "it_defense",
        "it_economy",
        "it_energy",
        "it_foreign",
        "it_intel",
        "it_interior",
        "it_opposition",
        "it_premier",
        "pool_f_1",
        "pool_f_2",
        "pool_f_3",
        "pool_m_1",
        "pool_m_2",
        "pool_m_3",
        "pool_m_4",
        "pool_m_5",
        "pool_m_6",
        "ru_president",
        "uk_pm",
        "us_president",
    ];

    const WOMEN_KEYS: [&str; 6] = [
        "pool_f_1",
        "pool_f_2",
        "pool_f_3",
        "it_premier",
        "it_opposition",
        "it_energy",
    ];

    #[test]
    fn all_23_assets_exist_with_expected_length() {
        assert_eq!(PORTRAIT_ASSETS.len(), 23);
        let keys: Vec<&str> = PORTRAIT_ASSETS.iter().map(|asset| asset.key).collect();
        assert_eq!(keys, EXPECTED_KEYS);
        for asset in &PORTRAIT_ASSETS {
            assert_eq!(
                asset.rgba.len(),
                PORTRAIT_RGBA_LEN,
                "{} must be 160x160 RGBA ({} bytes)",
                asset.key,
                PORTRAIT_RGBA_LEN
            );
            assert!(
                asset.rgba.as_chunks::<4>().0.iter().any(|px| px[3] != 0),
                "{}",
                asset.key
            );
        }
        assert!(asset_for_key("missing").is_none());
    }

    #[test]
    fn flagship_politicians_resolve_to_their_bespoke_portraits() {
        let cases = [
            ("380", "Chiara Bellini", "it_premier"),
            ("840", "Arthur Vance", "us_president"),
            ("276", "Friedrich Weber", "de_chancellor"),
            ("250", "Julien Moreau", "fr_president"),
            ("826", "Graham Mercer", "uk_pm"),
            ("643", "Viktor Volkov", "ru_president"),
            ("156", "Chen Wei", "cn_president"),
        ];
        for (iso, expected_name, expected_key) in cases {
            let economy = economy_for(iso).expect(iso);
            let head = head_of_government(&economy.politicians).expect(iso);
            assert_eq!(head.full_name(), expected_name, "{iso}");
            let resolved = resolve_portrait(head, Some(iso));
            assert_eq!(resolved.key, expected_key, "{iso}");
            assert!(!resolved.mirror, "{iso}");
            // Id-derived iso fallback works without passing iso explicitly.
            assert_eq!(resolve_portrait(head, None).key, expected_key, "{iso}");
        }
    }

    #[test]
    fn direct_portrait_keys_win_and_unknown_keys_fall_through() {
        let economy = economy_for("380").expect("italy");
        let premier = head_of_government(&economy.politicians).expect("head");
        assert_eq!(
            resolve_portrait(premier, Some("380")),
            ResolvedPortrait {
                key: "it_premier",
                mirror: false
            }
        );
        let mut unknown = premier.clone();
        unknown.portrait_key = Some("does_not_exist".into());
        let resolved = resolve_portrait(&unknown, Some("380"));
        assert!(asset_for_key(resolved.key).is_some());
    }

    #[test]
    fn curated_overrides_match_web_registry() {
        let economy = economy_for("380").expect("italy");
        let justice = economy
            .politicians
            .iter()
            .find(|p| p.id == "pol_380_justice")
            .expect("justice");
        assert_eq!(
            resolve_portrait(justice, Some("380")),
            ResolvedPortrait {
                key: "de_chancellor",
                mirror: false
            }
        );
        let health = economy
            .politicians
            .iter()
            .find(|p| p.id == "pol_380_health")
            .expect("health");
        assert_eq!(
            resolve_portrait(health, Some("380")),
            ResolvedPortrait {
                key: "pool_f_3",
                mirror: true
            }
        );
    }

    #[test]
    fn resolution_is_deterministic() {
        let economy = economy_for("380").expect("italy");
        for person in &economy.politicians {
            let first = resolve_portrait(person, Some("380"));
            let second = resolve_portrait(person, Some("380"));
            assert_eq!(first, second, "{}", person.id);
        }
    }

    #[test]
    fn italian_and_sample_nations_always_resolve_to_existing_assets() {
        let sample = [
            "380", "840", "250", "826", "276", "643", "156", "076", "392", "356", "710", "818",
        ];
        for iso in sample {
            let economy = economy_for(iso).expect(iso);
            for person in &economy.politicians {
                let resolved = resolve_portrait(person, Some(iso));
                assert!(
                    asset_for_key(resolved.key).is_some(),
                    "{iso} {} -> {}",
                    person.id,
                    resolved.key
                );
                if person.gender == Gender::F {
                    assert!(
                        WOMEN_KEYS.contains(&resolved.key),
                        "{iso} {} woman got {}",
                        person.id,
                        resolved.key
                    );
                }
                if is_pinned(resolved.key) {
                    assert!(!resolved.mirror, "{iso} {} pinned mirror", person.id);
                }
            }
        }
    }

    #[test]
    fn italy_cabinet_uses_distinct_assets() {
        let economy = economy_for("380").expect("italy");
        let mut keys = Vec::new();
        for person in &economy.politicians {
            if person.ministry.is_some() {
                let key = resolve_portrait(person, Some("380")).key;
                assert!(!keys.contains(&key), "duplicate {} for {}", key, person.id);
                keys.push(key);
            }
        }
        assert_eq!(keys.len(), 9);
    }
}
