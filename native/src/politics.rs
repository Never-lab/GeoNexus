use crate::cabinet::{self, Party};
use crate::diplomacy::DiplomacyState;
use crate::economy::{NationEconomy, SocialGroupId};
use crate::news::NewsDraft;

/// Web `applyEuFederationMilestone` (`politics.ts:59-112`): at 100% UE
/// members receive the federation bonus and the historical news fires once.
pub fn apply_eu_federation_milestone(
    diplomacy: &mut DiplomacyState,
    nations: &mut [NationEconomy],
    day: u32,
) -> Option<NewsDraft> {
    if diplomacy.eu_federated || diplomacy.eu_federation_progress < 100.0 {
        return None;
    }
    let player = crate::economy::player_iso();
    for nation in nations.iter_mut() {
        if !nation.has_alliance("UE") {
            continue;
        }
        nation.shift_groups(&[
            (SocialGroupId::Workers, 4.0),
            (SocialGroupId::MiddleClass, 8.0),
            (SocialGroupId::Business, 12.0),
            (SocialGroupId::Retirees, 4.0),
            (SocialGroupId::Youth, 12.0),
            (SocialGroupId::Farmers, -2.0),
            (SocialGroupId::Greens, 7.0),
        ]);
        nation.gdp_b = round2(nation.gdp_b * 1.06);
        nation.gdp_growth_pct = round2(clamp(nation.gdp_growth_pct + 1.2, -9.0, 11.0));
        nation.spread_bps = round2(nation.spread_bps * 0.45).max(15.0);
        nation.stability_pct = round2(clamp(nation.stability_pct + 14.0, 0.0, 100.0));
        nation.unrest_pct = round2(clamp(nation.unrest_pct - 10.0, 0.0, 100.0));
        let bonus = if nation.iso_num == player { 25.0 } else { 10.0 };
        nation.treasury_b = round2(nation.treasury_b + bonus);
    }
    diplomacy.eu_federation_progress = 100.0;
    diplomacy.eu_federated = true;
    let player_nation = nations.iter().find(|nation| nation.iso_num == player);
    let player_name = player_nation
        .map(|nation| nation.name.as_str())
        .unwrap_or("Roma");
    let body = format!(
        "Grazie alla spinta diplomatica guidata da {player_name}, l’Unione Europea completa l’integrazione politica, fiscale e di difesa: PIL in forte rialzo, crollo dello spread sovrano e nuova stabilità continentale."
    );
    Some(NewsDraft {
        day,
        category: "diplomacy",
        severity: "critical",
        title: "EVENTO STORICO: Proclamati gli Stati Uniti d’Europa!".into(),
        body,
        nation_iso: player.to_string(),
    })
}

/// Parliamentary elections and coalition math.
pub fn run_due_elections(
    nations: &mut [NationEconomy],
    order: &[String],
    day: u32,
    player_only: bool,
    campaign: &mut crate::campaign::CampaignState,
) {
    let player = crate::economy::player_iso();
    for iso in order {
        if player_only && iso != player {
            continue;
        }
        let Some(index) = nations.iter().position(|nation| nation.iso_num == *iso) else {
            continue;
        };
        if day < nations[index].next_election_day || nations[index].parties.is_empty() {
            continue;
        }
        let player = nations[index].iso_num == player;
        run_election(&mut nations[index], day, player, campaign);
    }
}

fn run_election(
    nation: &mut NationEconomy,
    day: u32,
    player: bool,
    campaign: &mut crate::campaign::CampaignState,
) {
    let approval = |id| {
        nation
            .social_groups
            .iter()
            .find(|group| group.id == id)
            .map(|group| group.approval)
            .unwrap_or(50.0)
    };
    let left = ((approval(SocialGroupId::Workers) + approval(SocialGroupId::Retirees)) / 2.0
        - 50.0)
        * 0.04;
    let market = (approval(SocialGroupId::Business) - 50.0) * 0.04;
    let green =
        ((approval(SocialGroupId::Greens) + approval(SocialGroupId::Youth)) / 2.0 - 50.0) * 0.04;
    let gov = (nation.approval_pct - 48.0) * 0.28
        - (nation.inflation_pct - 3.0).max(0.0) * 1.3
        - (nation.unemployment_pct - 7.5).max(0.0) * 1.1
        + (nation.gdp_growth_pct - 1.2) * 1.5
        - (nation.unrest_pct - 35.0).max(0.0) * 0.16;
    let swing = if player {
        crate::campaign::election_boost(campaign, nation)
    } else {
        0.0
    };
    let raw: Vec<f64> = nation
        .parties
        .iter()
        .enumerate()
        .map(|(index, party)| {
            let perf = if party.in_coalition {
                gov * 0.5
            } else {
                -gov * 0.42
            };
            let mood = if party.econ_axis < 0.0 {
                left * party.econ_axis.abs()
            } else {
                market * party.econ_axis.abs()
            };
            let shift = (((day + 17) as f64) * ((index + 1) as f64) * 0.73).sin() * 1.1;
            let campaign_swing = if party.is_player_party { swing } else { 0.0 };
            clamp(
                party.support_pct + perf + mood + green * party.green_axis + shift + campaign_swing,
                3.0,
                64.0,
            )
        })
        .collect();
    let total: f64 = raw.iter().sum();
    let mut support: Vec<f64> = raw
        .iter()
        .map(|value| round2(value / total * 100.0))
        .collect();
    if !support.is_empty() {
        let drift = round2(100.0 - support.iter().sum::<f64>());
        support[0] = round2(support[0] + drift);
    }
    for (party, value) in nation.parties.iter_mut().zip(support.iter()) {
        party.support_pct = *value;
    }
    let seats = hamilton(
        &nation.parties,
        nation.total_seats,
        nation.has_law("electoral_stability"),
    );
    for (party, seat) in nation.parties.iter_mut().zip(seats) {
        party.seats = seat;
    }
    let majority = nation.total_seats / 2 + 1;
    let incumbent: u32 = nation
        .parties
        .iter()
        .filter(|party| party.in_coalition)
        .map(|party| party.seats)
        .sum();
    if incumbent < majority {
        let mut opposition: Vec<usize> = nation
            .parties
            .iter()
            .enumerate()
            .filter(|(_, party)| !party.in_coalition)
            .map(|(index, _)| index)
            .collect();
        opposition.sort_by(|left, right| {
            nation.parties[*right]
                .seats
                .cmp(&nation.parties[*left].seats)
        });
        let anchor = opposition.first().copied().unwrap_or_else(|| {
            let mut all: Vec<usize> = (0..nation.parties.len()).collect();
            all.sort_by(|left, right| {
                nation.parties[*right]
                    .seats
                    .cmp(&nation.parties[*left].seats)
            });
            all[0]
        });
        let mut chosen = vec![nation.parties[anchor].id.clone()];
        let mut coalition_seats = nation.parties[anchor].seats;
        let anchor_party = nation.parties[anchor].clone();
        let mut candidates: Vec<usize> = (0..nation.parties.len())
            .filter(|index| *index != anchor)
            .collect();
        candidates.sort_by(|left, right| {
            let left_dist = ideology(&anchor_party, &nation.parties[*left])
                - if nation.parties[*left].in_coalition {
                    -0.35
                } else {
                    0.25
                };
            let right_dist = ideology(&anchor_party, &nation.parties[*right])
                - if nation.parties[*right].in_coalition {
                    -0.35
                } else {
                    0.25
                };
            left_dist
                .partial_cmp(&right_dist)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        for index in candidates {
            if coalition_seats >= majority {
                break;
            }
            chosen.push(nation.parties[index].id.clone());
            coalition_seats += nation.parties[index].seats;
        }
        for party in &mut nation.parties {
            party.in_coalition = chosen.iter().any(|id| id == &party.id);
        }
    }
    let cycle = nation.election_cycle_days.max(365);
    nation.next_election_day = day + cycle;
    nation.stability_pct = round2(clamp(nation.stability_pct + 5.0, 0.0, 100.0));
    nation.unrest_pct = round2(clamp(nation.unrest_pct - 8.0, 0.0, 100.0));
    let returning = player
        && !campaign.player_government
        && nation
            .parties
            .iter()
            .any(|party| party.is_player_party && party.in_coalition);
    if returning {
        nation.political_capital = round2(nation.political_capital.max(55.0));
        // Fresh electoral mandate honeymoon (Bug #2): prevents a newly elected
        // government taking over from opposition from collapsing 30 days later!
        nation.stability_pct = round2(nation.stability_pct.max(46.0));
        nation.unrest_pct = round2(nation.unrest_pct.min(52.0));
        nation.approval_pct = round2(nation.approval_pct.max(48.0));
        nation.coalition_cohesion = 68.0;
    }
    cabinet::realign(nation);
    if returning {
        promote_career_premier(nation);
    }
    if player {
        crate::campaign::finish_election(campaign, nation);
    }
}

/// Transition government control to an opposition-led coalition after a
/// parliamentary no-confidence fall (Issue #38): the player's party moves to
/// opposition, the largest non-player opposition party anchors the new
/// executive, and the cabinet realigns accordingly.
pub fn form_caretaker_opposition_government(nation: &mut NationEconomy) {
    if nation.parties.is_empty() {
        return;
    }
    let majority = nation.total_seats / 2 + 1;
    let mut rivals: Vec<usize> = nation
        .parties
        .iter()
        .enumerate()
        .filter(|(_, party)| !party.is_player_party && !party.in_coalition)
        .map(|(index, _)| index)
        .collect();
    if rivals.is_empty() {
        rivals = nation
            .parties
            .iter()
            .enumerate()
            .filter(|(_, party)| !party.is_player_party)
            .map(|(index, _)| index)
            .collect();
    }
    if rivals.is_empty() {
        return;
    }
    rivals.sort_by(|left, right| {
        nation.parties[*right]
            .seats
            .cmp(&nation.parties[*left].seats)
    });
    let anchor = rivals[0];
    let anchor_party = nation.parties[anchor].clone();
    let mut chosen = vec![anchor_party.id.clone()];
    let mut seats = anchor_party.seats;
    let mut candidates: Vec<usize> = nation
        .parties
        .iter()
        .enumerate()
        .filter(|(index, party)| *index != anchor && !party.is_player_party)
        .map(|(index, _)| index)
        .collect();
    candidates.sort_by(|left, right| {
        let left_dist = ideology(&anchor_party, &nation.parties[*left]);
        let right_dist = ideology(&anchor_party, &nation.parties[*right]);
        left_dist
            .partial_cmp(&right_dist)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for index in candidates {
        if seats >= majority {
            break;
        }
        chosen.push(nation.parties[index].id.clone());
        seats += nation.parties[index].seats;
    }
    for party in &mut nation.parties {
        party.in_coalition = chosen.iter().any(|id| id == &party.id);
    }
    cabinet::realign(nation);
}

/// shortcut: career politician id is not stored yet; default starts use pol_{iso}_premier
fn promote_career_premier(nation: &mut NationEconomy) {
    let career_id = format!("pol_{}_premier", nation.iso_num);
    let Some(career) = nation
        .politicians
        .iter()
        .position(|person| person.id == career_id)
    else {
        return;
    };
    let parties = nation.parties.clone();
    let leader_title = nation.leader_title.clone();
    for person in &mut nation.politicians {
        if person.ministry == Some(crate::cabinet::Ministry::HeadOfGovernment)
            && person.id != career_id
        {
            person.ministry = None;
            person.role_title = crate::politicians::build_reserve_role_title(person, &parties);
            person.tenure_days = 0;
            person.in_scandal = false;
            person.scandal_headline = None;
        }
    }
    let career = &mut nation.politicians[career];
    career.ministry = Some(crate::cabinet::Ministry::HeadOfGovernment);
    career.role_title = crate::politicians::build_ministry_role_title(
        crate::cabinet::Ministry::HeadOfGovernment,
        &leader_title,
    );
    career.tenure_days = 0;
    career.loyalty = 100.0;
    career.in_scandal = false;
    career.scandal_headline = None;
    crate::cabinet::apply_modifiers(nation);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OppositionAction {
    Obstruction,
    Rally,
    NoConfidence,
    MediaCampaign,
    ShadowBudget,
}

impl OppositionAction {
    pub const ALL: [Self; 5] = [
        Self::Obstruction,
        Self::MediaCampaign,
        Self::ShadowBudget,
        Self::Rally,
        Self::NoConfidence,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Self::Obstruction => "Ostruzionismo Parlamentare",
            Self::Rally => "Comizio opposizione",
            Self::NoConfidence => "Mozione di sfiducia",
            Self::MediaCampaign => "Campagna mediatica",
            Self::ShadowBudget => "Contro-manovra",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OppositionOutcome {
    pub message: String,
    pub news: Vec<crate::news::NewsDraft>,
}

#[allow(dead_code)]
pub fn perform_opposition(
    nation: &mut NationEconomy,
    campaign: &mut crate::campaign::CampaignState,
    day: u32,
    action: OppositionAction,
) -> Result<String, String> {
    perform_opposition_detailed(nation, campaign, day, action).map(|outcome| outcome.message)
}

pub fn perform_opposition_detailed(
    nation: &mut NationEconomy,
    campaign: &mut crate::campaign::CampaignState,
    day: u32,
    action: OppositionAction,
) -> Result<OppositionOutcome, String> {
    if campaign.player_government {
        return Err("Disponibile solo all'opposizione".into());
    }
    if !nation.parties.iter().any(|party| party.is_player_party) {
        return Err("Partito del giocatore assente".into());
    }
    let outcome = |message: String, news: Vec<crate::news::NewsDraft>| {
        Ok(OppositionOutcome { message, news })
    };
    match action {
        OppositionAction::Obstruction => {
            let cost = 10.0;
            if nation.political_capital < cost {
                return Err(format!(
                    "Capitale Politico insufficiente per l’ostruzionismo (servono {} punti).",
                    cost as u32
                ));
            }
            let player_party_name = nation
                .parties
                .iter()
                .find(|party| party.is_player_party)
                .map(|party| party.name.clone())
                .unwrap_or_else(|| "l’opposizione".into());
            nation.political_capital = round2(nation.political_capital - cost);
            boost_party_support(nation, 1.8, 0.9);
            nation.shift_all_groups(-2.5, &[]);
            nation.stability_pct = round2(clamp(nation.stability_pct - 4.5, 0.0, 100.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 2.5, 0.0, 100.0));
            let news = vec![crate::news::NewsDraft {
                day,
                category: "politics",
                severity: "warning",
                title: format!(
                    "Ostruzionismo in Aula a {}: lavori parlamentari rallentati",
                    nation.capital
                ),
                body: format!(
                    "Centinaia di emendamenti presentati da {player_party_name} mettono in difficoltà la maggioranza, erodendo la tenuta dell’esecutivo."
                ),
                nation_iso: nation.iso_num.clone(),
            }];
            outcome(
                "Ostruzionismo efficace! La maggioranza perde stabilità (-4.5%) e consenso in Aula."
                    .into(),
                news,
            )
        }
        OppositionAction::Rally => {
            spend(nation, 10.0)?;
            nation.shift_groups(&[
                (SocialGroupId::Workers, -4.0),
                (SocialGroupId::Youth, -4.0),
                (SocialGroupId::MiddleClass, -2.0),
                (SocialGroupId::Business, -2.0),
                (SocialGroupId::Retirees, -2.0),
                (SocialGroupId::Farmers, -2.0),
                (SocialGroupId::Greens, -2.0),
            ]);
            boost_party_support(nation, 3.5, 0.0);
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 3.5, 0.0, 100.0));
            nation.stability_pct = round2(clamp(nation.stability_pct - 2.5, 0.0, 100.0));
            outcome("Manifestazione riuscita".into(), Vec::new())
        }
        OppositionAction::MediaCampaign => {
            spend(nation, 12.0)?;
            nation.shift_groups(&[
                (SocialGroupId::Workers, -4.5),
                (SocialGroupId::Youth, -4.5),
                (SocialGroupId::MiddleClass, -4.5),
                (SocialGroupId::Business, -4.5),
                (SocialGroupId::Retirees, -4.5),
                (SocialGroupId::Farmers, -4.5),
                (SocialGroupId::Greens, -4.5),
            ]);
            boost_party_support(nation, 2.6, 0.8);
            nation.stability_pct = round2(clamp(nation.stability_pct - 4.5, 0.0, 100.0));
            outcome("Campagna mediatica efficace".into(), Vec::new())
        }
        OppositionAction::ShadowBudget => {
            spend(nation, 14.0)?;
            nation.shift_groups(&[
                (SocialGroupId::MiddleClass, -3.5),
                (SocialGroupId::Business, -3.5),
                (SocialGroupId::Workers, -2.0),
                (SocialGroupId::Youth, -2.0),
                (SocialGroupId::Retirees, -2.0),
                (SocialGroupId::Farmers, -2.0),
                (SocialGroupId::Greens, -2.0),
            ]);
            boost_party_support(nation, 4.4, 0.0);
            nation.stability_pct = round2(clamp(nation.stability_pct - 2.5, 0.0, 100.0));
            outcome("Contro-manovra presentata".into(), Vec::new())
        }
        OppositionAction::NoConfidence => {
            if nation.political_capital < 20.0 {
                return Err("Capitale politico insufficiente".into());
            }
            if nation.approval_pct >= 42.0 && nation.stability_pct >= 45.0 {
                return Err("La maggioranza regge ancora".into());
            }
            spend(nation, 20.0)?;
            nation.stability_pct = round2(clamp(nation.stability_pct - 6.0, 0.0, 100.0));
            run_election(nation, day, true, campaign);
            outcome(
                if campaign.player_government {
                    "Sfiducia approvata, sei tornato al governo".into()
                } else {
                    "Sfiducia approvata, resti all'opposizione".into()
                },
                Vec::new(),
            )
        }
    }
}

fn spend(nation: &mut NationEconomy, cost: f64) -> Result<(), String> {
    if nation.political_capital < cost {
        return Err("Capitale politico insufficiente".into());
    }
    nation.political_capital = round2(nation.political_capital - cost);
    Ok(())
}

fn boost_party_support(nation: &mut NationEconomy, player_delta: f64, allies_delta: f64) {
    for party in &mut nation.parties {
        if party.is_player_party {
            party.support_pct = clamp(party.support_pct + player_delta, 3.0, 65.0);
        } else if !party.in_coalition && allies_delta != 0.0 {
            party.support_pct = clamp(party.support_pct + allies_delta, 3.0, 60.0);
        } else if party.in_coalition {
            party.support_pct = clamp(party.support_pct - player_delta * 0.45, 3.0, 60.0);
        }
    }
    let sum: f64 = nation.parties.iter().map(|party| party.support_pct).sum();
    if sum <= 0.0 {
        return;
    }
    for party in &mut nation.parties {
        party.support_pct = round2(party.support_pct / sum * 100.0);
    }
}

fn hamilton(parties: &[Party], total_seats: u32, has_stability_bonus: bool) -> Vec<u32> {
    if parties.is_empty() || total_seats == 0 {
        return Vec::new();
    }
    let bonus_seats = if has_stability_bonus {
        js_round(f64::from(total_seats) * 0.05).max(1.0) as u32
    } else {
        0
    };
    let distributable = total_seats
        .saturating_sub(bonus_seats)
        .max(parties.len() as u32);
    let support_sum: f64 = parties.iter().map(|party| party.support_pct.max(0.1)).sum();
    let exact: Vec<f64> = parties
        .iter()
        .map(|party| party.support_pct.max(0.1) / support_sum * f64::from(distributable))
        .collect();
    let mut floors: Vec<u32> = exact.iter().map(|value| value.floor() as u32).collect();
    let mut assigned: u32 = floors.iter().sum();
    let mut remainders: Vec<(usize, f64)> = exact
        .iter()
        .enumerate()
        .map(|(index, value)| (index, value - f64::from(floors[index])))
        .collect();
    remainders.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut cursor = 0;
    while assigned < distributable && !remainders.is_empty() {
        floors[remainders[cursor % remainders.len()].0] += 1;
        assigned += 1;
        cursor += 1;
    }
    if bonus_seats > 0 {
        let mut top = 0;
        for index in 1..parties.len() {
            if parties[index].support_pct > parties[top].support_pct {
                top = index;
            }
        }
        floors[top] += bonus_seats;
    }
    let mut current: u32 = floors.iter().sum();
    while current > total_seats {
        let Some(index) = floors.iter().position(|seat| *seat > 1) else {
            break;
        };
        floors[index] -= 1;
        current -= 1;
    }
    while current < total_seats {
        floors[0] += 1;
        current += 1;
    }
    floors
}

fn ideology(left: &Party, right: &Party) -> f64 {
    let econ = left.econ_axis - right.econ_axis;
    let social = left.social_axis - right.social_axis;
    let green = left.green_axis - right.green_axis;
    (econ * econ + social * social + green * green).sqrt()
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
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
    use crate::economy::economy_for;

    #[test]
    fn electoral_stability_gives_the_leader_the_bonus_seats() {
        let nation = economy_for("380").expect("italy");
        let plain = hamilton(&nation.parties, nation.total_seats, false);
        let boosted = hamilton(&nation.parties, nation.total_seats, true);
        let fdi = nation
            .parties
            .iter()
            .position(|party| party.id == "it_fdi")
            .expect("fdi");
        assert_eq!(plain.iter().sum::<u32>(), 400);
        assert_eq!(boosted.iter().sum::<u32>(), 400);
        assert_eq!(plain[fdi], 123);
        assert_eq!(boosted[fdi], 137);
    }

    #[test]
    fn obstruction_matches_web_costs_effects_and_news() {
        let mut nation = economy_for("380").expect("italy");
        crate::economy::reseat_player_party_for_role(&mut nation, "380", false);
        let mut campaign = crate::campaign::CampaignState {
            player_government: false,
            ..Default::default()
        };
        nation.political_capital = 50.0;
        let before = nation.clone();
        let approval_before = before.approval_pct;
        let stability_before = before.stability_pct;
        let unrest_before = before.unrest_pct;
        let result = perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            42,
            OppositionAction::Obstruction,
        )
        .expect("obstruction");
        assert_eq!(
            result.message,
            "Ostruzionismo efficace! La maggioranza perde stabilità (-4.5%) e consenso in Aula."
        );
        assert_eq!(nation.political_capital, 40.0);
        assert_eq!(
            nation.stability_pct,
            round2(clamp(stability_before - 4.5, 0.0, 100.0))
        );
        assert_eq!(
            nation.unrest_pct,
            round2(clamp(unrest_before + 2.5, 0.0, 100.0))
        );
        for (old, new) in before.social_groups.iter().zip(&nation.social_groups) {
            assert_eq!(new.approval, round2(clamp(old.approval - 2.5, 0.0, 100.0)));
        }
        assert!(nation.approval_pct < approval_before);
        let support_sum: f64 = nation.parties.iter().map(|party| party.support_pct).sum();
        assert!((support_sum - 100.0).abs() < 0.01);
        let player_before = before
            .parties
            .iter()
            .find(|party| party.is_player_party)
            .expect("player party");
        let player_after = nation
            .parties
            .iter()
            .find(|party| party.is_player_party)
            .expect("player party");
        assert!(player_after.support_pct > player_before.support_pct);
        let ally_before = before
            .parties
            .iter()
            .find(|party| !party.is_player_party && !party.in_coalition)
            .expect("opposition ally");
        let ally_after = nation
            .parties
            .iter()
            .find(|party| party.id == ally_before.id)
            .expect("opposition ally");
        assert!(ally_after.support_pct > ally_before.support_pct);
        let ruling_before = before
            .parties
            .iter()
            .find(|party| party.in_coalition)
            .expect("ruling party");
        let ruling_after = nation
            .parties
            .iter()
            .find(|party| party.id == ruling_before.id)
            .expect("ruling party");
        assert!(ruling_after.support_pct < ruling_before.support_pct);

        assert_eq!(result.news.len(), 1);
        let draft = &result.news[0];
        assert_eq!(draft.day, 42);
        assert_eq!(draft.category, "politics");
        assert_eq!(draft.severity, "warning");
        assert_eq!(
            draft.title,
            format!(
                "Ostruzionismo in Aula a {}: lavori parlamentari rallentati",
                before.capital
            )
        );
        assert_eq!(
            draft.body,
            format!(
                "Centinaia di emendamenti presentati da {} mettono in difficoltà la maggioranza, erodendo la tenuta dell’esecutivo.",
                player_before.name
            )
        );
        assert_eq!(draft.nation_iso, "380");

        nation.political_capital = 9.0;
        let err = perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            42,
            OppositionAction::Obstruction,
        )
        .expect_err("insufficient capital");
        assert_eq!(
            err,
            "Capitale Politico insufficiente per l’ostruzionismo (servono 10 punti)."
        );
        assert_eq!(nation.political_capital, 9.0);

        assert_eq!(OppositionAction::ALL.len(), 5);
        assert!(OppositionAction::ALL.contains(&OppositionAction::Obstruction));
        assert_eq!(
            OppositionAction::Obstruction.title(),
            "Ostruzionismo Parlamentare"
        );
    }
}
