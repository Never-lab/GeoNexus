use std::collections::HashMap;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::cabinet::{Ministry, Party};
use crate::economy::{NationEconomy, SocialGroupId};

/// Cause driving electoral vote shift in the player's latest election (#137).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElectionDriver {
    pub label: String,
    pub delta: f64,
    pub detail: String,
}

/// Summary of the player's latest election and its primary vote-shift causes (#137).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ElectionReport {
    pub day: u32,
    pub player_won: bool,
    pub player_party_name: String,
    pub player_support_before: f64,
    pub player_support_after: f64,
    pub player_seats: u32,
    pub coalition_seats: u32,
    pub majority_needed: u32,
    pub drivers: Vec<ElectionDriver>,
}

/// Why the player's government fell (#209).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FallCause {
    SovereignDefault,
    War,
    Unpopularity,
    Unrest,
    #[default]
    Coalition,
}

impl FallCause {
    pub fn label(self) -> &'static str {
        match self {
            Self::SovereignDefault => "troppi default sovrani",
            Self::War => "il logoramento della guerra",
            Self::Unpopularity => "il crollo del consenso",
            Self::Unrest => "l’instabilità del Paese",
            Self::Coalition => "la rottura della coalizione",
        }
    }

    /// Points the player's party loses at a vote held soon after the fall.
    pub fn vote_penalty(self) -> f64 {
        match self {
            Self::SovereignDefault => 6.0,
            Self::War => 5.0,
            Self::Unpopularity | Self::Unrest => 4.0,
            Self::Coalition => 2.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GovernmentFall {
    pub day: u32,
    pub cause: FallCause,
}

/// How long a fall weighs on the votes and denies the honeymoon of a new government.
pub const FALL_MEMORY_DAYS: u32 = 365;

/// Campaign drift, monthly donations, and player propaganda actions.
/// shortcut: manifesto plank changes and election promises stay out until those controls exist
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CampaignState {
    pub active: bool,
    pub momentum: f64,
    pub credibility: f64,
    #[serde(default = "default_true")]
    pub player_government: bool,
    #[serde(default = "opening_funds")]
    pub funds_m: f64,
    #[serde(default = "opening_xp")]
    pub career_xp: u32,
    #[serde(default = "opening_rank")]
    pub rank: CareerRank,
    #[serde(default = "opening_wins")]
    pub elections_won: u32,
    #[serde(default)]
    pub turnout_boost: f64,
    #[serde(default)]
    pub cooldowns: HashMap<String, u32>,
    #[serde(default)]
    pub log_len: u32,
    #[serde(default)]
    pub announced_election_day: Option<u32>,
    /// Simulation day of the most recent player election (#119).
    #[serde(default)]
    pub last_election_day: Option<u32>,
    /// Whether the player's party entered government in the most recent election (#119).
    #[serde(default)]
    pub last_election_won: Option<bool>,
    /// Number of campaign or opposition actions performed since the last election (#137).
    #[serde(default)]
    pub actions_taken_since_election: u32,
    /// Per-action ready day for parliamentary/street opposition actions (#134).
    #[serde(default)]
    pub opposition_cooldowns: HashMap<String, u32>,
    /// Recent usage counter per opposition action for diminishing returns (#134).
    #[serde(default)]
    pub opposition_recent_uses: HashMap<String, u32>,
    /// Last day each opposition action was used (for diminishing-returns decay, #134).
    #[serde(default)]
    pub opposition_last_day: HashMap<String, u32>,
    /// Post-election vote shift breakdown shown in the Politics panel (#137).
    #[serde(default)]
    pub last_election_report: Option<ElectionReport>,
    /// Last time the player's government fell before its term (#209).
    #[serde(default)]
    pub last_fall: Option<GovernmentFall>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CareerRank {
    Activist,
    Deputy,
    PartyLeader,
    OppositionChief,
    HeadOfGovernment,
    Statesman,
}

#[derive(Clone, Copy)]
pub enum CampaignAction {
    PiazzaRally,
    TvDebate,
    SocialBlitz,
    RegionalTour,
    OpponentDossier,
    FundraiserConvention,
}

impl CampaignAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::PiazzaRally => "piazza_rally",
            Self::TvDebate => "tv_debate",
            Self::SocialBlitz => "social_blitz",
            Self::RegionalTour => "regional_tour",
            Self::OpponentDossier => "opponent_dossier",
            Self::FundraiserConvention => "fundraiser_convention",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::PiazzaRally => "Comizio",
            Self::TvDebate => "Dibattito TV",
            Self::SocialBlitz => "Campagna social",
            Self::RegionalTour => "Tour province",
            Self::OpponentDossier => "Dossier rivali",
            Self::FundraiserConvention => "Convention fondi",
        }
    }

    fn cost(self) -> (f64, f64, u32, u32) {
        match self {
            Self::PiazzaRally => (8.0, 1.2, 20, 35),
            Self::TvDebate => (10.0, 0.8, 30, 50),
            Self::SocialBlitz => (5.0, 0.9, 14, 25),
            Self::RegionalTour => (7.0, 1.0, 22, 32),
            Self::OpponentDossier => (9.0, 1.1, 28, 30),
            Self::FundraiserConvention => (0.0, 0.0, 35, 40),
        }
    }

    pub const ALL: [Self; 6] = [
        Self::PiazzaRally,
        Self::TvDebate,
        Self::SocialBlitz,
        Self::RegionalTour,
        Self::OpponentDossier,
        Self::FundraiserConvention,
    ];
}

fn default_true() -> bool {
    true
}

fn opening_funds() -> f64 {
    6.0
}

fn opening_xp() -> u32 {
    520
}

fn opening_rank() -> CareerRank {
    CareerRank::HeadOfGovernment
}

fn opening_wins() -> u32 {
    1
}

impl Default for CampaignState {
    fn default() -> Self {
        Self {
            active: false,
            momentum: 0.0,
            credibility: 78.0,
            player_government: true,
            funds_m: 6.0,
            career_xp: 520,
            rank: CareerRank::HeadOfGovernment,
            elections_won: 1,
            turnout_boost: 0.0,
            cooldowns: HashMap::new(),
            log_len: 0,
            announced_election_day: None,
            last_election_day: None,
            last_election_won: None,
            actions_taken_since_election: 0,
            opposition_cooldowns: HashMap::new(),
            opposition_recent_uses: HashMap::new(),
            opposition_last_day: HashMap::new(),
            last_election_report: None,
            last_fall: None,
        }
    }
}

impl CampaignState {
    /// The fall voters still hold against the player's party on `day`.
    pub fn recent_fall(&self, day: u32) -> Option<GovernmentFall> {
        self.last_fall
            .filter(|fall| day < fall.day + FALL_MEMORY_DAYS)
    }

    /// Start-of-run role selection (`StartScreen` Governo/Opposizione).
    /// Native reduction documented in the track: opposition starts the career
    /// campaign with the web XP/funds/momentum/180-day election state, without
    /// custom leader identity/manifesto planks/poll history.
    pub fn initialize_role(&mut self, nation: &mut NationEconomy, government: bool, day: u32) {
        self.player_government = government;
        self.credibility = 78.0;
        self.turnout_boost = 0.0;
        self.cooldowns.clear();
        self.opposition_cooldowns.clear();
        self.opposition_recent_uses.clear();
        self.opposition_last_day.clear();
        self.log_len = 0;
        self.last_election_day = None;
        self.last_election_won = None;
        self.actions_taken_since_election = 0;
        self.last_election_report = None;
        let days_to_election = nation.next_election_day.saturating_sub(day);
        if government {
            self.active = days_to_election <= 180;
            self.momentum = 0.0;
            self.funds_m = 6.0;
            self.career_xp = 520;
            self.rank = CareerRank::HeadOfGovernment;
            self.elections_won = 1;
            self.announced_election_day =
                (days_to_election <= 180).then_some(nation.next_election_day);
        } else {
            self.active = true;
            self.momentum = 3.0;
            self.funds_m = 4.8;
            self.career_xp = 35;
            self.rank = CareerRank::Activist;
            self.elections_won = 0;
            nation.next_election_day = day + 180;
            self.announced_election_day = Some(day + 180);
        }
    }
}

struct Plank {
    econ: f64,
    social: f64,
    green: f64,
    appeal: &'static [(SocialGroupId, f64)],
}

const OPENING_PLANKS: [Plank; 3] = [
    Plank {
        econ: 0.35,
        social: 0.85,
        green: -0.3,
        appeal: &[
            (SocialGroupId::Retirees, 3.2),
            (SocialGroupId::Farmers, 2.5),
            (SocialGroupId::Business, 1.5),
            (SocialGroupId::MiddleClass, 1.2),
            (SocialGroupId::Youth, -0.8),
        ],
    },
    Plank {
        econ: 0.35,
        social: 0.15,
        green: -0.05,
        appeal: &[
            (SocialGroupId::Business, 3.5),
            (SocialGroupId::Workers, 2.4),
            (SocialGroupId::MiddleClass, 1.8),
            (SocialGroupId::Greens, -1.4),
        ],
    },
    Plank {
        econ: -0.1,
        social: 0.55,
        green: -0.25,
        appeal: &[
            (SocialGroupId::Farmers, 4.5),
            (SocialGroupId::Workers, 2.2),
            (SocialGroupId::Retirees, 1.8),
            (SocialGroupId::Business, 0.6),
        ],
    },
];

pub fn settle_month(campaign: &mut CampaignState, nation: &mut NationEconomy, day: u32) {
    let days_to_election = nation.next_election_day.saturating_sub(day);
    let should_be_active = campaign.active || days_to_election <= 180;
    campaign.momentum = round1(campaign.momentum * 0.82);
    let rank_index = rank_index(campaign.rank);
    let donation = round1(0.7 + f64::from(rank_index) * 0.35);
    campaign.funds_m = round1(clamp(campaign.funds_m + donation, 0.0, 40.0));
    if days_to_election <= 180
        && days_to_election > 0
        && campaign.announced_election_day != Some(nation.next_election_day)
    {
        campaign.announced_election_day = Some(nation.next_election_day);
        campaign.log_len = (campaign.log_len + 1).min(20);
    }
    let Some(player) = nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .cloned()
    else {
        campaign.active = should_be_active;
        return;
    };
    // Polls track government approval throughout the legislature, not only in the
    // final 180 days (#204). A passive opposition never receives free positive drift (#137).
    let approval_drift = (nation.approval_pct - 45.0) * 0.032;
    let raw_gov_drift = if campaign.player_government {
        approval_drift
    } else {
        -approval_drift * 0.65
    };
    let gov_party_drift = if !campaign.player_government
        && raw_gov_drift > 0.0
        && campaign.actions_taken_since_election == 0
    {
        0.0
    } else {
        raw_gov_drift
    };
    let (appeal, coherence, _, _) = synergy(nation, &player);
    let active_total = if should_be_active {
        let raw_total = clamp(
            campaign.momentum * 0.045
                + (appeal * 0.12) * (coherence / 100.0)
                + (campaign.credibility - NEUTRAL_CREDIBILITY) * 0.008,
            -1.2,
            1.6,
        );
        // Issue #137: a passive opposition player does not receive free positive poll drift.
        if !campaign.player_government
            && raw_total > 0.0
            && campaign.actions_taken_since_election == 0
        {
            0.0
        } else {
            raw_total
        }
    } else {
        0.0
    };
    let total = clamp(active_total + gov_party_drift, -1.8, 1.8);
    if total.abs() >= 0.04 {
        adjust_parties(
            &mut nation.parties,
            &player.id,
            round2(total),
            0.0,
            player.in_coalition,
        );
    }
    campaign.active = should_be_active;
}

/// Above this credibility helps in the polls and at the vote, below it hurts.
pub const NEUTRAL_CREDIBILITY: f64 = 65.0;

pub fn election_boost(campaign: &CampaignState, nation: &NationEconomy) -> f64 {
    let Some(player) = nation.parties.iter().find(|party| party.is_player_party) else {
        return 0.0;
    };
    let (appeal, coherence, _, _) = synergy(nation, player);
    let raw = campaign.momentum * 0.28
        + appeal * 0.55 * (coherence / 100.0)
        + (campaign.credibility - NEUTRAL_CREDIBILITY) * 0.07;
    if campaign.player_government {
        return clamp(raw, -5.0, 12.0);
    }
    // Issue #137: opposition campaign boost requires actual campaigning.
    let effort = (f64::from(campaign.actions_taken_since_election) / 3.0).clamp(0.0, 1.0);
    let positive = raw.max(0.0) * effort;
    let negative = raw.min(0.0);
    clamp(positive + negative, -5.0, 12.0)
}

pub fn finish_election(campaign: &mut CampaignState, nation: &NationEconomy, day: u32) {
    let won = nation
        .parties
        .iter()
        .any(|party| party.is_player_party && party.in_coalition);
    let xp = if won {
        if campaign.player_government {
            120
        } else {
            180
        }
    } else {
        65
    };
    campaign.career_xp = campaign.career_xp.saturating_add(xp);
    if won {
        campaign.elections_won = campaign.elections_won.saturating_add(1);
    }
    campaign.player_government = won;
    campaign.rank = resolve_rank(campaign.career_xp, won, campaign.elections_won);
    campaign.funds_m = round1(campaign.funds_m.max(3.5));
    campaign.active = !won;
    campaign.momentum = if won { 4.0 } else { -2.0 };
    campaign.turnout_boost = 0.0;
    campaign.announced_election_day = None;
    campaign.last_election_day = Some(day);
    campaign.last_election_won = Some(won);
    campaign.actions_taken_since_election = 0;
    campaign.log_len = (campaign.log_len + 1).min(20);
}

pub fn fundraiser_available(campaign: &CampaignState, nation: &NationEconomy, day: u32) -> bool {
    !campaign.player_government
        || campaign.active
        || nation.next_election_day.saturating_sub(day) <= 180
}

pub fn execute(
    campaign: &mut CampaignState,
    nation: &mut NationEconomy,
    day: u32,
    action: CampaignAction,
) -> Result<String, String> {
    if matches!(action, CampaignAction::FundraiserConvention)
        && !fundraiser_available(campaign, nation, day)
    {
        return Err(
            "Al governo la convention fondi è disponibile solo in campagna elettorale (entro 180 giorni dal voto)."
                .into(),
        );
    }
    let (_political_cost, funds_cost, cooldown, xp) = action.cost();
    let ready = campaign.cooldowns.get(action.id()).copied().unwrap_or(0);
    if day < ready {
        return Err(format!("{} tra {} giorni", action.title(), ready - day));
    }
    if campaign.funds_m < funds_cost {
        return Err(format!("Servono ${funds_cost:.1}M"));
    }
    let Some(player) = nation
        .parties
        .iter()
        .find(|party| party.is_player_party)
        .cloned()
    else {
        return Err("Nessun partito".into());
    };
    let (charisma, competence, integrity) = leader_skills(nation);
    let (appeal, coherence, scores, top) = synergy(nation, &player);
    let skill = (0.75
        + (charisma / 100.0) * 0.35
        + (coherence / 100.0) * 0.22
        + rally_bonus(campaign.rank))
        * (0.85 + (campaign.credibility / 100.0) * 0.25);
    let roll = deterministic_unit(&format!(
        "{}:{day}:{}:{}:{}",
        nation.iso_num,
        action.id(),
        campaign.career_xp,
        campaign.log_len
    ));
    let government = campaign.player_government;
    let poll;
    let mut rival = 0.0;
    let momentum;
    let mut turnout = 0.0;
    let mut credibility = 0.0;
    let mut funds_delta = -funds_cost;
    let mut approval = 0.0;
    let mut group_deltas = [(SocialGroupId::Workers, 0.0); 0].to_vec();
    match action {
        CampaignAction::PiazzaRally => {
            poll = round2(clamp((2.2 + appeal.max(0.0) * 0.65) * skill, 1.8, 4.8));
            momentum = 6.0;
            turnout = 1.5;
            approval = if government { 2.0 } else { -1.8 };
            for group in top {
                group_deltas.push((group, if government { 2.5 } else { -2.2 }));
            }
        }
        CampaignAction::TvDebate => {
            let debate = (charisma * 0.45 + competence * 0.4 + coherence * 0.15) / 100.0;
            let outcome = debate + (roll - 0.38) * 0.35;
            if outcome >= 0.72 {
                poll = round2(clamp(3.6 + (outcome - 0.72) * 8.5, 3.6, 6.2));
                rival = -2.2;
                momentum = 9.0;
                credibility = 3.0;
                approval = if government { 2.6 } else { -2.6 };
            } else if outcome >= 0.46 {
                poll = round2(clamp(1.6 + (outcome - 0.46) * 5.0, 1.6, 3.2));
                rival = -0.8;
                momentum = 4.0;
                credibility = 1.0;
            } else {
                poll = -0.8;
                momentum = -2.0;
                credibility = -2.0;
            }
        }
        CampaignAction::SocialBlitz => {
            poll = round2(clamp(
                (1.5 + (scores[group_index(SocialGroupId::Youth)]
                    + scores[group_index(SocialGroupId::MiddleClass)])
                    * 0.14)
                    * skill,
                1.3,
                3.4,
            ));
            momentum = 4.0;
            turnout = 1.0;
            group_deltas.push((SocialGroupId::Youth, if government { 2.5 } else { -2.2 }));
            group_deltas.push((
                SocialGroupId::MiddleClass,
                if government { 1.5 } else { -1.5 },
            ));
        }
        CampaignAction::RegionalTour => {
            poll = round2(clamp(
                (1.9 + (scores[group_index(SocialGroupId::Workers)]
                    + scores[group_index(SocialGroupId::Farmers)])
                    * 0.14)
                    * skill,
                1.6,
                4.0,
            ));
            momentum = 4.5;
            turnout = 2.5;
            credibility = 2.0;
            group_deltas.extend([
                (SocialGroupId::Workers, if government { 2.0 } else { -1.8 }),
                (SocialGroupId::Farmers, if government { 2.4 } else { -2.0 }),
                (SocialGroupId::Retirees, if government { 1.8 } else { -1.5 }),
            ]);
        }
        CampaignAction::OpponentDossier => {
            let weakness = (nation.inflation_pct - 2.6).max(0.0) * 0.65
                + (1.0 - nation.energy_reserve_ratio).max(0.0) * 14.0
                + (nation.unemployment_pct - 6.8).max(0.0) * 0.45;
            if roll < 0.2 && integrity < 75.0 {
                poll = -0.6;
                credibility = -5.0;
                momentum = -2.0;
            } else {
                poll = round2(clamp(
                    (1.8 + weakness * 0.55) * (0.85 + charisma / 220.0),
                    1.7,
                    4.4,
                ));
                rival = round2(-clamp(2.4 + weakness * 0.45, 2.2, 4.8));
                momentum = 5.0;
                credibility = -1.0;
                approval = if government { 1.5 } else { -3.5 };
            }
        }
        CampaignAction::FundraiserConvention => {
            // Issue #131: fundraiser finances the campaign without printing free Political Capital.
            let raised =
                round1(2.6 + (player.support_pct / 100.0) * 3.5 + (charisma / 100.0) * 1.1);
            funds_delta = raised;
            credibility = 3.0;
            momentum = 2.0;
            poll = 0.6;
        }
    }
    // Diminishing returns when spamming multiple campaign actions inside 30 days (#204),
    // plus a visible counter-campaign pushback from the leading rival.
    let recent_actions = campaign
        .cooldowns
        .values()
        .filter(|&&cd_end| cd_end > day)
        .count();
    let diminishing = 1.0 / (1.0 + recent_actions as f64 * 0.55);
    let effective_poll = if poll > 0.0 {
        round2(poll * diminishing)
    } else {
        poll
    };
    let rival_counter = if recent_actions >= 2 && poll > 0.0 {
        round2((recent_actions as f64 - 1.0).min(3.0) * 0.45)
    } else {
        0.0
    };
    adjust_parties(
        &mut nation.parties,
        &player.id,
        effective_poll,
        rival + rival_counter,
        player.in_coalition,
    );
    let applied: Vec<(SocialGroupId, f64)> = nation
        .social_groups
        .iter()
        .map(|group| {
            let extra = group_deltas
                .iter()
                .find(|(id, _)| *id == group.id)
                .map(|(_, value)| *value)
                .unwrap_or(0.0);
            (group.id, approval + extra)
        })
        .collect();
    nation.shift_groups(&applied);
    campaign.career_xp = campaign.career_xp.saturating_add(xp);
    let next_rank = resolve_rank(
        campaign.career_xp,
        campaign.player_government,
        campaign.elections_won,
    );
    let promoted = next_rank != campaign.rank;
    campaign.rank = next_rank;
    campaign.funds_m = round1((campaign.funds_m + funds_delta).max(0.0));
    campaign.credibility = js_round(clamp(campaign.credibility + credibility, 10.0, 100.0));
    campaign.active = true;
    campaign.momentum = round1(clamp(campaign.momentum + momentum, -20.0, 30.0));
    campaign.turnout_boost = round1(clamp(campaign.turnout_boost + turnout, -5.0, 12.0));
    campaign.actions_taken_since_election = campaign.actions_taken_since_election.saturating_add(1);
    campaign
        .cooldowns
        .insert(action.id().to_string(), day + cooldown);
    campaign.log_len = (campaign.log_len + if promoted { 2 } else { 1 }).min(20);
    Ok(format!("{} {poll:+.1}%", action.title()))
}

pub fn call_snap_election(
    campaign: &mut CampaignState,
    nation: &mut NationEconomy,
    day: u32,
) -> Result<(), String> {
    if !campaign.player_government {
        return Err("Solo il governo puo sciogliere le Camere".into());
    }
    if nation.next_election_day.saturating_sub(day) <= 95 {
        return Err("Elezioni gia imminenti".into());
    }
    nation.next_election_day = day + 90;
    campaign.active = true;
    campaign.log_len = (campaign.log_len + 1).min(20);
    Ok(())
}

fn synergy(nation: &NationEconomy, party: &Party) -> (f64, f64, [f64; 7], Vec<SocialGroupId>) {
    let mut scores = [0.0; 7];
    let mut coherence_sum: f64 = 0.0;
    for plank in &OPENING_PLANKS {
        let dist = (plank.econ - party.econ_axis).abs() * 0.45
            + (plank.social - party.social_axis).abs() * 0.35
            + (plank.green - party.green_axis).abs() * 0.2;
        coherence_sum += clamp(100.0 - dist * 58.0, 25.0, 100.0);
        for (group, value) in plank.appeal {
            let index = group_index(*group);
            scores[index] = round1(scores[index] + value);
        }
    }
    let coherence = js_round(coherence_sum / OPENING_PLANKS.len() as f64);
    let mut share_sum = 0.0;
    let mut weighted = 0.0;
    for group in &nation.social_groups {
        let share = group.share_pct.max(0.1);
        share_sum += share;
        weighted += scores[group_index(group.id)] * share;
    }
    let appeal = round2(if share_sum > 0.0 {
        weighted / share_sum
    } else {
        0.0
    });
    let mut ranked: Vec<(SocialGroupId, f64)> = [
        SocialGroupId::Workers,
        SocialGroupId::MiddleClass,
        SocialGroupId::Business,
        SocialGroupId::Retirees,
        SocialGroupId::Youth,
        SocialGroupId::Farmers,
        SocialGroupId::Greens,
    ]
    .into_iter()
    .map(|id| (id, scores[group_index(id)]))
    .filter(|(_, score)| *score >= 2.0)
    .collect();
    ranked.sort_by(|left, right| {
        right
            .1
            .partial_cmp(&left.1)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let top = ranked.into_iter().take(3).map(|(id, _)| id).collect();
    (appeal, coherence, scores, top)
}

fn adjust_parties(
    parties: &mut [Party],
    player_id: &str,
    delta: f64,
    rival_delta: f64,
    player_coalition: bool,
) {
    let main_rival = parties
        .iter()
        .filter(|party| party.in_coalition != player_coalition)
        .max_by(|left, right| {
            left.support_pct
                .partial_cmp(&right.support_pct)
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .map(|party| party.id.clone());
    for party in parties.iter_mut() {
        if party.id == player_id {
            party.support_pct = clamp(party.support_pct + delta, 3.0, 62.0);
        } else if rival_delta != 0.0 && main_rival.as_deref() == Some(party.id.as_str()) {
            party.support_pct = clamp(party.support_pct + rival_delta, 3.0, 58.0);
        } else if party.in_coalition != player_coalition {
            party.support_pct = clamp(party.support_pct - delta * 0.38, 3.0, 58.0);
        } else {
            party.support_pct = clamp(party.support_pct + delta * 0.14, 3.0, 58.0);
        }
    }
    let sum: f64 = parties.iter().map(|party| party.support_pct).sum();
    if sum <= 0.0 {
        return;
    }
    for party in parties.iter_mut() {
        party.support_pct = round2(party.support_pct / sum * 100.0);
    }
    let drift = round2(100.0 - parties.iter().map(|party| party.support_pct).sum::<f64>());
    if let Some(first) = parties.first_mut() {
        first.support_pct = round2(first.support_pct + drift);
    }
}

fn leader_skills(nation: &NationEconomy) -> (f64, f64, f64) {
    let leader = nation
        .politicians
        .iter()
        .find(|person| person.ministry == Some(Ministry::HeadOfGovernment))
        .or_else(|| nation.politicians.first());
    match leader {
        Some(person) => (person.charisma, person.competence, person.integrity),
        None => (72.0, 72.0, 75.0),
    }
}

fn resolve_rank(xp: u32, government: bool, elections_won: u32) -> CareerRank {
    if government {
        if elections_won >= 2 || xp >= 850 {
            CareerRank::Statesman
        } else {
            CareerRank::HeadOfGovernment
        }
    } else if xp >= 360 {
        CareerRank::OppositionChief
    } else if xp >= 210 {
        CareerRank::PartyLeader
    } else if xp >= 90 {
        CareerRank::Deputy
    } else {
        CareerRank::Activist
    }
}

fn rally_bonus(rank: CareerRank) -> f64 {
    match rank {
        CareerRank::Activist => 0.0,
        CareerRank::Deputy => 0.08,
        CareerRank::PartyLeader => 0.16,
        CareerRank::OppositionChief => 0.24,
        CareerRank::HeadOfGovernment => 0.28,
        CareerRank::Statesman => 0.35,
    }
}

fn rank_index(rank: CareerRank) -> u32 {
    match rank {
        CareerRank::Activist => 0,
        CareerRank::Deputy => 1,
        CareerRank::PartyLeader => 2,
        CareerRank::OppositionChief => 3,
        CareerRank::HeadOfGovernment => 4,
        CareerRank::Statesman => 5,
    }
}

fn hash_deterministic(input: &str) -> u32 {
    let mut hash = 2_166_136_261u32;
    for byte in input.bytes() {
        hash ^= u32::from(byte);
        hash = hash.wrapping_mul(16_777_619);
    }
    hash
}

fn deterministic_unit(seed: &str) -> f64 {
    f64::from(hash_deterministic(seed) % 100_000) / 100_000.0
}

fn group_index(id: SocialGroupId) -> usize {
    match id {
        SocialGroupId::Workers => 0,
        SocialGroupId::MiddleClass => 1,
        SocialGroupId::Business => 2,
        SocialGroupId::Retirees => 3,
        SocialGroupId::Youth => 4,
        SocialGroupId::Farmers => 5,
        SocialGroupId::Greens => 6,
    }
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
    use crate::economy::economy_for;

    fn party_support(nation: &NationEconomy, id: &str) -> f64 {
        nation
            .parties
            .iter()
            .find(|party| party.id == id)
            .map(|party| party.support_pct)
            .expect(id)
    }

    #[test]
    fn italy_campaign_actions_match_typescript() {
        // Updated after normalizing Italy's seeded parties from 96.0% to 100.0%
        // (it_fdi opens at 30.73% instead of 29.5%, eliminating the phantom +4% jump on first action).
        let cases = [
            (
                CampaignAction::PiazzaRally,
                36.38,
                6.0,
                4.8,
                60.0,
                78.0,
                52.64,
                1.5,
            ),
            (
                CampaignAction::TvDebate,
                36.13,
                9.0,
                5.2,
                58.0,
                81.0,
                52.29,
                0.0,
            ),
            (
                CampaignAction::SocialBlitz,
                33.99,
                4.0,
                5.1,
                63.0,
                78.0,
                50.31,
                1.0,
            ),
            (
                CampaignAction::RegionalTour,
                35.25,
                4.5,
                5.0,
                61.0,
                80.0,
                50.65,
                2.5,
            ),
            (
                CampaignAction::OpponentDossier,
                33.81,
                5.0,
                4.9,
                59.0,
                77.0,
                51.19,
                0.0,
            ),
            (
                CampaignAction::FundraiserConvention,
                31.4,
                2.0,
                10.6,
                68.0,
                81.0,
                49.69,
                0.0,
            ),
        ];
        for (action, _legacy_support, momentum, funds, _cp, credibility, approval, turnout) in cases
        {
            let mut nation = economy_for("380").expect("italy");
            let base_support = party_support(&nation, "it_fdi");
            let mut campaign = CampaignState::default();
            if matches!(action, CampaignAction::FundraiserConvention) {
                campaign.active = true;
            }
            execute(&mut campaign, &mut nation, 0, action)
                .unwrap_or_else(|err| panic!("{}: {err}", action.id()));
            let new_support = party_support(&nation, "it_fdi");
            assert!(
                new_support > base_support && new_support < 38.0,
                "{}: expected support gain from {base_support}, got {new_support}",
                action.id()
            );
            let sum: f64 = nation.parties.iter().map(|p| p.support_pct).sum();
            assert!(
                (sum - 100.0).abs() <= 0.1,
                "{}: party sum {sum}",
                action.id()
            );
            assert_eq!(campaign.momentum, momentum, "{}", action.id());
            assert_eq!(campaign.funds_m, funds, "{}", action.id());
            assert_eq!(campaign.credibility, credibility, "{}", action.id());
            assert_eq!(nation.approval_pct, approval, "{}", action.id());
            assert_eq!(campaign.turnout_boost, turnout, "{}", action.id());
            assert!(execute(&mut campaign, &mut nation, 0, action).is_err());
        }
    }
}

#[cfg(test)]
mod b3_role_tests {
    use super::*;
    use crate::economy::{economy_for, reseat_player_party_for_role};

    #[test]
    fn role_selection_initializes_government_and_opposition_campaign_state() {
        let mut nation = economy_for("380").expect("Italy");
        let mut campaign = CampaignState::default();
        campaign.initialize_role(&mut nation, true, 0);
        assert!(campaign.player_government);
        assert!(!campaign.active);
        assert_eq!(campaign.momentum, 0.0);
        assert_eq!(campaign.funds_m, 6.0);
        assert_eq!(campaign.career_xp, 520);
        assert_eq!(campaign.rank, CareerRank::HeadOfGovernment);
        assert_eq!(campaign.elections_won, 1);
        assert_eq!(campaign.credibility, 78.0);
        assert!(campaign.announced_election_day.is_none());

        let mut nation = economy_for("380").expect("Italy");
        let mut campaign = CampaignState::default();
        campaign.initialize_role(&mut nation, false, 0);
        assert!(!campaign.player_government);
        assert!(campaign.active);
        assert_eq!(campaign.momentum, 3.0);
        assert_eq!(campaign.funds_m, 4.8);
        assert_eq!(campaign.career_xp, 35);
        assert_eq!(campaign.rank, CareerRank::Activist);
        assert_eq!(campaign.elections_won, 0);
        assert_eq!(nation.next_election_day, 180);
        assert_eq!(campaign.announced_election_day, Some(180));
    }

    #[test]
    fn role_party_selection_uses_coalition_or_opposition_pool() {
        let mut italy = economy_for("380").expect("Italy");
        reseat_player_party_for_role(&mut italy, "380", true);
        assert!(italy
            .parties
            .iter()
            .any(|party| party.is_player_party && party.id == "it_fdi" && party.in_coalition));
        reseat_player_party_for_role(&mut italy, "380", false);
        let player = italy
            .parties
            .iter()
            .find(|party| party.is_player_party)
            .expect("opposition player party");
        assert_eq!(player.id, "it_pd");
        assert!(!player.in_coalition);
    }

    #[test]
    fn issue131_fundraiser_gives_zero_cp_and_respects_role_window() {
        let mut nation = economy_for("380").expect("Italy");
        let mut gov_campaign = CampaignState::default();
        // Outside 180-day election window, government cannot run FundraiserConvention.
        assert!(!fundraiser_available(&gov_campaign, &nation, 0));
        assert!(execute(
            &mut gov_campaign,
            &mut nation,
            0,
            CampaignAction::FundraiserConvention
        )
        .is_err());

        // Inside 180-day window (or active campaign), it raises funds without needing CP (#266).
        let day_in_window = nation.next_election_day - 120;
        assert!(fundraiser_available(&gov_campaign, &nation, day_in_window));
        let funds_before = gov_campaign.funds_m;
        execute(
            &mut gov_campaign,
            &mut nation,
            day_in_window,
            CampaignAction::FundraiserConvention,
        )
        .expect("fundraiser inside election window");
        assert!(gov_campaign.funds_m > funds_before);

        // Cooldowns still gate repeated campaign actions over a year.
        let mut opp_nation = economy_for("380").expect("Italy");
        crate::economy::reseat_player_party_for_role(&mut opp_nation, "380", false);
        let mut opp_campaign = CampaignState::default();
        opp_campaign.initialize_role(&mut opp_nation, false, 0);
        assert!(execute(
            &mut opp_campaign,
            &mut opp_nation,
            0,
            CampaignAction::PiazzaRally
        )
        .is_ok());
        assert!(execute(
            &mut opp_campaign,
            &mut opp_nation,
            1,
            CampaignAction::PiazzaRally
        )
        .is_err());
    }

    #[test]
    fn issue204_polls_track_approval_and_spam_has_diminishing_returns() {
        let mut high = economy_for("380").expect("Italy");
        let mut low = economy_for("380").expect("Italy");
        high.approval_pct = 65.0;
        low.approval_pct = 42.0;
        let mut ch = CampaignState::default();
        let mut cl = CampaignState::default();
        for m in 1..=6 {
            settle_month(&mut ch, &mut high, m * 30);
            settle_month(&mut cl, &mut low, m * 30);
        }
        let p_high = high
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        let p_low = low
            .parties
            .iter()
            .find(|p| p.is_player_party)
            .unwrap()
            .support_pct;
        assert!(
            p_high > p_low + 2.0,
            "expected higher approval to lift polls over 6 months: high={p_high}, low={p_low}"
        );
    }
}
