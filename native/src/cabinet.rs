use serde::{Deserialize, Serialize};

use crate::economy::{NationEconomy, SocialGroupId};
use crate::intel::IntelState;
use crate::news::NewsDraft;
pub use crate::politicians::CabinetDirectiveId;
use crate::politicians::{
    build_ministry_role_title, build_ministry_role_title_string, build_reserve_role_title, clamp,
    deterministic_unit, hash_string, js_round, ministry_meta, round1, round2, scandal_headlines,
    technocrat_traits, GenerateOptions,
};
use crate::war::ActiveWars;

/// Live cabinet modifiers, monthly loyalty, and post-election realignment.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ministry {
    HeadOfGovernment,
    Economy,
    Foreign,
    Defense,
    Interior,
    Energy,
    Health,
    Justice,
    Intelligence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TraitId {
    IronChancellor,
    FiscalHawk,
    CharismaticOrator,
    DiplomaticEnvoy,
    EnergyTechnocrat,
    DefenseArchitect,
    WelfareChampion,
    PopulistTribune,
    GreenVisionary,
    Spymaster,
    ReformistJurist,
    BackroomBroker,
    PragmaticIndustrialist,
    ControversialFigure,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Politician {
    pub id: String,
    #[serde(default)]
    pub first_name: String,
    #[serde(default)]
    pub last_name: String,
    #[serde(default)]
    pub age: u32,
    #[serde(default)]
    pub gender: crate::politicians::Gender,
    #[serde(default)]
    pub birthplace: String,
    pub party_id: String,
    #[serde(default)]
    pub role_title: String,
    pub ministry: Option<Ministry>,
    #[serde(default)]
    pub ideology_label: String,
    pub competence: f64,
    pub loyalty: f64,
    pub charisma: f64,
    pub integrity: f64,
    pub ambition: f64,
    pub traits: Vec<TraitId>,
    #[serde(default)]
    pub portrait: crate::politicians::PortraitSpec,
    #[serde(default)]
    pub portrait_key: Option<String>,
    #[serde(default)]
    pub in_scandal: bool,
    #[serde(default)]
    pub scandal_headline: Option<String>,
    pub econ_axis: f64,
    pub social_axis: f64,
    pub green_axis: f64,
    #[serde(default)]
    pub bio: String,
    #[serde(default)]
    pub background: String,
    #[serde(default)]
    pub tenure_days: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Party {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub short_name: String,
    #[serde(default)]
    pub color: String,
    pub seats: u32,
    pub econ_axis: f64,
    pub social_axis: f64,
    pub green_axis: f64,
    pub in_coalition: bool,
    pub is_player_party: bool,
    pub support_pct: f64,
}

pub const MINISTRY_ORDER: [Ministry; 9] = [
    Ministry::HeadOfGovernment,
    Ministry::Economy,
    Ministry::Foreign,
    Ministry::Defense,
    Ministry::Interior,
    Ministry::Energy,
    Ministry::Health,
    Ministry::Justice,
    Ministry::Intelligence,
];

impl Ministry {
    pub fn label(self) -> &'static str {
        ministry_meta(self).label
    }

    pub fn short_label(self) -> &'static str {
        ministry_meta(self).short_label
    }

    pub fn key(self) -> &'static str {
        crate::politicians::ministry_key(self)
    }
}

/// Public cabinet modifiers matching the web `CabinetModifiers` contract.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CabinetModifiers {
    pub gdp_growth_delta: f64,
    pub spread_delta_bps: f64,
    pub revenue_mult: f64,
    pub energy_build_speed_bonus: f64,
    pub energy_efficiency_bonus: f64,
    pub stability_delta: f64,
    pub unrest_delta: f64,
    pub approval_delta: f64,
    pub healthcare_delta: f64,
    pub military_delta: f64,
    pub political_capital_delta: f64,
    pub diplomacy_bonus: f64,
    pub law_vote_bonus: f64,
    pub scandal_risk_reduction: f64,
    pub avg_competence: f64,
    pub avg_loyalty: f64,
    pub filled_ministries: u32,
    pub total_ministries: u32,
    pub active_scandals: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecruitOutcome {
    pub message: String,
    pub news: Vec<NewsDraft>,
    pub politician: Politician,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScandalChoice {
    Dismiss,
    Defend,
    Inquiry,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissionMinistry {
    Foreign,
    Economy,
    Energy,
    Defense,
}

impl MissionMinistry {
    pub const ALL: [Self; 4] = [Self::Foreign, Self::Economy, Self::Energy, Self::Defense];

    pub fn ministry(self) -> Ministry {
        match self {
            Self::Foreign => Ministry::Foreign,
            Self::Economy => Ministry::Economy,
            Self::Energy => Ministry::Energy,
            Self::Defense => Ministry::Defense,
        }
    }
}

/// Days the bill relief of an Energy mission lasts.
const ENERGY_MISSION_DAYS: u32 = 60;

pub fn format_billions(val: f64) -> String {
    let abs = val.abs();
    let sign = if val < 0.0 { "-" } else { "" };
    if abs >= 1000.0 {
        format!("{sign}${:.2}T", abs / 1000.0)
    } else if abs >= 10.0 {
        format!("{sign}${abs:.1}B")
    } else {
        format!("{sign}${abs:.2}B")
    }
}

fn currency_text(value: f64) -> String {
    if (value.fract()).abs() < 1e-9 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

fn floor_text(value: f64) -> String {
    format!("{}", value.floor() as i64)
}

fn ensure_roster(nation: &mut NationEconomy) {
    crate::economy::ensure_politicians(nation);
}

pub fn cabinet_map(politicians: &[Politician]) -> [Option<&Politician>; 9] {
    let mut map: [Option<&Politician>; 9] = [None; 9];
    for person in politicians {
        if let Some(ministry) = person.ministry {
            let index = ministry_index(ministry);
            if map[index].is_none() {
                map[index] = Some(person);
            }
        }
    }
    map
}

pub fn head_of_government(politicians: &[Politician]) -> Option<&Politician> {
    politicians
        .iter()
        .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
}

fn ministry_index(ministry: Ministry) -> usize {
    MINISTRY_ORDER
        .iter()
        .position(|candidate| *candidate == ministry)
        .expect("ministry in order")
}

fn ministry_bit(ministry: Ministry) -> u16 {
    1 << ministry_index(ministry)
}

pub fn modifiers(politicians: &[Politician]) -> CabinetModifiers {
    let mut active_scandals = 0u32;
    let mut gdp = 0.0;
    let mut spread = 0.0;
    let mut revenue = 1.0;
    let mut build = 0.0;
    let mut efficiency = 0.0;
    let mut stability = 0.0;
    let mut unrest = 0.0;
    let mut approval = 0.0;
    let mut healthcare = 0.0;
    let mut military = 0.0;
    let mut political = 0.0;
    let mut diplomacy = 0.0;
    let mut law_vote = 0.0;
    let mut scandal = 0.0;
    let mut filled_mask = 0u16;
    let mut filled = 0u32;
    let mut comp_sum = 0.0;
    let mut loyalty_sum = 0.0;
    for person in politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        let bit = ministry_bit(ministry);
        if filled_mask & bit != 0 {
            continue;
        }
        filled_mask |= bit;
        filled += 1;
        comp_sum += person.competence;
        loyalty_sum += person.loyalty;
        let comp = (person.competence - 50.0) / 50.0;
        let charm = (person.charisma - 50.0) / 50.0;
        let integ = (person.integrity - 50.0) / 50.0;
        let loy = if person.loyalty < 40.0 {
            0.55 + (person.loyalty / 40.0) * 0.45
        } else {
            1.0
        };
        let eff = if comp > 0.0 {
            comp * loy
        } else {
            comp * (2.0 - loy)
        };
        match ministry {
            Ministry::HeadOfGovernment => {
                stability += eff * 3.5;
                political += eff * 2.2;
                approval += charm * 2.6;
                law_vote += eff * 0.07 + charm * 0.04;
            }
            Ministry::Economy => {
                gdp += eff * 0.45;
                spread -= eff * 18.0;
                revenue += eff * 0.035;
            }
            Ministry::Foreign => {
                diplomacy += eff * 0.26 + charm * 0.12;
                gdp += eff * 0.1;
            }
            Ministry::Defense => {
                military += eff * 4.5;
                stability += eff * 1.1;
            }
            Ministry::Interior => {
                stability += eff * 3.8;
                unrest -= eff * 4.4;
            }
            Ministry::Energy => {
                build += eff * 0.22;
                efficiency += eff * 0.038;
            }
            Ministry::Health => {
                healthcare += eff * 5.0;
                approval += eff * 1.6;
            }
            Ministry::Justice => {
                stability += eff * 2.4;
                revenue += integ * 0.014;
                scandal += integ * 0.22 + eff * 0.12;
            }
            Ministry::Intelligence => {
                stability += eff * 2.1;
                unrest -= eff * 2.0;
                military += eff * 2.0;
                scandal += eff * 0.15;
            }
        }
        for trait_id in &person.traits {
            match trait_id {
                TraitId::IronChancellor => {
                    stability += 2.2;
                    law_vote += 0.06;
                    political += 1.0;
                }
                TraitId::FiscalHawk => {
                    spread -= 12.0;
                    revenue += 0.018;
                    approval -= 0.6;
                }
                TraitId::CharismaticOrator => {
                    approval += 2.0;
                    political += 0.8;
                    diplomacy += 0.06;
                }
                TraitId::DiplomaticEnvoy => {
                    diplomacy += 0.2;
                    spread -= 4.0;
                }
                TraitId::EnergyTechnocrat => {
                    build += 0.14;
                    efficiency += 0.025;
                }
                TraitId::DefenseArchitect => {
                    military += 3.5;
                    stability += 0.8;
                }
                TraitId::WelfareChampion => {
                    healthcare += 2.5;
                    approval += 1.5;
                    unrest -= 1.8;
                }
                TraitId::PopulistTribune => {
                    approval += 1.8;
                    spread += 8.0;
                    unrest -= 1.2;
                    law_vote += 0.04;
                }
                TraitId::GreenVisionary => {
                    efficiency += 0.022;
                    build += 0.08;
                    approval += 0.6;
                }
                TraitId::Spymaster => {
                    scandal += 0.18;
                    unrest -= 2.0;
                    military += 1.5;
                }
                TraitId::ReformistJurist => {
                    scandal += 0.16;
                    stability += 1.6;
                    revenue += 0.012;
                }
                TraitId::BackroomBroker => {
                    law_vote += 0.1;
                    political += 1.4;
                    scandal -= 0.08;
                }
                TraitId::PragmaticIndustrialist => {
                    gdp += 0.22;
                    build += 0.06;
                }
                TraitId::ControversialFigure => {
                    approval -= 1.6;
                    unrest += 1.8;
                    scandal -= 0.22;
                    political += 0.5;
                }
            }
        }
        if person.in_scandal {
            active_scandals += 1;
            approval -= 4.2;
            stability -= 3.5;
            unrest += 3.0;
            political -= 1.5;
            spread += 8.0;
        }
    }
    let total = 9u32;
    let vacancies = total - filled;
    if vacancies > 0 {
        let vac = f64::from(vacancies);
        stability -= vac * 1.4;
        political -= vac * 0.7;
        gdp -= vac * 0.08;
        unrest += vac;
        if filled_mask & ministry_bit(Ministry::Economy) == 0 {
            spread += 14.0;
            revenue -= 0.025;
        }
        if filled_mask & ministry_bit(Ministry::Energy) == 0 {
            build -= 0.12;
            efficiency -= 0.02;
        }
        if filled_mask & ministry_bit(Ministry::Interior) == 0 {
            unrest += 2.5;
        }
        if filled_mask & ministry_bit(Ministry::Health) == 0 {
            healthcare -= 3.0;
        }
        if filled_mask & ministry_bit(Ministry::Defense) == 0 {
            military -= 3.0;
        }
        if filled_mask & ministry_bit(Ministry::Foreign) == 0 {
            diplomacy -= 0.15;
        }
        if filled_mask & ministry_bit(Ministry::Justice) == 0 {
            scandal -= 0.12;
        }
    }
    CabinetModifiers {
        gdp_growth_delta: round2(clamp(gdp, -1.2, 1.2)),
        spread_delta_bps: round1(clamp(spread, -55.0, 80.0)),
        revenue_mult: round2(clamp(revenue, 0.9, 1.12)),
        energy_build_speed_bonus: round2(clamp(build, -0.25, 0.45)),
        energy_efficiency_bonus: round2(clamp(efficiency, -0.08, 0.12)),
        stability_delta: round2(clamp(stability, -16.0, 16.0)),
        unrest_delta: round2(clamp(unrest, -14.0, 18.0)),
        approval_delta: round2(clamp(approval, -14.0, 12.0)),
        healthcare_delta: round2(clamp(healthcare, -10.0, 12.0)),
        military_delta: round2(clamp(military, -10.0, 14.0)),
        political_capital_delta: round2(clamp(political, -8.0, 8.0)),
        diplomacy_bonus: round2(clamp(diplomacy, -0.3, 0.75)),
        law_vote_bonus: round2(clamp(law_vote, -0.18, 0.3)),
        scandal_risk_reduction: round2(clamp(scandal, -0.45, 0.65)),
        avg_competence: if filled > 0 {
            round1(comp_sum / f64::from(filled))
        } else {
            0.0
        },
        avg_loyalty: if filled > 0 {
            round1(loyalty_sum / f64::from(filled))
        } else {
            0.0
        },
        filled_ministries: filled,
        total_ministries: total,
        active_scandals,
    }
}

pub fn compute_modifiers(nation: &NationEconomy) -> CabinetModifiers {
    if nation.politicians.is_empty() {
        let mut hydrated = nation.clone();
        ensure_roster(&mut hydrated);
        modifiers(&hydrated.politicians)
    } else {
        modifiers(&nation.politicians)
    }
}

pub fn apply_modifiers(nation: &mut NationEconomy) {
    ensure_roster(nation);
    let mods = modifiers(&nation.politicians);
    nation.cab_growth = mods.gdp_growth_delta;
    nation.cab_spread_bps = mods.spread_delta_bps;
    nation.cab_revenue_mult = mods.revenue_mult;
    nation.cab_energy_build_speed = mods.energy_build_speed_bonus;
    nation.cab_energy_efficiency = mods.energy_efficiency_bonus;
    nation.cab_stability = mods.stability_delta;
    nation.cab_unrest = mods.unrest_delta;
    nation.cab_approval = mods.approval_delta;
    nation.cab_healthcare = mods.healthcare_delta;
    nation.cab_military = mods.military_delta;
    nation.cab_political_capital = mods.political_capital_delta;
}

pub(crate) fn diplomacy_bonus(nation: &NationEconomy) -> f64 {
    compute_modifiers(nation).diplomacy_bonus
}

pub(crate) fn law_vote_bonus(nation: &NationEconomy) -> f64 {
    compute_modifiers(nation).law_vote_bonus
}

/// Candidate scoring used by the appointment/replacement modal.
pub fn replacement_candidate_score(person: &Politician, parties: &[Party]) -> f64 {
    let party = parties.iter().find(|party| party.id == person.party_id);
    let fit_bonus = if person.party_id == "independent" {
        12.0
    } else if party.is_some_and(|party| party.in_coalition) {
        18.0
    } else {
        0.0
    };
    let scandal_penalty = if person.in_scandal { -25.0 } else { 0.0 };
    let already_minister_penalty = if person.ministry.is_some() { -5.0 } else { 0.0 };
    person.competence + fit_bonus + scandal_penalty + already_minister_penalty
}

/// Replacement candidates sorted by score descending (web modal order).
pub fn replacement_candidates<'a>(
    politicians: &'a [Politician],
    parties: &[Party],
    ministry: Ministry,
) -> Vec<&'a Politician> {
    let incumbent_id = politicians
        .iter()
        .find(|person| person.ministry == Some(ministry))
        .map(|person| person.id.as_str());
    let mut candidates: Vec<&Politician> = politicians
        .iter()
        .filter(|person| {
            if Some(person.id.as_str()) == incumbent_id {
                return false;
            }
            if ministry != Ministry::HeadOfGovernment
                && person.ministry == Some(Ministry::HeadOfGovernment)
            {
                return false;
            }
            true
        })
        .collect();
    candidates.sort_by(|left, right| {
        replacement_candidate_score(right, parties)
            .partial_cmp(&replacement_candidate_score(left, parties))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    candidates
}

pub fn appoint_cost(politicians: &[Politician], parties: &[Party], ministry: Ministry) -> f64 {
    let incumbent = politicians
        .iter()
        .find(|person| person.ministry == Some(ministry));
    let dismissing_loyal = incumbent.is_some_and(|incumbent| {
        parties
            .iter()
            .find(|party| party.id == incumbent.party_id)
            .is_some_and(|party| party.in_coalition)
            && incumbent.loyalty >= 65.0
            && !incumbent.in_scandal
    });
    if dismissing_loyal {
        10.0
    } else {
        6.0
    }
}

pub fn appoint(
    nation: &mut NationEconomy,
    ministry: Ministry,
    politician_id: &str,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica può nominare o sostituire i ministri."
                .into(),
        );
    }
    if ministry == Ministry::HeadOfGovernment {
        return Err(
            "Il Capo del Governo non può essere sostituito tramite un normale rimpasto ministeriale: cambia solo attraverso le elezioni politiche."
                .into(),
        );
    }
    ensure_roster(nation);
    let Some(candidate) = nation
        .politicians
        .iter()
        .find(|person| person.id == politician_id)
        .cloned()
    else {
        return Err("Candidato non trovato nell’elenco politico nazionale.".into());
    };
    if candidate.ministry == Some(Ministry::HeadOfGovernment) {
        return Err(format!(
            "{} è il Capo del Governo e non può essere spostato in un altro dicastero.",
            candidate.full_name()
        ));
    }
    if candidate.ministry == Some(ministry) {
        return Err(format!(
            "{} guida già il dicastero {}.",
            candidate.full_name(),
            ministry.label()
        ));
    }
    let incumbent = nation
        .politicians
        .iter()
        .find(|person| person.ministry == Some(ministry))
        .cloned();
    let incumbent_party = incumbent.as_ref().and_then(|person| {
        nation
            .parties
            .iter()
            .find(|party| party.id == person.party_id)
            .cloned()
    });
    let dismissing_loyal = incumbent.as_ref().is_some_and(|person| {
        incumbent_party
            .as_ref()
            .is_some_and(|party| party.in_coalition && person.loyalty >= 65.0 && !person.in_scandal)
    });
    let cost = if dismissing_loyal { 10.0 } else { 6.0 };
    if nation.political_capital < cost {
        return Err(format!(
            "Capitale Politico insufficiente per la nomina: servono {} punti (disponibili: {}).",
            currency_text(cost),
            floor_text(nation.political_capital)
        ));
    }
    let candidate_party_row = nation
        .parties
        .iter()
        .find(|party| party.id == candidate.party_id)
        .cloned();
    let bipartisan = candidate_party_row
        .as_ref()
        .is_some_and(|party| !party.in_coalition);
    let coalition_partner = candidate_party_row
        .as_ref()
        .is_some_and(|party| party.in_coalition && !party.is_player_party);
    let incumbent_id = incumbent.as_ref().map(|person| person.id.clone());
    let incumbent_party_id = incumbent.as_ref().map(|person| person.party_id.clone());
    let candidate_party_id = candidate.party_id.clone();
    let reserve_title = incumbent
        .as_ref()
        .map(|person| build_reserve_role_title(person, &nation.parties));
    let candidate_role_title = build_ministry_role_title(ministry, &nation.leader_title);
    for person in &mut nation.politicians {
        if incumbent_id.as_deref() == Some(person.id.as_str()) {
            person.ministry = None;
            if let Some(title) = &reserve_title {
                person.role_title = title.clone();
            }
            let drop = if person.in_scandal { 6.0 } else { 16.0 };
            person.loyalty = js_round(clamp(person.loyalty - drop, 5.0, 100.0));
            person.in_scandal = false;
            person.scandal_headline = None;
            continue;
        }
        if person.id == politician_id {
            person.ministry = Some(ministry);
            person.role_title = candidate_role_title.clone();
            person.tenure_days = 0;
            person.loyalty = js_round(clamp(person.loyalty + 14.0, 15.0, 100.0));
            continue;
        }
        if person.ministry.is_some() && person.ministry != Some(Ministry::HeadOfGovernment) {
            if dismissing_loyal && incumbent_party_id.as_deref() == Some(person.party_id.as_str()) {
                person.loyalty = js_round(clamp(person.loyalty - 6.0, 5.0, 100.0));
            } else if coalition_partner && person.party_id == candidate_party_id {
                person.loyalty = js_round(clamp(person.loyalty + 4.0, 5.0, 100.0));
            } else if bipartisan && person.party_id != "independent" {
                person.loyalty = js_round(clamp(person.loyalty - 3.0, 5.0, 100.0));
            }
        }
    }
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    let stability = if dismissing_loyal {
        -2.0
    } else if bipartisan {
        -1.0
    } else {
        1.0
    };
    nation.stability_pct = round2(clamp(nation.stability_pct + stability, 0.0, 100.0));
    if bipartisan {
        nation.shift_all_groups(0.0, &[(SocialGroupId::MiddleClass, 1.5)]);
    }
    let label = ministry.label();
    let body = if let Some(incumbent) = &incumbent {
        format!(
            "{} subentra a {} alla guida del dicastero {label}.{}",
            candidate.full_name(),
            incumbent.full_name(),
            if bipartisan {
                " L’apertura trasversale sorprende il Parlamento."
            } else {
                ""
            }
        )
    } else {
        format!(
            "{} giura come nuovo titolare del dicastero {label}, colmando la vacanza nell’esecutivo.",
            candidate.full_name()
        )
    };
    let draft = NewsDraft {
        day,
        category: "politics",
        severity: "info",
        title: format!(
            "Rimpasto a {}: {} nominato a {}",
            nation.capital,
            candidate.full_name(),
            ministry.short_label()
        ),
        body,
        nation_iso: nation.iso_num.clone(),
    };
    apply_modifiers(nation);
    Ok((
        format!(
            "{} nominato a {label} (-{} CP).",
            candidate.full_name(),
            currency_text(cost)
        ),
        vec![draft],
    ))
}

pub fn dismiss(
    nation: &mut NationEconomy,
    ministry: Ministry,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err("Sei all’opposizione: non puoi revocare i ministri dell’esecutivo.".into());
    }
    if ministry == Ministry::HeadOfGovernment {
        return Err(
            "Non puoi revocare il Capo del Governo: la guida dell’esecutivo cambia solo con le elezioni."
                .into(),
        );
    }
    ensure_roster(nation);
    let Some(index) = nation
        .politicians
        .iter()
        .position(|person| person.ministry == Some(ministry))
    else {
        return Err(format!("Il dicastero {} è già vacante.", ministry.label()));
    };
    let incumbent = nation.politicians[index].clone();
    let coalition = nation
        .parties
        .iter()
        .any(|party| party.id == incumbent.party_id && party.in_coalition);
    let cost = if incumbent.in_scandal {
        2.0
    } else if coalition && incumbent.loyalty >= 65.0 {
        6.0
    } else {
        4.0
    };
    if nation.political_capital < cost {
        return Err(format!(
            "Capitale Politico insufficiente per la revoca: servono {} punti.",
            currency_text(cost)
        ));
    }
    let reserve_title = build_reserve_role_title(&incumbent, &nation.parties);
    let person = &mut nation.politicians[index];
    person.ministry = None;
    person.role_title = reserve_title;
    person.loyalty = js_round(clamp(person.loyalty - 15.0, 5.0, 100.0));
    person.in_scandal = false;
    person.scandal_headline = None;
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    let stability = if incumbent.in_scandal { 1.5 } else { -1.5 };
    nation.stability_pct = round2(clamp(nation.stability_pct + stability, 0.0, 100.0));
    let draft = NewsDraft {
        day,
        category: "politics",
        severity: "warning",
        title: format!(
            "{} lascia il dicastero {}",
            incumbent.full_name(),
            ministry.short_label()
        ),
        body: format!(
            "Il Governo di {} revoca la delega a {}. Il ministero resta momentaneamente vacante in attesa di una nuova nomina.",
            nation.capital,
            ministry.label()
        ),
        nation_iso: nation.iso_num.clone(),
    };
    apply_modifiers(nation);
    Ok((
        format!(
            "{} revocato da {} (-{} CP).",
            incumbent.full_name(),
            ministry.label(),
            currency_text(cost)
        ),
        vec![draft],
    ))
}

pub fn recruit_technocrat(
    nation: &mut NationEconomy,
    preferred_ministry: Option<Ministry>,
    government: bool,
    day: u32,
) -> Result<RecruitOutcome, String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo può reclutare tecnici indipendenti.".into(),
        );
    }
    let cost = 12.0;
    if nation.political_capital < cost {
        return Err(format!(
            "Capitale Politico insufficiente per reclutare un tecnico: servono {} punti (disponibili: {}).",
            currency_text(cost),
            floor_text(nation.political_capital)
        ));
    }
    ensure_roster(nation);
    let roster = nation.politicians.clone();
    let mut used_names: std::collections::HashSet<String> =
        roster.iter().map(Politician::full_name).collect();
    let assignable = preferred_ministry.filter(|ministry| *ministry != Ministry::HeadOfGovernment);
    let target_vacant = assignable.is_some_and(|ministry| {
        !roster
            .iter()
            .any(|person| person.ministry == Some(ministry))
    });
    let direct_ministry = if target_vacant { assignable } else { None };
    let tech_count = roster
        .iter()
        .filter(|person| {
            person
                .id
                .starts_with(&format!("pol_{}_recruited_", nation.iso_num))
        })
        .count();
    let new_id = format!(
        "pol_{}_recruited_{}_{}",
        nation.iso_num,
        day,
        tech_count + 1
    );
    let specialty = assignable.unwrap_or(Ministry::Economy);
    let mut politician = crate::politicians::generate_procedural_politician(GenerateOptions {
        id: new_id,
        iso_num: &nation.iso_num,
        nation_name: &nation.name,
        capital: &nation.capital,
        continent: &nation.continent,
        leader_title: &nation.leader_title,
        ministry: direct_ministry,
        party: None,
        is_major: nation.is_major,
        used_names: &mut used_names,
        salt: 900 + day * 13 + roster.len() as u32 * 41,
        force_technocrat: true,
        preferred_ministry_for_bio: Some(specialty),
    });
    politician.traits = technocrat_traits(Some(specialty)).to_vec();
    politician.competence = clamp(politician.competence, 76.0, 92.0);
    politician.integrity = clamp(politician.integrity, 78.0, 94.0);
    politician.tenure_days = 0;
    let full_name = politician.full_name();
    nation.politicians.push(politician.clone());
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    let (title, body, message) = if let Some(ministry) = direct_ministry {
        (
            format!(
                "Nomina tecnica a {}: {} a {}",
                nation.capital,
                full_name,
                ministry.short_label()
            ),
            format!(
                "Il Governo affida il dicastero vacante {} al tecnico indipendente {full_name} (Competenza {}/100).",
                ministry.label(),
                currency_text(politician.competence)
            ),
            format!(
                "Reclutato e nominato {full_name} a {} (Comp. {}, -{} CP).",
                ministry.label(),
                currency_text(politician.competence),
                currency_text(cost)
            ),
        )
    } else {
        (
            format!(
                "Nuovo profilo tecnico indipendente reclutato da {}",
                nation.capital
            ),
            format!(
                "{full_name} (Competenza {}/100, Integrità {}/100) entra nella riserva tecnica del Governo ed è pronto per un incarico ministeriale.",
                currency_text(politician.competence),
                currency_text(politician.integrity)
            ),
            format!(
                "Reclutato il tecnico indipendente {full_name} (Comp. {}, -{} CP).",
                currency_text(politician.competence),
                currency_text(cost)
            ),
        )
    };
    let draft = NewsDraft {
        day,
        category: "politics",
        severity: "info",
        title,
        body,
        nation_iso: nation.iso_num.clone(),
    };
    apply_modifiers(nation);
    Ok(RecruitOutcome {
        message,
        news: vec![draft],
        politician,
    })
}

/// Issue #9: Intelligence report constants (Government panel action).
pub const INTEL_REPORT_KEY: &str = "intel_report";
pub const INTEL_REPORT_COST_CP: f64 = 8.0;
pub const INTEL_REPORT_COOLDOWN_DAYS: u32 = 45;

/// Issue #9: Request a foreign intelligence briefing directly from the Government panel,
/// backed by the native Intelligence ministry (`Ministry::Intelligence`, `TraitId::Spymaster`)
/// and `IntelState` data (stability, war status, sanctions, bloc, dossier level).
pub fn intelligence_report(
    nations: &mut [NationEconomy],
    intel: &IntelState,
    wars: &ActiveWars,
    target_iso: &str,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo può richiedere un Rapporto Intelligence.".into(),
        );
    }
    let player_iso_val = crate::economy::player_iso();
    if target_iso == player_iso_val {
        return Err("Seleziona una nazione estera per il Rapporto Intelligence.".into());
    }
    let Some(player_idx) = nations.iter().position(|n| n.iso_num == player_iso_val) else {
        return Err("Nazione giocatore assente.".into());
    };
    let Some(target) = nations.iter().find(|n| n.iso_num == target_iso).cloned() else {
        return Err("Nazione bersaglio non trovata.".into());
    };
    if let Some(last_day) = nations[player_idx]
        .last_cabinet_action_day
        .get(INTEL_REPORT_KEY)
        .copied()
    {
        let elapsed = day.saturating_sub(last_day);
        if elapsed < INTEL_REPORT_COOLDOWN_DAYS {
            let remaining = INTEL_REPORT_COOLDOWN_DAYS - elapsed;
            return Err(format!(
                "Rapporto Intelligence in ricarica: disponibile tra {remaining} giorni."
            ));
        }
    }
    if nations[player_idx].political_capital < INTEL_REPORT_COST_CP {
        return Err(format!(
            "Capitale Politico insufficiente: servono {} punti (disponibili: {}).",
            currency_text(INTEL_REPORT_COST_CP),
            floor_text(nations[player_idx].political_capital)
        ));
    }

    ensure_roster(&mut nations[player_idx]);
    nations[player_idx]
        .last_cabinet_action_day
        .insert(INTEL_REPORT_KEY.to_string(), day);
    nations[player_idx].political_capital = round2(clamp(
        nations[player_idx].political_capital - INTEL_REPORT_COST_CP,
        0.0,
        100.0,
    ));

    let minister = nations[player_idx]
        .politicians
        .iter()
        .find(|p| p.ministry == Some(Ministry::Intelligence));
    let (minister_name, minister_comp, has_spymaster) = match minister {
        Some(m) => (
            m.full_name(),
            m.competence,
            m.traits.contains(&TraitId::Spymaster),
        ),
        None => ("Dicastero vacante".to_string(), 0.0, false),
    };
    let quality_score = minister_comp + if has_spymaster { 15.0 } else { 0.0 };

    let at_war = wars.involves(target_iso).is_some();
    let sanctioned_by_us = intel.sanctions_against(player_iso_val, target_iso);
    let sanctions_on_us = intel.sanctions_against(target_iso, player_iso_val);
    let sanctions_label = match (sanctioned_by_us, sanctions_on_us) {
        (true, true) => "Sanzioni bilaterali attive",
        (true, false) => "Sotto nostre sanzioni",
        (false, true) => "Ci sanziona",
        (false, false) => "Nessuna sanzione bilaterale",
    };
    let bloc_label = target
        .bloc
        .map(crate::blocs::BlocId::label)
        .unwrap_or("Non allineato");
    let dossier_lvl = intel
        .agency(player_iso_val)
        .map_or(0.0, |agency| agency.dossier(target_iso));
    let war_label = if at_war { "In guerra" } else { "In pace" };

    let (tier_label, body) = if quality_score >= 82.0 {
        let energy_pct = (target.energy_reserve_ratio * 100.0).round();
        let vulnerability = if target.energy_reserve_ratio < 0.96 {
            "rete elettrica in deficit critico"
        } else if target.debt_to_gdp_pct > 120.0 {
            "elevata esposizione del debito sovrano"
        } else if target.unrest_pct > 45.0 {
            "forti tensioni interne"
        } else {
            "assetto interno complessivamente solido"
        };
        (
            "Approfondito",
            format!(
                "[Rapporto Approfondito · {minister_name}] {}: Stabilità {:.0}%, {}, {}, Blocco {}, Dossier {:.0}/100. Crescita PIL {:+.1}%, Debito/PIL {:.0}%, Rete elettrica {:.0}%, Forza militare {:.0}. Valutazione: {vulnerability}.",
                target.name,
                target.stability_pct,
                war_label,
                sanctions_label,
                bloc_label,
                dossier_lvl,
                target.gdp_growth_pct,
                target.debt_to_gdp_pct,
                energy_pct,
                target.military_strength
            ),
        )
    } else if quality_score >= 58.0 {
        (
            "Standard",
            format!(
                "[Rapporto Standard · {minister_name}] {}: Stabilità {:.0}%, {}, {}, Blocco {}, Dossier {:.0}/100. Relazioni bilaterali {:+.0}.",
                target.name,
                target.stability_pct,
                war_label,
                sanctions_label,
                bloc_label,
                dossier_lvl,
                intel.relation(player_iso_val, target_iso)
            ),
        )
    } else {
        let stab_band = if target.stability_pct >= 65.0 {
            "Alta"
        } else if target.stability_pct >= 40.0 {
            "Media"
        } else {
            "Critica"
        };
        (
            "Sommario",
            format!(
                "[Rapporto Sommario · {minister_name}] {}: Stabilità stimata {stab_band}, {}, {}, Blocco {}, Dossier {:.0}/100. Capacità analitica limitata: valuta un ministro Intelligence più competente o con tratto Maestro d’Intelligence.",
                target.name, war_label, sanctions_label, bloc_label, dossier_lvl
            ),
        )
    };

    let news = NewsDraft {
        day,
        category: "intelligence",
        severity: "info",
        title: format!("Rapporto Intelligence ({tier_label}) su {}", target.name),
        body: body.clone(),
        nation_iso: target_iso.to_string(),
    };
    Ok((body, vec![news]))
}

/// Ministers under this integrity resent the anti-corruption audit.
const AUDIT_SUSPECT_INTEGRITY: f64 = 72.0;
/// The first minister under this integrity is exposed by the audit.
const AUDIT_SCANDAL_INTEGRITY: f64 = 55.0;
/// Under this approval, or with an open scandal, the public address backfires.
const ADDRESS_MIN_APPROVAL: f64 = 45.0;

/// What a directive changes if issued now. The Government panel describes it and
/// `execute_cabinet_directive` applies it, so summary and effect cannot differ (#59).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DirectiveEffects {
    stability: f64,
    unrest: f64,
    cohesion: f64,
    infrastructure: f64,
    recovery_b: f64,
    /// Same shift for every social group, so also for the overall approval.
    approval: f64,
    groups: &'static [(SocialGroupId, f64)],
    plant_days: u32,
    integrity: f64,
    loyalty: f64,
    /// Loyalty of the ministers under `AUDIT_SUSPECT_INTEGRITY`, when it differs.
    suspect_loyalty: Option<f64>,
    suspects: usize,
    /// Id and name of the minister whose scandal the audit brings out.
    exposed: Option<(String, String)>,
    /// Gains and costs as short texts, ready for the player.
    pub gains: Vec<String>,
    pub costs: Vec<String>,
}

/// Effects of `directive` in the current state of the nation.
pub fn directive_effects(
    nation: &NationEconomy,
    directive: CabinetDirectiveId,
) -> DirectiveEffects {
    let ministers = || nation.politicians.iter().filter(|p| p.ministry.is_some());
    let mut effects = match directive {
        CabinetDirectiveId::CabinetCouncil => DirectiveEffects {
            stability: 4.0,
            unrest: -2.5,
            cohesion: 6.0,
            loyalty: 10.0,
            // Issue #36 trade-off: closed-door cabinet bargaining irritates middle class & youth.
            groups: &[
                (SocialGroupId::MiddleClass, -2.0),
                (SocialGroupId::Youth, -2.0),
            ],
            ..Default::default()
        },
        CabinetDirectiveId::FastTrackEnergy => DirectiveEffects {
            infrastructure: 1.5,
            plant_days: 35,
            // Issue #36 trade-off: environmental/local fast-track overrides spark protests.
            unrest: 2.0,
            groups: &[
                (SocialGroupId::Greens, -5.5),
                (SocialGroupId::Farmers, -3.0),
            ],
            ..Default::default()
        },
        // Issue #36 trade-off: ministers with low integrity resent the audit and may trigger an internal scandal.
        CabinetDirectiveId::AntiCorruptionAudit => DirectiveEffects {
            stability: 3.0,
            unrest: -1.5,
            recovery_b: round2(clamp(nation.gdp_b * 0.0011, 1.5, 10.0)),
            integrity: 8.0,
            loyalty: 2.0,
            suspect_loyalty: Some(-6.0),
            suspects: ministers()
                .filter(|p| p.integrity < AUDIT_SUSPECT_INTEGRITY)
                .count(),
            exposed: ministers()
                .find(|p| {
                    p.integrity < AUDIT_SCANDAL_INTEGRITY
                        && p.ministry != Some(Ministry::HeadOfGovernment)
                        && !p.in_scandal
                })
                .map(|p| (p.id.clone(), p.full_name())),
            ..Default::default()
        },
        // Issue #36 trade-off: addressing the nation with low approval or an open scandal backfires.
        CabinetDirectiveId::PublicAddress if address_backfires(nation).is_some() => {
            DirectiveEffects {
                approval: -2.5,
                stability: -1.5,
                unrest: 3.0,
                ..Default::default()
            }
        }
        CabinetDirectiveId::PublicAddress => {
            let charisma = head_of_government(&nation.politicians).map_or(62.0, |pm| pm.charisma);
            DirectiveEffects {
                approval: round2(clamp(2.0 + ((charisma - 40.0) / 60.0) * 4.0, 1.5, 6.2)),
                stability: 2.0,
                unrest: -round2(clamp(2.5 + (charisma / 100.0) * 3.5, 2.5, 6.0)),
                ..Default::default()
            }
        }
    };
    // Indices stop at 0 and 100: count only the part that really moves.
    let room = |now: f64, delta: f64| round2(clamp(now + delta, 0.0, 100.0) - now);
    effects.stability = room(nation.stability_pct, effects.stability);
    effects.unrest = room(nation.unrest_pct, effects.unrest);
    effects.cohesion = room(nation.coalition_cohesion, effects.cohesion);
    effects.infrastructure = room(nation.infrastructure_quality, effects.infrastructure);
    describe_effects(&mut effects, nation, directive, ministers().count());
    effects
}

/// Why the public address would backfire now, if it would.
fn address_backfires(nation: &NationEconomy) -> Option<String> {
    if nation
        .politicians
        .iter()
        .any(|p| p.ministry.is_some() && p.in_scandal)
    {
        Some("scandalo aperto nel Governo".into())
    } else if nation.approval_pct < ADDRESS_MIN_APPROVAL {
        Some(format!(
            "consenso al {:.1}%, sotto il {ADDRESS_MIN_APPROVAL:.0}%",
            nation.approval_pct
        ))
    } else {
        None
    }
}

fn describe_effects(
    effects: &mut DirectiveEffects,
    nation: &NationEconomy,
    directive: CabinetDirectiveId,
    ministers: usize,
) {
    let mut gains = Vec::new();
    let mut costs = Vec::new();
    // Rising unrest is the only index where more is worse.
    for (delta, label, good) in [
        (effects.approval, "% Consenso", effects.approval > 0.0),
        (effects.stability, " Stabilità", effects.stability > 0.0),
        (effects.unrest, " Tensioni", effects.unrest < 0.0),
        (effects.cohesion, " Coesione", effects.cohesion > 0.0),
        (
            effects.infrastructure,
            " Qualità Infrastrutture",
            effects.infrastructure > 0.0,
        ),
    ] {
        if delta != 0.0 {
            let side = if good { &mut gains } else { &mut costs };
            side.push(format!("{delta:+}{label}"));
        }
    }
    for (group, delta) in effects.groups {
        costs.push(format!(
            "{delta:+} {}",
            crate::economy::social_group_meta(*group).name
        ));
    }
    if effects.recovery_b > 0.0 {
        gains.push(format!(
            "+{} di recupero fiscale",
            format_billions(effects.recovery_b)
        ));
    }
    if effects.integrity > 0.0 {
        gains.push(format!("{:+} Integrità ai ministri", effects.integrity));
    }
    match effects.suspect_loyalty {
        None if effects.loyalty > 0.0 => {
            gains.push(format!("{:+} Lealtà a tutti i ministri", effects.loyalty));
        }
        Some(suspect_loyalty) => {
            let limit = format!("integrità sotto {AUDIT_SUSPECT_INTEGRITY:.0}");
            if ministers > effects.suspects {
                gains.push(format!("{:+} Lealtà agli altri ministri", effects.loyalty));
            }
            if effects.suspects > 0 {
                costs.push(format!(
                    "{suspect_loyalty:+} Lealtà ai ministri con {limit} (ora {})",
                    effects.suspects
                ));
            } else {
                costs.push(format!(
                    "nessun ministro ha {limit}: nessun attrito interno"
                ));
            }
            if let Some((_, name)) = &effects.exposed {
                costs.push(format!(
                    "scandalo interno su {name}, che ha integrità sotto {AUDIT_SCANDAL_INTEGRITY:.0}"
                ));
            }
        }
        None => {}
    }
    if effects.plant_days > 0 {
        match nation.building_plants() {
            0 => costs.push("nessun cantiere energetico da accelerare".into()),
            plants => gains.push(format!(
                "fino a -{} giorni su {plants} {}",
                effects.plant_days,
                if plants == 1 {
                    "cantiere energetico"
                } else {
                    "cantieri energetici"
                }
            )),
        }
    }
    if directive == CabinetDirectiveId::PublicAddress {
        costs.push(match address_backfires(nation) {
            Some(reason) => format!("effetto boomerang certo: {reason}"),
            None => format!(
                "con consenso sotto il {ADDRESS_MIN_APPROVAL:.0}% o uno scandalo aperto il discorso si ritorcerebbe contro il Governo"
            ),
        });
    }
    effects.gains = gains;
    effects.costs = costs;
}

fn apply_directive_effects(nation: &mut NationEconomy, effects: &DirectiveEffects) {
    nation.stability_pct = round2(nation.stability_pct + effects.stability);
    nation.unrest_pct = round2(nation.unrest_pct + effects.unrest);
    nation.coalition_cohesion = round2(nation.coalition_cohesion + effects.cohesion);
    nation.infrastructure_quality = round2(nation.infrastructure_quality + effects.infrastructure);
    nation.move_treasury(effects.recovery_b);
    if !effects.groups.is_empty() {
        nation.shift_groups(effects.groups);
    }
    if effects.approval != 0.0 {
        nation.shift_all_groups(effects.approval, &[]);
    }
    if effects.plant_days > 0 {
        nation.accelerate_plants(effects.plant_days);
    }
    for person in &mut nation.politicians {
        if person.ministry.is_none() {
            continue;
        }
        let loyalty = effects
            .suspect_loyalty
            .filter(|_| person.integrity < AUDIT_SUSPECT_INTEGRITY)
            .unwrap_or(effects.loyalty);
        if loyalty != 0.0 {
            person.loyalty = js_round(clamp(person.loyalty + loyalty, 5.0, 100.0));
        }
        if effects.integrity != 0.0 {
            person.integrity = js_round(clamp(person.integrity + effects.integrity, 1.0, 100.0));
        }
        if effects
            .exposed
            .as_ref()
            .is_some_and(|(id, _)| *id == person.id)
        {
            person.in_scandal = true;
            person.scandal_headline = Some(
                "Irregolarità sugli appalti emerse durante l'Audit Anti-Corruzione interno".into(),
            );
        }
    }
}

pub fn execute_cabinet_directive(
    nation: &mut NationEconomy,
    directive: CabinetDirectiveId,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err("Sei all’opposizione: solo il Governo può emanare direttive esecutive.".into());
    }
    let meta = directive.meta();
    if let Some(last_day) = nation.last_cabinet_action_day.get(directive.key()).copied() {
        let elapsed = day.saturating_sub(last_day);
        if elapsed < meta.cooldown_days {
            let remaining = meta.cooldown_days - elapsed;
            return Err(format!(
                "Direttiva \"{}\" in ricarica: disponibile tra {remaining} giorni.",
                meta.title
            ));
        }
    }
    if nation.political_capital < meta.political_cost {
        return Err(format!(
            "Capitale Politico insufficiente: servono {} punti (disponibili: {}).",
            currency_text(meta.political_cost),
            floor_text(nation.political_capital)
        ));
    }
    if meta.treasury_cost_b > 0.0 && nation.treasury_b - meta.treasury_cost_b < -30.0 {
        return Err(format!(
            "Cassa pubblica insufficiente per finanziare \"{}\" (-{}).",
            meta.title,
            format_billions(meta.treasury_cost_b)
        ));
    }
    ensure_roster(nation);
    nation
        .last_cabinet_action_day
        .insert(directive.key().to_string(), day);
    nation.political_capital = round2(clamp(
        nation.political_capital - meta.political_cost,
        0.0,
        100.0,
    ));
    nation.treasury_b = round2(nation.treasury_b - meta.treasury_cost_b);

    let effects = directive_effects(nation, directive);
    let backfires = address_backfires(nation).is_some();
    apply_directive_effects(nation, &effects);
    let gains = effects.gains.join(", ");
    let costs = effects.costs.join(", ");

    let mut news_category = "politics";
    let mut news_severity = "info";
    let mut extra_news: Vec<NewsDraft> = Vec::new();
    let news_title;
    let news_body;
    let result_message;
    match directive {
        CabinetDirectiveId::CabinetCouncil => {
            let pm_name = head_of_government(&nation.politicians)
                .map(Politician::full_name)
                .unwrap_or_else(|| "Il Capo del Governo".into());
            news_title = format!(
                "Consiglio dei Ministri straordinario a {}: patto di legislatura rilanciato",
                nation.capital
            );
            news_body = format!(
                "{pm_name} ricompatta i ministri ({gains}), ma l'opinione pubblica critica il vertice a porte chiuse ({costs})."
            );
            result_message =
                format!("Consiglio dei Ministri completato: {gains} (compromesso: {costs}).");
        }
        CabinetDirectiveId::FastTrackEnergy => {
            news_category = "energy";
            news_title = format!("Decreto Energia Fast-Track approvato a {}", nation.capital);
            news_body = format!(
                "Autorizzazioni accelerate per rete e cantieri energetici ({gains}), ma le deroghe ambientali scatenano proteste locali ({costs})."
            );
            result_message = format!("Decreto Energia attuato: {gains} (compromesso: {costs}).");
        }
        CabinetDirectiveId::AntiCorruptionAudit => {
            news_category = "economy";
            news_title = format!(
                "Audit Anti-Corruzione: recuperati {} per il bilancio pubblico",
                format_billions(effects.recovery_b)
            );
            news_body = format!(
                "Controlli su appalti e riscossione in {}: {gains}. Conseguenze interne: {costs}.",
                nation.name
            );
            if let Some((_, name)) = &effects.exposed {
                extra_news.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!("Scandalo scoperto dall'Audit: coinvolto {name}"),
                    body: format!(
                        "L'ispezione anti-corruzione ha portato alla luce irregolarità nel dicastero di {name}: gestisci lo scandalo nella scheda Governo."
                    ),
                    nation_iso: nation.iso_num.clone(),
                });
            }
            result_message = format!("Audit completato: {gains} (compromesso: {costs}).");
        }
        CabinetDirectiveId::PublicAddress => {
            let speaker = head_of_government(&nation.politicians)
                .map(Politician::full_name)
                .unwrap_or_else(|| nation.leader_title.clone());
            if backfires {
                news_severity = "warning";
                news_title =
                    format!("Discorso alla Nazione di {speaker} contestato: effetto boomerang");
                news_body = format!(
                    "L'appello televisivo da {} non convince il Paese ({costs}).",
                    nation.capital
                );
                result_message = format!("Discorso alla Nazione fallito: {costs}.");
            } else {
                news_title = format!("Discorso alla Nazione di {speaker}: consenso in crescita");
                news_body = format!(
                    "L’intervento televisivo da {} convince l’opinione pubblica ({gains}).",
                    nation.capital
                );
                result_message = format!("Discorso alla Nazione riuscito: {gains}.");
            }
        }
    }
    apply_modifiers(nation);
    let mut all_news = vec![NewsDraft {
        day,
        category: news_category,
        severity: news_severity,
        title: news_title,
        body: news_body,
        nation_iso: nation.iso_num.clone(),
    }];
    all_news.extend(extra_news);
    Ok((result_message, all_news))
}

pub fn resolve_minister_scandal(
    nation: &mut NationEconomy,
    politician_id: &str,
    choice: ScandalChoice,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica gestisce gli scandali ministeriali."
                .into(),
        );
    }
    ensure_roster(nation);
    let Some(target) = nation
        .politicians
        .iter()
        .find(|person| person.id == politician_id)
        .cloned()
    else {
        return Err("Nessuno scandalo attivo trovato per questo esponente.".into());
    };
    if !target.in_scandal {
        return Err("Nessuno scandalo attivo trovato per questo esponente.".into());
    }
    let full_name = target.full_name();
    match choice {
        ScandalChoice::Dismiss => {
            if target.ministry == Some(Ministry::HeadOfGovernment) {
                return Err(
                    "Il Capo del Governo non può essere rimosso con un decreto ministeriale: avvia un’inchiesta istituzionale o difendi la linea politica."
                        .into(),
                );
            }
            let cost = 5.0;
            if nation.political_capital < cost {
                return Err("Capitale Politico insufficiente (servono 5 punti).".into());
            }
            let former_ministry = target.ministry.map(Ministry::label).unwrap_or("Governo");
            let reserve_title = build_reserve_role_title(&target, &nation.parties);
            for person in &mut nation.politicians {
                if person.id == target.id {
                    person.ministry = None;
                    person.role_title = reserve_title.clone();
                    person.loyalty = js_round(clamp(person.loyalty - 20.0, 5.0, 100.0));
                    person.in_scandal = false;
                    person.scandal_headline = None;
                }
            }
            nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
            nation.stability_pct = round2(clamp(nation.stability_pct + 2.0, 0.0, 100.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct - 2.0, 0.0, 100.0));
            nation.shift_all_groups(-2.0, &[]);
            let draft = NewsDraft {
                day,
                category: "politics",
                severity: "warning",
                title: format!(
                    "Scandalo chiuso con le dimissioni: {full_name} lascia {former_ministry}"
                ),
                body: "Il Governo rimuove il ministro travolto dalle polemiche per tutelare la stabilità istituzionale (+2 Stabilità). Il dicastero è ora vacante.".into(),
                nation_iso: nation.iso_num.clone(),
            };
            apply_modifiers(nation);
            Ok((
                format!(
                    "{full_name} rimosso dall’incarico: scandalo chiuso (+2 Stabilità, -2 Consenso, -5 CP)."
                ),
                vec![draft],
            ))
        }
        ScandalChoice::Defend => {
            let cost = 10.0;
            if nation.political_capital < cost {
                return Err(
                    "Capitale Politico insufficiente per fare quadrato (servono 10 punti).".into(),
                );
            }
            for person in &mut nation.politicians {
                if person.id == target.id {
                    person.loyalty = js_round(clamp(person.loyalty + 12.0, 5.0, 100.0));
                    person.integrity = js_round(clamp(person.integrity - 10.0, 15.0, 100.0));
                    person.in_scandal = false;
                    person.scandal_headline = None;
                }
            }
            nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
            nation.stability_pct = round2(clamp(nation.stability_pct - 3.0, 0.0, 100.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 3.0, 0.0, 100.0));
            nation.shift_all_groups(-5.0, &[]);
            let draft = NewsDraft {
                day,
                category: "politics",
                severity: "warning",
                title: format!(
                    "Il Governo fa quadrato su {full_name}: opposizione all’attacco"
                ),
                body: "La maggioranza respinge le richieste di dimissioni e blinda il ministro (+12 Lealtà), ma la scelta costa caro in consenso (-5%) e stabilità (-3).".into(),
                nation_iso: nation.iso_num.clone(),
            };
            apply_modifiers(nation);
            Ok((
                format!(
                    "Hai difeso {full_name}: resta in carica (+12 Lealtà), ma -5% Consenso e -3 Stabilità (-10 CP)."
                ),
                vec![draft],
            ))
        }
        ScandalChoice::Inquiry => {
            let cost = 8.0;
            let treasury_cost_b = 1.5;
            if nation.political_capital < cost {
                return Err(
                    "Capitale Politico insufficiente per la commissione d’inchiesta (servono 8 punti)."
                        .into(),
                );
            }
            if nation.treasury_b - treasury_cost_b < -30.0 {
                return Err(format!(
                    "Fondi in cassa insufficienti per l’audit istituzionale (-{}).",
                    format_billions(treasury_cost_b)
                ));
            }
            for person in &mut nation.politicians {
                if person.id == target.id {
                    person.loyalty = js_round(clamp(person.loyalty - 14.0, 5.0, 100.0));
                    person.integrity = js_round(clamp(person.integrity + 3.0, 1.0, 100.0));
                    person.in_scandal = false;
                    person.scandal_headline = None;
                } else if person.ministry.is_some() {
                    person.integrity = js_round(clamp(person.integrity + 2.0, 1.0, 100.0));
                }
            }
            nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
            nation.treasury_b = round2(nation.treasury_b - treasury_cost_b);
            nation.stability_pct = round2(clamp(nation.stability_pct + 3.0, 0.0, 100.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct - 2.0, 0.0, 100.0));
            let draft = NewsDraft {
                day,
                category: "politics",
                severity: "info",
                title: format!("Inchiesta istituzionale chiude il caso {full_name}"),
                body: format!(
                    "L’audit indipendente ordinato da {} impone nuove regole di trasparenza (+3 Stabilità, +2 Integrità al Gabinetto), ridimensionando le polemiche.",
                    nation.capital
                ),
                nation_iso: nation.iso_num.clone(),
            };
            apply_modifiers(nation);
            Ok((
                "Inchiesta istituzionale conclusa: scandalo chiuso, +3 Stabilità, +2 Integrità al Governo (-8 CP, -$1.5B).".into(),
                vec![draft],
            ))
        }
    }
}

/// Web-compatible entry point: resolves both nations by ISO (target must exist)
/// and dispatches to the mutation core with symmetric relation updates.
#[allow(clippy::too_many_arguments)]
pub fn send_ministerial_mission_iso(
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    wars: &ActiveWars,
    target_iso: &str,
    mission: MissionMinistry,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    let Some(player_index) = nations
        .iter()
        .position(|nation| nation.iso_num == crate::economy::player_iso())
    else {
        return Err("Nazione di destinazione non trovata.".into());
    };
    let Some(target_index) = nations
        .iter()
        .position(|nation| nation.iso_num == target_iso)
    else {
        return Err("Nazione di destinazione non trovata.".into());
    };
    let mut player = nations[player_index].clone();
    let mut target = nations[target_index].clone();
    let result = send_ministerial_mission(
        &mut player,
        &mut target,
        intel,
        wars,
        mission,
        government,
        day,
    );
    if result.is_ok() {
        nations[player_index] = player;
        if target_index != player_index {
            nations[target_index] = target;
        }
    }
    result
}

#[allow(clippy::too_many_arguments)]
pub fn send_ministerial_mission(
    player: &mut NationEconomy,
    target: &mut NationEconomy,
    intel: &mut IntelState,
    wars: &ActiveWars,
    mission: MissionMinistry,
    government: bool,
    day: u32,
) -> Result<(String, Vec<NewsDraft>), String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo può inviare missioni ministeriali ufficiali all’estero."
                .into(),
        );
    }
    if target.iso_num == player.iso_num {
        return Err(
            "Non puoi inviare una missione ministeriale estera nella tua stessa nazione.".into(),
        );
    }
    if target.is_annexed() {
        return Err(format!(
            "{} è un territorio annesso e non ha un governo da incontrare.",
            target.name
        ));
    }
    if wars.at_war(&player.iso_num, &target.iso_num) {
        return Err(format!(
            "Impossibile inviare una delegazione ministeriale a {}: sei in guerra con {}.",
            target.capital, target.name
        ));
    }
    ensure_roster(player);
    ensure_roster(target);
    let ministry = mission.ministry();
    let Some(my_minister) = player
        .politicians
        .iter()
        .find(|person| person.ministry == Some(ministry))
        .cloned()
    else {
        return Err(format!(
            "Il dicastero {} è vacante: nomina prima un ministro prima di inviare una missione a {}.",
            ministry.label(),
            target.capital
        ));
    };
    let cooldown_key = format!("mission_{}", ministry.key());
    let cooldown_days = 45u32;
    if let Some(last_day) = player.last_cabinet_action_day.get(&cooldown_key).copied() {
        let elapsed = day.saturating_sub(last_day);
        if elapsed < cooldown_days {
            let remaining = cooldown_days - elapsed;
            return Err(format!(
                "La delegazione di {} è rientrata da poco: nuova missione disponibile tra {remaining} giorni.",
                ministry.short_label()
            ));
        }
    }
    let cp_cost = 6.0;
    if player.political_capital < cp_cost {
        return Err(
            "Capitale Politico insufficiente per la missione diplomatica (servono 6 punti).".into(),
        );
    }
    let target_roster = target.politicians.clone();
    let counterpart = target_roster
        .iter()
        .find(|person| person.ministry == Some(ministry))
        .or_else(|| {
            target_roster
                .iter()
                .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
        })
        .or_else(|| target_roster.first())
        .cloned();
    let my_score = (my_minister.competence * 0.6 + my_minister.charisma * 0.4) / 100.0;
    let cp_score = counterpart
        .as_ref()
        .map(|person| (person.competence * 0.6 + person.charisma * 0.4) / 100.0)
        .unwrap_or(0.65);
    let mut trait_bonus = 0.0;
    let has = |trait_id| my_minister.traits.contains(&trait_id);
    match mission {
        MissionMinistry::Foreign if has(TraitId::DiplomaticEnvoy) => trait_bonus = 0.14,
        MissionMinistry::Economy
            if has(TraitId::PragmaticIndustrialist) || has(TraitId::FiscalHawk) =>
        {
            trait_bonus = 0.12;
        }
        MissionMinistry::Energy
            if has(TraitId::EnergyTechnocrat) || has(TraitId::GreenVisionary) =>
        {
            trait_bonus = 0.14;
        }
        MissionMinistry::Defense if has(TraitId::DefenseArchitect) => trait_bonus = 0.14,
        _ => {}
    }
    let synergy = clamp(0.65 * my_score + 0.35 * cp_score + trait_bonus, 0.35, 1.0);
    let current_rel = intel.relation(&player.iso_num, &target.iso_num);
    let shared_alliance = player.shares_alliance(target);
    let is_sanctioned = intel.sanctions_against(&player.iso_num, &target.iso_num)
        || intel.sanctions_against(&target.iso_num, &player.iso_num);
    let player_iso = player.iso_num.clone();
    let target_iso = target.iso_num.clone();
    let player_capital = player.capital.clone();
    let target_capital = target.capital.clone();
    let player_name = player.name.clone();
    let target_name = target.name.clone();
    let my_name = my_minister.full_name();
    let cp_name = counterpart
        .as_ref()
        .map(Politician::full_name)
        .unwrap_or_else(|| format!("l’omologo di {target_name}"));
    player.political_capital = round2(clamp(player.political_capital - cp_cost, 0.0, 100.0));
    player.last_cabinet_action_day.insert(cooldown_key, day);
    for person in &mut player.politicians {
        if person.id == my_minister.id {
            person.loyalty = js_round(clamp(person.loyalty + 3.0, 5.0, 100.0));
        }
    }

    let news_category;
    let rel_gain;
    let news_title;
    let news_body;
    let result_message;
    match mission {
        MissionMinistry::Foreign => {
            rel_gain = js_round(clamp(8.0 + synergy * 7.0, 8.0, 15.0));
            if current_rel + rel_gain > 10.0 {
                player.stability_pct = round2(clamp(player.stability_pct + 1.0, 0.0, 100.0));
            }
            news_category = "diplomacy";
            news_title = format!(
                "Vertice Esteri {player_capital}–{target_capital}: intesa tra {my_name} e {cp_name}"
            );
            news_body = format!(
                "Colloquio bilaterale di alto livello tra {my_name} ({player_name}) e {cp_name} ({target_name}): rafforzato il dialogo politico e la cooperazione internazionale (+{} relazioni).",
                currency_text(rel_gain)
            );
            result_message = format!(
                "Missione Esteri riuscita con {target_name}: {my_name} e {cp_name} firmano un memorandum d’intesa (+{} relazioni).",
                currency_text(rel_gain)
            );
        }
        MissionMinistry::Economy => {
            rel_gain = js_round(clamp(5.0 + synergy * 4.0, 5.0, 9.0));
            let dividend = round2(clamp(
                1.5 + (player.gdp_b / 2200.0) * 1.6 * synergy
                    + if target.gdp_b > 1500.0 { 0.45 } else { 0.0 },
                1.5,
                4.0,
            ));
            player.move_treasury(dividend);
            player.shift_all_groups(0.0, &[(SocialGroupId::Business, 1.5)]);
            news_category = "economy";
            news_title = format!(
                "Missione economica a {target_capital}: {my_name} e {cp_name} firmano commesse per {}",
                format_billions(dividend)
            );
            news_body = format!(
                "I titolari dell’Economia di {player_capital} e {target_capital} sbloccano nuovi contratti industriali ed export bilaterali (+{} in cassa, +{} relazioni).",
                format_billions(dividend),
                currency_text(rel_gain)
            );
            result_message = format!(
                "Missione Economia completata: {my_name} e {cp_name} sbloccano +{} di dividendo export (+{} relazioni).",
                format_billions(dividend),
                currency_text(rel_gain)
            );
        }
        MissionMinistry::Energy => {
            rel_gain = js_round(clamp(5.0 + synergy * 4.0, 5.0, 9.0));
            let has_surplus = target.has_energy_surplus();
            let energy_detail;
            if has_surplus && !is_sanctioned {
                let price_relief = round1(clamp(3.0 + synergy * 3.0, 3.0, 6.0));
                player.add_energy_effect(
                    "Missione Energia",
                    0.0,
                    -price_relief,
                    ENERGY_MISSION_DAYS,
                );
                player.infrastructure_quality =
                    round2(clamp(player.infrastructure_quality + 0.8, 0.0, 100.0));
                if current_rel + rel_gain >= 15.0
                    && !player
                        .energy_partner_isos()
                        .iter()
                        .any(|iso| iso == &target_iso)
                {
                    player.add_energy_partner(&target_iso);
                    if !target
                        .energy_partner_isos()
                        .iter()
                        .any(|iso| iso == &player_iso)
                    {
                        target.add_energy_partner(&player_iso);
                    }
                    energy_detail = format!(
                        " Avviato partenariato energetico diretto e alleggerimento prezzi elettrici (-{price_relief} pt per {ENERGY_MISSION_DAYS} giorni)."
                    );
                } else {
                    energy_detail = format!(
                        " Contratti spot di fornitura e interconnessioni riducono le tensioni elettriche (-{price_relief} pt per {ENERGY_MISSION_DAYS} giorni)."
                    );
                }
            } else {
                player.infrastructure_quality =
                    round2(clamp(player.infrastructure_quality + 0.8, 0.0, 100.0));
                player.shift_all_groups(
                    0.0,
                    &[(SocialGroupId::Greens, 1.5), (SocialGroupId::Business, 1.0)],
                );
                energy_detail = " Firmato protocollo congiunto su reti intelligenti e tecnologie rinnovabili (+0.8 Infrastrutture).".into();
            }
            news_category = "energy";
            news_title = format!(
                "Dossier Energia {player_capital}–{target_capital}: accordo tra {my_name} e {cp_name}"
            );
            news_body = format!(
                "I ministri dell’Energia {my_name} ({player_name}) e {cp_name} ({target_name}) consolidano la sicurezza energetica bilaterale (+{} relazioni).{energy_detail}",
                currency_text(rel_gain)
            );
            result_message = format!(
                "Missione Energia riuscita a {target_capital}: +{} relazioni.{energy_detail}",
                currency_text(rel_gain)
            );
        }
        MissionMinistry::Defense => {
            let friendly = shared_alliance || current_rel >= 10.0;
            rel_gain = if friendly {
                js_round(clamp(5.0 + synergy * 5.0, 5.0, 10.0))
            } else {
                js_round(clamp(4.0 + synergy * 2.0, 4.0, 6.0))
            };
            let mil_gain = if friendly && !is_sanctioned { 1.5 } else { 0.6 };
            player.military_strength =
                round2(clamp(player.military_strength + mil_gain, 0.0, 100.0));
            news_category = "diplomacy";
            if friendly {
                news_title = format!(
                    "Esercitazioni congiunte {player_name}–{target_name}: intesa tra {my_name} e {cp_name}"
                );
                news_body = format!(
                    "I ministri della Difesa di {player_capital} e {target_capital} varano manovre congiunte e cooperazione industriale militare (+{mil_gain} Forza Militare, +{} relazioni).",
                    currency_text(rel_gain)
                );
                result_message = format!(
                    "Missione Difesa con {target_name}: esercitazioni congiunte approvate da {my_name} e {cp_name} (+{} relazioni, +{mil_gain} Forza Militare).",
                    currency_text(rel_gain)
                );
            } else {
                news_title = format!(
                    "Colloqui Difesa {player_capital}–{target_capital} tra {my_name} e {cp_name}"
                );
                news_body = format!(
                    "Aperto un canale tecnico tra gli stati maggiori di {player_name} e {target_name} per prevenire incidenti strategici (+{} relazioni, +{mil_gain} Prontezza).",
                    currency_text(rel_gain)
                );
                result_message = format!(
                    "Missione Difesa con {target_name}: canale di de-escalation aperto da {my_name} e {cp_name} (+{} relazioni).",
                    currency_text(rel_gain)
                );
            }
        }
    }
    let next_rel = js_round(clamp(current_rel + rel_gain, -100.0, 100.0));
    intel.set_relation_pair(&player.iso_num, &target.iso_num, next_rel);
    apply_modifiers(player);
    let draft = NewsDraft {
        day,
        category: news_category,
        severity: "info",
        title: news_title,
        body: news_body,
        nation_iso: target.iso_num.clone(),
    };
    Ok((result_message, vec![draft]))
}

pub fn settle_month(
    nation: &mut NationEconomy,
    day: u32,
    is_player: bool,
    player_government: bool,
) -> Vec<NewsDraft> {
    ensure_roster(nation);
    let mut news_items = Vec::new();
    if nation.politicians.is_empty() {
        return news_items;
    }
    // Called on the last day of the month; a game starts on day 0, 1 January.
    let month_days = u32::from(crate::game::GameClock { day }.date_parts().2).min(day);
    let (center_econ, center_social, center_green, coalition_ids) =
        coalition_center(&nation.parties);
    let approval_drift = clamp((nation.approval_pct - 48.0) * 0.055, -2.5, 2.0);
    let mut has_active_scandal = false;
    let parties = nation.parties.clone();
    let capital = nation.capital.clone();
    let iso_num = nation.iso_num.clone();
    let is_major = nation.is_major;
    let unrest_pct = nation.unrest_pct;
    for person in &mut nation.politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        if person.in_scandal {
            has_active_scandal = true;
        }
        let de = person.econ_axis - center_econ;
        let ds = person.social_axis - center_social;
        let dg = person.green_axis - center_green;
        let distance = (de * de + ds * ds + dg * dg).sqrt();
        let mut loyalty_delta = approval_drift;
        if ministry == Ministry::HeadOfGovernment {
            loyalty_delta = approval_drift * 0.35 + 0.5;
        } else {
            if distance < 0.45 {
                loyalty_delta += 0.6;
            } else if distance > 0.95 {
                loyalty_delta -= 1.3;
            }
            if person.party_id != "independent"
                && !coalition_ids.iter().any(|id| id == &person.party_id)
            {
                loyalty_delta -= 1.6;
            }
            if person.in_scandal {
                loyalty_delta -= 3.0;
            }
            if unrest_pct > 55.0 {
                loyalty_delta -= 0.8;
            }
        }
        let next_loyalty = js_round(clamp(person.loyalty + loyalty_delta, 5.0, 100.0));
        let next_tenure = person.tenure_days + month_days;
        if ministry != Ministry::HeadOfGovernment && next_loyalty < 18.0 && person.ambition > 78.0 {
            if is_player || is_major {
                let full_name = person.full_name();
                news_items.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!(
                        "Dimissioni clamorose a {capital}: {full_name} lascia {}",
                        ministry.short_label()
                    ),
                    body: format!(
                        "In aperto dissenso con la linea dell’esecutivo, {full_name} rimette il mandato al dicastero {}. Il ministero resta vacante.",
                        ministry.label()
                    ),
                    nation_iso: iso_num.clone(),
                });
            }
            person.ministry = None;
            person.role_title = build_reserve_role_title(person, &parties);
            person.loyalty = next_loyalty;
            person.tenure_days = next_tenure;
            person.in_scandal = false;
            person.scandal_headline = None;
        } else {
            person.loyalty = next_loyalty;
            person.tenure_days = next_tenure;
        }
    }
    if is_player && player_government && !has_active_scandal {
        let risk = modifiers(&nation.politicians).scandal_risk_reduction;
        for person in &mut nation.politicians {
            let Some(ministry) = person.ministry else {
                continue;
            };
            if ministry == Ministry::HeadOfGovernment {
                continue;
            }
            let controversial = person.traits.contains(&TraitId::ControversialFigure);
            let low_integrity = person.integrity < 55.0;
            if !controversial && !low_integrity {
                continue;
            }
            let mut chance = 0.045;
            if low_integrity {
                chance += (55.0 - person.integrity) * 0.0028;
            }
            if controversial {
                chance += 0.045;
            }
            chance *= clamp(1.0 - risk, 0.35, 1.45);
            chance = clamp(chance, 0.015, 0.16);
            let roll = deterministic_unit(&format!("scandal:{}:{}:{}", iso_num, day, person.id));
            if roll < chance {
                let pool = scandal_headlines(ministry);
                let headline = pool[hash_string(&format!("{iso_num}:{day}:{}:hl", person.id))
                    as usize
                    % pool.len()]
                .to_string();
                let full_name = person.full_name();
                person.in_scandal = true;
                person.scandal_headline = Some(headline.clone());
                news_items.push(NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!(
                        "Bufera sul Governo: caso {full_name} ({})",
                        ministry.short_label()
                    ),
                    body: format!(
                        "{headline}. Puoi intervenire nel pannello Governo per revocare il ministro, difenderlo o aprire un’inchiesta istituzionale."
                    ),
                    nation_iso: iso_num.clone(),
                });
                break;
            }
        }
    }
    apply_modifiers(nation);
    news_items
}

fn coalition_center(parties: &[Party]) -> (f64, f64, f64, Vec<String>) {
    let mut seats_sum = 0.0;
    let mut econ = 0.0;
    let mut social = 0.0;
    let mut green = 0.0;
    let mut coalition_ids = Vec::new();
    for party in parties {
        if !party.in_coalition {
            continue;
        }
        coalition_ids.push(party.id.clone());
        let weight = f64::from(party.seats.max(1));
        seats_sum += weight;
        econ += party.econ_axis * weight;
        social += party.social_axis * weight;
        green += party.green_axis * weight;
    }
    if seats_sum == 0.0 {
        (0.0, 0.0, 0.0, coalition_ids)
    } else {
        (
            econ / seats_sum,
            social / seats_sum,
            green / seats_sum,
            coalition_ids,
        )
    }
}

fn leader_score(person: &Politician) -> f64 {
    person.ambition * 0.4 + person.charisma * 0.35 + person.competence * 0.25
}

pub fn candidate_score_for_ministry(person: &Politician, ministry: Ministry) -> f64 {
    let mut score = person.competence * 0.7 + person.integrity * 0.2 + person.loyalty * 0.1;
    let has = |trait_id| person.traits.contains(&trait_id);
    match ministry {
        Ministry::Economy if has(TraitId::FiscalHawk) || has(TraitId::PragmaticIndustrialist) => {
            score += 18.0;
        }
        Ministry::Foreign if has(TraitId::DiplomaticEnvoy) => score += 18.0,
        Ministry::Defense if has(TraitId::DefenseArchitect) => score += 18.0,
        Ministry::Energy if has(TraitId::EnergyTechnocrat) || has(TraitId::GreenVisionary) => {
            score += 18.0;
        }
        Ministry::Health if has(TraitId::WelfareChampion) => score += 18.0,
        Ministry::Justice if has(TraitId::ReformistJurist) => score += 18.0,
        Ministry::Intelligence if has(TraitId::Spymaster) => score += 20.0,
        Ministry::Interior if has(TraitId::IronChancellor) || has(TraitId::PopulistTribune) => {
            score += 14.0;
        }
        _ => {}
    }
    score
}

pub fn realign(nation: &mut NationEconomy) {
    ensure_roster(nation);
    let parties_snapshot = nation.parties.clone();
    let mut coalition: Vec<Party> = parties_snapshot
        .iter()
        .filter(|party| party.in_coalition)
        .cloned()
        .collect();
    coalition.sort_by_key(|party| std::cmp::Reverse(party.seats));
    let lead = coalition
        .first()
        .cloned()
        .or_else(|| parties_snapshot.first().cloned());
    let coalition_ids: Vec<String> = coalition.iter().map(|party| party.id.clone()).collect();
    let leader_title = nation.leader_title.clone();
    let next_election_day = nation.next_election_day;
    let iso_num = nation.iso_num.clone();
    let nation_name = nation.name.clone();
    let capital = nation.capital.clone();
    let continent = nation.continent.clone();
    let is_major = nation.is_major;
    let mut used_names: std::collections::HashSet<String> = nation
        .politicians
        .iter()
        .map(Politician::full_name)
        .collect();
    let current_pm = nation
        .politicians
        .iter()
        .position(|person| person.ministry == Some(Ministry::HeadOfGovernment));
    let mut new_pm = None;
    if let (Some(index), Some(lead)) = (current_pm, lead.as_ref()) {
        if nation.politicians[index].party_id == lead.id {
            new_pm = Some(index);
            nation.politicians[index].loyalty = nation.politicians[index].loyalty.max(88.0);
            nation.politicians[index].in_scandal = false;
            nation.politicians[index].scandal_headline = None;
        }
    }
    if new_pm.is_none() {
        if let Some(lead) = lead.as_ref() {
            let mut candidates: Vec<usize> = nation
                .politicians
                .iter()
                .enumerate()
                .filter(|(_, person)| person.party_id == lead.id)
                .map(|(index, _)| index)
                .collect();
            candidates.sort_by(|left, right| {
                leader_score(&nation.politicians[*right])
                    .partial_cmp(&leader_score(&nation.politicians[*left]))
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            if let Some(index) = candidates.first().copied() {
                new_pm = Some(index);
            } else {
                let generated =
                    crate::politicians::generate_procedural_politician(GenerateOptions {
                        id: format!(
                            "pol_{}_elec_pm_{}_{}",
                            iso_num,
                            lead.id,
                            nation.politicians.len()
                        ),
                        iso_num: &iso_num,
                        nation_name: &nation_name,
                        capital: &capital,
                        continent: &continent,
                        leader_title: &leader_title,
                        ministry: Some(Ministry::HeadOfGovernment),
                        party: Some(lead),
                        is_major,
                        used_names: &mut used_names,
                        salt: 1200 + next_election_day + nation.politicians.len() as u32 * 19,
                        force_technocrat: false,
                        preferred_ministry_for_bio: None,
                    });
                nation.politicians.push(generated);
                new_pm = Some(nation.politicians.len() - 1);
            }
            if let Some(index) = current_pm {
                if Some(index) != new_pm {
                    let reserve_title =
                        build_reserve_role_title(&nation.politicians[index], &parties_snapshot);
                    nation.politicians[index].ministry = None;
                    nation.politicians[index].role_title = reserve_title;
                    nation.politicians[index].tenure_days = 0;
                    nation.politicians[index].in_scandal = false;
                    nation.politicians[index].scandal_headline = None;
                }
            }
            if let Some(index) = new_pm {
                nation.politicians[index].ministry = Some(Ministry::HeadOfGovernment);
                nation.politicians[index].role_title =
                    build_ministry_role_title_string(Ministry::HeadOfGovernment, &leader_title);
                nation.politicians[index].tenure_days = 0;
                nation.politicians[index].loyalty = nation.politicians[index].loyalty.max(90.0);
                nation.politicians[index].in_scandal = false;
                nation.politicians[index].scandal_headline = None;
            }
        }
    }
    let mut filled = Vec::new();
    if new_pm.is_some() {
        filled.push(Ministry::HeadOfGovernment);
    }
    for person in &mut nation.politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        if ministry == Ministry::HeadOfGovernment {
            continue;
        }
        let eligible = person.party_id == "independent"
            || coalition_ids.iter().any(|id| id == &person.party_id);
        if !eligible || filled.contains(&ministry) {
            person.ministry = None;
            person.role_title = build_reserve_role_title(person, &parties_snapshot);
            person.in_scandal = false;
            person.scandal_headline = None;
        } else {
            filled.push(ministry);
            person.loyalty = js_round(clamp(person.loyalty + 6.0, 50.0, 96.0));
        }
    }
    for (index, ministry) in MINISTRY_ORDER.iter().copied().enumerate() {
        if filled.contains(&ministry) {
            continue;
        }
        let mut candidates: Vec<usize> = nation
            .politicians
            .iter()
            .enumerate()
            .filter(|(_, person)| {
                person.ministry.is_none()
                    && (person.party_id == "independent"
                        || coalition_ids.iter().any(|id| id == &person.party_id))
            })
            .map(|(slot, _)| slot)
            .collect();
        candidates.sort_by(|left, right| {
            candidate_score_for_ministry(&nation.politicians[*right], ministry)
                .partial_cmp(&candidate_score_for_ministry(
                    &nation.politicians[*left],
                    ministry,
                ))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(slot) = candidates.first().copied() {
            nation.politicians[slot].ministry = Some(ministry);
            nation.politicians[slot].role_title =
                build_ministry_role_title_string(ministry, &leader_title);
            nation.politicians[slot].tenure_days = 0;
            nation.politicians[slot].loyalty = js_round(clamp(
                nation.politicians[slot].loyalty.max(74.0) + 6.0,
                60.0,
                95.0,
            ));
            nation.politicians[slot].in_scandal = false;
            nation.politicians[slot].scandal_headline = None;
            filled.push(ministry);
        } else {
            let party = if ministry == Ministry::Intelligence {
                None
            } else if !coalition.is_empty() {
                Some(&coalition[index % coalition.len()])
            } else {
                lead.as_ref()
            };
            let generated = crate::politicians::generate_procedural_politician(GenerateOptions {
                id: format!(
                    "pol_{}_elec_{}_{}_{}",
                    iso_num,
                    ministry.key(),
                    next_election_day,
                    nation.politicians.len()
                ),
                iso_num: &iso_num,
                nation_name: &nation_name,
                capital: &capital,
                continent: &continent,
                leader_title: &leader_title,
                ministry: Some(ministry),
                party,
                is_major,
                used_names: &mut used_names,
                salt: 1500 + index as u32 * 37 + next_election_day,
                force_technocrat: party.is_none(),
                preferred_ministry_for_bio: None,
            });
            let mut fresh = generated;
            fresh.tenure_days = 0;
            nation.politicians.push(fresh);
            filled.push(ministry);
        }
    }
    for person in &mut nation.politicians {
        if person.ministry.is_none()
            && !person.role_title.contains("Segretaria")
            && !person.role_title.contains("Presidente")
        {
            person.role_title = build_reserve_role_title(person, &parties_snapshot);
        }
    }
    apply_modifiers(nation);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{build_player_plant, economy_for, world_isos, ClimateState, GlobalMarket};
    use crate::war::ActiveWars;

    fn sample_italy() -> NationEconomy {
        economy_for("380").expect("italy")
    }

    fn mark_scandal(nation: &mut NationEconomy, id: &str, headline: &str) {
        for person in &mut nation.politicians {
            if person.id == id {
                person.in_scandal = true;
                person.scandal_headline = Some(headline.to_string());
            }
        }
    }

    #[test]
    fn initializes_full_cabinets_and_flagship_italy_identities() {
        let mut count = 0;
        for iso in world_isos() {
            let economy = economy_for(iso).expect(iso);
            assert!(economy.politicians.len() >= 13, "{iso}");
            let map = cabinet_map(&economy.politicians);
            for ministry in MINISTRY_ORDER {
                assert!(
                    map[ministry_index(ministry)].is_some(),
                    "{iso} missing {:?}",
                    ministry
                );
            }
            let head = head_of_government(&economy.politicians).expect("head");
            assert_eq!(head.ministry, Some(Ministry::HeadOfGovernment));
            assert!(!head.first_name.is_empty());
            assert!(!head.portrait.is_empty());
            count += 1;
        }
        assert_eq!(count, 173);
        let italy = sample_italy();
        let map = cabinet_map(&italy.politicians);
        assert_eq!(map[0].unwrap().portrait_key.as_deref(), Some("it_premier"));
        assert_eq!(map[0].unwrap().full_name(), "Chiara Bellini");
        assert_eq!(map[1].unwrap().portrait_key.as_deref(), Some("it_economy"));
        assert_eq!(map[1].unwrap().full_name(), "Lorenzo Conti");
        assert_eq!(map[2].unwrap().portrait_key.as_deref(), Some("it_foreign"));
        assert_eq!(map[3].unwrap().portrait_key.as_deref(), Some("it_defense"));
        assert_eq!(map[8].unwrap().portrait_key.as_deref(), Some("it_intel"));
        assert!(italy
            .politicians
            .iter()
            .any(|person| person.portrait_key.as_deref() == Some("it_opposition")));
        for (iso, expected_name, expected_key) in [
            ("840", "Arthur Halden", "us_president"),
            ("276", "Friedrich Weber", "de_chancellor"),
            ("250", "Julien Moreau", "fr_president"),
            ("826", "Graham Mercer", "uk_pm"),
            ("643", "Viktor Volkov", "ru_president"),
            ("156", "Chen Wei", "cn_president"),
        ] {
            let economy = economy_for(iso).expect(iso);
            assert!(economy.politicians.len() >= 15);
            let head = head_of_government(&economy.politicians).expect("global head");
            assert_eq!(head.full_name(), expected_name, "{iso}");
            assert_eq!(head.portrait_key.as_deref(), Some(expected_key), "{iso}");
            assert!(!head.bio.is_empty() && !head.portrait.is_empty(), "{iso}");
        }
    }

    #[test]
    fn appoints_dismisses_and_recruits_with_gates() {
        let mut italy = sample_italy();
        let reserve_id = italy
            .politicians
            .iter()
            .find(|person| person.ministry.is_none())
            .expect("reserve")
            .id
            .clone();
        let blocked = appoint(
            &mut italy,
            Ministry::HeadOfGovernment,
            &reserve_id,
            true,
            10,
        );
        assert!(blocked.is_err());
        let before = compute_modifiers(&italy);
        let (msg, news) = dismiss(&mut italy, Ministry::Economy, true, 10).unwrap();
        assert!(msg.contains("revocato"));
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].category, "politics");
        assert_eq!(news[0].severity, "warning");
        assert!(news[0].title.contains("lascia il dicastero"));
        assert!(cabinet_map(&italy.politicians)[1].is_none());
        let after = compute_modifiers(&italy);
        assert_eq!(after.filled_ministries, before.filled_ministries - 1);
        assert_eq!(after.active_scandals, 0);
        let outcome = recruit_technocrat(&mut italy, Some(Ministry::Economy), true, 10).unwrap();
        assert_eq!(outcome.politician.party_id, "independent");
        assert!(outcome.politician.competence >= 75.0);
        assert!(outcome.politician.first_name.len() > 1);
        assert_eq!(outcome.news[0].category, "politics");
        assert_eq!(outcome.news[0].severity, "info");
        assert_eq!(
            cabinet_map(&italy.politicians)[ministry_index(Ministry::Economy)]
                .unwrap()
                .id,
            outcome.politician.id
        );
        let (msg, news) = appoint(&mut italy, Ministry::Energy, &reserve_id, true, 12).unwrap();
        assert!(msg.contains("nominato"));
        assert_eq!(news[0].severity, "info");
        assert_eq!(
            cabinet_map(&italy.politicians)[ministry_index(Ministry::Energy)]
                .unwrap()
                .id,
            reserve_id
        );
        assert!(dismiss(&mut italy, Ministry::Energy, false, 12).is_err());
        assert!(recruit_technocrat(&mut italy, Some(Ministry::Energy), false, 12).is_err());
    }

    #[test]
    fn directives_follow_web_costs_cooldowns_and_effects() {
        let italy = sample_italy();
        let market = GlobalMarket::default();
        let wars = ActiveWars::default();
        let diplomacy = crate::diplomacy::DiplomacyState::default();
        let mut nations = vec![italy.clone()];
        build_player_plant(
            &mut nations,
            &market,
            &wars,
            &diplomacy,
            0,
            "solar",
            true,
            None,
        )
        .expect("solar");
        let mut italy = nations.remove(0);
        let before = italy.plant_build_days();
        assert!(before.contains(&90));
        let (msg, news) =
            execute_cabinet_directive(&mut italy, CabinetDirectiveId::FastTrackEnergy, true, 5)
                .unwrap();
        assert!(msg.contains("-35 giorni su 1 cantiere"), "{msg}");
        assert_eq!(news[0].category, "energy");
        assert!(italy.plant_build_days().contains(&55));
        assert!(execute_cabinet_directive(
            &mut italy,
            CabinetDirectiveId::FastTrackEnergy,
            true,
            5
        )
        .is_err());
        assert!(execute_cabinet_directive(
            &mut italy,
            CabinetDirectiveId::FastTrackEnergy,
            true,
            95
        )
        .is_ok());
        let italy = sample_italy();
        let mut audited = italy.clone();
        let economy_integrity_before = cabinet_map(&italy.politicians)
            [ministry_index(Ministry::Economy)]
        .unwrap()
        .integrity;
        let treasury_before = audited.treasury_b;
        let (_, audit_news) = execute_cabinet_directive(
            &mut audited,
            CabinetDirectiveId::AntiCorruptionAudit,
            true,
            0,
        )
        .unwrap();
        assert_eq!(audit_news[0].category, "economy");
        let recovery = round2(clamp(italy.gdp_b * 0.0011, 1.5, 10.0));
        assert_eq!(audited.treasury_b, round2(treasury_before + recovery - 0.5));
        let minister = audited
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Economy))
            .unwrap();
        assert_eq!(
            minister.integrity,
            js_round(clamp(economy_integrity_before + 8.0, 1.0, 100.0))
        );
        let mut council = italy.clone();
        execute_cabinet_directive(&mut council, CabinetDirectiveId::CabinetCouncil, true, 0)
            .unwrap();
        assert_eq!(
            council.stability_pct,
            round2(clamp(italy.stability_pct + 4.0, 0.0, 100.0))
        );
        assert_eq!(
            council.unrest_pct,
            round2(clamp(italy.unrest_pct - 2.5, 0.0, 100.0))
        );
        let pm = council
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
            .unwrap();
        assert_eq!(pm.loyalty, 100.0);
        let mut address = italy.clone();
        let pm_charisma = head_of_government(&italy.politicians).unwrap().charisma;
        let (_, address_news) =
            execute_cabinet_directive(&mut address, CabinetDirectiveId::PublicAddress, true, 0)
                .unwrap();
        assert_eq!(address_news[0].category, "politics");
        let boost = round2(clamp(2.0 + ((pm_charisma - 40.0) / 60.0) * 4.0, 1.5, 6.2));
        let drop = round2(clamp(2.5 + (pm_charisma / 100.0) * 3.5, 2.5, 6.0));
        assert_eq!(
            address.stability_pct,
            round2(clamp(italy.stability_pct + 2.0, 0.0, 100.0))
        );
        assert_eq!(
            address.unrest_pct,
            round2(clamp(italy.unrest_pct - drop, 0.0, 100.0))
        );
        let mut expected = italy.clone();
        expected.shift_all_groups(boost, &[]);
        assert_eq!(address.approval_pct, expected.approval_pct);
        assert!(execute_cabinet_directive(
            &mut italy.clone(),
            CabinetDirectiveId::PublicAddress,
            false,
            0
        )
        .is_err());
    }

    #[test]
    fn issue36_every_cabinet_directive_enforces_real_tradeoffs() {
        // 1. CabinetCouncil hurts middle class & youth while boosting stability/cohesion.
        let base = sample_italy();
        let mut council = base.clone();
        let mc_before = council
            .social_groups
            .iter()
            .find(|g| g.id == SocialGroupId::MiddleClass)
            .unwrap()
            .approval;
        execute_cabinet_directive(&mut council, CabinetDirectiveId::CabinetCouncil, true, 0)
            .unwrap();
        let mc_after = council
            .social_groups
            .iter()
            .find(|g| g.id == SocialGroupId::MiddleClass)
            .unwrap()
            .approval;
        assert!(mc_after < mc_before - 1.5);
        assert!(council.coalition_cohesion > base.coalition_cohesion);

        // 2. FastTrackEnergy hurts Greens & Farmers and raises unrest.
        let mut fast = base.clone();
        let greens_before = fast
            .social_groups
            .iter()
            .find(|g| g.id == SocialGroupId::Greens)
            .unwrap()
            .approval;
        let unrest_before = fast.unrest_pct;
        execute_cabinet_directive(&mut fast, CabinetDirectiveId::FastTrackEnergy, true, 0).unwrap();
        let greens_after = fast
            .social_groups
            .iter()
            .find(|g| g.id == SocialGroupId::Greens)
            .unwrap()
            .approval;
        assert!(greens_after < greens_before - 4.0);
        assert!(fast.unrest_pct > unrest_before);

        // 3. AntiCorruptionAudit drops loyalty of low-integrity ministers and exposes <55 scandal.
        let mut audit = base.clone();
        if let Some(m) = audit
            .politicians
            .iter_mut()
            .find(|p| p.ministry == Some(Ministry::Interior))
        {
            m.integrity = 48.0;
            m.loyalty = 70.0;
            m.in_scandal = false;
        }
        let (_, audit_news) =
            execute_cabinet_directive(&mut audit, CabinetDirectiveId::AntiCorruptionAudit, true, 1)
                .unwrap();
        let interior = audit
            .politicians
            .iter()
            .find(|p| p.ministry == Some(Ministry::Interior))
            .unwrap();
        assert_eq!(interior.loyalty, 64.0);
        assert!(
            interior.in_scandal,
            "integrity < 55 must trigger audit scandal"
        );
        assert!(audit_news.len() >= 2);

        // 4. PublicAddress backfires when approval < 45% or scandal open.
        let mut backfire = base.clone();
        backfire.approval_pct = 38.0;
        let unrest_pre = backfire.unrest_pct;
        let (msg, bf_news) =
            execute_cabinet_directive(&mut backfire, CabinetDirectiveId::PublicAddress, true, 2)
                .unwrap();
        assert!(msg.contains("boomerang"));
        assert_eq!(bf_news[0].severity, "warning");
        assert!(backfire.unrest_pct > unrest_pre + 2.0);
    }

    /// Issues the directive and checks that the summary shown before it names
    /// every change that really happened, with the measured figure, and no other.
    fn assert_summary_matches_effect(
        before: &NationEconomy,
        directive: CabinetDirectiveId,
    ) -> (DirectiveEffects, NationEconomy) {
        let shown = directive_effects(before, directive);
        let mut after = before.clone();
        execute_cabinet_directive(&mut after, directive, true, 0).unwrap();
        let lines: Vec<&String> = shown.gains.iter().chain(&shown.costs).collect();
        for (label, old, new) in [
            (" Stabilità", before.stability_pct, after.stability_pct),
            (" Tensioni", before.unrest_pct, after.unrest_pct),
            (
                " Coesione",
                before.coalition_cohesion,
                after.coalition_cohesion,
            ),
            (
                " Qualità Infrastrutture",
                before.infrastructure_quality,
                after.infrastructure_quality,
            ),
        ] {
            let delta = round2(new - old);
            let line = lines.iter().find(|line| line.ends_with(label));
            if delta == 0.0 {
                assert_eq!(line, None, "{directive:?}{label}");
            } else {
                assert_eq!(**line.unwrap(), format!("{delta:+}{label}"));
            }
        }
        let shifts: Vec<f64> = before
            .social_groups
            .iter()
            .zip(&after.social_groups)
            .map(|(old, new)| round2(new.approval - old.approval))
            .collect();
        if directive == CabinetDirectiveId::PublicAddress {
            assert!(shifts.iter().all(|shift| *shift == shifts[0]));
            let line = format!("{:+}% Consenso", shifts[0]);
            assert!(lines.contains(&&line), "{line} in {lines:?}");
        } else {
            for (group, shift) in before.social_groups.iter().zip(&shifts) {
                let name = crate::economy::social_group_meta(group.id).name;
                let line = lines.iter().find(|line| line.ends_with(name));
                if *shift == 0.0 {
                    assert_eq!(line, None, "{directive:?} {name}");
                } else {
                    assert_eq!(**line.unwrap(), format!("{shift:+} {name}"));
                }
            }
        }
        let recovered =
            round2(after.treasury_b - before.treasury_b + directive.meta().treasury_cost_b);
        let line = lines.iter().find(|line| line.contains("recupero fiscale"));
        if recovered == 0.0 {
            assert_eq!(line, None);
        } else {
            assert!(line.unwrap().contains(&format_billions(recovered)));
        }
        (shown, after)
    }

    fn minister(nation: &mut NationEconomy, ministry: Ministry) -> &mut Politician {
        nation
            .politicians
            .iter_mut()
            .find(|person| person.ministry == Some(ministry))
            .unwrap()
    }

    #[test]
    fn issue59_council_and_energy_summaries_match_what_they_change() {
        let mut nation = sample_italy();
        for person in &mut nation.politicians {
            person.loyalty = 60.0;
        }
        for unrest in [0.0, 1.0, 40.0] {
            nation.unrest_pct = unrest;
            let (shown, after) =
                assert_summary_matches_effect(&nation, CabinetDirectiveId::CabinetCouncil);
            assert!(shown
                .gains
                .contains(&"+10 Lealtà a tutti i ministri".to_string()));
            for person in &after.politicians {
                let expected = if person.ministry.is_some() {
                    70.0
                } else {
                    60.0
                };
                assert_eq!(person.loyalty, expected);
            }
            let (shown, _) =
                assert_summary_matches_effect(&nation, CabinetDirectiveId::FastTrackEnergy);
            assert!(!shown.costs.is_empty());
        }
        // Without building sites the summary says there is nothing to speed up.
        assert_eq!(nation.building_plants(), 0);
        let shown = directive_effects(&nation, CabinetDirectiveId::FastTrackEnergy);
        assert!(shown
            .costs
            .iter()
            .any(|line| line.contains("nessun cantiere")));
    }

    #[test]
    fn issue59_audit_summary_follows_the_ministers_integrity() {
        let audit = CabinetDirectiveId::AntiCorruptionAudit;
        let mut clean = sample_italy();
        for person in &mut clean.politicians {
            person.integrity = 80.0;
            person.loyalty = 60.0;
        }
        let (shown, after) = assert_summary_matches_effect(&clean, audit);
        assert!(shown
            .costs
            .iter()
            .any(|line| line.contains("nessun attrito")));
        assert!(after
            .politicians
            .iter()
            .filter(|person| person.ministry.is_some())
            .all(|person| person.loyalty == 62.0 && person.integrity == 88.0));

        // Right on the threshold a minister is not a suspect, one point below is.
        let mut mixed = clean.clone();
        minister(&mut mixed, Ministry::Economy).integrity = 72.0;
        minister(&mut mixed, Ministry::Health).integrity = 71.0;
        // The head of government resents the audit but is never exposed by it.
        minister(&mut mixed, Ministry::HeadOfGovernment).integrity = 40.0;
        let (shown, mut after) = assert_summary_matches_effect(&mixed, audit);
        assert!(shown.costs.iter().any(|line| line.contains("(ora 2)")));
        assert!(!shown.costs.iter().any(|line| line.contains("scandalo")));
        assert_eq!(minister(&mut after, Ministry::Economy).loyalty, 62.0);
        assert_eq!(minister(&mut after, Ministry::Health).loyalty, 54.0);
        assert!(!after.politicians.iter().any(|person| person.in_scandal));

        // Only one of two corrupt ministers is exposed, and it is the one named.
        minister(&mut mixed, Ministry::Interior).integrity = 54.0;
        minister(&mut mixed, Ministry::Justice).integrity = 30.0;
        let (shown, after) = assert_summary_matches_effect(&mixed, audit);
        let exposed: Vec<String> = after
            .politicians
            .iter()
            .filter(|person| person.in_scandal)
            .map(Politician::full_name)
            .collect();
        assert_eq!(exposed.len(), 1);
        assert!(shown.costs.iter().any(|line| line.contains(&exposed[0])));
    }

    #[test]
    fn issue59_public_address_summary_warns_when_it_backfires() {
        let address = CabinetDirectiveId::PublicAddress;
        let mut nation = sample_italy();
        nation.unrest_pct = 30.0;
        nation.shift_all_groups(50.0 - nation.approval_pct, &[]);
        assert!(nation.approval_pct >= 45.0);
        let (shown, after) = assert_summary_matches_effect(&nation, address);
        assert!(after.approval_pct > nation.approval_pct);
        assert!(!shown.costs.iter().any(|line| line.contains("boomerang")));
        assert!(!shown.costs.is_empty());

        let mut scandal = nation.clone();
        minister(&mut scandal, Ministry::Health).in_scandal = true;
        let mut unpopular = nation.clone();
        unpopular.shift_all_groups(-8.0, &[]);
        for (case, reason) in [(scandal, "scandalo aperto"), (unpopular, "sotto il 45%")] {
            let (shown, after) = assert_summary_matches_effect(&case, address);
            assert!(after.approval_pct < case.approval_pct);
            assert!(shown.gains.is_empty());
            let warning = shown
                .costs
                .iter()
                .find(|line| line.contains("boomerang"))
                .unwrap();
            assert!(warning.contains(reason), "{warning}");
        }
    }

    #[test]
    fn resolves_minister_scandals_across_three_choices() {
        let base = sample_italy();
        let target = cabinet_map(&base.politicians)[ministry_index(Ministry::Interior)]
            .unwrap()
            .clone();
        let mut scandal = base.clone();
        mark_scandal(&mut scandal, &target.id, "Inchiesta sugli appalti");
        assert_eq!(compute_modifiers(&scandal).active_scandals, 1);

        let mut dismissed = scandal.clone();
        let (msg, news) =
            resolve_minister_scandal(&mut dismissed, &target.id, ScandalChoice::Dismiss, true, 20)
                .unwrap();
        assert!(msg.contains("rimosso"));
        assert_eq!(news[0].severity, "warning");
        assert_eq!(compute_modifiers(&dismissed).active_scandals, 0);
        assert!(cabinet_map(&dismissed.politicians)[ministry_index(Ministry::Interior)].is_none());
        assert_eq!(
            dismissed.political_capital,
            round2(clamp(base.political_capital - 5.0, 0.0, 100.0))
        );

        let mut defended = scandal.clone();
        let (_, news) =
            resolve_minister_scandal(&mut defended, &target.id, ScandalChoice::Defend, true, 20)
                .unwrap();
        assert_eq!(news[0].severity, "warning");
        assert_eq!(compute_modifiers(&defended).active_scandals, 0);
        assert_eq!(
            cabinet_map(&defended.politicians)[ministry_index(Ministry::Interior)]
                .unwrap()
                .id,
            target.id
        );
        let defended_target = defended
            .politicians
            .iter()
            .find(|person| person.id == target.id)
            .unwrap();
        assert_eq!(
            defended_target.loyalty,
            js_round(clamp(target.loyalty + 12.0, 5.0, 100.0))
        );
        assert_eq!(
            defended_target.integrity,
            js_round(clamp(target.integrity - 10.0, 15.0, 100.0))
        );

        let mut inquiry = scandal.clone();
        let (_, news) =
            resolve_minister_scandal(&mut inquiry, &target.id, ScandalChoice::Inquiry, true, 20)
                .unwrap();
        assert_eq!(news[0].severity, "info");
        assert_eq!(compute_modifiers(&inquiry).active_scandals, 0);
        assert_eq!(inquiry.treasury_b, round2(base.treasury_b - 1.5));
        assert!(resolve_minister_scandal(
            &mut inquiry,
            &target.id,
            ScandalChoice::Inquiry,
            true,
            20
        )
        .is_err());
        assert!(resolve_minister_scandal(
            &mut scandal.clone(),
            &target.id,
            ScandalChoice::Dismiss,
            false,
            20
        )
        .is_err());
    }

    #[test]
    fn monthly_scandal_trigger_chooses_headline_and_emits_news() {
        let mut italy = sample_italy();
        let justice_id = cabinet_map(&italy.politicians)[ministry_index(Ministry::Justice)]
            .unwrap()
            .id
            .clone();
        for person in &mut italy.politicians {
            if person.id == justice_id {
                person.integrity = 40.0;
                person.traits = vec![TraitId::ControversialFigure];
            }
        }
        let mut found = None;
        for day in (30..=360).step_by(30) {
            let news = settle_month(&mut italy, day, true, true);
            if let Some(person) = italy.politicians.iter().find(|person| person.in_scandal) {
                let headline = person.scandal_headline.clone().expect("headline");
                assert!(scandal_headlines(Ministry::Justice).contains(&headline.as_str()));
                assert_eq!(news.len(), 1);
                assert_eq!(news[0].category, "politics");
                assert_eq!(news[0].severity, "warning");
                assert!(news[0].title.starts_with("Bufera sul Governo: caso "));
                assert!(news[0].title.contains(&person.full_name()));
                assert!(news[0].body.contains(&headline));
                found = Some(day);
                break;
            }
        }
        assert!(found.is_some());
    }

    #[test]
    fn monthly_resignation_and_tenure_follow_web_rules() {
        let mut italy = sample_italy();
        let pm_tenure = head_of_government(&italy.politicians).unwrap().tenure_days;
        let health_id = cabinet_map(&italy.politicians)[ministry_index(Ministry::Health)]
            .unwrap()
            .id
            .clone();
        let health_tenure_before = cabinet_map(&italy.politicians)
            [ministry_index(Ministry::Health)]
        .unwrap()
        .tenure_days;
        for person in &mut italy.politicians {
            if person.id == health_id {
                person.loyalty = 16.0;
                person.ambition = 90.0;
            }
        }
        italy.approval_pct = 20.0;
        italy.unrest_pct = 10.0;
        let news = settle_month(&mut italy, 30, false, false);
        let health = italy
            .politicians
            .iter()
            .find(|person| person.id == health_id)
            .unwrap();
        assert_eq!(health.ministry, None);
        assert_eq!(health.tenure_days, health_tenure_before + 30);
        assert!(health.role_title.contains("Riserva"));
        assert_eq!(
            italy
                .politicians
                .iter()
                .filter(|person| person.ministry.is_some())
                .count(),
            8
        );
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].category, "politics");
        assert_eq!(news[0].severity, "warning");
        assert!(news[0].title.starts_with("Dimissioni clamorose a "));
        let pm = head_of_government(&italy.politicians).unwrap();
        assert_eq!(pm.tenure_days, pm_tenure + 30);
    }

    #[test]
    fn bilateral_missions_enforce_cooldowns_and_apply_branches() {
        let mut player = sample_italy();
        let mut target = economy_for("250").expect("france");
        let mut intel = IntelState::default();
        let wars = ActiveWars::default();
        let rel_before = intel.relation("380", "250");
        let cp_before_foreign = player.political_capital;
        let foreign_minister = player
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Foreign))
            .unwrap()
            .clone();
        let foreign_counterpart = target
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Foreign))
            .or_else(|| {
                target
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
            })
            .or_else(|| target.politicians.first())
            .unwrap()
            .clone();
        let my_score =
            (foreign_minister.competence * 0.6 + foreign_minister.charisma * 0.4) / 100.0;
        let cp_score =
            (foreign_counterpart.competence * 0.6 + foreign_counterpart.charisma * 0.4) / 100.0;
        let foreign_synergy = clamp(
            0.65 * my_score
                + 0.35 * cp_score
                + if foreign_minister.traits.contains(&TraitId::DiplomaticEnvoy) {
                    0.14
                } else {
                    0.0
                },
            0.35,
            1.0,
        );
        let foreign_rel_gain = js_round(clamp(8.0 + foreign_synergy * 7.0, 8.0, 15.0));
        let foreign_loyalty_before = foreign_minister.loyalty;
        let (msg, news) = send_ministerial_mission(
            &mut player,
            &mut target,
            &mut intel,
            &wars,
            MissionMinistry::Foreign,
            true,
            10,
        )
        .unwrap();
        assert!(msg.contains("Vertice") || msg.contains("Missione Esteri"));
        let rel_after = intel.relation("380", "250");
        assert_eq!(
            rel_after,
            js_round(clamp(rel_before + foreign_rel_gain, -100.0, 100.0))
        );
        assert_eq!(
            player.political_capital,
            round2(clamp(cp_before_foreign - 6.0, 0.0, 100.0))
        );
        assert_eq!(
            player
                .politicians
                .iter()
                .find(|person| person.id == foreign_minister.id)
                .unwrap()
                .loyalty,
            js_round(clamp(foreign_loyalty_before + 3.0, 5.0, 100.0))
        );
        assert_eq!(intel.relation("250", "380"), rel_after);
        assert_eq!(news[0].category, "diplomacy");
        assert_eq!(news[0].severity, "info");
        assert_eq!(news[0].nation_iso, "250");
        assert!(news[0].title.contains("Matteo Rinaldi"));
        assert!(news[0].title.contains("e "));
        assert!(send_ministerial_mission(
            &mut player,
            &mut target,
            &mut intel,
            &wars,
            MissionMinistry::Foreign,
            true,
            10
        )
        .is_err());
        let mut target_de = economy_for("276").expect("germany");
        let treasury_before_econ = player.treasury_b;
        let cp_before_econ = player.political_capital;
        let econ_minister = player
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Economy))
            .unwrap()
            .clone();
        let econ_counterpart = target_de
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Economy))
            .or_else(|| {
                target_de
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
            })
            .or_else(|| target_de.politicians.first())
            .unwrap()
            .clone();
        let econ_my_score = (econ_minister.competence * 0.6 + econ_minister.charisma * 0.4) / 100.0;
        let econ_cp_score =
            (econ_counterpart.competence * 0.6 + econ_counterpart.charisma * 0.4) / 100.0;
        let econ_bonus = if econ_minister
            .traits
            .contains(&TraitId::PragmaticIndustrialist)
            || econ_minister.traits.contains(&TraitId::FiscalHawk)
        {
            0.12
        } else {
            0.0
        };
        let econ_synergy = clamp(
            0.65 * econ_my_score + 0.35 * econ_cp_score + econ_bonus,
            0.35,
            1.0,
        );
        let dividend = round2(clamp(
            1.5 + (player.gdp_b / 2200.0) * 1.6 * econ_synergy
                + if target_de.gdp_b > 1500.0 { 0.45 } else { 0.0 },
            1.5,
            4.0,
        ));
        let (_, econ_news) = send_ministerial_mission(
            &mut player,
            &mut target_de,
            &mut intel,
            &wars,
            MissionMinistry::Economy,
            true,
            12,
        )
        .unwrap();
        assert_eq!(econ_news[0].category, "economy");
        assert_eq!(player.treasury_b, round2(treasury_before_econ + dividend));
        assert_eq!(
            player.political_capital,
            round2(clamp(cp_before_econ - 6.0, 0.0, 100.0))
        );
        assert!(player
            .last_cabinet_action_day
            .contains_key("mission_economy"));

        let mut player_energy = sample_italy();
        let mut target_energy = economy_for("724").expect("spain");
        target_energy.energy_reserve_ratio = 1.2;
        let price_before = player_energy.electricity_price_idx;
        let infra_before = player_energy.infrastructure_quality;
        let energy_minister = player_energy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Energy))
            .unwrap()
            .clone();
        let energy_counterpart = target_energy
            .politicians
            .iter()
            .find(|person| person.ministry == Some(Ministry::Energy))
            .or_else(|| {
                target_energy
                    .politicians
                    .iter()
                    .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
            })
            .or_else(|| target_energy.politicians.first())
            .unwrap()
            .clone();
        let energy_my_score =
            (energy_minister.competence * 0.6 + energy_minister.charisma * 0.4) / 100.0;
        let energy_cp_score =
            (energy_counterpart.competence * 0.6 + energy_counterpart.charisma * 0.4) / 100.0;
        let energy_bonus = if energy_minister.traits.contains(&TraitId::EnergyTechnocrat)
            || energy_minister.traits.contains(&TraitId::GreenVisionary)
        {
            0.14
        } else {
            0.0
        };
        let energy_synergy = clamp(
            0.65 * energy_my_score + 0.35 * energy_cp_score + energy_bonus,
            0.35,
            1.0,
        );
        let price_relief = round1(clamp(3.0 + energy_synergy * 3.0, 3.0, 6.0));
        let (_, energy_news) = send_ministerial_mission(
            &mut player_energy,
            &mut target_energy,
            &mut intel,
            &wars,
            MissionMinistry::Energy,
            true,
            15,
        )
        .unwrap();
        assert_eq!(energy_news[0].category, "energy");
        assert_eq!(
            player_energy.electricity_price_idx,
            round1(clamp(price_before - price_relief, 65.0, 420.0))
        );
        assert_eq!(
            player_energy.infrastructure_quality,
            round2(clamp(infra_before + 0.8, 0.0, 100.0))
        );

        let mut player_defense = sample_italy();
        let mut target_defense = economy_for("276").expect("germany");
        let mil_before = player_defense.military_strength;
        let friendly =
            player_defense.shares_alliance(&target_defense) || intel.relation("380", "276") >= 10.0;
        let sanctioned =
            intel.sanctions_against("380", "276") || intel.sanctions_against("276", "380");
        let expected_mil_gain = if friendly && !sanctioned { 1.5 } else { 0.6 };
        let (_, defense_news) = send_ministerial_mission(
            &mut player_defense,
            &mut target_defense,
            &mut intel,
            &wars,
            MissionMinistry::Defense,
            true,
            18,
        )
        .unwrap();
        assert_eq!(defense_news[0].category, "diplomacy");
        assert_eq!(
            player_defense.military_strength,
            round2(clamp(mil_before + expected_mil_gain, 0.0, 100.0))
        );

        let mut self_target = player.clone();
        assert!(send_ministerial_mission(
            &mut player,
            &mut self_target,
            &mut intel,
            &wars,
            MissionMinistry::Foreign,
            true,
            100
        )
        .is_err());
        let mut nations = vec![player.clone(), target.clone()];
        assert_eq!(
            send_ministerial_mission_iso(
                &mut nations,
                &mut intel,
                &wars,
                "999",
                MissionMinistry::Foreign,
                true,
                200
            )
            .unwrap_err(),
            "Nazione di destinazione non trovata."
        );
        let mut vacant = sample_italy();
        dismiss(&mut vacant, Ministry::Energy, true, 0).unwrap();
        assert!(send_ministerial_mission(
            &mut vacant,
            &mut target_energy,
            &mut intel,
            &wars,
            MissionMinistry::Energy,
            true,
            100
        )
        .is_err());
        assert!(send_ministerial_mission(
            &mut player.clone(),
            &mut target.clone(),
            &mut intel,
            &wars,
            MissionMinistry::Foreign,
            false,
            100
        )
        .is_err());
        let mut wars_at_war = ActiveWars::default();
        wars_at_war.fronts.push(crate::war::WarFront {
            attacker: "380".into(),
            defender: "250".into(),
            start_day: 0,
            intensity: 65.0,
            attacker_progress: 0.0,
            attacker_commit: crate::war::default_commit(),
            defender_commit: crate::war::default_commit(),
            attacker_directive: crate::war::CampaignDirective::Limited,
            defender_directive: crate::war::CampaignDirective::Limited,
            attacker_priority: crate::war::ReinforcementPriority::Auto,
            defender_priority: crate::war::ReinforcementPriority::Auto,
            phase: crate::war::WarPhase::Fighting,
            capitulated: false,
            winner: String::new(),
            loser: String::new(),
            allies: Vec::new(),
            capitulated_day: None,
        });
        assert!(send_ministerial_mission(
            &mut player,
            &mut target,
            &mut intel,
            &wars_at_war,
            MissionMinistry::Foreign,
            true,
            200
        )
        .is_err());
    }

    #[test]
    fn realigns_cabinet_and_hydrates_legacy_rosters() {
        let mut italy = sample_italy();
        italy.politicians.clear();
        ensure_roster(&mut italy);
        assert!(italy.politicians.len() >= 13);
        assert_eq!(
            head_of_government(&italy.politicians)
                .expect("head")
                .full_name(),
            "Chiara Bellini"
        );
        let mut disaster = italy.clone();
        disaster.approval_pct = 18.0;
        disaster.inflation_pct = 11.0;
        disaster.unemployment_pct = 15.0;
        disaster.gdp_growth_pct = -3.2;
        disaster.unrest_pct = 72.0;
        // Flip coalition membership to simulate opposition taking power, then realign.
        for (index, party) in disaster.parties.iter_mut().enumerate() {
            party.in_coalition = index % 2 == 0;
        }
        let before_pm = head_of_government(&disaster.politicians)
            .unwrap()
            .id
            .clone();
        realign(&mut disaster);
        for ministry in MINISTRY_ORDER {
            assert!(
                cabinet_map(&disaster.politicians)[ministry_index(ministry)].is_some(),
                "missing {ministry:?}"
            );
        }
        let new_pm = head_of_government(&disaster.politicians).unwrap();
        assert!(!new_pm.first_name.is_empty());
        let _ = before_pm;
        for person in &disaster.politicians {
            assert!(!person.role_title.is_empty());
        }
        assert!(disaster
            .politicians
            .iter()
            .filter(|person| person.ministry.is_none())
            .any(|person| person.role_title.contains("Riserva")
                || person.role_title.contains("Opposizione")));
    }

    #[test]
    fn cabinet_modifiers_summary_matches_web_fixtures() {
        let italy = sample_italy();
        let mods = compute_modifiers(&italy);
        assert_eq!(mods.total_ministries, 9);
        assert_eq!(mods.filled_ministries, 9);
        assert_eq!(mods.active_scandals, 0);
        assert!(mods.avg_competence > 70.0);
        assert!(mods.law_vote_bonus != 0.0);
        let mut scandal = italy.clone();
        let target = cabinet_map(&italy.politicians)[ministry_index(Ministry::Economy)]
            .unwrap()
            .id
            .clone();
        mark_scandal(&mut scandal, &target, "Test");
        let mods_scandal = compute_modifiers(&scandal);
        assert_eq!(mods_scandal.active_scandals, 1);
        assert!(mods_scandal.approval_delta < mods.approval_delta);
        let mut vacant = italy.clone();
        let economy_id = target;
        for person in &mut vacant.politicians {
            if person.id == economy_id {
                person.ministry = None;
            }
        }
        let mods_vacant = compute_modifiers(&vacant);
        assert_eq!(mods_vacant.filled_ministries, 8);
        assert!(mods_vacant.gdp_growth_delta < mods.gdp_growth_delta);
    }

    #[test]
    fn monthly_cabinet_news_propagates_from_advance_world_to_news_log() {
        let mut nations: Vec<NationEconomy> = world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect();
        let italy = nations
            .iter_mut()
            .find(|nation| nation.iso_num == "380")
            .expect("italy");
        for person in &mut italy.politicians {
            if person.ministry.is_some() && person.ministry != Some(Ministry::HeadOfGovernment) {
                person.integrity = 1.0;
                person.traits = vec![TraitId::ControversialFigure];
            }
        }
        let mut clock = crate::game::GameClock::default();
        let mut market = GlobalMarket::default();
        let mut climate = ClimateState::default();
        let mut wars = ActiveWars::default();
        let mut intel = IntelState::default();
        let mut diplomacy = crate::diplomacy::DiplomacyState::default();
        let mut campaign = crate::campaign::CampaignState::default();
        let mut events = crate::events::EventState::default();
        let mut log = crate::news::NewsLog::default();
        let mut found = false;
        for _ in 0..120 {
            let drafts = crate::economy::advance_world(
                &mut clock,
                &mut market,
                &mut climate,
                &mut wars,
                &mut nations,
                &mut intel,
                &mut diplomacy,
                &mut campaign,
                &mut events,
                &mut || 0.99,
            );
            if drafts
                .iter()
                .any(|draft| draft.title.starts_with("Bufera sul Governo"))
            {
                found = true;
            }
            log.push_drafts(&drafts);
            if found {
                break;
            }
        }
        assert!(found);
        assert!(log
            .items
            .iter()
            .any(|(_, text)| { text.contains("[politics · warning] Bufera sul Governo") }));
    }

    #[test]
    fn replacement_candidates_use_web_scoring() {
        let mut italy = sample_italy();
        mark_scandal(&mut italy, "pol_380_premier", "Test");
        let score = replacement_candidate_score(
            italy
                .politicians
                .iter()
                .find(|person| person.id == "pol_380_premier")
                .unwrap(),
            &italy.parties,
        );
        let premier = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_premier")
            .unwrap();
        // coalition +18, scandal -25, already minister -5
        assert_eq!(score, premier.competence + 18.0 - 25.0 - 5.0);
        let candidates =
            replacement_candidates(&italy.politicians, &italy.parties, Ministry::Energy);
        assert!(candidates
            .iter()
            .all(|person| person.ministry != Some(Ministry::Energy)));
        assert_eq!(
            appoint_cost(&italy.politicians, &italy.parties, Ministry::Energy),
            10.0
        );
        assert!(!crate::economy::world_isos().next().is_none());
        let _ = (ClimateState::default(), italy.politicians.len());
    }

    #[test]
    fn issue_9_intelligence_report_enforces_gates_and_scales_with_minister() {
        let mut nations: Vec<NationEconomy> = crate::economy::world_isos()
            .map(|iso| crate::economy::economy_for(iso).expect(iso))
            .collect();
        let intel = IntelState::default();
        let wars = ActiveWars::default();

        // Opposition blocked.
        assert!(intelligence_report(&mut nations, &intel, &wars, "643", false, 10).is_err());

        // Insufficient CP blocked.
        let p_idx = nations.iter().position(|n| n.iso_num == "380").unwrap();
        nations[p_idx].political_capital = 4.0;
        assert!(intelligence_report(&mut nations, &intel, &wars, "643", true, 10).is_err());

        // Strong minister with Spymaster -> Approfondito tier with detailed metrics.
        nations[p_idx].political_capital = 50.0;
        crate::economy::ensure_politicians(&mut nations[p_idx]);
        if let Some(m) = nations[p_idx]
            .politicians
            .iter_mut()
            .find(|p| p.ministry == Some(Ministry::Intelligence))
        {
            m.competence = 80.0;
            if !m.traits.contains(&TraitId::Spymaster) {
                m.traits.push(TraitId::Spymaster);
            }
        }
        let (strong_msg, strong_news) =
            intelligence_report(&mut nations, &intel, &wars, "643", true, 10)
                .expect("strong report");
        assert!(strong_msg.contains("Rapporto Approfondito"));
        assert!(strong_msg.contains("Forza militare"));
        assert_eq!(strong_news.len(), 1);
        assert_eq!(strong_news[0].category, "intelligence");
        assert_eq!(nations[p_idx].political_capital, 42.0);

        // Cooldown blocks immediate re-use, allows after INTEL_REPORT_COOLDOWN_DAYS.
        assert!(intelligence_report(&mut nations, &intel, &wars, "643", true, 25).is_err());

        // Weak minister without Spymaster -> Sommario tier.
        if let Some(m) = nations[p_idx]
            .politicians
            .iter_mut()
            .find(|p| p.ministry == Some(Ministry::Intelligence))
        {
            m.competence = 35.0;
            m.traits.clear();
        }
        let (weak_msg, _) = intelligence_report(
            &mut nations,
            &intel,
            &wars,
            "643",
            true,
            10 + INTEL_REPORT_COOLDOWN_DAYS,
        )
        .expect("weak report");
        assert!(weak_msg.contains("Rapporto Sommario"));
        assert!(!weak_msg.contains("Forza militare"));
    }
}
