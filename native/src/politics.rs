use crate::cabinet::{self, Party};
use crate::diplomacy::DiplomacyState;
use crate::economy::{NationEconomy, SocialGroupId};
use crate::news::NewsDraft;

/// Web `applyEuFederationMilestone` (`politics.ts:59-112`): at 100% UE
/// members receive the federation bonus and the historical news fires once.
pub fn apply_eu_federation_milestone(
    player: &str,
    diplomacy: &mut DiplomacyState,
    nations: &mut [NationEconomy],
    day: u32,
) -> Option<NewsDraft> {
    if diplomacy.eu_federated || diplomacy.eu_federation_progress < 100.0 {
        return None;
    }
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
        nation.move_treasury(bonus);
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
    player: &str,
    nations: &mut [NationEconomy],
    order: &[String],
    day: u32,
    player_only: bool,
    campaign: &mut crate::campaign::CampaignState,
    rng: &mut impl FnMut() -> f64,
) {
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
        let is_player = nations[index].iso_num == player;
        run_election(&mut nations[index], day, is_player, campaign, rng);
    }
}

fn run_election(
    nation: &mut NationEconomy,
    day: u32,
    player: bool,
    campaign: &mut crate::campaign::CampaignState,
    rng: &mut impl FnMut() -> f64,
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
    // Issue #137: bound single-election government swing and distribute opposition
    // gains across opposition parties instead of lifting every challenger at once.
    // Issue #194: for the player, severe fiscal distress, war and strikes weigh directly.
    let appr_part = (nation.approval_pct - 45.0) * 0.16;
    let infl_part = -(nation.inflation_pct - 4.0).max(0.0) * 0.45;
    let unemp_part = -(nation.unemployment_pct - 8.0).max(0.0) * 0.35;
    let growth_part = (nation.gdp_growth_pct - 1.0) * 0.65;
    let unrest_part = -(nation.unrest_pct - 40.0).max(0.0) * 0.08;
    let (cash_part, spread_part, war_part, strike_part) = if player && campaign.player_government {
        let cash = if nation.treasury_b < 0.0 && nation.gdp_b > 0.0 {
            -(((-nation.treasury_b) / nation.gdp_b) * 140.0).min(4.5)
        } else {
            0.0
        };
        let spread = -((nation.spread_bps - 180.0).max(0.0) / 70.0).min(4.0);
        let war = -(nation.war_count * 1.4).min(2.8);
        let strikes = -(nation.active_strikes().len() as f64 * 1.1).min(2.5);
        (cash, spread, war, strikes)
    } else {
        (0.0, 0.0, 0.0, 0.0)
    };
    let mut gov = clamp(
        appr_part + infl_part + unemp_part + growth_part + unrest_part,
        -5.0,
        5.0,
    );
    let crisis_drag = cash_part + spread_part + war_part + strike_part;
    // Issue #209: whoever has just lost the government earns no protest vote from the
    // state it left behind, and pays for the reason of the fall.
    let fall = if player {
        campaign.recent_fall(day)
    } else {
        None
    };
    let inherited_record = fall.is_some() && !campaign.player_government && gov < 0.0;
    if inherited_record {
        gov = 0.0;
    }
    let fall_penalty = fall.map_or(0.0, |fall| fall.cause.vote_penalty());
    let opp_count = nation
        .parties
        .iter()
        .filter(|party| !party.in_coalition)
        .count()
        .max(1) as f64;
    let swing = if player {
        crate::campaign::election_boost(campaign, nation)
    } else {
        0.0
    };
    let player_before = nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .map(|party| (party.name.clone(), party.support_pct, party.in_coalition));
    let mut player_mood_delta = 0.0;
    let mut player_shift_delta = 0.0;
    let raw: Vec<f64> = nation
        .parties
        .iter()
        .enumerate()
        .map(|(index, party)| {
            let effective_gov = if inherited_record {
                gov
            } else {
                gov + crisis_drag
            };
            let perf = if party.in_coalition {
                effective_gov * if crisis_drag < -0.5 { 0.78 } else { 0.38 }
            } else {
                -effective_gov * (if crisis_drag < -0.5 { 0.65 } else { 0.45 } / opp_count.sqrt())
            };
            let mood = if party.econ_axis < 0.0 {
                left * party.econ_axis.abs()
            } else {
                market * party.econ_axis.abs()
            } + green * party.green_axis;
            let wave = (((day + 17) as f64) * ((index + 1) as f64) * 0.73).sin() * 0.7;
            let noise = (rng().clamp(0.0, 1.0) - 0.5) * 2.2;
            let shift = wave + noise;
            let campaign_swing = if party.is_player_party {
                player_mood_delta = mood;
                player_shift_delta = shift;
                swing - fall_penalty
            } else {
                0.0
            };
            clamp(
                party.support_pct + perf + mood + shift + campaign_swing,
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
    // Votes become seats through the same electoral system that produced the
    // opening parliament. Plain proportional seats would strip the majority
    // from every government elected on a majoritarian map (UK, France).
    let seat_weights: Vec<f64> = nation
        .parties
        .iter()
        .map(|party| crate::economy::opening_seat_weight(&nation.iso_num, &party.id))
        .collect();
    let seats = hamilton(
        &nation.parties,
        &seat_weights,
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
    if returning && fall.is_none() {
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
        let player_party_after = nation.parties.iter().find(|party| party.is_player_party);
        if let (Some((party_name, before_pct, was_coalition)), Some(after_party)) =
            (player_before, player_party_after)
        {
            let coalition_seats: u32 = nation
                .parties
                .iter()
                .filter(|party| party.in_coalition)
                .map(|party| party.seats)
                .sum();
            let gov_sign = if inherited_record {
                0.0
            } else if was_coalition {
                0.38
            } else {
                -(0.45 / opp_count.sqrt())
            };
            let econ_delta = (infl_part + unemp_part + growth_part) * gov_sign;
            let appr_delta = appr_part * gov_sign;
            let unrest_delta = unrest_part * gov_sign;
            let mut drivers = vec![
                crate::campaign::ElectionDriver {
                    label: "Campagna elettorale".into(),
                    delta: round2(swing),
                    detail: if campaign.actions_taken_since_election == 0 && !was_coalition {
                        "Nessuna azione di campagna svolta: nessun bonus elettorale.".into()
                    } else {
                        format!(
                            "Slancio {:+.1}, credibilità {:.0}/100 ({} azioni).",
                            campaign.momentum,
                            campaign.credibility,
                            campaign.actions_taken_since_election
                        )
                    },
                },
                crate::campaign::ElectionDriver {
                    label: "Giudizio sul governo".into(),
                    delta: round2(appr_delta),
                    detail: format!("Consenso esecutivo al voto: {:.1}%.", nation.approval_pct),
                },
                crate::campaign::ElectionDriver {
                    label: "Andamento economico".into(),
                    delta: round2(econ_delta),
                    detail: format!(
                        "PIL {:+.1}%, inflazione {:.1}%, disoccupazione {:.1}%.",
                        nation.gdp_growth_pct, nation.inflation_pct, nation.unemployment_pct
                    ),
                },
                crate::campaign::ElectionDriver {
                    label: "Clima sociale".into(),
                    delta: round2(unrest_delta),
                    detail: format!("Tensioni e proteste al {:.0}%.", nation.unrest_pct),
                },
                crate::campaign::ElectionDriver {
                    label: "Ceti ed elettorato".into(),
                    delta: round2(player_mood_delta),
                    detail: "Allineamento tra profilo del partito e umore dei gruppi sociali."
                        .into(),
                },
                crate::campaign::ElectionDriver {
                    label: "Affluenza e volata finale".into(),
                    delta: round2(player_shift_delta),
                    detail: "Oscillazione fisiologica di fine campagna e mobilitazione alle urne."
                        .into(),
                },
            ];
            if let Some(fall) = fall {
                drivers.push(crate::campaign::ElectionDriver {
                    label: "Caduta del governo".into(),
                    delta: -fall_penalty,
                    detail: format!(
                        "Gli elettori ricordano la caduta per {}.",
                        fall.cause.label()
                    ),
                });
            }
            drivers.sort_by(|a, b| {
                b.delta
                    .abs()
                    .partial_cmp(&a.delta.abs())
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            campaign.last_election_report = Some(crate::campaign::ElectionReport {
                day,
                player_won: after_party.in_coalition,
                player_party_name: party_name,
                player_support_before: round2(before_pct),
                player_support_after: round2(after_party.support_pct),
                player_seats: after_party.seats,
                coalition_seats,
                majority_needed: majority,
                drivers,
            });
        }
        crate::campaign::finish_election(campaign, nation, day);
    }
}

/// Days to the vote after a fall, with a new majority or without one (#209).
const ELECTION_AFTER_FALL_DAYS: u32 = 180;
const ELECTION_WITHOUT_MAJORITY_DAYS: u32 = 60;
/// Days after a fall in which the player cannot table a no-confidence motion (#209).
pub const NO_CONFIDENCE_LOCK_DAYS: u32 = 180;

/// Whether the other parties together hold a majority of the seats.
pub fn rivals_have_majority(nation: &NationEconomy) -> bool {
    let seats: u32 = nation
        .parties
        .iter()
        .filter(|party| !party.is_player_party)
        .map(|party| party.seats)
        .sum();
    seats > nation.total_seats / 2
}

pub fn election_day_after_fall(nation: &NationEconomy, day: u32) -> u32 {
    day + if rivals_have_majority(nation) {
        ELECTION_AFTER_FALL_DAYS
    } else {
        ELECTION_WITHOUT_MAJORITY_DAYS
    }
}

/// Why the no-confidence motion is not available on `day`, and until when.
pub fn no_confidence_wait_note(
    campaign: &crate::campaign::CampaignState,
    day: u32,
) -> Option<String> {
    let left = opposition_cooldown_left(campaign, OppositionAction::NoConfidence, day);
    if left == 0 {
        return None;
    }
    let until = crate::diplomacy::format_italian_date(day + left);
    let after_fall = campaign
        .last_fall
        .is_some_and(|fall| day < fall.day + NO_CONFIDENCE_LOCK_DAYS);
    Some(if after_fall {
        format!("Non disponibile fino al {until}: il tuo governo è appena caduto.")
    } else {
        format!("Non disponibile fino al {until}: mozione già votata da poco.")
    })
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

    pub fn id(self) -> &'static str {
        match self {
            Self::Obstruction => "obstruction",
            Self::Rally => "rally",
            Self::NoConfidence => "no_confidence",
            Self::MediaCampaign => "media_campaign",
            Self::ShadowBudget => "shadow_budget",
        }
    }

    pub fn cooldown_days(self) -> u32 {
        match self {
            Self::Obstruction => 21,
            Self::Rally => 20,
            Self::MediaCampaign => 18,
            Self::ShadowBudget => 28,
            Self::NoConfidence => 60,
        }
    }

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

/// Window (in days) during which repeating the same opposition action yields diminishing returns (#134).
pub const OPPOSITION_FATIGUE_WINDOW_DAYS: u32 = 90;

pub fn opposition_cooldown_left(
    campaign: &crate::campaign::CampaignState,
    action: OppositionAction,
    day: u32,
) -> u32 {
    campaign
        .opposition_cooldowns
        .get(action.id())
        .copied()
        .unwrap_or(0)
        .saturating_sub(day)
}

/// Effectiveness multiplier (`1.0`, `0.72`, `0.50`, `0.35`) for repeating an opposition action (#134).
pub fn opposition_effectiveness(
    campaign: &crate::campaign::CampaignState,
    action: OppositionAction,
    day: u32,
) -> f64 {
    let last_day = campaign
        .opposition_last_day
        .get(action.id())
        .copied()
        .unwrap_or(0);
    let recent = if last_day > 0 && day.saturating_sub(last_day) <= OPPOSITION_FATIGUE_WINDOW_DAYS {
        campaign
            .opposition_recent_uses
            .get(action.id())
            .copied()
            .unwrap_or(0)
    } else {
        0
    };
    match recent {
        0 => 1.0,
        1 => 0.72,
        2 => 0.50,
        _ => 0.35,
    }
}

/// Projected parliamentary vote on a No-Confidence motion (#134).
#[derive(Clone, Debug, PartialEq)]
pub struct NoConfidenceForecast {
    pub for_seats: u32,
    pub against_seats: u32,
    pub majority_needed: u32,
    pub defector_seats: u32,
    pub cohesion: f64,
    pub will_pass: bool,
}

/// Compute parliamentary no-confidence seat math from opposition seats, coalition
/// cohesion, government weakness, and franchi tiratori (#134).
pub fn forecast_no_confidence(nation: &NationEconomy, day: u32) -> NoConfidenceForecast {
    let total = nation.total_seats;
    let majority_needed = total / 2 + 1;
    let coalition_seats: u32 = nation
        .parties
        .iter()
        .filter(|party| party.in_coalition)
        .map(|party| party.seats)
        .sum();
    let opposition_seats: u32 = nation
        .parties
        .iter()
        .filter(|party| !party.in_coalition)
        .map(|party| party.seats)
        .sum();
    let cohesion = nation.coalition_cohesion;
    let cohesion_factor = (70.0 - cohesion).max(0.0) * 0.0055;
    let approval_factor = (42.0 - nation.approval_pct).max(0.0) * 0.009;
    let stability_factor = (45.0 - nation.stability_pct).max(0.0) * 0.007;
    let unrest_factor = (nation.unrest_pct - 40.0).max(0.0) * 0.003;
    let wave = ((day as f64 * 0.37 + cohesion * 0.11).sin()) * 0.025;
    let defect_ratio = clamp(
        cohesion_factor + approval_factor + stability_factor + unrest_factor + wave,
        0.0,
        0.42,
    );
    let defector_seats =
        ((f64::from(coalition_seats) * defect_ratio).round() as u32).min(coalition_seats);
    let for_seats = (opposition_seats + defector_seats).min(total);
    let against_seats = total.saturating_sub(for_seats);
    NoConfidenceForecast {
        for_seats,
        against_seats,
        majority_needed,
        defector_seats,
        cohesion,
        will_pass: for_seats >= majority_needed,
    }
}

fn record_opposition_use(
    campaign: &mut crate::campaign::CampaignState,
    action: OppositionAction,
    day: u32,
) {
    let id = action.id().to_string();
    let last_day = campaign.opposition_last_day.get(&id).copied().unwrap_or(0);
    let prev = if last_day > 0 && day.saturating_sub(last_day) <= OPPOSITION_FATIGUE_WINDOW_DAYS {
        campaign
            .opposition_recent_uses
            .get(&id)
            .copied()
            .unwrap_or(0)
    } else {
        0
    };
    campaign.opposition_recent_uses.insert(id.clone(), prev + 1);
    campaign.opposition_last_day.insert(id.clone(), day);
    campaign
        .opposition_cooldowns
        .insert(id, day + action.cooldown_days());
    campaign.actions_taken_since_election = campaign.actions_taken_since_election.saturating_add(1);
}

#[derive(Clone, Debug, PartialEq)]
pub struct OppositionOutcome {
    pub message: String,
    pub news: Vec<crate::news::NewsDraft>,
}

/// Message-only wrapper used by the engine tests.
#[cfg(test)]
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
    if action == OppositionAction::NoConfidence {
        if let Some(note) = no_confidence_wait_note(campaign, day) {
            return Err(note);
        }
    }
    let cd_left = opposition_cooldown_left(campaign, action, day);
    if cd_left > 0 {
        return Err(format!(
            "{} disponibile tra {cd_left} giorni.",
            action.title()
        ));
    }
    let eff = opposition_effectiveness(campaign, action, day);
    let eff_pct = (eff * 100.0).round() as u32;
    let outcome = |message: String, news: Vec<crate::news::NewsDraft>| {
        Ok(OppositionOutcome { message, news })
    };
    match action {
        OppositionAction::Obstruction => {
            let player_party_name = nation
                .parties
                .iter()
                .find(|party| party.is_player_party)
                .map(|party| party.name.clone())
                .unwrap_or_else(|| "l’opposizione".into());
            boost_party_support(nation, 1.8 * eff, 0.9 * eff);
            nation.shift_all_groups(-2.5 * eff, &[]);
            nation.stability_pct = round2(clamp(nation.stability_pct - 4.5 * eff, 0.0, 100.0));
            nation.coalition_cohesion =
                round2(clamp(nation.coalition_cohesion - 4.0 * eff, 0.0, 100.0));
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 2.5 * eff, 0.0, 100.0));
            record_opposition_use(campaign, action, day);
            let news = vec![crate::news::NewsDraft {
                day,
                category: "politics",
                severity: "warning",
                title: format!(
                    "Ostruzionismo in Aula a {}: lavori parlamentari rallentati",
                    nation.capital
                ),
                body: format!(
                    "Centinaia di emendamenti presentati da {player_party_name} mettono in difficoltà la maggioranza, erodendo stabilità e coesione dell’esecutivo (efficacia {eff_pct}%)."
                ),
                nation_iso: nation.iso_num.clone(),
            }];
            outcome(
                format!(
                    "Ostruzionismo efficace ({eff_pct}%)! La maggioranza perde stabilità (-{:.1}%) e coesione.",
                    4.5 * eff
                ),
                news,
            )
        }
        OppositionAction::Rally => {
            nation.shift_groups(&[
                (SocialGroupId::Workers, -4.0 * eff),
                (SocialGroupId::Youth, -4.0 * eff),
                (SocialGroupId::MiddleClass, -2.0 * eff),
                (SocialGroupId::Business, -2.0 * eff),
                (SocialGroupId::Retirees, -2.0 * eff),
                (SocialGroupId::Farmers, -2.0 * eff),
                (SocialGroupId::Greens, -2.0 * eff),
            ]);
            boost_party_support(nation, 3.5 * eff, 0.0);
            nation.unrest_pct = round2(clamp(nation.unrest_pct + 3.5 * eff, 0.0, 100.0));
            nation.stability_pct = round2(clamp(nation.stability_pct - 2.5 * eff, 0.0, 100.0));
            record_opposition_use(campaign, action, day);
            outcome(
                format!("Manifestazione riuscita (efficacia {eff_pct}%)."),
                Vec::new(),
            )
        }
        OppositionAction::MediaCampaign => {
            nation.shift_all_groups(-4.5 * eff, &[]);
            boost_party_support(nation, 2.6 * eff, 0.8 * eff);
            nation.stability_pct = round2(clamp(nation.stability_pct - 4.5 * eff, 0.0, 100.0));
            nation.coalition_cohesion =
                round2(clamp(nation.coalition_cohesion - 2.5 * eff, 0.0, 100.0));
            record_opposition_use(campaign, action, day);
            outcome(
                format!("Campagna mediatica efficace (efficacia {eff_pct}%)."),
                Vec::new(),
            )
        }
        OppositionAction::ShadowBudget => {
            nation.shift_groups(&[
                (SocialGroupId::MiddleClass, -3.5 * eff),
                (SocialGroupId::Business, -3.5 * eff),
                (SocialGroupId::Workers, -2.0 * eff),
                (SocialGroupId::Youth, -2.0 * eff),
                (SocialGroupId::Retirees, -2.0 * eff),
                (SocialGroupId::Farmers, -2.0 * eff),
                (SocialGroupId::Greens, -2.0 * eff),
            ]);
            boost_party_support(nation, 4.4 * eff, 0.0);
            nation.stability_pct = round2(clamp(nation.stability_pct - 2.5 * eff, 0.0, 100.0));
            nation.coalition_cohesion =
                round2(clamp(nation.coalition_cohesion - 2.0 * eff, 0.0, 100.0));
            record_opposition_use(campaign, action, day);
            outcome(
                format!("Contro-manovra presentata (efficacia {eff_pct}%)."),
                Vec::new(),
            )
        }
        OppositionAction::NoConfidence => {
            if nation.approval_pct >= 42.0 && nation.stability_pct >= 45.0 {
                return Err("La maggioranza regge ancora".into());
            }
            let vote = forecast_no_confidence(nation, day);
            record_opposition_use(campaign, action, day);
            if !vote.will_pass {
                // Issue #134: rejected no-confidence has a political cost and does NOT trigger elections.
                nation.shift_all_groups(2.0, &[]);
                nation.stability_pct = round2(clamp(nation.stability_pct + 3.0, 0.0, 100.0));
                nation.coalition_cohesion =
                    round2(clamp(nation.coalition_cohesion + 4.0, 0.0, 100.0));
                campaign.credibility = clamp(campaign.credibility - 4.0, 10.0, 100.0).round();
                campaign.momentum = round2(clamp(campaign.momentum - 3.0, -20.0, 30.0));
                let news = vec![crate::news::NewsDraft {
                    day,
                    category: "politics",
                    severity: "warning",
                    title: format!("{}: mozione di sfiducia respinta in Aula", nation.name),
                    body: format!(
                        "La Camera respinge la sfiducia ({} favorevoli, {} contrari; soglia {}, franchi tiratori {}). La maggioranza si ricompatta (-4 Credibilità, -3 Slancio).",
                        vote.for_seats, vote.against_seats, vote.majority_needed, vote.defector_seats
                    ),
                    nation_iso: nation.iso_num.clone(),
                }];
                return outcome(
                    format!(
                        "Sfiducia respinta ({} / {} seggi, soglia {}). La maggioranza resiste (-4 Credibilità).",
                        vote.for_seats, vote.against_seats, vote.majority_needed
                    ),
                    news,
                );
            }
            nation.stability_pct = round2(clamp(nation.stability_pct - 6.0, 0.0, 100.0));
            let mut fixed_rng = || 0.5;
            run_election(nation, day, true, campaign, &mut fixed_rng);
            let news = vec![crate::news::NewsDraft {
                day,
                category: "politics",
                severity: "critical",
                title: format!("{}: sfiducia approvata, cade il governo!", nation.name),
                body: format!(
                    "La Camera vota la sfiducia ({} favorevoli, {} contrari; franchi tiratori {}). Elezioni anticipate convocate subito.",
                    vote.for_seats, vote.against_seats, vote.defector_seats
                ),
                nation_iso: nation.iso_num.clone(),
            }];
            outcome(
                if campaign.player_government {
                    format!(
                        "Sfiducia approvata ({} / {} seggi), sei tornato al governo!",
                        vote.for_seats, vote.against_seats
                    )
                } else {
                    format!(
                        "Sfiducia approvata ({} / {} seggi), resti all'opposizione.",
                        vote.for_seats, vote.against_seats
                    )
                },
                news,
            )
        }
    }
}

pub(crate) fn boost_party_support(
    nation: &mut NationEconomy,
    player_delta: f64,
    allies_delta: f64,
) {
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

/// Largest-remainder apportionment of `support_pct * seat_weights`.
/// A weight of 1.0 for every party is plain proportional representation.
fn hamilton(
    parties: &[Party],
    seat_weights: &[f64],
    total_seats: u32,
    has_stability_bonus: bool,
) -> Vec<u32> {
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
    let weighted: Vec<f64> = parties
        .iter()
        .zip(seat_weights)
        .map(|(party, weight)| party.support_pct.max(0.1) * weight)
        .collect();
    let weighted_sum: f64 = weighted.iter().sum();
    let exact: Vec<f64> = weighted
        .iter()
        .map(|value| value / weighted_sum * f64::from(distributable))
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
        let proportional = vec![1.0; nation.parties.len()];
        let plain = hamilton(&nation.parties, &proportional, nation.total_seats, false);
        let boosted = hamilton(&nation.parties, &proportional, nation.total_seats, true);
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
            "Ostruzionismo efficace (100%)! La maggioranza perde stabilità (-4.5%) e coesione."
        );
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
                "Centinaia di emendamenti presentati da {} mettono in difficoltà la maggioranza, erodendo stabilità e coesione dell’esecutivo (efficacia 100%).",
                player_before.name
            )
        );
        assert_eq!(draft.nation_iso, "380");

        // Cooldown (not CP) blocks immediate repeat of Obstruction (#266).
        let err = perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            43,
            OppositionAction::Obstruction,
        )
        .expect_err("cooldown");
        assert!(err.contains("disponibile"), "unexpected err: {err}");

        assert_eq!(OppositionAction::ALL.len(), 5);
        assert!(OppositionAction::ALL.contains(&OppositionAction::Obstruction));
        assert_eq!(
            OppositionAction::Obstruction.title(),
            "Ostruzionismo Parlamentare"
        );
    }

    #[test]
    fn issue134_opposition_cooldown_diminishing_returns_and_no_confidence_vote() {
        let mut nation = economy_for("380").expect("italy");
        crate::economy::reseat_player_party_for_role(&mut nation, "380", false);
        let mut campaign = crate::campaign::CampaignState {
            player_government: false,
            credibility: 78.0,
            momentum: 4.0,
            ..Default::default()
        };
        nation.coalition_cohesion = 72.0;

        // 1. Repeated media campaign on the same day is rejected by cooldown.
        let appr0 = nation.approval_pct;
        perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            5,
            OppositionAction::MediaCampaign,
        )
        .expect("1st media campaign");
        let drop1 = appr0 - nation.approval_pct;
        assert!(
            perform_opposition_detailed(
                &mut nation,
                &mut campaign,
                5,
                OppositionAction::MediaCampaign,
            )
            .is_err(),
            "2nd media campaign on same day must be blocked"
        );
        assert!(opposition_cooldown_left(&campaign, OppositionAction::MediaCampaign, 5) > 0);

        // 2. After cooldown expires within fatigue window, diminishing returns apply (72%).
        let day2 = 5 + OppositionAction::MediaCampaign.cooldown_days();
        let appr1 = nation.approval_pct;
        perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            day2,
            OppositionAction::MediaCampaign,
        )
        .expect("2nd media campaign after cooldown");
        let drop2 = appr1 - nation.approval_pct;
        assert!(
            drop2 < drop1 * 0.85,
            "diminishing returns must reduce impact: drop1={drop1:.2}, drop2={drop2:.2}"
        );

        // 3. Rejected no-confidence vote costs CP, lowers credibility, and does NOT call elections.
        nation.approval_pct = 40.0;
        nation.stability_pct = 44.0;
        nation.coalition_cohesion = 75.0;
        let vote = forecast_no_confidence(&nation, 40);
        assert!(
            !vote.will_pass,
            "strong coalition should defeat no-confidence"
        );
        let cred_before = campaign.credibility;
        let next_elec_before = nation.next_election_day;
        let res = perform_opposition_detailed(
            &mut nation,
            &mut campaign,
            40,
            OppositionAction::NoConfidence,
        )
        .expect("motion voted");
        assert!(res.message.contains("respinta"));
        assert!(!campaign.player_government);
        assert_eq!(nation.next_election_day, next_elec_before);
        assert!(campaign.credibility < cred_before);
        assert!(opposition_cooldown_left(&campaign, OppositionAction::NoConfidence, 40) == 60);

        // 4. Passed no-confidence vote when coalition collapses triggers elections.
        let mut fragile = economy_for("380").expect("italy");
        crate::economy::reseat_player_party_for_role(&mut fragile, "380", false);
        let mut frag_camp = crate::campaign::CampaignState {
            player_government: false,
            credibility: 80.0,
            momentum: 12.0,
            actions_taken_since_election: 5,
            ..Default::default()
        };
        fragile.approval_pct = 20.0;
        fragile.stability_pct = 20.0;
        fragile.coalition_cohesion = 20.0;
        let vote_pass = forecast_no_confidence(&fragile, 50);
        assert!(vote_pass.will_pass, "collapsed coalition should lose vote");
        let pass_res = perform_opposition_detailed(
            &mut fragile,
            &mut frag_camp,
            50,
            OppositionAction::NoConfidence,
        )
        .expect("motion voted");
        assert!(pass_res.message.contains("approvata"));
        assert!(frag_camp.last_election_report.is_some());
    }

    #[test]
    fn issue194_collapsed_finances_hurt_election_result() {
        let mut healthy = economy_for("380").expect("Italy");
        let mut collapsed = economy_for("380").expect("Italy");
        healthy.treasury_b = 40.0;
        healthy.spread_bps = 90.0;
        healthy.war_count = 0.0;
        collapsed.treasury_b = -120.0;
        collapsed.spread_bps = 420.0;
        collapsed.war_count = 1.0;
        let mut ch = crate::campaign::CampaignState::default();
        let mut cc = crate::campaign::CampaignState::default();
        let mut r1 = || 0.5;
        let mut r2 = || 0.5;
        run_election(&mut healthy, 600, true, &mut ch, &mut r1);
        run_election(&mut collapsed, 600, true, &mut cc, &mut r2);
        let p_ok = healthy
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        let p_bad = collapsed
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        assert!(
            p_ok > p_bad + 4.0,
            "expected healthy finances to outperform collapsed finances: ok={p_ok}, bad={p_bad}"
        );
    }
}
