use crate::cabinet;
use crate::diplomacy::DiplomacyState;
use crate::economy::{NationEconomy, SocialGroupId};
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
    player_iso: &str,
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
        player_iso, action, intel, wars, diplomacy, nations, target_iso, government, day, None,
    )
    .map(|outcome| outcome.message)
}

/// Web `performDiplomaticAction` with `options.instruments` and news drafts.
#[allow(clippy::too_many_arguments)]
pub fn act_detailed(
    player: &str,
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
    if action != ForeignAction::DeclareWar && nations[target_index].is_annexed() {
        return Err(format!(
            "{} è un territorio annesso e non conduce politica estera autonoma.",
            nations[target_index].name
        ));
    }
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
            spend(nations, player_index, IMPROVE_COST)?;
            let next = relation + improve_delta(relation, improve_gain(&nations[player_index]));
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
            if crate::diplomacy::are_allied(diplomacy, player, target_iso) {
                return Err(
                    "Siete già alleati: l’alleanza si rinnova dall’elenco dei trattati.".into(),
                );
            }
            let meta = crate::diplomacy::treaty_meta(crate::diplomacy::TreatyKind::Alliance);
            spend(nations, player_index, meta.political_cost)?;
            diplomacy.treaties.insert(
                0,
                crate::diplomacy::Treaty {
                    kind: crate::diplomacy::TreatyKind::Alliance,
                    a: player.to_string(),
                    b: target_iso.to_string(),
                    level: 1,
                    expires_day: day + meta.duration_days,
                    active: true,
                },
            );
            nations[player_index].add_trade_partner(target_iso);
            nations[target_index].add_trade_partner(player);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 2.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, clamp(relation + 15.0, -100.0, 100.0));
            let player_name = nations[player_index].name.clone();
            let target_name = nations[target_index].name.clone();
            let news = NewsDraft {
                day,
                category: "diplomacy",
                severity: "info",
                title: format!("{player_name} e {target_name} firmano un patto di alleanza"),
                body: format!(
                    "Patto fra i due Paesi, senza ingresso in alcun blocco: +15 relazioni, +2 stabilità e commercio aperto. Ogni mese: {}.",
                    meta.monthly_bonus_summary
                ),
                nation_iso: target_iso.to_string(),
            };
            Ok(ActOutcome {
                message: "Alleanza firmata".into(),
                news: vec![news],
            })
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
            intel.set_sanction_instruments(player, player, target_iso, &next_instruments);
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
            diplomacy.initiative.remember(
                target_iso,
                player,
                crate::initiative::MemoryKind::Sanctions,
                day,
            );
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
            intel.remove_sanction(player, player, target_iso);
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
            // Helping a belligerent follows the same rules as the war room.
            let side_taken = crate::war::in_active_war(wars, target_iso);
            let mut reaction = crate::war::AidReaction::default();
            if side_taken {
                if let Some(refusal) =
                    crate::war::aid_wait_refusal(diplomacy, &nations[target_index], day)
                {
                    return Err(refusal);
                }
                reaction = crate::war::aid_reaction(
                    player,
                    target_iso,
                    nations.iter(),
                    wars,
                    intel,
                    diplomacy,
                );
                let needed = 4.0 + reaction.cost_cp;
                if reaction.cost_cp > 0.0 && nations[player_index].political_capital < needed {
                    return Err(format!(
                        "Servono {needed:.0} CP: aiutare un aggressore ostile al nostro blocco ha un prezzo."
                    ));
                }
            }
            spend(nations, player_index, 4.0)?;
            let aid_b = crate::war::AidKind::Financial.cost_b(nations[player_index].gdp_b);
            nations[player_index].move_treasury(-aid_b);
            nations[target_index].move_treasury(aid_b);
            nations[player_index].stability_pct =
                round2(clamp(nations[player_index].stability_pct + 1.0, 0.0, 100.0));
            intel.set_relation_pair(player, target_iso, clamp(relation + 24.0, -100.0, 100.0));
            diplomacy.initiative.remember(
                target_iso,
                player,
                crate::initiative::MemoryKind::Aid,
                day,
            );
            if !side_taken {
                return completed("Aiuti inviati".into());
            }
            let kind = crate::war::AidKind::Financial;
            reaction.apply(kind, &mut nations[player_index], intel);
            diplomacy
                .aid_ready
                .insert(target_iso.to_string(), day + crate::war::AID_WAIT_DAYS);
            completed(format!(
                "Aiuti inviati. Reazioni: {}.",
                reaction.summary(kind)
            ))
        }
        ForeignAction::DeclareWar => {
            if let Some(refusal) = nations[player_index].occupation_refusal() {
                return Err(refusal);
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
            let left_blocs = break_shared_alliances(player, target_iso, nations, intel);
            let joined_allies = open_front(
                player, player, target_iso, nations, wars, intel, diplomacy, day,
            );
            let player_name = nations[player_index].name.clone();
            let target_name = nations[target_index].name.clone();
            let ally_names: Vec<String> = joined_allies
                .iter()
                .map(|iso| {
                    nations
                        .iter()
                        .find(|nation| nation.iso_num == *iso)
                        .map(|nation| nation.name.clone())
                        .unwrap_or_else(|| iso.clone())
                })
                .collect();
            let news = if ally_names.is_empty() {
                NewsDraft {
                    day,
                    category: "war",
                    severity: "critical",
                    title: format!("{player_name} dichiara guerra a {target_name}"),
                    body: format!(
                        "Aperto il fronte contro {target_name}. Dirigi la campagna dalla sezione Guerra."
                    ),
                    nation_iso: target_iso.to_string(),
                }
            } else {
                let joined_list = ally_names.join(", ");
                NewsDraft {
                    day,
                    category: "war",
                    severity: "critical",
                    title: format!(
                        "Guerra contro {target_name}: intervengono gli alleati ({joined_list})"
                    ),
                    body: format!(
                        "A seguito dell’attacco di {player_name} a {target_name}, {joined_list} entrano in conflitto come co-belligeranti in difesa del patto, tagliando trattati e rapporti commerciali."
                    ),
                    nation_iso: target_iso.to_string(),
                }
            };
            let ally_note = if ally_names.is_empty() {
                String::new()
            } else {
                format!(" Co-belligeranti in difesa: {}.", ally_names.join(", "))
            };
            let bloc_note = if left_blocs.is_empty() {
                String::new()
            } else {
                format!(" Esci da: {}.", left_blocs.join(", "))
            };
            Ok(ActOutcome {
                message: format!(
                    "Stato di guerra dichiarato contro {target_name}. Costo: {:.0} Capitale Politico.{bloc_note}{ally_note} Dirigi la campagna dalla sezione Guerra.",
                    WAR_DECLARE_COST
                ),
                news: std::iter::once(news)
                    .chain((!left_blocs.is_empty()).then(|| NewsDraft {
                        day,
                        category: "diplomacy",
                        severity: "critical",
                        title: format!("{player_name} fuori da {}", left_blocs.join(", ")),
                        body: format!(
                            "L’attacco all’alleato {target_name} rompe il patto: {player_name} esce da {} e i membri raffreddano i rapporti ({ALLY_ATTACK_RELATION:.0} relazioni).",
                            left_blocs.join(", ")
                        ),
                        nation_iso: player.to_string(),
                    }))
                    .collect(),
            })
        }
        ForeignAction::ProposePeace => {
            if !at_war {
                return Err(format!(
                    "Non sei in guerra con {}.",
                    nations[target_index].name
                ));
            }
            if let Some(refusal) = ceasefire_refusal(wars, nations, player, target_iso, day) {
                return Err(refusal);
            }
            if nations[player_index].political_capital < PEACE_COST {
                return Err(format!(
                    "Capitale Politico insufficiente per negoziare la pace (servono {:.0} punti, ne hai {:.0}).",
                    PEACE_COST, nations[player_index].political_capital
                ));
            }
            // Relief grows with the war fought: stopping at once earns nothing.
            let relief = wars
                .fronts
                .iter()
                .find(|war| {
                    (war.attacker == player && war.defender == target_iso)
                        || (war.attacker == target_iso && war.defender == player)
                })
                .map_or(0.0, |war| crate::war::peace_relief_share(war, day));
            nations[player_index].political_capital =
                round2(nations[player_index].political_capital - PEACE_COST);
            nations[player_index].war_exhaustion =
                round2((nations[player_index].war_exhaustion - 20.0 * relief).max(0.0));
            nations[target_index].war_exhaustion =
                round2((nations[target_index].war_exhaustion - 20.0 * relief).max(0.0));
            nations[player_index].stability_pct = round2(clamp(
                nations[player_index].stability_pct + 6.0 * relief,
                0.0,
                100.0,
            ));
            nations[player_index].unrest_pct = round2(clamp(
                nations[player_index].unrest_pct - 8.0 * relief,
                0.0,
                100.0,
            ));
            nations[target_index].stability_pct = round2(clamp(
                nations[target_index].stability_pct + 6.0 * relief,
                0.0,
                100.0,
            ));
            nations[player_index].war_count = (nations[player_index].war_count - 1.0).max(0.0);
            nations[target_index].war_count = (nations[target_index].war_count - 1.0).max(0.0);
            nations[player_index].shift_groups(&[
                (SocialGroupId::MiddleClass, 5.0 * relief),
                (SocialGroupId::Youth, 6.0 * relief),
                (SocialGroupId::Business, 4.0 * relief),
            ]);
            intel.set_relation_pair(player, target_iso, -35.0);
            let closed = wars.fronts.iter().find(|war| {
                (war.attacker == player && war.defender == target_iso)
                    || (war.attacker == target_iso && war.defender == player)
            });
            if let Some(war) = closed {
                let outcome = format!(
                    "Cessate il fuoco con {}: nessuna cessione e nessuna riparazione.",
                    nations[target_index].name
                );
                wars.aftermath.recap =
                    Some(crate::peace::recap(war, nations, player, day, outcome));
            }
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
                    crate::politics::apply_eu_federation_milestone(player, diplomacy, nations, day)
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

/// Political capital spent to ask a bloc for admission (#129).
pub const BLOC_JOIN_COST: f64 = 25.0;
/// Relations every member must have with the candidate: one below is a veto.
pub const BLOC_CONSENT_RELATION: f64 = 15.0;
const BLOC_MIN_STABILITY: f64 = 50.0;

/// Blocs a nation can ask to join.
pub const BLOCS: [&str; 7] = [
    "UE",
    "NATO",
    "G7",
    "BRICS+",
    "MERCOSUR",
    "ASEAN",
    "UA_AFRICA",
];

pub fn bloc_label(id: &str) -> &str {
    if id == "UA_AFRICA" {
        "Unione Africana"
    } else {
        id
    }
}

/// Requirements of a bloc for one candidate, shown as they are checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Admission {
    /// Geographic or economic area the bloc is open to.
    pub area: (String, bool),
    pub politics: Vec<(String, bool)>,
    pub members: usize,
    /// ISO codes of the members that say no.
    pub against: Vec<String>,
}

impl Admission {
    pub fn granted(&self) -> bool {
        self.area.1
            && self.politics.iter().all(|(_, met)| *met)
            && self.members > 0
            && self.against.is_empty()
    }
}

fn bloc_area(id: &str, nation: &NationEconomy) -> (String, bool) {
    let iso = nation.iso_num.as_str();
    let europe = nation.continent == "Europa";
    let (text, met) = match id {
        // Cyprus and Turkey are listed in Asia: one is a member, one a candidate.
        "UE" => ("Paese europeo", europe || ["196", "792"].contains(&iso)),
        "NATO" => (
            "Area euro-atlantica",
            europe || ["124", "792", "840"].contains(&iso),
        ),
        "G7" => (
            "Economia avanzata: PIL di almeno 1.800 mld $ e 30.000 $ pro capite",
            nation.gdp_b >= 1800.0 && nation.gdp_b * 1000.0 >= 30_000.0 * nation.population_m,
        ),
        "BRICS+" => ("Nessun vincolo geografico", true),
        "MERCOSUR" => (
            "Paese del Sud America",
            [
                "032", "068", "076", "152", "170", "218", "328", "600", "604", "740", "858", "862",
            ]
            .contains(&iso),
        ),
        "ASEAN" => (
            "Paese del Sud-est asiatico",
            [
                "096", "104", "116", "360", "418", "458", "608", "626", "702", "704", "764",
            ]
            .contains(&iso),
        ),
        "UA_AFRICA" => ("Paese africano", nation.continent == "Africa"),
        _ => ("Blocco sconosciuto", false),
    };
    (text.into(), met)
}

/// Memberships that exclude the bloc.
fn bloc_rivals(id: &str) -> &'static [&'static str] {
    match id {
        "UE" => &["BRICS+", "MERCOSUR"],
        "NATO" | "G7" => &["BRICS+"],
        "BRICS+" => &["UE", "NATO", "G7"],
        "MERCOSUR" => &["UE"],
        _ => &[],
    }
}

/// Requirements and votes for `candidate` to enter `id`. The panel and
/// `join_bloc` both read this.
pub fn bloc_admission<'a>(
    candidate: &NationEconomy,
    id: &str,
    nations: impl Iterator<Item = &'a NationEconomy>,
    wars: &ActiveWars,
    intel: &IntelState,
) -> Admission {
    let iso = candidate.iso_num.as_str();
    let mut members = 0;
    let mut sanctions = false;
    let mut against = Vec::new();
    for member in nations {
        if member.iso_num == iso || member.is_annexed() || !member.has_alliance(id) {
            continue;
        }
        members += 1;
        sanctions |= intel.sanctions_against(iso, &member.iso_num)
            || intel.sanctions_against(&member.iso_num, iso);
        if intel.relation(&member.iso_num, iso) < BLOC_CONSENT_RELATION {
            against.push(member.iso_num.clone());
        }
    }
    let at_peace = !wars
        .fronts
        .iter()
        .any(|war| war.attacker == iso || war.defender == iso);
    let mut politics = vec![
        (
            format!("Stabilità almeno {BLOC_MIN_STABILITY:.0}"),
            candidate.stability_pct >= BLOC_MIN_STABILITY,
        ),
        (
            "Nessuna guerra in corso né occupazione".to_string(),
            at_peace && !candidate.under_foreign_control(),
        ),
        ("Nessuna sanzione con i membri".to_string(), !sanctions),
    ];
    let rivals = bloc_rivals(id);
    if !rivals.is_empty() {
        politics.push((
            format!("Fuori da {}", rivals.join(", ")),
            !rivals.iter().any(|rival| candidate.has_alliance(rival)),
        ));
    }
    Admission {
        area: bloc_area(id, candidate),
        politics,
        members,
        against,
    }
}

/// Enter a bloc: every requirement met and no member against.
#[allow(clippy::too_many_arguments)]
pub fn join_bloc(
    player: &str,
    id: &str,
    nations: &mut [NationEconomy],
    wars: &ActiveWars,
    intel: &IntelState,
    government: bool,
    day: u32,
) -> Result<ActOutcome, String> {
    if !government {
        return Err(
            "Sei all’opposizione: solo il Governo in carica gestisce la politica estera.".into(),
        );
    }
    let index = index_of(nations, player).ok_or("Nazione giocatore assente")?;
    let label = bloc_label(id);
    if nations[index].has_alliance(id) {
        return Err(format!("Fai già parte di {label}."));
    }
    let admission = bloc_admission(&nations[index], id, nations.iter(), wars, intel);
    if let Some((missing, _)) = std::iter::once(&admission.area)
        .chain(&admission.politics)
        .find(|(_, met)| !met)
    {
        return Err(format!("Requisito mancante per {label}: {missing}."));
    }
    if !admission.granted() {
        return Err(format!(
            "{label}: voti contrari {} su {}. Servono relazioni di almeno +{BLOC_CONSENT_RELATION:.0} con tutti.",
            admission.against.len(),
            admission.members
        ));
    }
    spend(nations, index, BLOC_JOIN_COST)?;
    nations[index].add_alliance(id);
    let name = nations[index].name.clone();
    Ok(ActOutcome {
        message: format!(
            "{name} entra in {label} con il voto di tutti i {} membri.",
            admission.members
        ),
        news: vec![NewsDraft {
            day,
            category: "diplomacy",
            severity: "info",
            title: format!("{name} aderisce a {label}"),
            body: format!(
                "Requisiti rispettati e consenso unanime dei {} membri.",
                admission.members
            ),
            nation_iso: player.to_string(),
        }],
    })
}

/// Relations lost with every other member when a nation attacks its own bloc.
pub(crate) const ALLY_ATTACK_RELATION: f64 = -25.0;

/// Attacking an ally ends the alliance: the attacker leaves every bloc shared
/// with the target and the other members react. Returns the blocs left.
fn break_shared_alliances(
    attacker: &str,
    target_iso: &str,
    nations: &mut [NationEconomy],
    intel: &mut IntelState,
) -> Vec<String> {
    let (Some(attacker_index), Some(target_index)) =
        (index_of(nations, attacker), index_of(nations, target_iso))
    else {
        return Vec::new();
    };
    let shared = nations[attacker_index].shared_alliances(&nations[target_index]);
    for member in nations.iter() {
        if member.iso_num != attacker
            && member.iso_num != target_iso
            && shared.iter().any(|id| member.has_alliance(id))
        {
            intel.shift_relation(attacker, &member.iso_num, ALLY_ATTACK_RELATION);
        }
    }
    for id in &shared {
        nations[attacker_index].leave_alliance(id);
    }
    shared
}

/// Effects of a declaration of war, whoever makes it: broken links and
/// treaties, home front, defender's allies and the new front. Returns the allies
/// that join the defender.
#[allow(clippy::too_many_arguments)]
pub(crate) fn open_front(
    player_iso: &str,
    attacker: &str,
    target_iso: &str,
    nations: &mut [NationEconomy],
    wars: &mut ActiveWars,
    intel: &mut IntelState,
    diplomacy: &mut DiplomacyState,
    day: u32,
) -> Vec<String> {
    let (Some(attacker_index), Some(target_index)) =
        (index_of(nations, attacker), index_of(nations, target_iso))
    else {
        return Vec::new();
    };
    cut_links(&mut nations[attacker_index], target_iso);
    cut_links(&mut nations[target_index], attacker);
    nations[attacker_index].stability_pct = round2(clamp(
        nations[attacker_index].stability_pct - 10.0,
        0.0,
        100.0,
    ));
    nations[attacker_index].unrest_pct =
        round2(clamp(nations[attacker_index].unrest_pct + 8.0, 0.0, 100.0));
    nations[attacker_index].shift_groups(&[
        (SocialGroupId::Greens, -10.0),
        (SocialGroupId::Youth, -8.0),
        (SocialGroupId::MiddleClass, -5.0),
    ]);
    nations[target_index].stability_pct =
        round2(clamp(nations[target_index].stability_pct - 8.0, 0.0, 100.0));
    nations[attacker_index].war_count += 1.0;
    nations[target_index].war_count += 1.0;
    intel.set_relation_pair(attacker, target_iso, -100.0);
    diplomacy.initiative.remember(
        target_iso,
        attacker,
        crate::initiative::MemoryKind::Attack,
        day,
    );
    // #8: Deterministic co-belligerent ally entry (Option A).
    // Up to 2 strongest nations sharing a pact with the defender, with relation >= 50
    // to the defender, not under foreign control, not already at war with the attacker,
    // and not allied with the attacker join as declared co-belligerents on this front.
    let joined_allies =
        select_defender_allies(attacker, target_iso, nations, wars, intel, diplomacy);
    for ally_iso in &joined_allies {
        cut_links(&mut nations[attacker_index], ally_iso);
        if let Some(ally_index) = index_of(nations, ally_iso) {
            cut_links(&mut nations[ally_index], attacker);
        }
        let prev_rel = intel.relation(attacker, ally_iso);
        intel.set_relation_pair(attacker, ally_iso, clamp(prev_rel - 45.0, -100.0, 100.0));
        for treaty in &mut diplomacy.treaties {
            if treaty.active
                && ((treaty.a == attacker && treaty.b == *ally_iso)
                    || (treaty.b == attacker && treaty.a == *ally_iso))
            {
                treaty.active = false;
            }
        }
    }
    wars.fronts.push(WarFront {
        attacker: attacker.to_string(),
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
        allies: joined_allies.clone(),
        capitulated_day: None,
        log: Default::default(),
    });
    for treaty in &mut diplomacy.treaties {
        if treaty.active
            && ((treaty.a == attacker && treaty.b == target_iso)
                || (treaty.b == attacker && treaty.a == target_iso))
        {
            treaty.active = false;
        }
    }
    allocate_player_fronts(wars, player_iso);
    joined_allies
}

/// Deterministic rule for co-belligerent ally entry on `DeclareWar` (#8, Option A):
/// up to 2 strongest nations sharing a bloc or an alliance with `target_iso`, with bilateral relation
/// to `target_iso` >= 50, not under foreign control, not already at war with `player`,
/// and not sharing an alliance with `player`.
fn select_defender_allies(
    player: &str,
    target_iso: &str,
    nations: &[NationEconomy],
    wars: &ActiveWars,
    intel: &IntelState,
    diplomacy: &DiplomacyState,
) -> Vec<String> {
    let allied = |left: &str, right: &str| crate::diplomacy::are_allied(diplomacy, left, right);
    let Some(player_nation) = nations.iter().find(|n| n.iso_num == player) else {
        return Vec::new();
    };
    let Some(defender) = nations.iter().find(|n| n.iso_num == target_iso) else {
        return Vec::new();
    };
    let mut candidates: Vec<(&str, f64)> = nations
        .iter()
        .filter(|other| {
            other.iso_num != player
                && other.iso_num != target_iso
                && !other.under_foreign_control()
                && (defender.shares_alliance(other) || allied(target_iso, &other.iso_num))
                && !player_nation.shares_alliance(other)
                && !allied(player, &other.iso_num)
                && !wars.at_war(player, &other.iso_num)
                && intel.relation(target_iso, &other.iso_num) >= 50.0
        })
        .map(|other| (other.iso_num.as_str(), other.military_strength))
        .collect();
    candidates.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    candidates
        .into_iter()
        .take(2)
        .map(|(iso, _)| iso.to_string())
        .collect()
}

/// Recompute per-instrument pressure right after sanction/lift actions
/// (web `withSanctionPressure` normally runs at the next day tick; native
/// keeps derived fields coherent immediately as well).
pub(crate) fn apply_sanction_pressure(intel: &IntelState, nations: &mut [NationEconomy]) {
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

pub const IMPROVE_COST: f64 = 5.0;

/// Relations a dialogue is worth to this player, ministers included.
pub fn improve_gain(nation: &NationEconomy) -> f64 {
    js_round(14.0 * diplomacy_mult(nation))
}

/// What a dialogue really adds from `relation`: relations stop at 100.
pub fn improve_delta(relation: f64, gain: f64) -> f64 {
    clamp(relation + gain, -100.0, 100.0) - relation
}

/// Button text shared by the World tab and the country panel (#223).
pub fn improve_label(relation: f64, gain: f64) -> String {
    format!(
        "Dialogo · {IMPROVE_COST:.0} CP (+{:.0} rel.)",
        improve_delta(relation, gain)
    )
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

    /// Issue #223: the button announces what the dialogue gives, ministers included.
    #[test]
    fn dialogue_gives_what_the_button_says() {
        let mut gains = std::collections::BTreeSet::new();
        for player in ["380", "840", "804", "643", "156", "276", "250"] {
            for start in [-100.0, -40.0, 0.0, 80.0, 90.0, 100.0] {
                let (mut intel, mut wars, mut diplomacy, mut nations) = world();
                intel.set_relation_pair(player, "756", start);
                let gain = improve_gain(nation(&nations, player));
                let label = improve_label(start, gain);
                let cp = nation(&nations, player).political_capital;
                act(
                    player,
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
                let got = intel.relation(player, "756") - start;
                let paid = cp - nation(&nations, player).political_capital;
                assert_eq!(label, format!("Dialogo · {paid:.0} CP (+{got:.0} rel.)"));
                gains.insert(gain as i64);
            }
        }
        assert!(gains.iter().any(|gain| *gain != 14), "{gains:?}");
    }

    #[test]
    fn italy_foreign_actions_match_typescript() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        act(
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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

    /// The inspector button cannot be used to get around the war room (#148).
    #[test]
    fn aid_to_a_belligerent_waits_and_angers_the_other_side() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let mut send = |iso: &str, intel: &mut IntelState, nations: &mut [NationEconomy], day| {
            act(
                "380",
                ForeignAction::Aid,
                intel,
                &mut wars,
                &mut diplomacy,
                nations,
                iso,
                true,
                day,
            )
        };
        let (kyiv, cp) = (
            intel.relation("380", "804"),
            nation(&nations, "380").political_capital,
        );
        send("643", &mut intel, &mut nations, 0).expect("first package");
        assert_eq!(intel.relation("380", "804"), kyiv - 6.0);
        assert_eq!(nation(&nations, "380").political_capital, cp - 10.0);
        assert!(send("643", &mut intel, &mut nations, 29).is_err());
        send("643", &mut intel, &mut nations, 30).expect("a month later");
        // A country at peace is not a side.
        send("756", &mut intel, &mut nations, 30).expect("peace");
        send("756", &mut intel, &mut nations, 30).expect("peace again");
    }

    /// The example of issue #129: the USA sign with Italy and stay out of the EU.
    #[test]
    fn a_bilateral_alliance_binds_two_nations_and_no_bloc() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        intel.set_relation_pair("840", "380", 80.0);
        let usa = index_of(&nations, "840").unwrap();
        nations[usa].political_capital = 60.0;
        let blocs = |nations: &[NationEconomy]| -> Vec<Vec<String>> {
            nations.iter().map(|n| n.alliances.clone()).collect()
        };
        let before = blocs(&nations);
        let mut sign = |diplomacy: &mut DiplomacyState, nations: &mut [NationEconomy]| {
            act(
                "840",
                ForeignAction::Alliance,
                &mut intel,
                &mut wars,
                diplomacy,
                nations,
                "380",
                true,
                5,
            )
        };
        sign(&mut diplomacy, &mut nations).expect("signed");
        assert_eq!(blocs(&nations), before);
        assert!(!nations[usa].has_alliance("UE"));
        assert!(crate::diplomacy::are_allied(&diplomacy, "380", "840"));
        assert_eq!(nations[usa].political_capital, 42.0);
        // Signed once: a second attempt costs nothing.
        assert!(sign(&mut diplomacy, &mut nations).is_err());
        assert_eq!(nations[usa].political_capital, 42.0);
        assert_eq!(intel.relation("380", "840"), 95.0);
    }

    #[test]
    fn a_bilateral_ally_joins_the_defence() {
        let (mut intel, wars, mut diplomacy, nations) = world();
        // Switzerland is in no bloc.
        intel.set_relation_pair("756", "380", 90.0);
        intel.set_relation_pair("788", "380", -90.0);
        let join = |diplomacy: &DiplomacyState| {
            select_defender_allies("788", "756", &nations, &wars, &intel, diplomacy)
        };
        assert!(join(&diplomacy).is_empty());
        diplomacy.treaties.push(crate::diplomacy::Treaty {
            kind: crate::diplomacy::TreatyKind::Alliance,
            a: "380".into(),
            b: "756".into(),
            level: 1,
            expires_day: 900,
            active: true,
        });
        assert_eq!(join(&diplomacy), ["380"]);
    }

    #[test]
    fn joining_a_bloc_needs_the_area_the_politics_and_every_member() {
        let (mut intel, wars, _, mut nations) = world();
        let usa = &nations[index_of(&nations, "840").unwrap()];
        let brics = bloc_admission(usa, "BRICS+", nations.iter(), &wars, &intel);
        assert!(brics
            .politics
            .contains(&("Fuori da UE, NATO, G7".to_string(), false)));
        let mut ask = |iso: &str, id: &str, intel: &IntelState| {
            let index = index_of(&nations, iso).unwrap();
            nations[index].political_capital = 60.0;
            join_bloc(iso, id, &mut nations, &wars, intel, true, 3)
                .map(|_| nations[index].has_alliance(id))
        };
        // Geography: nothing makes the USA European.
        for iso in crate::economy::world_isos().filter(|iso| *iso != "840") {
            intel.set_relation_pair("840", iso, 90.0);
        }
        assert!(ask("840", "UE", &intel).unwrap_err().contains("europeo"));
        // Politics: a NATO member stays out of BRICS+.
        assert!(ask("840", "BRICS+", &intel).is_err());
        // Consent: a single cold member is a veto.
        for iso in crate::economy::world_isos().filter(|iso| *iso != "756") {
            intel.set_relation_pair("756", iso, 40.0);
        }
        intel.set_relation_pair("756", "348", 14.0);
        assert!(ask("756", "UE", &intel)
            .unwrap_err()
            .contains("contrari 1 su"));
        intel.set_relation_pair("756", "348", 15.0);
        assert_eq!(ask("756", "UE", &intel), Ok(true));
        // At war: Ukraine has to wait.
        for iso in crate::economy::world_isos().filter(|iso| *iso != "804") {
            intel.set_relation_pair("804", iso, 40.0);
        }
        assert!(ask("804", "NATO", &intel).unwrap_err().contains("guerra"));
    }

    #[test]
    fn founding_members_fit_the_area_of_their_bloc() {
        let (_, _, _, nations) = world();
        for id in BLOCS {
            for member in nations.iter().filter(|nation| nation.has_alliance(id)) {
                assert!(bloc_area(id, member).1, "{} in {id}", member.name);
            }
        }
    }

    #[test]
    fn legacy_trade_and_energy_deals_sync_unified_treaties() {
        use crate::diplomacy::{Treaty, TreatyKind};

        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let before_trade = diplomacy.treaties.len();
        let outcome = act_detailed(
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
            ForeignAction::ProposePeace,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            187,
        )
        .expect_err("needs 10 CP");
        assert!(err.contains("10"));
        assert_eq!(wars.fronts.len(), 2);

        nations[index].political_capital = 20.0;
        let message = act(
            "380",
            ForeignAction::ProposePeace,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "040",
            true,
            187,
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
mod war_outcome_tests {
    use super::*;
    use crate::economy::{economy_for, world_isos};

    struct World {
        intel: IntelState,
        wars: ActiveWars,
        diplomacy: DiplomacyState,
        nations: Vec<NationEconomy>,
    }

    impl World {
        fn new() -> Self {
            Self {
                intel: IntelState::default(),
                wars: ActiveWars::default(),
                diplomacy: DiplomacyState::default(),
                nations: world_isos().filter_map(economy_for).collect(),
            }
        }

        fn act(&mut self, action: ForeignAction, iso: &str, day: u32) -> Result<String, String> {
            act(
                "380",
                action,
                &mut self.intel,
                &mut self.wars,
                &mut self.diplomacy,
                &mut self.nations,
                iso,
                true,
                day,
            )
        }

        fn open(&mut self, attacker: &str, defender: &str) {
            open_front(
                "380",
                attacker,
                defender,
                &mut self.nations,
                &mut self.wars,
                &mut self.intel,
                &mut self.diplomacy,
                10,
            );
        }

        fn nation(&mut self, iso: &str) -> &mut NationEconomy {
            self.nations.iter_mut().find(|n| n.iso_num == iso).unwrap()
        }
    }

    #[test]
    fn nobody_accepts_peace_on_the_day_of_the_attack() {
        for (attacker, defender, enemy) in [("643", "380", "643"), ("380", "040", "040")] {
            let mut world = World::new();
            world.nation(enemy).war_exhaustion = 90.0;
            world.open(attacker, defender);
            let before = world.nation("380").clone();
            let refusal = world
                .act(ForeignAction::ProposePeace, enemy, 10)
                .expect_err("refused");
            assert!(refusal.contains("30 giorni"), "{refusal}");
            let after = world.nation("380").clone();
            assert_eq!(after.political_capital, before.political_capital);
            assert_eq!(after.stability_pct, before.stability_pct);
            assert_eq!(after.approval_pct, before.approval_pct);
        }
    }

    #[test]
    fn attrition_opens_the_way_to_peace_and_aggressors_hold_longer() {
        let mut attacked = World::new();
        attacked.open("643", "380");
        attacked.nation("643").war_exhaustion = 25.0;
        let refusal = attacked
            .act(ForeignAction::ProposePeace, "643", 100)
            .expect_err("the aggressor still has aims");
        assert!(refusal.contains("logoramento al"), "{refusal}");
        attacked.nation("643").war_exhaustion = 50.0;
        attacked
            .act(ForeignAction::ProposePeace, "643", 100)
            .expect("worn out");

        let mut attacker = World::new();
        attacker.open("380", "040");
        attacker.nation("040").war_exhaustion = 25.0;
        attacker
            .act(ForeignAction::ProposePeace, "040", 100)
            .expect("a defender stops sooner");
    }

    #[test]
    fn peace_dividend_grows_with_the_war_fought() {
        let gain = |day: u32| {
            let mut world = World::new();
            world.open("643", "380");
            world.nation("643").war_exhaustion = 100.0;
            world.nation("380").stability_pct = 50.0;
            world.act(ForeignAction::ProposePeace, "643", day).unwrap();
            world.nation("380").stability_pct - 50.0
        };
        assert_eq!(gain(40), 1.0);
        assert_eq!(gain(190), 6.0);
        assert_eq!(gain(900), 6.0);
    }

    #[test]
    fn attacking_an_ally_breaks_the_shared_blocs() {
        let mut world = World::new();
        let shared = {
            let france = world.nation("250").clone();
            world.nation("380").shared_alliances(&france)
        };
        assert!(shared.contains(&"NATO".to_string()));
        let germany = world.intel.relation("380", "276");
        let message = world
            .act(ForeignAction::DeclareWar, "250", 10)
            .expect("war on an ally");
        assert!(message.contains("Esci da"), "{message}");
        let france = world.nation("250").clone();
        assert!(!world.nation("380").shares_alliance(&france));
        for id in &shared {
            assert!(!world.nation("380").has_alliance(id));
            assert!(france.has_alliance(id));
        }
        assert!(world.intel.relation("380", "276") <= germany + ALLY_ATTACK_RELATION);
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            allies: Vec::new(),
            capitulated_day: None,
            log: Default::default(),
        });
        let err = act_detailed(
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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
            "380",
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

    #[test]
    fn issue_5_alliance_enforces_gates_and_emits_diplomacy_news() {
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        let target = "392"; // Japan (shares G7 with Italy, does not start at +60)
        let player_idx = index(&nations, "380");

        // Gate 1: opposition rejected without mutating state.
        let cp_before = nations[player_idx].political_capital;
        assert!(act_detailed(
            "380",
            ForeignAction::Alliance,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            false,
            10,
            None,
        )
        .is_err());
        assert_eq!(nations[player_idx].political_capital, cp_before);

        // Gate 2: relation < +60 rejected without mutating CP or relations.
        intel.set_relation_pair("380", target, 45.0);
        let err = act_detailed(
            "380",
            ForeignAction::Alliance,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            10,
            None,
        )
        .unwrap_err();
        assert!(err.contains("+60"));
        assert_eq!(nations[player_idx].political_capital, cp_before);
        assert_eq!(intel.relation("380", target), 45.0);

        // Gate 3: sanctions block alliance.
        intel.set_relation_pair("380", target, 65.0);
        intel.add_sanction("380", target);
        assert!(act_detailed(
            "380",
            ForeignAction::Alliance,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            10,
            None,
        )
        .is_err());
        intel.remove_sanction("380", "380", target);

        // Gate 4: insufficient CP rejected.
        nations[player_idx].political_capital = 10.0;
        assert!(act_detailed(
            "380",
            ForeignAction::Alliance,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            10,
            None,
        )
        .is_err());

        // Success: -18 CP, +15 relation, trade partner added, +2 stability, 1 diplomacy news.
        nations[player_idx].political_capital = 50.0;
        nations[player_idx].remove_trade_partner(target);
        let stab_before = nations[player_idx].stability_pct;
        let outcome = act_detailed(
            "380",
            ForeignAction::Alliance,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            target,
            true,
            12,
            None,
        )
        .expect("alliance succeeds");
        assert_eq!(outcome.message, "Alleanza firmata");
        assert_eq!(nations[player_idx].political_capital, 32.0);
        assert_eq!(intel.relation("380", target), 80.0);
        assert!(nations[player_idx].trades_with(target));
        assert!(nations[player_idx].stability_pct >= stab_before);
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(outcome.news[0].category, "diplomacy");
        assert_eq!(outcome.news[0].severity, "info");
        assert!(outcome.news[0].title.contains("Italia"));
        assert!(outcome.news[0].title.contains("Giappone"));
    }

    #[test]
    fn issue_8_declare_war_triggers_defender_allies_and_respects_gates() {
        // Case 1: Attacking a BRICS+ member (Brazil "076") with strong ally relations
        // brings up to 2 qualifying BRICS+ co-belligerents into WarFront.allies and emits news.
        let (mut intel, mut wars, mut diplomacy, mut nations) = world();
        intel.set_relation_pair("076", "156", 70.0); // China
        intel.set_relation_pair("076", "356", 65.0); // India
        intel.set_relation_pair("076", "643", 55.0); // Russia
        let outcome = act_detailed(
            "380",
            ForeignAction::DeclareWar,
            &mut intel,
            &mut wars,
            &mut diplomacy,
            &mut nations,
            "076",
            true,
            15,
            None,
        )
        .expect("declare war on Brazil");
        let front = wars
            .fronts
            .iter()
            .find(|f| f.attacker == "380" && f.defender == "076")
            .expect("Brazil front");
        assert!(
            !front.allies.is_empty() && front.allies.len() <= 2,
            "expected 1..=2 co-belligerents, got {:?}",
            front.allies
        );
        assert!(front.allies.contains(&"156".to_string()));
        assert_eq!(outcome.news.len(), 1);
        assert_eq!(outcome.news[0].category, "war");
        assert_eq!(outcome.news[0].severity, "critical");
        assert!(outcome.news[0].title.contains("intervengono gli alleati"));

        // Case 2: Non-aligned nation or low ally relations -> no co-belligerents join.
        let (mut intel2, mut wars2, mut diplomacy2, mut nations2) = world();
        let target = "756"; // Switzerland (neutral, no pact)
        let outcome2 = act_detailed(
            "380",
            ForeignAction::DeclareWar,
            &mut intel2,
            &mut wars2,
            &mut diplomacy2,
            &mut nations2,
            target,
            true,
            15,
            None,
        )
        .expect("declare war on Switzerland");
        let front2 = wars2
            .fronts
            .iter()
            .find(|f| f.attacker == "380" && f.defender == target)
            .expect("Switzerland front");
        assert!(front2.allies.is_empty());
        assert_eq!(outcome2.news.len(), 1);
        assert!(!outcome2.news[0].title.contains("intervengono gli alleati"));
    }
}
