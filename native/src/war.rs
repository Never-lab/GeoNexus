use std::borrow::Borrow;

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::diplomacy::DiplomacyState;
use crate::economy::NationEconomy;
use crate::intel::IntelState;
use crate::news::NewsDraft;
use crate::peace::Aftermath;

#[cfg(test)]
pub const WAR_DECLARE_COST: f64 = 25.0;
#[cfg(test)]
pub const PEACE_COST: f64 = 10.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CampaignDirective {
    Hold,
    #[default]
    Limited,
    Offensive,
}

impl CampaignDirective {
    pub const ALL: [Self; 3] = [Self::Hold, Self::Limited, Self::Offensive];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hold => "Tenere",
            Self::Limited => "Pressione limitata",
            Self::Offensive => "Offensiva",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Hold => {
                "Poche truppe ben trincerate, più forti se difendi il tuo territorio. Risparmi uomini e logoramento, ma guadagni terreno a un quarto del ritmo."
            }
            Self::Limited => {
                "Più truppe in avanti, senza trincee: guadagni terreno se sei il più forte."
            }
            Self::Offensive => {
                "Quasi tutte le forze all’attacco. Perdite sei volte più alte, più logoramento, spese e malcontento: la spinta cala di settimana in settimana."
            }
        }
    }
}

/// What an order changes for the side that gives it, on top of the forces it
/// deploys. `Limited` with any priority but `High` is the neutral order, the
/// one every AI nation fights with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OrderEffects {
    /// Multiplier on the deployed power.
    pub power: f64,
    /// Share of a favourable front movement that is actually taken.
    pub advance: f64,
    /// Multiplier on the daily attrition of the forces.
    pub losses: f64,
    /// War exhaustion per day.
    pub exhaustion: f64,
    /// Extra spending per month at full deployment, as a share of monthly GDP.
    pub cost_share: f64,
    /// Approval lost per day.
    pub approval: f64,
}

pub fn order_effects(
    directive: CampaignDirective,
    priority: ReinforcementPriority,
    attacker: bool,
) -> OrderEffects {
    let mut effects = match directive {
        CampaignDirective::Hold => OrderEffects {
            // Few troops, but dug in: better still on their own ground.
            power: if attacker { 1.5 } else { 2.2 },
            advance: 0.25,
            losses: 1.0,
            exhaustion: 0.15,
            cost_share: 0.0,
            approval: 0.0,
        },
        CampaignDirective::Limited => OrderEffects {
            power: 1.0,
            advance: 1.0,
            losses: 1.0,
            exhaustion: 0.25,
            cost_share: 0.0,
            approval: 0.0,
        },
        CampaignDirective::Offensive => OrderEffects {
            power: 1.0,
            advance: 1.0,
            losses: 6.0,
            exhaustion: 0.45,
            // As much again as the ordinary monthly cost of a front.
            cost_share: 0.035,
            approval: 0.03,
        },
    };
    if priority == ReinforcementPriority::High {
        effects.exhaustion *= 4.0 / 3.0;
    }
    effects
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReinforcementPriority {
    #[default]
    Auto,
    High,
    Medium,
    Low,
}

impl ReinforcementPriority {
    pub const ALL: [Self; 4] = [Self::Auto, Self::High, Self::Medium, Self::Low];

    pub fn label(self) -> &'static str {
        match self {
            Self::Auto => "Auto",
            Self::High => "Alta",
            Self::Medium => "Media",
            Self::Low => "Bassa",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TreatyTerm {
    StatusQuo,
    Reparations,
    Occupation,
    Annexation,
}

impl TreatyTerm {
    pub const ALL: [Self; 4] = [
        Self::StatusQuo,
        Self::Reparations,
        Self::Occupation,
        Self::Annexation,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::StatusQuo => "Status quo",
            Self::Reparations => "Riparazioni",
            Self::Occupation => "Occupazione",
            Self::Annexation => "Annessione",
        }
    }

    /// Treaties that take land ask twice.
    pub fn needs_confirm(self) -> bool {
        matches!(self, Self::Occupation | Self::Annexation)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OccupationKind {
    Occupied,
    Annexed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WarPhase {
    #[default]
    Fighting,
    Capitulated,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefensePosture {
    #[default]
    Deterrence,
    Readiness,
}

impl DefensePosture {
    pub const ALL: [Self; 2] = [Self::Deterrence, Self::Readiness];

    pub fn label(self) -> &'static str {
        match self {
            Self::Deterrence => "Deterrenza",
            Self::Readiness => "Prontezza",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Deterrence => {
                "Scoraggia gli attacchi: le crisi contro di te sono più rare e serve un nemico più forte per aprire un fronte. In guerra non dà bonus."
            }
            Self::Readiness => {
                "+8% potenza su ogni fronte dal primo giorno, ma scoraggi meno: le crisi contro di te nascono più spesso (+25%) e bastano nemici più deboli per attaccarti."
            }
        }
    }

    pub fn bonuses(self) -> (f64, f64) {
        match self {
            Self::Deterrence => (8.0, 0.0),
            Self::Readiness => (2.0, 10.0),
        }
    }

    /// Combat power multiplier. Deterrence, the posture of every AI nation, is
    /// the neutral one.
    pub fn power_mult(self) -> f64 {
        match self {
            Self::Deterrence => 1.0,
            Self::Readiness => 1.08,
        }
    }

    /// Weight on the chance that a rival opens a dispute with this nation.
    pub fn dispute_mult(self) -> f64 {
        match self {
            Self::Deterrence => 1.0,
            Self::Readiness => 1.25,
        }
    }
}

/// A new posture takes a month of redeployment: until then the old one holds.
pub const POSTURE_CHANGE_COST: f64 = 5.0;
pub const POSTURE_CHANGE_DAYS: u32 = 30;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PostureChange {
    pub posture: DefensePosture,
    pub ready_day: u32,
}

/// Military strength an attacker weighs before opening a front against
/// `nation`: giving up deterrence makes it look weaker.
pub fn deterrent_strength(nation: &NationEconomy) -> f64 {
    nation.military_strength + nation.defense_posture.bonuses().0
        - DefensePosture::default().bonuses().0
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DefensePriority {
    #[default]
    Land,
    Air,
    Sea,
}

impl DefensePriority {
    pub const ALL: [Self; 3] = [Self::Land, Self::Air, Self::Sea];

    pub fn label(self) -> &'static str {
        match self {
            Self::Land => "Terra",
            Self::Air => "Aria",
            Self::Sea => "Mare",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Self::Land => "Assetto di base: la spesa militare va prima all’Esercito.",
            Self::Air => {
                "A regime +8 Aeronautica e -5 Esercito: le forze si adeguano mese per mese."
            }
            Self::Sea => "A regime +8 Marina e -5 Esercito: le forze si adeguano mese per mese.",
        }
    }

    /// Long-run shift of the nation's own forces, applied to the monthly
    /// recovery target. Land, the default of every nation, is the base mix.
    fn force_shift(self) -> Forces {
        let (land, air, sea) = match self {
            Self::Land => (0.0, 0.0, 0.0),
            Self::Air => (-5.0, 8.0, 0.0),
            Self::Sea => (-5.0, 0.0, 8.0),
        };
        Forces { land, air, sea }
    }

    /// Force package delivered by one military aid shipment built around the
    /// player's modernization priority.
    pub fn aid_forces(self) -> Forces {
        match self {
            Self::Land => Forces {
                land: 3.0,
                air: 1.2,
                sea: 0.8,
            },
            Self::Air => Forces {
                land: 1.2,
                air: 3.0,
                sea: 0.8,
            },
            Self::Sea => Forces {
                land: 1.2,
                air: 0.8,
                sea: 3.0,
            },
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AidKind {
    Military,
    Financial,
}

impl AidKind {
    pub const ALL: [Self; 2] = [Self::Military, Self::Financial];

    pub fn label(self) -> &'static str {
        match self {
            Self::Military => "Aiuti militari",
            Self::Financial => "Aiuti finanziari",
        }
    }

    /// Same weight on the budget of every donor (#219).
    pub fn cost_b(self, gdp_b: f64) -> f64 {
        let base_b = match self {
            Self::Military => MILITARY_AID_COST_B,
            Self::Financial => FINANCIAL_AID_COST_B,
        };
        crate::events::scale_treasury_b(base_b, gdp_b)
    }

    pub fn relation_gain(self) -> f64 {
        match self {
            Self::Military => 7.0,
            Self::Financial => 5.0,
        }
    }

    /// Relations lost with whoever is fighting the beneficiary.
    pub fn enemy_relation(self) -> f64 {
        match self {
            Self::Military => -10.0,
            Self::Financial => -6.0,
        }
    }
}

/// Who takes offence at an aid package, and what it costs at home. The preview
/// and the delivery both come from here.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AidReaction {
    pub enemies: Vec<String>,
    pub enemy_allies: Vec<String>,
    /// Allies of the sender hostile to the aggressor being helped.
    pub own_allies: Vec<String>,
    pub cost_cp: f64,
    pub approval: f64,
}

impl AidReaction {
    pub fn summary(&self, kind: AidKind) -> String {
        let names: Vec<&str> = self
            .enemies
            .iter()
            .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso))
            .collect();
        let mut parts = vec![format!(
            "{} {:.0} relazioni",
            names.join(", "),
            kind.enemy_relation()
        )];
        for (count, whose) in [
            (self.enemy_allies.len(), "alleati del nemico"),
            (self.own_allies.len(), "nostri alleati"),
        ] {
            if count > 0 {
                parts.push(format!(
                    "{whose} ({count}) {AID_ALLY_RELATION:.0} relazioni"
                ));
            }
        }
        if self.cost_cp > 0.0 {
            parts.push(format!(
                "aiuti a un aggressore ostile al nostro blocco: -{:.0} CP e {:.1}% consenso",
                self.cost_cp, self.approval
            ));
        }
        parts.join(" · ")
    }

    pub(crate) fn apply(&self, kind: AidKind, sender: &mut NationEconomy, intel: &mut IntelState) {
        for iso in &self.enemies {
            intel.shift_relation(&sender.iso_num, iso, kind.enemy_relation());
        }
        for iso in self.enemy_allies.iter().chain(&self.own_allies) {
            intel.shift_relation(&sender.iso_num, iso, AID_ALLY_RELATION);
        }
        if self.cost_cp > 0.0 {
            let _ = self.cost_cp;
            sender.shift_approval(self.approval);
        }
    }
}

pub fn in_active_war(wars: &ActiveWars, iso: &str) -> bool {
    wars.fronts
        .iter()
        .any(|war| !war.is_capitulated() && (war.attacker == iso || war.defender == iso))
}

/// Taking a side in a war: its enemies, their allies and, when the beneficiary
/// is an aggressor our bloc is hostile to, our own allies and voters react.
pub fn aid_reaction<'a>(
    player: &str,
    target_iso: &str,
    nations: impl Iterator<Item = &'a NationEconomy> + Clone,
    wars: &ActiveWars,
    intel: &IntelState,
    diplomacy: &DiplomacyState,
) -> AidReaction {
    let allied = |left: &NationEconomy, right: &NationEconomy| {
        left.shares_alliance(right)
            || crate::diplomacy::are_allied(diplomacy, &left.iso_num, &right.iso_num)
    };
    let find = |iso: &str| nations.clone().find(|nation| nation.iso_num == iso);
    let mut reaction = AidReaction::default();
    let (Some(sender), Some(target)) = (find(player), find(target_iso)) else {
        return reaction;
    };
    let mut aggressor = false;
    let mut cobelligerents: Vec<&str> = Vec::new();
    for war in wars.fronts.iter().filter(|war| !war.is_capitulated()) {
        let enemy = if war.attacker == target_iso {
            aggressor = true;
            cobelligerents.extend(war.allies.iter().map(String::as_str));
            &war.defender
        } else if war.defender == target_iso {
            &war.attacker
        } else {
            continue;
        };
        if enemy != player && !reaction.enemies.contains(enemy) {
            reaction.enemies.push(enemy.clone());
        }
    }
    let enemies: Vec<&NationEconomy> = reaction
        .enemies
        .iter()
        .filter_map(|iso| find(iso))
        .collect();
    let mut partners = 0usize;
    let mut hostile: Vec<String> = Vec::new();
    for other in nations.clone() {
        let iso = other.iso_num.as_str();
        if iso == player
            || iso == target_iso
            || other.is_annexed()
            || reaction.enemies.iter().any(|enemy| enemy == iso)
        {
            continue;
        }
        let sides_with_enemy = cobelligerents.contains(&iso)
            || (!allied(other, target)
                && enemies.iter().any(|enemy| {
                    allied(other, enemy) && intel.relation(&enemy.iso_num, iso) >= 50.0
                }));
        let ours = allied(other, sender);
        let against_target = intel.relation(iso, target_iso) <= -30.0;
        if ours {
            partners += 1;
        }
        if sides_with_enemy {
            reaction.enemy_allies.push(other.iso_num.clone());
        }
        if ours && against_target {
            hostile.push(other.iso_num.clone());
        }
    }
    // At least a third of the allies on hostile terms makes it the bloc's stance.
    if aggressor && !hostile.is_empty() && hostile.len() * 3 >= partners {
        reaction.cost_cp = AID_AGAINST_BLOC_CP;
        reaction.approval = AID_AGAINST_BLOC_APPROVAL;
        hostile.retain(|iso| !reaction.enemy_allies.contains(iso));
        reaction.own_allies = hostile;
    }
    reaction
}

/// Days before `target_iso` can receive another package.
pub fn aid_days_left(diplomacy: &DiplomacyState, target_iso: &str, day: u32) -> u32 {
    diplomacy
        .aid_ready
        .get(target_iso)
        .map_or(0, |ready| ready.saturating_sub(day))
}

pub(crate) fn aid_wait_refusal(
    diplomacy: &DiplomacyState,
    target: &NationEconomy,
    day: u32,
) -> Option<String> {
    let left = aid_days_left(diplomacy, &target.iso_num, day);
    (left > 0).then(|| {
        format!(
            "{} ha appena ricevuto aiuti: il prossimo pacchetto può partire tra {left} giorni.",
            target.name
        )
    })
}

pub const MILITARY_AID_COST_B: f64 = 2.5;
pub const FINANCIAL_AID_COST_B: f64 = 4.0;
/// Days before the same nation can receive another package.
pub const AID_WAIT_DAYS: u32 = 30;
/// Price at home of helping an aggressor most of the bloc stands against.
pub const AID_AGAINST_BLOC_CP: f64 = 6.0;
pub const AID_AGAINST_BLOC_APPROVAL: f64 = -1.5;
const AID_ALLY_RELATION: f64 = -3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DefenseProfile {
    pub deterrence: f64,
    pub readiness: f64,
    pub posture: DefensePosture,
    pub priority: DefensePriority,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AidTarget {
    pub iso_num: String,
    pub name: String,
    pub role: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct AidReport {
    pub message: String,
    pub news: NewsDraft,
    pub relation_gain: f64,
    pub cost_b: f64,
    pub forces_gain: Forces,
    pub target_treasury_gain_b: f64,
    pub reaction: AidReaction,
}

/// Nation massing troops against another one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AiCrisis {
    pub attacker: String,
    pub defender: String,
    /// Older saves only knew the last step before the war.
    #[serde(default)]
    pub stage: CrisisStage,
    /// The player has been called about this ultimatum.
    #[serde(default)]
    pub notified: bool,
    /// The player has rejected it.
    #[serde(default)]
    pub answered: bool,
}

/// Steps of a dispute, one month each.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum CrisisStage {
    Tension,
    Demand,
    #[default]
    Ultimatum,
}

/// Live fronts.
#[derive(Resource, Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ActiveWars {
    pub fronts: Vec<WarFront>,
    /// Dispute under way: each month it climbs a step or cools down.
    #[serde(default)]
    pub crisis: Option<AiCrisis>,
    /// Reparations, held territories and the summary of the last war.
    #[serde(default)]
    pub aftermath: Aftermath,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WarFront {
    pub attacker: String,
    pub defender: String,
    #[serde(default)]
    pub start_day: i32,
    pub intensity: f64,
    pub attacker_progress: f64,
    pub attacker_commit: ForceCommit,
    pub defender_commit: ForceCommit,
    #[serde(default)]
    pub attacker_directive: CampaignDirective,
    #[serde(default)]
    pub defender_directive: CampaignDirective,
    #[serde(default)]
    pub attacker_priority: ReinforcementPriority,
    #[serde(default)]
    pub defender_priority: ReinforcementPriority,
    #[serde(default)]
    pub phase: WarPhase,
    #[serde(default)]
    pub capitulated: bool,
    #[serde(default)]
    pub winner: String,
    #[serde(default)]
    pub loser: String,
    /// Co-belligerent allies that entered in defense of `defender` (#8).
    #[serde(default)]
    pub allies: Vec<String>,
    /// Day the winning player's treaty clock started; `None` until capitulation
    /// and on older saves, where it starts at the first day played.
    #[serde(default)]
    pub capitulated_day: Option<u32>,
    #[serde(default)]
    pub log: WarLog,
}

/// What the player needs to read about one of its fronts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct WarLog {
    /// `attacker_progress` at the end of each of the last `TRACK_DAYS` days.
    #[serde(default)]
    pub track: Vec<f64>,
    /// Blows to the front that did not come from the battle.
    #[serde(default)]
    pub sabotage: Vec<FrontSabotage>,
    /// Money the player spent on this war.
    #[serde(default)]
    pub cost_b: f64,
    /// Points of land, air and sea forces the player lost in battle.
    #[serde(default)]
    pub forces_lost: f64,
    #[serde(default)]
    pub opening_approval: Option<f64>,
    /// The enemy capitulated and the player has not seen it yet: the clock waits.
    #[serde(default)]
    pub prompt: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FrontSabotage {
    pub day: u32,
    pub by: String,
}

/// Points a successful military sabotage moves the front.
pub const SABOTAGE_FRONT: f64 = 6.0;
const TRACK_DAYS: usize = 31;
/// How long a sabotage stays among the causes shown to the player.
const SABOTAGE_SHOWN_DAYS: u32 = 60;

/// Days a governing player has to dictate the treaty before an armistice.
pub const TREATY_DEADLINE_DAYS: u32 = 30;
/// Days the incumbent government takes when the player is in opposition.
pub const TREATY_INCUMBENT_DAYS: u32 = 7;

/// Days left to close a front the player has won.
pub fn treaty_days_left(war: &WarFront, government: bool, day: u32) -> u32 {
    let term = if government {
        TREATY_DEADLINE_DAYS
    } else {
        TREATY_INCUMBENT_DAYS
    };
    (war.capitulated_day.unwrap_or(day) + term).saturating_sub(day)
}

impl WarFront {
    pub fn sync_phase(&mut self) {
        if self.capitulated {
            self.phase = WarPhase::Capitulated;
        } else if self.phase == WarPhase::Capitulated {
            self.capitulated = true;
        }
    }

    pub fn is_capitulated(&self) -> bool {
        self.capitulated || self.phase == WarPhase::Capitulated
    }
}

pub fn ensure_war_record(mut war: WarFront) -> WarFront {
    war.sync_phase();
    war
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ForceCommit {
    pub land: f64,
    pub air: f64,
    pub sea: f64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Forces {
    pub land: f64,
    pub air: f64,
    pub sea: f64,
}

impl Forces {
    fn total(self) -> f64 {
        self.land + self.air + self.sea
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct SideCombatPower {
    pub total: f64,
    pub land: f64,
    pub air: f64,
    pub sea: f64,
    pub mobility: f64,
    pub fuel: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FrontBrief {
    pub control: f64,
    pub air: f64,
    pub sea: f64,
    pub supply: f64,
    pub own_power: f64,
    pub enemy_power: f64,
    /// How the front moved lately and where this pace leads.
    pub trend: Vec<String>,
    pub causes: Vec<String>,
}

/// What a front would look like under an order not given yet. Changes are per day.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OrderForecast {
    pub own_power: f64,
    pub enemy_power: f64,
    pub front: f64,
    pub land_losses: f64,
    pub exhaustion: f64,
    pub cost_b: f64,
    pub approval: f64,
}

impl OrderForecast {
    /// One line for the war tab: power now, then what a month costs.
    pub fn summary(&self) -> String {
        let month = |per_day: f64| per_day * 30.0;
        let mut text = format!(
            "Potenza {:.1} contro {:.1}. Al mese: fronte {:+.0}%, esercito -{:.1}, logoramento +{:.1}%",
            self.own_power,
            self.enemy_power,
            month(self.front),
            month(self.land_losses),
            month(self.exhaustion),
        );
        if self.cost_b > 0.0 {
            text += &format!(
                ", cassa {}",
                crate::economy::format_billions(-month(self.cost_b))
            );
        }
        if self.approval > 0.0 {
            text += &format!(", consenso -{:.1}%", month(self.approval));
        }
        text + "."
    }
}

impl Default for ActiveWars {
    fn default() -> Self {
        Self::with_fronts(crate::economy::opening_fronts())
    }
}

impl ActiveWars {
    pub fn with_fronts(fronts: Vec<WarFront>) -> Self {
        Self {
            fronts,
            crisis: None,
            aftermath: Aftermath::default(),
        }
    }

    /// A capitulation or the summary of a finished war waits for the player.
    pub fn awaits_player(&self) -> bool {
        self.aftermath.recap.is_some() || self.fronts.iter().any(|war| war.log.prompt)
    }

    pub fn involves(&self, iso: &str) -> Option<&WarFront> {
        self.fronts
            .iter()
            .find(|war| war.attacker == iso || war.defender == iso)
    }

    pub fn at_war(&self, left: &str, right: &str) -> bool {
        self.fronts.iter().any(|war| {
            (war.attacker == left && war.defender == right)
                || (war.attacker == right && war.defender == left)
        })
    }
}

pub fn default_forces(military: f64, tech: f64) -> Forces {
    let mil = if military == 0.0 { 40.0 } else { military };
    Forces {
        land: round2(clamp(mil, 8.0, 100.0)),
        air: round2(clamp(mil * (0.62 + (tech * 0.12).min(0.28)), 6.0, 100.0)),
        sea: round2(clamp(mil * 0.74, 5.0, 100.0)),
    }
}

pub fn staff_commit(directive: CampaignDirective, effort: f64) -> ForceCommit {
    let (land_mix, air_mix, sea_mix) = match directive {
        CampaignDirective::Hold => (0.38, 0.42, 0.28),
        CampaignDirective::Offensive => (1.0, 0.88, 0.58),
        CampaignDirective::Limited => (0.72, 0.55, 0.36),
    };
    ForceCommit {
        land: js_round(clamp(effort * land_mix, 0.0, 100.0)),
        air: js_round(clamp(effort * air_mix, 0.0, 100.0)),
        sea: js_round(clamp(effort * sea_mix, 0.0, 100.0)),
    }
}

pub fn default_commit() -> ForceCommit {
    staff_commit(CampaignDirective::Limited, 75.0)
}

pub fn land_mobility(infrastructure_quality: f64) -> f64 {
    clamp(0.38 + (infrastructure_quality / 100.0) * 0.78, 0.38, 1.16)
}

pub fn fuel_readiness(nation: &NationEconomy) -> f64 {
    let energy = clamp(0.45 + nation.energy_reserve_ratio * 0.5, 0.4, 1.15);
    let oil = clamp(1.0 - nation.oil_shortage_pct() / 140.0, 0.35, 1.05);
    round2(energy * oil)
}

pub fn player_front_progress(war: &WarFront, player: &str) -> f64 {
    if war.attacker == player {
        war.attacker_progress
    } else {
        -war.attacker_progress
    }
}

pub fn front_label(progress: f64) -> &'static str {
    if progress >= 55.0 {
        "Stai avanzando"
    } else if progress <= -55.0 {
        "Il fronte arretra"
    } else if progress > 3.0 {
        "Leggero vantaggio"
    } else if progress < -3.0 {
        "Leggero svantaggio"
    } else {
        "Fronte fermo"
    }
}

/// Share of the power lost for each point of war exhaustion.
const READY_LOSS: f64 = 0.004;

pub fn side_combat_power(
    nation: &NationEconomy,
    opponent: &NationEconomy,
    commit: ForceCommit,
    attacker: bool,
) -> SideCombatPower {
    let ready = (1.0 - nation.war_exhaustion * READY_LOSS) * nation.defense_posture.power_mult();
    let mobility = land_mobility(nation.infrastructure_quality);
    let theater = if attacker {
        land_mobility(opponent.infrastructure_quality)
    } else {
        1.0
    };
    let fuel = fuel_readiness(nation);
    let land = nation.forces.land * (commit.land / 100.0) * mobility * theater * ready;
    let air = nation.forces.air * (commit.air / 100.0) * fuel * ready;
    let sea = nation.forces.sea * (commit.sea / 100.0) * fuel * ready;
    SideCombatPower {
        total: land * 1.15 + air * 0.7 + sea * 0.55,
        land,
        air,
        sea,
        mobility: round2(mobility * theater),
        fuel,
    }
}

/// Power of attacker and defender with orders, alliances and co-belligerents.
fn front_powers<N: Borrow<NationEconomy>>(
    war: &WarFront,
    attacker: &NationEconomy,
    defender: &NationEconomy,
    nations: &[N],
    wars: &ActiveWars,
    intel: &IntelState,
) -> (SideCombatPower, SideCombatPower) {
    let mut atk = side_combat_power(attacker, defender, war.attacker_commit, true);
    let mut def = side_combat_power(defender, attacker, war.defender_commit, false);
    atk.total *= order_effects(war.attacker_directive, war.attacker_priority, true).power;
    def.total *= (1.0
        + ally_defense_bonus(defender, nations, wars, intel)
        + cobelligerent_defense_bonus(war, nations))
        * order_effects(war.defender_directive, war.defender_priority, false).power;
    (atk, def)
}

/// Days of war before the armies start to dig in, and when they are fully dug in.
const DIG_IN_FROM: f64 = 90.0;
const DIG_IN_UNTIL: f64 = 365.0;
/// Share of the ground an advance still takes on a fully dug-in front.
const DUG_IN_ADVANCE: f64 = 0.3;

/// Trenches, minefields and prepared lines slow whoever advances on an old front:
/// Russia and Ukraine open the game after almost four years of war.
pub fn entrenchment(war: &WarFront, day: u32) -> f64 {
    // The web fixtures were recorded without trenches.
    #[cfg(test)]
    if crate::game::WebCalendar::active() {
        return 1.0;
    }
    let dug = clamp(
        (f64::from(war_days(war, day)) - DIG_IN_FROM) / (DIG_IN_UNTIL - DIG_IN_FROM),
        0.0,
        1.0,
    );
    1.0 - (1.0 - DUG_IN_ADVANCE) * dug
}

/// Part of the ground lost to the trenches that an offensive takes back.
const BREAKTHROUGH: f64 = 0.5;

/// Same for the order of whoever advances: an offensive is what breaks through.
fn ground_share(war: &WarFront, directive: CampaignDirective, day: u32) -> f64 {
    let share = entrenchment(war, day);
    if directive == CampaignDirective::Offensive {
        share + (1.0 - share) * BREAKTHROUGH
    } else {
        share
    }
}

/// Daily movement of the front, positive when the attacker gains ground.
fn front_shift(
    war: &WarFront,
    attacker: &NationEconomy,
    defender: &NationEconomy,
    atk_power: f64,
    def_power: f64,
    day: u32,
) -> f64 {
    let pace = (land_mobility(attacker.infrastructure_quality)
        + land_mobility(defender.infrastructure_quality))
        / 2.0;
    let shift = clamp(
        (atk_power - def_power) * 0.04 * war_front_factor(attacker, defender) * pace,
        -1.6,
        1.6,
    );
    let (directive, winning) = if shift > 0.0 {
        (
            war.attacker_directive,
            order_effects(war.attacker_directive, war.attacker_priority, true),
        )
    } else {
        (
            war.defender_directive,
            order_effects(war.defender_directive, war.defender_priority, false),
        )
    };
    shift * winning.advance * ground_share(war, directive, day)
}

/// Deployment of the sides the player does not command, renewed every day. The
/// panels call it too: before the first day of war they used to show an enemy that
/// had not mobilized yet (#193).
fn deploy_ai(war: &mut WarFront, attacker: &NationEconomy, defender: &NationEconomy, player: &str) {
    if war.attacker != player {
        war.attacker_commit = ai_commit(attacker, true);
    }
    if war.defender != player {
        war.defender_commit = ai_commit(defender, false);
    }
}

fn order_cost_b(nation: &NationEconomy, effects: OrderEffects, commit: ForceCommit) -> f64 {
    nation.gdp_b / 12.0 * effects.cost_share * (commit.land / 100.0) / 30.0
}

/// Daily price of the war for one side, with the order it is following.
fn pay_order(nation: &mut NationEconomy, effects: OrderEffects, commit: ForceCommit) {
    nation.war_exhaustion = round2(clamp(
        nation.war_exhaustion + effects.exhaustion,
        0.0,
        100.0,
    ));
    attrit(nation, commit, effects.losses);
    // Not `move_treasury`: a small country pays a few millions a day, and rounding
    // them every day would add up to another price than the one shown.
    nation.treasury_b -= order_cost_b(nation, effects, commit);
    if effects.approval > 0.0 {
        nation.shift_approval(-effects.approval);
    }
}

/// Effect and price of an order, read before giving it.
#[allow(clippy::too_many_arguments)]
pub fn order_forecast<N: Borrow<NationEconomy>>(
    wars: &ActiveWars,
    nations: &[N],
    intel: &IntelState,
    player: &str,
    index: usize,
    directive: CampaignDirective,
    priority: ReinforcementPriority,
    day: u32,
) -> Option<OrderForecast> {
    let mut wars = wars.clone();
    let war = wars.fronts.get(index)?.clone();
    wars.fronts[index] = with_order(war, player, directive, priority);
    allocate_player_fronts(&mut wars, player);
    let war = &mut wars.fronts[index];
    let (attacker, defender) = (
        nation_ref(nations, &war.attacker)?,
        nation_ref(nations, &war.defender)?,
    );
    deploy_ai(war, attacker, defender, player);
    let war = &wars.fronts[index];
    let (atk, def) = front_powers(war, attacker, defender, nations, &wars, intel);
    let shift = front_shift(war, attacker, defender, atk.total, def.total, day);
    let attacking = war.attacker == player;
    let effects = order_effects(directive, priority, attacking);
    let commit = commit_of(war, player);
    let (nation, own_power, enemy_power, front) = if attacking {
        (attacker, atk.total, def.total, shift)
    } else {
        (defender, def.total, atk.total, -shift)
    };
    Some(OrderForecast {
        own_power,
        enemy_power,
        front,
        land_losses: LAND_ATTRITION * effects.losses * commit.land / 100.0,
        exhaustion: effects.exhaustion,
        cost_b: order_cost_b(nation, effects, commit),
        approval: effects.approval,
    })
}

pub fn capital_distance_km(left: &NationEconomy, right: &NationEconomy) -> f64 {
    let to_rad = std::f64::consts::PI / 180.0;
    let d_lat = (right.lat - left.lat) * to_rad;
    let d_lon = (right.lon - left.lon) * to_rad;
    let lat1 = left.lat * to_rad;
    let lat2 = right.lat * to_rad;
    let h = (d_lat / 2.0).sin().powi(2) + lat1.cos() * lat2.cos() * (d_lon / 2.0).sin().powi(2);
    6371.0 * 2.0 * h.sqrt().atan2((1.0 - h).sqrt())
}

pub fn war_front_factor(attacker: &NationEconomy, defender: &NationEconomy) -> f64 {
    clamp(
        1.12 - capital_distance_km(attacker, defender) / 14000.0,
        0.38,
        1.08,
    )
}

/// Dynamic ally defense bonus: every other nation not at war with the
/// defender, sharing at least one alliance and with relation >= 40 gives
/// +0.03 (cap 0.18). Relations come from the live bilateral table.
pub fn ally_defense_bonus<N: Borrow<NationEconomy>>(
    defender: &NationEconomy,
    nations: &[N],
    wars: &ActiveWars,
    intel: &IntelState,
) -> f64 {
    let mut allies = 0;
    for other in nations {
        let other: &NationEconomy = other.borrow();
        if other.iso_num == defender.iso_num {
            continue;
        }
        if wars.at_war(&defender.iso_num, &other.iso_num) {
            continue;
        }
        let shared = defender.shares_alliance(other);
        let relation = intel.relation(&defender.iso_num, &other.iso_num);
        if shared && relation >= 40.0 {
            allies += 1;
        }
    }
    (f64::from(allies) * 0.03).min(0.18)
}

/// Direct combat contribution from declared co-belligerent allies on a war front (#8):
/// +0.08 per active co-belligerent not under foreign control (cap +0.20).
pub fn cobelligerent_defense_bonus<N: Borrow<NationEconomy>>(war: &WarFront, nations: &[N]) -> f64 {
    let active = war
        .allies
        .iter()
        .filter(|iso| {
            nation_ref(nations, iso).is_some_and(|nation| !nation.under_foreign_control())
        })
        .count();
    (active as f64 * 0.08).min(0.20)
}

pub fn commit_of(war: &WarFront, iso: &str) -> ForceCommit {
    if war.attacker == iso {
        war.attacker_commit
    } else {
        war.defender_commit
    }
}

pub fn directive_of(war: &WarFront, iso: &str) -> CampaignDirective {
    if war.attacker == iso {
        war.attacker_directive
    } else {
        war.defender_directive
    }
}

pub fn priority_of(war: &WarFront, iso: &str) -> ReinforcementPriority {
    if war.attacker == iso {
        war.attacker_priority
    } else {
        war.defender_priority
    }
}

pub fn priority_weight(priority: ReinforcementPriority) -> f64 {
    match priority {
        ReinforcementPriority::High => 3.0,
        ReinforcementPriority::Low => 1.0,
        ReinforcementPriority::Auto | ReinforcementPriority::Medium => 2.0,
    }
}

pub fn single_front_effort(priority: ReinforcementPriority) -> f64 {
    match priority {
        ReinforcementPriority::High => 100.0,
        ReinforcementPriority::Medium => 70.0,
        ReinforcementPriority::Low => 40.0,
        ReinforcementPriority::Auto => 75.0,
    }
}

pub fn with_order(
    mut war: WarFront,
    iso: &str,
    directive: CampaignDirective,
    priority: ReinforcementPriority,
) -> WarFront {
    if war.attacker == iso {
        war.attacker_directive = directive;
        war.attacker_priority = priority;
    } else {
        war.defender_directive = directive;
        war.defender_priority = priority;
    }
    war
}

pub fn with_commit(mut war: WarFront, iso: &str, commit: ForceCommit) -> WarFront {
    if war.attacker == iso {
        war.attacker_commit = commit;
    } else {
        war.defender_commit = commit;
    }
    war
}

pub fn allocate_player_fronts(wars: &mut ActiveWars, player: &str) {
    let fronts: Vec<usize> = wars
        .fronts
        .iter()
        .enumerate()
        .filter(|(_, war)| {
            !war.is_capitulated() && (war.attacker == player || war.defender == player)
        })
        .map(|(index, _)| index)
        .collect();
    if fronts.is_empty() {
        return;
    }
    let weights: Vec<f64> = fronts
        .iter()
        .map(|&index| priority_weight(priority_of(&wars.fronts[index], player)))
        .collect();
    let weight_sum: f64 = weights.iter().sum();
    for (slot, &index) in fronts.iter().enumerate() {
        let war = wars.fronts[index].clone();
        let effort = if fronts.len() == 1 {
            single_front_effort(priority_of(&war, player))
        } else {
            js_round(100.0 * weights[slot] / weight_sum)
        };
        let commit = staff_commit(directive_of(&war, player), effort);
        wars.fronts[index] = with_commit(war, player, commit);
    }
}

fn require_player_front(
    wars: &ActiveWars,
    player: &str,
    government: bool,
    index: usize,
) -> Result<(), String> {
    if !government {
        return Err("Sei all’opposizione: solo il Governo dirige la campagna.".into());
    }
    let Some(war) = wars.fronts.get(index) else {
        return Err("Questo fronte non accetta più ordini.".into());
    };
    if war.is_capitulated() {
        return Err("Questo fronte non accetta più ordini.".into());
    }
    if war.attacker != player && war.defender != player {
        return Err("Puoi dirigere solo i tuoi fronti.".into());
    }
    Ok(())
}

pub fn set_directive(
    wars: &mut ActiveWars,
    player: &str,
    government: bool,
    index: usize,
    directive: CampaignDirective,
) -> Result<String, String> {
    require_player_front(wars, player, government, index)?;
    let war = wars.fronts[index].clone();
    let priority = priority_of(&war, player);
    wars.fronts[index] = with_order(war, player, directive, priority);
    allocate_player_fronts(wars, player);
    Ok(format!(
        "Direttiva: {}. Lo stato maggiore schiera le forze.",
        directive.label()
    ))
}

pub fn set_priority(
    wars: &mut ActiveWars,
    player: &str,
    government: bool,
    index: usize,
    priority: ReinforcementPriority,
) -> Result<String, String> {
    require_player_front(wars, player, government, index)?;
    let war = wars.fronts[index].clone();
    let directive = directive_of(&war, player);
    wars.fronts[index] = with_order(war, player, directive, priority);
    allocate_player_fronts(wars, player);
    Ok(format!("Priorità rinforzi: {}.", priority.label()))
}

/// Movement of the front over the last `days`, seen from the player's side.
pub fn front_change(war: &WarFront, player: &str, days: usize) -> Option<f64> {
    let start = war.log.track.len().checked_sub(days + 1)?;
    let moved = war.attacker_progress - war.log.track[start];
    Some(if war.attacker == player {
        moved
    } else {
        -moved
    })
}

pub fn front_brief<N: Borrow<NationEconomy>>(
    war: &WarFront,
    nations: &[N],
    wars: &ActiveWars,
    intel: &IntelState,
    player: &str,
    day: u32,
) -> Option<FrontBrief> {
    let mut ready = ensure_war_record(war.clone());
    let player_is_attacker = ready.attacker == player;
    if !player_is_attacker && ready.defender != player {
        return None;
    }
    let enemy_iso = if player_is_attacker {
        ready.defender.as_str()
    } else {
        ready.attacker.as_str()
    };
    let player_nation = nation_ref(nations, player)?;
    let enemy_nation = nation_ref(nations, enemy_iso)?;
    let (attacker_nation, defender_nation) = if player_is_attacker {
        (player_nation, enemy_nation)
    } else {
        (enemy_nation, player_nation)
    };
    deploy_ai(&mut ready, attacker_nation, defender_nation, player);
    let (atk, def) = front_powers(
        &ready,
        attacker_nation,
        defender_nation,
        nations,
        wars,
        intel,
    );
    let shift = front_shift(
        &ready,
        attacker_nation,
        defender_nation,
        atk.total,
        def.total,
        day,
    );
    let (own, foe, pace) = if player_is_attacker {
        (atk, def, shift)
    } else {
        (def, atk, -shift)
    };
    let (own_power, enemy_power) = (own.total, foe.total);
    let progress = player_front_progress(&ready, player);
    let trend = front_trend(&ready, player, progress, pace);
    let mut causes: Vec<String> = Vec::new();
    if own.mobility < 0.72 {
        causes.push("Le infrastrutture rallentano i mezzi di terra.".into());
    }
    if player_is_attacker && land_mobility(enemy_nation.infrastructure_quality) < 0.7 {
        causes.push("Il teatro nemico ha strade scarse: l’avanzata di terra costa di più.".into());
    }
    if own.fuel < 0.78 {
        causes.push("Energia o petrolio scarsi: aria e mare rendono poco.".into());
    }
    if war_front_factor(attacker_nation, defender_nation) < 0.72 {
        causes.push("La distanza tra le capitali allunga il fronte.".into());
    }
    if own_power + 1.0 < enemy_power {
        causes.push("La potenza schierata è sotto quella avversaria.".into());
    } else {
        causes.push("La potenza schierata regge il confronto.".into());
    }
    let backers = ally_defense_bonus(defender_nation, nations, wars, intel)
        + cobelligerent_defense_bonus(&ready, nations);
    if backers > 0.0 {
        causes.push(format!(
            "Gli alleati di {} aggiungono il {:.0}% alla sua potenza in difesa.",
            defender_nation.name,
            backers * 100.0
        ));
    }
    let tired = player_nation.war_exhaustion * READY_LOSS * 100.0;
    if tired >= 5.0 {
        causes.push(format!(
            "Il nostro logoramento toglie il {tired:.0}% di potenza."
        ));
    }
    let dug_in = entrenchment(&ready, day);
    if dug_in < 1.0 {
        causes.push(format!(
            "Fronte trincerato dopo {} giorni di guerra: chi avanza prende il {:.0}% del terreno, il {:.0}% con un’Offensiva.",
            war_days(&ready, day),
            dug_in * 100.0,
            ground_share(&ready, CampaignDirective::Offensive, day) * 100.0
        ));
    }
    if directive_of(&ready, player) == CampaignDirective::Hold && own_power > enemy_power {
        causes.push("L’ordine «Tenere» sfrutta solo un quarto del vantaggio.".into());
    }
    for blow in &ready.log.sabotage {
        if day.saturating_sub(blow.day) > SABOTAGE_SHOWN_DAYS {
            continue;
        }
        let who = crate::economy::nation_name(&blow.by).unwrap_or(&blow.by);
        causes.push(format!(
            "{}: sabotaggio militare di {who}, fronte {:+.0} punti.",
            crate::save::format_sim_date(blow.day),
            if blow.by == player {
                SABOTAGE_FRONT
            } else {
                -SABOTAGE_FRONT
            }
        ));
    }
    if progress <= -20.0 {
        causes.push(
            "Il fronte arretra: prima di alzare la direttiva, guarda il rifornimento.".into(),
        );
    }
    let air_share = if own.air + foe.air <= 0.0 {
        50.0
    } else {
        own.air / (own.air + foe.air) * 100.0
    };
    let sea_share = if own.sea + foe.sea <= 0.0 {
        50.0
    } else {
        own.sea / (own.sea + foe.sea) * 100.0
    };
    Some(FrontBrief {
        control: js_round(clamp((progress + 100.0) / 2.0, 0.0, 100.0)),
        air: js_round(clamp(air_share, 0.0, 100.0)),
        sea: js_round(clamp(sea_share, 0.0, 100.0)),
        supply: js_round(clamp(own.mobility.min(own.fuel) * 100.0, 0.0, 100.0)),
        own_power: round2(own_power),
        enemy_power: round2(enemy_power),
        trend,
        causes,
    })
}

fn front_trend(war: &WarFront, player: &str, progress: f64, pace: f64) -> Vec<String> {
    let mut trend = Vec::new();
    let recent: Vec<String> = [7, 30]
        .into_iter()
        .filter_map(|days| {
            front_change(war, player, days).map(|moved| format!("{moved:+.1} in {days} giorni"))
        })
        .collect();
    trend.push(if recent.is_empty() {
        "Fronte: la variazione si legge dopo una settimana di guerra.".into()
    } else {
        format!("Fronte: {}.", recent.join(", "))
    });
    let per_month = pace * 30.0;
    let goal = if pace > 0.0 {
        100.0 - progress
    } else {
        100.0 + progress
    };
    trend.push(if per_month.abs() < 1.0 {
        "Con le forze di oggi il fronte resta fermo.".into()
    } else {
        format!(
            "Con le forze di oggi {per_month:+.0} al mese: {} tra circa {:.0} mesi.",
            if pace > 0.0 {
                "il nemico capitola"
            } else {
                "capitoliamo"
            },
            (goal / per_month.abs()).ceil().max(1.0)
        )
    });
    trend
}

pub fn end_hostilities(
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    winner_iso: &str,
    loser_iso: &str,
) {
    let Some(winner_index) = nations
        .iter()
        .position(|nation| nation.iso_num == winner_iso)
    else {
        return;
    };
    let Some(loser_index) = nations
        .iter()
        .position(|nation| nation.iso_num == loser_iso)
    else {
        return;
    };
    let winner = &mut nations[winner_index];
    winner.war_count = (winner.war_count - 1.0).max(0.0);
    winner.war_exhaustion = round2((winner.war_exhaustion - 20.0).max(0.0));
    winner.stability_pct = round2(clamp(winner.stability_pct + 4.0, 0.0, 100.0));
    let loser = &mut nations[loser_index];
    loser.war_count = (loser.war_count - 1.0).max(0.0);
    loser.war_exhaustion = round2((loser.war_exhaustion - 20.0).max(0.0));
    loser.stability_pct = round2(clamp(loser.stability_pct + 2.0, 0.0, 100.0));
    intel.set_relation_pair(winner_iso, loser_iso, -35.0);
}

/// Applies a treaty between two nations. `started` tells whether the winner is the
/// one that opened the war.
#[allow(clippy::too_many_arguments)]
pub fn apply_treaty_to_nations(
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    aftermath: &mut Aftermath,
    winner_iso: &str,
    loser_iso: &str,
    term: TreatyTerm,
    started: bool,
) -> String {
    let Some(winner_index) = nations
        .iter()
        .position(|nation| nation.iso_num == winner_iso)
    else {
        return "Trattato non applicabile.".into();
    };
    let Some(loser_index) = nations
        .iter()
        .position(|nation| nation.iso_num == loser_iso)
    else {
        return "Trattato non applicabile.".into();
    };
    let winner_name = nations[winner_index].name.clone();
    let loser_name = nations[loser_index].name.clone();
    match term {
        TreatyTerm::Reparations => {
            let due = crate::peace::reparations_due(&nations[loser_index], winner_iso);
            let (monthly, months) = (due.monthly_b, due.months_left);
            aftermath.reparations.push(due);
            end_hostilities(nations, intel, winner_iso, loser_iso);
            format!(
                "{loser_name} paga riparazioni a {winner_name}: {} al mese per {months} mesi, {} in tutto.",
                crate::economy::format_billions(monthly),
                crate::economy::format_billions(monthly * f64::from(months))
            )
        }
        TreatyTerm::Occupation | TreatyTerm::Annexation => {
            let kind = if term == TreatyTerm::Annexation {
                OccupationKind::Annexed
            } else {
                OccupationKind::Occupied
            };
            let annexed = kind == OccupationKind::Annexed;
            let record = crate::peace::HeldTerritory::new(
                &nations[winner_index],
                &nations[loser_index],
                annexed,
                started,
            );
            let months = record.months_left;
            let cash = if annexed {
                let Ok([winner, loser]) = nations.get_disjoint_mut([winner_index, loser_index])
                else {
                    return "Trattato non applicabile.".into();
                };
                aftermath.held.retain(|held| held.iso != loser_iso);
                aftermath.held.push(record);
                winner.seize_state(loser)
            } else {
                0.0
            };
            let loser = &mut nations[loser_index];
            loser.controller_iso = winner_iso.to_string();
            loser.occupied = true;
            loser.annexed = annexed;
            loser.occupation = Some(kind);
            loser.stability_pct = round2(clamp(loser.stability_pct - 8.0, 0.0, 100.0));
            end_hostilities(nations, intel, winner_iso, loser_iso);
            if annexed {
                inherit_annexed_ties(nations, winner_iso, loser_iso);
                format!(
                    "{loser_name} è annesso come territorio di {winner_name}: subito {} in cassa, economia, popolazione e centrali a rate in {months} mesi.",
                    crate::economy::format_billions(cash)
                )
            } else {
                format!("{winner_name} occupa {loser_name}.")
            }
        }
        TreatyTerm::StatusQuo => {
            end_hostilities(nations, intel, winner_iso, loser_iso);
            format!("Cessate il fuoco tra {winner_name} e {loser_name}, senza cessioni.")
        }
    }
}

/// After an annexation nobody may keep pointing at the vanished state: the
/// territories it controlled pass to the winner (a winner it was occupying is
/// freed) and it drops out of everyone's trade and energy partners.
fn inherit_annexed_ties(nations: &mut [NationEconomy], winner_iso: &str, loser_iso: &str) {
    for nation in nations.iter_mut() {
        nation.remove_trade_partner(loser_iso);
        nation.remove_energy_partner(loser_iso);
        if nation.iso_num == loser_iso || nation.controller_iso != loser_iso {
            continue;
        }
        nation.controller_iso = winner_iso.to_string();
        if nation.iso_num == winner_iso {
            nation.occupied = false;
            nation.occupation = None;
        }
    }
}

#[allow(clippy::too_many_arguments)]
pub fn settle_war_treaty(
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    player: &str,
    government: bool,
    front_index: usize,
    term: TreatyTerm,
    day: u32,
) -> Result<NewsDraft, String> {
    if !government {
        return Err("Sei all’opposizione: solo il Governo firma i trattati.".into());
    }
    let Some(raw) = wars.fronts.get(front_index).cloned() else {
        return Err("Il trattato si firma solo dopo la capitolazione.".into());
    };
    let war = ensure_war_record(raw);
    if !war.is_capitulated() || war.winner.is_empty() || war.loser.is_empty() {
        return Err("Il trattato si firma solo dopo la capitolazione.".into());
    }
    if war.winner != player {
        return Err("Solo il vincitore detta i termini del trattato.".into());
    }
    let winner_name = nations
        .iter()
        .find(|nation| nation.iso_num == war.winner)
        .map(|nation| nation.name.clone())
        .unwrap_or_else(|| war.winner.clone());
    let loser_name = nations
        .iter()
        .find(|nation| nation.iso_num == war.loser)
        .map(|nation| nation.name.clone())
        .unwrap_or_else(|| war.loser.clone());
    let annexed = term == TreatyTerm::Annexation;
    let started = crate::peace::winner_started(&war);
    let mut reactions = Vec::new();
    let sides = (
        nation_ref(nations, &war.winner),
        nation_ref(nations, &war.loser),
    );
    if let (Some(winner), Some(loser)) = sides {
        if annexed {
            if let Some(refusal) = crate::peace::annexation_refusal(winner, loser) {
                return Err(refusal);
            }
        }
        if annexed || term == TreatyTerm::Occupation {
            reactions =
                crate::peace::reactions(winner, loser, started, annexed, nations, intel, diplomacy);
        }
        if term == TreatyTerm::Occupation {
            let record = crate::peace::HeldTerritory::new(winner, loser, false, started);
            wars.aftermath.held.retain(|held| held.iso != war.loser);
            wars.aftermath.held.push(record);
        }
    }
    let mut detail = apply_treaty_to_nations(
        nations,
        intel,
        &mut wars.aftermath,
        &war.winner,
        &war.loser,
        term,
        started,
    );
    let lost_gdp = nation_ref(nations, &war.loser)
        .map(|loser| loser.gdp_b)
        .unwrap_or(0.0);
    let lost_plants = nation_ref(nations, &war.loser)
        .map(|loser| loser.plant_count())
        .unwrap_or(0);
    if let Some(winner_mut) = nations.iter_mut().find(|n| n.iso_num == war.winner) {
        let (kind, label, gdp_delta) = match term {
            TreatyTerm::Annexation => (
                "annexation",
                format!("Annessione di {loser_name} ({lost_plants} centrali ereditate)"),
                lost_gdp,
            ),
            TreatyTerm::Occupation => ("war", format!("Occupazione di {loser_name}"), 0.0),
            TreatyTerm::Reparations => ("war", format!("Riparazioni da {loser_name}"), 0.0),
            TreatyTerm::StatusQuo => ("war", format!("Cessate il fuoco con {loser_name}"), 0.0),
        };
        winner_mut.record_major_event(day, kind, label, 0.0, 0.0, gdp_delta, 0.0);
    }
    crate::peace::apply_reactions(
        player,
        &war.winner,
        &reactions,
        nations,
        intel,
        diplomacy,
        day,
    );
    if annexed || term == TreatyTerm::Occupation {
        detail = format!(
            "{detail} {}.",
            crate::peace::reactions_summary(&reactions).join(". ")
        );
    }
    wars.aftermath.recap = Some(crate::peace::recap(
        &war,
        nations,
        player,
        day,
        detail.clone(),
    ));
    wars.fronts.remove(front_index);
    // If the losing state ceased to exist via full annexation, close any other
    // lingering war fronts involving that vanished state as well.
    if term == TreatyTerm::Annexation {
        wars.fronts.retain(|f| {
            let opponent = if f.attacker == war.loser {
                &f.defender
            } else if f.defender == war.loser {
                &f.attacker
            } else {
                return true;
            };
            if let Some(nation) = nations.iter_mut().find(|n| n.iso_num == *opponent) {
                nation.war_count = (nation.war_count - 1.0).max(0.0);
            }
            false
        });
    }
    Ok(NewsDraft {
        day,
        category: "war",
        severity: "warning",
        title: format!("Trattato firmato: {winner_name} e {loser_name}"),
        body: detail,
        nation_iso: war.loser,
    })
}

fn ai_commit(nation: &NationEconomy, attacker: bool) -> ForceCommit {
    let fuel = fuel_readiness(nation);
    ForceCommit {
        land: if attacker { 72.0 } else { 78.0 },
        air: js_round(clamp(38.0 + fuel * 22.0, 20.0, 70.0)),
        sea: js_round(clamp(18.0 + fuel * 16.0, 10.0, 45.0)),
    }
}

/// Land forces lost per day by a full deployment under a neutral order.
const LAND_ATTRITION: f64 = 0.035;

fn attrit(nation: &mut NationEconomy, commit: ForceCommit, losses: f64) {
    nation.forces.land = round2(clamp(
        nation.forces.land - LAND_ATTRITION * losses * (commit.land / 100.0),
        4.0,
        100.0,
    ));
    nation.forces.air = round2(clamp(
        nation.forces.air - 0.03 * losses * (commit.air / 100.0),
        3.0,
        100.0,
    ));
    nation.forces.sea = round2(clamp(
        nation.forces.sea - 0.025 * losses * (commit.sea / 100.0),
        3.0,
        100.0,
    ));
}

fn capitulation(
    war: &WarFront,
    atk: &NationEconomy,
    def: &NationEconomy,
) -> Option<(String, String)> {
    let atk_broken = war.attacker_progress <= -100.0
        || (atk.war_exhaustion >= 78.0 && war.attacker_progress <= -55.0);
    let def_broken = war.attacker_progress >= 100.0
        || (def.war_exhaustion >= 78.0 && war.attacker_progress >= 55.0);
    if def_broken && !atk_broken {
        return Some((atk.iso_num.clone(), def.iso_num.clone()));
    }
    if atk_broken && !def_broken {
        return Some((def.iso_num.clone(), atk.iso_num.clone()));
    }
    if atk_broken && def_broken {
        return Some(if war.attacker_progress >= 0.0 {
            (atk.iso_num.clone(), def.iso_num.clone())
        } else {
            (def.iso_num.clone(), atk.iso_num.clone())
        });
    }
    if atk.war_exhaustion > 88.0 && def.war_exhaustion > 88.0 {
        return Some(if war.attacker_progress >= 0.0 {
            (atk.iso_num.clone(), def.iso_num.clone())
        } else {
            (def.iso_num.clone(), atk.iso_num.clone())
        });
    }
    None
}

pub fn recover_forces(nation: &mut NationEconomy) {
    let base = default_forces(nation.military_strength, nation.endowment[5]);
    let shift = nation.defense_priority.force_shift();
    let target = Forces {
        land: clamp(base.land + shift.land, 4.0, 100.0),
        air: clamp(base.air + shift.air, 3.0, 100.0),
        sea: clamp(base.sea + shift.sea, 3.0, 100.0),
    };
    let rate = if nation.war_count > 0.0 { 0.04 } else { 0.1 };
    nation.forces.land = round2(nation.forces.land * (1.0 - rate) + target.land * rate);
    nation.forces.air = round2(nation.forces.air * (1.0 - rate) + target.air * rate);
    nation.forces.sea = round2(nation.forces.sea * (1.0 - rate) + target.sea * rate);
}

/// Peacetime defense profile shown in the War/Defense panel. Pure over the
/// nation's forces, energy/fuel readiness, infrastructure and chosen posture.
pub fn defense_profile(nation: &NationEconomy) -> DefenseProfile {
    let posture = nation.defense_posture;
    let (deterrence_bonus, readiness_bonus) = posture.bonuses();
    let base_forces = (nation.forces.land + nation.forces.air + nation.forces.sea) / 3.0;
    let deterrence = round2(clamp(
        base_forces + nation.military_strength * 0.15 + deterrence_bonus,
        0.0,
        100.0,
    ));
    let readiness = round2(clamp(
        fuel_readiness(nation) * 100.0 * 0.65
            + nation.infrastructure_quality * 0.25
            + readiness_bonus,
        0.0,
        100.0,
    ));
    DefenseProfile {
        deterrence,
        readiness,
        posture,
        priority: nation.defense_priority,
    }
}

pub fn set_defense_posture(
    nations: &mut [NationEconomy],
    player: &str,
    government: bool,
    posture: DefensePosture,
    day: u32,
) -> Result<String, String> {
    if !government {
        return Err("Sei all'opposizione: solo il Governo imposta la postura di difesa.".into());
    }
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    if nation
        .pending_posture
        .is_some_and(|change| change.posture == posture)
    {
        return Err(format!(
            "Il passaggio a {} è già in corso.",
            posture.label()
        ));
    }
    if nation.defense_posture == posture {
        if nation.pending_posture.take().is_some() {
            return Ok(format!(
                "Cambio annullato: resta la postura {}. I CP spesi non tornano.",
                posture.label()
            ));
        }
        return Err(format!("La postura è già {}.", posture.label()));
    }
    nation.pending_posture = Some(PostureChange {
        posture,
        ready_day: day + POSTURE_CHANGE_DAYS,
    });
    Ok(format!(
        "Postura di difesa: passaggio a {} avviato (-{POSTURE_CHANGE_COST:.0} CP), operativo tra {POSTURE_CHANGE_DAYS} giorni.",
        posture.label()
    ))
}

/// Complete the posture changes whose month of redeployment is over.
fn complete_posture_changes(nations: &mut [NationEconomy], day: u32) -> Vec<NewsDraft> {
    let mut news = Vec::new();
    for nation in nations {
        let Some(change) = nation
            .pending_posture
            .take_if(|change| day >= change.ready_day)
        else {
            continue;
        };
        nation.defense_posture = change.posture;
        news.push(NewsDraft {
            day,
            category: "war",
            severity: "info",
            title: format!(
                "{}: operativa la postura {}",
                nation.name,
                change.posture.label()
            ),
            body: change.posture.hint().into(),
            nation_iso: nation.iso_num.clone(),
        });
    }
    news
}

pub fn set_defense_priority(
    nations: &mut [NationEconomy],
    player: &str,
    government: bool,
    priority: DefensePriority,
) -> Result<String, String> {
    if !government {
        return Err("Sei all'opposizione: solo il Governo sceglie la modernizzazione.".into());
    }
    let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    nation.defense_priority = priority;
    let gain = priority.aid_forces();
    Ok(format!(
        "Priorità di modernizzazione: {}. {} Pacchetto di aiuti: terra +{:.1}, aria +{:.1}, mare +{:.1}.",
        priority.label(),
        priority.hint(),
        gain.land,
        gain.air,
        gain.sea
    ))
}

/// Nations currently involved in an active (non-capitulated) war that the
/// player is not fighting against, sorted by name.
pub fn aid_targets<N: Borrow<NationEconomy>>(
    wars: &ActiveWars,
    nations: &[N],
    player: &str,
) -> Vec<AidTarget> {
    let mut out: Vec<AidTarget> = Vec::new();
    for war in &wars.fronts {
        if war.is_capitulated() {
            continue;
        }
        for (iso, role) in [(&war.attacker, "Aggressore"), (&war.defender, "Difensore")] {
            if iso.as_str() == player || wars.at_war(player, iso.as_str()) {
                continue;
            }
            if out.iter().any(|target| target.iso_num == *iso) {
                continue;
            }
            if let Some(nation) = nation_ref(nations, iso) {
                out.push(AidTarget {
                    iso_num: iso.clone(),
                    name: nation.name.clone(),
                    role,
                });
            }
        }
    }
    out.sort_by(|left, right| left.name.cmp(&right.name));
    out
}

/// Deliver one military or financial aid package to a nation at war.
/// Government-only; costs treasury, changes bilateral relations and, for
/// military aid, raises the recipient's forces according to the sender's
/// modernization priority. Taking a side has a price: see `aid_reaction`.
#[allow(clippy::too_many_arguments)]
pub fn send_aid(
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    player: &str,
    target_iso: &str,
    kind: AidKind,
    government: bool,
    day: u32,
) -> Result<AidReport, String> {
    if !government {
        return Err("Sei all'opposizione: solo il Governo autorizza gli aiuti.".into());
    }
    if target_iso == player {
        return Err("Non puoi inviare aiuti alla tua stessa nazione.".into());
    }
    let Some(player_index) = nations.iter().position(|nation| nation.iso_num == player) else {
        return Err("Nazione giocatore assente".into());
    };
    let Some(target_index) = nations
        .iter()
        .position(|nation| nation.iso_num == target_iso)
    else {
        return Err("Nazione destinataria non trovata.".into());
    };
    if !in_active_war(wars, target_iso) {
        return Err("La nazione scelta non è in conflitto attivo.".into());
    }
    if wars.at_war(player, target_iso) {
        return Err("Non puoi aiutare una nazione contro cui sei in guerra.".into());
    }
    if let Some(refusal) = aid_wait_refusal(diplomacy, &nations[target_index], day) {
        return Err(refusal);
    }
    let cost = kind.cost_b(nations[player_index].gdp_b);
    if nations[player_index].treasury_b < cost {
        return Err(format!(
            "Cassa insufficiente: servono {} per gli aiuti.",
            crate::economy::format_billions(cost)
        ));
    }
    let reaction = aid_reaction(player, target_iso, nations.iter(), wars, intel, diplomacy);
    let _ = reaction.cost_cp;
    nations[player_index].move_treasury(-cost);
    let mut forces_gain = Forces {
        land: 0.0,
        air: 0.0,
        sea: 0.0,
    };
    let mut target_treasury_gain_b = 0.0;
    match kind {
        AidKind::Military => {
            let gain = nations[player_index].defense_priority.aid_forces();
            forces_gain = gain;
            let target = &mut nations[target_index];
            target.forces.land = round2(clamp(target.forces.land + gain.land, 4.0, 100.0));
            target.forces.air = round2(clamp(target.forces.air + gain.air, 3.0, 100.0));
            target.forces.sea = round2(clamp(target.forces.sea + gain.sea, 3.0, 100.0));
        }
        AidKind::Financial => {
            nations[target_index].move_treasury(cost);
            target_treasury_gain_b = cost;
        }
    }
    let relation_gain = kind.relation_gain();
    intel.shift_relation(player, target_iso, relation_gain);
    reaction.apply(kind, &mut nations[player_index], intel);
    diplomacy
        .aid_ready
        .insert(target_iso.to_string(), day + AID_WAIT_DAYS);
    let player_name = nations[player_index].name.clone();
    let target_name = nations[target_index].name.clone();
    let priority_label = nations[player_index].defense_priority.label();
    let title = format!("{} a {}", kind.label(), target_name);
    let message = match kind {
        AidKind::Military => format!(
            "{player_name} invia aiuti militari a {target_name} (priorità {priority_label}): terra +{:.1}, aria +{:.1}, mare +{:.1}. Costo {cost:.1} mld $, relazioni +{relation_gain:.0}.",
            forces_gain.land, forces_gain.air, forces_gain.sea
        ),
        AidKind::Financial => format!(
            "{player_name} invia aiuti finanziari a {target_name}: +{cost:.1} mld $ alla cassa. Costo {cost:.1} mld $, relazioni +{relation_gain:.0}."
        ),
    };
    let message = format!("{message} Reazioni: {}.", reaction.summary(kind));
    let news = NewsDraft {
        day,
        category: "war",
        severity: "info",
        title,
        body: message.clone(),
        nation_iso: target_iso.to_string(),
    };
    Ok(AidReport {
        message,
        news,
        relation_gain,
        cost_b: cost,
        forces_gain,
        target_treasury_gain_b,
        reaction,
    })
}

/// No belligerent talks peace before this many days of war.
const PEACE_MIN_DAYS: u32 = 30;
/// Willingness an enemy needs to accept a ceasefire.
const PEACE_THRESHOLD: f64 = 30.0;
/// Days of war after which peace brings its full relief at home.
const PEACE_FULL_RELIEF_DAYS: f64 = 180.0;

pub fn war_days(war: &WarFront, day: u32) -> u32 {
    (i64::from(day) - i64::from(war.start_day)).max(0) as u32
}

/// Share of the peace dividend earned by the war actually fought, `0..=1`.
pub fn peace_relief_share(war: &WarFront, day: u32) -> f64 {
    clamp(
        f64::from(war_days(war, day)) / PEACE_FULL_RELIEF_DAYS,
        0.0,
        1.0,
    )
}

/// How ready the enemy is to stop: long wars, exhaustion and a front going the
/// player's way push for it. Whoever attacked still has aims to reach.
fn peace_willingness(war: &WarFront, opponent: &NationEconomy, player: &str, day: u32) -> f64 {
    let aims = if war.attacker == opponent.iso_num {
        -10.0
    } else {
        10.0
    };
    f64::from(war_days(war, day)).min(200.0) * 0.15
        + opponent.war_exhaustion * 0.6
        + player_front_progress(war, player) * 0.4
        + aims
}

pub fn ceasefire_refusal<N: Borrow<NationEconomy>>(
    wars: &ActiveWars,
    nations: &[N],
    player: &str,
    target_iso: &str,
    day: u32,
) -> Option<String> {
    let war = wars.fronts.iter().find(|war| {
        (war.attacker == player && war.defender == target_iso)
            || (war.attacker == target_iso && war.defender == player)
    })?;
    if war.is_capitulated() {
        return Some("La guerra è già decisa: il trattato si firma dalla sezione Guerra.".into());
    }
    let progress = player_front_progress(war, player);
    let opponent = nation_ref(nations, target_iso)?;
    let days = war_days(war, day);
    let role = if war.attacker == target_iso {
        "ha attaccato e non ha ancora raggiunto i suoi obiettivi"
    } else {
        "è stato attaccato e vuole garanzie"
    };
    if days < PEACE_MIN_DAYS {
        return Some(format!(
            "{} rifiuta la pace: {role}. Nessuna trattativa prima di {PEACE_MIN_DAYS} giorni di guerra (ne mancano {}).",
            opponent.name,
            PEACE_MIN_DAYS - days
        ));
    }
    let gap = PEACE_THRESHOLD - peace_willingness(war, opponent, player, day);
    if gap <= 0.0 {
        return None;
    }
    let needed_exhaustion = (opponent.war_exhaustion + gap / 0.6).ceil();
    let needed_progress = (progress + gap / 0.4).ceil();
    let mut ways = Vec::new();
    if needed_exhaustion <= 100.0 {
        ways.push(format!(
            "il loro logoramento al {needed_exhaustion:.0}% (ora {}%)",
            js_round(opponent.war_exhaustion)
        ));
    }
    if needed_progress < 100.0 {
        ways.push(format!(
            "il fronte a {needed_progress:+.0} (ora {:+.0})",
            js_round(progress)
        ));
    }
    let need = if ways.is_empty() {
        "Servono insieme più logoramento nemico e un fronte migliore.".to_string()
    } else {
        format!(
            "Serve {}; anche il passare del tempo li avvicina alla pace.",
            ways.join(" oppure ")
        )
    };
    Some(format!("{} rifiuta la pace: {role}. {need}", opponent.name))
}

fn nation_name(nations: &[NationEconomy], iso: &str) -> String {
    nations
        .iter()
        .find(|nation| nation.iso_num == iso)
        .map(|nation| nation.name.clone())
        .unwrap_or_else(|| iso.to_string())
}

/// Daily war progression. Recomputes the player's staff deployment from the
/// saved directives/priorities, updates fronts and returns war news items.
pub fn advance_wars(
    player: &str,
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    player_government: bool,
    day: u32,
) -> Vec<NewsDraft> {
    allocate_player_fronts(wars, player);
    let all_fronts = wars.fronts.clone();
    let snapshot = ActiveWars::with_fronts(all_fronts);
    let mut news = complete_posture_changes(nations, day);
    let mut next = Vec::new();
    for raw in std::mem::take(&mut wars.fronts) {
        let mut war = ensure_war_record(raw);
        let Some(atk_i) = index_of(nations, &war.attacker) else {
            continue;
        };
        let Some(def_i) = index_of(nations, &war.defender) else {
            continue;
        };
        if war.is_capitulated() {
            if !war.winner.is_empty() && war.winner != player && !war.loser.is_empty() {
                let detail = apply_treaty_to_nations(
                    nations,
                    intel,
                    &mut wars.aftermath,
                    &war.winner,
                    &war.loser,
                    TreatyTerm::Occupation,
                    crate::peace::winner_started(&war),
                );
                let loser_name = nation_name(nations, &war.loser);
                news.push(NewsDraft {
                    day,
                    category: "war",
                    severity: "critical",
                    title: format!("Capitolazione: {loser_name}"),
                    body: detail,
                    nation_iso: war.loser.clone(),
                });
                continue;
            }
            war.capitulated_day.get_or_insert(day);
            if war.winner.is_empty()
                || war.loser.is_empty()
                || treaty_days_left(&war, player_government, day) > 0
            {
                next.push(war);
                continue;
            }
            // Nobody signed in time: the war closes anyway.
            let (term, reason) = if player_government {
                (
                    TreatyTerm::StatusQuo,
                    "Il termine per dettare le condizioni è scaduto.",
                )
            } else {
                (
                    TreatyTerm::Reparations,
                    "Firma il governo in carica, senza il tuo partito.",
                )
            };
            let detail = apply_treaty_to_nations(
                nations,
                intel,
                &mut wars.aftermath,
                &war.winner,
                &war.loser,
                term,
                crate::peace::winner_started(&war),
            );
            let detail = format!("{reason} {detail}");
            wars.aftermath.recap = Some(crate::peace::recap(
                &war,
                nations,
                player,
                day,
                detail.clone(),
            ));
            news.push(NewsDraft {
                day,
                category: "war",
                severity: "warning",
                title: format!(
                    "Trattato firmato: {} e {}",
                    nation_name(nations, &war.winner),
                    nation_name(nations, &war.loser)
                ),
                body: detail,
                nation_iso: war.loser,
            });
            continue;
        }
        deploy_ai(&mut war, &nations[atk_i], &nations[def_i], player);
        let (atk, def) = front_powers(
            &war,
            &nations[atk_i],
            &nations[def_i],
            nations,
            &snapshot,
            intel,
        );
        let delta = front_shift(
            &war,
            &nations[atk_i],
            &nations[def_i],
            atk.total,
            def.total,
            day,
        );
        let mine = [(&war.attacker, atk_i), (&war.defender, def_i)]
            .into_iter()
            .find(|(iso, _)| *iso == player)
            .map(|(_, index)| index);
        let opening = mine.map(|index| {
            let nation = &nations[index];
            war.log.opening_approval.get_or_insert(nation.approval_pct);
            (nation.treasury_b, nation.forces.total())
        });
        let prev_progress = war.attacker_progress;
        war.attacker_progress = round2(clamp(war.attacker_progress + delta, -100.0, 100.0));
        // Emit structured milestone news whenever a front crosses ±20/40/60/80% (#186).
        let prev_band = (prev_progress / 20.0).trunc() as i32;
        let next_band = (war.attacker_progress / 20.0).trunc() as i32;
        if next_band != prev_band && next_band != 0 && next_band.abs() <= 4 {
            let atk_name = nation_name(nations, &war.attacker);
            let def_name = nation_name(nations, &war.defender);
            let pct = (next_band.abs() * 20) as f64;
            let (leader_name, leader_iso) = if next_band > 0 {
                (atk_name.as_str(), war.attacker.clone())
            } else {
                (def_name.as_str(), war.defender.clone())
            };
            news.push(NewsDraft {
                day,
                category: "war",
                severity: if next_band.abs() >= 3 {
                    "warning"
                } else {
                    "info"
                },
                title: format!("Fronte {atk_name}–{def_name}: {leader_name} supera il {pct:.0}%"),
                body: format!(
                    "L’avanzata raggiunge {:+.0}% sul fronte.",
                    war.attacker_progress
                ),
                nation_iso: leader_iso,
            });
        }
        war.intensity = round2(clamp(war.intensity * 0.999 + 0.05, 25.0, 100.0));
        let effects = order_effects(war.attacker_directive, war.attacker_priority, true);
        pay_order(&mut nations[atk_i], effects, war.attacker_commit);
        let effects = order_effects(war.defender_directive, war.defender_priority, false);
        pay_order(&mut nations[def_i], effects, war.defender_commit);
        if let (Some(index), Some((cash, forces))) = (mine, opening) {
            let nation = &nations[index];
            war.log.cost_b += cash - nation.treasury_b
                + nation.gdp_b / 12.0 * crate::economy::WAR_MONTHLY_GDP_SHARE / 30.0;
            war.log.forces_lost += forces - nation.forces.total();
            war.log.track.push(war.attacker_progress);
            if war.log.track.len() > TRACK_DAYS {
                war.log.track.remove(0);
            }
        }

        let Some((winner, loser)) = capitulation(&war, &nations[atk_i], &nations[def_i]) else {
            next.push(war);
            continue;
        };
        let involves_player = war.attacker == player || war.defender == player;
        if involves_player && winner == player {
            let loser_name = nation_name(nations, &loser);
            let winner_name = nation_name(nations, &winner);
            let loser_iso = loser.clone();
            war.capitulated = true;
            war.phase = WarPhase::Capitulated;
            war.capitulated_day = Some(day);
            war.log.prompt = player_government;
            war.winner = winner;
            war.loser = loser;
            next.push(war);
            news.push(NewsDraft {
                day,
                category: "war",
                severity: "critical",
                title: format!("{loser_name} capitola davanti a {winner_name}"),
                body: if player_government {
                    format!("Il fronte è crollato. Dalla sezione Guerra puoi dettare il trattato entro {TREATY_DEADLINE_DAYS} giorni, poi scatta un armistizio senza cessioni.")
                } else {
                    format!("Il fronte è crollato. Il governo in carica firma il trattato entro {TREATY_INCUMBENT_DAYS} giorni.")
                },
                nation_iso: loser_iso,
            });
            continue;
        }
        let mutual = nations[atk_i].war_exhaustion > 88.0 && nations[def_i].war_exhaustion > 88.0;
        let term = if mutual && war.attacker_progress.abs() < 55.0 {
            TreatyTerm::StatusQuo
        } else {
            TreatyTerm::Occupation
        };
        let detail = apply_treaty_to_nations(
            nations,
            intel,
            &mut wars.aftermath,
            &winner,
            &loser,
            term,
            war.attacker == winner,
        );
        // A lost war has its own window.
        if involves_player && term == TreatyTerm::StatusQuo {
            wars.aftermath.recap = Some(crate::peace::recap(
                &war,
                nations,
                player,
                day,
                detail.clone(),
            ));
        }
        let winner_name = nation_name(nations, &winner);
        let loser_name = nation_name(nations, &loser);
        news.push(NewsDraft {
            day,
            category: "war",
            severity: "warning",
            title: if term == TreatyTerm::StatusQuo {
                format!(
                    "Armistizio tra {} e {}",
                    nation_name(nations, &war.attacker),
                    nation_name(nations, &war.defender)
                )
            } else {
                format!("{loser_name} cede il fronte a {winner_name}")
            },
            body: detail,
            nation_iso: loser,
        });
    }
    wars.fronts = next;
    if crate::peace::is_first_of_month(day) {
        news.extend(crate::peace::settle_month(
            wars, nations, intel, player, day,
        ));
    }
    crate::peace::refresh_flows(wars, nations, player);
    news
}

fn nation_ref<'a, N: Borrow<NationEconomy>>(
    nations: &'a [N],
    iso: &str,
) -> Option<&'a NationEconomy> {
    nations
        .iter()
        .map(Borrow::borrow)
        .find(|nation: &&NationEconomy| nation.iso_num == iso)
}

fn index_of(nations: &[NationEconomy], iso: &str) -> Option<usize> {
    nations.iter().position(|nation| nation.iso_num == iso)
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.max(min).min(max)
}

fn js_round(value: f64) -> f64 {
    (value + 0.5).floor()
}

fn round2(value: f64) -> f64 {
    js_round(value * 100.0) / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    fn sample_nations() -> Vec<NationEconomy> {
        world_isos()
            .map(|iso| economy_for(iso).expect(iso))
            .collect()
    }

    fn find<'a>(nations: &'a [NationEconomy], iso: &str) -> &'a NationEconomy {
        nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    fn front(attacker: &str, defender: &str, day: i32) -> WarFront {
        WarFront {
            attacker: attacker.into(),
            defender: defender.into(),
            start_day: day,
            intensity: 65.0,
            attacker_progress: 0.0,
            attacker_commit: default_commit(),
            defender_commit: default_commit(),
            attacker_directive: CampaignDirective::Limited,
            defender_directive: CampaignDirective::Limited,
            attacker_priority: ReinforcementPriority::Auto,
            defender_priority: ReinforcementPriority::Auto,
            phase: WarPhase::Fighting,
            capitulated: false,
            winner: String::new(),
            loser: String::new(),
            allies: Vec::new(),
            capitulated_day: None,
            log: Default::default(),
        }
    }

    fn wars_with(fronts: Vec<WarFront>) -> ActiveWars {
        ActiveWars::with_fronts(fronts)
    }

    #[test]
    fn annexation_leaves_no_tie_to_the_vanished_state() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let mut wars = wars_with(vec![
            {
                let mut war = front("380", "040", 0);
                war.capitulated = true;
                war.phase = WarPhase::Capitulated;
                war.winner = "380".into();
                war.loser = "040".into();
                war
            },
            front("040", "348", 0),
        ]);
        for nation in &mut nations {
            match nation.iso_num.as_str() {
                "380" => {
                    nation.war_count = 1.0;
                    nation.treasury_b = 2499.0;
                    nation.add_trade_partner("040");
                }
                "040" => {
                    nation.war_count = 2.0;
                    nation.treasury_b = 80.0;
                }
                "348" => nation.war_count = 1.0,
                // Slovakia was occupied by Austria.
                "703" => {
                    nation.controller_iso = "040".into();
                    nation.occupied = true;
                    nation.occupation = Some(OccupationKind::Occupied);
                }
                _ => {}
            }
        }
        let endowment_before = find(&nations, "380").endowment;
        let austria_before = find(&nations, "040").endowment;
        settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            true,
            0,
            TreatyTerm::Annexation,
            42,
        )
        .expect("treaty signed");
        integrate(&mut wars, &mut nations, &mut intel);

        assert!(wars.fronts.is_empty());
        assert_eq!(find(&nations, "348").war_count, 0.0, "third party at peace");
        assert_eq!(find(&nations, "380").war_count, 0.0);
        assert_eq!(find(&nations, "703").controller_iso, "380");
        assert!(nations.iter().all(|nation| !nation.trades_with("040")
            && !nation
                .energy_partner_isos()
                .iter()
                .any(|iso| iso.as_str() == "040")));
        let italy = find(&nations, "380");
        let (_, cap) = crate::economy::treasury_bounds_for_gdp(italy.gdp_b);
        assert_eq!(italy.treasury_b, cap);
        for i in 0..italy.endowment.len() {
            // Two square-root scales overlap by at most sqrt(2).
            let ceiling = endowment_before[i].max(austria_before[i]) * 2f64.sqrt() + 0.01;
            assert!(
                italy.endowment[i] <= ceiling,
                "sector {i}: {} > {ceiling}",
                italy.endowment[i]
            );
        }
    }

    #[test]
    fn labels_and_default_commit_match_typescript() {
        assert_eq!(WAR_DECLARE_COST, 25.0);
        assert_eq!(PEACE_COST, 10.0);
        assert_eq!(CampaignDirective::Hold.label(), "Tenere");
        assert_eq!(CampaignDirective::Limited.label(), "Pressione limitata");
        assert_eq!(CampaignDirective::Offensive.label(), "Offensiva");
        assert_eq!(ReinforcementPriority::Auto.label(), "Auto");
        assert_eq!(ReinforcementPriority::High.label(), "Alta");
        assert_eq!(ReinforcementPriority::Medium.label(), "Media");
        assert_eq!(ReinforcementPriority::Low.label(), "Bassa");
        assert_eq!(TreatyTerm::StatusQuo.label(), "Status quo");
        assert_eq!(TreatyTerm::Reparations.label(), "Riparazioni");
        assert_eq!(TreatyTerm::Occupation.label(), "Occupazione");
        assert_eq!(TreatyTerm::Annexation.label(), "Annessione");
        assert_eq!(
            default_commit(),
            ForceCommit {
                land: 54.0,
                air: 41.0,
                sea: 27.0
            }
        );
        assert_eq!(priority_weight(ReinforcementPriority::High), 3.0);
        assert_eq!(priority_weight(ReinforcementPriority::Auto), 2.0);
        assert_eq!(priority_weight(ReinforcementPriority::Low), 1.0);
        assert_eq!(single_front_effort(ReinforcementPriority::High), 100.0);
        assert_eq!(single_front_effort(ReinforcementPriority::Medium), 70.0);
        assert_eq!(single_front_effort(ReinforcementPriority::Low), 40.0);
        assert_eq!(single_front_effort(ReinforcementPriority::Auto), 75.0);
    }

    #[test]
    fn directive_recomputes_player_commit_and_gates_requests() {
        let mut wars = wars_with(vec![front("380", "040", 0)]);
        let held = set_directive(&mut wars, "380", true, 0, CampaignDirective::Hold)
            .expect("hold accepted");
        // Single front, Auto priority = effort 75; staffCommit(hold, 75).
        assert_eq!(
            wars.fronts[0].attacker_commit,
            ForceCommit {
                land: 29.0,
                air: 32.0,
                sea: 21.0
            }
        );
        assert!(held.contains("Tenere"));
        let pushed = set_directive(&mut wars, "380", true, 0, CampaignDirective::Offensive)
            .expect("offensive accepted");
        assert_eq!(
            wars.fronts[0].attacker_commit,
            ForceCommit {
                land: 75.0,
                air: 66.0,
                sea: 44.0
            }
        );
        assert!(pushed.contains("Offensiva"));
        assert_eq!(
            wars.fronts[0].attacker_directive,
            CampaignDirective::Offensive
        );
        let high = set_priority(&mut wars, "380", true, 0, ReinforcementPriority::High)
            .expect("priority accepted");
        assert_eq!(
            wars.fronts[0].attacker_commit,
            ForceCommit {
                land: 100.0,
                air: 88.0,
                sea: 58.0
            }
        );
        assert!(high.contains("Alta"));

        let err = set_directive(&mut wars, "380", false, 0, CampaignDirective::Hold)
            .expect_err("opposition blocked");
        assert_eq!(
            err,
            "Sei all’opposizione: solo il Governo dirige la campagna."
        );
        let err = set_directive(&mut wars, "380", true, 7, CampaignDirective::Hold)
            .expect_err("missing front");
        assert_eq!(err, "Questo fronte non accetta più ordini.");
        let message =
            set_priority(&mut wars, "380", true, 0, ReinforcementPriority::Low).expect("own ok");
        assert!(message.contains("Bassa"));
        wars.fronts[0].capitulated = true;
        wars.fronts[0].phase = WarPhase::Capitulated;
        let err = set_directive(&mut wars, "380", true, 0, CampaignDirective::Hold)
            .expect_err("capitulated blocked");
        assert_eq!(err, "Questo fronte non accetta più ordini.");
    }

    #[test]
    fn priority_splits_multiple_fronts_and_caps_total_share() {
        let mut wars = wars_with(vec![front("380", "040", 0), front("380", "250", 0)]);
        set_priority(&mut wars, "380", true, 0, ReinforcementPriority::High).expect("high");
        set_priority(&mut wars, "380", true, 1, ReinforcementPriority::Low).expect("low");
        let austria = wars.fronts[0].attacker_commit;
        let france = wars.fronts[1].attacker_commit;
        assert!(austria.land > france.land);
        assert!(austria.land + france.land <= 100.0);
        // Efforts are 75 and 25 for weights 3:1.
        assert_eq!(austria.land, 54.0);
        assert_eq!(france.land, 18.0);
        let err = set_directive(&mut wars, "643", true, 0, CampaignDirective::Offensive)
            .expect_err("foreign front");
        assert_eq!(err, "Puoi dirigere solo i tuoi fronti.");
    }

    #[test]
    fn single_front_priority_efforts_match_web() {
        for (priority, expected) in [
            (
                ReinforcementPriority::Auto,
                ForceCommit {
                    land: 54.0,
                    air: 41.0,
                    sea: 27.0,
                },
            ),
            (
                ReinforcementPriority::Medium,
                ForceCommit {
                    land: 50.0,
                    air: 39.0,
                    sea: 25.0,
                },
            ),
            (
                ReinforcementPriority::Low,
                ForceCommit {
                    land: 29.0,
                    air: 22.0,
                    sea: 14.0,
                },
            ),
        ] {
            let mut wars = wars_with(vec![front("380", "040", 0)]);
            set_priority(&mut wars, "380", true, 0, priority).expect("priority");
            assert_eq!(wars.fronts[0].attacker_commit, expected);
        }
    }

    /// Lives through every month of an integration.
    fn integrate(wars: &mut ActiveWars, nations: &mut [NationEconomy], intel: &mut IntelState) {
        for _ in 0..wars.aftermath.held[0].months_left {
            crate::peace::settle_month(wars, nations, intel, "380", 31);
        }
    }

    #[test]
    fn treaty_annexation_transfers_control_and_ends_hostilities() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let mut wars = wars_with(vec![{
            let mut war = front("380", "040", 0);
            war.attacker_progress = 100.0;
            war.capitulated = true;
            war.phase = WarPhase::Capitulated;
            war.winner = "380".into();
            war.loser = "040".into();
            war
        }]);
        let war_exhaustion = find(&nations, "040").war_exhaustion;
        let stability = find(&nations, "040").stability_pct;
        let it_gdp_before = find(&nations, "380").gdp_b;
        let it_pop_before = find(&nations, "380").population_m;
        let it_plants_before = find(&nations, "380").plant_count();
        let at_gdp_before = find(&nations, "040").gdp_b;
        let at_pop_before = find(&nations, "040").population_m;
        let at_plants_before = find(&nations, "040").plant_count();
        let news = settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            true,
            0,
            TreatyTerm::Annexation,
            42,
        )
        .expect("treaty signed");
        integrate(&mut wars, &mut nations, &mut intel);
        let italy = find(&nations, "380");
        assert!(
            (italy.gdp_b - (it_gdp_before + at_gdp_before)).abs() < 0.05,
            "Italy must absorb Austria's GDP: before={it_gdp_before}, at={at_gdp_before}, after={}",
            italy.gdp_b
        );
        assert!(
            (italy.population_m - (it_pop_before + at_pop_before)).abs() < 0.05,
            "Italy must absorb Austria's population"
        );
        assert_eq!(
            italy.plant_count(),
            it_plants_before + at_plants_before,
            "Italy must absorb all of Austria's power plants"
        );
        let austria = find(&nations, "040");
        assert_eq!(austria.controller_iso, "380");
        assert_eq!(austria.occupation, Some(OccupationKind::Annexed));
        assert!(austria.is_annexed());
        assert!(austria.occupied);
        assert_eq!(austria.gdp_b, 0.0);
        assert_eq!(austria.population_m, 0.0);
        assert_eq!(austria.plant_count(), 0);
        assert!(
            austria.politicians.is_empty() && austria.parties.is_empty(),
            "Annexed state must have no sovereign government/politicians left"
        );
        let expected_stability = round2(clamp(
            round2(clamp(stability - 8.0, 0.0, 100.0)) + 2.0,
            0.0,
            100.0,
        ));
        assert_eq!(austria.stability_pct, expected_stability);
        assert_eq!(
            austria.war_exhaustion,
            round2((war_exhaustion - 20.0).max(0.0))
        );
        assert_eq!(intel.relation("380", "040"), -35.0);
        assert_eq!(intel.relation("040", "380"), -35.0);
        assert!(wars.fronts.is_empty());
        assert_eq!(news.day, 42);
        assert_eq!(news.category, "war");
        assert_eq!(news.severity, "warning");
        assert!(news.title.starts_with("Trattato firmato:"));
        assert!(news.body.contains("territorio di"));
        assert_eq!(news.nation_iso, "040");
    }

    #[test]
    fn treaty_gates_and_terms_follow_web() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let mut wars = wars_with(vec![front("380", "040", 0)]);
        let err = settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            false,
            0,
            TreatyTerm::StatusQuo,
            1,
        )
        .expect_err("opposition");
        assert_eq!(
            err,
            "Sei all’opposizione: solo il Governo firma i trattati."
        );
        let err = settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            true,
            0,
            TreatyTerm::StatusQuo,
            1,
        )
        .expect_err("fighting");
        assert_eq!(err, "Il trattato si firma solo dopo la capitolazione.");
        wars.fronts[0].capitulated = true;
        wars.fronts[0].phase = WarPhase::Capitulated;
        wars.fronts[0].winner = "040".into();
        wars.fronts[0].loser = "380".into();
        let err = settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            true,
            0,
            TreatyTerm::StatusQuo,
            1,
        )
        .expect_err("not winner");
        assert_eq!(err, "Solo il vincitore detta i termini del trattato.");

        // Reparations follow the economy of the loser, not its cash.
        for cash in [100.0, -5.0] {
            let mut nations = sample_nations();
            let mut intel = IntelState::default();
            let mut aftermath = Aftermath::default();
            let loser = nations.iter_mut().find(|n| n.iso_num == "040").unwrap();
            loser.gdp_b = 1000.0;
            loser.treasury_b = cash;
            let detail = apply_treaty_to_nations(
                &mut nations,
                &mut intel,
                &mut aftermath,
                "380",
                "040",
                TreatyTerm::Reparations,
                true,
            );
            assert!(
                detail.starts_with("Austria paga riparazioni a Italia"),
                "{detail}"
            );
            assert_eq!(aftermath.reparations[0].monthly_b, 2.5);
            assert_eq!(find(&nations, "040").treasury_b, cash);
            assert!(find(&nations, "040").controller_iso.is_empty());
            assert_eq!(intel.relation("380", "040"), -35.0);
        }

        // Status quo leaves territory unchanged.
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let before = find(&nations, "040").controller_iso.clone();
        apply_treaty_to_nations(
            &mut nations,
            &mut intel,
            &mut Aftermath::default(),
            "380",
            "040",
            TreatyTerm::StatusQuo,
            true,
        );
        assert_eq!(find(&nations, "040").controller_iso, before);
        assert!(!find(&nations, "040").occupied);
        assert_eq!(intel.relation("040", "380"), -35.0);
    }

    #[test]
    fn treaty_occupation_sets_occupied_kind() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let detail = apply_treaty_to_nations(
            &mut nations,
            &mut intel,
            &mut Aftermath::default(),
            "380",
            "040",
            TreatyTerm::Occupation,
            true,
        );
        assert_eq!(detail, "Italia occupa Austria.");
        let austria = find(&nations, "040");
        assert_eq!(austria.controller_iso, "380");
        assert_eq!(austria.occupation, Some(OccupationKind::Occupied));
        assert_eq!(austria.occupation_kind(), Some(OccupationKind::Occupied));
        assert!(austria.occupied);
        assert!(!austria.is_annexed());
    }

    #[test]
    fn war_front_factor_and_ally_defense_bonus_are_dynamic() {
        let nations = sample_nations();
        let italy = find(&nations, "380");
        let france = find(&nations, "250");
        let australia = find(&nations, "036");
        assert!(war_front_factor(italy, france) > war_front_factor(italy, australia));
        assert!(capital_distance_km(italy, france) > 0.0);

        let mut base = economy_for("380").expect("italy");
        base.iso_num = "AAA".into();
        base.alliances = vec!["TEST".into()];
        base.war_exhaustion = 0.0;
        let mut other = economy_for("250").expect("france");
        other.iso_num = "BBB".into();
        other.alliances = vec!["TEST".into()];
        let mut third = other.clone();
        third.iso_num = "CCC".into();
        let mut enemy = other.clone();
        enemy.iso_num = "DDD".into();
        enemy.alliances.clear();
        let nations = vec![base.clone(), other, third, enemy];
        let mut intel = IntelState::default();
        let wars = wars_with(vec![]);
        intel.set_relation_pair("AAA", "BBB", 50.0);
        intel.set_relation_pair("AAA", "CCC", 40.0);
        let bonus = ally_defense_bonus(&nations[0], &nations, &wars, &intel);
        assert!((bonus - 0.06).abs() < 1e-9);
        // Below threshold and without shared alliance do not count.
        intel.set_relation_pair("AAA", "BBB", 39.0);
        assert!((ally_defense_bonus(&nations[0], &nations, &wars, &intel) - 0.03).abs() < 1e-9);
        // At war with an ally excludes it.
        let wars = wars_with(vec![front("AAA", "BBB", 0)]);
        intel.set_relation_pair("AAA", "BBB", 50.0);
        assert!((ally_defense_bonus(&nations[0], &nations, &wars, &intel) - 0.03).abs() < 1e-9);
        // Cap at 0.18 with six qualifying allies.
        let mut many = vec![base];
        for index in 0..7 {
            let mut ally = nations[1].clone();
            ally.iso_num = format!("A{index}");
            ally.alliances = vec!["TEST".into()];
            intel.set_relation_pair("AAA", &ally.iso_num, 60.0);
            many.push(ally);
        }
        assert_eq!(ally_defense_bonus(&many[0], &many, &wars, &intel), 0.18);
    }

    #[test]
    fn side_power_and_front_brief_match_typescript_rules() {
        let mut nations = sample_nations();
        let italy = find(&nations, "380").clone();
        let austria = find(&nations, "040").clone();
        let commit = ForceCommit {
            land: 70.0,
            air: 50.0,
            sea: 30.0,
        };
        let mut strong_italy = italy.clone();
        strong_italy.infrastructure_quality = 88.0;
        strong_italy.energy_reserve_ratio = 1.1;
        let mut strong_austria = austria.clone();
        strong_austria.infrastructure_quality = 80.0;
        let strong = side_combat_power(&strong_italy, &strong_austria, commit, true);
        let mut weak_land_italy = strong_italy.clone();
        weak_land_italy.infrastructure_quality = 36.0;
        let mut weak_austria = strong_austria.clone();
        weak_austria.infrastructure_quality = 34.0;
        let weak_land = side_combat_power(&weak_land_italy, &weak_austria, commit, true);
        assert!(land_mobility(36.0) < land_mobility(88.0));
        assert!(weak_land.land < strong.land);
        let mut weak_fuel_italy = strong_italy.clone();
        weak_fuel_italy.energy_reserve_ratio = 0.55;
        let weak_fuel = side_combat_power(&weak_fuel_italy, &strong_austria, commit, true);
        assert!(fuel_readiness(&weak_fuel_italy) < fuel_readiness(&strong_italy));
        assert!(weak_fuel.air < strong.air);
        assert!(weak_fuel.sea < strong.sea);

        let mut wars = wars_with(vec![front("380", "040", 0)]);
        nations
            .iter_mut()
            .find(|n| n.iso_num == "380")
            .unwrap()
            .energy_reserve_ratio = 1.1;
        let intel = IntelState::default();
        let base_brief = front_brief(&wars.fronts[0], &nations, &wars, &intel, "380", 0).unwrap();
        let player = nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
        player.energy_reserve_ratio = 0.5;
        let strained = front_brief(&wars.fronts[0], &nations, &wars, &intel, "380", 0).unwrap();
        assert!(strained.supply < base_brief.supply);
        assert!(strained
            .causes
            .iter()
            .any(|cause| cause.contains("petrolio")));
        assert_eq!(
            base_brief.control,
            js_round(clamp((0.0 + 100.0) / 2.0, 0.0, 100.0))
        );
        wars.fronts[0].attacker_progress = 100.0;
        let advanced = front_brief(&wars.fronts[0], &nations, &wars, &intel, "380", 0).unwrap();
        assert_eq!(advanced.control, 100.0);
        assert_eq!(front_label(55.0), "Stai avanzando");
        assert_eq!(front_label(-55.0), "Il fronte arretra");
        assert_eq!(front_label(3.5), "Leggero vantaggio");
        assert_eq!(front_label(-3.5), "Leggero svantaggio");
        assert_eq!(front_label(0.0), "Fronte fermo");
    }

    #[test]
    fn front_brief_reports_infrastructure_distance_and_power_causes() {
        let nations = sample_nations();
        let wars = wars_with(vec![front("380", "036", 0)]);
        let intel = IntelState::default();
        let mut harsh = nations.clone();
        let italy = harsh.iter_mut().find(|n| n.iso_num == "380").unwrap();
        italy.infrastructure_quality = 20.0;
        italy.energy_reserve_ratio = 0.4;
        let australia = harsh.iter_mut().find(|n| n.iso_num == "036").unwrap();
        australia.infrastructure_quality = 20.0;
        australia.military_strength = 100.0;
        let brief = front_brief(&wars.fronts[0], &harsh, &wars, &intel, "380", 0).unwrap();
        assert!(brief
            .causes
            .iter()
            .any(|cause| cause == "Le infrastrutture rallentano i mezzi di terra."));
        assert!(brief
            .causes
            .iter()
            .any(|cause| cause.starts_with("Il teatro nemico ha strade scarse")));
        assert!(brief
            .causes
            .iter()
            .any(|cause| cause == "La distanza tra le capitali allunga il fronte."));
        assert!(brief
            .causes
            .iter()
            .any(|cause| cause == "La potenza schierata è sotto quella avversaria."));
        assert!(!brief
            .causes
            .iter()
            .any(|cause| cause == "La potenza schierata regge il confronto."));
        let mut war = front("380", "040", 0);
        war.attacker_progress = -30.0;
        let wars = wars_with(vec![war]);
        let brief = front_brief(&wars.fronts[0], &nations, &wars, &intel, "380", 0).unwrap();
        assert!(brief
            .causes
            .iter()
            .any(|cause| cause.contains("Il fronte arretra")));
    }

    #[test]
    fn ceasefire_refusal_explains_what_is_missing() {
        let mut nations = sample_nations();
        let wars = wars_with(vec![front("380", "040", 0)]);
        assert!(ceasefire_refusal(&wars, &nations, "380", "250", 0).is_none());
        let mut war = front("380", "040", 0);
        war.attacker_progress = -40.0;
        let wars = wars_with(vec![war.clone()]);
        nations
            .iter_mut()
            .find(|n| n.iso_num == "040")
            .unwrap()
            .war_exhaustion = 12.0;
        let refusal = ceasefire_refusal(&wars, &nations, "380", "040", 60).expect("refused");
        assert!(refusal.contains("Austria rifiuta la pace"));
        assert!(refusal.contains("(ora -40)"));
        assert!(refusal.contains("(ora 12%)"));
        nations
            .iter_mut()
            .find(|n| n.iso_num == "040")
            .unwrap()
            .war_exhaustion = 80.0;
        assert!(ceasefire_refusal(&wars, &nations, "380", "040", 60).is_none());
        war.capitulated = true;
        let wars = wars_with(vec![war]);
        assert_eq!(
            ceasefire_refusal(&wars, &nations, "380", "040", 60).unwrap(),
            "La guerra è già decisa: il trattato si firma dalla sezione Guerra."
        );
    }

    #[test]
    fn advance_wars_capitulates_player_win_until_treaty() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let italy = nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
        italy.military_strength = 95.0;
        italy.forces = default_forces(95.0, 1.0);
        let mut war = front("380", "040", 0);
        war.attacker_progress = 99.6;
        war.attacker_directive = CampaignDirective::Offensive;
        war.attacker_priority = ReinforcementPriority::High;
        let mut wars = wars_with(vec![war]);
        let news = advance_wars("380", &mut wars, &mut nations, &mut intel, true, 5);
        assert_eq!(wars.fronts.len(), 1);
        let war = &wars.fronts[0];
        assert_eq!(war.phase, WarPhase::Capitulated);
        assert!(war.capitulated);
        assert_eq!(war.winner, "380");
        assert_eq!(war.loser, "040");
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].severity, "critical");
        assert_eq!(news[0].category, "war");
        assert!(news[0].title.contains("capitola davanti a"));
        // Treaty is available next.
        let treaty = settle_war_treaty(
            &mut wars,
            &mut nations,
            &mut intel,
            &mut DiplomacyState::default(),
            "380",
            true,
            0,
            TreatyTerm::Occupation,
            6,
        )
        .expect("treaty after capitulation");
        assert_eq!(treaty.severity, "warning");
        assert!(wars.fronts.is_empty());
    }

    #[test]
    fn advance_wars_auto_occupies_when_player_loses() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let italy = nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
        italy.war_exhaustion = 90.0;
        italy.stability_pct = 60.0;
        let mut war = front("040", "380", 0);
        war.attacker_progress = 99.6;
        let mut wars = wars_with(vec![war]);
        let news = advance_wars("380", &mut wars, &mut nations, &mut intel, true, 7);
        assert!(wars.fronts.is_empty());
        let italy = find(&nations, "380");
        assert_eq!(italy.controller_iso, "040");
        assert_eq!(italy.occupation, Some(OccupationKind::Occupied));
        assert!(italy.occupied);
        assert_eq!(intel.relation("380", "040"), -35.0);
        assert_eq!(intel.relation("040", "380"), -35.0);
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].severity, "warning");
        assert!(news[0].title.contains("cede il fronte"));
        assert_eq!(news[0].nation_iso, "380");
    }

    #[test]
    fn advance_wars_ai_mutual_exhaustion_is_status_quo_armistice() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let russia = nations.iter_mut().find(|n| n.iso_num == "643").unwrap();
        russia.war_exhaustion = 95.0;
        let ukraine = nations.iter_mut().find(|n| n.iso_num == "804").unwrap();
        ukraine.war_exhaustion = 95.0;
        let mut war = front("643", "804", -1407);
        war.attacker_progress = 10.0;
        // Neither is the default player (380), so this is AI-AI.
        let mut wars = wars_with(vec![war]);
        let news = advance_wars("380", &mut wars, &mut nations, &mut intel, true, 9);
        assert!(wars.fronts.is_empty());
        let ukraine = find(&nations, "804");
        assert!(ukraine.controller_iso.is_empty());
        assert!(!ukraine.occupied);
        assert_eq!(news.len(), 1);
        assert_eq!(news[0].severity, "warning");
        assert!(news[0].title.starts_with("Armistizio tra"));
        assert!(news[0].body.contains("senza cessioni"));
    }

    #[test]
    fn saved_orders_recompute_staff_commit_on_load_and_day_tick() {
        let mut nations = sample_nations();
        let mut intel = IntelState::default();
        let mut war = front("380", "040", 0);
        war.attacker_directive = CampaignDirective::Offensive;
        war.attacker_priority = ReinforcementPriority::High;
        war.attacker_commit = default_commit();
        let mut wars = wars_with(vec![war]);
        let expected = ForceCommit {
            land: 100.0,
            air: 88.0,
            sea: 58.0,
        };
        // Save-load path recomputes the player's staff deployment from orders.
        allocate_player_fronts(&mut wars, "380");
        assert_eq!(wars.fronts[0].attacker_commit, expected);
        // A stale commit from an old save gets refreshed at the next day tick too.
        wars.fronts[0].attacker_commit = default_commit();
        let _ = advance_wars("380", &mut wars, &mut nations, &mut intel, true, 1);
        assert_eq!(wars.fronts[0].attacker_commit, expected);
    }

    #[test]
    fn front_brief_enemy_power_uses_dynamic_ally_bonus() {
        let nations = sample_nations();
        let wars = wars_with(vec![front("380", "040", 0)]);
        let dynamic = IntelState::default();
        let baseline = front_brief(&wars.fronts[0], &nations, &wars, &dynamic, "380", 0).unwrap();
        let mut isolated_intel = IntelState::default();
        for nation in &nations {
            if nation.iso_num != "040" {
                isolated_intel.set_relation_pair("040", &nation.iso_num, 0.0);
            }
        }
        let isolated =
            front_brief(&wars.fronts[0], &nations, &wars, &isolated_intel, "380", 0).unwrap();
        assert!(baseline.enemy_power > isolated.enemy_power);
    }

    #[test]
    fn old_save_defaults_new_war_fields_and_keeps_occupied_flag() {
        let mut value = serde_json::to_value(front("380", "040", 5)).expect("front json");
        let object = value.as_object_mut().expect("object");
        for key in [
            "start_day",
            "attacker_directive",
            "defender_directive",
            "attacker_priority",
            "defender_priority",
            "phase",
        ] {
            object.remove(key).expect("new field present");
        }
        let old: WarFront = serde_json::from_value(value).expect("old front decodes");
        assert_eq!(old.start_day, 0);
        assert_eq!(old.attacker_directive, CampaignDirective::Limited);
        assert_eq!(old.defender_directive, CampaignDirective::Limited);
        assert_eq!(old.attacker_priority, ReinforcementPriority::Auto);
        assert_eq!(old.defender_priority, ReinforcementPriority::Auto);
        assert_eq!(old.phase, WarPhase::Fighting);
        assert!(!old.is_capitulated());

        let mut old_capitulation = serde_json::to_value(front("380", "040", 5)).expect("front");
        let object = old_capitulation.as_object_mut().unwrap();
        object.remove("phase").unwrap();
        object.remove("start_day").unwrap();
        object.insert("capitulated".into(), serde_json::Value::Bool(true));
        let old: WarFront = serde_json::from_value(old_capitulation).expect("old capitulated");
        assert_eq!(old.phase, WarPhase::Fighting);
        assert!(old.is_capitulated());
        assert_eq!(ensure_war_record(old).phase, WarPhase::Capitulated);

        let mut economy = economy_for("804").expect("ukraine");
        economy.controller_iso = "643".into();
        economy.occupied = true;
        let mut value = serde_json::to_value(&economy).expect("economy json");
        value.as_object_mut().unwrap().remove("occupation");
        let old: NationEconomy = serde_json::from_value(value).expect("old economy");
        assert_eq!(old.occupation, None);
        assert_eq!(old.occupation_kind(), Some(OccupationKind::Occupied));
        assert!(old.occupied);
        assert!(!old.is_annexed());
    }

    #[test]
    fn defense_posture_and_priority_require_government_and_shift_profile() {
        let mut nations = sample_nations();
        let italy_before = find(&nations, "380").clone();
        let profile_before = defense_profile(&italy_before);
        assert!(
            set_defense_posture(&mut nations, "380", false, DefensePosture::Readiness, 0).is_err()
        );
        assert!(set_defense_priority(&mut nations, "380", false, DefensePriority::Air).is_err());
        assert_eq!(
            find(&nations, "380").defense_posture,
            italy_before.defense_posture
        );

        let message =
            set_defense_posture(&mut nations, "380", true, DefensePosture::Readiness, 0).unwrap();
        assert!(message.contains("Prontezza"));
        complete_posture_changes(&mut nations, POSTURE_CHANGE_DAYS);
        let ready_profile = defense_profile(find(&nations, "380"));
        assert!(ready_profile.readiness > profile_before.readiness);
        let message = set_defense_priority(&mut nations, "380", true, DefensePriority::Air)
            .expect("priority set");
        assert!(message.contains("Aria"));
        assert_eq!(find(&nations, "380").defense_priority, DefensePriority::Air);

        let message =
            set_defense_posture(&mut nations, "380", true, DefensePosture::Deterrence, 30)
                .expect("posture reset");
        complete_posture_changes(&mut nations, 60);
        assert!(message.contains("Deterrenza"));
        assert!(defense_profile(find(&nations, "380")).deterrence >= profile_before.deterrence);
    }

    #[test]
    fn aid_targets_list_conflict_nations_and_exclude_enemies() {
        let nations = sample_nations();
        let wars = ActiveWars::default();
        let targets = aid_targets(&wars, &nations, "380");
        assert!(targets
            .iter()
            .any(|target| target.iso_num == "804" && target.role == "Difensore"));
        assert!(targets
            .iter()
            .any(|target| target.iso_num == "643" && target.role == "Aggressore"));
        assert!(targets.iter().all(|target| target.iso_num != "380"));
        let empty = ActiveWars::with_fronts(Vec::new());
        assert!(aid_targets(&empty, &nations, "380").is_empty());
        // A belligerent player cannot send aid to its current enemy.
        let at_war_targets = aid_targets(&wars, &nations, "643");
        assert!(at_war_targets.iter().all(|target| target.iso_num != "804"));
    }

    #[test]
    fn military_and_financial_aid_change_relations_treasury_and_forces() {
        let mut nations = sample_nations();
        let wars = ActiveWars::default();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        intel.set_relation_pair("380", "804", 10.0);
        let italy_before = find(&nations, "380").clone();
        let ukraine_before = find(&nations, "804").clone();
        set_defense_priority(&mut nations, "380", true, DefensePriority::Land).unwrap();

        let report = send_aid(
            &mut nations,
            &wars,
            &mut intel,
            &mut diplomacy,
            "380",
            "804",
            AidKind::Military,
            true,
            0,
        )
        .expect("military aid");
        assert_eq!(report.cost_b, MILITARY_AID_COST_B);
        assert_eq!(report.relation_gain, 7.0);
        assert_eq!(report.forces_gain.land, 3.0);
        assert!(report.news.title.contains("Aiuti militari"));
        assert_eq!(
            find(&nations, "380").treasury_b,
            round2(italy_before.treasury_b - MILITARY_AID_COST_B)
        );
        assert_eq!(
            find(&nations, "804").forces.land,
            round2((ukraine_before.forces.land + 3.0).min(100.0))
        );
        assert_eq!(intel.relation("380", "804"), 17.0);

        let italy_mid = find(&nations, "380").clone();
        let ukraine_mid = find(&nations, "804").clone();
        let report = send_aid(
            &mut nations,
            &wars,
            &mut intel,
            &mut diplomacy,
            "380",
            "804",
            AidKind::Financial,
            true,
            AID_WAIT_DAYS,
        )
        .expect("financial aid");
        assert_eq!(report.cost_b, FINANCIAL_AID_COST_B);
        assert_eq!(report.target_treasury_gain_b, FINANCIAL_AID_COST_B);
        assert!(report.news.title.contains("Aiuti finanziari"));
        assert_eq!(
            find(&nations, "380").treasury_b,
            round2(italy_mid.treasury_b - FINANCIAL_AID_COST_B)
        );
        assert_eq!(
            find(&nations, "804").treasury_b,
            round2(ukraine_mid.treasury_b + FINANCIAL_AID_COST_B)
        );
        assert_eq!(intel.relation("380", "804"), 22.0);

        assert!(send_aid(
            &mut nations,
            &wars,
            &mut intel,
            &mut diplomacy,
            "380",
            "804",
            AidKind::Military,
            false,
            2 * AID_WAIT_DAYS
        )
        .is_err());
        assert!(send_aid(
            &mut nations,
            &wars,
            &mut intel,
            &mut diplomacy,
            "380",
            "250",
            AidKind::Financial,
            true,
            2 * AID_WAIT_DAYS
        )
        .is_err());
        find_mut(&mut nations, "380").treasury_b = 1.0;
        assert!(send_aid(
            &mut nations,
            &wars,
            &mut intel,
            &mut diplomacy,
            "380",
            "804",
            AidKind::Financial,
            true,
            2 * AID_WAIT_DAYS
        )
        .is_err());
    }

    /// Two copies of the same world, the second one changed by `act`, played for
    /// `days` with both daily and monthly recalculations.
    fn twins(
        days: u32,
        act: impl FnOnce(&mut crate::sim::harness::Run),
    ) -> (crate::sim::harness::Run, crate::sim::harness::Run) {
        use crate::{nexus::ScenarioId, sim::harness::Run};
        let mut plain = Run::new("380", ScenarioId::Sandbox2026, 7);
        let mut changed = Run::new("380", ScenarioId::Sandbox2026, 7);
        act(&mut changed);
        plain.advance(days);
        changed.advance(days);
        (plain, changed)
    }

    #[test]
    fn posture_trades_deterrence_for_combat_power_and_lasts() {
        let (plain, ready) = twins(65, |run| {
            set_defense_posture(&mut run.nations, "380", true, DefensePosture::Readiness, 0)
                .unwrap();
        });
        let (base, alert) = (plain.player(), ready.player());
        assert_eq!(alert.defense_posture, DefensePosture::Readiness);
        assert!(defense_profile(alert).readiness > defense_profile(base).readiness);
        let enemy = plain.nation("643");
        let commit = default_commit();
        let ratio = side_combat_power(alert, enemy, commit, false).total
            / side_combat_power(base, enemy, commit, false).total;
        assert!((ratio - 1.08).abs() < 0.01, "{ratio}");
        assert_eq!(deterrent_strength(base), base.military_strength);
        assert_eq!(deterrent_strength(alert), alert.military_strength - 6.0);
    }

    #[test]
    fn a_posture_change_takes_a_month() {
        let mut nations = sample_nations();
        let change = |nations: &mut [NationEconomy], posture, day| {
            set_defense_posture(nations, "380", true, posture, day)
        };
        change(&mut nations, DefensePosture::Readiness, 10).expect("started");
        assert!(complete_posture_changes(&mut nations, 39).is_empty());
        assert_eq!(
            find(&nations, "380").defense_posture,
            DefensePosture::Deterrence
        );
        assert_eq!(complete_posture_changes(&mut nations, 40).len(), 1);
        assert_eq!(
            find(&nations, "380").defense_posture,
            DefensePosture::Readiness
        );
        assert!(complete_posture_changes(&mut nations, 41).is_empty());

        // Calling a change off clears the pending posture.
        change(&mut nations, DefensePosture::Deterrence, 50).expect("started");
        change(&mut nations, DefensePosture::Readiness, 51).expect("called off");
        assert!(find(&nations, "380").pending_posture.is_none());
    }

    /// The example of issue #139: same seed, same war, 120 days, only the
    /// posture differs.
    #[test]
    fn posture_changes_the_course_of_the_same_war() {
        let play = |posture| {
            let mut run =
                crate::sim::harness::Run::new("380", crate::nexus::ScenarioId::Sandbox2026, 7);
            find_mut(&mut run.nations, "380").defense_posture = posture;
            run.wars.fronts.push(front("788", "380", 0));
            // Progress of the attacker, day by day, until the war ends.
            let mut story = Vec::new();
            for _ in 0..120 {
                run.advance(1);
                let front = run.wars.fronts.iter().find(|front| {
                    front.attacker == "788" && front.defender == "380" && !front.capitulated
                });
                let Some(front) = front else { break };
                story.push(front.attacker_progress);
            }
            story
        };
        let deterrence = play(DefensePosture::Deterrence);
        let readiness = play(DefensePosture::Readiness);
        eprintln!("deterrence {deterrence:?}\nreadiness {readiness:?}");
        assert!(
            readiness[19] < deterrence[19],
            "first weeks: {} vs {}",
            readiness[19],
            deterrence[19]
        );
        assert_ne!(readiness, deterrence);
    }

    /// The example of issue #148: 20 packages to Russia on the same day.
    #[test]
    fn twenty_packages_in_a_day_buy_one_and_anger_the_other_side() {
        let mut nations = sample_nations();
        let wars = ActiveWars::default();
        let mut intel = IntelState::default();
        let mut diplomacy = DiplomacyState::default();
        let italy = find_mut(&mut nations, "380");
        italy.treasury_b = 100.0;
        let approval = italy.approval_pct;
        let before = |iso: &str| IntelState::default().relation("380", iso);
        let preview = aid_reaction("380", "643", nations.iter(), &wars, &intel, &diplomacy);
        assert_eq!(preview.enemies, ["804"]);
        assert!(preview.own_allies.contains(&"840".to_string()));
        let sent = (0..20)
            .filter(|_| {
                send_aid(
                    &mut nations,
                    &wars,
                    &mut intel,
                    &mut diplomacy,
                    "380",
                    "643",
                    AidKind::Military,
                    true,
                    5,
                )
                .is_ok()
            })
            .count();
        assert_eq!(sent, 1);
        assert_eq!(intel.relation("380", "643"), before("643") + 7.0);
        assert_eq!(intel.relation("380", "804"), before("804") - 10.0);
        assert_eq!(intel.relation("380", "840"), before("840") - 3.0);
        let italy = find(&nations, "380");
        assert_eq!(italy.treasury_b, 97.5);
        assert!(italy.approval_pct < approval - 1.0);
        let text = preview.summary(AidKind::Military);
        for part in ["Ucraina -10", "nostri alleati", "-6 CP", "-1.5% consenso"] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert_eq!(aid_days_left(&diplomacy, "643", 5), AID_WAIT_DAYS);
        assert_eq!(aid_days_left(&diplomacy, "643", 5 + AID_WAIT_DAYS), 0);
    }

    #[test]
    fn helping_the_defender_angers_the_aggressor_and_its_allies_only() {
        let nations = sample_nations();
        let reaction = aid_reaction(
            "380",
            "804",
            nations.iter(),
            &ActiveWars::default(),
            &IntelState::default(),
            &DiplomacyState::default(),
        );
        assert_eq!(reaction.enemies, ["643"]);
        assert!(reaction.enemy_allies.contains(&"156".to_string()));
        assert!(reaction.own_allies.is_empty());
        assert_eq!((reaction.cost_cp, reaction.approval), (0.0, 0.0));
    }

    #[test]
    fn modernization_reshapes_the_forces_month_after_month() {
        for (priority, pick) in [
            (
                DefensePriority::Air,
                (|forces| forces.air) as fn(Forces) -> f64,
            ),
            (DefensePriority::Sea, |forces| forces.sea),
        ] {
            let gap_after = |days| {
                let (plain, changed) = twins(days, |run| {
                    set_defense_priority(&mut run.nations, "380", true, priority).unwrap();
                });
                assert_eq!(changed.player().defense_priority, priority);
                let (base, new) = (plain.player().forces, changed.player().forces);
                (pick(new) - pick(base), new.land - base.land)
            };
            let (quarter, _) = gap_after(95);
            let (year, land) = gap_after(365);
            assert!(quarter > 1.5, "{priority:?} after a quarter: {quarter}");
            assert!(year > quarter + 2.0, "{priority:?} after a year: {year}");
            assert!(land < -2.0, "{priority:?} land after a year: {land}");
        }
    }

    #[test]
    fn aid_survives_the_daily_and_monthly_recalculations() {
        let send = |run: &mut crate::sim::harness::Run, kind| {
            send_aid(
                &mut run.nations,
                &run.wars,
                &mut run.intel,
                &mut run.diplomacy,
                "380",
                "804",
                kind,
                true,
                0,
            )
            .expect("aid");
        };
        let (plain, aided) = twins(95, |run| send(run, AidKind::Military));
        let gain = aided.nation("804").forces.land - plain.nation("804").forces.land;
        assert!(gain > 2.4, "forces after three months: {gain}");
        let relation = aided.intel.relation("380", "804") - plain.intel.relation("380", "804");
        assert_eq!(relation, 7.0);
        let paid = plain.player().treasury_b - aided.player().treasury_b;
        assert!((paid - MILITARY_AID_COST_B).abs() < 0.3, "cost: {paid}");

        let (plain, aided) = twins(95, |run| send(run, AidKind::Financial));
        let gain = aided.nation("804").treasury_b - plain.nation("804").treasury_b;
        assert!(gain > 3.5, "treasury after three months: {gain}");
        let relation = aided.intel.relation("380", "804") - plain.intel.relation("380", "804");
        assert_eq!(relation, 5.0);
        let paid = plain.player().treasury_b - aided.player().treasury_b;
        assert!((paid - FINANCIAL_AID_COST_B).abs() < 0.3, "cost: {paid}");
    }

    fn find_mut<'a>(nations: &'a mut [NationEconomy], iso: &str) -> &'a mut NationEconomy {
        nations
            .iter_mut()
            .find(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    /// The war of the playtest in issue #202, with Russia at `russia` of its
    /// strength and the player's two orders given on the first day.
    fn ukraine(
        russia: f64,
        directive: CampaignDirective,
        priority: ReinforcementPriority,
    ) -> crate::sim::harness::Run {
        use crate::{nexus::ScenarioId, sim::harness::Run};
        let mut run = Run::new("804", ScenarioId::DebtRescue, 7);
        let enemy = find_mut(&mut run.nations, "643");
        enemy.military_strength *= russia;
        enemy.forces.land *= russia;
        enemy.forces.air *= russia;
        enemy.forces.sea *= russia;
        set_directive(&mut run.wars, "804", true, 0, directive).expect("directive");
        set_priority(&mut run.wars, "804", true, 0, priority).expect("priority");
        run
    }

    fn ukraine_front(run: &crate::sim::harness::Run) -> Option<&WarFront> {
        run.wars
            .fronts
            .iter()
            .find(|war| war.attacker == "643" && war.defender == "804")
    }

    #[test]
    fn holding_defends_better_than_pressure_and_reconquers_less() {
        for priority in ReinforcementPriority::ALL {
            let [hold, limited, _] = CampaignDirective::ALL.map(|directive| {
                let run = ukraine(1.0, directive, priority);
                let war = ukraine_front(&run).expect("front");
                front_brief(
                    war,
                    &run.nations,
                    &run.wars,
                    &run.intel,
                    "804",
                    run.clock.day,
                )
                .expect("brief")
                .own_power
            });
            assert!(
                hold > limited * 1.15,
                "{priority:?}: {hold:.1} vs {limited:.1}"
            );
        }
    }

    #[test]
    fn no_order_is_the_best_in_every_situation() {
        #[derive(Debug)]
        struct End {
            front: f64,
            land: f64,
            exhaustion: f64,
            cash: f64,
        }
        let play = |russia: f64, days: u32| {
            CampaignDirective::ALL.map(|directive| {
                let mut run = ukraine(russia, directive, ReinforcementPriority::High);
                run.advance(days);
                let ukraine = run.player();
                End {
                    // A front closed before the end was lost by Ukraine.
                    front: ukraine_front(&run)
                        .map_or(-100.0, |war| player_front_progress(war, "804")),
                    land: ukraine.forces.land,
                    exhaustion: ukraine.war_exhaustion,
                    cash: ukraine.treasury_b,
                }
            })
        };
        // Against the whole Russian army holding is what saves the country.
        let [hold, limited, offensive] = play(1.0, 160);
        eprintln!("full Russia: {hold:?} {limited:?} {offensive:?}");
        // Both margins were 20 points before the trenches slowed every advance (#181).
        assert!(hold.front > limited.front + 15.0 && hold.front > offensive.front + 15.0);
        // An offensive still takes ground for a few weeks.
        let [hold, _, offensive] = play(1.0, 20);
        eprintln!("three weeks: {hold:?} {offensive:?}");
        assert!(offensive.front > hold.front + 2.0);
        // Against a worn out one the ground goes to who moves, at a price.
        let [hold, limited, offensive] = play(0.6, 160);
        eprintln!("weak Russia: {hold:?} {limited:?} {offensive:?}");
        assert!(offensive.front > limited.front + 10.0);
        // Ten points before the trenches: pressure alone barely moves an old front.
        assert!(limited.front > hold.front + 2.0);
        assert!(offensive.land < limited.land - 15.0);
        assert!(offensive.cash < limited.cash - 2.0);
        assert!(hold.exhaustion < limited.exhaustion - 10.0);
    }

    #[test]
    fn two_clicks_on_the_first_day_do_not_beat_russia_in_six_months() {
        for directive in CampaignDirective::ALL {
            for priority in ReinforcementPriority::ALL {
                let mut run = ukraine(1.0, directive, priority);
                for _ in 0..184 {
                    run.advance(1);
                    let won = ukraine_front(&run).is_some_and(|war| war.winner == "804");
                    assert!(
                        !won,
                        "{directive:?} {priority:?} wins on day {}",
                        run.clock.day
                    );
                }
            }
        }
    }

    #[test]
    fn an_order_does_what_its_forecast_says() {
        for iso in ["804", "643"] {
            for directive in CampaignDirective::ALL {
                for priority in ReinforcementPriority::ALL {
                    let mut nations = sample_nations();
                    let mut intel = IntelState::default();
                    let mut wars = ActiveWars::default();
                    // The first day replaces the opening deployment of the AI.
                    advance_wars(iso, &mut wars, &mut nations, &mut intel, true, 1);
                    let forecast =
                        order_forecast(&wars, &nations, &intel, iso, 0, directive, priority, 0)
                            .expect("forecast");
                    let before = find(&nations, iso).clone();
                    let front = player_front_progress(&wars.fronts[0], iso);
                    set_directive(&mut wars, iso, true, 0, directive).expect("directive");
                    set_priority(&mut wars, iso, true, 0, priority).expect("priority");
                    let brief = front_brief(&wars.fronts[0], &nations, &wars, &intel, iso, 0)
                        .expect("brief");
                    assert_eq!(round2(forecast.own_power), brief.own_power);
                    assert_eq!(round2(forecast.enemy_power), brief.enemy_power);
                    advance_wars(iso, &mut wars, &mut nations, &mut intel, true, 2);
                    let after = find(&nations, iso);
                    let moved = player_front_progress(&wars.fronts[0], iso) - front;
                    for (name, expected, actual) in [
                        ("front", forecast.front, moved),
                        (
                            "land",
                            forecast.land_losses,
                            before.forces.land - after.forces.land,
                        ),
                        (
                            "exhaustion",
                            forecast.exhaustion,
                            after.war_exhaustion - before.war_exhaustion,
                        ),
                        (
                            "cost",
                            forecast.cost_b,
                            before.treasury_b - after.treasury_b,
                        ),
                        (
                            "approval",
                            forecast.approval,
                            before.approval_pct - after.approval_pct,
                        ),
                    ] {
                        assert!(
                            (expected - actual).abs() < 0.0101,
                            "{iso} {directive:?} {priority:?} {name}: {expected} vs {actual}"
                        );
                    }
                }
            }
        }
    }

    /// Four weeks of the whole game, before the monthly accounts close.
    #[test]
    fn an_offensive_costs_every_economy_the_same_share_of_gdp() {
        use crate::{nexus::ScenarioId, sim::harness::Run};
        const DAYS: u32 = 28;
        for iso in ["233", "380", "840"] {
            let play = |directive| {
                let mut run = Run::new(iso, ScenarioId::Sandbox2026, 7);
                run.wars.fronts = vec![front(iso, "040", 0)];
                set_directive(&mut run.wars, iso, true, 0, directive).expect("directive");
                set_priority(&mut run.wars, iso, true, 0, ReinforcementPriority::High)
                    .expect("priority");
                run.advance(DAYS);
                run
            };
            let (limited, offensive) = (
                play(CampaignDirective::Limited),
                play(CampaignDirective::Offensive),
            );
            let paid = limited.player().treasury_b - offensive.player().treasury_b;
            let shown = order_forecast(
                &offensive.wars,
                &offensive.nations,
                &offensive.intel,
                iso,
                0,
                CampaignDirective::Offensive,
                ReinforcementPriority::High,
                offensive.clock.day,
            )
            .expect("forecast")
            .cost_b
                * f64::from(DAYS);
            let due = offensive.player().gdp_b / 12.0 * 0.035 * f64::from(DAYS) / 30.0;
            eprintln!("{iso}: paid {paid:.4}, shown {shown:.4}, due {due:.4}");
            assert!((paid / due - 1.0).abs() < 0.02, "{iso}: {paid} vs {due}");
            assert!(
                (paid / shown - 1.0).abs() < 0.02,
                "{iso}: {paid} vs {shown}"
            );
        }
    }

    /// AI nations never pick an order: the one they keep must stay neutral, so
    /// their wars are not changed by what the orders cost the player.
    #[test]
    fn ai_nations_fight_with_the_neutral_order() {
        for attacker in [true, false] {
            let effects = order_effects(
                CampaignDirective::default(),
                ReinforcementPriority::default(),
                attacker,
            );
            assert_eq!(
                (
                    effects.power,
                    effects.advance,
                    effects.losses,
                    effects.exhaustion
                ),
                (1.0, 1.0, 1.0, 0.25)
            );
            assert_eq!((effects.cost_share, effects.approval), (0.0, 0.0));
        }
        let mut run = ukraine(1.0, CampaignDirective::Hold, ReinforcementPriority::High);
        run.advance(160);
        for war in &run.wars.fronts {
            for iso in [&war.attacker, &war.defender] {
                if iso != "804" {
                    assert_eq!(directive_of(war, iso), CampaignDirective::Limited);
                    assert_eq!(priority_of(war, iso), ReinforcementPriority::Auto);
                }
            }
        }
    }

    fn front_between<'a>(run: &'a crate::sim::harness::Run, a: &str, d: &str) -> &'a WarFront {
        run.wars
            .fronts
            .iter()
            .find(|war| war.attacker == a && war.defender == d)
            .expect("front")
    }

    /// #193: the panel showed 79 against 48 and the front went back, because Libya
    /// mobilized the day after and its passive allies were left out.
    #[test]
    fn the_shown_power_is_the_one_that_fights() {
        let mut run =
            crate::sim::harness::Run::new("380", crate::nexus::ScenarioId::Sandbox2026, 7);
        let day = run.clock.day;
        crate::foreign::open_front(
            "380",
            "380",
            "434",
            &mut run.nations,
            &mut run.wars,
            &mut run.intel,
            &mut run.diplomacy,
            day,
        );
        let brief = |run: &crate::sim::harness::Run| {
            front_brief(
                front_between(run, "380", "434"),
                &run.nations,
                &run.wars,
                &run.intel,
                "380",
                run.clock.day,
            )
            .expect("brief")
        };
        let declared = brief(&run);
        run.advance(1);
        let fighting = brief(&run);
        assert!(
            (declared.enemy_power - fighting.enemy_power).abs() < 3.0,
            "{} then {}",
            declared.enemy_power,
            fighting.enemy_power
        );
        assert!(fighting.causes.iter().any(|c| c.contains("Gli alleati di")));
        // The side shown as stronger is the one that gains ground.
        run.advance(30);
        let later = brief(&run);
        let moved = front_change(front_between(&run, "380", "434"), "380", 7).expect("a week");
        assert_eq!(
            moved > 0.0,
            later.own_power > later.enemy_power,
            "{moved} with {} against {}",
            later.own_power,
            later.enemy_power
        );
        assert!(later.trend[0].contains("in 7 giorni"), "{:?}", later.trend);
    }

    /// #181: Russia reached Kyiv in sixty days on a front almost four years old.
    #[test]
    fn an_old_front_does_not_collapse_in_two_months() {
        let mut run =
            crate::sim::harness::Run::new("380", crate::nexus::ScenarioId::Sandbox2026, 7);
        let start = front_between(&run, "643", "804").attacker_progress;
        run.advance(63);
        let moved = front_between(&run, "643", "804").attacker_progress - start;
        assert!((2.0..=15.0).contains(&moved), "moved {moved:+.1}");
    }

    #[test]
    fn trenches_slow_only_old_fronts() {
        let war = front("380", "040", 0);
        assert_eq!(entrenchment(&war, 90), 1.0);
        assert!(entrenchment(&war, 200) < 1.0);
        assert!((entrenchment(&war, 365) - DUG_IN_ADVANCE).abs() < 1e-9);
        assert_eq!(entrenchment(&war, 2000), entrenchment(&war, 365));
    }
}
