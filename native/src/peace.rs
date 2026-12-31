//! What a won war is worth, what it costs afterwards and how it is told.
//!
//! The previews read by the player and the effects applied by the engine come from
//! the same functions, so what the treaty window shows is what gets signed.

use std::borrow::Borrow;

use serde::{Deserialize, Serialize};

use crate::diplomacy::DiplomacyState;
use crate::economy::{format_billions, format_signed_billions, NationEconomy};
use crate::game::GameClock;
use crate::intel::IntelState;
use crate::news::NewsDraft;
use crate::war::{ActiveWars, TreatyTerm, WarFront};

/// Reparations: 9% of the GDP of the loser, spread over three years. The amount is
/// fixed on the day of the signature.
pub const REPARATION_MONTHS: u32 = 36;
const REPARATION_GDP_SHARE: f64 = 0.09;

/// Shares of the monthly GDP of a held territory.
const LEVY_SHARE: f64 = 0.08;
const OCCUPATION_GARRISON_SHARE: f64 = 0.02;
const ANNEXATION_GARRISON_SHARE: f64 = 0.03;
/// A garrison never costs more than this share of the holder's own monthly GDP.
const GARRISON_CAP_SHARE: f64 = 0.06;
const REINFORCED_COST: f64 = 1.6;
const REINFORCED_CALM: f64 = 2.5;

/// Integration of an annexed state: two years, up to four when it is as large as
/// twice the winner. Beyond that size it cannot be annexed at all.
const INTEGRATION_MONTHS: f64 = 24.0;
pub const ANNEXATION_MAX_RATIO: f64 = 2.0;
/// Above this resistance the integration stops.
pub const INTEGRATION_STALL: f64 = 75.0;
/// An integrated territory below this resistance needs no garrison any more.
const PACIFIED: f64 = 5.0;

const MAX_ANNEXATION_SANCTIONS: usize = 6;
const NEIGHBOUR_KM: f64 = 2000.0;

/// Everything a finished war leaves behind.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Aftermath {
    #[serde(default)]
    pub reparations: Vec<Reparations>,
    #[serde(default)]
    pub held: Vec<HeldTerritory>,
    /// Summary of the player's last war, until it is read.
    #[serde(default)]
    pub recap: Option<WarRecap>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Reparations {
    pub debtor: String,
    pub creditor: String,
    pub monthly_b: f64,
    pub months_left: u32,
}

/// A territory occupied by the player, or annexed by anybody.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HeldTerritory {
    pub iso: String,
    /// GDP on the day of the treaty: the garrison is measured on it even after the
    /// economy has moved to the winner.
    pub gdp_b: f64,
    /// 0..=100: at 100 the territory rises.
    pub resistance: f64,
    #[serde(default)]
    pub reinforced: bool,
    /// Months of integration still to come; zero for an occupation.
    #[serde(default)]
    pub months_left: u32,
}

/// Told once when a war of the player ends.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WarRecap {
    pub enemy: String,
    pub days: u32,
    pub cost_b: f64,
    pub forces_lost: f64,
    pub front: f64,
    #[serde(default)]
    pub approval_change: Option<f64>,
    pub outcome: String,
}

/// What a treaty changes for the two sides, read before signing.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TreatyPreview {
    pub ours: Vec<String>,
    pub theirs: Vec<String>,
    /// Why this treaty cannot be signed.
    pub refusal: Option<String>,
}

/// How a third country takes an occupation or an annexation.
#[derive(Clone, Debug, PartialEq)]
pub struct Reaction {
    pub iso: String,
    pub relation: f64,
    pub sanctions: bool,
}

/// How much larger the loser is than the winner, by GDP or population.
pub fn size_ratio(winner: &NationEconomy, loser: &NationEconomy) -> f64 {
    (loser.gdp_b / winner.gdp_b.max(0.5)).max(loser.population_m / winner.population_m.max(0.1))
}

pub fn annexation_refusal(winner: &NationEconomy, loser: &NationEconomy) -> Option<String> {
    let ratio = size_ratio(winner, loser);
    (ratio > ANNEXATION_MAX_RATIO).then(|| {
        format!(
            "{} è {ratio:.1} volte più grande di noi per PIL o popolazione: si può annettere un Paese grande al massimo {ANNEXATION_MAX_RATIO:.0} volte il nostro.",
            loser.name
        )
    })
}

pub fn integration_months(winner: &NationEconomy, loser: &NationEconomy) -> u32 {
    (INTEGRATION_MONTHS * size_ratio(winner, loser).clamp(1.0, ANNEXATION_MAX_RATIO)).round() as u32
}

pub fn reparations_due(loser: &NationEconomy, creditor: &str) -> Reparations {
    Reparations {
        debtor: loser.iso_num.clone(),
        creditor: creditor.to_string(),
        monthly_b: round3(loser.gdp_b * REPARATION_GDP_SHARE / f64::from(REPARATION_MONTHS)),
        months_left: REPARATION_MONTHS,
    }
}

impl HeldTerritory {
    /// The record of a territory taken today. Whoever started the war finds more
    /// people against.
    pub fn new(
        winner: &NationEconomy,
        loser: &NationEconomy,
        annexed: bool,
        started: bool,
    ) -> Self {
        let base = if annexed { 45.0 } else { 30.0 };
        Self {
            iso: loser.iso_num.clone(),
            gdp_b: loser.gdp_b,
            resistance: base + if started { 15.0 } else { 0.0 },
            reinforced: false,
            months_left: if annexed {
                integration_months(winner, loser)
            } else {
                0
            },
        }
    }

    /// Monthly income from an occupied economy. A small occupier reaches only the
    /// part of a large country it can control. Annexed land pays ordinary taxes.
    pub fn levy_b(&self, holder: &NationEconomy, territory: &NationEconomy) -> f64 {
        if territory.is_annexed() {
            return 0.0;
        }
        let reach = 1.0 / size_ratio(holder, territory).max(1.0);
        round3(territory.gdp_b / 12.0 * LEVY_SHARE * reach * (1.0 - self.resistance / 100.0))
    }

    /// Monthly cost of the troops, and of the reconstruction when annexed.
    pub fn garrison_b(&self, holder: &NationEconomy, annexed: bool) -> f64 {
        let share = if annexed {
            ANNEXATION_GARRISON_SHARE
        } else {
            OCCUPATION_GARRISON_SHARE
        };
        let cost = self.gdp_b / 12.0 * share * (1.0 + self.resistance / 100.0);
        let cost = cost.min(holder.gdp_b / 12.0 * GARRISON_CAP_SHARE);
        round3(
            cost * if self.reinforced {
                REINFORCED_COST
            } else {
                1.0
            },
        )
    }

    /// Change of the resistance in a month.
    pub fn drift(&self, holder: &NationEconomy, territory: &NationEconomy) -> f64 {
        let weak =
            holder.war_count >= 1.0 || holder.war_exhaustion >= 50.0 || holder.stability_pct < 35.0;
        self.drift_if(holder, territory, weak)
    }

    fn drift_if(&self, holder: &NationEconomy, territory: &NationEconomy, weak: bool) -> f64 {
        let annexed = territory.is_annexed();
        let oversize = if annexed {
            0.0
        } else {
            (size_ratio(holder, territory) - 1.0).clamp(0.0, 4.0)
        };
        (if annexed { -1.0 } else { 1.0 }) + if weak { 2.5 } else { 0.0 } + oversize
            - if self.reinforced {
                REINFORCED_CALM
            } else {
                0.0
            }
    }

    pub fn months_to_revolt(&self, drift: f64) -> Option<u32> {
        (drift > 0.0).then(|| ((100.0 - self.resistance) / drift).ceil().max(1.0) as u32)
    }

    /// Where the resistance is going, for the panels.
    pub fn risk(&self, holder: &NationEconomy, territory: &NationEconomy) -> String {
        self.risk_at(self.drift(holder, territory))
    }

    fn risk_at(&self, drift: f64) -> String {
        match self.months_to_revolt(drift) {
            Some(months) => format!(
                "Resistenza {:.0}%, {drift:+.1} al mese: rivolta tra circa {months} mesi",
                self.resistance
            ),
            None => format!("Resistenza {:.0}%, {drift:+.1} al mese", self.resistance),
        }
    }
}

/// How the world takes it when `winner` keeps the land of `loser`. Allies and
/// neighbours of the loser react more, allies of the winner less; starting the war
/// makes it worse and an occupation weighs less than an annexation.
pub fn reactions<N: Borrow<NationEconomy>>(
    winner: &NationEconomy,
    loser: &NationEconomy,
    started: bool,
    annexed: bool,
    nations: &[N],
    intel: &IntelState,
    diplomacy: &DiplomacyState,
) -> Vec<Reaction> {
    let allied = |left: &NationEconomy, right: &NationEconomy| {
        left.shares_alliance(right)
            || crate::diplomacy::are_allied(diplomacy, &left.iso_num, &right.iso_num)
    };
    let mut out: Vec<Reaction> = Vec::new();
    for other in nations {
        let other: &NationEconomy = other.borrow();
        if other.iso_num == winner.iso_num
            || other.iso_num == loser.iso_num
            || other.is_annexed()
            || other.controller_iso == winner.iso_num
            // Whoever hated the loser shrugs.
            || intel.relation(&other.iso_num, &loser.iso_num) <= -40.0
        {
            continue;
        }
        let ally = allied(other, loser);
        let near = crate::economy::geo_distance_km(other.lat, other.lon, loser.lat, loser.lon)
            <= NEIGHBOUR_KM;
        let base: f64 = match (ally, near) {
            (true, _) => -24.0,
            (false, true) => -18.0,
            (false, false) if other.is_major => -10.0,
            // Small distant countries do not take part.
            _ => continue,
        };
        let friend = allied(other, winner);
        let relation: f64 = (base
            * if started { 1.5 } else { 1.0 }
            * if friend { 0.6 } else { 1.0 }
            * if annexed { 1.0 } else { 0.4 })
        .round();
        let after = intel.relation(&other.iso_num, &winner.iso_num) + relation;
        let sanctions = annexed
            && other.is_major
            && !friend
            && !intel.sanctions_against(&other.iso_num, &winner.iso_num)
            && after < if started { 15.0 } else { -20.0 };
        out.push(Reaction {
            iso: other.iso_num.clone(),
            relation,
            sanctions,
        });
    }
    // The angriest first; only a handful goes as far as sanctions.
    out.sort_by(|a, b| {
        a.relation
            .total_cmp(&b.relation)
            .then_with(|| a.iso.cmp(&b.iso))
    });
    let mut left = MAX_ANNEXATION_SANCTIONS;
    for reaction in &mut out {
        reaction.sanctions = reaction.sanctions && left > 0;
        if reaction.sanctions {
            left -= 1;
        }
    }
    out
}

pub fn apply_reactions(
    player: &str,
    winner: &str,
    reactions: &[Reaction],
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    day: u32,
) {
    for reaction in reactions {
        intel.shift_relation(winner, &reaction.iso, reaction.relation);
        if reaction.sanctions {
            crate::initiative::impose_sanctions(player, &reaction.iso, winner, nations, intel);
            // Like every other sanction of the AI, it is lifted after two years.
            diplomacy.initiative.remember(
                winner,
                &reaction.iso,
                crate::initiative::MemoryKind::Sanctions,
                day,
            );
        }
    }
}

fn names(isos: impl Iterator<Item = String>, max: usize) -> String {
    let all: Vec<String> = isos.collect();
    let shown = all
        .iter()
        .take(max)
        .map(|iso| crate::economy::nation_name(iso).unwrap_or(iso))
        .collect::<Vec<_>>()
        .join(", ");
    if all.len() > max {
        format!("{shown} e altri {}", all.len() - max)
    } else {
        shown
    }
}

/// One line for the panels: who gets angry and who answers with sanctions.
pub fn reactions_summary(reactions: &[Reaction]) -> Vec<String> {
    let Some(worst) = reactions.first() else {
        return vec!["Nessun altro Paese reagisce".into()];
    };
    let mut lines = vec![format!(
        "Relazioni in calo con {} Paesi, fino a {:.0}: {}",
        reactions.len(),
        worst.relation,
        names(reactions.iter().map(|r| r.iso.clone()), 4)
    )];
    if reactions.iter().any(|r| r.sanctions) {
        lines.push(format!(
            "Sanzioni commerciali da {}",
            names(
                reactions
                    .iter()
                    .filter(|r| r.sanctions)
                    .map(|r| r.iso.clone()),
                6
            )
        ));
    }
    lines
}

/// Did the winner of this front start the war?
pub fn winner_started(war: &WarFront) -> bool {
    war.attacker == war.winner
}

pub fn treaty_preview<N: Borrow<NationEconomy>>(
    war: &WarFront,
    term: TreatyTerm,
    nations: &[N],
    intel: &IntelState,
    diplomacy: &DiplomacyState,
) -> Option<TreatyPreview> {
    let find = |iso: &str| {
        nations
            .iter()
            .map(Borrow::borrow)
            .find(|nation: &&NationEconomy| nation.iso_num == iso)
    };
    let (winner, loser) = (find(&war.winner)?, find(&war.loser)?);
    let started = winner_started(war);
    let mut preview = TreatyPreview::default();
    let common = format!(
        "Relazioni con {} a -35, logoramento -20, stabilità +4",
        loser.name
    );
    let stays = "Resta sovrano, con il suo PIL e i suoi confini";
    match term {
        TreatyTerm::StatusQuo => {
            preview.ours = vec!["Nessuna entrata e nessun territorio".into(), common];
            preview.theirs = vec![stays.into(), "Non paga nulla".into()];
        }
        TreatyTerm::Reparations => {
            let due = reparations_due(loser, &winner.iso_num);
            let total = due.monthly_b * f64::from(due.months_left);
            preview.ours = vec![
                format!(
                    "Cassa: {} al mese per {} mesi, {} in tutto",
                    format_signed_billions(due.monthly_b),
                    due.months_left,
                    format_billions(total)
                ),
                common,
            ];
            preview.theirs = vec![
                stays.into(),
                format!(
                    "Paga il {:.0}% del suo PIL di oggi, a debito se la cassa è vuota",
                    REPARATION_GDP_SHARE * 100.0
                ),
            ];
        }
        TreatyTerm::Occupation => {
            let mut held = HeldTerritory::new(winner, loser, false, started);
            let (levy, garrison) = (held.levy_b(winner, loser), held.garrison_b(winner, false));
            // The signature itself ends this war and its strain.
            let weak = winner.war_count >= 2.0
                || winner.war_exhaustion >= 70.0
                || winner.stability_pct < 31.0;
            let risk = held.risk_at(held.drift_if(winner, loser, weak));
            held.reinforced = true;
            preview.ours = vec![
                format!(
                    "Cassa: tributo {}, presidio {} al mese, netto {}",
                    format_signed_billions(levy),
                    format_signed_billions(-garrison),
                    format_signed_billions(levy - garrison)
                ),
                risk,
                format!(
                    "Con il presidio rinforzato: costo {} al mese, resistenza {:+.1} al mese",
                    format_billions(held.garrison_b(winner, false)),
                    held.drift_if(winner, loser, weak)
                ),
                common,
            ];
            preview.ours.extend(reactions_summary(&reactions(
                winner, loser, started, false, nations, intel, diplomacy,
            )));
            preview.theirs = vec![
                "Passa sotto il nostro controllo, ma il suo PIL resta suo".into(),
                format!("Versa {} al mese, stabilità -8", format_billions(levy)),
                "A resistenza 100% si libera".into(),
            ];
        }
        TreatyTerm::Annexation => {
            preview.refusal = annexation_refusal(winner, loser);
            let held = HeldTerritory::new(winner, loser, true, started);
            preview.ours = vec![
                format!(
                    "PIL {}, popolazione +{:.1} mln e {} centrali, a rate in {} mesi",
                    format_signed_billions(loser.gdp_b),
                    loser.population_m,
                    loser.plant_count(),
                    held.months_left
                ),
                format!(
                    "Presidio e ricostruzione: {} al mese, finché c’è resistenza (parte dal {:.0}%)",
                    format_signed_billions(-held.garrison_b(winner, true)),
                    held.resistance
                ),
            ];
            if loser.treasury_b > 0.0 {
                preview.ours.insert(
                    0,
                    format!("Cassa: subito {}", format_signed_billions(loser.treasury_b)),
                );
            }
            preview.ours.extend(reactions_summary(&reactions(
                winner, loser, started, true, nations, intel, diplomacy,
            )));
            preview.theirs = vec![
                "Lo Stato scompare: territorio, economia e risorse passano a noi".into(),
                "Non si può restituire".into(),
            ];
        }
    }
    Some(preview)
}

/// First day of a month: instalments, resistance, integration and revolts.
pub fn settle_month(
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    player: &str,
    day: u32,
) -> Vec<NewsDraft> {
    let mut news = Vec::new();
    let draft = |severity, title: String, body: String, iso: &str| NewsDraft {
        day,
        category: "war",
        severity,
        title,
        body,
        nation_iso: iso.to_string(),
    };
    for due in &mut wars.aftermath.reparations {
        due.months_left = due.months_left.saturating_sub(1);
        if due.months_left == 0 && (due.creditor == player || due.debtor == player) {
            let name = |iso: &str| crate::economy::nation_name(iso).unwrap_or(iso).to_string();
            news.push(draft(
                "info",
                format!("{}: riparazioni saldate", name(&due.debtor)),
                format!("{} ha incassato l’ultima rata.", name(&due.creditor)),
                &due.debtor,
            ));
        }
    }
    wars.aftermath.reparations.retain(|due| due.months_left > 0);

    let mut kept = Vec::new();
    for mut held in std::mem::take(&mut wars.aftermath.held) {
        let Some((holder, territory)) = holder_and_territory(nations, &held.iso) else {
            continue;
        };
        let annexed = territory.is_annexed();
        held.resistance = (held.resistance + held.drift(holder, territory)).clamp(0.0, 100.0);
        if held.resistance >= 100.0 {
            let name = territory.name.clone();
            let holder_iso = holder.iso_num.clone();
            holder.stability_pct = (holder.stability_pct - 5.0).max(0.0);
            holder.unrest_pct = (holder.unrest_pct + 6.0).min(100.0);
            if annexed {
                held.resistance = 70.0;
                news.push(draft(
                    "critical",
                    format!("Rivolta in {name}"),
                    "Il territorio annesso insorge: stabilità -5, disordini +6. L’integrazione resta ferma finché la resistenza non scende.".into(),
                    &held.iso,
                ));
            } else {
                territory.liberate();
                intel.set_relation_pair(&holder_iso, &held.iso, -60.0);
                news.push(draft(
                    "critical",
                    format!("{name} si libera"),
                    "La resistenza caccia il presidio: finiscono tributo e occupazione, stabilità dell’occupante -5, disordini +6.".into(),
                    &held.iso,
                ));
                continue;
            }
        }
        if annexed && held.months_left > 0 && held.resistance < INTEGRATION_STALL {
            holder.absorb_share(territory, 1.0 / f64::from(held.months_left));
            held.months_left -= 1;
            if held.months_left == 0 {
                news.push(draft(
                    "info",
                    format!("{}: integrazione completata", territory.name),
                    "Economia, popolazione e centrali fanno ormai parte del Paese.".into(),
                    &held.iso,
                ));
            }
        }
        if annexed && held.months_left == 0 && held.resistance <= PACIFIED {
            news.push(draft(
                "info",
                format!("{} è pacificato", territory.name),
                "La resistenza è finita: il presidio torna a casa.".into(),
                &held.iso,
            ));
            continue;
        }
        kept.push(held);
    }
    wars.aftermath.held = kept;
    news
}

/// Every day, before the accounts: drop what no longer holds, open a record for the
/// occupations of older saves and write the monthly flows on the balances.
pub fn refresh_flows(wars: &mut ActiveWars, nations: &mut [NationEconomy], player: &str) {
    let gone = |iso: &str| {
        nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .is_none_or(|nation| nation.is_annexed())
    };
    let fronts = &wars.fronts;
    let fighting = |a: &str, b: &str| {
        fronts.iter().any(|war| {
            !war.is_capitulated()
                && ((war.attacker == a && war.defender == b)
                    || (war.attacker == b && war.defender == a))
        })
    };
    wars.aftermath.reparations.retain(|due| {
        !gone(&due.debtor) && !gone(&due.creditor) && !fighting(&due.debtor, &due.creditor)
    });
    wars.aftermath.held.retain(|held| {
        nations.iter().any(|nation| {
            nation.iso_num == held.iso && (nation.is_annexed() || nation.controller_iso == player)
        })
    });
    if let Some(holder) = nations.iter().find(|nation| nation.iso_num == player) {
        for nation in nations.iter() {
            if nation.iso_num != player
                && nation.controller_iso == player
                && !nation.is_annexed()
                && !wars.aftermath.held.iter().any(|h| h.iso == nation.iso_num)
            {
                wars.aftermath
                    .held
                    .push(HeldTerritory::new(holder, nation, false, false));
            }
        }
    }
    for nation in nations.iter_mut() {
        nation.treaty_flow_b = 0.0;
    }
    let mut shift = |iso: &str, delta: f64| {
        if let Some(nation) = nations.iter_mut().find(|nation| nation.iso_num == iso) {
            nation.treaty_flow_b = round3(nation.treaty_flow_b + delta);
        }
    };
    for due in &wars.aftermath.reparations {
        shift(&due.creditor, due.monthly_b);
        shift(&due.debtor, -due.monthly_b);
    }
    for held in &wars.aftermath.held {
        let Some((holder, territory)) = holder_and_territory(nations, &held.iso) else {
            continue;
        };
        let levy = held.levy_b(holder, territory);
        let garrison = held.garrison_b(holder, territory.is_annexed());
        holder.treaty_flow_b = round3(holder.treaty_flow_b + levy - garrison);
        territory.treaty_flow_b = round3(territory.treaty_flow_b - levy);
    }
}

fn holder_and_territory<'a>(
    nations: &'a mut [NationEconomy],
    iso: &str,
) -> Option<(&'a mut NationEconomy, &'a mut NationEconomy)> {
    let territory = nations.iter().position(|nation| nation.iso_num == iso)?;
    let holder = nations
        .iter()
        .position(|nation| nation.iso_num == nations[territory].controller_iso)?;
    let [holder, territory] = nations.get_disjoint_mut([holder, territory]).ok()?;
    Some((holder, territory))
}

/// The player gives an occupied country back.
pub fn withdraw(
    wars: &mut ActiveWars,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
    player: &str,
    government: bool,
    iso: &str,
) -> Result<String, String> {
    held_by_player(nations, player, government, iso)?;
    let territory = nations
        .iter_mut()
        .find(|nation| nation.iso_num == iso)
        .expect("checked above");
    if territory.is_annexed() {
        return Err("Un territorio annesso non si può restituire.".into());
    }
    territory.liberate();
    let name = territory.name.clone();
    wars.aftermath.held.retain(|held| held.iso != iso);
    intel.shift_relation(player, iso, 20.0);
    Ok(format!(
        "Truppe ritirate da {name}: il Paese torna sovrano, +20 relazioni."
    ))
}

pub fn set_reinforced(
    wars: &mut ActiveWars,
    nations: &[NationEconomy],
    player: &str,
    government: bool,
    iso: &str,
    reinforced: bool,
) -> Result<String, String> {
    held_by_player(nations, player, government, iso)?;
    let held = wars
        .aftermath
        .held
        .iter_mut()
        .find(|held| held.iso == iso)
        .ok_or("Questo territorio non ha più un presidio.")?;
    held.reinforced = reinforced;
    Ok(if reinforced {
        format!(
            "Presidio rinforzato: costa il {:.0}% in più, la resistenza cala di {REINFORCED_CALM} punti al mese in più.",
            (REINFORCED_COST - 1.0) * 100.0
        )
    } else {
        "Presidio ordinario.".into()
    })
}

fn held_by_player(
    nations: &[NationEconomy],
    player: &str,
    government: bool,
    iso: &str,
) -> Result<(), String> {
    if !government {
        return Err("Sei all’opposizione: solo il Governo decide sui presìdi.".into());
    }
    if iso == player
        || !nations
            .iter()
            .any(|nation| nation.iso_num == iso && nation.controller_iso == player)
    {
        return Err("Non controlli questo territorio.".into());
    }
    Ok(())
}

/// The bill of a war of the player, ready for the final summary.
pub fn recap(
    war: &WarFront,
    nations: &[NationEconomy],
    player: &str,
    day: u32,
    outcome: String,
) -> WarRecap {
    let approval = nations
        .iter()
        .find(|nation| nation.iso_num == player)
        .map(|nation| nation.approval_pct);
    WarRecap {
        enemy: if war.attacker == player {
            war.defender.clone()
        } else {
            war.attacker.clone()
        },
        days: crate::war::war_days(war, day),
        cost_b: war.log.cost_b,
        forces_lost: war.log.forces_lost,
        front: crate::war::player_front_progress(war, player),
        approval_change: approval
            .zip(war.log.opening_approval)
            .map(|(now, then)| now - then),
        outcome,
    }
}

pub fn is_first_of_month(day: u32) -> bool {
    day > 0 && GameClock { day: day - 1 }.is_month_end()
}

fn round3(value: f64) -> f64 {
    (value * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::nexus::ScenarioId;
    use crate::sim::harness::Run;

    /// Italy attacked `enemy` and has just won.
    fn won_against(enemy: &str) -> Run {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 7);
        run.campaign.player_government = true;
        let day = run.clock.day;
        crate::foreign::open_front(
            "380",
            "380",
            enemy,
            &mut run.nations,
            &mut run.wars,
            &mut run.intel,
            &mut run.diplomacy,
            day,
        );
        let war = run.wars.fronts.last_mut().unwrap();
        assert_eq!(war.defender, enemy);
        war.allies.clear();
        war.capitulated = true;
        war.phase = crate::war::WarPhase::Capitulated;
        war.capitulated_day = Some(day);
        war.winner = "380".into();
        war.loser = enemy.into();
        run
    }

    fn sign(run: &mut Run, term: TreatyTerm) -> Result<(), String> {
        let index = run.wars.fronts.len() - 1;
        let day = run.clock.day;
        crate::war::settle_war_treaty(
            &mut run.wars,
            &mut run.nations,
            &mut run.intel,
            &mut run.diplomacy,
            "380",
            true,
            index,
            term,
            day,
        )
        .map(|_| ())
    }

    fn preview(run: &Run, term: TreatyTerm) -> TreatyPreview {
        let war = run.wars.fronts.last().unwrap();
        treaty_preview(war, term, &run.nations, &run.intel, &run.diplomacy).unwrap()
    }

    fn nation_mut<'a>(run: &'a mut Run, iso: &str) -> &'a mut NationEconomy {
        run.nations.iter_mut().find(|n| n.iso_num == iso).unwrap()
    }

    #[test]
    fn a_loser_without_cash_still_pays_reparations() {
        let mut run = won_against("434");
        nation_mut(&mut run, "434").treasury_b = -20.0;
        let due = reparations_due(run.nation("434"), "380");
        let total = due.monthly_b * f64::from(due.months_left);
        assert!((total - run.nation("434").gdp_b * 0.09).abs() < 0.1);
        let shown = preview(&run, TreatyTerm::Reparations).ours[0].clone();
        assert!(shown.contains(&format_billions(total)), "{shown}");

        sign(&mut run, TreatyTerm::Reparations).unwrap();
        assert_eq!(run.wars.aftermath.reparations, vec![due.clone()]);
        run.advance(1);
        assert_eq!(run.player().treaty_flow_b, due.monthly_b);
        assert_eq!(run.nation("434").treaty_flow_b, -due.monthly_b);
        run.advance(95);
        let left = run.wars.aftermath.reparations[0].months_left;
        assert_eq!(left, REPARATION_MONTHS - 3);
    }

    #[test]
    fn an_occupation_pays_costs_and_can_revolt() {
        let mut run = won_against("434");
        sign(&mut run, TreatyTerm::Occupation).unwrap();
        run.advance(1);
        let held = run.wars.aftermath.held[0].clone();
        let (levy, garrison) = (
            held.levy_b(run.player(), run.nation("434")),
            held.garrison_b(run.player(), false),
        );
        assert!(levy > 0.0 && garrison > 0.0);
        assert!((run.player().treaty_flow_b - (levy - garrison)).abs() < 0.002);
        assert!(held
            .risk(run.player(), run.nation("434"))
            .contains("Resistenza"));

        let mut calm = held.clone();
        calm.reinforced = true;
        assert!(calm.garrison_b(run.player(), false) > garrison);
        assert!(
            calm.drift(run.player(), run.nation("434"))
                < held.drift(run.player(), run.nation("434"))
        );

        nation_mut(&mut run, "380").war_exhaustion = 90.0;
        run.wars.aftermath.held[0].resistance = 99.0;
        let news = settle_month(&mut run.wars, &mut run.nations, &mut run.intel, "380", 31);
        assert!(news.iter().any(|item| item.title.contains("si libera")));
        assert!(run.nation("434").controller_iso.is_empty());
        assert!(run.wars.aftermath.held.is_empty());
    }

    #[test]
    fn an_annexation_costs_relations_and_arrives_slowly() {
        let mut run = won_against("434");
        let neighbour = "788"; // Tunisia
        let relation = run.intel.relation(neighbour, "380");
        let (gdp, plants) = (run.player().gdp_b, run.player().plant_count());
        let (their_gdp, their_people, their_plants) = {
            let libya = run.nation("434");
            (libya.gdp_b, libya.population_m, libya.plant_count())
        };
        let people = run.player().population_m;
        let forecast = preview(&run, TreatyTerm::Annexation);
        assert_eq!(forecast.refusal, None);
        sign(&mut run, TreatyTerm::Annexation).unwrap();

        assert!(run.intel.relation(neighbour, "380") < relation - 15.0);
        assert!(run.nation("434").is_annexed());
        // Nothing but the cash on the first day, and the garrison is already due.
        assert_eq!(run.player().gdp_b, gdp);
        assert_eq!(run.player().plant_count(), plants);
        refresh_flows(&mut run.wars, &mut run.nations, "380");
        assert!(run.player().treaty_flow_b < 0.0);

        let months = run.wars.aftermath.held[0].months_left;
        assert!(months >= 24);
        let month = |run: &mut Run| {
            settle_month(&mut run.wars, &mut run.nations, &mut run.intel, "380", 31);
        };
        for _ in 0..months / 2 {
            month(&mut run);
        }
        let half = run.player().gdp_b - gdp;
        assert!(half > their_gdp * 0.4 && half < their_gdp * 0.6, "{half}");
        for _ in months / 2..months {
            month(&mut run);
        }
        assert!((run.player().gdp_b - gdp - their_gdp).abs() < 0.05);
        assert!((run.player().population_m - people - their_people).abs() < 0.05);
        assert_eq!(run.player().plant_count(), plants + their_plants);
        assert_eq!(run.nation("434").gdp_b, 0.0);
        assert!(run.nation("434").plant_count() == 0);
        // The garrison outlives the integration.
        assert!(!run.wars.aftermath.held.is_empty());
    }

    #[test]
    fn starting_the_war_makes_the_world_angrier() {
        let run = won_against("434");
        let react = |started| {
            reactions(
                run.player(),
                run.nation("434"),
                started,
                true,
                &run.nations,
                &run.intel,
                &run.diplomacy,
            )
        };
        let sum = |all: &[Reaction]| all.iter().map(|r| r.relation).sum::<f64>();
        let sanctions = |all: &[Reaction]| all.iter().filter(|r| r.sanctions).count();
        let (attacked, defended) = (react(true), react(false));
        assert!(sum(&attacked) < sum(&defended));
        assert!(sanctions(&attacked) >= sanctions(&defended));
        assert!(sanctions(&attacked) <= MAX_ANNEXATION_SANCTIONS);
    }

    #[test]
    fn a_giant_cannot_be_annexed() {
        let mut run = won_against("156");
        let refusal = preview(&run, TreatyTerm::Annexation).refusal.unwrap();
        assert_eq!(sign(&mut run, TreatyTerm::Annexation), Err(refusal));
        assert!(!run.nation("156").is_annexed());
        assert!(run.wars.at_war("380", "156"));
    }

    #[test]
    fn a_ceasefire_leaves_a_summary() {
        let mut run = won_against("434");
        let war = run.wars.fronts.last_mut().unwrap();
        war.capitulated = false;
        war.phase = crate::war::WarPhase::Fighting;
        war.attacker_progress = 0.0;
        war.winner.clear();
        war.loser.clear();
        run.advance(40);
        nation_mut(&mut run, "434").war_exhaustion = 95.0;
        nation_mut(&mut run, "380").political_capital = 90.0;
        let day = run.clock.day;
        crate::foreign::act(
            "380",
            crate::foreign::ForeignAction::ProposePeace,
            &mut run.intel,
            &mut run.wars,
            &mut run.diplomacy,
            &mut run.nations,
            "434",
            true,
            day,
        )
        .unwrap();
        let recap = run.wars.aftermath.recap.as_ref().expect("summary");
        assert_eq!((recap.enemy.as_str(), recap.days), ("434", 40));
        assert!(recap.cost_b > 0.0 && recap.forces_lost > 0.0);
        assert!(run.wars.awaits_player());
    }

    #[test]
    fn older_saves_load_without_the_new_fields() {
        let mut wars = serde_json::to_value(ActiveWars::default()).unwrap();
        wars.as_object_mut().unwrap().remove("aftermath");
        for war in wars["fronts"].as_array_mut().unwrap() {
            war.as_object_mut().unwrap().remove("log").unwrap();
        }
        let wars: ActiveWars = serde_json::from_value(wars).unwrap();
        assert_eq!(wars.aftermath, Aftermath::default());
        assert!(!wars.awaits_player());

        let mut nation = serde_json::to_value(crate::economy::economy_for("380")).unwrap();
        nation
            .as_object_mut()
            .unwrap()
            .remove("treaty_flow_b")
            .unwrap();
        let nation: NationEconomy = serde_json::from_value(nation).unwrap();
        assert_eq!(nation.treaty_flow_b, 0.0);
    }

    /// Countries occupied in an older save get a garrison too.
    #[test]
    fn an_old_occupation_gets_a_record() {
        let mut run = won_against("434");
        sign(&mut run, TreatyTerm::Occupation).unwrap();
        run.wars.aftermath = Aftermath::default();
        run.advance(1);
        assert_eq!(run.wars.aftermath.held.len(), 1);
        let message = withdraw(
            &mut run.wars,
            &mut run.nations,
            &mut run.intel,
            "380",
            true,
            "434",
        );
        assert!(message.is_ok());
        assert!(!run.nation("434").under_foreign_control());
    }
}
