//! Deterministic politician identity, metadata, portrait specs and procedural
//! roster generation ported 1-1 from `src/data/politicians.ts`.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::cabinet::{Ministry, Party, Politician, TraitId};
use crate::economy::NationEconomy;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Gender {
    #[default]
    M,
    F,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum HairStyle {
    #[default]
    ShortPart,
    SlickBack,
    WavyBob,
    Updo,
    Receding,
    Cropped,
    SilverClassic,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum BeardStyle {
    #[default]
    None,
    Stubble,
    Trimmed,
    Mustache,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PortraitSpec {
    #[serde(default)]
    pub skin_tone: String,
    #[serde(default)]
    pub hair_color: String,
    #[serde(default)]
    pub hair_style: HairStyle,
    #[serde(default)]
    pub suit_color: String,
    #[serde(default)]
    pub tie_color: String,
    #[serde(default)]
    pub bg_tone: String,
    #[serde(default)]
    pub glasses: bool,
    #[serde(default)]
    pub beard: BeardStyle,
    #[serde(default)]
    pub age_lines: u8,
    #[serde(default)]
    pub uniform: bool,
}

impl Default for PortraitSpec {
    fn default() -> Self {
        Self {
            skin_tone: String::new(),
            hair_color: String::new(),
            hair_style: HairStyle::ShortPart,
            suit_color: String::new(),
            tie_color: String::new(),
            bg_tone: String::new(),
            glasses: false,
            beard: BeardStyle::None,
            age_lines: 0,
            uniform: false,
        }
    }
}

impl PortraitSpec {
    pub fn is_empty(&self) -> bool {
        self.skin_tone.is_empty() || self.suit_color.is_empty() || self.bg_tone.is_empty()
    }
}

pub struct MinistryMeta {
    pub id: Ministry,
    pub label: &'static str,
    pub short_label: &'static str,
    pub description: &'static str,
    pub primary_impact: &'static str,
    pub icon_key: &'static str,
}

pub static MINISTRY_METAS: [MinistryMeta; 9] = [
    MinistryMeta {
        id: Ministry::HeadOfGovernment,
        label: "Capo del Governo",
        short_label: "Premier",
        description: "Guida l’indirizzo politico dell’esecutivo, coordina la coalizione parlamentare e rappresenta la nazione nei vertici internazionali.",
        primary_impact: "Stabilità, Credibilità, Consenso e Voti in Aula",
        icon_key: "crown",
    },
    MinistryMeta {
        id: Ministry::Economy,
        label: "Economia e Finanze",
        short_label: "Economia",
        description: "Gestisce il bilancio dello Stato, il debito sovrano, la credibilità sui mercati finanziari e la politica industriale e fiscale.",
        primary_impact: "Crescita PIL, Spread Sovrano e Gettito Fiscale",
        icon_key: "landmark",
    },
    MinistryMeta {
        id: Ministry::Foreign,
        label: "Affari Esteri",
        short_label: "Esteri",
        description: "Conduce la diplomazia bilaterale, i negoziati commerciali, le alleanze strategiche e le missioni ministeriali all’estero.",
        primary_impact: "Efficacia Diplomatica, Relazioni e Commercio Estero",
        icon_key: "globe",
    },
    MinistryMeta {
        id: Ministry::Defense,
        label: "Difesa",
        short_label: "Difesa",
        description: "Sovrintende alle Forze Armate, alla deterrenza strategica, agli accordi militari alleati e alla filiera aerospaziale.",
        primary_impact: "Forza Militare, Deterrenza e Stabilità Strategica",
        icon_key: "shield",
    },
    MinistryMeta {
        id: Ministry::Interior,
        label: "Interno e Sicurezza",
        short_label: "Interno",
        description: "Garantisce l’ordine pubblico, la gestione delle emergenze civili, la sicurezza territoriale e il dialogo con gli enti locali.",
        primary_impact: "Ordine Pubblico, Stabilità e Riduzione Tensioni Sociali",
        icon_key: "shield-alert",
    },
    MinistryMeta {
        id: Ministry::Energy,
        label: "Energia e Transizione",
        short_label: "Energia",
        description: "Pianifica la sicurezza elettrica nazionale, i cantieri per nuove centrali, gli accordi sul gas e la decarbonizzazione.",
        primary_impact: "Velocità Cantieri Energetici ed Efficienza della Rete",
        icon_key: "zap",
    },
    MinistryMeta {
        id: Ministry::Health,
        label: "Salute e Welfare",
        short_label: "Salute",
        description: "Amministra il servizio sanitario nazionale, la prevenzione, il welfare pubblico e il sostegno a famiglie e pensionati.",
        primary_impact: "Qualità Sanitaria e Consenso Sociale",
        icon_key: "heart-pulse",
    },
    MinistryMeta {
        id: Ministry::Justice,
        label: "Giustizia e Riforme",
        short_label: "Giustizia",
        description: "Presidia lo Stato di diritto, l’efficienza dei tribunali, la lotta alla corruzione e le riforme istituzionali.",
        primary_impact: "Integrità Istituzionale, Prevenzione Scandali e Legalità",
        icon_key: "scale",
    },
    MinistryMeta {
        id: Ministry::Intelligence,
        label: "Intelligence e Cyber",
        short_label: "Intelligence",
        description: "Coordina i servizi di sicurezza esterna e interna, la difesa cibernetica delle infrastrutture critiche e il controspionaggio.",
        primary_impact: "Controspionaggio, Sicurezza Interna e Protezione da Crisi",
        icon_key: "eye",
    },
];

pub fn ministry_meta(ministry: Ministry) -> &'static MinistryMeta {
    MINISTRY_METAS
        .iter()
        .find(|meta| meta.id == ministry)
        .expect("ministry meta present")
}

pub struct TraitMeta {
    pub id: TraitId,
    pub label: &'static str,
    pub description: &'static str,
    pub tone: &'static str,
    pub effects_summary: &'static str,
}

pub static TRAIT_METAS: [TraitMeta; 14] = [
    TraitMeta {
        id: TraitId::IronChancellor,
        label: "Leadership di Ferro",
        description: "Impone disciplina alla maggioranza e mantiene la rotta anche nelle crisi parlamentari più acute.",
        tone: "positive",
        effects_summary: "+2.2 Stabilità • +6% Voti in Aula • +1.0 CP/mese",
    },
    TraitMeta {
        id: TraitId::FiscalHawk,
        label: "Falco dei Conti",
        description: "Rigoroso custode dell’equilibrio di bilancio, molto apprezzato dagli investitori internazionali ma poco incline a sussidi.",
        tone: "mixed",
        effects_summary: "-12 pb Spread • +1.8% Gettito • -0.6 Consenso",
    },
    TraitMeta {
        id: TraitId::CharismaticOrator,
        label: "Oratore Carismatico",
        description: "Domina il dibattito pubblico e televisivo, trascinando l’opinione pubblica nei momenti decisivi.",
        tone: "positive",
        effects_summary: "+2.0 Consenso • +0.8 CP/mese • +6% Diplomazia",
    },
    TraitMeta {
        id: TraitId::DiplomaticEnvoy,
        label: "Tessitore Diplomatico",
        description: "Esperto di negoziati multilaterali con una fitta rete di relazioni nelle cancellerie straniere.",
        tone: "positive",
        effects_summary: "+20% Efficacia Diplomatica • -4 pb Spread",
    },
    TraitMeta {
        id: TraitId::EnergyTechnocrat,
        label: "Tecnocrate dell’Energia",
        description: "Ingegnere di sistema capace di sbloccare autorizzazioni, reti elettriche e progetti energetici complessi.",
        tone: "positive",
        effects_summary: "+14% Velocità Cantieri • +2.5% Efficienza Rete",
    },
    TraitMeta {
        id: TraitId::DefenseArchitect,
        label: "Architetto della Difesa",
        description: "Stratega militare e industriale specializzato in ammodernamento delle forze armate e cooperazione NATO/alleata.",
        tone: "positive",
        effects_summary: "+3.5 Forza Militare • +0.8 Stabilità",
    },
    TraitMeta {
        id: TraitId::WelfareChampion,
        label: "Difensore del Welfare",
        description: "Forte radicamento sociale: tutela sanità pubblica, salari e pensioni attenuando il conflitto di piazza.",
        tone: "positive",
        effects_summary: "+2.5 Sanità • +1.5 Consenso • -1.8 Tensioni",
    },
    TraitMeta {
        id: TraitId::PopulistTribune,
        label: "Tribuno Populista",
        description: "Linguaggio diretto che scalda le piazze e l’elettorato, ma insospettisce i mercati obbligazionari.",
        tone: "mixed",
        effects_summary: "+1.8 Consenso • +4% Voti • +8 pb Spread",
    },
    TraitMeta {
        id: TraitId::GreenVisionary,
        label: "Visionario Verde",
        description: "Spinge rinnovabili, efficienza industriale e tecnologie pulite con grande presa su giovani e ambientalisti.",
        tone: "positive",
        effects_summary: "+2.2% Efficienza Energetica • +8% Cantieri • +0.6 Consenso",
    },
    TraitMeta {
        id: TraitId::Spymaster,
        label: "Maestro d’Intelligence",
        description: "Veterano degli apparati di sicurezza: previene sabotaggi, disinnesca fughe di notizie e rafforza la sicurezza nazionale.",
        tone: "positive",
        effects_summary: "+18% Difesa da Scandali • -2.0 Tensioni • +1.5 Difesa",
    },
    TraitMeta {
        id: TraitId::ReformistJurist,
        label: "Giurista Riformatore",
        description: "Profilo di alto rigore costituzionale che accelera la giustizia e rafforza la fiducia nello Stato di diritto.",
        tone: "positive",
        effects_summary: "+16% Difesa da Scandali • +1.6 Stabilità • +1.2% Gettito",
    },
    TraitMeta {
        id: TraitId::BackroomBroker,
        label: "Mediatore di Palazzo",
        description: "Abilissimo nel costruire maggioranze trasversali in Aula, ma le sue trattative opache espongono a polemiche.",
        tone: "mixed",
        effects_summary: "+10% Voti in Aula • +1.4 CP/mese • +8% Rischio Scandali",
    },
    TraitMeta {
        id: TraitId::PragmaticIndustrialist,
        label: "Industriale Pragmatico",
        description: "Dialoga con imprese, export e manifattura per tradurre la politica economica in investimenti reali.",
        tone: "positive",
        effects_summary: "+0.22% Crescita PIL • +6% Velocità Cantieri",
    },
    TraitMeta {
        id: TraitId::ControversialFigure,
        label: "Figura Controversa",
        description: "Profilo polarizzante spesso al centro di bufere mediatiche: mobilita la base ma erode il consenso generale.",
        tone: "negative",
        effects_summary: "-1.6 Consenso • +1.8 Tensioni • +22% Rischio Scandali",
    },
];

pub fn trait_meta(trait_id: TraitId) -> &'static TraitMeta {
    TRAIT_METAS
        .iter()
        .find(|meta| meta.id == trait_id)
        .expect("trait meta present")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CabinetDirectiveId {
    CabinetCouncil,
    FastTrackEnergy,
    AntiCorruptionAudit,
    PublicAddress,
}

impl CabinetDirectiveId {
    pub const ALL: [Self; 4] = [
        Self::CabinetCouncil,
        Self::FastTrackEnergy,
        Self::AntiCorruptionAudit,
        Self::PublicAddress,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Self::CabinetCouncil => "cabinet_council",
            Self::FastTrackEnergy => "fast_track_energy",
            Self::AntiCorruptionAudit => "anti_corruption_audit",
            Self::PublicAddress => "public_address",
        }
    }

    pub fn meta(self) -> &'static DirectiveMeta {
        CABINET_DIRECTIVES
            .iter()
            .find(|meta| meta.id == self)
            .expect("directive meta present")
    }
}

pub struct DirectiveMeta {
    pub id: CabinetDirectiveId,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub description: &'static str,
    #[allow(dead_code)] // Legacy CP cost metadata retained for table alignment (#266).
    pub political_cost: f64,
    /// For the reference economy: what a nation pays is `cost_b` (#219).
    pub treasury_cost_b: f64,
    pub cooldown_days: u32,
    /// What happens in the months after; the immediate effects come from
    /// `cabinet::directive_effects`.
    pub long_term: &'static str,
}

impl DirectiveMeta {
    /// Cash this directive costs to an economy of `gdp_b`.
    pub fn cost_b(&self, gdp_b: f64) -> f64 {
        crate::events::scale_treasury_b(self.treasury_cost_b, gdp_b)
    }
}

pub static CABINET_DIRECTIVES: [DirectiveMeta; 4] = [
    DirectiveMeta {
        id: CabinetDirectiveId::CabinetCouncil,
        title: "Consiglio dei Ministri Straordinario",
        subtitle: "Coesione dell’Esecutivo e Patto di Maggioranza",
        description: "Riunisci la squadra di governo a porte chiuse per ricompattare la linea politica, ricucire gli attriti di coalizione e rafforzare la disciplina ministeriale.",
        political_cost: 8.0,
        treasury_cost_b: 0.0,
        cooldown_days: 60,
        long_term: "La stabilità e le tensioni tornano verso l'equilibrio: l'effetto si dimezza in 2-3 mesi. Il consenso dei gruppi colpiti recupera in modo graduale, metà in 3-4 mesi; più è basso, più cresce il rischio di sciopero. La coesione non cala da sola: sotto 55 aumentano i franchi tiratori nei voti in Aula. Una lealtà alta tiene lontane le dimissioni dei ministri.",
    },
    DirectiveMeta {
        id: CabinetDirectiveId::FastTrackEnergy,
        title: "Decreto Energia Fast-Track",
        subtitle: "Sblocco Cantieri e Rete Elettrica Nazionale",
        description: "Commissaria le procedure autorizzative e mobilita squadre tecniche d’emergenza per accelerare tutte le centrali elettriche attualmente in costruzione.",
        political_cost: 10.0,
        treasury_cost_b: 1.5,
        cooldown_days: 90,
        long_term: "Le proteste si dimezzano in circa 2 mesi. Ambientalisti e Agricoltori recuperano metà del consenso perso in 3-4 mesi: finché restano scontenti cresce il loro rischio di sciopero. Il guadagno sulle infrastrutture si riassorbe piano, metà in 5-6 mesi, mentre i giorni tolti ai cantieri sono definitivi.",
    },
    DirectiveMeta {
        id: CabinetDirectiveId::AntiCorruptionAudit,
        title: "Audit Anti-Corruzione e Recupero Fiscale",
        subtitle: "Trasparenza Ministeriale e Contrasto all’Evasione",
        description: "Attiva un’ispezione indipendente su appalti, dicasteri e riscossione fiscale per blindare l’integrità del Governo e recuperare risorse sottratte all’erario.",
        political_cost: 12.0,
        treasury_cost_b: 0.5,
        cooldown_days: 120,
        long_term: "Il recupero fiscale dipende dalla corruzione: più i ministri sono integri, meno resta da recuperare, quindi ogni nuovo audit rende meno. L'integrità guadagnata resta e riduce il rischio di nuovi scandali. La lealtà persa invece pesa: sotto 40 il ministro rende meno, sotto 18 può dimettersi se è molto ambizioso. Uno scandalo aperto toglie ogni mese lealtà al ministro, consenso e stabilità al Governo, finché non lo gestisci.",
    },
    DirectiveMeta {
        id: CabinetDirectiveId::PublicAddress,
        title: "Discorso alla Nazione",
        subtitle: "Appello Diretto del Capo del Governo",
        description: "Il Capo del Governo si rivolge a reti unificate al Paese per illustrare i risultati dell’esecutivo: l’impatto scala direttamente con il Carisma del Premier.",
        political_cost: 8.0,
        treasury_cost_b: 0.0,
        cooldown_days: 60,
        long_term: "Il consenso guadagnato o perso si dimezza in 3-4 mesi, le tensioni in circa 2. Il consenso guida anche la lealtà dei ministri: sopra il 48% cresce ogni mese, sotto cala. Conviene chiudere gli scandali prima di parlare al Paese.",
    },
];

pub fn technocrat_traits(ministry: Option<Ministry>) -> [TraitId; 2] {
    match ministry.unwrap_or(Ministry::Economy) {
        Ministry::HeadOfGovernment => [TraitId::PragmaticIndustrialist, TraitId::FiscalHawk],
        Ministry::Economy => [TraitId::FiscalHawk, TraitId::PragmaticIndustrialist],
        Ministry::Foreign => [TraitId::DiplomaticEnvoy, TraitId::PragmaticIndustrialist],
        Ministry::Defense => [TraitId::DefenseArchitect, TraitId::Spymaster],
        Ministry::Interior => [TraitId::ReformistJurist, TraitId::IronChancellor],
        Ministry::Energy => [TraitId::EnergyTechnocrat, TraitId::GreenVisionary],
        Ministry::Health => [TraitId::WelfareChampion, TraitId::ReformistJurist],
        Ministry::Justice => [TraitId::ReformistJurist, TraitId::FiscalHawk],
        Ministry::Intelligence => [TraitId::Spymaster, TraitId::DefenseArchitect],
    }
}

pub fn scandal_headlines(ministry: Ministry) -> &'static [&'static str] {
    match ministry {
        Ministry::HeadOfGovernment => &[
            "Polemiche sui consulenti esterni di Palazzo Chigi e sugli incarichi fiduciari",
        ],
        Ministry::Economy => &[
            "Fuga di bozze riservate della manovra finanziaria scatena tensioni in Borsa",
            "Conflitto di interessi contestato su un fondo di investimento partecipato da ex soci del ministro",
        ],
        Ministry::Foreign => &[
            "Registrazione fuori onda imbarazzante durante un vertice diplomatico internazionale",
            "Spese di rappresentanza delle delegazioni estere sotto la lente della Corte dei Conti",
        ],
        Ministry::Defense => &[
            "Indagine giornalistica su una commessa di forniture logistiche assegnata senza gara pubblica",
            "Dichiarazioni non concordate sulla postura militare accendono uno scontro tra alleati",
        ],
        Ministry::Interior => &[
            "Scontro istituzionale sulla gestione dell’ordine pubblico dopo dure dichiarazioni televisive",
            "Fuga di dossier riservati dal dicastero solleva interrogazioni urgenti in Parlamento",
        ],
        Ministry::Energy => &[
            "Inchiesta mediatica su concessioni energetiche e consulenze concesse a ex lobbisti del gas",
            "Ritardi contestati su una gara rinnovabili finiscono al centro del dibattito parlamentare",
        ],
        Ministry::Health => &[
            "Polemica sugli appalti di forniture ospedaliere gestiti in procedura d’urgenza",
            "Nomine dirigenziali nelle aziende sanitarie contestate dalle opposizioni per favoritismo",
        ],
        Ministry::Justice => &[
            "Intercettazioni e frizioni con l’ordine giudiziario accendono la bufera sul dicastero",
            "Emendamento notturno sulla trasparenza amministrativa scatena le critiche della stampa",
        ],
        Ministry::Intelligence => &[
            "Violazione di protocolli su documenti classificati provoca l’allarme del comitato parlamentare",
            "Sospette fughe di notizie da uffici di sicurezza mettono in imbarazzo il vertice del comparto",
        ],
    }
}

pub fn derive_ideology_label(econ_axis: f64, social_axis: f64, green_axis: f64) -> &'static str {
    let abs_econ = econ_axis.abs();
    let abs_social = social_axis.abs();
    let abs_green = green_axis.abs();
    if abs_econ <= 0.16 && abs_social <= 0.16 && abs_green <= 0.22 {
        return "Tecnocrate Indipendente";
    }
    if econ_axis <= -0.55 && green_axis >= 0.65 {
        return "Sinistra Ecologista";
    }
    if econ_axis <= -0.48 && social_axis > -0.4 && social_axis < 0.25 {
        return "Movimento Civico-Populista";
    }
    if econ_axis <= -0.2 && social_axis <= -0.25 {
        return if econ_axis <= -0.62 {
            "Sinistra Progressista"
        } else {
            "Centrosinistra Socialdemocratico"
        };
    }
    if econ_axis <= -0.25 && social_axis >= 0.25 {
        return "Socialismo Nazional-Statale";
    }
    if social_axis >= 0.68 && green_axis <= -0.42 {
        return "Conservatorismo Sovranista";
    }
    if social_axis >= 0.55 && econ_axis >= 0.2 {
        return "Destra Nazionale Conservatrice";
    }
    if social_axis >= 0.58 {
        return "Conservatorismo Istituzionale";
    }
    if econ_axis >= 0.42 && social_axis >= 0.05 {
        return "Centro-Destra Liberale";
    }
    if econ_axis >= 0.18 && social_axis < 0.05 {
        return "Centro Riformista Europeo";
    }
    if green_axis >= 0.5 {
        return "Centro Ecologista Riformista";
    }
    if social_axis <= -0.25 {
        return "Liberalismo Progressista";
    }
    "Centro Moderato Pragmatico"
}

pub fn hash_string(input: &str) -> u32 {
    let mut hash = 2_166_136_261u32;
    for unit in input.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

pub fn seeded_float(seed: &str, salt: u32) -> f64 {
    f64::from(hash_string(&format!("{seed}:{salt}")) % 100_000) / 100_000.0
}

pub fn seeded_int(seed: &str, salt: u32, min: i32, max: i32) -> i32 {
    if max <= min {
        return min;
    }
    min + (hash_string(&format!("{seed}:{salt}")) % (max - min + 1) as u32) as i32
}

pub fn seeded_pick<'a, T>(seed: &str, salt: u32, items: &'a [T]) -> &'a T {
    &items[hash_string(&format!("{seed}:{salt}")) as usize % items.len()]
}

pub fn deterministic_unit(seed: &str) -> f64 {
    f64::from(hash_string(seed) % 100_000) / 100_000.0
}

pub fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

pub fn round1(value: f64) -> f64 {
    (value * 10.0 + 0.5).floor() / 10.0
}

pub fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

pub fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

pub struct CulturePool {
    pub male_first: &'static [&'static str],
    pub female_first: &'static [&'static str],
    pub last_names: &'static [&'static str],
    pub cities: &'static [&'static str],
    pub skin_tones: &'static [&'static str],
    pub hair_colors: &'static [&'static str],
    pub bg_tones: &'static [&'static str],
    pub suit_colors: &'static [&'static str],
    pub tie_colors: &'static [&'static str],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CultureKey {
    Italy,
    France,
    Germanic,
    Anglo,
    Hispanic,
    Lusophone,
    SlavicEast,
    Nordic,
    ArabicMena,
    PersianCentral,
    Israel,
    Turkey,
    EastAsia,
    Japan,
    SouthAsia,
    SubsaharanAfrica,
    Romania,
}

pub fn culture_pool(culture: CultureKey) -> &'static CulturePool {
    use crate::politician_pools::*;
    match culture {
        CultureKey::Italy => &ITALY,
        CultureKey::France => &FRANCE,
        CultureKey::Germanic => &GERMANIC,
        CultureKey::Anglo => &ANGLO,
        CultureKey::Hispanic => &HISPANIC,
        CultureKey::Lusophone => &LUSOPHONE,
        CultureKey::SlavicEast => &SLAVIC_EAST,
        CultureKey::Nordic => &NORDIC,
        CultureKey::ArabicMena => &ARABIC_MENA,
        CultureKey::PersianCentral => &PERSIAN_CENTRAL,
        CultureKey::Israel => &ISRAEL,
        CultureKey::Turkey => &TURKEY,
        CultureKey::EastAsia => &EAST_ASIA,
        CultureKey::Japan => &JAPAN,
        CultureKey::SouthAsia => &SOUTH_ASIA,
        CultureKey::SubsaharanAfrica => &SUBSAHARAN_AFRICA,
        CultureKey::Romania => &ROMANIA,
    }
}

pub fn resolve_culture(iso_num: &str, continent: &str) -> CultureKey {
    if iso_num == "380" {
        return CultureKey::Italy;
    }
    if iso_num == "642" {
        return CultureKey::Romania;
    }
    if iso_num == "392" {
        return CultureKey::Japan;
    }
    if iso_num == "376" {
        return CultureKey::Israel;
    }
    if iso_num == "792" {
        return CultureKey::Turkey;
    }
    if ["250", "056", "442", "332", "540", "260"].contains(&iso_num) {
        return CultureKey::France;
    }
    if ["276", "040", "756", "528"].contains(&iso_num) {
        return CultureKey::Germanic;
    }
    if [
        "840", "826", "124", "036", "554", "372", "388", "044", "084", "328", "780", "238",
    ]
    .contains(&iso_num)
    {
        return CultureKey::Anglo;
    }
    if ["752", "578", "246", "208", "352", "304"].contains(&iso_num) {
        return CultureKey::Nordic;
    }
    if ["076", "620", "024", "508", "624", "626"].contains(&iso_num) {
        return CultureKey::Lusophone;
    }
    if [
        "724", "484", "032", "170", "152", "604", "862", "218", "858", "600", "068", "192", "214",
        "188", "591", "320", "222", "340", "558", "630",
    ]
    .contains(&iso_num)
    {
        return CultureKey::Hispanic;
    }
    if [
        "682", "784", "634", "818", "012", "504", "788", "434", "368", "414", "512", "400", "422",
        "760", "887", "275", "729", "478", "732", "262",
    ]
    .contains(&iso_num)
    {
        return CultureKey::ArabicMena;
    }
    if ["364", "004", "762", "398", "860", "795", "417", "031"].contains(&iso_num) {
        return CultureKey::PersianCentral;
    }
    if ["356", "586", "050", "144", "524", "064"].contains(&iso_num) {
        return CultureKey::SouthAsia;
    }
    if [
        "156", "158", "410", "408", "704", "496", "116", "418", "764", "104", "458", "360", "096",
        "608",
    ]
    .contains(&iso_num)
    {
        return CultureKey::EastAsia;
    }
    if continent == "Europa" || iso_num == "268" || iso_num == "051" {
        return CultureKey::SlavicEast;
    }
    if continent == "Americhe" {
        return CultureKey::Hispanic;
    }
    if continent == "Asia" {
        return CultureKey::EastAsia;
    }
    if continent == "Oceania" {
        return CultureKey::Anglo;
    }
    CultureKey::SubsaharanAfrica
}

pub fn female_rate(culture: CultureKey) -> f64 {
    match culture {
        CultureKey::Nordic
        | CultureKey::Germanic
        | CultureKey::France
        | CultureKey::Anglo
        | CultureKey::Italy => 0.42,
        CultureKey::ArabicMena | CultureKey::PersianCentral => 0.22,
        _ => 0.34,
    }
}

pub fn build_portrait_spec(
    seed: &str,
    culture: CultureKey,
    gender: Gender,
    age: u32,
    uniform: bool,
) -> PortraitSpec {
    let pool = culture_pool(culture);
    let skin_tone = seeded_pick(seed, 11, pool.skin_tones).to_string();
    let base_hair = seeded_pick(seed, 12, pool.hair_colors);
    let hair_color = if age >= 63 {
        "#9ca3af"
    } else if age >= 57 && seeded_float(seed, 13) > 0.45 {
        "#7c828c"
    } else {
        base_hair
    }
    .to_string();
    let male_styles = [
        HairStyle::ShortPart,
        HairStyle::SlickBack,
        HairStyle::Cropped,
        if age >= 52 {
            HairStyle::Receding
        } else {
            HairStyle::ShortPart
        },
        if age >= 56 {
            HairStyle::SilverClassic
        } else {
            HairStyle::SlickBack
        },
    ];
    let female_styles = [
        HairStyle::WavyBob,
        HairStyle::Updo,
        HairStyle::ShortPart,
        if age >= 56 {
            HairStyle::SilverClassic
        } else {
            HairStyle::WavyBob
        },
    ];
    let hair_style = if gender == Gender::F {
        *seeded_pick(seed, 14, &female_styles)
    } else {
        *seeded_pick(seed, 14, &male_styles)
    };
    let suit_color = if uniform {
        "#1c2b22"
    } else {
        seeded_pick(seed, 15, pool.suit_colors)
    }
    .to_string();
    let tie_color = if uniform {
        "#854d0e"
    } else {
        seeded_pick(seed, 16, pool.tie_colors)
    }
    .to_string();
    let bg_tone = seeded_pick(seed, 17, pool.bg_tones).to_string();
    let glasses = seeded_float(seed, 18) < if age >= 54 { 0.44 } else { 0.24 };
    let mut beard = BeardStyle::None;
    if gender == Gender::M {
        let r = seeded_float(seed, 19);
        let beard_bias = match culture {
            CultureKey::ArabicMena
            | CultureKey::PersianCentral
            | CultureKey::Turkey
            | CultureKey::SouthAsia => 0.58,
            CultureKey::EastAsia | CultureKey::Japan => 0.14,
            _ => 0.34,
        };
        if r < beard_bias * 0.42 {
            beard = BeardStyle::Trimmed;
        } else if r < beard_bias * 0.78 {
            beard = BeardStyle::Stubble;
        } else if r < beard_bias {
            beard = BeardStyle::Mustache;
        }
    }
    let age_lines = if age >= 60 {
        2
    } else if age >= 48 {
        1
    } else {
        0
    };
    PortraitSpec {
        skin_tone,
        hair_color,
        hair_style,
        suit_color,
        tie_color,
        bg_tone,
        glasses,
        beard,
        age_lines,
        uniform,
    }
}

pub fn build_ministry_role_title(ministry: Ministry, leader_title: &str) -> String {
    match ministry {
        Ministry::HeadOfGovernment => {
            if leader_title.is_empty() {
                "Capo del Governo".into()
            } else {
                leader_title.to_string()
            }
        }
        Ministry::Economy => "Ministro dell’Economia e delle Finanze".into(),
        Ministry::Foreign => "Ministro degli Affari Esteri".into(),
        Ministry::Defense => "Ministro della Difesa".into(),
        Ministry::Interior => "Ministro dell’Interno".into(),
        Ministry::Energy => "Ministro dell’Energia e della Transizione".into(),
        Ministry::Health => "Ministro della Salute e del Welfare".into(),
        Ministry::Justice => "Ministro della Giustizia".into(),
        Ministry::Intelligence => "Direttore Nazionale Intelligence & Cyber".into(),
    }
}

pub fn build_ministry_role_title_string(ministry: Ministry, leader_title: &str) -> String {
    build_ministry_role_title(ministry, leader_title)
}

pub fn build_reserve_role_title(person: &Politician, parties: &[Party]) -> String {
    if person.party_id == "independent" {
        return "Tecnocrate Indipendente (Riserva)".into();
    }
    let Some(party) = parties.iter().find(|party| party.id == person.party_id) else {
        return "Esponente Parlamentare (Riserva)".into();
    };
    if party.in_coalition {
        format!("Esponente di Maggioranza ({})", party.short_label())
    } else {
        format!(
            "Leader / Parlamentare {} (Opposizione)",
            party.short_label()
        )
    }
}

impl Party {
    pub fn short_label(&self) -> &str {
        if self.short_name.is_empty() {
            &self.name
        } else {
            &self.short_name
        }
    }

    /// Web `getDistinctPartyColor`: garish Italian parties are overridden
    /// (`it_avs`/`it_lega`), otherwise use the party color, with a
    /// deterministic palette fallback when legacy data lacks it.
    pub fn display_color(&self) -> String {
        match self.id.as_str() {
            "it_avs" => return "#84cc16".into(),
            "it_lega" => return "#14b8a6".into(),
            _ => {}
        }
        if !self.color.is_empty() {
            return self.color.clone();
        }
        const PALETTE: [&str; 8] = [
            "#38bdf8", "#f97316", "#a78bfa", "#4ade80", "#eab308", "#f43f5e", "#2dd4bf", "#c084fc",
        ];
        let mut hash = 2_166_136_261u32;
        for byte in self.id.bytes() {
            hash ^= u32::from(byte);
            hash = hash.wrapping_mul(16_777_619);
        }
        PALETTE[(hash as usize) % PALETTE.len()].to_string()
    }
}

impl Politician {
    pub fn full_name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }
}

pub fn ministry_traits(ministry: Ministry) -> &'static [TraitId] {
    match ministry {
        Ministry::HeadOfGovernment => &[
            TraitId::IronChancellor,
            TraitId::CharismaticOrator,
            TraitId::BackroomBroker,
            TraitId::PopulistTribune,
        ],
        Ministry::Economy => &[
            TraitId::FiscalHawk,
            TraitId::PragmaticIndustrialist,
            TraitId::BackroomBroker,
        ],
        Ministry::Foreign => &[TraitId::DiplomaticEnvoy, TraitId::CharismaticOrator],
        Ministry::Defense => &[TraitId::DefenseArchitect, TraitId::IronChancellor],
        Ministry::Interior => &[
            TraitId::IronChancellor,
            TraitId::PopulistTribune,
            TraitId::ReformistJurist,
            TraitId::ControversialFigure,
        ],
        Ministry::Energy => &[
            TraitId::EnergyTechnocrat,
            TraitId::GreenVisionary,
            TraitId::PragmaticIndustrialist,
        ],
        Ministry::Health => &[TraitId::WelfareChampion, TraitId::ReformistJurist],
        Ministry::Justice => &[TraitId::ReformistJurist, TraitId::BackroomBroker],
        Ministry::Intelligence => &[TraitId::Spymaster, TraitId::DefenseArchitect],
    }
}

pub fn ministry_backgrounds(ministry: Ministry) -> &'static [&'static str] {
    match ministry {
        Ministry::HeadOfGovernment => &[
            "Già presidente di commissione parlamentare e leader di coalizione con lunga esperienza istituzionale.",
            "Ex governatore regionale e figura centrale nella definizione dell’agenda nazionale.",
            "Esperto negoziatore parlamentare, alla guida del partito di maggioranza relativa.",
        ],
        Ministry::Economy => &[
            "Economista macrofinanziario, già dirigente presso il Ministero del Tesoro e istituti bancari.",
            "Professore di finanza pubblica ed ex commissario alla competitività industriale.",
            "Manager d’impresa e analista fiscale specializzato in debito sovrano e commercio estero.",
        ],
        Ministry::Foreign => &[
            "Diplomatico di carriera con incarichi da ambasciatore nelle principali capitali partner.",
            "Giurista internazionale ed ex capo delegazione nei vertici multilaterali.",
            "Specialista in geopolitica commerciale e relazioni strategiche regionali.",
        ],
        Ministry::Defense => &[
            "Generale della riserva ed esperto di modernizzazione delle forze armate e logistica.",
            "Già presidente della commissione difesa e coordinatore dei programmi aerospaziali.",
            "Analista strategico con lunga esperienza nella cooperazione militare alleata.",
        ],
        Ministry::Interior => &[
            "Ex prefetto e responsabile della sicurezza territoriale e della protezione civile.",
            "Giurista amministrativo con esperienza nel governo locale e nella gestione dell’ordine pubblico.",
            "Parlamentare esperto di sicurezza urbana e coordinamento delle forze di polizia.",
        ],
        Ministry::Energy => &[
            "Ingegnere energetico con esperienza nella gestione di reti elettriche e impianti rinnovabili.",
            "Esperto di mercati del gas, interconnessioni transfrontaliere e transizione industriale.",
            "Dirigente del settore infrastrutture energetiche e sicurezza degli approvvigionamenti.",
        ],
        Ministry::Health => &[
            "Medico e dirigente sanitario specializzato in politiche ospedaliere e prevenzione pubblica.",
            "Economista del welfare con esperienza nella riforma di sanità e previdenza.",
            "Già direttore di dipartimento sanitario regionale e ricercatore di salute pubblica.",
        ],
        Ministry::Justice => &[
            "Ex magistrato e docente universitario di diritto costituzionale e amministrativo.",
            "Avvocato cassazionista impegnato nella digitalizzazione e trasparenza giudiziaria.",
            "Giurista riformatore con incarichi nella prevenzione della corruzione pubblica.",
        ],
        Ministry::Intelligence => &[
            "Veterano degli apparati di sicurezza nazionali, specializzato in cyberdifesa e controspionaggio.",
            "Ex alto ufficiale dell’intelligence strategica e protezione delle infrastrutture critiche.",
            "Analista di sicurezza informatica e coordinatore delle unità antiterrorismo.",
        ],
    }
}

pub fn build_ministry_bio(
    ministry: Ministry,
    nation_name: &str,
    capital: &str,
    party_name: Option<&str>,
) -> String {
    let affil = match party_name {
        Some(name) => format!("in quota {name}"),
        None => "con profilo tecnico indipendente".to_string(),
    };
    match ministry {
        Ministry::HeadOfGovernment => format!(
            "Guida l’esecutivo di {nation_name} da {capital} {affil}, coordinando la maggioranza e la strategia nazionale."
        ),
        Ministry::Economy => format!(
            "Amministra conti pubblici, debito sovrano e politiche di crescita di {nation_name} {affil}."
        ),
        Ministry::Foreign => format!(
            "Rappresenta {capital} nei tavoli bilaterali e multilaterali {affil}, curando alleanze ed export."
        ),
        Ministry::Defense => format!(
            "Dirige la strategia militare e la modernizzazione delle forze armate di {nation_name} {affil}."
        ),
        Ministry::Interior => format!(
            "Sovrintende a ordine pubblico, stabilità territoriale e gestione delle emergenze civili in {nation_name}."
        ),
        Ministry::Energy => format!(
            "Pianifica la sicurezza elettrica, i cantieri energetici e la transizione industriale di {nation_name}."
        ),
        Ministry::Health => format!(
            "Coordina il sistema sanitario e i programmi di tutela sociale per famiglie e lavoratori di {nation_name}."
        ),
        Ministry::Justice => format!(
            "Presidia lo Stato di diritto, le riforme giudiziarie e gli standard di integrità istituzionale a {capital}."
        ),
        Ministry::Intelligence => format!(
            "Dirige l’intelligence strategica, il controspionaggio e la difesa cibernetica delle infrastrutture di {nation_name}."
        ),
    }
}

pub fn pick_unique_name(
    seed_base: &str,
    salt: u32,
    culture: CultureKey,
    gender: Gender,
    used_names: &mut HashSet<String>,
) -> (String, String) {
    let pool = culture_pool(culture);
    let first_pool = if gender == Gender::F {
        pool.female_first
    } else {
        pool.male_first
    };
    for attempt in 0..24u32 {
        let first_name = seeded_pick(seed_base, salt + attempt * 31, first_pool);
        let last_name = seeded_pick(seed_base, salt + 7 + attempt * 37, pool.last_names);
        let full = format!("{first_name} {last_name}");
        if !used_names.contains(&full) {
            used_names.insert(full);
            return (first_name.to_string(), last_name.to_string());
        }
    }
    let first_name = first_pool[0].to_string();
    let last_name = pool.last_names[used_names.len() % pool.last_names.len()].to_string();
    used_names.insert(format!("{first_name} {last_name}"));
    (first_name, last_name)
}

pub struct GenerateOptions<'a> {
    pub id: String,
    pub iso_num: &'a str,
    pub nation_name: &'a str,
    pub capital: &'a str,
    pub continent: &'a str,
    pub leader_title: &'a str,
    pub ministry: Option<Ministry>,
    pub party: Option<&'a Party>,
    pub is_major: bool,
    pub used_names: &'a mut HashSet<String>,
    pub salt: u32,
    pub force_technocrat: bool,
    pub preferred_ministry_for_bio: Option<Ministry>,
}

pub fn generate_procedural_politician(opts: GenerateOptions<'_>) -> Politician {
    let culture = resolve_culture(opts.iso_num, opts.continent);
    let pool = culture_pool(culture);
    let seed = format!("{}:{}:{}", opts.iso_num, opts.id, opts.salt);
    let female_rate = female_rate(culture);
    let gender = if seeded_float(&seed, 1) < female_rate {
        Gender::F
    } else {
        Gender::M
    };
    let (first_name, last_name) = pick_unique_name(&seed, 3, culture, gender, opts.used_names);
    let age_min = if opts.ministry == Some(Ministry::HeadOfGovernment) {
        46
    } else if opts.force_technocrat {
        44
    } else {
        38
    };
    let age_max = if opts.ministry == Some(Ministry::HeadOfGovernment) {
        68
    } else {
        66
    };
    let age = seeded_int(&seed, 5, age_min, age_max).max(0) as u32;
    let birthplace = if seeded_float(&seed, 6) < 0.42
        && !opts.capital.is_empty()
        && !opts.capital.starts_with("Capitale (")
    {
        opts.capital.to_string()
    } else {
        seeded_pick(&seed, 7, pool.cities).to_string()
    };
    let party = if opts.force_technocrat {
        None
    } else {
        opts.party
    };
    let econ_axis = if let Some(party) = party {
        clamp(
            js_round((party.econ_axis + (seeded_float(&seed, 8) - 0.5) * 0.14) * 100.0) / 100.0,
            -1.0,
            1.0,
        )
    } else {
        js_round((seeded_float(&seed, 8) - 0.5) * 0.22 * 100.0) / 100.0
    };
    let social_axis = if let Some(party) = party {
        clamp(
            js_round((party.social_axis + (seeded_float(&seed, 9) - 0.5) * 0.14) * 100.0) / 100.0,
            -1.0,
            1.0,
        )
    } else {
        js_round((seeded_float(&seed, 9) - 0.5) * 0.20 * 100.0) / 100.0
    };
    let green_axis = if let Some(party) = party {
        clamp(
            js_round((party.green_axis + (seeded_float(&seed, 10) - 0.5) * 0.16) * 100.0) / 100.0,
            -1.0,
            1.0,
        )
    } else {
        js_round((seeded_float(&seed, 10) - 0.5) * 0.24 * 100.0) / 100.0
    };
    let major_bonus = if opts.is_major { 6 } else { 0 };
    let competence = if opts.force_technocrat {
        f64::from(seeded_int(&seed, 21, 76, 92))
    } else {
        clamp(
            f64::from(seeded_int(&seed, 21, 56, 84) + major_bonus),
            45.0,
            95.0,
        )
    };
    let loyalty = if opts.ministry == Some(Ministry::HeadOfGovernment) {
        f64::from(seeded_int(&seed, 22, 90, 98))
    } else if opts.force_technocrat {
        f64::from(seeded_int(&seed, 22, 72, 86))
    } else {
        f64::from(seeded_int(&seed, 22, 58, 88))
    };
    let charisma = if opts.ministry == Some(Ministry::HeadOfGovernment) {
        f64::from(seeded_int(&seed, 23, 68, 90))
    } else if opts.force_technocrat {
        f64::from(seeded_int(&seed, 23, 52, 74))
    } else {
        f64::from(seeded_int(&seed, 23, 50, 86))
    };
    let integrity = if opts.force_technocrat {
        f64::from(seeded_int(&seed, 24, 78, 94))
    } else {
        clamp(
            f64::from(seeded_int(&seed, 24, 52, 86) + if opts.is_major { 3 } else { 0 }),
            40.0,
            95.0,
        )
    };
    let ambition = if opts.ministry == Some(Ministry::HeadOfGovernment) {
        f64::from(seeded_int(&seed, 25, 76, 94))
    } else if opts.force_technocrat {
        f64::from(seeded_int(&seed, 25, 38, 62))
    } else {
        f64::from(seeded_int(&seed, 25, 48, 88))
    };
    let trait_context = opts
        .ministry
        .or(opts.preferred_ministry_for_bio)
        .unwrap_or(Ministry::Economy);
    let primary_trait = *seeded_pick(&seed, 26, ministry_traits(trait_context));
    let mut traits = vec![primary_trait];
    if opts.ministry == Some(Ministry::HeadOfGovernment)
        || opts.force_technocrat
        || seeded_float(&seed, 27) < 0.38
    {
        let second_trait = if opts.force_technocrat {
            match trait_context {
                Ministry::Economy => Some(TraitId::PragmaticIndustrialist),
                Ministry::Energy => Some(TraitId::GreenVisionary),
                Ministry::Justice => Some(TraitId::FiscalHawk),
                Ministry::Health => Some(TraitId::ReformistJurist),
                _ => Some(TraitId::PragmaticIndustrialist),
            }
        } else if green_axis >= 0.55 {
            Some(TraitId::GreenVisionary)
        } else if econ_axis <= -0.45 {
            Some(TraitId::WelfareChampion)
        } else if econ_axis >= 0.55 {
            Some(TraitId::FiscalHawk)
        } else if integrity < 58.0 {
            Some(TraitId::ControversialFigure)
        } else {
            Some(*seeded_pick(
                &seed,
                28,
                &[
                    TraitId::PragmaticIndustrialist,
                    TraitId::CharismaticOrator,
                    TraitId::BackroomBroker,
                    TraitId::DiplomaticEnvoy,
                ],
            ))
        };
        if let Some(second_trait) = second_trait {
            if !traits.contains(&second_trait) {
                traits.push(second_trait);
            }
        }
    }
    let is_military_uniform = (opts.ministry == Some(Ministry::Defense)
        && seeded_float(&seed, 29) < 0.45)
        || (opts.ministry == Some(Ministry::Intelligence) && seeded_float(&seed, 30) < 0.55)
        || (opts.force_technocrat
            && matches!(
                opts.preferred_ministry_for_bio,
                Some(Ministry::Defense) | Some(Ministry::Intelligence)
            ));
    let role_title = if let Some(ministry) = opts.ministry {
        build_ministry_role_title_string(ministry, opts.leader_title)
    } else if opts.force_technocrat {
        match opts.preferred_ministry_for_bio {
            Some(ministry) => format!(
                "Tecnocrate Indipendente ({})",
                ministry_meta(ministry).short_label
            ),
            None => "Tecnocrate Indipendente di Alto Profilo".to_string(),
        }
    } else if let Some(party) = party {
        if party.in_coalition {
            format!("Capogruppo parlamentare {}", party.short_label())
        } else {
            format!("Leader {} (Opposizione)", party.short_label())
        }
    } else {
        "Esperto Istituzionale Indipendente".to_string()
    };
    let bio = if let Some(ministry) = opts.ministry {
        build_ministry_bio(
            ministry,
            opts.nation_name,
            opts.capital,
            party.map(|party| party.name.as_str()),
        )
    } else if opts.force_technocrat {
        format!(
            "Profilo tecnico indipendente specializzato in {}, disponibile per incarichi di governo in {}.",
            ministry_meta(trait_context).label.to_lowercase(),
            opts.nation_name
        )
    } else if let Some(party) = party {
        if party.in_coalition {
            format!(
                "Esponente di spicco di {}, coordina la linea parlamentare della maggioranza a {}.",
                party.name, opts.capital
            )
        } else {
            format!(
                "Figura di riferimento dell’opposizione per {}, pronto a guidare un’alternativa di governo in {}.",
                party.name, opts.nation_name
            )
        }
    } else {
        format!(
            "Consigliere strategico indipendente attivo presso le istituzioni di {}.",
            opts.capital
        )
    };
    let background = seeded_pick(&seed, 31, ministry_backgrounds(trait_context)).to_string();
    let ideology_label = derive_ideology_label(econ_axis, social_axis, green_axis);
    let portrait = build_portrait_spec(&seed, culture, gender, age, is_military_uniform);
    let tenure_days = if opts.ministry.is_some() {
        seeded_int(&seed, 32, 180, 720).max(0) as u32
    } else {
        0
    };
    Politician {
        id: opts.id,
        first_name,
        last_name,
        age,
        gender,
        birthplace,
        party_id: party
            .map(|party| party.id.clone())
            .unwrap_or_else(|| "independent".into()),
        role_title,
        ministry: opts.ministry,
        ideology_label: ideology_label.to_string(),
        econ_axis,
        social_axis,
        green_axis,
        bio,
        background,
        competence,
        loyalty,
        charisma,
        integrity,
        ambition,
        traits,
        portrait,
        portrait_key: None,
        in_scandal: false,
        scandal_headline: None,
        scandal_months: 0,
        tenure_days,
    }
}

/// Fallback roster generation for nations without a stored seed roster (web steps
/// 2-4: guarantee 9 ministries, opposition leaders, then reserve depth).
pub fn generate_nation_politicians(
    nation: &NationEconomy,
    identity: &NationIdentity,
) -> Vec<Politician> {
    let culture = resolve_culture(&identity.iso_num, &identity.continent);
    let _ = culture;
    let mut roster: Vec<Politician> = Vec::new();
    let mut used_names: HashSet<String> = HashSet::new();
    let mut filled: Vec<Ministry> = Vec::new();
    let coalition: Vec<&Party> = {
        let mut parties: Vec<&Party> = nation
            .parties
            .iter()
            .filter(|party| party.in_coalition)
            .collect();
        parties.sort_by_key(|party| std::cmp::Reverse(party.seats));
        parties
    };
    let coalition_pool: Vec<&Party> = if coalition.is_empty() {
        nation.parties.iter().collect()
    } else {
        coalition.clone()
    };
    for (idx, ministry) in crate::cabinet::MINISTRY_ORDER.iter().copied().enumerate() {
        let iso = &identity.iso_num;
        let use_technocrat = (ministry == Ministry::Intelligence
            && seeded_float(iso, 400 + idx as u32) < 0.7)
            || (ministry == Ministry::Health && seeded_float(iso, 410 + idx as u32) < 0.35);
        let assigned_party = if !use_technocrat && !coalition_pool.is_empty() {
            if ministry == Ministry::HeadOfGovernment {
                Some(coalition_pool[0])
            } else {
                Some(coalition_pool[idx % coalition_pool.len()])
            }
        } else {
            None
        };
        let pol = generate_procedural_politician(GenerateOptions {
            id: format!("pol_{}_min_{}", iso, ministry_key(ministry)),
            iso_num: iso,
            nation_name: &identity.name,
            capital: &identity.capital,
            continent: &identity.continent,
            leader_title: &identity.leader_title,
            ministry: Some(ministry),
            party: assigned_party,
            is_major: identity.is_major,
            used_names: &mut used_names,
            salt: 100 + idx as u32 * 17,
            force_technocrat: use_technocrat,
            preferred_ministry_for_bio: None,
        });
        roster.push(pol);
        filled.push(ministry);
    }
    let mut represented: HashSet<String> = HashSet::new();
    let mut reserve_counter = 1u32;
    let mut opposition: Vec<&Party> = nation
        .parties
        .iter()
        .filter(|party| !party.in_coalition)
        .collect();
    opposition.sort_by_key(|party| std::cmp::Reverse(party.seats));
    for party in opposition {
        let in_roster = roster.iter().any(|person| person.party_id == party.id);
        if in_roster || represented.contains(&party.id) {
            continue;
        }
        let preferred = if party.green_axis >= 0.6 {
            Some(Ministry::Energy)
        } else if party.econ_axis <= -0.4 {
            Some(Ministry::Health)
        } else {
            Some(Ministry::Economy)
        };
        let mut leader = generate_procedural_politician(GenerateOptions {
            id: format!("pol_{}_opp_{}", identity.iso_num, party.id),
            iso_num: &identity.iso_num,
            nation_name: &identity.name,
            capital: &identity.capital,
            continent: &identity.continent,
            leader_title: &identity.leader_title,
            ministry: None,
            party: Some(party),
            is_major: identity.is_major,
            used_names: &mut used_names,
            salt: 300 + reserve_counter * 23,
            force_technocrat: false,
            preferred_ministry_for_bio: preferred,
        });
        leader.charisma = clamp(leader.charisma + 6.0, 55.0, 92.0);
        leader.ambition = clamp(leader.ambition + 8.0, 62.0, 95.0);
        roster.push(leader);
        represented.insert(party.id.clone());
        reserve_counter += 1;
    }
    let target_min = if identity.iso_num == "380" { 17 } else { 15 };
    let specialties = [
        Ministry::Economy,
        Ministry::Energy,
        Ministry::Foreign,
        Ministry::Health,
        Ministry::Justice,
        Ministry::Defense,
    ];
    let mut extra_idx = 0u32;
    while roster.len() < target_min && extra_idx < 10 {
        let is_tech = extra_idx.is_multiple_of(2);
        let party = if is_tech {
            None
        } else if !coalition_pool.is_empty() {
            Some(coalition_pool[(extra_idx as usize) % coalition_pool.len()])
        } else {
            None
        };
        let specialty = specialties[(extra_idx as usize) % specialties.len()];
        let pol = generate_procedural_politician(GenerateOptions {
            id: format!("pol_{}_res_{}", identity.iso_num, extra_idx + 1),
            iso_num: &identity.iso_num,
            nation_name: &identity.name,
            capital: &identity.capital,
            continent: &identity.continent,
            leader_title: &identity.leader_title,
            ministry: None,
            party,
            is_major: identity.is_major,
            used_names: &mut used_names,
            salt: 600 + extra_idx * 29,
            force_technocrat: is_tech,
            preferred_ministry_for_bio: Some(specialty),
        });
        roster.push(pol);
        extra_idx += 1;
    }
    let _ = culture;
    let _ = filled;
    roster
}

pub fn ministry_key(ministry: Ministry) -> &'static str {
    match ministry {
        Ministry::HeadOfGovernment => "head_of_government",
        Ministry::Economy => "economy",
        Ministry::Foreign => "foreign",
        Ministry::Defense => "defense",
        Ministry::Interior => "interior",
        Ministry::Energy => "energy",
        Ministry::Health => "health",
        Ministry::Justice => "justice",
        Ministry::Intelligence => "intelligence",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NationIdentity {
    pub iso_num: String,
    pub name: String,
    pub capital: String,
    pub continent: String,
    pub leader_title: String,
    pub is_major: bool,
}

impl From<&NationEconomy> for NationIdentity {
    fn from(nation: &NationEconomy) -> Self {
        Self {
            iso_num: nation.iso_num.clone(),
            name: nation.name.clone(),
            capital: nation.capital.clone(),
            continent: nation.continent.clone(),
            leader_title: nation.leader_title.clone(),
            is_major: nation.is_major,
        }
    }
}

fn copy_identity_from_seed(person: &mut Politician, seed: &Politician) {
    if person.first_name.is_empty() && person.last_name.is_empty() {
        person.first_name = seed.first_name.clone();
        person.last_name = seed.last_name.clone();
        person.age = seed.age;
        person.gender = seed.gender;
        person.tenure_days = seed.tenure_days;
    }
    if person.age == 0 {
        person.age = seed.age;
    }
    if person.birthplace.is_empty() {
        person.birthplace = seed.birthplace.clone();
    }
    if person.role_title.is_empty() {
        person.role_title = seed.role_title.clone();
    }
    if person.ideology_label.is_empty() {
        person.ideology_label = seed.ideology_label.clone();
    }
    if person.bio.is_empty() {
        person.bio = seed.bio.clone();
    }
    if person.background.is_empty() {
        person.background = seed.background.clone();
    }
    if person.portrait.is_empty() {
        person.portrait = seed.portrait.clone();
    }
    if person.portrait_key.is_none() {
        person.portrait_key = seed.portrait_key.clone();
    }
}

fn fill_identity_fallback(
    person: &mut Politician,
    identity: &NationIdentity,
    parties: &[Party],
    used_names: &mut HashSet<String>,
) {
    let missing_core = person.first_name.is_empty() && person.last_name.is_empty();
    let culture = resolve_culture(&identity.iso_num, &identity.continent);
    let seed = format!("{}:{}:0", identity.iso_num, person.id);
    if missing_core {
        let rate = female_rate(culture);
        person.gender = if seeded_float(&seed, 1) < rate {
            Gender::F
        } else {
            Gender::M
        };
        let (first, last) = pick_unique_name(&seed, 3, culture, person.gender, used_names);
        person.first_name = first;
        person.last_name = last;
    }
    if person.age == 0 {
        let age_min = if person.ministry == Some(Ministry::HeadOfGovernment) {
            46
        } else {
            38
        };
        let age_max = if person.ministry == Some(Ministry::HeadOfGovernment) {
            68
        } else {
            66
        };
        person.age = seeded_int(&seed, 5, age_min, age_max).max(0) as u32;
    }
    if person.birthplace.is_empty() {
        let pool = culture_pool(culture);
        person.birthplace = if seeded_float(&seed, 6) < 0.42
            && !identity.capital.is_empty()
            && !identity.capital.starts_with("Capitale (")
        {
            identity.capital.clone()
        } else {
            seeded_pick(&seed, 7, pool.cities).to_string()
        };
    }
    if person.role_title.is_empty() {
        person.role_title = if let Some(ministry) = person.ministry {
            build_ministry_role_title_string(ministry, &identity.leader_title)
        } else {
            build_reserve_role_title(person, parties)
        };
    }
    if person.ideology_label.is_empty() {
        person.ideology_label =
            derive_ideology_label(person.econ_axis, person.social_axis, person.green_axis)
                .to_string();
    }
    if person.bio.is_empty() || person.background.is_empty() {
        let party_name = parties
            .iter()
            .find(|party| party.id == person.party_id)
            .map(|party| party.name.clone());
        let context = person.ministry.unwrap_or(Ministry::Economy);
        if person.bio.is_empty() {
            person.bio = if let Some(ministry) = person.ministry {
                build_ministry_bio(
                    ministry,
                    &identity.name,
                    &identity.capital,
                    party_name.as_deref(),
                )
            } else if person.party_id == "independent" {
                format!(
                    "Profilo tecnico indipendente specializzato in {}, disponibile per incarichi di governo in {}.",
                    ministry_meta(context).label.to_lowercase(),
                    identity.name
                )
            } else {
                format!(
                    "Esponente politico attivo nelle istituzioni di {}.",
                    identity.capital
                )
            };
        }
        if person.background.is_empty() {
            person.background = seeded_pick(&seed, 31, ministry_backgrounds(context)).to_string();
        }
    }
    if person.portrait.is_empty() {
        let uniform = (person.ministry == Some(Ministry::Defense)
            && seeded_float(&seed, 29) < 0.45)
            || (person.ministry == Some(Ministry::Intelligence) && seeded_float(&seed, 30) < 0.55);
        person.portrait = build_portrait_spec(&seed, culture, person.gender, person.age, uniform);
    }
    if missing_core && person.ministry.is_some() && person.tenure_days == 0 {
        person.tenure_days = seeded_int(&seed, 32, 180, 720).max(0) as u32;
    }
}

fn hydrate_identity(
    person: &mut Politician,
    seed_person: Option<&Politician>,
    identity: &NationIdentity,
    parties: &[Party],
    used_names: &mut HashSet<String>,
) {
    if let Some(seed) = seed_person {
        copy_identity_from_seed(person, seed);
    }
    let needs = person.first_name.is_empty()
        || person.last_name.is_empty()
        || person.age == 0
        || person.birthplace.is_empty()
        || person.role_title.is_empty()
        || person.ideology_label.is_empty()
        || person.bio.is_empty()
        || person.background.is_empty()
        || person.portrait.is_empty();
    if needs {
        fill_identity_fallback(person, identity, parties, used_names);
    }
    if !person.first_name.is_empty() {
        used_names.insert(person.full_name());
    }
}

/// Ensure a nation roster exists and every politician has complete identity
/// fields (legacy saves with 13-field politicians or empty politicians).
pub fn ensure_nation_politicians(
    nation: &mut NationEconomy,
    seed_roster: Option<&[Politician]>,
    identity: Option<NationIdentity>,
) {
    let identity = identity.unwrap_or_else(|| NationIdentity::from(&*nation));
    let needs_roster = nation.politicians.is_empty();
    if !needs_roster
        && nation.politicians.iter().all(|person| {
            !person.first_name.is_empty()
                && !person.last_name.is_empty()
                && !person.role_title.is_empty()
                && !person.ideology_label.is_empty()
                && !person.bio.is_empty()
                && !person.background.is_empty()
                && !person.portrait.is_empty()
                && person.age > 0
        })
    {
        return;
    }
    if needs_roster {
        let roster = match seed_roster {
            Some(seed) => seed.to_vec(),
            None => generate_nation_politicians(nation, &identity),
        };
        nation.politicians = roster;
    }
    let mut used_names: HashSet<String> = HashSet::new();
    for person in &nation.politicians {
        if !person.first_name.is_empty() || !person.last_name.is_empty() {
            used_names.insert(person.full_name());
        }
    }
    let mut updated = Vec::with_capacity(nation.politicians.len());
    for mut person in nation.politicians.drain(..) {
        let seed_person = seed_roster
            .and_then(|roster| roster.iter().find(|candidate| candidate.id == person.id))
            .cloned();
        hydrate_identity(
            &mut person,
            seed_person.as_ref(),
            &identity,
            &nation.parties,
            &mut used_names,
        );
        updated.push(person);
    }
    nation.politicians = updated;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cabinet::MINISTRY_ORDER;

    #[test]
    fn metadata_tables_match_typescript_counts_and_texts() {
        assert_eq!(MINISTRY_METAS.len(), 9);
        assert_eq!(TRAIT_METAS.len(), 14);
        assert_eq!(CABINET_DIRECTIVES.len(), 4);
        assert_eq!(ministry_meta(Ministry::Health).label, "Salute e Welfare");
        assert_eq!(ministry_meta(Ministry::Health).short_label, "Salute");
        assert_eq!(trait_meta(TraitId::FiscalHawk).label, "Falco dei Conti");
        assert_eq!(trait_meta(TraitId::FiscalHawk).tone, "mixed");
        assert_eq!(
            CabinetDirectiveId::FastTrackEnergy.meta().title,
            "Decreto Energia Fast-Track"
        );
        assert_eq!(CabinetDirectiveId::PublicAddress.meta().cooldown_days, 60);
        let count: usize = MINISTRY_ORDER
            .iter()
            .map(|ministry| scandal_headlines(*ministry).len())
            .sum();
        assert_eq!(count, 17);
        assert_eq!(
            technocrat_traits(Some(Ministry::Interior)),
            [TraitId::ReformistJurist, TraitId::IronChancellor]
        );
        assert_eq!(
            technocrat_traits(Some(Ministry::HeadOfGovernment)),
            [TraitId::PragmaticIndustrialist, TraitId::FiscalHawk]
        );
        assert_eq!(
            technocrat_traits(None),
            [TraitId::FiscalHawk, TraitId::PragmaticIndustrialist]
        );
    }

    #[test]
    fn ideology_labels_follow_the_web_thresholds() {
        assert_eq!(
            derive_ideology_label(0.0, 0.0, 0.0),
            "Tecnocrate Indipendente"
        );
        assert_eq!(derive_ideology_label(-0.7, 0.0, 0.8), "Sinistra Ecologista");
        assert_eq!(
            derive_ideology_label(-0.5, 0.0, 0.0),
            "Movimento Civico-Populista"
        );
        assert_eq!(
            derive_ideology_label(-0.7, -0.4, 0.0),
            "Sinistra Progressista"
        );
        assert_eq!(
            derive_ideology_label(-0.12, 0.4, 0.0),
            "Centro Moderato Pragmatico"
        );
        assert_eq!(
            derive_ideology_label(0.5, 0.1, 0.0),
            "Centro-Destra Liberale"
        );
        assert_eq!(
            derive_ideology_label(0.3, 0.0, 0.0),
            "Centro Riformista Europeo"
        );
        assert_eq!(
            derive_ideology_label(0.0, 0.7, -0.5),
            "Conservatorismo Sovranista"
        );
    }

    #[test]
    fn culture_pools_cover_sixteen_cultures_and_portraits_are_deterministic() {
        let cultures = [
            CultureKey::Italy,
            CultureKey::France,
            CultureKey::Germanic,
            CultureKey::Anglo,
            CultureKey::Hispanic,
            CultureKey::Lusophone,
            CultureKey::SlavicEast,
            CultureKey::Nordic,
            CultureKey::ArabicMena,
            CultureKey::PersianCentral,
            CultureKey::Israel,
            CultureKey::Turkey,
            CultureKey::EastAsia,
            CultureKey::Japan,
            CultureKey::SouthAsia,
            CultureKey::SubsaharanAfrica,
            CultureKey::Romania,
        ];
        assert_eq!(cultures.len(), 17);
        for culture in cultures {
            let pool = culture_pool(culture);
            assert!(!pool.male_first.is_empty());
            assert!(!pool.female_first.is_empty());
            assert!(!pool.last_names.is_empty());
            assert!(!pool.cities.is_empty());
            assert!(!pool.skin_tones.is_empty());
        }
        assert_eq!(resolve_culture("380", "Europa"), CultureKey::Italy);
        assert_eq!(resolve_culture("642", "Europa"), CultureKey::Romania);
        assert_eq!(resolve_culture("392", "Asia"), CultureKey::Japan);
        assert_eq!(resolve_culture("376", "Asia"), CultureKey::Israel);
        assert_eq!(resolve_culture("792", "Asia"), CultureKey::Turkey);
        assert_eq!(resolve_culture("250", "Europa"), CultureKey::France);
        assert_eq!(resolve_culture("276", "Europa"), CultureKey::Germanic);
        assert_eq!(resolve_culture("840", "Americhe"), CultureKey::Anglo);
        assert_eq!(resolve_culture("076", "Americhe"), CultureKey::Lusophone);
        assert_eq!(resolve_culture("356", "Asia"), CultureKey::SouthAsia);
        assert_eq!(resolve_culture("156", "Asia"), CultureKey::EastAsia);
        assert_eq!(resolve_culture("268", "Europa"), CultureKey::SlavicEast);
        assert_eq!(resolve_culture("999", "Oceania"), CultureKey::Anglo);
        let spec = build_portrait_spec("seed:one", CultureKey::Italy, Gender::F, 64, false);
        let same = build_portrait_spec("seed:one", CultureKey::Italy, Gender::F, 64, false);
        assert_eq!(spec, same);
        assert_eq!(spec.hair_color, "#9ca3af");
        assert_eq!(spec.age_lines, 2);
        assert!(spec.skin_tone.starts_with('#'));
        assert!(spec.suit_color.starts_with('#'));
        let uniform = build_portrait_spec("seed:three", CultureKey::Germanic, Gender::M, 40, true);
        assert!(uniform.uniform);
        assert_eq!(uniform.suit_color, "#1c2b22");
        assert_eq!(uniform.tie_color, "#854d0e");
        assert_eq!(uniform.age_lines, 0);
    }

    #[test]
    fn role_titles_match_ministry_meta_and_reserve_rules() {
        assert_eq!(
            build_ministry_role_title(Ministry::HeadOfGovernment, "Presidente del Consiglio"),
            "Presidente del Consiglio"
        );
        assert_eq!(
            build_ministry_role_title(Ministry::HeadOfGovernment, ""),
            "Capo del Governo"
        );
        assert_eq!(
            build_ministry_role_title(Ministry::Economy, ""),
            "Ministro dell’Economia e delle Finanze"
        );
        assert_eq!(
            build_ministry_role_title(Ministry::Intelligence, ""),
            "Direttore Nazionale Intelligence & Cyber"
        );
        let italy = crate::economy::economy_for("380").expect("italy");
        let mut person = italy.politicians[0].clone();
        assert_eq!(
            build_reserve_role_title(&person, &italy.parties),
            "Esponente di Maggioranza (BAS)"
        );
        person.party_id = "it_pd".into();
        assert_eq!(
            build_reserve_role_title(&person, &italy.parties),
            "Leader / Parlamentare FUC (Opposizione)"
        );
        person.party_id = "independent".into();
        assert_eq!(
            build_reserve_role_title(&person, &italy.parties),
            "Tecnocrate Indipendente (Riserva)"
        );
        person.party_id = "missing_party".into();
        assert_eq!(
            build_reserve_role_title(&person, &italy.parties),
            "Esponente Parlamentare (Riserva)"
        );
    }

    #[test]
    fn procedural_generation_is_deterministic_and_technocrat_profile_matches_web() {
        let italy = crate::economy::economy_for("380").expect("italy");
        let party = italy
            .parties
            .iter()
            .find(|party| party.id == "it_fdi")
            .expect("fdi");
        let generate = |id: &str, salt: u32| {
            let mut used_names = HashSet::new();
            generate_procedural_politician(GenerateOptions {
                id: id.to_string(),
                iso_num: "380",
                nation_name: "Italia",
                capital: "Roma",
                continent: "Europa",
                leader_title: "Presidente del Consiglio",
                ministry: Some(Ministry::Health),
                party: Some(party),
                is_major: true,
                used_names: &mut used_names,
                salt,
                force_technocrat: false,
                preferred_ministry_for_bio: None,
            })
        };
        let first = generate("pol_380_test", 42);
        let second = generate("pol_380_test", 42);
        assert_eq!(first, second);
        assert!(!first.first_name.is_empty());
        assert!(!first.last_name.is_empty());
        assert!((38..=66).contains(&first.age));
        assert!((180..=720).contains(&first.tenure_days));
        assert_eq!(first.role_title, "Ministro della Salute e del Welfare");
        assert!(!first.bio.is_empty());
        assert!(!first.background.is_empty());
        assert!(!first.portrait.is_empty());
        assert_eq!(
            first.ideology_label,
            derive_ideology_label(first.econ_axis, first.social_axis, first.green_axis)
        );
        let different = generate("pol_380_other", 42);
        assert_ne!(first.full_name(), different.full_name());

        let mut used_names = HashSet::new();
        let technocrat = generate_procedural_politician(GenerateOptions {
            id: "pol_380_recruited_1_1".into(),
            iso_num: "380",
            nation_name: "Italia",
            capital: "Roma",
            continent: "Europa",
            leader_title: "Presidente del Consiglio",
            ministry: None,
            party: None,
            is_major: true,
            used_names: &mut used_names,
            salt: 900 + 13 + 17 * 41,
            force_technocrat: true,
            preferred_ministry_for_bio: Some(Ministry::Energy),
        });
        assert_eq!(technocrat.party_id, "independent");
        assert!(technocrat.competence >= 76.0 && technocrat.competence <= 92.0);
        assert!(technocrat.loyalty >= 72.0 && technocrat.loyalty <= 86.0);
        assert!(technocrat.integrity >= 78.0 && technocrat.integrity <= 94.0);
        assert!(technocrat.charisma >= 52.0 && technocrat.charisma <= 74.0);
        assert!(technocrat.ambition >= 38.0 && technocrat.ambition <= 62.0);
        assert!(technocrat.traits.contains(&TraitId::EnergyTechnocrat));
        assert!(technocrat.traits.contains(&TraitId::GreenVisionary));
        assert_eq!(technocrat.role_title, "Tecnocrate Indipendente (Energia)");
        assert_eq!(technocrat.tenure_days, 0);
        let mut used_names = HashSet::new();
        let transversal = generate_procedural_politician(GenerateOptions {
            id: "pol_380_recruited_1_2".into(),
            iso_num: "380",
            nation_name: "Italia",
            capital: "Roma",
            continent: "Europa",
            leader_title: "Presidente del Consiglio",
            ministry: None,
            party: None,
            is_major: true,
            used_names: &mut used_names,
            salt: 950,
            force_technocrat: true,
            preferred_ministry_for_bio: None,
        });
        assert_eq!(
            transversal.role_title,
            "Tecnocrate Indipendente di Alto Profilo"
        );
        assert!(transversal.traits.contains(&TraitId::FiscalHawk));
        assert!(transversal
            .traits
            .contains(&TraitId::PragmaticIndustrialist));
    }

    fn strip_identity(nation: &mut NationEconomy) -> Vec<(String, f64, f64, f64, f64, f64)> {
        let snapshot: Vec<(String, f64, f64, f64, f64, f64)> = nation
            .politicians
            .iter()
            .map(|person| {
                (
                    person.id.clone(),
                    person.competence,
                    person.loyalty,
                    person.charisma,
                    person.integrity,
                    person.ambition,
                )
            })
            .collect();
        for person in &mut nation.politicians {
            person.first_name.clear();
            person.last_name.clear();
            person.age = 0;
            person.gender = Gender::M;
            person.birthplace.clear();
            person.role_title.clear();
            person.ideology_label.clear();
            person.bio.clear();
            person.background.clear();
            person.portrait = PortraitSpec::default();
            person.portrait_key = None;
            person.scandal_headline = None;
            person.tenure_days = 0;
        }
        snapshot
    }

    #[test]
    fn legacy_seed_roster_without_identity_hydrates_without_changing_stats() {
        let mut italy = crate::economy::economy_for("380").expect("italy");
        let identity = NationIdentity::from(&italy);
        let snapshot = strip_identity(&mut italy);
        let seed_source = italy.politicians.clone();
        let mut first = italy.clone();
        ensure_nation_politicians(&mut first, Some(&seed_source), Some(identity.clone()));
        let mut second = italy.clone();
        ensure_nation_politicians(&mut second, Some(&seed_source), Some(identity));
        for person in &first.politicians {
            assert!(!person.first_name.is_empty());
            assert!(!person.last_name.is_empty());
            assert!(!person.role_title.is_empty());
            assert!(!person.ideology_label.is_empty());
            assert!(!person.bio.is_empty());
            assert!(!person.background.is_empty());
            assert!(!person.portrait.is_empty());
            assert!(person.age > 0);
            let original = snapshot
                .iter()
                .find(|(id, _, _, _, _, _)| id == &person.id)
                .expect("snapshot");
            assert_eq!(person.competence, original.1);
            assert_eq!(person.loyalty, original.2);
            assert_eq!(person.charisma, original.3);
            assert_eq!(person.integrity, original.4);
            assert_eq!(person.ambition, original.5);
        }
        assert_eq!(
            first
                .politicians
                .iter()
                .map(|person| (
                    person.id.clone(),
                    person.first_name.clone(),
                    person.last_name.clone(),
                    person.portrait.clone()
                ))
                .collect::<Vec<_>>(),
            second
                .politicians
                .iter()
                .map(|person| (
                    person.id.clone(),
                    person.first_name.clone(),
                    person.last_name.clone(),
                    person.portrait.clone()
                ))
                .collect::<Vec<_>>()
        );
    }

    #[test]
    fn fallback_nation_generation_staffs_full_cabinet_and_reserve() {
        let mut italy = crate::economy::economy_for("380").expect("italy");
        italy.politicians.clear();
        ensure_nation_politicians(&mut italy, None, None);
        assert!(italy.politicians.len() >= 15);
        for ministry in crate::cabinet::MINISTRY_ORDER {
            assert_eq!(
                italy
                    .politicians
                    .iter()
                    .filter(|person| person.ministry == Some(ministry))
                    .count(),
                1,
                "ministry {ministry:?}"
            );
        }
        assert!(italy
            .politicians
            .iter()
            .all(|person| !person.first_name.is_empty() && !person.portrait.is_empty()));
    }

    #[test]
    fn issue_22_romania_uses_dedicated_pool_and_seed_roster_has_romanian_names() {
        assert_eq!(resolve_culture("642", "Europa"), CultureKey::Romania);
        let pool = culture_pool(CultureKey::Romania);

        // Generated Romanian politician uses the dedicated Romanian pool.
        let mut used = HashSet::new();
        let generated = generate_procedural_politician(GenerateOptions {
            id: "pol_642_test_1".into(),
            iso_num: "642",
            nation_name: "Romania",
            capital: "Bucarest",
            continent: "Europa",
            leader_title: "Primo Ministro",
            ministry: Some(Ministry::Economy),
            party: None,
            is_major: false,
            used_names: &mut used,
            salt: 42,
            force_technocrat: false,
            preferred_ministry_for_bio: None,
        });
        assert!(
            pool.male_first.contains(&generated.first_name.as_str())
                || pool.female_first.contains(&generated.first_name.as_str()),
            "unexpected Romanian first name: {}",
            generated.first_name
        );
        assert!(
            pool.last_names.contains(&generated.last_name.as_str()),
            "unexpected Romanian last name: {}",
            generated.last_name
        );
        assert!(
            pool.cities.contains(&generated.birthplace.as_str()),
            "unexpected Romanian birthplace: {}",
            generated.birthplace
        );

        // World seed roster for Romania (642) has authentic Romanian names and zero Russian/Polish/Ukrainian names.
        let romania = crate::economy::economy_for("642").expect("Romania");
        assert!(!romania.politicians.is_empty());
        let forbidden = [
            "Wozniak",
            "Zielinski",
            "Shevchuk",
            "Bondarenko",
            "Lebedev",
            "Morozov",
            "Savchenko",
            "Nowakowski",
            "Orlov",
            "Gromov",
            "Mazur",
            "Krzysztof",
            "Maksym",
            "Piotr",
            "Alexei",
            "Marek",
            "Pavel",
            "Ivan",
        ];
        for p in &romania.politicians {
            assert!(
                pool.male_first.contains(&p.first_name.as_str())
                    || pool.female_first.contains(&p.first_name.as_str()),
                "Romania seed first_name not in Romanian pool: {} {}",
                p.first_name,
                p.last_name
            );
            assert!(
                pool.last_names.contains(&p.last_name.as_str()),
                "Romania seed last_name not in Romanian pool: {} {}",
                p.first_name,
                p.last_name
            );
            assert!(
                pool.cities.contains(&p.birthplace.as_str()),
                "Romania seed birthplace not in Romanian pool: {}",
                p.birthplace
            );
            assert!(!forbidden.contains(&p.first_name.as_str()));
            assert!(!forbidden.contains(&p.last_name.as_str()));
        }
    }

    #[test]
    fn world_seed_uses_only_invented_parties() {
        let real = [
            "Fratelli d'Italia",
            "Partito Democratico",
            "Movimento 5 Stelle",
            "Forza Italia",
            "FdI",
            "M5S",
            "PSOE",
            "Vox",
            "SPD",
            "CDU",
            "AfD",
            "Fidesz",
            "Likud",
            "BJP",
            "KPRF",
            "GOP",
            "Labour",
            "Republican",
            "Repubblican",
            "Socialdemocratic",
        ];
        for iso in crate::economy::world_isos() {
            let nation = crate::economy::economy_for(iso).expect("seeded nation");
            let mut shorts = std::collections::HashSet::new();
            for party in &nation.parties {
                assert!(
                    shorts.insert(party.short_name.clone()),
                    "{iso}: {}",
                    party.short_name
                );
                for name in real {
                    assert!(
                        !party.name.contains(name) && party.short_name != name,
                        "{iso}: {}",
                        party.name
                    );
                }
            }
            for person in &nation.politicians {
                for name in &real[..7] {
                    assert!(
                        !person.role_title.contains(name),
                        "{iso}: {}",
                        person.role_title
                    );
                }
            }
        }
    }
}
