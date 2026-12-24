use crate::cabinet;
use crate::diplomacy::DiplomacyState;
use crate::economy::{player_iso, NationEconomy, SocialGroupId};
use crate::intel::IntelState;
use crate::war::{ActiveWars, ForceCommit, WarFront};

/// Player foreign actions. shortcut: split sanction instruments and the EU federation meter stay out
#[derive(Clone, Copy)]
pub enum ForeignAction {
    Improve,
    Denounce,
    TradeDeal,
    EnergyDeal,
    Alliance,
    Sanction,
    LiftSanction,
    Aid,
    DeclareWar,
    ProposePeace,
}

impl ForeignAction {
    pub fn title(self) -> &'static str {
        match self {
            Self::Improve => "Migliora",
            Self::Denounce => "Condanna",
            Self::TradeDeal => "Accordo commerciale",
            Self::EnergyDeal => "Accordo energetico",
            Self::Alliance => "Alleanza",
            Self::Sanction => "Sanziona",
            Self::LiftSanction => "Revoca sanzioni",
            Self::Aid => "Aiuti",
            Self::DeclareWar => "Dichiara guerra",
            Self::ProposePeace => "Pace",
        }
    }

    pub const ALL: [Self; 10] = [
        Self::Improve,
        Self::Denounce,
        Self::TradeDeal,
        Self::EnergyDeal,
        Self::Alliance,
        Self::Sanction,
        Self::LiftSanction,
        Self::Aid,
        Self::DeclareWar,
        Self::ProposePeace,
    ];
}

pub fn act(
    action: ForeignAction,
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    nations: &mut [NationEconomy],
    target_iso: &str,
    government: bool,
) -> Result<String, String> {
    let player = player_iso();
    if target_iso == player {
        return Err("Non puoi agire sulla tua nazione".into());
    }
    if !government {
        return Err("Solo il governo gestisce la politica estera".into());
    }
    let player_index = index_of(nations, player).ok_or("Nazione giocatore assente")?;
    let target_index = index_of(nations, target_iso).ok_or("Nazione non trovata")?;
    let relation = intel.relation(player, target_iso);
    let at_war = wars.at_war(player, target_iso);
    let sanctioning = intel.sanctions_against(player, target_iso);
    let sanctioned = intel.sanctions_against(target_iso, player);
    match action {
        ForeignAction::Improve => {
            if at_war {
                return Err("Sei in guerra: serve prima la pace".into());
            }
            spend(nations, player_index, 5.0)?;
            let gain = js_round(14.0 * diplomacy_mult(&nations[player_index]));
            let next = clamp(relation + gain, -100.0, 100.0);
            intel.set_relation_pair(player, target_iso, next);
            Ok(format!("Relazioni {next:.0}"))
        }
        ForeignAction::Denounce => {
            spend(nations, player_index, 4.0)?;
            let next = clamp(relation - 22.0, -100.0, 100.0);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 1.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, next);
            Ok(format!("Relazioni {next:.0}"))
        }
        ForeignAction::TradeDeal => {
            if at_war || sanctioning || sanctioned {
                return Err("Guerra o sanzioni bloccano l'accordo".into());
            }
            if nations[player_index].trades_with(target_iso) {
                return Err("Accordo commerciale gia attivo".into());
            }
            if relation < 20.0 {
                return Err("Servono relazioni almeno +20".into());
            }
            spend(nations, player_index, 10.0)?;
            nations[player_index].add_trade_partner(target_iso);
            nations[target_index].add_trade_partner(player);
            nations[player_index].shift_groups(&[
                (SocialGroupId::Business, 3.0),
                (SocialGroupId::Workers, 1.0),
            ]);
            intel.set_relation_pair(player, target_iso, clamp(relation + 10.0, -100.0, 100.0));
            Ok("Accordo commerciale firmato".into())
        }
        ForeignAction::EnergyDeal => {
            if at_war || sanctioning || sanctioned {
                return Err("Guerra o sanzioni bloccano l'accordo".into());
            }
            if nations[player_index]
                .energy_partner_isos()
                .iter()
                .any(|iso| iso == target_iso)
            {
                return Err("Partenariato energetico gia attivo".into());
            }
            if relation < 25.0 {
                return Err("Servono relazioni almeno +25".into());
            }
            if nations[player_index].treasury_b <= -30.0 {
                return Err("Cassa insufficiente".into());
            }
            spend(nations, player_index, 12.0)?;
            nations[player_index].treasury_b = round2(nations[player_index].treasury_b - 2.0);
            nations[player_index].add_energy_partner(target_iso);
            nations[target_index].add_energy_partner(player);
            nations[player_index].shift_groups(&[
                (SocialGroupId::Business, 2.0),
                (SocialGroupId::Workers, 2.0),
            ]);
            intel.set_relation_pair(player, target_iso, clamp(relation + 8.0, -100.0, 100.0));
            Ok("Accordo energetico firmato".into())
        }
        ForeignAction::Alliance => {
            if at_war || sanctioning || sanctioned {
                return Err("Guerra o sanzioni bloccano l'alleanza".into());
            }
            if relation < 60.0 {
                return Err("Servono relazioni almeno +60".into());
            }
            spend(nations, player_index, 18.0)?;
            let player_alliances = nations[player_index].alliances.clone();
            let target_alliances = nations[target_index].alliances.clone();
            let target_exclusive = target_alliances
                .iter()
                .find(|id| !player_alliances.iter().any(|have| have == *id))
                .cloned();
            let player_exclusive = player_alliances
                .iter()
                .find(|id| !target_alliances.iter().any(|have| have == *id))
                .cloned();
            let shared = player_alliances
                .iter()
                .any(|id| target_alliances.iter().any(|have| have == id));
            if let Some(id) = target_exclusive {
                nations[player_index].add_alliance(&id);
            } else if let Some(id) = player_exclusive {
                nations[target_index].add_alliance(&id);
            } else if shared && nations[player_index].trades_with(target_iso) {
                nations[player_index].political_capital =
                    round2(nations[player_index].political_capital + 18.0);
                return Err("Siete gia pienamente alleati".into());
            }
            nations[player_index].add_trade_partner(target_iso);
            nations[target_index].add_trade_partner(player);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 2.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, clamp(relation + 15.0, -100.0, 100.0));
            Ok("Alleanza firmata".into())
        }
        ForeignAction::Sanction => {
            if sanctioning {
                return Err("Sanzioni gia attive".into());
            }
            spend(nations, player_index, 8.0)?;
            intel.add_sanction(player, target_iso);
            nations[target_index].add_sanctioned_by();
            nations[player_index].remove_trade_partner(target_iso);
            nations[target_index].remove_trade_partner(player);
            nations[player_index].remove_energy_partner(target_iso);
            nations[target_index].remove_energy_partner(player);
            intel.set_relation_pair(player, target_iso, clamp(relation - 35.0, -100.0, 100.0));
            Ok("Sanzioni imposte".into())
        }
        ForeignAction::LiftSanction => {
            if !sanctioning {
                return Err("Nessuna sanzione da revocare".into());
            }
            spend(nations, player_index, 5.0)?;
            intel.remove_sanction(player, target_iso);
            nations[target_index].remove_sanctioned_by();
            intel.set_relation_pair(player, target_iso, clamp(relation + 15.0, -100.0, 100.0));
            Ok("Sanzioni revocate".into())
        }
        ForeignAction::Aid => {
            if at_war {
                return Err("Niente aiuti durante una guerra".into());
            }
            if nations[player_index].treasury_b <= -25.0 {
                return Err("Cassa insufficiente".into());
            }
            spend(nations, player_index, 4.0)?;
            nations[player_index].treasury_b = round2(nations[player_index].treasury_b - 4.0);
            nations[target_index].treasury_b = round2(nations[target_index].treasury_b + 4.0);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 1.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, clamp(relation + 24.0, -100.0, 100.0));
            Ok("Aiuti inviati".into())
        }
        ForeignAction::DeclareWar => {
            if nations[player_index].annexed {
                return Err("Un territorio annesso non dichiara guerra".into());
            }
            if nations[target_index].occupied
                && nations[target_index].controller_iso != nations[target_index].iso_num
            {
                return Err("Dichiara guerra allo Stato occupante".into());
            }
            if at_war {
                return Err("Sei gia in guerra".into());
            }
            spend(nations, player_index, 25.0)?;
            cut_links(&mut nations[player_index], target_iso);
            cut_links(&mut nations[target_index], player);
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct - 10.0,
                0.0,
                100.0,
            ));
            nations[player_index].unrest_pct =
                round2(clamp(nations[player_index].unrest_pct + 8.0, 0.0, 100.0));
            nations[target_index].stability_pct =
                round2(clamp(nations[target_index].stability_pct - 8.0, 0.0, 100.0));
            nations[player_index].war_count += 1.0;
            nations[target_index].war_count += 1.0;
            intel.set_relation_pair(player, target_iso, -100.0);
            wars.fronts.push(WarFront {
                attacker: player.to_string(),
                defender: target_iso.to_string(),
                intensity: 65.0,
                attacker_progress: 0.0,
                attacker_commit: ForceCommit {
                    land: 54.0,
                    air: 41.0,
                    sea: 27.0,
                },
                defender_commit: ForceCommit {
                    land: 54.0,
                    air: 41.0,
                    sea: 27.0,
                },
                capitulated: false,
                winner: String::new(),
                loser: String::new(),
            });
            for treaty in &mut diplomacy.treaties {
                if treaty.active
                    && ((treaty.a == player && treaty.b == target_iso)
                        || (treaty.b == player && treaty.a == target_iso))
                {
                    treaty.active = false;
                }
            }
            Ok("Guerra dichiarata".into())
        }
        ForeignAction::ProposePeace => {
            if !at_war {
                return Err("Non sei in guerra".into());
            }
            if let Some(refusal) = ceasefire_refusal(wars, nations, target_iso) {
                return Err(refusal);
            }
            spend(nations, player_index, 10.0)?;
            nations[player_index].war_exhaustion =
                round2((nations[player_index].war_exhaustion - 20.0).max(0.0));
            nations[target_index].war_exhaustion =
                round2((nations[target_index].war_exhaustion - 20.0).max(0.0));
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 6.0, 0.0, 100.0));
            nations[player_index].unrest_pct =
                round2(clamp(nations[player_index].unrest_pct - 8.0, 0.0, 100.0));
            nations[target_index].stability_pct =
                round2(clamp(nations[target_index].stability_pct + 6.0, 0.0, 100.0));
            nations[player_index].war_count = (nations[player_index].war_count - 1.0).max(0.0);
            nations[target_index].war_count = (nations[target_index].war_count - 1.0).max(0.0);
            nations[player_index].shift_groups(&[
                (SocialGroupId::MiddleClass, 5.0),
                (SocialGroupId::Youth, 6.0),
                (SocialGroupId::Business, 4.0),
            ]);
            intel.set_relation_pair(player, target_iso, -35.0);
            wars.fronts.retain(|war| {
                !((war.attacker == player && war.defender == target_iso)
                    || (war.attacker == target_iso && war.defender == player))
            });
            Ok("Pace firmata".into())
        }
    }
}

fn ceasefire_refusal(
    wars: &ActiveWars,
    nations: &[NationEconomy],
    target_iso: &str,
) -> Option<String> {
    let player = player_iso();
    let war = wars.fronts.iter().find(|war| {
        (war.attacker == player && war.defender == target_iso)
            || (war.attacker == target_iso && war.defender == player)
    })?;
    if war.capitulated {
        return Some("La guerra e gia decisa".into());
    }
    let progress = if war.attacker == player {
        war.attacker_progress
    } else {
        -war.attacker_progress
    };
    let opponent = nations.iter().find(|nation| nation.iso_num == target_iso)?;
    if progress < -20.0 && opponent.war_exhaustion < 55.0 {
        return Some("Il rivale rifiuta la pace".into());
    }
    None
}

fn diplomacy_mult(nation: &NationEconomy) -> f64 {
    clamp(1.0 + cabinet::diplomacy_bonus(nation), 0.75, 1.45)
}

fn spend(nations: &mut [NationEconomy], index: usize, cost: f64) -> Result<(), String> {
    if nations[index].political_capital < cost {
        return Err(format!("Servono {cost:.0} CP"));
    }
    nations[index].political_capital = round2(nations[index].political_capital - cost);
    Ok(())
}

fn cut_links(nation: &mut NationEconomy, iso: &str) {
    nation.remove_trade_partner(iso);
    nation.remove_energy_partner(iso);
}

fn index_of(nations: &[NationEconomy], iso: &str) -> Option<usize> {
    nations.iter().position(|nation| nation.iso_num == iso)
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
    use crate::economy::{economy_for, world_isos};

    fn world() -> (IntelState, ActiveWars, DiplomacyState, Vec<NationEconomy>) {
        (
            IntelState::default(),
            ActiveWars::default(),
            DiplomacyState::default(),
            world_isos()
                .map(|iso| economy_for(iso).expect(iso))
                .collect(),
        )
    }

    fn nation<'a>(nations: &'a [NationEconomy], iso: &str) -> &'a NationEconomy {
        nations
            .iter()
            .find(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    #[test]
    fn italy_foreign_actions_match_typescript() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::Improve,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "756",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "756"), 96.0);
        assert_eq!(nation(&nations, "380").political_capital, 63.0);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::Denounce,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "643",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "643"), -96.0);
        assert_eq!(nation(&nations, "380").political_capital, 64.0);
        assert_eq!(nation(&nations, "380").stability_pct, 72.0);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::Aid,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "804",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "804"), 100.0);
        assert_eq!(nation(&nations, "380").treasury_b, 14.84);
        assert_eq!(nation(&nations, "804").treasury_b, 6.76);
        assert_eq!(nation(&nations, "380").stability_pct, 72.0);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::TradeDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "100"), 78.0);
        assert_eq!(nation(&nations, "380").political_capital, 58.0);
        assert_eq!(nation(&nations, "380").approval_pct, 50.24);
        assert_eq!(nation(&nations, "380").partner_isos().len(), 9);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::EnergyDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "100"), 76.0);
        assert_eq!(nation(&nations, "380").political_capital, 56.0);
        assert_eq!(nation(&nations, "380").treasury_b, 16.84);
        assert_eq!(nation(&nations, "380").approval_pct, 50.35);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            ForeignAction::Sanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
        )
        .unwrap();
        assert_eq!(intel.relation("380", "100"), 33.0);
        assert_eq!(nation(&nations, "380").political_capital, 60.0);
        assert!(intel.sanctions_against("380", "100"));

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let unrest = nation(&nations, "380").unrest_pct;
        act(
            ForeignAction::DeclareWar,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
        )
        .unwrap();
        assert_eq!(wars.fronts.len(), 2);
        assert_eq!(nation(&nations, "380").political_capital, 43.0);
        assert_eq!(intel.relation("380", "040"), -100.0);
        assert_eq!(nation(&nations, "380").stability_pct, 61.0);
        assert_eq!(nation(&nations, "380").unrest_pct, unrest + 8.0);
    }
}
