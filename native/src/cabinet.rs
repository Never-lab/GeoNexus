use serde::{Deserialize, Serialize};

use crate::economy::NationEconomy;

/// Live cabinet modifiers, monthly loyalty, and post-election realignment.
/// shortcut: cabinet news and tenure stay out until the native panel shows ministers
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
    pub party_id: String,
    pub ministry: Option<Ministry>,
    pub competence: f64,
    pub loyalty: f64,
    pub charisma: f64,
    pub integrity: f64,
    pub ambition: f64,
    pub traits: Vec<TraitId>,
    #[serde(default)]
    pub in_scandal: bool,
    pub econ_axis: f64,
    pub social_axis: f64,
    pub green_axis: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Party {
    pub id: String,
    #[serde(default)]
    pub name: String,
    pub seats: u32,
    pub econ_axis: f64,
    pub social_axis: f64,
    pub green_axis: f64,
    pub in_coalition: bool,
    pub is_player_party: bool,
    pub support_pct: f64,
}

const MINISTRY_ORDER: [Ministry; 9] = [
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
        match self {
            Self::HeadOfGovernment => "Governo",
            Self::Economy => "Economia",
            Self::Foreign => "Esteri",
            Self::Defense => "Difesa",
            Self::Interior => "Interno",
            Self::Energy => "Energia",
            Self::Health => "Sanita",
            Self::Justice => "Giustizia",
            Self::Intelligence => "Servizi",
        }
    }
}

pub fn appoint(
    nation: &mut NationEconomy,
    ministry: Ministry,
    politician_id: &str,
    government: bool,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo nomina i ministri".into());
    }
    if ministry == Ministry::HeadOfGovernment {
        return Err("Il capo del governo cambia solo con le elezioni".into());
    }
    let Some(candidate) = nation
        .politicians
        .iter()
        .find(|person| person.id == politician_id)
    else {
        return Err("Candidato assente".into());
    };
    if candidate.ministry == Some(Ministry::HeadOfGovernment) {
        return Err("Il capo del governo non si sposta".into());
    }
    if candidate.ministry == Some(ministry) {
        return Err("Guida gia quel dicastero".into());
    }
    let candidate_party = candidate.party_id.clone();
    let incumbent = nation
        .politicians
        .iter()
        .find(|person| person.ministry == Some(ministry))
        .map(|person| {
            (
                person.id.clone(),
                person.party_id.clone(),
                person.loyalty,
                person.in_scandal,
            )
        });
    let incumbent_party = incumbent.as_ref().and_then(|(_, party_id, _, _)| {
        nation
            .parties
            .iter()
            .find(|party| party.id == *party_id)
            .cloned()
    });
    let dismissing_loyal = incumbent.as_ref().is_some_and(|(_, _, loyalty, scandal)| {
        incumbent_party
            .as_ref()
            .is_some_and(|party| party.in_coalition && *loyalty >= 65.0 && !*scandal)
    });
    let cost = if dismissing_loyal { 10.0 } else { 6.0 };
    if nation.political_capital < cost {
        return Err("Capitale politico insufficiente".into());
    }
    let candidate_party_row = nation
        .parties
        .iter()
        .find(|party| party.id == candidate_party);
    let bipartisan = candidate_party_row.is_some_and(|party| !party.in_coalition);
    let coalition_partner =
        candidate_party_row.is_some_and(|party| party.in_coalition && !party.is_player_party);
    let incumbent_id = incumbent.as_ref().map(|(id, _, _, _)| id.clone());
    let incumbent_party_id = incumbent.as_ref().map(|(_, party, _, _)| party.clone());
    for person in &mut nation.politicians {
        if incumbent_id.as_deref() == Some(person.id.as_str()) {
            person.ministry = None;
            let drop = if person.in_scandal { 6.0 } else { 16.0 };
            person.loyalty = js_round(clamp(person.loyalty - drop, 5.0, 100.0));
            person.in_scandal = false;
            continue;
        }
        if person.id == politician_id {
            person.ministry = Some(ministry);
            person.loyalty = js_round(clamp(person.loyalty + 14.0, 15.0, 100.0));
            continue;
        }
        if person.ministry.is_some() && person.ministry != Some(Ministry::HeadOfGovernment) {
            if dismissing_loyal && incumbent_party_id.as_deref() == Some(person.party_id.as_str()) {
                person.loyalty = js_round(clamp(person.loyalty - 6.0, 5.0, 100.0));
            } else if coalition_partner && person.party_id == candidate_party {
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
        nation.shift_groups(&[(crate::economy::SocialGroupId::MiddleClass, 1.5)]);
    }
    apply_modifiers(nation);
    Ok(format!("Nominato a {}", ministry.label()))
}

pub fn dismiss(
    nation: &mut NationEconomy,
    ministry: Ministry,
    government: bool,
) -> Result<String, String> {
    if !government {
        return Err("Solo il governo revoca i ministri".into());
    }
    if ministry == Ministry::HeadOfGovernment {
        return Err("Il capo del governo non si revoca".into());
    }
    let Some(index) = nation
        .politicians
        .iter()
        .position(|person| person.ministry == Some(ministry))
    else {
        return Err("Dicastero gia vacante".into());
    };
    let scandal = nation.politicians[index].in_scandal;
    let loyalty = nation.politicians[index].loyalty;
    let party_id = nation.politicians[index].party_id.clone();
    let coalition = nation
        .parties
        .iter()
        .any(|party| party.id == party_id && party.in_coalition);
    let cost = if scandal {
        2.0
    } else if coalition && loyalty >= 65.0 {
        6.0
    } else {
        4.0
    };
    if nation.political_capital < cost {
        return Err("Capitale politico insufficiente".into());
    }
    nation.politicians[index].ministry = None;
    nation.politicians[index].loyalty =
        js_round(clamp(nation.politicians[index].loyalty - 15.0, 5.0, 100.0));
    nation.politicians[index].in_scandal = false;
    nation.political_capital = round2(clamp(nation.political_capital - cost, 0.0, 100.0));
    let stability = if scandal { 1.5 } else { -1.5 };
    nation.stability_pct = round2(clamp(nation.stability_pct + stability, 0.0, 100.0));
    apply_modifiers(nation);
    Ok(format!("Revocato da {}", ministry.label()))
}

pub fn apply_modifiers(nation: &mut NationEconomy) {
    let mods = modifiers(&nation.politicians);
    nation.cab_growth = mods.growth;
    nation.cab_spread_bps = mods.spread;
    nation.cab_revenue_mult = mods.revenue;
    nation.cab_energy_build_speed = mods.build;
    nation.cab_energy_efficiency = mods.efficiency;
    nation.cab_stability = mods.stability;
    nation.cab_unrest = mods.unrest;
    nation.cab_approval = mods.approval;
    nation.cab_healthcare = mods.healthcare;
    nation.cab_military = mods.military;
    nation.cab_political_capital = mods.political;
}

struct CabinetMods {
    growth: f64,
    spread: f64,
    revenue: f64,
    build: f64,
    efficiency: f64,
    stability: f64,
    unrest: f64,
    approval: f64,
    healthcare: f64,
    military: f64,
    political: f64,
    scandal: f64,
    diplomacy: f64,
}

fn modifiers(politicians: &[Politician]) -> CabinetMods {
    let mut scandal = 0.0;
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
    let mut filled_mask = 0u16;
    let mut filled = 0;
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
                    political += 0.5;
                    scandal -= 0.22;
                }
            }
        }
        if person.in_scandal {
            approval -= 4.2;
            stability -= 3.5;
            unrest += 3.0;
            political -= 1.5;
            spread += 8.0;
        }
    }
    let vacancies = 9 - filled;
    if vacancies > 0 {
        stability -= f64::from(vacancies) * 1.4;
        political -= f64::from(vacancies) * 0.7;
        gdp -= f64::from(vacancies) * 0.08;
        unrest += f64::from(vacancies);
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
    CabinetMods {
        growth: round2(clamp(gdp, -1.2, 1.2)),
        spread: round1(clamp(spread, -55.0, 80.0)),
        revenue: round2(clamp(revenue, 0.9, 1.12)),
        build: round2(clamp(build, -0.25, 0.45)),
        efficiency: round2(clamp(efficiency, -0.08, 0.12)),
        stability: round2(clamp(stability, -16.0, 16.0)),
        unrest: round2(clamp(unrest, -14.0, 18.0)),
        approval: round2(clamp(approval, -14.0, 12.0)),
        healthcare: round2(clamp(healthcare, -10.0, 12.0)),
        military: round2(clamp(military, -10.0, 14.0)),
        political: round2(clamp(political, -8.0, 8.0)),
        scandal: round2(clamp(scandal, -0.45, 0.65)),
        diplomacy: round2(clamp(diplomacy, -0.3, 0.75)),
    }
}

pub(crate) fn diplomacy_bonus(nation: &NationEconomy) -> f64 {
    if nation.politicians.is_empty() {
        0.0
    } else {
        modifiers(&nation.politicians).diplomacy
    }
}

pub fn settle_month(nation: &mut NationEconomy, day: u32, player: bool) {
    if nation.politicians.is_empty() {
        return;
    }
    let mut seats = 0.0;
    let mut econ = 0.0;
    let mut social = 0.0;
    let mut green = 0.0;
    let mut coalition = Vec::new();
    for party in &nation.parties {
        if !party.in_coalition {
            continue;
        }
        coalition.push(party.id.clone());
        let weight = f64::from(party.seats.max(1));
        seats += weight;
        econ += party.econ_axis * weight;
        social += party.social_axis * weight;
        green += party.green_axis * weight;
    }
    if seats > 0.0 {
        econ /= seats;
        social /= seats;
        green /= seats;
    } else {
        econ = 0.0;
        social = 0.0;
        green = 0.0;
    }
    let approval_drift = clamp((nation.approval_pct - 48.0) * 0.055, -2.5, 2.0);
    let mut scandal_active = false;
    for person in &mut nation.politicians {
        let Some(ministry) = person.ministry else {
            continue;
        };
        if person.in_scandal {
            scandal_active = true;
        }
        let de = person.econ_axis - econ;
        let ds = person.social_axis - social;
        let dg = person.green_axis - green;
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
                && !coalition.iter().any(|id| id == &person.party_id)
            {
                loyalty_delta -= 1.6;
            }
            if person.in_scandal {
                loyalty_delta -= 3.0;
            }
            if nation.unrest_pct > 55.0 {
                loyalty_delta -= 0.8;
            }
        }
        person.loyalty = js_round(clamp(person.loyalty + loyalty_delta, 5.0, 100.0));
        if ministry != Ministry::HeadOfGovernment && person.loyalty < 18.0 && person.ambition > 78.0
        {
            person.ministry = None;
            person.in_scandal = false;
        }
    }
    if player && !scandal_active {
        let risk = modifiers(&nation.politicians).scandal;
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
            let roll =
                deterministic_unit(&format!("scandal:{}:{}:{}", nation.iso_num, day, person.id));
            if roll < chance {
                person.in_scandal = true;
                break;
            }
        }
    }
    apply_modifiers(nation);
}

pub fn realign(nation: &mut NationEconomy) {
    let mut coalition: Vec<Party> = nation
        .parties
        .iter()
        .filter(|party| party.in_coalition)
        .cloned()
        .collect();
    coalition.sort_by_key(|party| std::cmp::Reverse(party.seats));
    let lead = coalition
        .first()
        .cloned()
        .or_else(|| nation.parties.first().cloned());
    let coalition_ids: Vec<String> = coalition.iter().map(|party| party.id.clone()).collect();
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
                let generated = generate(
                    nation,
                    format!(
                        "pol_{}_elec_pm_{}_{}",
                        nation.iso_num,
                        lead.id,
                        nation.politicians.len()
                    ),
                    Some(Ministry::HeadOfGovernment),
                    Some(lead),
                    false,
                    1200 + nation.next_election_day + nation.politicians.len() as u32 * 19,
                );
                nation.politicians.push(generated);
                new_pm = Some(nation.politicians.len() - 1);
            }
            if let Some(index) = current_pm {
                if Some(index) != new_pm {
                    nation.politicians[index].ministry = None;
                    nation.politicians[index].in_scandal = false;
                }
            }
            if let Some(index) = new_pm {
                nation.politicians[index].ministry = Some(Ministry::HeadOfGovernment);
                nation.politicians[index].loyalty = nation.politicians[index].loyalty.max(90.0);
                nation.politicians[index].in_scandal = false;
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
            person.in_scandal = false;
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
            ministry_score(&nation.politicians[*right], ministry)
                .partial_cmp(&ministry_score(&nation.politicians[*left], ministry))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        if let Some(slot) = candidates.first().copied() {
            nation.politicians[slot].ministry = Some(ministry);
            nation.politicians[slot].loyalty = js_round(clamp(
                nation.politicians[slot].loyalty.max(74.0) + 6.0,
                60.0,
                95.0,
            ));
            nation.politicians[slot].in_scandal = false;
            filled.push(ministry);
        } else {
            let party = if ministry == Ministry::Intelligence {
                None
            } else if !coalition.is_empty() {
                Some(&coalition[index % coalition.len()])
            } else {
                lead.as_ref()
            };
            let generated = generate(
                nation,
                format!(
                    "pol_{}_elec_{}_{}_{}",
                    nation.iso_num,
                    ministry_key(ministry),
                    nation.next_election_day,
                    nation.politicians.len()
                ),
                Some(ministry),
                party,
                party.is_none(),
                1500 + index as u32 * 37 + nation.next_election_day,
            );
            nation.politicians.push(generated);
            filled.push(ministry);
        }
    }
    apply_modifiers(nation);
}

fn generate(
    nation: &NationEconomy,
    id: String,
    ministry: Option<Ministry>,
    party: Option<&Party>,
    force_technocrat: bool,
    salt: u32,
) -> Politician {
    let seed = format!("{}:{}:{}", nation.iso_num, id, salt);
    let party = if force_technocrat { None } else { party };
    let econ = axis(party.map(|item| item.econ_axis), &seed, 8, 0.14, 0.22);
    let social = axis(party.map(|item| item.social_axis), &seed, 9, 0.14, 0.20);
    let green = axis(party.map(|item| item.green_axis), &seed, 10, 0.16, 0.24);
    let major = if nation.is_major { 6 } else { 0 };
    let competence = if force_technocrat {
        seeded_int(&seed, 21, 76, 92) as f64
    } else {
        clamp((seeded_int(&seed, 21, 56, 84) + major) as f64, 45.0, 95.0)
    };
    let loyalty = if ministry == Some(Ministry::HeadOfGovernment) {
        seeded_int(&seed, 22, 90, 98)
    } else if force_technocrat {
        seeded_int(&seed, 22, 72, 86)
    } else {
        seeded_int(&seed, 22, 58, 88)
    } as f64;
    let charisma = if ministry == Some(Ministry::HeadOfGovernment) {
        seeded_int(&seed, 23, 68, 90)
    } else if force_technocrat {
        seeded_int(&seed, 23, 52, 74)
    } else {
        seeded_int(&seed, 23, 50, 86)
    } as f64;
    let integrity = if force_technocrat {
        seeded_int(&seed, 24, 78, 94) as f64
    } else {
        clamp(
            (seeded_int(&seed, 24, 52, 86) + if nation.is_major { 3 } else { 0 }) as f64,
            40.0,
            95.0,
        )
    };
    let ambition = if ministry == Some(Ministry::HeadOfGovernment) {
        seeded_int(&seed, 25, 76, 94)
    } else if force_technocrat {
        seeded_int(&seed, 25, 38, 62)
    } else {
        seeded_int(&seed, 25, 48, 88)
    } as f64;
    let context = ministry.unwrap_or(Ministry::Economy);
    let primary = *seeded_pick(&seed, 26, ministry_traits(context));
    let mut traits = vec![primary];
    if ministry == Some(Ministry::HeadOfGovernment)
        || force_technocrat
        || seeded_float(&seed, 27) < 0.38
    {
        let second = if force_technocrat {
            match context {
                Ministry::Economy => TraitId::PragmaticIndustrialist,
                Ministry::Energy => TraitId::GreenVisionary,
                Ministry::Justice => TraitId::FiscalHawk,
                Ministry::Health => TraitId::ReformistJurist,
                _ => TraitId::PragmaticIndustrialist,
            }
        } else if green >= 0.55 {
            TraitId::GreenVisionary
        } else if econ <= -0.45 {
            TraitId::WelfareChampion
        } else if econ >= 0.55 {
            TraitId::FiscalHawk
        } else if integrity < 58.0 {
            TraitId::ControversialFigure
        } else {
            *seeded_pick(
                &seed,
                28,
                &[
                    TraitId::PragmaticIndustrialist,
                    TraitId::CharismaticOrator,
                    TraitId::BackroomBroker,
                    TraitId::DiplomaticEnvoy,
                ],
            )
        };
        if !traits.contains(&second) {
            traits.push(second);
        }
    }
    let appointed_loyalty = if ministry == Some(Ministry::HeadOfGovernment) {
        loyalty
    } else {
        js_round(clamp(loyalty.max(74.0) + 6.0, 60.0, 95.0))
    };
    Politician {
        id,
        party_id: party
            .map(|item| item.id.clone())
            .unwrap_or_else(|| "independent".into()),
        ministry,
        competence,
        loyalty: appointed_loyalty,
        charisma,
        integrity,
        ambition,
        traits,
        in_scandal: false,
        econ_axis: econ,
        social_axis: social,
        green_axis: green,
    }
}

fn axis(base: Option<f64>, seed: &str, salt: u32, party_span: f64, free_span: f64) -> f64 {
    if let Some(base) = base {
        clamp(
            js_round((base + (seeded_float(seed, salt) - 0.5) * party_span) * 100.0) / 100.0,
            -1.0,
            1.0,
        )
    } else {
        js_round((seeded_float(seed, salt) - 0.5) * free_span * 100.0) / 100.0
    }
}

fn ministry_traits(ministry: Ministry) -> &'static [TraitId] {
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

fn ministry_key(ministry: Ministry) -> &'static str {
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

fn ministry_bit(ministry: Ministry) -> u16 {
    match ministry {
        Ministry::HeadOfGovernment => 1 << 0,
        Ministry::Economy => 1 << 1,
        Ministry::Foreign => 1 << 2,
        Ministry::Defense => 1 << 3,
        Ministry::Interior => 1 << 4,
        Ministry::Energy => 1 << 5,
        Ministry::Health => 1 << 6,
        Ministry::Justice => 1 << 7,
        Ministry::Intelligence => 1 << 8,
    }
}

fn leader_score(person: &Politician) -> f64 {
    person.ambition * 0.4 + person.charisma * 0.35 + person.competence * 0.25
}

fn ministry_score(person: &Politician, ministry: Ministry) -> f64 {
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

fn hash_string(input: &str) -> u32 {
    let mut hash = 2_166_136_261u32;
    for unit in input.encode_utf16() {
        hash ^= u32::from(unit);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

fn deterministic_unit(seed: &str) -> f64 {
    f64::from(hash_string(seed) % 100_000) / 100_000.0
}

fn seeded_float(seed: &str, salt: u32) -> f64 {
    f64::from(hash_string(&format!("{seed}:{salt}")) % 100_000) / 100_000.0
}

fn seeded_int(seed: &str, salt: u32, min: i32, max: i32) -> i32 {
    if max <= min {
        return min;
    }
    min + (hash_string(&format!("{seed}:{salt}")) % (max - min + 1) as u32) as i32
}

fn seeded_pick<'a, T>(seed: &str, salt: u32, items: &'a [T]) -> &'a T {
    &items[hash_string(&format!("{seed}:{salt}")) as usize % items.len()]
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn round1(value: f64) -> f64 {
    (value * 10.0 + 0.5).floor() / 10.0
}

fn round2(value: f64) -> f64 {
    (value * 100.0 + 0.5).floor() / 100.0
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scandal_and_resignation_follow_the_monthly_rules() {
        let mut italy = crate::economy::economy_for("380").expect("italy");
        let justice = italy
            .politicians
            .iter_mut()
            .find(|person| person.ministry == Some(Ministry::Justice))
            .expect("justice");
        justice.integrity = 40.0;
        justice.traits = vec![TraitId::ControversialFigure];
        let mut scandal_day = None;
        for day in (30..=360).step_by(30) {
            settle_month(&mut italy, day, true);
            if italy.politicians.iter().any(|person| person.in_scandal) {
                scandal_day = Some(day);
                break;
            }
        }
        assert!(scandal_day.is_some());

        let mut italy = crate::economy::economy_for("380").expect("italy");
        let health = italy
            .politicians
            .iter_mut()
            .find(|person| person.ministry == Some(Ministry::Health))
            .expect("health");
        health.loyalty = 16.0;
        health.ambition = 90.0;
        italy.approval_pct = 20.0;
        italy.unrest_pct = 10.0;
        settle_month(&mut italy, 30, false);
        let health = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_health")
            .expect("health");
        assert_eq!(health.ministry, None);
        assert_eq!(
            italy
                .politicians
                .iter()
                .filter(|person| person.ministry.is_some())
                .count(),
            8
        );
    }

    #[test]
    fn italy_cabinet_reshuffle_matches_typescript() {
        let mut italy = crate::economy::economy_for("380").expect("italy");
        appoint(&mut italy, Ministry::Energy, "pol_380_opp_pd", true).unwrap();
        assert_eq!(italy.political_capital, 58.0);
        assert_eq!(italy.stability_pct, 69.0);
        assert_eq!(italy.approval_pct, 50.08);
        assert_eq!(italy.cab_energy_build_speed, 0.25);
        let seated = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_opp_pd")
            .expect("pd");
        assert_eq!(seated.ministry, Some(Ministry::Energy));
        assert_eq!(seated.loyalty, 88.0);
        let old = italy
            .politicians
            .iter()
            .find(|person| person.id == "pol_380_energy")
            .expect("energy");
        assert_eq!(old.ministry, None);
        assert_eq!(old.loyalty, 64.0);

        let mut italy = crate::economy::economy_for("380").expect("italy");
        dismiss(&mut italy, Ministry::Economy, true).unwrap();
        assert_eq!(italy.political_capital, 64.0);
        assert_eq!(italy.stability_pct, 69.5);
        assert!(italy
            .politicians
            .iter()
            .all(|person| person.ministry != Some(Ministry::Economy)));
        assert_eq!(italy.cab_growth, 0.42);
    }
}
