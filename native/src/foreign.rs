use crate::cabinet;
use crate::diplomacy::DiplomacyState;
use crate::economy::{player_iso, NationEconomy, SocialGroupId};
use crate::intel::{IntelState, SanctionInstrument};
use crate::news::NewsDraft;
use crate::war::{
    allocate_player_fronts, ceasefire_refusal, default_commit, ActiveWars, CampaignDirective,
    ReinforcementPriority, WarFront, WarPhase, PEACE_COST, WAR_DECLARE_COST,
};

/// Player foreign actions, including EU federation push (web `diplomacy.ts:9-20`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    PushEuFederation,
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
            Self::PushEuFederation => "Vertice Federazione Europea",
        }
    }

    pub const ALL: [Self; 11] = [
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
        Self::PushEuFederation,
    ];
}

/// Action result with structured news drafts (web `commit` prepends news).
#[derive(Debug, Clone, PartialEq)]
pub struct ActOutcome {
    pub message: String,
    pub news: Vec<NewsDraft>,
}

/// Backwards-compatible test entry point; instruments default to the web
/// behaviour (all three packages for `sanction`).
#[cfg(test)]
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
    act_detailed(
        action, intel, wars, diplomacy, nations, target_iso, government, day, None,
    )
    .map(|outcome| outcome.message)
}

/// Web `performDiplomaticAction` with `options.instruments` and news drafts.
#[allow(clippy::too_many_arguments)]
pub fn act_detailed(
    action: ForeignAction,
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    nations: &mut [NationEconomy],
    target_iso: &str,
    government: bool,
    day: u32,
    instruments: Option<&[SanctionInstrument]>,
) -> Result<ActOutcome, String> {
    let player = player_iso();
    if target_iso == player {
        return Err(
            "Non puoi intraprendere azioni diplomatiche verso la tua stessa nazione.".into(),
        );
    }
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica gestisce la politica estera.".into(),
        );
    }
    let player_index = index_of(nations, player).ok_or("Nazione giocatore assente")?;
    let target_index = index_of(nations, target_iso).ok_or("Nazione non trovata")?;
    let relation = intel.relation(player, target_iso);
    let at_war = wars.at_war(player, target_iso);
    let sanctioning = intel.sanctions_against(player, target_iso);
    let sanctioned = intel.sanctions_against(target_iso, player);
    let completed = |message: String| {
        Ok(ActOutcome {
            message,
            news: Vec::new(),
        })
    };
    match action {
        ForeignAction::Improve => {
            if at_war {
                return Err("Sei in guerra: serve prima la pace".into());
            }
            spend(nations, player_index, 5.0)?;
            let gain = js_round(14.0 * diplomacy_mult(&nations[player_index]));
            let next = clamp(relation + gain, -100.0, 100.0);
            intel.set_relation_pair(player, target_iso, next);
            completed(format!("Relazioni {next:.0}"))
        }
        ForeignAction::Denounce => {
            spend(nations, player_index, 4.0)?;
            let next = clamp(relation - 22.0, -100.0, 100.0);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 1.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, next);
            completed(format!("Relazioni {next:.0}"))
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
            let has_treaty = diplomacy.treaties.iter().any(|treaty| {
                treaty.active
                    && treaty.kind == crate::diplomacy::TreatyKind::PreferentialTrade
                    && ((treaty.a == player && treaty.b == target_iso)
                        || (treaty.a == target_iso && treaty.b == player))
            });
            if !has_treaty {
                diplomacy.treaties.insert(
                    0,
                    crate::diplomacy::Treaty {
                        kind: crate::diplomacy::TreatyKind::PreferentialTrade,
                        a: player.to_string(),
                        b: target_iso.to_string(),
                        level: 1,
                        expires_day: day + 720,
                        active: true,
                    },
                );
            }
            completed("Accordo commerciale firmato".into())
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
            let has_treaty = diplomacy.treaties.iter().any(|treaty| {
                treaty.active
                    && treaty.kind == crate::diplomacy::TreatyKind::EnergyCorridor
                    && ((treaty.a == player && treaty.b == target_iso)
                        || (treaty.a == target_iso && treaty.b == player))
            });
            if !has_treaty {
                diplomacy.treaties.insert(
                    0,
                    crate::diplomacy::Treaty {
                        kind: crate::diplomacy::TreatyKind::EnergyCorridor,
                        a: player.to_string(),
                        b: target_iso.to_string(),
                        level: 1,
                        expires_day: day + 720,
                        active: true,
                    },
                );
            }
            completed("Accordo energetico firmato".into())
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
            completed("Alleanza firmata".into())
        }
        ForeignAction::Sanction => {
            let requested: Vec<SanctionInstrument> = match instruments {
                Some(list) if !list.is_empty() => {
                    let mut filtered = Vec::new();
                    for item in list {
                        if !filtered.contains(item) {
                            filtered.push(*item);
                        }
                    }
                    filtered
                }
                _ => SanctionInstrument::ALL.to_vec(),
            };
            let current = if sanctioning {
                intel.instruments_from(player, target_iso)
            } else {
                Vec::new()
            };
            let added: Vec<SanctionInstrument> = requested
                .into_iter()
                .filter(|item| !current.contains(item))
                .collect();
            let target_name = nations[target_index].name.clone();
            let player_name = nations[player_index].name.clone();
            if added.is_empty() {
                return Err(format!(
                    "Queste sanzioni sono già attive contro {target_name}."
                ));
            }
            let cost = if sanctioning { 4.0 } else { 8.0 };
            if nations[player_index].political_capital < cost {
                return Err(format!(
                    "Capitale Politico insufficiente (servono {cost:.0} punti)."
                ));
            }
            let mut next_instruments = current;
            next_instruments.extend(added.iter().copied());
            let cut_trade = added.contains(&SanctionInstrument::Trade);
            let cut_energy = added.contains(&SanctionInstrument::Energy);
            let next_rel = clamp(
                relation - if sanctioning { 8.0 } else { 35.0 },
                -100.0,
                100.0,
            );
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - cost);
            intel.add_sanction(player, target_iso);
            intel.set_sanction_instruments(player, target_iso, &next_instruments);
            if cut_trade {
                nations[player_index].remove_trade_partner(target_iso);
                nations[target_index].remove_trade_partner(player);
            }
            if cut_energy {
                nations[player_index].remove_energy_partner(target_iso);
                nations[target_index].remove_energy_partner(player);
            }
            if !sanctioning {
                nations[target_index].add_sanctioned_by();
            }
            intel.set_relation_pair(player, target_iso, next_rel);
            apply_sanction_pressure(intel, nations);
            let labels = added
                .iter()
                .map(|item| item.plural_label())
                .collect::<Vec<_>>()
                .join(", ");
            let message = format!("Sanzioni {labels} imposte contro {target_name}.");
            let news = NewsDraft {
                day,
                category: "diplomacy",
                severity: "warning",
                title: format!("{player_name} impone sanzioni {labels} a {target_name}"),
                body: format!(
                    "Il pacchetto colpisce {labels}. Gli strumenti già attivi restano in vigore."
                ),
                nation_iso: target_iso.to_string(),
            };
            Ok(ActOutcome {
                message,
                news: vec![news],
            })
        }
        ForeignAction::LiftSanction => {
            let target_name = nations[target_index].name.clone();
            let player_name = nations[player_index].name.clone();
            if !sanctioning {
                return Err(format!(
                    "Non ci sono sanzioni attive da revocare contro {target_name}."
                ));
            }
            let cost = 5.0;
            if nations[player_index].political_capital < cost {
                return Err(format!(
                    "Capitale Politico insufficiente (servono {cost:.0} punti)."
                ));
            }
            let next_rel = clamp(relation + 15.0, -100.0, 100.0);
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - cost);
            intel.remove_sanction(player, target_iso);
            nations[target_index].remove_sanctioned_by();
            intel.set_relation_pair(player, target_iso, next_rel);
            apply_sanction_pressure(intel, nations);
            let news = NewsDraft {
                day,
                category: "diplomacy",
                severity: "info",
                title: format!("{player_name} revoca le sanzioni verso {target_name}"),
                body: "Segnale di apertura sui mercati internazionali: riprendono i contatti commerciali tra i due Paesi.".into(),
                nation_iso: target_iso.to_string(),
            };
            Ok(ActOutcome {
                message: format!("Sanzioni contro {target_name} revocate."),
                news: vec![news],
            })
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
            completed("Aiuti inviati".into())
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
            completed(format!(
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
            completed(format!(
                "Trattato di pace firmato con {}! Le ostilità sono cessate.",
                nations[target_index].name
            ))
        }
        ForeignAction::PushEuFederation => {
            let target_name = nations[target_index].name.clone();
            let player_name = nations[player_index].name.clone();
            let cost = 14.0;
            if diplomacy.eu_federated {
                return Err("Gli Stati Uniti d’Europa sono già stati proclamati!".into());
            }
            if !nations[player_index].has_alliance("UE")
                || !nations[target_index].has_alliance("UE")
            {
                return Err(
                    "Entrambe le nazioni devono appartenere all’Unione Europea per spingere la Federazione."
                        .into(),
                );
            }
            if at_war || sanctioning || sanctioned {
                return Err(format!(
                    "Impossibile negoziare l’integrazione europea con {target_name} durante conflitti o sanzioni."
                ));
            }
            if relation < 55.0 {
                return Err(format!(
                    "Servono relazioni almeno a +55 con {target_name} per un vertice federale UE (attuali: {relation:.0})."
                ));
            }
            if nations[player_index].political_capital < cost {
                return Err(format!(
                    "Capitale Politico insufficiente (servono {cost:.0} punti)."
                ));
            }
            let progress_gain = if relation >= 80.0 { 15.0 } else { 12.0 };
            let next_progress = round2(clamp(
                diplomacy.eu_federation_progress + progress_gain,
                0.0,
                100.0,
            ));
            let next_rel = clamp(relation + 8.0, -100.0, 100.0);
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - cost);
            nations[player_index].add_trade_partner(target_iso);
            nations[target_index].add_trade_partner(player);
            nations[player_index]
                .shift_groups(&[(SocialGroupId::Youth, 3.0), (SocialGroupId::Business, 2.0)]);
            intel.set_relation_pair(player, target_iso, next_rel);
            diplomacy.eu_federation_progress = next_progress;
            let reached = next_progress >= 100.0;
            let mut news = Vec::new();
            if reached {
                if let Some(milestone) =
                    crate::politics::apply_eu_federation_milestone(diplomacy, nations, day)
                {
                    news.push(milestone);
                }
            } else {
                news.push(NewsDraft {
                    day,
                    category: "diplomacy",
                    severity: "info",
                    title: format!(
                        "Vertice per la Federazione Europea: intesa {player_name}–{target_name}"
                    ),
                    body: format!(
                        "Nuovo passo avanti verso gli Stati Uniti d’Europa (avanzamento: {}%).",
                        js_round(next_progress)
                    ),
                    nation_iso: target_iso.to_string(),
                });
            }
            let message = if reached {
                "Traguardo storico raggiunto (100%)! Proclamati gli Stati Uniti d’Europa!"
                    .to_string()
            } else {
                format!(
                    "Vertice bilaterale con {target_name} riuscito: Federazione Europea al {}% (+{progress_gain:.0}%).",
                    js_round(next_progress)
                )
            };
            Ok(ActOutcome { message, news })
        }
    }
}

/// Recompute per-instrument pressure right after sanction/lift actions
/// (web `withSanctionPressure` normally runs at the next day tick; native
/// keeps derived fields coherent immediately as well).
fn apply_sanction_pressure(intel: &IntelState, nations: &mut [NationEconomy]) {
    for nation in nations.iter_mut() {
        let (trade, finance, energy) = intel.sanction_pressure(&nation.iso_num);
        nation.set_sanction_pressure(trade, finance, energy);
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
    fn legacy_trade_and_energy_deals_sync_unified_treaties() {
        use crate::diplomacy::{Treaty, TreatyKind};

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let before_trade = diplomacy.treaties.len();
        let outcome = act_detailed(
            ForeignAction::TradeDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
            7,
            None,
        )
        .expect("trade deal");
        assert!(outcome.message.contains("Accordo commerciale"));
        let trade_treaties: Vec<&Treaty> = diplomacy
            .treaties
            .iter()
            .filter(|treaty| {
                treaty.active
                    && treaty.kind == TreatyKind::PreferentialTrade
                    && ((treaty.a == "380" && treaty.b == "100")
                        || (treaty.a == "100" && treaty.b == "380"))
            })
            .collect();
        assert_eq!(trade_treaties.len(), 1);
        assert_eq!(trade_treaties[0].level, 1);
        assert_eq!(trade_treaties[0].expires_day, 7 + 720);
        assert_eq!(diplomacy.treaties[0].kind, TreatyKind::PreferentialTrade);
        assert_eq!(diplomacy.treaties.len(), before_trade + 1);

        // An already active pair treaty is not duplicated (either signatory order).
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        diplomacy.treaties.insert(
            0,
            Treaty {
                kind: TreatyKind::PreferentialTrade,
                a: "100".into(),
                b: "380".into(),
                level: 2,
                expires_day: 999,
                active: true,
            },
        );
        let before_len = diplomacy.treaties.len();
        act_detailed(
            ForeignAction::TradeDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
            7,
            None,
        )
        .expect("trade deal duplicate guard");
        assert_eq!(diplomacy.treaties.len(), before_len);
        assert_eq!(
            diplomacy
                .treaties
                .iter()
                .filter(|treaty| treaty.active
                    && treaty.kind == TreatyKind::PreferentialTrade
                    && ((treaty.a == "380" && treaty.b == "100")
                        || (treaty.a == "100" && treaty.b == "380")))
                .count(),
            1
        );

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let before_energy = diplomacy.treaties.len();
        let outcome = act_detailed(
            ForeignAction::EnergyDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
            7,
            None,
        )
        .expect("energy deal");
        assert!(outcome.message.contains("Accordo energetico"));
        let energy_treaty = diplomacy
            .treaties
            .iter()
            .find(|treaty| {
                treaty.active
                    && treaty.kind == TreatyKind::EnergyCorridor
                    && ((treaty.a == "380" && treaty.b == "100")
                        || (treaty.a == "100" && treaty.b == "380"))
            })
            .expect("energy corridor treaty");
        assert_eq!(energy_treaty.level, 1);
        assert_eq!(energy_treaty.expires_day, 7 + 720);
        assert_eq!(diplomacy.treaties[0].kind, TreatyKind::EnergyCorridor);
        assert_eq!(diplomacy.treaties.len(), before_energy + 1);

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        diplomacy.treaties.insert(
            0,
            Treaty {
                kind: TreatyKind::EnergyCorridor,
                a: "380".into(),
                b: "100".into(),
                level: 3,
                expires_day: 1200,
                active: true,
            },
        );
        let before_len = diplomacy.treaties.len();
        act_detailed(
            ForeignAction::EnergyDeal,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "100",
            true,
            7,
            None,
        )
        .expect("energy deal duplicate guard");
        assert_eq!(diplomacy.treaties.len(), before_len);
        assert_eq!(
            diplomacy
                .treaties
                .iter()
                .filter(|treaty| treaty.active
                    && treaty.kind == TreatyKind::EnergyCorridor
                    && ((treaty.a == "380" && treaty.b == "100")
                        || (treaty.a == "100" && treaty.b == "380")))
                .count(),
            1
        );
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

#[cfg(test)]
mod b3_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};
    use crate::war::{ActiveWars, WarFront, WarPhase};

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

    fn group(nation: &NationEconomy, id: SocialGroupId) -> f64 {
        nation
            .social_groups
            .iter()
            .find(|group| group.id == id)
            .expect("group")
            .approval
    }

    fn index(nations: &[NationEconomy], iso: &str) -> usize {
        nations
            .iter()
            .position(|nation| nation.iso_num == iso)
            .expect(iso)
    }

    #[test]
    fn push_eu_federation_gain_and_milestone_match_web() {
        // Rel >= 80 gives +15 and progress news (no milestone yet).
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let italy_index = index(&nations, "380");
        nations[italy_index].political_capital = 60.0;
        intel.set_relation_pair("380", "250", 85.0);
        let outcome = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .expect("push eu");
        assert_eq!(diplomacy.eu_federation_progress, 37.0);
        assert!(!diplomacy.eu_federated);
        assert!(outcome
            .message
            .contains("Federazione Europea al 37% (+15%)"));
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(
            outcome.news[0].title,
            "Vertice per la Federazione Europea: intesa Italia–Francia"
        );
        assert!(outcome.news[0].body.contains("avanzamento: 37%"));
        assert_eq!(intel.relation("380", "250"), 93.0);
        assert_eq!(nations[index(&nations, "380")].political_capital, 46.0);

        // Rel 70 gives +12 and reaching 100 triggers the milestone.
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        diplomacy.eu_federation_progress = 92.0;
        let italy_index = index(&nations, "380");
        nations[italy_index].political_capital = 60.0;
        intel.set_relation_pair("380", "250", 70.0);
        let player_index = index(&nations, "380");
        let target_index = index(&nations, "250");
        nations[player_index].remove_trade_partner("250");
        nations[target_index].remove_trade_partner("380");
        let us_before = nations[index(&nations, "840")].gdp_b;
        let outcome = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .expect("push eu milestone");
        assert_eq!(
            outcome.message,
            "Traguardo storico raggiunto (100%)! Proclamati gli Stati Uniti d’Europa!"
        );
        assert!(diplomacy.eu_federated);
        assert_eq!(diplomacy.eu_federation_progress, 100.0);
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(
            outcome.news[0].title,
            "EVENTO STORICO: Proclamati gli Stati Uniti d’Europa!"
        );
        assert_eq!(outcome.news[0].category, "diplomacy");
        assert_eq!(outcome.news[0].severity, "critical");
        assert!(outcome.news[0]
            .body
            .contains("Grazie alla spinta diplomatica guidata da Italia"));
        let italy = &nations[player_index];
        assert_eq!(italy.gdp_b, 2512.2);
        assert_eq!(italy.gdp_growth_pct, 2.1);
        assert_eq!(italy.spread_bps, 57.6);
        assert_eq!(italy.stability_pct, 85.0);
        assert_eq!(italy.unrest_pct, 14.0);
        assert_eq!(italy.treasury_b, 43.84);
        assert_eq!(italy.approval_pct, 56.61);
        assert_eq!(italy.political_capital, 46.0);
        assert_eq!(intel.relation("380", "250"), 78.0);
        assert_eq!(intel.relation("250", "380"), 78.0);
        assert!(italy.trades_with("250"));
        assert!(nations[target_index].trades_with("380"));
        assert_eq!(group(italy, SocialGroupId::Workers), 50.0);
        assert_eq!(group(italy, SocialGroupId::MiddleClass), 58.0);
        assert_eq!(group(italy, SocialGroupId::Business), 71.0);
        assert_eq!(group(italy, SocialGroupId::Retirees), 57.0);
        assert_eq!(group(italy, SocialGroupId::Youth), 57.0);
        assert_eq!(group(italy, SocialGroupId::Farmers), 57.0);
        assert_eq!(group(italy, SocialGroupId::Greens), 44.0);
        // Non-UE nations stay untouched by the milestone.
        assert_eq!(nations[index(&nations, "840")].gdp_b, us_before);
    }

    #[test]
    fn push_eu_federation_guards_match_web() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "840",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert!(err.contains("Entrambe le nazioni devono appartenere all’Unione Europea"));

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        intel.set_relation_pair("380", "250", 40.0);
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert!(err.contains("Servono relazioni almeno a +55"));

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let italy_index = index(&nations, "380");
        nations[italy_index].political_capital = 5.0;
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert_eq!(err, "Capitale Politico insufficiente (servono 14 punti).");

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "380",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert!(err.contains("stessa nazione"));

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        diplomacy.eu_federated = true;
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert_eq!(err, "Gli Stati Uniti d’Europa sono già stati proclamati!");

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        intel.add_sanction("380", "250");
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert!(err.contains("durante conflitti o sanzioni"));

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        wars.fronts.push(WarFront {
            attacker: "380".into(),
            defender: "250".into(),
            start_day: 0,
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
        let err = act_detailed(
            ForeignAction::PushEuFederation,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "250",
            true,
            0,
            None,
        )
        .unwrap_err();
        assert!(err.contains("durante conflitti o sanzioni"));
    }

    #[test]
    fn sanction_instruments_pressure_and_lift_match_web() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let player_index = index(&nations, "380");
        let target = "250";
        let target_index = index(&nations, target);
        assert!(nations[player_index].trades_with(target));
        assert!(nations[player_index]
            .energy_partner_isos()
            .iter()
            .any(|iso| iso == target));
        assert_eq!(intel.sanction_pressure(target), (1.0, 1.0, 1.0));

        let outcome = act_detailed(
            ForeignAction::Sanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            0,
            Some(&[SanctionInstrument::Trade]),
        )
        .expect("trade sanction");
        assert_eq!(
            outcome.message,
            "Sanzioni commerciali imposte contro Francia."
        );
        assert_eq!(
            intel.instruments_from("380", target),
            vec![SanctionInstrument::Trade]
        );
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(
            outcome.news[0].title,
            "Italia impone sanzioni commerciali a Francia"
        );
        assert!(outcome.news[0].body.contains(
            "Il pacchetto colpisce commerciali. Gli strumenti già attivi restano in vigore."
        ));
        assert_eq!(outcome.news[0].severity, "warning");
        assert_eq!(nations[player_index].political_capital, 60.0);
        assert_eq!(intel.relation("380", target), 35.0);
        assert_eq!(
            nations[target_index].sanction_pressure_values(),
            (2.0, 1.0, 1.0)
        );
        assert!(!nations[player_index].trades_with(target));
        assert!(nations[player_index]
            .energy_partner_isos()
            .iter()
            .any(|iso| iso == target));
        assert_eq!(intel.sanction_pressure(target), (2.0, 1.0, 1.0));
        assert_eq!(
            nations[target_index].sanction_pressure_values(),
            (2.0, 1.0, 1.0)
        );

        let outcome = act_detailed(
            ForeignAction::Sanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            0,
            Some(&[SanctionInstrument::Finance]),
        )
        .expect("finance sanction");
        assert_eq!(
            outcome.message,
            "Sanzioni finanziarie imposte contro Francia."
        );
        assert_eq!(
            intel.instruments_from("380", target),
            vec![SanctionInstrument::Trade, SanctionInstrument::Finance]
        );
        assert_eq!(nations[player_index].political_capital, 56.0);
        assert_eq!(intel.relation("380", target), 27.0);
        assert_eq!(intel.sanction_pressure(target), (2.0, 2.0, 1.0));
        assert_eq!(
            nations[target_index].sanction_pressure_values(),
            (2.0, 2.0, 1.0)
        );

        let err = act_detailed(
            ForeignAction::Sanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            0,
            Some(&[SanctionInstrument::Trade, SanctionInstrument::Finance]),
        )
        .unwrap_err();
        assert_eq!(err, "Queste sanzioni sono già attive contro Francia.");

        let outcome = act_detailed(
            ForeignAction::LiftSanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            0,
            None,
        )
        .expect("lift");
        assert_eq!(outcome.message, "Sanzioni contro Francia revocate.");
        assert_eq!(
            outcome.news[0].title,
            "Italia revoca le sanzioni verso Francia"
        );
        assert_eq!(outcome.news[0].severity, "info");
        assert_eq!(nations[player_index].political_capital, 51.0);
        assert_eq!(intel.relation("380", target), 42.0);
        assert!(!intel.sanctions_against("380", target));
        assert!(intel.instruments_from("380", target).is_empty());
        assert_eq!(intel.sanction_pressure(target), (1.0, 1.0, 1.0));
        assert!(!nations[player_index].trades_with(target));

        let err = act_detailed(
            ForeignAction::LiftSanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            0,
            None,
        )
        .unwrap_err();
        assert_eq!(
            err,
            "Non ci sono sanzioni attive da revocare contro Francia."
        );
    }

    #[test]
    fn default_sanction_applies_all_three_instruments() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let outcome = act_detailed(
            ForeignAction::Sanction,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            0,
            None,
        )
        .expect("all instruments");
        assert_eq!(
            intel.instruments_from("380", "040"),
            SanctionInstrument::ALL.to_vec()
        );
        assert_eq!(
            outcome.message,
            "Sanzioni commerciali, finanziarie, energetiche imposte contro Austria."
        );
        assert_eq!(
            outcome.news[0].title,
            "Italia impone sanzioni commerciali, finanziarie, energetiche a Austria"
        );
        assert_eq!(intel.sanction_pressure("040"), (1.0, 1.0, 1.0));
        assert_eq!(nations[index(&nations, "380")].political_capital, 60.0);
        assert_eq!(
            ForeignAction::PushEuFederation.title(),
            "Vertice Federazione Europea"
        );
    }
}
