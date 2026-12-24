use crate::cabinet;
use crate::diplomacy::DiplomacyState;
use crate::economy::{player_iso, NationEconomy, SocialGroupId};
use crate::intel::IntelState;
use crate::war::{
    allocate_player_fronts, ceasefire_refusal, default_commit, ActiveWars, CampaignDirective,
    ReinforcementPriority, WarFront, WarPhase, PEACE_COST, WAR_DECLARE_COST,
};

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

#[allow(clippy::too_many_arguments)]
pub fn act(
    action: ForeignAction,
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    nations: &mut [NationEconomy],
    target_iso: &str,
    government: bool,
    day: u32,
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
            if nations[player_index].is_annexed() {
                return Err(format!(
                    "{} è un territorio annesso: non può dichiarare guerra.",
                    nations[player_index].name
                ));
            }
            if nations[target_index].under_foreign_control() {
                let holder = nations[target_index].controller_iso.clone();
                let holder_name = nations
                    .iter()
                    .find(|nation| nation.iso_num == holder)
                    .map(|nation| nation.name.clone())
                    .unwrap_or(holder);
                return Err(format!(
                    "{} è sotto controllo di {}. Dichiara guerra a quello Stato.",
                    nations[target_index].name, holder_name
                ));
            }
            if at_war {
                return Err(format!(
                    "Sei già in stato di guerra con {}.",
                    nations[target_index].name
                ));
            }
            if nations[player_index].political_capital < WAR_DECLARE_COST {
                return Err(format!(
                    "Capitale Politico insufficiente per dichiarare guerra (servono {:.0} punti, ne hai {:.0}).",
                    WAR_DECLARE_COST, nations[player_index].political_capital
                ));
            }
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - WAR_DECLARE_COST);
            cut_links(&mut nations[player_index], target_iso);
            cut_links(&mut nations[target_index], player);
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct - 10.0,
                0.0,
                100.0,
            ));
            nations[player_index].unrest_pct =
                round2(clamp(nations[player_index].unrest_pct + 8.0, 0.0, 100.0));
            nations[player_index].shift_groups(&[
                (SocialGroupId::Greens, -10.0),
                (SocialGroupId::Youth, -8.0),
                (SocialGroupId::MiddleClass, -5.0),
            ]);
            nations[target_index].stability_pct =
                round2(clamp(nations[target_index].stability_pct - 8.0, 0.0, 100.0));
            nations[player_index].war_count += 1.0;
            nations[target_index].war_count += 1.0;
            intel.set_relation_pair(player, target_iso, -100.0);
            wars.fronts.push(WarFront {
                attacker: player.to_string(),
                defender: target_iso.to_string(),
                start_day: day as i32,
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
            });
            for treaty in &mut diplomacy.treaties {
                if treaty.active
                    && ((treaty.a == player && treaty.b == target_iso)
                        || (treaty.b == player && treaty.a == target_iso))
                {
                    treaty.active = false;
                }
            }
            allocate_player_fronts(wars, player);
            Ok(format!(
                "Stato di guerra dichiarato contro {}. Costo: {:.0} Capitale Politico. Dirigi la campagna dalla sezione Guerra.",
                nations[target_index].name, WAR_DECLARE_COST
            ))
        }
        ForeignAction::ProposePeace => {
            if !at_war {
                return Err(format!(
                    "Non sei in guerra con {}.",
                    nations[target_index].name
                ));
            }
            if let Some(refusal) = ceasefire_refusal(wars, nations, player, target_iso) {
                return Err(refusal);
            }
            if nations[player_index].political_capital < PEACE_COST {
                return Err(format!(
                    "Capitale Politico insufficiente per negoziare la pace (servono {:.0} punti, ne hai {:.0}).",
                    PEACE_COST, nations[player_index].political_capital
                ));
            }
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - PEACE_COST);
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
            Ok(format!(
                "Trattato di pace firmato con {}! Le ostilità sono cessate.",
                nations[target_index].name
            ))
        }
    }
}

pub fn declare_war_news(day: u32, player: &str, target_iso: &str) -> crate::news::NewsDraft {
    let player_name = crate::economy::nation_name(player)
        .unwrap_or(player)
        .to_string();
    let target_name = crate::economy::nation_name(target_iso)
        .unwrap_or(target_iso)
        .to_string();
    crate::news::NewsDraft {
        day,
        category: "war",
        severity: "critical",
        title: format!("ULTIMA ORA: {player_name} dichiara guerra a {target_name}!"),
        body: format!(
            "Le borse crollano e i mercati energetici entrano in tensione dopo l’apertura delle ostilità tra {player_name} e {target_name}."
        ),
        nation_iso: String::new(),
    }
}

pub fn peace_news(day: u32, player: &str, target_iso: &str) -> crate::news::NewsDraft {
    let player_name = crate::economy::nation_name(player)
        .unwrap_or(player)
        .to_string();
    let target_name = crate::economy::nation_name(target_iso)
        .unwrap_or(target_iso)
        .to_string();
    crate::news::NewsDraft {
        day,
        category: "diplomacy",
        severity: "info",
        title: format!("PACE FIRMATA tra {player_name} e {target_name}"),
        body: "Cessate il fuoco immediato e rientro dell’emergenza bellica: sollievo sui mercati e nell’opinione pubblica.".into(),
        nation_iso: String::new(),
    }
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
            0,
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
            0,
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
            0,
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
            0,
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
            0,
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
            0,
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
            0,
        )
        .unwrap();
        assert_eq!(wars.fronts.len(), 2);
        assert_eq!(nation(&nations, "380").political_capital, 43.0);
        assert_eq!(intel.relation("380", "040"), -100.0);
        assert_eq!(nation(&nations, "380").stability_pct, 61.0);
        assert_eq!(nation(&nations, "380").unrest_pct, unrest + 8.0);
    }

    #[test]
    fn war_and_peace_news_items_match_web_categories() {
        let war = declare_war_news(7, "380", "040");
        assert_eq!(war.category, "war");
        assert_eq!(war.severity, "critical");
        assert!(war
            .title
            .starts_with("ULTIMA ORA: Italia dichiara guerra a Austria!"));
        assert!(war.body.contains("borse crollano"));
        let peace = peace_news(8, "380", "040");
        assert_eq!(peace.category, "diplomacy");
        assert_eq!(peace.severity, "info");
        assert_eq!(peace.title, "PACE FIRMATA tra Italia e Austria");
        assert!(peace.body.contains("Cessate il fuoco immediato"));
    }

    #[test]
    fn declare_war_and_peace_costs_match_war_and_diplomacy() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let index = nations
            .iter()
            .position(|nation| nation.iso_num == "380")
            .unwrap();
        nations[index].political_capital = 10.0;
        let err = act(
            ForeignAction::DeclareWar,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            7,
        )
        .expect_err("needs 25 CP");
        assert!(err.contains("25"));
        assert!(err.contains("10"));
        assert_eq!(wars.fronts.len(), 1);

        nations[index].political_capital = 40.0;
        let message = act(
            ForeignAction::DeclareWar,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            7,
        )
        .expect("declares war");
        assert!(message.contains("25"));
        assert_eq!(nations[index].political_capital, 15.0);
        let front = wars.fronts.last().expect("new front");
        assert_eq!(front.start_day, 7);
        assert_eq!(front.phase, WarPhase::Fighting);
        assert_eq!(front.attacker_directive, CampaignDirective::Limited);
        assert_eq!(front.attacker_priority, ReinforcementPriority::Auto);
        assert_eq!(front.attacker_commit, default_commit());

        nations[index].political_capital = 5.0;
        let err = act(
            ForeignAction::ProposePeace,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            8,
        )
        .expect_err("needs 10 CP");
        assert!(err.contains("10"));
        assert_eq!(wars.fronts.len(), 2);

        nations[index].political_capital = 20.0;
        let message = act(
            ForeignAction::ProposePeace,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            8,
        )
        .expect("signs peace");
        assert!(message.contains("Trattato di pace firmato"));
        assert_eq!(nations[index].political_capital, 10.0);
        assert_eq!(wars.fronts.len(), 1);
        assert_eq!(intel.relation("380", "040"), -35.0);
        assert_eq!(intel.relation("040", "380"), -35.0);
    }
}
