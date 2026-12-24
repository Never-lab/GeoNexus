use crate::diplomacy::DiplomacyState;
use crate::economy::{player_iso, NationEconomy, SocialGroupId};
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
            "Emissioni CO2 -15%, costo iniziale -$8B",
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
            "Costo immediato -$10B",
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
            "Costo acquisizione -$16B",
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
            "Costo immediato -$12B",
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
            "Investimento iniziale -$15B",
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
            "Inflazione alimentare -0.35%, Costo -$6B",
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
            "Entrate/Risparmi immediati +$14B, forte calo dello Spread",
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
            "Investimento immediato -$11B",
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
            "Spesa pensionistica maggiore (-$9B) e lieve pressione su debito",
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
            "Risparmio immediato +$12B, apprezzato dai mercati (+8 Imprenditori)",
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
            "Costo immediato -$8B, stimola l’edilizia (+0.2% PIL)",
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
            "Recupero immediato +$11B, Crescita PIL +0.25%/anno",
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
            "Costo immediato -$13B",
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

pub fn forecast_votes(nation: &NationEconomy, law: &Law, concessions: f64) -> VoteForecast {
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
        let score = round2(ideology_score + coalition + public_mod + concessions + vote_bonus);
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
    let treasury_delta = law.treasury + if concessions { -3.0 } else { 0.0 };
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
    nation.treasury_b = next_treasury;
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
    pub passed: bool,
    pub forecast: VoteForecast,
    pub message: String,
    pub news: Vec<NewsDraft>,
}

/// Full-state proposal: updates the player nation, fires the EU unity boost
/// (cumulative across both UE laws), the 100% milestone and news drafts.
#[allow(clippy::too_many_arguments)]
pub fn propose_with_state(
    nations: &mut [NationEconomy],
    player_government: bool,
    law_id: &str,
    concessions: bool,
    diplomacy: &mut DiplomacyState,
    day: u32,
) -> Result<LawOutcome, String> {
    let player = player_iso().to_string();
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
            nation_iso: player.clone(),
        });
        if law.eu_unity_boost > 0.0 && nations[index].has_alliance("UE") {
            diplomacy.eu_federation_progress = round2(clamp(
                diplomacy.eu_federation_progress + law.eu_unity_boost,
                0.0,
                100.0,
            ));
            if diplomacy.eu_federation_progress >= 100.0 && !diplomacy.eu_federated {
                if let Some(milestone) =
                    crate::politics::apply_eu_federation_milestone(diplomacy, nations, day)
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
            nation_iso: player,
        });
    }
    Ok(LawOutcome {
        passed: core.passed,
        forecast: core.forecast,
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
}
