use super::*;
use crate::countries::CountryLandIndex;
use std::collections::HashMap;

#[allow(clippy::too_many_arguments)]
pub(crate) fn answer_proposal(
    player_iso: &str,
    diplomacy: &mut crate::diplomacy::DiplomacyState,
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    proposal_id: &str,
    accept: bool,
    trust: f64,
    news: &mut NewsLog,
    sfx: &mut SfxRequests,
) {
    let treaty = accept
        && diplomacy.proposals.iter().any(|proposal| {
            proposal.id == proposal_id && proposal.kind == crate::diplomacy::ProposalKind::Treaty
        });
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    if let Ok(drafts) = crate::diplomacy::respond_with_news(
        player_iso,
        diplomacy,
        intel,
        wars,
        &mut nations,
        clock.day,
        campaign.player_government,
        proposal_id,
        accept,
        trust,
    ) {
        news.push_drafts(&drafts);
        if treaty {
            sfx.play(SfxKind::TreatySigned);
        }
    }
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
}

pub(crate) fn nation_slice(economies: &Query<(&Nation, &mut NationEconomy)>) -> Vec<NationEconomy> {
    economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect()
}

pub(crate) fn run_intel_budget(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    level: crate::intel::BudgetLevel,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_budget_level(
        player_iso,
        intel,
        &nations,
        campaign.player_government,
        level,
    ) {
        Ok(message) | Err(message) => message,
    }
}

pub(crate) fn run_intel_posture(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    posture: crate::intel::Posture,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::set_posture(
        player_iso,
        intel,
        &nations,
        campaign.player_government,
        posture,
    ) {
        Ok(message) | Err(message) => message,
    }
}

pub(crate) fn run_intel_sweep(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::player_sweep(
        player_iso,
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

pub(crate) fn run_intel_recruit(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::recruit_agent(
        player_iso,
        intel,
        &mut nations,
        clock.day,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

pub(crate) fn run_intel_assign(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    agent_id: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::assign_agent(
        player_iso,
        intel,
        &nations,
        campaign.player_government,
        target,
        agent_id,
    ) {
        Ok(message) | Err(message) => message,
    }
}

pub(crate) fn run_intel_exfil(
    player_iso: &str,
    intel: &mut IntelState,
    campaign: &CampaignState,
    economies: &Query<(&Nation, &mut NationEconomy)>,
    target: &str,
) -> String {
    let nations = nation_slice(economies);
    match crate::intel::exfiltrate_network(
        player_iso,
        intel,
        &nations,
        campaign.player_government,
        target,
    ) {
        Ok(message) | Err(message) => message,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_intel_op(
    player_iso: &str,
    intel: &mut IntelState,
    wars: &ActiveWars,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    kind: crate::intel::OpKind,
) -> String {
    let mut nations = nation_slice(economies);
    let message = match crate::intel::launch_player_op(
        player_iso,
        intel,
        &mut nations,
        wars,
        clock.day,
        campaign.player_government,
        target,
        kind,
    ) {
        Ok(message) | Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_foreign_action(
    player_iso: &str,
    intel: &mut IntelState,
    wars: &mut ActiveWars,
    diplomacy: &mut DiplomacyState,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    target: &str,
    action: crate::foreign::ForeignAction,
    day: u32,
    news: &mut NewsLog,
    instruments: Option<&[crate::intel::SanctionInstrument]>,
    sfx: &mut SfxRequests,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let result = crate::foreign::act_detailed(
        player_iso,
        action,
        intel,
        wars,
        diplomacy,
        &mut nations,
        target,
        campaign.player_government,
        day,
        instruments,
    );
    let message = match result {
        Ok(outcome) => {
            news.push_drafts(&outcome.news);
            let extra = match action {
                crate::foreign::ForeignAction::DeclareWar if outcome.news.is_empty() => {
                    Some(crate::foreign::declare_war_news(day, player_iso, target))
                }
                crate::foreign::ForeignAction::ProposePeace => {
                    sfx.play(SfxKind::TreatySigned);
                    Some(crate::foreign::peace_news(day, player_iso, target))
                }
                _ => None,
            };
            if let Some(item) = extra {
                news.push_draft(&item);
            }
            outcome.message
        }
        Err(message) => message,
    };
    for (_, mut economy) in economies.iter_mut() {
        if let Some(next) = nations
            .iter()
            .find(|nation| nation.iso_num == economy.iso_num)
        {
            *economy = next.clone();
        }
    }
    message
}

pub(crate) fn evaluate_mandate_after_fiscal(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    clock: &GameClock,
    news: &mut NewsLog,
) {
    let player_iso = world.player.iso();
    let had_outcome = world.mandate.outcome.is_some();
    if let Some(nation) = player_nation(player_iso, economies) {
        mandate::evaluate(
            &mut world.mandate,
            &nation,
            &world.campaign,
            &crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy),
            clock.day,
            // Month-end defeat checks belong to the daily tick: repeating them
            // here would count the same month twice in the crisis streak.
            false,
        );
    }
    push_outcome_if_new(news, world, had_outcome, clock.day);
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_plant(
    player_iso: &str,
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: &str,
    land_index: Option<&CountryLandIndex>,
) -> String {
    run_plant_at(
        player_iso, market, wars, diplomacy, campaign, clock, economies, kind, None, None,
        land_index,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_plant_at(
    player_iso: &str,
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: &str,
    lat: Option<f32>,
    lon: Option<f32>,
    land_index: Option<&CountryLandIndex>,
) -> String {
    run_plant_in_region(
        player_iso, market, wars, diplomacy, campaign, clock, economies, kind, None, None, lat,
        lon, land_index,
    )
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_plant_in_region(
    player_iso: &str,
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: &str,
    region_name: Option<String>,
    region_max_slots: Option<u8>,
    lat: Option<f32>,
    lon: Option<f32>,
    land_index: Option<&CountryLandIndex>,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::build_player_plant_in_region(
        player_iso,
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        kind,
        region_name,
        region_max_slots,
        lat,
        lon,
        campaign.player_government,
        land_index,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

pub(crate) fn run_hub(
    player_iso: &str,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    kind: crate::economy::HubKind,
    site: (f32, f32),
    land: &CountryLandIndex,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::build_player_hub(
        player_iso,
        &mut nations,
        kind,
        site,
        campaign.player_government,
        land,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

pub(crate) fn run_expand_region_slot(
    player_iso: &str,
    campaign: &CampaignState,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    region_name: &str,
    base_slots: u8,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::expand_player_region_slot(
        player_iso,
        &mut nations,
        region_name,
        base_slots,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

/// Moves every economy out of its entity, in ISO order. The entities stay empty
/// until `put_nations`, which must run in the same system.
pub(crate) fn take_nations(
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> Vec<NationEconomy> {
    let mut nations: Vec<NationEconomy> = economies
        .iter_mut()
        .map(|(_, mut economy)| std::mem::take(&mut *economy))
        .collect();
    nations.sort_by(|left, right| left.iso_num.cmp(&right.iso_num));
    nations
}

/// Moves the economies back and marks them all as changed.
pub(crate) fn put_nations(
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    nations: Vec<NationEconomy>,
) {
    let mut by_iso: HashMap<String, NationEconomy> = nations
        .into_iter()
        .map(|nation| (nation.iso_num.clone(), nation))
        .collect();
    for (nation, mut economy) in economies.iter_mut() {
        if let Some(next) = by_iso.remove(&nation.iso_num) {
            *economy = next;
        }
    }
}

pub(crate) fn write_back(
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    nations: &[NationEconomy],
) {
    let by_iso: HashMap<&str, &NationEconomy> = nations
        .iter()
        .map(|nation| (nation.iso_num.as_str(), nation))
        .collect();
    for (nation, mut economy) in economies.iter_mut() {
        if let Some(next) = by_iso.get(nation.iso_num.as_str()) {
            *economy = (*next).clone();
        }
    }
}

pub(crate) fn run_campaign_action(
    player_iso: &str,
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    action: crate::campaign::CampaignAction,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            return match crate::campaign::execute(campaign, &mut economy, clock.day, action) {
                Ok(message) | Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

pub(crate) fn run_cabinet(
    player_iso: &str,
    campaign: &CampaignState,
    day: u32,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    ministry: Option<crate::cabinet::Ministry>,
    politician_id: Option<String>,
    news: &mut NewsLog,
) -> String {
    let Some(ministry) = ministry else {
        return "Dicastero assente".into();
    };
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            let result = if let Some(id) = politician_id {
                crate::cabinet::appoint(
                    &mut economy,
                    ministry,
                    &id,
                    campaign.player_government,
                    day,
                )
            } else {
                crate::cabinet::dismiss(&mut economy, ministry, campaign.player_government, day)
            };
            return match result {
                Ok((message, drafts)) => {
                    news.push_drafts(&drafts);
                    message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn run_decommission(
    player_iso: &str,
    market: &GlobalMarket,
    wars: &ActiveWars,
    diplomacy: &DiplomacyState,
    campaign: &CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    index: usize,
) -> String {
    let mut nations: Vec<NationEconomy> = economies
        .iter()
        .map(|(_, economy)| economy.clone())
        .collect();
    let message = match crate::economy::decommission_player_plant(
        player_iso,
        &mut nations,
        market,
        wars,
        diplomacy,
        clock.day,
        index,
        campaign.player_government,
    ) {
        Ok(message) | Err(message) => message,
    };
    write_back(economies, &nations);
    message
}

pub(crate) fn run_opposition_action(
    world: &mut WorldResources,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    news: &mut NewsLog,
    action: crate::politics::OppositionAction,
) -> String {
    let player_iso = world.player.iso();
    let strategic = crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy);
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            return match crate::politics::perform_opposition_detailed(
                &mut economy,
                &mut world.campaign,
                clock.day,
                action,
            ) {
                Ok(outcome) => {
                    news.push_drafts(&outcome.news);
                    let mandate_news = crate::mandate::sync_for_role_or_election(
                        &mut world.mandate,
                        &mut economy,
                        &mut world.campaign,
                        &strategic,
                        clock.day,
                    );
                    news.push_drafts(&mandate_news);
                    outcome.message
                }
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

pub(crate) fn run_snap_election(
    player_iso: &str,
    campaign: &mut CampaignState,
    clock: &GameClock,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
) -> String {
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            return match crate::campaign::call_snap_election(campaign, &mut economy, clock.day) {
                Ok(()) => "Elezioni anticipate convocate".into(),
                Err(message) => message,
            };
        }
    }
    "Nazione non trovata".into()
}

pub(crate) fn acknowledge_player_transition(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    day: u32,
    news: &mut NewsLog,
    tab: &mut UiTab,
) {
    let player_iso = world.player.iso();
    let was_gov = world.campaign.player_government;
    let strategic = crate::choices::strategic(player_iso, &world.nexus, &world.diplomacy);
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            let drafts = mandate::acknowledge_with_transition(
                &mut world.mandate,
                &mut economy,
                &mut world.campaign,
                &strategic,
                day,
            );
            news.push_drafts(&drafts);
            break;
        }
    }
    if was_gov && !world.campaign.player_government {
        *tab = UiTab::Politics;
    }
}

pub(crate) fn resolve_player_debt_crisis(
    world: &mut WorldResources,
    economies: &mut Query<(&Nation, &mut NationEconomy)>,
    choice: mandate::DebtCrisisChoice,
    day: u32,
    news: &mut NewsLog,
) {
    let player_iso = world.player.iso();
    for (nation, mut economy) in economies.iter_mut() {
        if nation.iso_num == player_iso {
            let drafts =
                mandate::resolve_debt_crisis(&mut world.mandate, &mut economy, choice, day);
            news.push_drafts(&drafts);
            break;
        }
    }
}
