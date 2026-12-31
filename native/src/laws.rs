use crate::diplomacy::DiplomacyState;
use crate::economy::{format_billions, format_signed_billions, NationEconomy, SocialGroupId};
use crate::events::scale_treasury_b;
use crate::news::NewsDraft;

/// Parliament laws. Passive books stay unchanged until a law is enacted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Energy,
    Economy,
    Social,
    Institutions,
    Diplomacy,
}

impl Category {
    pub const ALL: [Self; 5] = [
        Self::Energy,
        Self::Economy,
        Self::Social,
        Self::Institutions,
        Self::Diplomacy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Energy => "Energia",
            Self::Economy => "Economia",
            Self::Social => "Sociale",
            Self::Institutions => "Istituzioni",
            Self::Diplomacy => "UE / Estero",
        }
    }
}

/// The only law whose money comes in over time: evasion is recovered, not cashed.
const EVASION_LAW: &str = "anti_corruption_digital";
const EVASION_RECOVERY_MONTHS: u32 = 12;

/// Cost of the concessions that win undecided parties over, for this economy.
pub fn concessions_cost_b(gdp_b: f64) -> f64 {
    scale_treasury_b(3.0, gdp_b)
}

pub struct Law {
    pub id: &'static str,
    pub title: &'static str,
    category: Category,
    pub description: &'static str,
    pub effects_summary: &'static [&'static str],
    political_cost: f64,
    econ: f64,
    social: f64,
    green: f64,
    groups: &'static [(SocialGroupId, f64)],
    /// Cash effect for the reference economy: scaled to the nation (#206).
    treasury: f64,
    pub gdp_growth: f64,
    inflation: f64,
    unemployment: f64,
    stability: f64,
    energy_demand: f64,
    co2: f64,
    healthcare: f64,
    research: f64,
    exclusive: &'static [&'static str],
    alliance: Option<&'static str>,
    eu_unity_boost: f64,
}

impl Law {
    pub fn category(self: &Law) -> Category {
        self.category
    }

    pub fn political_cost(&self) -> f64 {
        self.political_cost
    }

    /// Cash moved on approval, scaled to the economy (#206).
    pub fn approval_cash_b(&self, gdp_b: f64) -> f64 {
        if self.id == EVASION_LAW {
            0.0
        } else {
            scale_treasury_b(self.treasury, gdp_b)
        }
    }

    /// Cash recovered each month for `EVASION_RECOVERY_MONTHS`.
    fn monthly_recovery_b(&self, gdp_b: f64) -> f64 {
        if self.id == EVASION_LAW {
            scale_treasury_b(self.treasury / f64::from(EVASION_RECOVERY_MONTHS), gdp_b)
        } else {
            0.0
        }
    }

    /// Cash effect in the amounts this nation really pays or collects.
    pub fn cash_summary(&self, gdp_b: f64) -> Option<String> {
        let recovery = self.monthly_recovery_b(gdp_b);
        if recovery > 0.0 {
            return Some(format!(
                "Recupero dell’evasione: +{} al mese per {EVASION_RECOVERY_MONTHS} mesi",
                format_billions(recovery)
            ));
        }
        let cash = self.approval_cash_b(gdp_b);
        (cash != 0.0).then(|| format!("Cassa all’approvazione: {}", format_signed_billions(cash)))
    }

    pub fn required_alliance(&self) -> Option<&'static str> {
        self.alliance
    }

    pub fn exclusive_with(&self) -> &'static [&'static str] {
        self.exclusive
    }
}

#[derive(Clone, Copy, Default)]
pub struct LawEffects {
    pub gdp_growth: f64,
    pub inflation: f64,
    pub unemployment: f64,
    pub stability: f64,
    pub energy_demand: f64,
    pub co2: f64,
    pub healthcare: f64,
    pub research: f64,
}

const LAWS: &[Law] = &[
    Law {
        id: "nuclear_revival",
        title: "Piano Nucleare di Nuova Generazione (SMR)",
        category: Category::Energy,
        description: "Autorizza e finanzia reattori modulari sicuri per garantire elettricità stabile 24/7 a zero emissioni e ridurre la dipendenza dal gas estero.",
        effects_summary: &[
            "Sblocca la costruzione di Centrali Nucleari SMR",
            "Crescita PIL +0.25%/anno nel lungo periodo",
            "Apprezzato da Imprenditori (+10) e Ceto Medio (+5), criticato da Ambientalisti (-12)",
        ],
        political_cost: 18.0,
        econ: 0.3,
        social: 0.1,
        green: -0.25,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::MiddleClass, 5.0),
            (SocialGroupId::Workers, 4.0),
            (SocialGroupId::Greens, -12.0),
            (SocialGroupId::Youth, -2.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.25,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: -0.06,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["nuclear_ban"],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "green_grid_act",
        title: "Decreto Transizione Verde & Accumuli",
        category: Category::Energy,
        description: "Incentiva fotovoltaico, eolico, batterie di rete ed efficienza energetica industriale con tagli mirati alle emissioni.",
        effects_summary: &[
            "Domanda elettrica -7% grazie all’efficienza",
            "Emissioni CO2 -15%",
            "Molto apprezzato da Ambientalisti (+16) e Giovani (+10)",
        ],
        political_cost: 14.0,
        econ: -0.25,
        social: -0.35,
        green: 0.9,
        groups: &[
            (SocialGroupId::Greens, 16.0),
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::MiddleClass, 3.0),
            (SocialGroupId::Business, -4.0),
            (SocialGroupId::Farmers, -3.0),
        ],
        treasury: -8.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: -0.07,
        co2: -0.15,
        healthcare: 0.0,
        research: 4.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "energy_price_cap",
        title: "Scudo Bollette & Tetto al Prezzo Elettrico",
        category: Category::Energy,
        description: "Introduce un tetto temporaneo ai prezzi energetici per famiglie e PMI finanziato con un prelievo sugli extraprofitti.",
        effects_summary: &[
            "Inflazione -0.8%, Stabilità +4",
            "Forte consenso tra Famiglie (+11) e Operai (+10), malumore Imprenditori (-9)",
        ],
        political_cost: 12.0,
        econ: -0.65,
        social: -0.1,
        green: 0.0,
        groups: &[
            (SocialGroupId::Workers, 10.0),
            (SocialGroupId::MiddleClass, 11.0),
            (SocialGroupId::Retirees, 8.0),
            (SocialGroupId::Business, -9.0),
        ],
        treasury: -10.0,
        gdp_growth: 0.0,
        inflation: -0.8,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "nationalize_grid",
        title: "Nazionalizzazione Rete Elettrica Strategica",
        category: Category::Energy,
        description: "Riporta sotto controllo pubblico diretto la trasmissione ad alta tensione e gli stoccaggi strategici di gas.",
        effects_summary: &[
            "Stabilità energetica e consenso Operai (+9)",
            "Forte opposizione di Imprenditori (-14) e partiti liberali",
        ],
        political_cost: 22.0,
        econ: -0.85,
        social: -0.1,
        green: 0.1,
        groups: &[
            (SocialGroupId::Workers, 9.0),
            (SocialGroupId::Retirees, 5.0),
            (SocialGroupId::Business, -14.0),
            (SocialGroupId::MiddleClass, 2.0),
        ],
        treasury: -16.0,
        gdp_growth: -0.12,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "minimum_wage",
        title: "Salario Minimo Legale Indicizzato",
        category: Category::Economy,
        description: "Stabilisce una soglia salariale minima nazionale collegata all’inflazione per ridurre il lavoro povero.",
        effects_summary: &[
            "Consenso Operai (+14) e Giovani (+10)",
            "Lieve pressione su inflazione (+0.35%) e costo lavoro per imprese (-9)",
        ],
        political_cost: 15.0,
        econ: -0.7,
        social: -0.3,
        green: 0.1,
        groups: &[
            (SocialGroupId::Workers, 14.0),
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::MiddleClass, 4.0),
            (SocialGroupId::Business, -9.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.0,
        inflation: 0.35,
        unemployment: 0.25,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "tax_wedge_cut",
        title: "Taglio Strutturale del Cuneo Fiscale",
        category: Category::Economy,
        description: "Riduce i contributi sul lavoro dipendente aumentando le buste paga nette e stimolando le assunzioni.",
        effects_summary: &[
            "Disoccupazione -0.8%, Crescita PIL +0.35%/anno",
            "Consenso trasversale tra Operai (+9), Ceto Medio (+8) e Imprenditori (+7)",
        ],
        political_cost: 12.0,
        econ: 0.25,
        social: 0.0,
        green: 0.0,
        groups: &[
            (SocialGroupId::Workers, 9.0),
            (SocialGroupId::MiddleClass, 8.0),
            (SocialGroupId::Business, 7.0),
            (SocialGroupId::Youth, 6.0),
        ],
        treasury: -12.0,
        gdp_growth: 0.35,
        inflation: 0.0,
        unemployment: -0.8,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "semiconductor_chips_act",
        title: "Piano Nazionale Semiconduttori & AI",
        category: Category::Economy,
        description: "Co-finanzia fonderie di chip, supercomputer nazionali e centri di ricerca industriale ad alta tecnologia.",
        effects_summary: &[
            "Crescita PIL +0.55%/anno, spinta settore Alta Tecnologia",
            "Apprezzato da Imprenditori (+10) e Giovani (+9)",
        ],
        political_cost: 16.0,
        econ: 0.15,
        social: -0.2,
        green: 0.1,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::Youth, 9.0),
            (SocialGroupId::MiddleClass, 5.0),
        ],
        treasury: -15.0,
        gdp_growth: 0.55,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 10.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "deregulation_market",
        title: "Semplificazione Burocratica & Liberalizzazioni",
        category: Category::Economy,
        description: "Taglia le autorizzazioni per aprire imprese, apre la concorrenza in trasporti e servizi, accelera gli appalti.",
        effects_summary: &[
            "Crescita PIL +0.45%/anno, Disoccupazione -0.4%",
            "Imprenditori (+13), ma attriti con Operai (-6) e Agricoltori (-4)",
        ],
        political_cost: 15.0,
        econ: 0.85,
        social: 0.15,
        green: -0.15,
        groups: &[
            (SocialGroupId::Business, 13.0),
            (SocialGroupId::Youth, 5.0),
            (SocialGroupId::Workers, -6.0),
            (SocialGroupId::Farmers, -4.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.45,
        inflation: -0.25,
        unemployment: -0.4,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "agro_protection",
        title: "Fondo Sovranità Alimentare & Filiere Agricole",
        category: Category::Economy,
        description: "Sostiene le aziende agricole locali con credito agevolato, irrigazione moderna e tutela dei prodotti tipici.",
        effects_summary: &[
            "Inflazione alimentare -0.35%",
            "Forte sostegno dagli Agricoltori (+18) e Ceto Medio (+4)",
        ],
        political_cost: 10.0,
        econ: -0.1,
        social: 0.45,
        green: 0.1,
        groups: &[
            (SocialGroupId::Farmers, 18.0),
            (SocialGroupId::MiddleClass, 4.0),
            (SocialGroupId::Retirees, 3.0),
        ],
        treasury: -6.0,
        gdp_growth: 0.0,
        inflation: -0.35,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "austerity_debt_brake",
        title: "Patto Freno al Debito & Spending Review",
        category: Category::Economy,
        description: "Taglia sprechi ministeriali e impone un vincolo rigoroso sul deficit per abbattere lo spread sui titoli di Stato.",
        effects_summary: &[
            "Forte calo dello Spread",
            "Rallenta il PIL (-0.3%) e irrita Pensionati (-8) e Operai (-7)",
        ],
        political_cost: 18.0,
        econ: 0.75,
        social: 0.35,
        green: -0.1,
        groups: &[
            (SocialGroupId::Business, 10.0),
            (SocialGroupId::Retirees, -8.0),
            (SocialGroupId::Workers, -7.0),
            (SocialGroupId::Youth, -5.0),
        ],
        treasury: 14.0,
        gdp_growth: -0.3,
        inflation: -0.4,
        unemployment: 0.0,
        stability: -3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "healthcare_hiring",
        title: "Piano Straordinario Medici & Ospedali",
        category: Category::Social,
        description: "Assume personale sanitario, azzera le liste d’attesa e modernizza i pronto soccorso regionali.",
        effects_summary: &[
            "Qualità Sanità +14, Stabilità +5",
            "Forte consenso di Pensionati (+13), Famiglie (+9) e Operai (+7)",
        ],
        political_cost: 11.0,
        econ: -0.45,
        social: -0.2,
        green: 0.05,
        groups: &[
            (SocialGroupId::Retirees, 13.0),
            (SocialGroupId::MiddleClass, 9.0),
            (SocialGroupId::Workers, 7.0),
            (SocialGroupId::Youth, 5.0),
        ],
        treasury: -11.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 5.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 14.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "pension_reform_flex",
        title: "Riforma Pensioni Flessibili",
        category: Category::Social,
        description: "Introduce uscite anticipabili per lavori usuranti e rivalutazione delle pensioni minime.",
        effects_summary: &[
            "Consenso Pensionati (+16) e Operai (+8)",
            "Spesa pensionistica maggiore e lieve pressione sul debito",
        ],
        political_cost: 14.0,
        econ: -0.6,
        social: 0.15,
        green: 0.0,
        groups: &[
            (SocialGroupId::Retirees, 16.0),
            (SocialGroupId::Workers, 8.0),
            (SocialGroupId::Business, -5.0),
            (SocialGroupId::Youth, -4.0),
        ],
        treasury: -9.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["pension_age_raise"],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "pension_age_raise",
        title: "Innalzamento Età Pensionabile per Sostenibilità",
        category: Category::Social,
        description: "Adegua l’età pensionabile alla speranza di vita per stabilizzare i conti pubblici nei prossimi 20 anni.",
        effects_summary: &[
            "Apprezzato dai mercati (+8 Imprenditori)",
            "Forte malcontento tra Operai (-14) e Pensionati (-11), rischio proteste",
        ],
        political_cost: 22.0,
        econ: 0.7,
        social: 0.25,
        green: 0.0,
        groups: &[
            (SocialGroupId::Business, 8.0),
            (SocialGroupId::Workers, -14.0),
            (SocialGroupId::Retirees, -11.0),
            (SocialGroupId::MiddleClass, -6.0),
        ],
        treasury: 12.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: -6.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &["pension_reform_flex"],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "housing_youth_plan",
        title: "Piano Casa Giovani & Mutui Garantiti",
        category: Category::Social,
        description: "Costruisce edilizia pubblica accessibile e garantisce mutui prima casa sotto i 36 anni.",
        effects_summary: &[
            "Giovani (+15), Ceto Medio (+7), Stabilità +3",
            "Stimola l’edilizia (+0.2% PIL)",
        ],
        political_cost: 11.0,
        econ: -0.35,
        social: -0.35,
        green: 0.1,
        groups: &[
            (SocialGroupId::Youth, 15.0),
            (SocialGroupId::MiddleClass, 7.0),
            (SocialGroupId::Workers, 5.0),
        ],
        treasury: -8.0,
        gdp_growth: 0.2,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "electoral_stability",
        title: "Riforma Elettorale & Premio di Governabilità",
        category: Category::Institutions,
        description: "Rafforza la stabilità delle maggioranze parlamentari riducendo la frammentazione politica.",
        effects_summary: &[
            "Stabilità istituzionale +8, Capitale Politico rigenerato più velocemente",
            "Divisione tra partiti e opinione pubblica",
        ],
        political_cost: 24.0,
        econ: 0.15,
        social: 0.4,
        green: -0.1,
        groups: &[
            (SocialGroupId::Business, 5.0),
            (SocialGroupId::MiddleClass, 2.0),
            (SocialGroupId::Youth, -4.0),
            (SocialGroupId::Workers, -3.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 8.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "anti_corruption_digital",
        title: "Stato Digitale & Lotta all’Evasione Fiscale",
        category: Category::Institutions,
        description: "Digitalizza completamente appalti pubblici, fatturazione e fisco per recuperare gettito senza aumentare le aliquote.",
        effects_summary: &[
            "Crescita PIL +0.25%/anno",
            "Apprezzato da Ceto Medio (+7) e Giovani (+8)",
        ],
        political_cost: 16.0,
        econ: -0.1,
        social: -0.25,
        green: 0.2,
        groups: &[
            (SocialGroupId::MiddleClass, 7.0),
            (SocialGroupId::Youth, 8.0),
            (SocialGroupId::Workers, 6.0),
            (SocialGroupId::Business, -3.0),
        ],
        treasury: 11.0,
        gdp_growth: 0.25,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 4.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "defense_modernization",
        title: "Programma Difesa Cyber & Scudo Aereo",
        category: Category::Institutions,
        description: "Potenzia difesa aerea integrata, cyber-sicurezza nazionale e capacità industriale militare.",
        effects_summary: &[
            "Forza Militare +10, spinta industria Difesa",
            "Consenso area conservatrice, critiche da Ambientalisti (-7)",
        ],
        political_cost: 15.0,
        econ: 0.35,
        social: 0.65,
        green: -0.35,
        groups: &[
            (SocialGroupId::Business, 5.0),
            (SocialGroupId::Retirees, 4.0),
            (SocialGroupId::Greens, -7.0),
            (SocialGroupId::Youth, -4.0),
        ],
        treasury: -13.0,
        gdp_growth: 0.0,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 3.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: None,
        eu_unity_boost: 0.0,
    },
    Law {
        id: "eu_fiscal_union",
        title: "Trattato di Unione Fiscale & Difesa Europea",
        category: Category::Diplomacy,
        description: "Avanza verso gli Stati Uniti d’Europa con debito comune europeo, politica estera coordinata ed esercito integrato.",
        effects_summary: &[
            "Avanza la Federazione Europea (+24%), riduce lo Spread",
            "Crescita PIL +0.35%/anno grazie al mercato unico integrato",
            "Forte consenso tra Giovani (+10) e Imprenditori (+8)",
        ],
        political_cost: 22.0,
        econ: 0.1,
        social: -0.45,
        green: 0.3,
        groups: &[
            (SocialGroupId::Youth, 10.0),
            (SocialGroupId::Business, 8.0),
            (SocialGroupId::MiddleClass, 5.0),
            (SocialGroupId::Farmers, -5.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.35,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: Some("UE"),
        eu_unity_boost: 24.0,
    },
    Law {
        id: "eu_federal_referendum",
        title: "Referendum Costituente Federazione Europea",
        category: Category::Diplomacy,
        description: "Indice il voto storico per trasformare l’Unione Europea in una Federazione politica ed economica unita.",
        effects_summary: &[
            "Avanza la Federazione Europea (+38%)",
            "Grande slancio diplomatico con tutti i partner UE",
        ],
        political_cost: 28.0,
        econ: 0.0,
        social: -0.55,
        green: 0.35,
        groups: &[
            (SocialGroupId::Youth, 12.0),
            (SocialGroupId::Business, 9.0),
            (SocialGroupId::Greens, 7.0),
            (SocialGroupId::Farmers, -7.0),
            (SocialGroupId::Retirees, -3.0),
        ],
        treasury: 0.0,
        gdp_growth: 0.45,
        inflation: 0.0,
        unemployment: 0.0,
        stability: 0.0,
        energy_demand: 0.0,
        co2: 0.0,
        healthcare: 0.0,
        research: 0.0,
        exclusive: &[],
        alliance: Some("UE"),
        eu_unity_boost: 38.0,
    },
];

pub fn catalog() -> &'static [Law] {
    LAWS
}

pub fn effects(ids: &[String]) -> LawEffects {
    let mut agg = LawEffects::default();
    for id in ids {
        let Some(law) = LAWS.iter().find(|law| law.id == id) else {
            continue;
        };
        agg.gdp_growth += law.gdp_growth;
        agg.inflation += law.inflation;
        agg.unemployment += law.unemployment;
        agg.stability += law.stability;
        agg.energy_demand += law.energy_demand;
        agg.co2 += law.co2;
        agg.healthcare += law.healthcare;
        agg.research += law.research;
    }
    agg
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VoteStance {
    Yes,
    No,
    Abstain,
}

impl VoteStance {
    pub fn label(self) -> &'static str {
        match self {
            Self::Yes => "SÌ",
            Self::No => "NO",
            Self::Abstain => "AST",
        }
    }

    pub fn name_it(self) -> &'static str {
        match self {
            Self::Yes => "Favorevole",
            Self::No => "Contrario",
            Self::Abstain => "Astenuto",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct VoteFactor {
    pub label: &'static str,
    pub delta: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PartyVote {
    pub party_id: String,
    pub party_name: String,
    pub short_name: String,
    pub color: String,
    pub seats: u32,
    pub stance: VoteStance,
    pub score: f64,
    pub factors: Vec<VoteFactor>,
    pub primary_reason: String,
}

/// Web `VoteForecast` (`types.ts:475-490`).
#[derive(Clone, Debug, PartialEq)]
pub struct VoteForecast {
    pub law_id: &'static str,
    pub yes_seats: u32,
    pub no_seats: u32,
    pub abstain_seats: u32,
    pub will_pass: bool,
    pub party_votes: Vec<PartyVote>,
}

/// Active parliamentary bill currently under debate in the chamber (Issue #37).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ActiveBill {
    pub law_id: String,
    pub started_day: u32,
    pub days_left: u32,
    pub total_days: u32,
    pub concessions: bool,
    #[serde(default)]
    pub negotiated_parties: Vec<String>,
    #[serde(default)]
    pub seed: u64,
    #[serde(default)]
    pub deposit_cp: f64,
    /// Price agreed when the bill started, fatigue included (0 in older saves).
    #[serde(default)]
    pub full_cp: f64,
}

impl ActiveBill {
    fn full_cost(&self, law: &Law) -> f64 {
        if self.full_cp > 0.0 {
            self.full_cp
        } else {
            law.political_cost + if self.concessions { 10.0 } else { 0.0 }
        }
    }
}

/// Days a reform keeps the president tired (#240).
pub const REFORM_FATIGUE_DAYS: u32 = 30;

impl NationEconomy {
    /// Reforms started in the last `REFORM_FATIGUE_DAYS` days.
    pub fn recent_reforms(&self, day: u32) -> usize {
        self.reform_days
            .iter()
            .filter(|past| day < **past + REFORM_FATIGUE_DAYS)
            .count()
    }

    /// Each close reform costs half the base price more, up to two and a half times.
    pub fn fatigue_multiplier(&self, day: u32) -> f64 {
        1.0 + 0.5 * self.recent_reforms(day).min(3) as f64
    }

    pub fn reform_cost(&self, base: f64, day: u32) -> f64 {
        (base * self.fatigue_multiplier(day)).round()
    }

    /// Days until the oldest recent reform stops weighing.
    pub fn fatigue_days_left(&self, day: u32) -> u32 {
        self.reform_days
            .iter()
            .filter(|past| day < **past + REFORM_FATIGUE_DAYS)
            .map(|past| past + REFORM_FATIGUE_DAYS - day)
            .min()
            .unwrap_or(0)
    }

    fn note_reform(&mut self, day: u32) {
        self.reform_days
            .retain(|past| day < *past + REFORM_FATIGUE_DAYS);
        self.reform_days.push(day);
    }
}

/// Concrete counter-demand offered by an individual party during parliamentary debate (Issue #37).
#[derive(Clone, Debug, PartialEq)]
pub struct PartyNegotiationOffer {
    pub party_id: String,
    pub party_name: String,
    pub short_name: String,
    pub seats: u32,
    pub demand_label: String,
    pub cp_cost: f64,
    pub treasury_cost_b: f64,
    pub score_boost: f64,
    pub already_negotiated: bool,
}

pub fn debate_days(law: &Law) -> u32 {
    if law.political_cost >= 20.0 {
        28
    } else if law.political_cost >= 15.0 {
        22
    } else {
        16
    }
}

pub fn repeal_cost(law: &Law) -> f64 {
    (law.political_cost * 0.55).ceil().clamp(6.0, 12.0)
}

/// Remaining Political Capital owed at the final vote for an active bill (#130).
pub fn committed_bill_cp(nation: &NationEconomy) -> f64 {
    let Some(bill) = &nation.active_bill else {
        return 0.0;
    };
    let Some(law) = LAWS.iter().find(|l| l.id == bill.law_id) else {
        return 0.0;
    };
    (bill.full_cost(law) - bill.deposit_cp).max(0.0)
}

#[cfg(test)]
pub fn forecast_votes(nation: &NationEconomy, law: &Law, concessions: f64) -> VoteForecast {
    forecast_votes_with_negotiations(nation, law, concessions, &[])
}

pub fn forecast_votes_with_negotiations(
    nation: &NationEconomy,
    law: &Law,
    concessions: f64,
    negotiated_parties: &[String],
) -> VoteForecast {
    let (we, ws, wg) = match law.category {
        Category::Energy => (0.4, 0.15, 0.45),
        Category::Economy => (0.6, 0.25, 0.15),
        Category::Social => (0.45, 0.45, 0.1),
        Category::Institutions => (0.35, 0.5, 0.15),
        Category::Diplomacy => (0.25, 0.5, 0.25),
    };
    let raw_e = we * (0.35 + law.econ.abs());
    let raw_s = ws * (0.35 + law.social.abs());
    let raw_g = wg * (0.35 + law.green.abs());
    let weight = (raw_e + raw_s + raw_g).max(1e-9);
    let mut share = 0.0;
    let mut public = 0.0;
    for group in &nation.social_groups {
        let group_share = group.share_pct.max(0.1);
        share += group_share;
        let delta = law
            .groups
            .iter()
            .find(|(id, _)| *id == group.id)
            .map(|(_, value)| *value)
            .unwrap_or(0.0);
        public += delta * group_share;
    }
    let public_mod = clamp(
        if share > 0.0 { public / share } else { 0.0 } * 0.025,
        -0.22,
        0.28,
    );
    let vote_bonus = if nation.politicians.is_empty() {
        0.0
    } else {
        crate::cabinet::law_vote_bonus(nation)
    };
    let mut yes = 0;
    let mut no = 0;
    let mut abstain = 0;
    let mut party_votes = Vec::with_capacity(nation.parties.len());
    for party in &nation.parties {
        let ideology = (1.0 - (party.econ_axis - law.econ).abs()) * (raw_e / weight)
            + (1.0 - (party.social_axis - law.social).abs()) * (raw_s / weight)
            + (1.0 - (party.green_axis - law.green).abs()) * (raw_g / weight);
        let coalition = if party.is_player_party && party.in_coalition {
            0.45
        } else if party.in_coalition {
            0.28
        } else {
            -0.48
        };
        let ideology_score = (ideology - 0.35) * 1.25;
        let party_deal = if negotiated_parties.iter().any(|id| id == &party.id) {
            0.38
        } else {
            0.0
        };
        let score =
            round2(ideology_score + coalition + public_mod + concessions + vote_bonus + party_deal);
        let mut factors = vec![
            VoteFactor {
                label: "Ideologia",
                delta: round2(ideology_score),
            },
            VoteFactor {
                label: if party.in_coalition {
                    "Coalizione"
                } else {
                    "Opposizione"
                },
                delta: round2(coalition),
            },
        ];
        if public_mod.abs() >= 0.01 {
            factors.push(VoteFactor {
                label: "Opinione pubblica",
                delta: round2(public_mod),
            });
        }
        if vote_bonus.abs() >= 0.01 {
            factors.push(VoteFactor {
                label: "Gabinetto",
                delta: round2(vote_bonus),
            });
        }
        if concessions > 0.0 {
            factors.push(VoteFactor {
                label: "Concessioni",
                delta: round2(concessions),
            });
        }
        if party_deal > 0.0 {
            factors.push(VoteFactor {
                label: "Accordo di partito",
                delta: round2(party_deal),
            });
        }
        let stance = if score >= 0.12 {
            yes += party.seats;
            VoteStance::Yes
        } else if score <= -0.1 {
            no += party.seats;
            VoteStance::No
        } else {
            abstain += party.seats;
            VoteStance::Abstain
        };
        let aligned: Vec<&VoteFactor> = match stance {
            VoteStance::Yes => factors.iter().filter(|factor| factor.delta > 0.0).collect(),
            VoteStance::No => factors.iter().filter(|factor| factor.delta < 0.0).collect(),
            VoteStance::Abstain => factors.iter().collect(),
        };
        let mut pool = if aligned.is_empty() {
            factors.iter().collect::<Vec<_>>()
        } else {
            aligned
        };
        pool.sort_by(|left, right| {
            right
                .delta
                .abs()
                .partial_cmp(&left.delta.abs())
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let primary_reason = pool.first().map_or_else(
            || "Equilibrio in aula".to_string(),
            |dominant| {
                format!(
                    "{} ({}{:.2})",
                    dominant.label,
                    if dominant.delta >= 0.0 { "+" } else { "" },
                    dominant.delta
                )
            },
        );
        party_votes.push(PartyVote {
            party_id: party.id.clone(),
            party_name: party.name.clone(),
            short_name: party.short_label().to_string(),
            color: party.display_color(),
            seats: party.seats,
            stance,
            score,
            factors,
            primary_reason,
        });
    }
    let quorum = ((f64::from(nation.total_seats) * 0.45).ceil()) as u32;
    VoteForecast {
        law_id: law.id,
        yes_seats: yes,
        no_seats: no,
        abstain_seats: abstain,
        will_pass: yes > no && yes >= quorum,
        party_votes,
    }
}

#[cfg(test)]
pub fn forecast(nation: &NationEconomy, law: &Law, concessions: f64) -> (u32, u32, u32, bool) {
    let forecast = forecast_votes(nation, law, concessions);
    (
        forecast.yes_seats,
        forecast.no_seats,
        forecast.abstain_seats,
        forecast.will_pass,
    )
}

#[cfg(test)]
struct CoreVote {
    passed: bool,
    forecast: VoteForecast,
    message: String,
}

fn fmt_number(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{value:.0}")
    } else {
        format!("{value}")
    }
}

#[cfg(test)]
fn propose_core(
    nation: &mut NationEconomy,
    player_government: bool,
    law_id: &str,
    concessions: bool,
) -> Result<CoreVote, String> {
    let Some(law) = LAWS.iter().find(|law| law.id == law_id) else {
        return Err("Disegno di legge o nazione non trovato.".into());
    };
    let boost = if concessions { 0.25 } else { 0.0 };
    let forecast = forecast_votes(nation, law, boost);
    if !player_government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica può sottoporre leggi al voto del Parlamento."
                .into(),
        );
    }
    if let Some(refusal) = nation.occupation_refusal() {
        return Err(refusal);
    }
    if nation.has_law(law_id) {
        return Err(format!("La legge \"{}\" è già in vigore.", law.title));
    }
    if let Some(conflict) = law.exclusive.iter().find(|other| nation.has_law(other)) {
        let conflict_law = LAWS.iter().find(|law| law.id == *conflict);
        return Err(format!(
            "Incompatibile con la legge già approvata \"{}\".",
            conflict_law.map(|law| law.title).unwrap_or(*conflict)
        ));
    }
    if let Some(alliance) = law.alliance {
        if !nation.has_alliance(alliance) {
            return Err(format!(
                "Questa riforma richiede l’appartenenza all’alleanza {alliance}."
            ));
        }
    }
    let cost = law.political_cost + if concessions { 10.0 } else { 0.0 };
    if nation.political_capital < cost {
        return Err(format!(
            "Capitale Politico insufficiente: servono {} punti (disponibili: {}).",
            fmt_number(cost),
            nation.political_capital.floor()
        ));
    }
    if !forecast.will_pass {
        let spent = (cost * 0.5).ceil();
        nation.political_capital = round2(clamp(nation.political_capital - spent, 0.0, 100.0));
        nation.stability_pct = round2(clamp(nation.stability_pct - 3.5, 0.0, 100.0));
        nation.unrest_pct = round2(clamp(nation.unrest_pct + 2.5, 0.0, 100.0));
        nation.shift_groups(&[
            (SocialGroupId::Workers, -1.5),
            (SocialGroupId::MiddleClass, -1.5),
            (SocialGroupId::Business, -1.5),
            (SocialGroupId::Retirees, -1.5),
            (SocialGroupId::Youth, -1.5),
            (SocialGroupId::Farmers, -1.5),
            (SocialGroupId::Greens, -1.5),
        ]);
        return Ok(CoreVote {
            passed: false,
            message: format!(
                "Legge bocciata dal Parlamento ({} Sì / {} No). Persi {} punti di Capitale Politico.",
                forecast.yes_seats,
                forecast.no_seats,
                fmt_number(spent)
            ),
            forecast,
        });
    }
    let mut treasury_delta = law.approval_cash_b(nation.gdp_b);
    if concessions {
        treasury_delta -= concessions_cost_b(nation.gdp_b);
    }
    let next_treasury = round2(nation.treasury_b + treasury_delta);
    if treasury_delta < 0.0 && next_treasury < 0.0 {
        let borrowed = (-treasury_delta).min(-next_treasury);
        nation.debt_to_gdp_pct = round2(clamp(
            nation.debt_to_gdp_pct + (borrowed / nation.gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
    } else if treasury_delta > 0.0 && nation.treasury_b < 0.0 {
        let repaid = treasury_delta.min(-nation.treasury_b);
        nation.debt_to_gdp_pct = round2(clamp(
            nation.debt_to_gdp_pct - (repaid / nation.gdp_b.max(1.0)) * 100.0,
            0.0,
            320.0,
        ));
    }
    nation.move_treasury(treasury_delta);
    if law.id == EVASION_LAW {
        nation.evasion_months_left = EVASION_RECOVERY_MONTHS;
    }
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    nation.stability_pct = round2(clamp(nation.stability_pct + law.stability, 0.0, 100.0));
    nation.healthcare_quality = round2(clamp(
        nation.healthcare_quality + law.healthcare,
        0.0,
        100.0,
    ));
    nation.education_quality = round2(clamp(
        nation.education_quality + law.research * 0.4,
        0.0,
        100.0,
    ));
    if law.id == "defense_modernization" {
        nation.military_strength = round2(clamp(nation.military_strength + 10.0, 0.0, 100.0));
    }
    nation.shift_groups(law.groups);
    nation.law_ids.push(law.id.to_string());
    if law.id == "nuclear_revival" {
        nation.nuclear_law = true;
    }
    Ok(CoreVote {
        passed: true,
        message: format!(
            "Legge \"{}\" approvata ({} Sì, {} No)!",
            law.title, forecast.yes_seats, forecast.no_seats
        ),
        forecast,
    })
}

/// Stateless wrapper kept for the existing engine tests.
#[cfg(test)]
pub fn propose(
    nation: &mut NationEconomy,
    player_government: bool,
    law_id: &str,
    concessions: bool,
) -> Result<bool, String> {
    Ok(propose_core(nation, player_government, law_id, concessions)?.passed)
}

#[derive(Debug)]
pub struct LawOutcome {
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "vote result, asserted by the engine tests")
    )]
    pub passed: bool,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "vote result, asserted by the engine tests")
    )]
    pub message: String,
    pub news: Vec<NewsDraft>,
}

/// Deterministic rebel/undecided ("franchi tiratori") seat swing when the
/// parliamentary margin is narrow (Issue #37).
pub fn apply_franchi_tiratori(
    forecast: &mut VoteForecast,
    total_seats: u32,
    coalition_cohesion: f64,
    seed: u64,
) -> i32 {
    let margin = (forecast.yes_seats as i32 - forecast.no_seats as i32).abs();
    let tight_band = (f64::from(total_seats) * 0.14).ceil() as i32;
    let borderline_seats: u32 = forecast
        .party_votes
        .iter()
        .filter(|vote| vote.score.abs() <= 0.28)
        .map(|vote| vote.seats)
        .sum();
    if margin > tight_band && borderline_seats == 0 {
        return 0;
    }
    let max_swing = ((f64::from(total_seats) * 0.065).round() as i32).max(4);
    let mut x = seed ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x << 13;
    x ^= x >> 7;
    x ^= x << 17;
    let unit = (x % 10_000) as f64 / 10_000.0; // 0..1
    let cohesion_bias = if coalition_cohesion < 55.0 {
        -((55.0 - coalition_cohesion) / 55.0) * 0.35
    } else {
        0.0
    };
    let signed = clamp((unit * 2.0 - 1.0) + cohesion_bias, -1.0, 1.0);
    let mut swing = (signed * f64::from(max_swing)).round() as i32;
    if swing == 0 && margin <= tight_band {
        swing = if unit < 0.5 { -3 } else { 3 };
    }
    if swing < 0 {
        let defectors = (-swing).min(forecast.yes_seats as i32) as u32;
        forecast.yes_seats -= defectors;
        forecast.no_seats += defectors;
        swing = -(defectors as i32);
    } else if swing > 0 {
        let converted = (swing as u32).min(forecast.no_seats + forecast.abstain_seats);
        let from_abstain = converted.min(forecast.abstain_seats);
        let from_no = converted - from_abstain;
        forecast.abstain_seats -= from_abstain;
        forecast.no_seats -= from_no;
        forecast.yes_seats += converted;
        swing = converted as i32;
    }
    let quorum = ((f64::from(total_seats) * 0.45).ceil()) as u32;
    forecast.will_pass = forecast.yes_seats > forecast.no_seats && forecast.yes_seats >= quorum;
    swing
}

/// Concrete counter-demands for up to 3 undecided/opposing non-player parties (Issue #37).
pub fn party_negotiation_offers(
    nation: &NationEconomy,
    law: &Law,
    concessions: bool,
    negotiated: &[String],
) -> Vec<PartyNegotiationOffer> {
    let boost = if concessions { 0.25 } else { 0.0 };
    let forecast = forecast_votes_with_negotiations(nation, law, boost, negotiated);
    let mut candidates: Vec<&crate::cabinet::Party> = nation
        .parties
        .iter()
        .filter(|party| !party.is_player_party)
        .filter(|party| {
            let score = forecast
                .party_votes
                .iter()
                .find(|v| v.party_id == party.id)
                .map(|v| v.score)
                .unwrap_or(0.0);
            negotiated.iter().any(|id| id == &party.id) || score < 0.32
        })
        .collect();
    candidates.sort_by_key(|party| std::cmp::Reverse(party.seats));
    candidates
        .into_iter()
        .take(3)
        .map(|party| {
            let (demand_label, cp_cost, treasury_cost_b) = if party.green_axis > 0.25 {
                ("Clausola ambientale & fondi verdi".to_string(), 5.0, 1.4)
            } else if party.econ_axis < -0.2 {
                ("Emendamento tutela lavoro e welfare".to_string(), 5.0, 1.6)
            } else if party.econ_axis > 0.25 {
                ("Sgravio fiscale PMI & imprese".to_string(), 6.0, 1.8)
            } else {
                ("Fondi territoriali e governance".to_string(), 4.0, 1.0)
            };
            PartyNegotiationOffer {
                party_id: party.id.clone(),
                party_name: party.name.clone(),
                short_name: party.short_label().to_string(),
                seats: party.seats,
                demand_label,
                cp_cost,
                treasury_cost_b: scale_treasury_b(treasury_cost_b, nation.gdp_b),
                score_boost: 0.38,
                already_negotiated: negotiated.iter().any(|id| id == &party.id),
            }
        })
        .collect()
}

/// Start a parliamentary debate iter (15–30 days) for a bill instead of resolving
/// instantaneously in 1 click (Issue #37).
pub fn introduce_bill(
    nation: &mut NationEconomy,
    player_government: bool,
    law_id: &str,
    concessions: bool,
    day: u32,
) -> Result<(String, NewsDraft), String> {
    if !player_government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica può sottoporre leggi al voto del Parlamento."
                .into(),
        );
    }
    if let Some(refusal) = nation.occupation_refusal() {
        return Err(refusal);
    }
    if let Some(current) = &nation.active_bill {
        let title = LAWS
            .iter()
            .find(|l| l.id == current.law_id)
            .map(|l| l.title)
            .unwrap_or(&current.law_id);
        return Err(format!(
            "Iter parlamentare già in corso per \"{title}\" ({} giorni al voto).",
            current.days_left
        ));
    }
    let Some(law) = LAWS.iter().find(|law| law.id == law_id) else {
        return Err("Disegno di legge non trovato.".into());
    };
    if nation.has_law(law_id) {
        return Err(format!("La legge \"{}\" è già in vigore.", law.title));
    }
    if let Some(conflict) = law.exclusive.iter().find(|other| nation.has_law(other)) {
        let conflict_law = LAWS.iter().find(|law| law.id == *conflict);
        return Err(format!(
            "Incompatibile con la legge già approvata \"{}\".",
            conflict_law.map(|law| law.title).unwrap_or(*conflict)
        ));
    }
    if let Some(alliance) = law.alliance {
        if !nation.has_alliance(alliance) {
            return Err(format!(
                "Questa riforma richiede l’appartenenza all’alleanza {alliance}."
            ));
        }
    }
    let base = law.political_cost + if concessions { 10.0 } else { 0.0 };
    let full_cost = nation.reform_cost(base, day);
    if nation.political_capital < full_cost {
        return Err(format!(
            "Capitale Politico insufficiente: servono {} punti (disponibili: {}).",
            fmt_number(full_cost),
            nation.political_capital.floor()
        ));
    }
    let deposit = (full_cost * 0.5).ceil();
    nation.political_capital = round2(clamp(nation.political_capital - deposit, 0.0, 100.0));
    let total_days = debate_days(law);
    let seed = hash_seed(&format!(
        "{}:{law_id}:{day}:{:.1}:{}",
        nation.iso_num,
        nation.approval_pct,
        nation.law_ids.len()
    ));
    nation.active_bill = Some(ActiveBill {
        law_id: law.id.to_string(),
        started_day: day,
        days_left: total_days,
        total_days,
        concessions,
        negotiated_parties: Vec::new(),
        seed,
        deposit_cp: deposit,
        full_cp: full_cost,
    });
    nation.note_reform(day);
    let news = NewsDraft {
        day,
        category: "politics",
        severity: "info",
        title: format!("Avviato iter parlamentare: {}", law.title),
        body: format!(
            "Il disegno di legge approda in Aula: voto finale previsto tra {total_days} giorni. Puoi negoziare emendamenti con i singoli partiti durante il dibattito."
        ),
        nation_iso: nation.iso_num.clone(),
    };
    Ok((
        format!(
            "Iter avviato per \"{}\" ({total_days} giorni al voto finale; anticipati {} CP).",
            law.title,
            fmt_number(deposit)
        ),
        news,
    ))
}

/// Negotiate directly with an individual party on the currently debated bill (Issue #37).
pub fn negotiate_party_on_bill(
    nation: &mut NationEconomy,
    party_id: &str,
    player_government: bool,
    day: u32,
) -> Result<(String, NewsDraft), String> {
    if !player_government {
        return Err(
            "Solo il Governo può negoziare emendamenti sul proprio disegno di legge.".into(),
        );
    }
    let Some(bill) = nation.active_bill.clone() else {
        return Err("Nessun disegno di legge in discussione in Aula.".into());
    };
    let Some(law) = LAWS.iter().find(|l| l.id == bill.law_id) else {
        return Err("Disegno di legge non trovato.".into());
    };
    let offers = party_negotiation_offers(nation, law, bill.concessions, &bill.negotiated_parties);
    let Some(offer) = offers.into_iter().find(|o| o.party_id == party_id) else {
        return Err("Questo partito non richiede negoziazioni su questa legge.".into());
    };
    if offer.already_negotiated {
        return Err(format!(
            "Accordo già chiuso con {} su questa legge.",
            offer.party_name
        ));
    }
    if nation.political_capital < offer.cp_cost {
        return Err(format!(
            "Capitale Politico insufficiente: servono {:.0} CP.",
            offer.cp_cost
        ));
    }
    if nation.treasury_b - offer.treasury_cost_b < -35.0 {
        return Err("Tesoreria insufficiente per la controproposta del partito.".into());
    }
    nation.political_capital = round2(clamp(nation.political_capital - offer.cp_cost, 0.0, 100.0));
    nation.move_treasury(-offer.treasury_cost_b);
    if let Some(active) = &mut nation.active_bill {
        active.negotiated_parties.push(offer.party_id.clone());
    }
    let msg = format!(
        "Intesa con {} ({}) per +{:.2} sul voto (-{:.0} CP, -{}).",
        offer.party_name,
        offer.demand_label,
        offer.score_boost,
        offer.cp_cost,
        format_billions(offer.treasury_cost_b)
    );
    let news = NewsDraft {
        day,
        category: "politics",
        severity: "info",
        title: format!("Accordo in Aula con {}", offer.short_name),
        body: format!(
            "Concesso \"{}\" a {} sul disegno di legge \"{}\".",
            offer.demand_label, offer.party_name, law.title
        ),
        nation_iso: nation.iso_num.clone(),
    };
    Ok((msg, news))
}

/// Daily tick of any active parliamentary bill for the player nation (Issue #37).
pub fn tick_active_bill(
    player: &str,
    nations: &mut [NationEconomy],
    player_government: bool,
    diplomacy: &mut DiplomacyState,
    day: u32,
) -> Option<LawOutcome> {
    let index = nations.iter().position(|n| n.iso_num == player)?;
    let occupied = nations[index].under_foreign_control();
    let bill = nations[index].active_bill.as_mut()?;
    if !player_government {
        nations[index].active_bill = None;
        return None;
    }
    // Parliament is suspended under occupation: the bill waits for liberation.
    if occupied {
        return None;
    }
    if bill.days_left > 1 {
        bill.days_left -= 1;
        return None;
    }
    let finished = nations[index].active_bill.take()?;
    resolve_bill(player, nations, index, &finished, diplomacy, day)
}

fn resolve_bill(
    player_iso: &str,
    nations: &mut [NationEconomy],
    index: usize,
    bill: &ActiveBill,
    diplomacy: &mut DiplomacyState,
    day: u32,
) -> Option<LawOutcome> {
    let law = LAWS.iter().find(|l| l.id == bill.law_id)?;
    let boost = if bill.concessions { 0.25 } else { 0.0 };
    let mut forecast =
        forecast_votes_with_negotiations(&nations[index], law, boost, &bill.negotiated_parties);
    let rebel_swing = apply_franchi_tiratori(
        &mut forecast,
        nations[index].total_seats,
        nations[index].coalition_cohesion,
        bill.seed,
    );
    let full_cost = bill.full_cost(law);
    let remaining_cp = (full_cost - bill.deposit_cp).max(0.0);
    // Issue #130: enforce the remaining CP balance at the final vote instead of
    // clamping silently to zero and passing the law for free.
    let available_cp = nations[index].political_capital.max(0.0);
    let unpaid_cp = (remaining_cp - available_cp).max(0.0);
    let cp_defaulted = remaining_cp > 0.0 && available_cp < 1.0;
    let cp_shortfall_note = if cp_defaulted {
        forecast.will_pass = false;
        format!(" (saldo CP scoperto: mancavano {:.0} CP)", unpaid_cp.ceil())
    } else if unpaid_cp > 0.0 {
        let penalty = round2((unpaid_cp * 0.08).clamp(0.08, 1.2));
        let mut yes = 0u32;
        let mut no = 0u32;
        let mut abstain = 0u32;
        for vote in &mut forecast.party_votes {
            let is_player = nations[index]
                .parties
                .iter()
                .any(|p| p.id == vote.party_id && p.is_player_party);
            if !is_player {
                vote.score = round2(vote.score - penalty);
                vote.factors.push(VoteFactor {
                    label: "CP scoperti",
                    delta: -penalty,
                });
            }
            if vote.score >= 0.12 {
                vote.stance = VoteStance::Yes;
                yes += vote.seats;
            } else if vote.score <= -0.1 {
                vote.stance = VoteStance::No;
                no += vote.seats;
            } else {
                vote.stance = VoteStance::Abstain;
                abstain += vote.seats;
            }
        }
        let quorum = ((f64::from(nations[index].total_seats) * 0.45).ceil()) as u32;
        forecast.yes_seats = yes;
        forecast.no_seats = no;
        forecast.abstain_seats = abstain;
        forecast.will_pass = yes > no && yes >= quorum;
        format!(
            " (CP parziali: -{:.0} CP mancanti, penalità voto -{penalty:.2})",
            unpaid_cp.ceil()
        )
    } else {
        String::new()
    };

    // Coalition cohesion impact (Issue #37): hostile laws against coalition allies erode cohesion.
    let coalition_partner_seats: u32 = nations[index]
        .parties
        .iter()
        .filter(|p| p.in_coalition && !p.is_player_party)
        .map(|p| p.seats)
        .sum();
    let hostile_partner_seats: u32 = forecast
        .party_votes
        .iter()
        .filter(|vote| {
            nations[index]
                .parties
                .iter()
                .any(|p| p.id == vote.party_id && p.in_coalition && !p.is_player_party)
                && (vote.stance == VoteStance::No || vote.score < 0.0)
        })
        .map(|vote| vote.seats)
        .sum();
    let mut news = Vec::new();
    let cohesion_delta = if coalition_partner_seats > 0 && hostile_partner_seats > 0 {
        let share = f64::from(hostile_partner_seats) / f64::from(coalition_partner_seats);
        -round1(clamp(share * 24.0, 4.0, 24.0))
    } else if forecast.will_pass {
        3.5
    } else {
        -6.0
    };
    let unpaid_cohesion_hit = if unpaid_cp > 0.0 {
        round1((unpaid_cp * 1.5).clamp(2.0, 18.0))
    } else {
        0.0
    };
    nations[index].coalition_cohesion = round1(clamp(
        nations[index].coalition_cohesion + cohesion_delta - unpaid_cohesion_hit,
        0.0,
        100.0,
    ));

    let player = nations[index].iso_num.clone();
    let swing_note = if rebel_swing != 0 {
        format!(" (franchi tiratori: {rebel_swing:+} voti)")
    } else {
        String::new()
    };

    let message = if !forecast.will_pass {
        let paid_cp = available_cp.min(remaining_cp);
        nations[index].political_capital = round2(clamp(
            nations[index].political_capital - paid_cp,
            0.0,
            100.0,
        ));
        nations[index].stability_pct =
            round2(clamp(nations[index].stability_pct - 3.5, 0.0, 100.0));
        nations[index].unrest_pct = round2(clamp(nations[index].unrest_pct + 2.5, 0.0, 100.0));
        nations[index].shift_all_groups(-1.5, &[]);
        news.push(NewsDraft {
            day,
            category: "politics",
            severity: "warning",
            title: format!("Sconfitta in Parlamento: bocciata \"{}\"", law.title),
            body: format!(
                "Al termine dell’iter l’Aula respinge il provvedimento ({} Sì, {} No, {} Ast.){swing_note}{cp_shortfall_note}. Coesione coalizione: {:.0}%.",
                forecast.yes_seats,
                forecast.no_seats,
                forecast.abstain_seats,
                nations[index].coalition_cohesion
            ),
            nation_iso: player.clone(),
        });
        format!(
            "Legge \"{}\" bocciata ({} Sì / {} No){swing_note}{cp_shortfall_note}.",
            law.title, forecast.yes_seats, forecast.no_seats
        )
    } else {
        let mut treasury_delta = law.approval_cash_b(nations[index].gdp_b);
        if bill.concessions {
            treasury_delta -= concessions_cost_b(nations[index].gdp_b);
        }
        let next_treasury = round2(nations[index].treasury_b + treasury_delta);
        if treasury_delta < 0.0 && next_treasury < 0.0 {
            let borrowed = (-treasury_delta).min(-next_treasury);
            nations[index].debt_to_gdp_pct = round2(clamp(
                nations[index].debt_to_gdp_pct + (borrowed / nations[index].gdp_b.max(1.0)) * 100.0,
                0.0,
                320.0,
            ));
        } else if treasury_delta > 0.0 && nations[index].treasury_b < 0.0 {
            let repaid = treasury_delta.min(-nations[index].treasury_b);
            nations[index].debt_to_gdp_pct = round2(clamp(
                nations[index].debt_to_gdp_pct - (repaid / nations[index].gdp_b.max(1.0)) * 100.0,
                0.0,
                320.0,
            ));
        }
        nations[index].move_treasury(treasury_delta);
        if law.id == EVASION_LAW {
            nations[index].evasion_months_left = EVASION_RECOVERY_MONTHS;
        }
        nations[index].political_capital = round2(clamp(
            nations[index].political_capital - remaining_cp,
            0.0,
            100.0,
        ));
        if unpaid_cp > 0.0 {
            let hit = round2((unpaid_cp * 0.7).clamp(1.0, 8.0));
            nations[index].stability_pct =
                round2(clamp(nations[index].stability_pct - hit, 0.0, 100.0));
            nations[index].unrest_pct = round2(clamp(nations[index].unrest_pct + hit, 0.0, 100.0));
        }
        nations[index].stability_pct = round2(clamp(
            nations[index].stability_pct + law.stability,
            0.0,
            100.0,
        ));
        nations[index].healthcare_quality = round2(clamp(
            nations[index].healthcare_quality + law.healthcare,
            0.0,
            100.0,
        ));
        nations[index].education_quality = round2(clamp(
            nations[index].education_quality + law.research * 0.4,
            0.0,
            100.0,
        ));
        if law.id == "defense_modernization" {
            nations[index].military_strength =
                round2(clamp(nations[index].military_strength + 10.0, 0.0, 100.0));
        }
        nations[index].shift_groups(law.groups);
        if !nations[index].has_law(law.id) {
            nations[index].law_ids.push(law.id.to_string());
        }
        if law.id == "nuclear_revival" {
            nations[index].nuclear_law = true;
        }
        news.push(NewsDraft {
            day,
            category: "politics",
            severity: if unpaid_cp > 0.0 { "warning" } else { "info" },
            title: format!("Approvata in Parlamento: {}", law.title),
            body: format!(
                "Al termine dell’iter la legge passa con {} Sì contro {} No{swing_note}{cp_shortfall_note}. Coesione coalizione: {:.0}%.",
                forecast.yes_seats,
                forecast.no_seats,
                nations[index].coalition_cohesion
            ),
            nation_iso: player.clone(),
        });
        if law.eu_unity_boost > 0.0 && nations[index].has_alliance("UE") {
            diplomacy.eu_federation_progress = round2(clamp(
                diplomacy.eu_federation_progress + law.eu_unity_boost,
                0.0,
                100.0,
            ));
            if diplomacy.eu_federation_progress >= 100.0 && !diplomacy.eu_federated {
                if let Some(milestone) = crate::politics::apply_eu_federation_milestone(
                    player_iso, diplomacy, nations, day,
                ) {
                    news.push(milestone);
                }
            }
        }
        format!(
            "Legge \"{}\" approvata ({} Sì, {} No){swing_note}{cp_shortfall_note}!",
            law.title, forecast.yes_seats, forecast.no_seats
        )
    };

    // Low coalition cohesion shock: risk of minister resignation & instability (Issue #37).
    if nations[index].coalition_cohesion < 30.0 {
        nations[index].stability_pct =
            round2(clamp(nations[index].stability_pct - 5.0, 0.0, 100.0));
        nations[index].unrest_pct = round2(clamp(nations[index].unrest_pct + 4.0, 0.0, 100.0));
        let resign_idx = nations[index]
            .politicians
            .iter()
            .enumerate()
            .filter(|(_, p)| {
                p.ministry.is_some()
                    && p.ministry != Some(crate::cabinet::Ministry::HeadOfGovernment)
            })
            .min_by(|(_, a), (_, b)| {
                a.loyalty
                    .partial_cmp(&b.loyalty)
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(i, _)| i);
        if let Some(idx) = resign_idx {
            let parties = nations[index].parties.clone();
            let person = &mut nations[index].politicians[idx];
            let name = person.full_name();
            let role = person.role_title.clone();
            person.ministry = None;
            person.role_title = crate::politicians::build_reserve_role_title(person, &parties);
            person.tenure_days = 0;
            crate::cabinet::apply_modifiers(&mut nations[index]);
            news.push(NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: format!("Strappo nella coalizione: si dimette {name}"),
                body: format!(
                    "Coesione di maggioranza crollata al {:.0}%: {name} lascia l'incarico ({role}), aprendo una crisi politica nell'esecutivo.",
                    nations[index].coalition_cohesion
                ),
                nation_iso: player,
            });
        }
    }

    Some(LawOutcome {
        passed: forecast.will_pass,
        message,
        news,
    })
}

/// Monthly instalment of the recovered tax evasion (#206).
pub fn settle_evasion_recovery(nation: &mut NationEconomy) {
    if nation.evasion_months_left == 0 {
        return;
    }
    nation.evasion_months_left -= 1;
    let recovered: f64 = LAWS
        .iter()
        .map(|law| law.monthly_recovery_b(nation.gdp_b))
        .sum();
    nation.move_treasury(recovered);
}

/// Repeal an enacted law with political capital cost and social backlash (Issue #37).
pub fn repeal_law(
    nation: &mut NationEconomy,
    player_government: bool,
    law_id: &str,
    day: u32,
) -> Result<(String, NewsDraft), String> {
    if !player_government {
        return Err("Solo il Governo in carica può abrogare una legge.".into());
    }
    if let Some(refusal) = nation.occupation_refusal() {
        return Err(refusal);
    }
    let Some(law) = LAWS.iter().find(|l| l.id == law_id) else {
        return Err("Legge non trovata.".into());
    };
    if !nation.has_law(law_id) {
        return Err(format!(
            "La legge \"{}\" non è attualmente in vigore.",
            law.title
        ));
    }
    let cost = nation.reform_cost(repeal_cost(law), day);
    if nation.political_capital < cost {
        return Err(format!(
            "Capitale Politico insufficiente per l'abrogazione: servono {} CP.",
            fmt_number(cost)
        ));
    }
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    nation.note_reform(day);
    nation.law_ids.retain(|id| id != law_id);
    if law_id == "nuclear_revival" {
        nation.nuclear_law = false;
    }
    if law_id == EVASION_LAW {
        nation.evasion_months_left = 0;
    }
    let reversed_groups: Vec<(SocialGroupId, f64)> = law
        .groups
        .iter()
        .map(|(group, delta)| (*group, round2(-delta * 0.65)))
        .collect();
    nation.shift_groups(&reversed_groups);
    nation.stability_pct = round2(clamp(nation.stability_pct - 2.0, 0.0, 100.0));
    nation.coalition_cohesion = round1(clamp(nation.coalition_cohesion - 4.0, 0.0, 100.0));
    let news = NewsDraft {
        day,
        category: "politics",
        severity: "warning",
        title: format!("Legge abrogata: {}", law.title),
        body: format!(
            "Il Parlamento revoca \"{}\" (-{} CP): gli effetti normativi decadono e i gruppi sociali reagiscono al cambio di rotta.",
            law.title,
            fmt_number(cost)
        ),
        nation_iso: nation.iso_num.clone(),
    };
    Ok((
        format!(
            "Legge \"{}\" abrogata (-{} CP).",
            law.title,
            fmt_number(cost)
        ),
        news,
    ))
}

fn hash_seed(input: &str) -> u64 {
    let mut hash: u64 = 14_695_981_039_346_656_037;
    for byte in input.bytes() {
        hash ^= u64::from(byte);
        hash = hash.wrapping_mul(1_099_511_628_211);
    }
    hash
}

fn round1(value: f64) -> f64 {
    (value * 10.0 + 0.5).floor() / 10.0
}

/// Full-state instant proposal kept for historic parity tests.
#[cfg(test)]
#[allow(clippy::too_many_arguments)]
pub fn propose_with_state(
    player: &str,
    nations: &mut [NationEconomy],
    player_government: bool,
    law_id: &str,
    concessions: bool,
    diplomacy: &mut DiplomacyState,
    day: u32,
) -> Result<LawOutcome, String> {
    let Some(index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Disegno di legge o nazione non trovato.".into());
    };
    let core = propose_core(&mut nations[index], player_government, law_id, concessions)?;
    let law = LAWS
        .iter()
        .find(|law| law.id == law_id)
        .expect("law validated by propose_core");
    let mut news = Vec::new();
    if core.passed {
        news.push(NewsDraft {
            day,
            category: "politics",
            severity: "info",
            title: format!("Approvata in Parlamento: {}", law.title),
            body: format!(
                "Il provvedimento passa con {} voti favorevoli contro {} contrari{}.",
                core.forecast.yes_seats,
                core.forecast.no_seats,
                if concessions {
                    " grazie a emendamenti concordati in Aula"
                } else {
                    ""
                }
            ),
            nation_iso: player.to_string(),
        });
        if law.eu_unity_boost > 0.0 && nations[index].has_alliance("UE") {
            diplomacy.eu_federation_progress = round2(clamp(
                diplomacy.eu_federation_progress + law.eu_unity_boost,
                0.0,
                100.0,
            ));
            if diplomacy.eu_federation_progress >= 100.0 && !diplomacy.eu_federated {
                if let Some(milestone) =
                    crate::politics::apply_eu_federation_milestone(player, diplomacy, nations, day)
                {
                    news.push(milestone);
                }
            }
        }
    } else {
        news.push(NewsDraft {
            day,
            category: "politics",
            severity: "warning",
            title: format!("Sconfitta in Parlamento: bocciata \"{}\"", law.title),
            body: format!(
                "L’Aula respinge il provvedimento del Governo ({} favorevoli, {} contrari, {} astenuti). La maggioranza perde compattezza e capitale politico.",
                core.forecast.yes_seats, core.forecast.no_seats, core.forecast.abstain_seats
            ),
            nation_iso: player.to_string(),
        });
    }
    Ok(LawOutcome {
        passed: core.passed,
        message: core.message,
        news,
    })
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::economy_for;

    #[test]
    fn italy_law_votes_match_typescript() {
        let mut nuclear = economy_for("380").expect("italy");
        let law = catalog()
            .iter()
            .find(|law| law.id == "nuclear_revival")
            .expect("nuclear");
        let (yes, no, abstain, pass) = forecast(&nuclear, law, 0.25);
        assert_eq!((yes, no, abstain, pass), (254, 18, 128, true));
        assert!(propose(&mut nuclear, true, "nuclear_revival", true).expect("vote"));
        assert_eq!(nuclear.political_capital, 40.0);
        assert_eq!(nuclear.treasury_b, 15.84);
        assert_eq!(nuclear.approval_pct, 52.19);
        assert!(nuclear.has_law("nuclear_revival"));

        let mut tax = economy_for("380").expect("italy");
        assert!(propose(&mut tax, true, "tax_wedge_cut", false).expect("vote"));
        assert_eq!(tax.political_capital, 56.0);
        assert_eq!(tax.treasury_b, 6.84);
        assert_eq!(tax.approval_pct, 55.06);

        let mut grid = economy_for("380").expect("italy");
        assert!(propose(&mut grid, true, "green_grid_act", false).expect("vote"));
        assert_eq!(grid.treasury_b, 10.84);
        assert_eq!(grid.education_quality, 75.6);
        assert_eq!(grid.approval_pct, 51.55);

        let mut national = economy_for("380").expect("italy");
        assert!(propose(&mut national, true, "nationalize_grid", false).expect("vote"));
        assert_eq!(national.political_capital, 46.0);
        assert_eq!(national.stability_pct, 74.0);
        assert_eq!(national.approval_pct, 51.7);
    }
}

#[cfg(test)]
mod b3_laws_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};
    use crate::laws::catalog;

    fn world_nations() -> Vec<NationEconomy> {
        world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect()
    }

    #[test]
    fn nineteen_laws_carry_web_titles_descriptions_and_eu_boosts() {
        assert_eq!(catalog().len(), 19);
        for law in catalog() {
            assert!(!law.description.is_empty(), "{}", law.id);
            assert!(!law.effects_summary.is_empty(), "{}", law.id);
            assert!(law.political_cost() > 0.0, "{}", law.id);
        }
        let fiscal = catalog()
            .iter()
            .find(|law| law.id == "eu_fiscal_union")
            .expect("fiscal");
        assert_eq!(fiscal.title, "Trattato di Unione Fiscale & Difesa Europea");
        assert_eq!(fiscal.required_alliance(), Some("UE"));
        assert_eq!(fiscal.eu_unity_boost, 24.0);
        assert!(fiscal.exclusive_with().is_empty());
        let referendum = catalog()
            .iter()
            .find(|law| law.id == "eu_federal_referendum")
            .expect("referendum");
        assert_eq!(
            referendum.title,
            "Referendum Costituente Federazione Europea"
        );
        assert_eq!(referendum.required_alliance(), Some("UE"));
        assert_eq!(referendum.eu_unity_boost, 38.0);
        assert!(referendum.exclusive_with().is_empty());
        let nuclear = catalog()
            .iter()
            .find(|law| law.id == "nuclear_revival")
            .expect("nuclear");
        assert_eq!(nuclear.title, "Piano Nucleare di Nuova Generazione (SMR)");
    }

    #[test]
    fn forecast_votes_exposes_party_breakdown_and_concessions() {
        let italy = economy_for("380").expect("Italy");
        let tax_cut = catalog()
            .iter()
            .find(|law| law.id == "tax_wedge_cut")
            .expect("tax");
        let forecast = forecast_votes(&italy, tax_cut, 0.0);
        assert_eq!(forecast.law_id, "tax_wedge_cut");
        assert_eq!(
            forecast.yes_seats + forecast.no_seats + forecast.abstain_seats,
            400
        );
        assert!(forecast.will_pass);
        assert_eq!(forecast.party_votes.len(), italy.parties.len());
        let seats_sum: u32 = forecast.party_votes.iter().map(|vote| vote.seats).sum();
        assert_eq!(seats_sum, 400);
        for vote in &forecast.party_votes {
            assert!(!vote.party_name.is_empty());
            assert!(!vote.short_name.is_empty());
            assert!(!vote.color.is_empty());
            assert!(vote.score.is_finite());
            assert!(vote.factors.len() >= 2);
            assert_eq!(vote.factors[0].label, "Ideologia");
            let party = italy
                .parties
                .iter()
                .find(|party| party.id == vote.party_id)
                .expect("party");
            assert_eq!(
                vote.factors[1].label,
                if party.in_coalition {
                    "Coalizione"
                } else {
                    "Opposizione"
                }
            );
            assert!(!vote.primary_reason.is_empty());
            assert!(vote.primary_reason.len() > 3);
            assert!(vote
                .factors
                .iter()
                .all(|factor| factor.delta.is_finite() && !factor.label.is_empty()));
            assert!(
                vote.primary_reason.starts_with(vote.factors[0].label)
                    || vote
                        .factors
                        .iter()
                        .any(|factor| vote.primary_reason.starts_with(factor.label))
            );
            if vote.stance == crate::laws::VoteStance::Yes {
                let dominant = vote
                    .factors
                    .iter()
                    .filter(|factor| factor.delta > 0.0)
                    .max_by(|left, right| {
                        left.delta
                            .abs()
                            .partial_cmp(&right.delta.abs())
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                if let Some(dominant) = dominant {
                    assert!(vote.primary_reason.starts_with(dominant.label));
                }
            }
        }
        let with_concessions = forecast_votes(&italy, tax_cut, 0.28);
        assert!(forecast.party_votes.iter().all(|vote| !vote
            .factors
            .iter()
            .any(|factor| factor.label == "Concessioni")));
        for vote in &with_concessions.party_votes {
            let concession = vote
                .factors
                .iter()
                .find(|factor| factor.label == "Concessioni")
                .expect("Concessioni factor");
            assert_eq!(concession.delta, 0.28);
            assert!(vote.factors.len() >= 3);
        }
        let avs = forecast
            .party_votes
            .iter()
            .find(|vote| vote.party_id == "it_avs")
            .expect("avs");
        assert_eq!(avs.color, "#84cc16");
        let lega = forecast
            .party_votes
            .iter()
            .find(|vote| vote.party_id == "it_lega")
            .expect("lega");
        assert_eq!(lega.color, "#14b8a6");

        let nationalize = catalog()
            .iter()
            .find(|law| law.id == "nationalize_grid")
            .expect("nationalize");
        let plain = forecast_votes(&italy, nationalize, 0.0);
        let boosted = forecast_votes(&italy, nationalize, 0.25);
        assert!(boosted.party_votes[0].score > plain.party_votes[0].score);

        let pension = catalog()
            .iter()
            .find(|law| law.id == "pension_age_raise")
            .expect("pension");
        let pension_plain = forecast_votes(&italy, pension, 0.0);
        let pension_boost = forecast_votes(&italy, pension, 0.25);
        assert!(pension_boost.yes_seats >= pension_plain.yes_seats);

        // A hostile parliament rejects nationalization_grid.
        let mut hostile = italy.clone();
        for party in &mut hostile.parties {
            party.econ_axis = 1.0;
            party.social_axis = 0.9;
            party.green_axis = -0.5;
        }
        assert!(!forecast_votes(&hostile, nationalize, 0.0).will_pass);
        let mut aligned = italy.clone();
        for party in &mut aligned.parties {
            party.econ_axis = pension.econ;
            party.social_axis = pension.social;
            party.green_axis = pension.green;
        }
        assert!(forecast_votes(&aligned, pension, 0.25).will_pass);
    }

    fn align_parties(nation: &mut NationEconomy, econ: f64, social: f64, green: f64) {
        for party in &mut nation.parties {
            party.econ_axis = econ;
            party.social_axis = social;
            party.green_axis = green;
        }
    }

    #[test]
    fn eu_laws_cumulate_progress_and_milestone_news() {
        let mut nations = world_nations();
        let italy_index = nations
            .iter()
            .position(|nation| nation.iso_num == "380")
            .expect("Italy");
        nations[italy_index].political_capital = 100.0;
        let mut diplomacy = DiplomacyState::default();
        align_parties(&mut nations[italy_index], 0.1, -0.45, 0.3);
        let first = propose_with_state(
            "380",
            &mut nations,
            true,
            "eu_fiscal_union",
            false,
            &mut diplomacy,
            5,
        )
        .expect("fiscal proposal");
        assert!(first.passed);
        assert_eq!(diplomacy.eu_federation_progress, 46.0);
        assert!(!diplomacy.eu_federated);
        assert_eq!(first.news.len(), 1);
        assert_eq!(
            first.news[0].title,
            "Approvata in Parlamento: Trattato di Unione Fiscale & Difesa Europea"
        );
        assert!(first.news[0].body.contains("voti favorevoli"));
        assert!(nations[italy_index].has_law("eu_fiscal_union"));

        align_parties(&mut nations[italy_index], 0.0, -0.55, 0.35);
        let second = propose_with_state(
            "380",
            &mut nations,
            true,
            "eu_federal_referendum",
            true,
            &mut diplomacy,
            5,
        )
        .expect("referendum proposal");
        assert!(second.passed);
        assert_eq!(diplomacy.eu_federation_progress, 84.0);
        assert!(!diplomacy.eu_federated);
        assert!(nations[italy_index].has_law("eu_federal_referendum"));
        assert!(second.news[0]
            .body
            .contains("grazie a emendamenti concordati in Aula"));
        let effects = crate::laws::effects(&nations[italy_index].law_ids);
        assert!((effects.gdp_growth - 0.8).abs() < 1e-9);

        // Reaching 100 via a law triggers the milestone and historical news.
        let mut nations = world_nations();
        let italy_index = nations
            .iter()
            .position(|nation| nation.iso_num == "380")
            .expect("Italy");
        nations[italy_index].political_capital = 100.0;
        align_parties(&mut nations[italy_index], 0.1, -0.45, 0.3);
        let mut diplomacy = DiplomacyState {
            eu_federation_progress: 80.0,
            ..DiplomacyState::default()
        };
        let outcome = propose_with_state(
            "380",
            &mut nations,
            true,
            "eu_fiscal_union",
            false,
            &mut diplomacy,
            7,
        )
        .expect("milestone law");
        assert!(outcome.passed);
        assert_eq!(diplomacy.eu_federation_progress, 100.0);
        assert!(diplomacy.eu_federated);
        assert_eq!(outcome.news.len(), 2);
        assert_eq!(
            outcome.news[1].title,
            "EVENTO STORICO: Proclamati gli Stati Uniti d’Europa!"
        );
        assert_eq!(nations[italy_index].gdp_b, 2512.2);
    }

    #[test]
    fn rejected_law_spends_half_capital_and_emits_news() {
        let mut nations = world_nations();
        let italy_index = nations
            .iter()
            .position(|nation| nation.iso_num == "380")
            .expect("Italy");
        for party in &mut nations[italy_index].parties {
            party.econ_axis = 1.0;
            party.social_axis = 0.9;
            party.green_axis = -0.5;
        }
        let mut diplomacy = DiplomacyState::default();
        let forecast = forecast_votes(
            &nations[italy_index],
            catalog()
                .iter()
                .find(|l| l.id == "nationalize_grid")
                .unwrap(),
            0.0,
        );
        assert!(!forecast.will_pass);
        let outcome = propose_with_state(
            "380",
            &mut nations,
            true,
            "nationalize_grid",
            false,
            &mut diplomacy,
            3,
        )
        .expect("vote");
        assert!(!outcome.passed);
        assert_eq!(
            outcome.message,
            format!(
                "Legge bocciata dal Parlamento ({} Sì / {} No). Persi 11 punti di Capitale Politico.",
                forecast.yes_seats, forecast.no_seats
            )
        );
        assert_eq!(nations[italy_index].political_capital, 57.0);
        assert_eq!(nations[italy_index].stability_pct, 67.5);
        assert_eq!(nations[italy_index].unrest_pct, 26.5);
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(
            outcome.news[0].title,
            "Sconfitta in Parlamento: bocciata \"Nazionalizzazione Rete Elettrica Strategica\""
        );
        assert_eq!(outcome.news[0].severity, "warning");

        let mut nations = world_nations();
        let mut diplomacy = DiplomacyState::default();
        let err = propose_with_state(
            "380",
            &mut nations,
            false,
            "tax_wedge_cut",
            false,
            &mut diplomacy,
            0,
        )
        .unwrap_err();
        assert!(err.contains("Sei all’opposizione"));
    }

    #[test]
    fn issue37_parliamentary_iter_party_negotiation_cohesion_and_repeal() {
        let mut nations = world_nations();
        let mut diplomacy = DiplomacyState::default();
        let idx = nations
            .iter()
            .position(|n| n.iso_num == "380")
            .expect("italy");
        nations[idx].political_capital = 80.0;

        // 1. Introducing a bill starts a 15..=30 day parliamentary iter (not instant).
        let (msg, start_news) = introduce_bill(&mut nations[idx], true, "tax_wedge_cut", false, 10)
            .expect("introduce bill");
        assert!(msg.contains("Iter avviato"));
        assert!(start_news.title.contains("Avviato iter parlamentare"));
        assert!(!nations[idx].has_law("tax_wedge_cut"));
        let bill = nations[idx].active_bill.clone().expect("active bill");
        assert!((15..=30).contains(&bill.total_days));
        assert_eq!(bill.days_left, bill.total_days);

        // 2. Party-specific negotiation offers and executing a party deal.
        let law = catalog()
            .iter()
            .find(|l| l.id == "tax_wedge_cut")
            .expect("law");
        let offers = party_negotiation_offers(&nations[idx], law, false, &[]);
        assert!(!offers.is_empty(), "must expose party-specific offers");
        let target_party = offers[0].party_id.clone();
        let cp_before = nations[idx].political_capital;
        let forecast_before = forecast_votes_with_negotiations(&nations[idx], law, 0.0, &[]);
        let score_before = forecast_before
            .party_votes
            .iter()
            .find(|v| v.party_id == target_party)
            .map(|v| v.score)
            .unwrap();
        let (_, deal_news) = negotiate_party_on_bill(&mut nations[idx], &target_party, true, 12)
            .expect("party deal");
        assert!(deal_news.title.contains("Accordo in Aula"));
        assert!(nations[idx].political_capital < cp_before);
        let negotiated = nations[idx]
            .active_bill
            .as_ref()
            .unwrap()
            .negotiated_parties
            .clone();
        let forecast_after = forecast_votes_with_negotiations(&nations[idx], law, 0.0, &negotiated);
        let score_after = forecast_after
            .party_votes
            .iter()
            .find(|v| v.party_id == target_party)
            .map(|v| v.score)
            .unwrap();
        assert!(score_after > score_before + 0.30);

        // 3. Ticking through debate days resolves the law on the final day.
        let days = nations[idx].active_bill.as_ref().unwrap().days_left;
        let mut final_outcome = None;
        for step in 0..days {
            final_outcome = tick_active_bill("380", &mut nations, true, &mut diplomacy, 13 + step);
        }
        let outcome = final_outcome.expect("bill resolved on final day");
        assert!(outcome.passed);
        assert!(nations[idx].active_bill.is_none());
        assert!(nations[idx].has_law("tax_wedge_cut"));

        // 4. Repeal removes the law, costs CP and shifts approval/cohesion.
        let cp_pre_repeal = nations[idx].political_capital;
        let (_, repeal_news) =
            repeal_law(&mut nations[idx], true, "tax_wedge_cut", 40).expect("repeal");
        assert!(repeal_news.title.contains("Legge abrogata"));
        assert!(!nations[idx].has_law("tax_wedge_cut"));
        assert!(nations[idx].political_capital < cp_pre_repeal);
    }

    #[test]
    fn issue37_tight_margin_franchi_tiratori_can_swing_vote_and_low_cohesion_resigns_minister() {
        let mut nations = world_nations();
        let idx = nations
            .iter()
            .position(|n| n.iso_num == "380")
            .expect("italy");
        let law = catalog()
            .iter()
            .find(|l| l.id == "tax_wedge_cut")
            .expect("law");

        // Tight margin (202 Yes vs 198 No): different seeds produce opposite results via franchi tiratori.
        let mut base = forecast_votes(&nations[idx], law, 0.0);
        base.yes_seats = 202;
        base.no_seats = 198;
        base.abstain_seats = 0;
        base.will_pass = true;
        let mut saw_pass = false;
        let mut saw_fail = false;
        for seed in 1u64..60 {
            let mut trial = base.clone();
            let swing = apply_franchi_tiratori(&mut trial, 400, 70.0, seed);
            if swing != 0 {
                if trial.will_pass {
                    saw_pass = true;
                } else {
                    saw_fail = true;
                }
            }
        }
        assert!(
            saw_pass && saw_fail,
            "tight-margin bill must be able to swing both ways with franchi tiratori"
        );

        // Low coalition cohesion + hostile bill triggers minister resignation.
        let mut diplomacy = DiplomacyState::default();
        nations[idx].coalition_cohesion = 25.0;
        let ministers_before = nations[idx]
            .politicians
            .iter()
            .filter(|p| p.ministry.is_some())
            .count();
        nations[idx].active_bill = Some(ActiveBill {
            full_cp: 0.0,
            law_id: "nationalize_grid".into(),
            started_day: 1,
            days_left: 1,
            total_days: 28,
            concessions: false,
            negotiated_parties: Vec::new(),
            seed: 42,
            deposit_cp: 11.0,
        });
        let outcome =
            tick_active_bill("380", &mut nations, true, &mut diplomacy, 29).expect("resolved");
        let ministers_after = nations[idx]
            .politicians
            .iter()
            .filter(|p| p.ministry.is_some())
            .count();
        assert!(
            ministers_after < ministers_before,
            "low coalition cohesion must trigger minister resignation"
        );
        assert!(
            outcome
                .news
                .iter()
                .any(|item| item.title.contains("Strappo nella coalizione")),
            "minister resignation news must be emitted"
        );
    }

    #[test]
    fn issue130_bill_second_half_cp_enforced_covered_partial_and_zero() {
        let mut nations = world_nations();
        let idx = nations.iter().position(|n| n.iso_num == "380").unwrap();
        let mut diplomacy = DiplomacyState::default();

        // 1. Fully covered balance: passes and pays full remaining CP.
        nations[idx].political_capital = 60.0;
        introduce_bill(&mut nations[idx], true, "tax_wedge_cut", false, 10).unwrap();
        let remaining = committed_bill_cp(&nations[idx]);
        assert!(remaining > 0.0);
        let cp_before_vote = nations[idx].political_capital;
        let days = nations[idx].active_bill.as_ref().unwrap().days_left;
        let mut out_full = None;
        for step in 0..days {
            out_full = tick_active_bill("380", &mut nations, true, &mut diplomacy, 11 + step);
        }
        let out_full = out_full.expect("resolved");
        assert!(out_full.passed);
        assert_eq!(committed_bill_cp(&nations[idx]), 0.0);
        assert!((nations[idx].political_capital - (cp_before_vote - remaining)).abs() < 0.05);

        // 2. Zero CP at final vote: rejected, law NOT enacted.
        let mut nations_zero = world_nations();
        let iz = nations_zero
            .iter()
            .position(|n| n.iso_num == "380")
            .unwrap();
        nations_zero[iz].political_capital = 60.0;
        introduce_bill(&mut nations_zero[iz], true, "tax_wedge_cut", false, 10).unwrap();
        nations_zero[iz].political_capital = 0.0;
        let days_z = nations_zero[iz].active_bill.as_ref().unwrap().days_left;
        let mut out_zero = None;
        for step in 0..days_z {
            out_zero = tick_active_bill("380", &mut nations_zero, true, &mut diplomacy, 11 + step);
        }
        let out_zero = out_zero.expect("resolved");
        assert!(!out_zero.passed, "bill with 0 CP balance must fail");
        assert!(!nations_zero[iz].has_law("tax_wedge_cut"));
        assert!(out_zero.message.contains("saldo CP scoperto"));

        // 3. Partial CP at final vote: drains CP to 0 and applies shortfall penalty.
        let mut nations_part = world_nations();
        let ip = nations_part
            .iter()
            .position(|n| n.iso_num == "380")
            .unwrap();
        nations_part[ip].political_capital = 60.0;
        introduce_bill(&mut nations_part[ip], true, "tax_wedge_cut", false, 10).unwrap();
        let rem_p = committed_bill_cp(&nations_part[ip]);
        nations_part[ip].political_capital = (rem_p * 0.4).max(1.0);
        let coh_before = nations_part[ip].coalition_cohesion;
        let days_p = nations_part[ip].active_bill.as_ref().unwrap().days_left;
        let mut out_part = None;
        for step in 0..days_p {
            out_part = tick_active_bill("380", &mut nations_part, true, &mut diplomacy, 11 + step);
        }
        let out_part = out_part.expect("resolved");
        assert_eq!(nations_part[ip].political_capital, 0.0);
        assert!(out_part.message.contains("CP parziali"));
        assert!(nations_part[ip].coalition_cohesion < coh_before);
    }

    fn law(id: &str) -> &'static Law {
        catalog().iter().find(|law| law.id == id).expect("law")
    }

    /// The nation puts `law` to a vote it cannot lose.
    fn enact(nation: &mut NationEconomy, law: &Law, concessions: bool) {
        nation.political_capital = 100.0;
        nation.law_ids.clear();
        if let Some(alliance) = law.alliance {
            if !nation.has_alliance(alliance) {
                nation.alliances.push(alliance.into());
            }
        }
        align_parties(nation, law.econ, law.social, law.green);
        assert!(
            propose(nation, true, law.id, concessions).expect(law.id),
            "{} {}",
            nation.iso_num,
            law.id
        );
    }

    #[test]
    fn issue206_law_cash_has_the_same_weight_on_every_economy() {
        for iso in ["233", "804", "380", "840"] {
            for law in catalog() {
                let mut nation = economy_for(iso).expect(iso);
                let gdp_b = nation.gdp_b;
                let before = nation.treasury_b;
                enact(&mut nation, law, false);
                let mut paid = nation.treasury_b - before;
                assert!((paid - law.approval_cash_b(gdp_b)).abs() < 0.002);
                for _ in 0..24 {
                    settle_evasion_recovery(&mut nation);
                }
                paid = nation.treasury_b - before;
                let expected = law.treasury * gdp_b / 2370.0;
                assert!(
                    (paid - expected).abs() <= expected.abs() * 0.03 + 0.001,
                    "{iso} {}: {paid} instead of {expected}",
                    law.id
                );
                // The card shows the amount that moves.
                match law.cash_summary(gdp_b) {
                    None => assert_eq!(paid, 0.0, "{iso} {}", law.id),
                    Some(text) => {
                        let shown = if law.id == EVASION_LAW {
                            law.monthly_recovery_b(gdp_b)
                        } else {
                            law.approval_cash_b(gdp_b)
                        };
                        assert!(text.contains(&format_signed_billions(shown)), "{text}");
                    }
                }
                assert!(!law.effects_summary.iter().any(|line| line.contains('$')));
            }
        }
    }

    #[test]
    fn issue206_evasion_comes_in_monthly_and_stops_with_the_law() {
        let mut italy = economy_for("380").expect("italy");
        let before = italy.treasury_b;
        enact(&mut italy, law(EVASION_LAW), false);
        assert_eq!(italy.treasury_b, before, "nothing on the day of the vote");
        settle_evasion_recovery(&mut italy);
        assert!((italy.treasury_b - before - 11.0 / 12.0).abs() < 0.002);
        let saved = serde_json::to_value(&italy).expect("save");
        let loaded: NationEconomy = serde_json::from_value(saved.clone()).expect("load");
        assert_eq!(loaded.evasion_months_left, 11);
        // A save from before this field already cashed the whole amount.
        let mut old = saved;
        old.as_object_mut().unwrap().remove("evasion_months_left");
        let loaded: NationEconomy = serde_json::from_value(old).expect("old save");
        assert_eq!(loaded.evasion_months_left, 0);
        italy.political_capital = 100.0;
        repeal_law(&mut italy, true, EVASION_LAW, 40).expect("repeal");
        let after = italy.treasury_b;
        settle_evasion_recovery(&mut italy);
        assert_eq!(italy.treasury_b, after);
    }

    #[test]
    fn issue206_concessions_and_party_deals_scale_too() {
        let price = |iso: &str| {
            let mut nation = economy_for(iso).expect(iso);
            let plain = {
                let mut nation = nation.clone();
                enact(&mut nation, law("nuclear_revival"), false);
                nation.treasury_b
            };
            enact(&mut nation, law("nuclear_revival"), true);
            let paid = plain - nation.treasury_b;
            assert!((paid - concessions_cost_b(nation.gdp_b)).abs() < 1e-9);
            paid / nation.gdp_b
        };
        let italy = price("380");
        for iso in ["233", "840"] {
            assert!((price(iso) / italy - 1.0).abs() < 0.02, "{iso}");
        }
    }

    #[test]
    fn issue206_no_single_law_covers_the_debt_rescue_need() {
        use crate::nexus::ScenarioId;
        use crate::sim::harness::Run;
        // The need is the opening deficit, and the goal of the scenario.
        for iso in ["804", "380", "300", "233"] {
            for law in catalog() {
                let mut run = Run::new(iso, ScenarioId::DebtRescue, 3);
                let deficit = -run.player().monthly_balance_b;
                assert!(deficit > 0.0, "{iso}");
                let index = run.nations.iter().position(|n| n.iso_num == iso).unwrap();
                let nation = &mut run.nations[index];
                let raised = law.approval_cash_b(nation.gdp_b)
                    + law.monthly_recovery_b(nation.gdp_b) * f64::from(EVASION_RECOVERY_MONTHS);
                assert!(
                    raised < deficit * 3.0,
                    "{iso} {}: {raised} against {deficit} a month",
                    law.id
                );
                enact(nation, law, false);
                run.advance(31);
                let player = run.player();
                assert!(player.monthly_balance_b < 0.0, "{iso} {}", law.id);
                assert!(
                    !crate::nexus::evaluate_scenario_progress(
                        &run.nexus,
                        &run.mandate.council,
                        player,
                        31
                    )
                    .completed,
                    "{iso} {}",
                    law.id
                );
            }
        }
    }
}
