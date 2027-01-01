//! One simulated day without UI: the exact step the game clock runs, shared with
//! the long-run tests so both always apply the ticks in the same order.

use crate::campaign::CampaignState;
use crate::council;
use crate::diplomacy::DiplomacyState;
use crate::economy::{advance_world_with_leaders, ClimateState, GlobalMarket, NationEconomy};
use crate::events::EventState;
use crate::game::GameClock;
use crate::intel::IntelState;
use crate::mandate::{self, MandateState};
use crate::news::NewsLog;
use crate::nexus::{tick_nexus_daily, NexusState};
use crate::war::ActiveWars;

/// Mutable view over every piece of state a day can change.
pub struct WorldDay<'a> {
    /// ISO code of the player's nation.
    pub player: &'a str,
    pub clock: &'a mut GameClock,
    pub market: &'a mut GlobalMarket,
    pub climate: &'a mut ClimateState,
    pub wars: &'a mut ActiveWars,
    pub intel: &'a mut IntelState,
    pub diplomacy: &'a mut DiplomacyState,
    pub campaign: &'a mut CampaignState,
    pub events: &'a mut EventState,
    pub mandate: &'a mut MandateState,
    pub nexus: &'a mut NexusState,
    pub nations: &'a mut [NationEconomy],
    pub news: &'a mut NewsLog,
}

/// Economic tick, then Nexus tick, then mandate evaluation, then the council.
/// `show_briefings` lets the quarterly report and the council open by themselves.
pub fn advance_day(world: &mut WorldDay, show_briefings: bool, rng: &mut impl FnMut() -> f64) {
    let player = world.player;
    let war_news = advance_world_with_leaders(
        player,
        world.clock,
        world.market,
        world.climate,
        world.wars,
        world.nations,
        world.intel,
        world.diplomacy,
        world.campaign,
        world.events,
        rng,
        &world.nexus.leader_memory,
    );
    world.news.push_drafts(&war_news);
    for draft in &war_news {
        world
            .events
            .breaking
            .maybe_enqueue_from_draft(draft, player);
    }
    let day = world.clock.day;
    let shock_news = crate::events::advance_world_shocks(
        player,
        world.events,
        world.nations,
        world.intel,
        day,
        rng,
    );
    world.news.push_drafts(&shock_news);
    let month_end = world.clock.is_month_end();
    if world.nexus.chokepoint_seed == 0 {
        world.nexus.chokepoint_seed = (rng() * (u64::MAX as f64)).to_bits().max(1);
    }
    let nexus_news = tick_nexus_daily(
        player,
        world.nexus,
        world.nations,
        world.market,
        world.wars,
        day,
        month_end,
        world.campaign.player_government,
    );
    world.news.push_drafts(&nexus_news);
    for draft in &nexus_news {
        world
            .events
            .breaking
            .maybe_enqueue_from_draft(draft, player);
    }
    // Keep Red Phone and CrisisAlert synchronized on energy/spread topics (#205).
    if world.nexus.last_energy_decision_day > 0
        && day < world.nexus.last_energy_decision_day + crate::nexus::SHARED_EMERGENCY_COOLDOWN_DAYS
    {
        world.events.alerts.retain(|a| {
            a.template_id != "gov_blackout_risk" && a.template_id != "gov_gas_corridor_shock"
        });
    }
    if world.nexus.last_spread_decision_day > 0
        && day < world.nexus.last_spread_decision_day + crate::nexus::SHARED_EMERGENCY_COOLDOWN_DAYS
    {
        world
            .events
            .alerts
            .retain(|a| a.template_id != "gov_spread_storm");
    }
    if month_end {
        crate::nexus::align_relations_with_trust(player, world.nexus, world.intel);
    }
    let strategic = crate::choices::strategic(player, world.nexus, world.diplomacy);
    if !world.campaign.player_government {
        if let Some(item) = crate::initiative::incumbent_answers(
            world.wars,
            world.intel,
            world.nations,
            player,
            day,
        ) {
            world.news.push_drafts(&[item]);
        }
    } else if world.nexus.pending_call.is_none() {
        let fresh = crate::initiative::open_ultimatum(world.wars, player)
            .filter(|crisis| !crisis.notified)
            .cloned();
        if let Some(crisis) = fresh {
            world.nexus.pending_call =
                world.nations.iter().find(|n| n.iso_num == player).map(|n| {
                    crate::initiative::build_ultimatum_call(
                        &crisis,
                        &world.diplomacy.initiative,
                        n,
                        day,
                    )
                });
            if let Some(live) = world.wars.crisis.as_mut() {
                live.notified = true;
            }
        }
    }
    if let Some(item) = mandate::advance_occupation(world.mandate, world.nations, player, day) {
        world.news.push_drafts(&[item]);
    }
    let Some(index) = world.nations.iter().position(|n| n.iso_num == player) else {
        return;
    };
    let nation = &mut world.nations[index];
    let annexed = nation.is_annexed();
    if !annexed {
        // The balance reads the mandate that the election is about to replace.
        if world
            .campaign
            .last_election_day
            .is_some_and(|voted| voted > world.mandate.last_mandate_election_day && voted <= day)
        {
            council::close_legislature(
                world.mandate,
                nation,
                world.campaign,
                &strategic,
                day,
                false,
            );
        }
        let promise_news = mandate::evaluate_live(
            world.mandate,
            nation,
            world.campaign,
            &strategic,
            world.news,
            day,
            month_end,
            show_briefings,
        );
        world.news.push_drafts(&promise_news);
    }
    let council_news = council::tick(
        &mut world.mandate.council,
        world.nations,
        index,
        world.campaign,
        &council::Surroundings {
            nexus: world.nexus,
            wars: world.wars,
            diplomacy: world.diplomacy,
            strategic: &strategic,
        },
        day,
        month_end,
        show_briefings,
        rng,
    );
    world.news.push_drafts(&council_news);
}

#[cfg(test)]
pub(crate) mod harness {
    use super::*;
    use crate::economy::opening_snapshot;
    use crate::nexus::{initialize_for_scenario, ScenarioId};
    use crate::rng::SimRng;

    /// A whole world played without UI by a passive player: events are dropped
    /// and nobody answers the red phone, so only the engine moves it.
    pub(crate) struct Run {
        pub iso: String,
        pub clock: GameClock,
        pub market: GlobalMarket,
        pub climate: ClimateState,
        pub wars: ActiveWars,
        pub intel: IntelState,
        pub diplomacy: DiplomacyState,
        pub campaign: CampaignState,
        pub mandate: MandateState,
        pub nexus: NexusState,
        pub nations: Vec<NationEconomy>,
        pub news: NewsLog,
        pub rng: SimRng,
        /// Last call that rang: the run drops it without an answer.
        pub last_call: Option<crate::nexus::RedPhoneCall>,
    }

    impl Run {
        /// Same opening as `ui::session::begin_run` for a government start.
        pub(crate) fn new(iso: &str, scenario: ScenarioId, seed: u64) -> Self {
            Self::new_with_role(iso, true, scenario, seed)
        }

        pub(crate) fn new_with_role(
            iso: &str,
            government: bool,
            scenario: ScenarioId,
            seed: u64,
        ) -> Self {
            let snapshot = opening_snapshot(iso, government);
            let mut market = snapshot.market;
            let mut nations = snapshot.nations;
            let (nexus, _) = initialize_for_scenario(scenario, &mut nations, &mut market, iso);
            let mut campaign = CampaignState::default();
            if let Some(player) = nations.iter_mut().find(|n| n.iso_num == iso) {
                campaign.initialize_role(player, government, 0);
            }
            let mut run = Self {
                iso: iso.to_string(),
                clock: GameClock::default(),
                market,
                climate: ClimateState::default(),
                wars: ActiveWars::default(),
                intel: IntelState::default(),
                diplomacy: DiplomacyState::default(),
                campaign,
                mandate: MandateState::default(),
                nexus,
                nations,
                news: NewsLog::default(),
                rng: SimRng::from_state(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1),
                last_call: None,
            };
            let strategic = { crate::choices::strategic(iso, &run.nexus, &run.diplomacy) };
            let nation = run.player().clone();
            mandate::open_mandate(&mut run.mandate, &nation, &run.campaign, &strategic, 0);
            council::open_books(
                &mut run.mandate.council,
                &nation,
                &run.campaign,
                &run.nexus,
                &strategic,
                0,
            );
            run
        }

        /// Copy the live state of another run, to branch it in two.
        pub(crate) fn clone_world(&mut self, other: &Run) {
            self.clock = other.clock;
            self.market = other.market.clone();
            self.climate = other.climate.clone();
            self.wars = other.wars.clone();
            self.intel = other.intel.clone();
            self.diplomacy = other.diplomacy.clone();
            self.campaign = other.campaign.clone();
            self.mandate = other.mandate.clone();
            self.nexus = other.nexus.clone();
            self.nations = other.nations.clone();
            self.rng = other.rng.clone();
        }

        pub(crate) fn player(&self) -> &NationEconomy {
            self.nation(&self.iso)
        }

        pub(crate) fn nation(&self, iso: &str) -> &NationEconomy {
            self.nations
                .iter()
                .find(|nation| nation.iso_num == iso)
                .expect("nation")
        }

        pub(crate) fn advance(&mut self, days: u32) {
            for _ in 0..days {
                let rng = &mut self.rng;
                advance_day(
                    &mut WorldDay {
                        player: &self.iso,
                        clock: &mut self.clock,
                        market: &mut self.market,
                        climate: &mut self.climate,
                        wars: &mut self.wars,
                        intel: &mut self.intel,
                        diplomacy: &mut self.diplomacy,
                        campaign: &mut self.campaign,
                        events: &mut EventState::default(),
                        mandate: &mut self.mandate,
                        nexus: &mut self.nexus,
                        nations: &mut self.nations,
                        news: &mut self.news,
                    },
                    false,
                    &mut || rng.roll(),
                );
                self.last_call = self.nexus.pending_call.take().or(self.last_call.take());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::harness::Run;
    use crate::nexus::ScenarioId;

    /// Five passive years with both ticks in the order of the game clock.
    #[test]
    fn passive_overdraft_is_never_wiped_and_default_follows_a_warning() {
        for iso in ["380", "250", "840"] {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 7);
            let mut warned = None;
            let mut defaulted = None;
            for _ in 0..1825 {
                let before = run.player().treasury_b;
                let balance = run.player().monthly_balance_b;
                run.advance(1);
                let after = run.player().treasury_b;
                assert!(
                    before >= 0.0 || after <= before + balance.max(0.0) + 5.0,
                    "{iso} day {}: overdraft {before} became {after}",
                    run.clock.day
                );
                if run.mandate.last_default_warning_day > 0 {
                    warned.get_or_insert(run.mandate.last_default_warning_day);
                }
                match run.mandate.outcome.take().as_deref() {
                    Some("Default sovrano") => {
                        defaulted = Some(run.clock.day);
                        break;
                    }
                    // Keep governing: this run looks at the treasury only.
                    _ => run.mandate.streak = 0,
                }
            }
            let warned = warned.expect("warning");
            let defaulted = defaulted.expect("a passive deficit ends in default");
            assert!(defaulted >= warned + 28, "{iso}: {warned} -> {defaulted}");
            assert!(defaulted >= 90, "{iso} defaults too soon: {defaulted}");
        }
    }

    /// Two copies of the same world must play out identically, day after day.
    #[test]
    fn same_seed_and_actions_give_the_same_world() {
        let mut first = Run::new("380", ScenarioId::Sandbox2026, 11);
        let mut second = Run::new("380", ScenarioId::Sandbox2026, 11);
        let mut other = Run::new("380", ScenarioId::Sandbox2026, 12);
        for run in [&mut first, &mut second, &mut other] {
            run.advance(200);
        }
        assert_eq!(first.nations, second.nations);
        assert_eq!(first.rng, second.rng);
        assert_eq!(first.news.to_save_items(), second.news.to_save_items());
        assert_ne!(first.rng, other.rng);
        assert_ne!(first.nations, other.nations);
    }

    /// The twelve large economies of issue #114 with the IMF net lending/borrowing of
    /// the general government for 2026, % of GDP (WEO October 2026).
    const IMF_BALANCE_2026: [(&str, f64); 12] = [
        ("840", -8.5),
        ("392", -1.4),
        ("643", -3.2),
        ("410", -1.3),
        ("250", -5.4),
        ("156", -8.0),
        ("380", -2.9),
        ("826", -3.8),
        ("724", -2.4),
        ("356", -7.5),
        ("076", -8.1),
        ("276", -4.3),
    ];
    /// A passive government gets at least eight months before a default.
    const MIN_PASSIVE_DEFAULT_DAY: u32 = 240;
    const FOUR_YEARS: u32 = 1460;

    #[test]
    fn issue114_large_economies_open_on_the_imf_balance_and_leave_time_to_govern() {
        for (iso, imf) in IMF_BALANCE_2026 {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 7);
            let opening = run.player().clone();
            let balance_pct = opening.monthly_balance_b * 1200.0 / opening.gdp_b;
            assert!(
                (balance_pct - imf).abs() <= 1.0,
                "{iso} opens at {balance_pct:.2}% of GDP, IMF {imf}%"
            );
            let mut first_default = None;
            while run.clock.day < FOUR_YEARS {
                run.advance(1);
                run.mandate.streak = 0;
                if run.mandate.outcome.take().as_deref() == Some("Default sovrano") {
                    first_default.get_or_insert(run.clock.day);
                    assert!(
                        run.clock.day >= MIN_PASSIVE_DEFAULT_DAY,
                        "{iso} defaults on day {}",
                        run.clock.day
                    );
                }
            }
            println!("{iso}: opening {balance_pct:.2}%, IMF {imf}%, default {first_default:?}");
            // Issue #31: books left alone never heal by themselves.
            let end = run.player();
            assert!(end.monthly_balance_b < 0.0, "{iso}");
            assert!(end.treasury_b < opening.treasury_b, "{iso}");
        }
    }

    #[test]
    fn issue117_serial_restructuring_never_pays_off() {
        for iso in ["840", "392", "156"] {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 7);
            let opening = run.player().debt_to_gdp_pct;
            let mut defaults = 0;
            let mut falls = 0;
            while run.clock.day < FOUR_YEARS {
                run.advance(1);
                run.mandate.streak = 0;
                if run.mandate.outcome.take().as_deref() != Some("Default sovrano") {
                    continue;
                }
                defaults += 1;
                let day = run.clock.day;
                let iso = run.iso.clone();
                let player = run
                    .nations
                    .iter_mut()
                    .find(|nation| nation.iso_num == iso)
                    .expect("player");
                crate::mandate::resolve_debt_crisis(
                    &mut run.mandate,
                    player,
                    crate::mandate::DebtCrisisChoice::DebtRestructuring,
                    day,
                );
                // Keep governing after a fall: this run looks at the books only.
                falls += u32::from(run.mandate.outcome.take().is_some());
            }
            let end = run.player().debt_to_gdp_pct;
            println!("{iso}: {defaults} defaults, {falls} falls, debt {opening} -> {end}");
            assert!(defaults > 0, "{iso}");
            assert!(end >= opening, "{iso}: debt {opening} -> {end}");
        }
    }

    /// Issue #210: Estonia left alone in deficit, always with the first way out.
    #[test]
    fn issue210_ten_passive_years_in_deficit_end_in_a_fall() {
        let mut run = Run::new("233", ScenarioId::Sandbox2026, 7);
        // The playtest ran a deficit of 0.2 to 0.5 billions a month: open at 0.4.
        let estonia = run
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == "233");
        let estonia = estonia.expect("player");
        estonia.set_social_budgets([
            estonia.budget_welfare() + 7.0,
            estonia.budget_healthcare(),
            estonia.budget_infrastructure(),
        ]);
        let mut defaults = Vec::new();
        let mut fell = false;
        while run.clock.day < crate::economy::DEFAULT_MEMORY_DAYS && !fell {
            run.advance(1);
            // Only the books are on trial here: other falls are ignored.
            run.mandate.streak = 0;
            if run.clock.day == 1 {
                let deficit = -run.player().monthly_balance_b;
                assert!((0.2..=0.5).contains(&deficit), "opening deficit {deficit}");
            }
            if run.mandate.outcome.take().as_deref() != Some("Default sovrano") {
                continue;
            }
            let day = run.clock.day;
            defaults.push(day);
            let player = run
                .nations
                .iter_mut()
                .find(|nation| nation.iso_num == "233")
                .expect("player");
            let first = crate::mandate::DebtCrisisChoice::ALL[0];
            crate::mandate::resolve_debt_crisis(&mut run.mandate, player, first, day);
            fell = run.mandate.outcome.is_some();
        }
        println!("defaults on days {defaults:?}");
        assert!(fell, "defaults on days {defaults:?}");
        assert_eq!(defaults.len(), 3);
        assert_eq!(
            run.mandate.fall_cause,
            crate::campaign::FallCause::SovereignDefault
        );
    }

    fn won_war(iso: &str) -> Run {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 7);
        crate::foreign::open_front(
            "380",
            "380",
            iso,
            &mut run.nations,
            &mut run.wars,
            &mut run.intel,
            &mut run.diplomacy,
            0,
        );
        run.wars.fronts.last_mut().unwrap().attacker_progress = 100.0;
        run.nations
            .iter_mut()
            .find(|n| n.iso_num == iso)
            .unwrap()
            .war_exhaustion = 80.0;
        run.advance(1);
        assert!(run.wars.fronts.last().unwrap().is_capitulated());
        run
    }

    #[test]
    fn a_won_war_always_closes_whoever_governs() {
        use crate::war::{TREATY_DEADLINE_DAYS, TREATY_INCUMBENT_DAYS};
        for (government, term) in [(true, TREATY_DEADLINE_DAYS), (false, TREATY_INCUMBENT_DAYS)] {
            let mut run = won_war("300");
            run.campaign.player_government = government;
            run.advance(term - 1);
            assert!(run.wars.at_war("380", "300"), "still inside the term");
            run.advance(1);
            assert!(!run.wars.at_war("380", "300"), "government {government}");
            assert_eq!(run.player().war_count, 0.0);
            assert_eq!(run.nation("300").war_count, 0.0);
            assert!(run
                .news
                .structured_items()
                .iter()
                .any(|item| item.title.starts_with("Trattato firmato: Italia")));
        }
    }

    #[test]
    fn a_war_stuck_in_an_old_save_closes_after_loading() {
        let mut run = won_war("300");
        let mut value = serde_json::to_value(&run.wars).unwrap();
        for front in value["fronts"].as_array_mut().unwrap() {
            front.as_object_mut().unwrap().remove("capitulated_day");
        }
        run.wars = serde_json::from_value(value).unwrap();
        run.clock.day = 721;
        run.campaign.player_government = false;
        // No overdue election may hand the government back during the check.
        run.nations
            .iter_mut()
            .find(|n| n.iso_num == "380")
            .unwrap()
            .next_election_day = 2000;
        run.advance(crate::war::TREATY_INCUMBENT_DAYS + 1);
        assert!(!run.wars.at_war("380", "300"));
        assert_eq!(run.player().war_count, 0.0);
    }

    fn lost_war(term: crate::war::TreatyTerm) -> Run {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 7);
        crate::war::apply_treaty_to_nations(
            &mut run.nations,
            &mut run.intel,
            &mut run.wars.aftermath,
            "643",
            "380",
            term,
            true,
        );
        run.advance(1);
        run
    }

    #[test]
    fn occupation_has_an_outcome_blocks_and_a_way_out() {
        use crate::mandate::{LIBERATION_POINTS, OUTCOME_OCCUPIED};
        let mut run = lost_war(crate::war::TreatyTerm::Occupation);
        assert_eq!(run.mandate.outcome.as_deref(), Some(OUTCOME_OCCUPIED));

        // The state survives a save made while the country is occupied.
        run.mandate = serde_json::from_str(&serde_json::to_string(&run.mandate).unwrap()).unwrap();
        run.nations = serde_json::from_str(&serde_json::to_string(&run.nations).unwrap()).unwrap();
        assert_eq!(run.mandate.outcome.as_deref(), Some(OUTCOME_OCCUPIED));

        let day = run.clock.day;
        let law = crate::laws::catalog()[0].id;
        let index = run.nations.iter().position(|n| n.iso_num == "380").unwrap();
        run.nations[index].treasury_b = 500.0;
        let war = crate::foreign::act(
            "380",
            crate::foreign::ForeignAction::DeclareWar,
            &mut run.intel,
            &mut run.wars,
            &mut run.diplomacy,
            &mut run.nations,
            "300",
            true,
            day,
        )
        .unwrap_err();
        let player = &mut run.nations[index];
        let bill = crate::laws::introduce_bill(player, true, law, false, day).unwrap_err();
        let vote = crate::laws::propose(player, true, law, false).unwrap_err();
        let doctrine =
            crate::nexus::unlock_doctrine(&mut run.nexus, player, true, day, "nuc_t1").unwrap_err();
        for refusal in [war, bill, vote, doctrine] {
            assert!(refusal.contains("sotto occupazione di Russia"), "{refusal}");
        }

        run.mandate.outcome = None;
        run.advance(1);
        assert_eq!(run.mandate.outcome, None, "announced once");
        for _ in 0..LIBERATION_POINTS {
            run.mandate.outcome = None;
            run.advance(1);
        }
        assert!(!run.player().under_foreign_control());
        assert_eq!(run.player().occupation_kind(), None);
        assert_eq!(run.mandate.occupied_since, None);
        assert!(run
            .news
            .structured_items()
            .iter()
            .any(|item| item.title == "Italia è libera"));
    }

    #[test]
    fn annexation_of_the_player_ends_the_game() {
        let mut run = lost_war(crate::war::TreatyTerm::Annexation);
        assert_eq!(
            run.mandate.outcome.as_deref(),
            Some(crate::mandate::OUTCOME_ANNEXED)
        );
        run.mandate.outcome = None;
        run.advance(40);
        assert_eq!(
            run.mandate.outcome.as_deref(),
            Some(crate::mandate::OUTCOME_ANNEXED),
            "nothing revives an annexed nation"
        );
    }

    fn progress(run: &Run) -> crate::nexus::ScenarioProgress {
        crate::nexus::evaluate_scenario_progress(
            &run.nexus,
            &run.mandate.council,
            run.player(),
            run.clock.day,
        )
    }

    /// A player who works for the goal every ten days, with the same actions the
    /// interface offers. Returns the day of the victory.
    fn play_to_win(iso: &str, scenario: ScenarioId) -> Option<u32> {
        use crate::nexus::{self, ChokepointStatus};
        let mut run = Run::new(iso, scenario, 5);
        let limit = crate::council::scenario_days(scenario);
        let path = match scenario {
            ScenarioId::EnergyCrisis2026 | ScenarioId::Sandbox2026 => "nuc",
            ScenarioId::AiSovereigntyRace => "ai",
            ScenarioId::GlobalStorm => "mil",
            ScenarioId::DebtRescue => "fis",
        };
        while run.clock.day < limit {
            let day = run.clock.day;
            let index = run
                .nations
                .iter()
                .position(|n| n.iso_num == iso)
                .expect("player");
            let government = run.campaign.player_government;
            let straits: Vec<_> = run
                .nexus
                .chokepoints
                .iter()
                .filter(|cp| cp.status != ChokepointStatus::Open)
                .map(|cp| cp.id)
                .collect();
            let player = &mut run.nations[index];
            if matches!(
                scenario,
                ScenarioId::EnergyCrisis2026 | ScenarioId::GlobalStorm
            ) {
                for id in straits {
                    let _ = nexus::escort_chokepoint(&mut run.nexus, player, government, day, id);
                }
            }
            for tier in 1..=3 {
                let id = format!("{path}_t{tier}");
                let _ = nexus::unlock_doctrine(&mut run.nexus, player, government, day, &id);
            }
            if scenario == ScenarioId::AiSovereigntyRace && run.nexus.ai_datacenters.len() < 3 {
                let _ = nexus::build_ai_datacenter(
                    &mut run.nexus,
                    player,
                    government,
                    day,
                    "Test".into(),
                    0.0,
                    0.0,
                    None,
                );
            }
            let proposals = run.mandate.council.proposals.clone();
            for id in proposals {
                let _ = crate::council::approve(
                    &mut run.mandate.council,
                    player,
                    &mut run.campaign,
                    day,
                    &id,
                );
            }
            let in_red = run.nations[index].monthly_balance_b < 0.0;
            let mut nudge = |field: &str, delta: f64| {
                let change = if crate::economy::TAX_FIELDS.contains(&field) {
                    crate::economy::nudge_player_tax
                } else {
                    crate::economy::nudge_player_budget
                };
                let _ = change(
                    iso,
                    &mut run.nations,
                    &run.market,
                    &run.wars,
                    &run.diplomacy,
                    day,
                    field,
                    delta,
                    government,
                );
            };
            let moves: &[(&str, f64)] = match (scenario, in_red) {
                (ScenarioId::GlobalStorm, _) => &[("defense", 0.2)],
                (ScenarioId::DebtRescue, true) => &[
                    ("defense", -0.3),
                    ("infrastructure", -0.3),
                    ("corporate", 0.5),
                    ("wealth", 0.5),
                    ("vat", 0.3),
                ],
                (ScenarioId::Sandbox2026, true) => {
                    &[("defense", -0.3), ("infrastructure", -0.3), ("wealth", 0.2)]
                }
                (ScenarioId::Sandbox2026, false) => &[
                    ("excise", -1.0),
                    ("vat", -0.2),
                    ("income", -0.2),
                    ("welfare", 0.1),
                ],
                _ => &[],
            };
            for (field, delta) in moves {
                nudge(field, *delta);
            }
            let player = &run.nations[index];
            let (needs_plant, kind) = match scenario {
                ScenarioId::Sandbox2026 => (player.electricity_price_idx > 100.0, "wind"),
                ScenarioId::EnergyCrisis2026 | ScenarioId::AiSovereigntyRace => {
                    (player.energy_reserve_ratio < 1.08, "gas")
                }
                _ => (false, ""),
            };
            if needs_plant && player.treasury_b > 0.0 {
                let _ = crate::economy::build_player_plant(
                    iso,
                    &mut run.nations,
                    &run.market,
                    &run.wars,
                    &run.diplomacy,
                    day,
                    kind,
                    government,
                    None,
                );
            }
            run.advance(10);
            if let Some(won) = run.mandate.council.scenario_won {
                let day = run.mandate.council.finales.last().map(|finale| finale.day);
                return day.filter(|_| won);
            }
        }
        None
    }

    #[test]
    fn issue90_every_scenario_can_be_won_before_its_deadline() {
        let mut stuck = Vec::new();
        for scenario in ScenarioId::ALL {
            for iso in ["380", "276", "840"] {
                let day = play_to_win(iso, scenario);
                if day.is_none() {
                    stuck.push(format!("{scenario:?}/{iso}"));
                }
            }
        }
        assert!(stuck.is_empty(), "cannot be won: {stuck:?}");
    }

    fn set_player(run: &mut Run, act: impl FnOnce(&mut crate::economy::NationEconomy)) {
        let iso = run.iso.clone();
        act(run
            .nations
            .iter_mut()
            .find(|nation| nation.iso_num == iso)
            .expect("player"));
    }

    #[test]
    fn issue188_three_doctrines_on_the_first_day_and_waiting_never_win() {
        for iso in ["380", "840", "818", "566"] {
            for path in ["nuc", "fis"] {
                let mut run = Run::new(iso, ScenarioId::Sandbox2026, 5);
                set_player(&mut run, |player| {
                    player.treasury_b = 1000.0;
                });
                let index = run.nations.iter().position(|n| n.iso_num == iso).unwrap();
                for tier in 1..=3 {
                    crate::nexus::unlock_doctrine(
                        &mut run.nexus,
                        &mut run.nations[index],
                        true,
                        0,
                        &format!("{path}_t{tier}"),
                    )
                    .expect("doctrine");
                }
                run.advance(crate::council::scenario_days(ScenarioId::Sandbox2026));
                assert_eq!(
                    run.mandate.council.scenario_won,
                    Some(false),
                    "{iso} {path}"
                );
            }
        }
    }

    #[test]
    fn issue189_three_maneuvers_on_the_first_day_do_not_save_egypt_by_day_70() {
        use crate::economy::{confirm_tax_maneuver, TaxManeuverDraft};
        let mut run = Run::new("818", ScenarioId::DebtRescue, 5);
        for (field, rate) in [("income", 40.1), ("vat", 17.0), ("pensions", 3.0)] {
            let mut draft = TaxManeuverDraft::default();
            draft.set(field, rate);
            confirm_tax_maneuver(
                "818",
                &mut run.nations,
                &run.market,
                &run.wars,
                &run.diplomacy,
                0,
                &draft,
                true,
            )
            .expect("maneuver");
        }
        // The rally, the debate and the end of the strike of the issue.
        run.advance(60);
        set_player(&mut run, |player| player.shift_approval(20.0));
        run.advance(10);
        assert_eq!(run.mandate.council.scenario_won, None);
        // Even with the figures of the goal in hand it has to last.
        for day in 70..170 {
            set_player(&mut run, |player| {
                player.spread_bps = 100.0;
                player.monthly_balance_b = 1.0;
            });
            run.advance(1);
            assert_eq!(run.mandate.council.scenario_won, None, "day {day}");
        }
    }

    #[test]
    fn issue218_nobody_weathers_the_storm_on_the_first_day() {
        use crate::nexus::{escort_chokepoint, unlock_doctrine, ChokepointId, ChokepointStatus};
        // A superpower, an average nation and a small one.
        for iso in ["840", "380", "233"] {
            let mut run = Run::new(iso, ScenarioId::GlobalStorm, 5);
            let opening = run.player().military_strength;
            set_player(&mut run, |player| {
                player.treasury_b = 1000.0;
                player.stability_pct = 90.0;
            });
            let index = run.nations.iter().position(|n| n.iso_num == iso).unwrap();
            for tier in 1..=3 {
                let id = format!("mil_t{tier}");
                unlock_doctrine(&mut run.nexus, &mut run.nations[index], true, 0, &id)
                    .expect("doctrine");
            }
            let escort = |run: &mut Run| {
                let day = run.clock.day;
                escort_chokepoint(
                    &mut run.nexus,
                    &mut run.nations[index],
                    true,
                    day,
                    ChokepointId::TaiwanStrait,
                )
            };
            escort(&mut run).expect("escort");
            assert!(escort(&mut run).is_err(), "{iso}: one convoy at a time");
            assert!(!progress(&run).completed, "{iso} day 0");
            let goal = (opening + 10.0).clamp(55.0, 95.0);
            assert!(
                progress(&run).goal_text.contains(&format!("/{goal:.0} ")),
                "{iso}: {}",
                progress(&run).goal_text
            );
            let taiwan = |run: &Run| {
                run.nexus
                    .chokepoints
                    .iter()
                    .find(|cp| cp.id == ChokepointId::TaiwanStrait)
                    .map(|cp| cp.status)
            };
            run.advance(89);
            assert_eq!(taiwan(&run), Some(ChokepointStatus::Tension), "{iso}");
            run.advance(1);
            assert_eq!(taiwan(&run), Some(ChokepointStatus::Open), "{iso}");
            assert_eq!(run.mandate.council.scenario_won, None, "{iso}");
        }
    }

    /// Every scenario against the same nation in the sandbox.
    #[test]
    fn scenario_shocks_last_until_the_player_acts() {
        use crate::nexus::{ChokepointId, ChokepointStatus};
        let status = |run: &Run, id| {
            run.nexus
                .chokepoints
                .iter()
                .find(|cp| cp.id == id)
                .map(|cp| cp.status)
        };
        for iso in ["380", "250", "276", "840"] {
            let mut base = Run::new(iso, ScenarioId::Sandbox2026, 3);
            let mut energy = Run::new(iso, ScenarioId::EnergyCrisis2026, 3);
            let mut debt = Run::new(iso, ScenarioId::DebtRescue, 3);
            let mut race = Run::new(iso, ScenarioId::AiSovereigntyRace, 3);
            let mut storm = Run::new(iso, ScenarioId::GlobalStorm, 3);
            for day in [1, 30] {
                for run in [&mut base, &mut energy, &mut debt, &mut race, &mut storm] {
                    let days = day - run.clock.day;
                    run.advance(days);
                    let scenario = run.nexus.scenario;
                    assert!(
                        !progress(run).completed,
                        "{iso} {scenario:?} completed on day {day}"
                    );
                }
                let calm = base.player();
                assert!(
                    energy.player().energy_reserve_ratio <= calm.energy_reserve_ratio - 0.05,
                    "{iso} day {day}"
                );
                assert!(
                    energy.player().electricity_price_idx >= calm.electricity_price_idx + 20.0,
                    "{iso} day {day}"
                );
                assert!(
                    debt.player().spread_bps >= calm.spread_bps + 80.0,
                    "{iso} day {day}: {} vs {}",
                    debt.player().spread_bps,
                    calm.spread_bps
                );
                assert!(debt.player().spread_bps > 135.0, "{iso} day {day}");
                assert!(
                    race.player().treasury_b >= calm.treasury_b + 8.0,
                    "{iso} day {day}"
                );
                assert_eq!(
                    status(&race, ChokepointId::TaiwanStrait),
                    Some(ChokepointStatus::Tension)
                );
                assert!(
                    storm.player().electricity_price_idx > calm.electricity_price_idx + 2.0,
                    "{iso} day {day}"
                );
            }
            energy.advance(200);
            storm.advance(200);
            assert_eq!(
                status(&energy, ChokepointId::Hormuz),
                Some(ChokepointStatus::Blockaded)
            );
            assert_eq!(
                status(&storm, ChokepointId::TaiwanStrait),
                Some(ChokepointStatus::Blockaded)
            );
        }
    }

    #[test]
    fn escorting_the_straits_ends_the_energy_shock_for_good() {
        use crate::nexus::{escort_chokepoint, ChokepointId, ChokepointStatus};
        let mut run = Run::new("380", ScenarioId::EnergyCrisis2026, 3);
        run.advance(5);
        let shocked = run.player().energy_reserve_ratio;
        let day = run.clock.day;
        for id in [ChokepointId::Hormuz, ChokepointId::Suez] {
            let iso = run.iso.clone();
            let player = run
                .nations
                .iter_mut()
                .find(|nation| nation.iso_num == iso)
                .expect("player");
            player.treasury_b = 50.0;
            player.military_strength = 80.0;
            escort_chokepoint(&mut run.nexus, player, true, day, id).expect("escort");
        }
        // The next tick lifts the shock, the one after recalculates the grid.
        run.advance(2);
        let relieved = run.player().energy_reserve_ratio;
        assert!(relieved >= shocked + 0.05, "{shocked} -> {relieved}");
        run.advance(1);
        assert!((run.player().energy_reserve_ratio - relieved).abs() < 0.021);
        // A later flare-up at Hormuz must not bring the opening shock back.
        run.nexus.set_chokepoint(
            ChokepointId::Hormuz,
            ChokepointStatus::Blockaded,
            60,
            "test",
        );
        run.advance(1);
        assert_eq!(run.player().scenario_reserve_shock, 0.0);
    }

    #[test]
    fn red_phone_spread_choices_outlive_the_next_recalculation() {
        use crate::nexus::{build_spread_emergency_call, resolve_red_phone_choice};
        let mut run = Run::new("380", ScenarioId::DebtRescue, 3);
        let mut control = Run::new("380", ScenarioId::DebtRescue, 3);
        run.advance(10);
        control.advance(10);
        run.nexus.pending_call = Some(build_spread_emergency_call(run.player()));
        resolve_red_phone_choice(
            "380",
            &mut run.nexus,
            &mut run.nations,
            &mut run.intel,
            true,
            10,
            "fiscal_shield",
        )
        .expect("choice");
        run.advance(1);
        control.advance(1);
        assert!(run.player().spread_bps <= control.player().spread_bps - 44.0);
        // It fades by 15 bps at each month end instead of vanishing overnight.
        run.advance(20);
        assert_eq!(run.nexus.red_phone_spread_bps, -30.0);
        run.advance(60);
        assert_eq!(run.nexus.red_phone_spread_bps, 0.0);
    }

    fn phone(run: &mut Run, call: crate::nexus::RedPhoneCall, choice: &str) {
        run.nexus.pending_call = Some(call);
        let day = run.clock.day;
        crate::nexus::resolve_red_phone_choice(
            "380",
            &mut run.nexus,
            &mut run.nations,
            &mut run.intel,
            true,
            day,
            choice,
        )
        .unwrap_or_else(|error| panic!("{choice}: {error}"));
    }

    /// Issue #115: each paid energy effect is there the next day and gone at its term.
    #[test]
    fn energy_effects_last_exactly_their_declared_days() {
        use crate::nexus::*;
        type Act = fn(&mut Run);
        let rich = |run: &mut Run| {
            let player = run.nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
            player.treasury_b = 200.0;
        };
        fn war_op(run: &mut Run, op: TacticalWarOp) {
            execute_tactical_war_op(
                "380",
                &mut run.nexus,
                &mut run.nations,
                &mut run.wars,
                10,
                "643",
                op,
                true,
            )
            .unwrap();
        }
        // (days, nation touched, reserve sign, price sign, action)
        let cases: [(&str, u32, &str, f64, f64, Act); 7] = [
            ("reserves", 60, "380", 0.0, -1.0, |run| {
                let call = build_chokepoint_call(&run.nexus, ChokepointId::Suez, run.player(), "");
                phone(run, call, "reserves");
            }),
            ("spot", 45, "380", 1.0, 0.0, |run| {
                let call = build_grid_blackout_call(run.player(), 0.0);
                phone(run, call, "spot_import");
            }),
            ("coal", 60, "380", 1.0, 0.0, |run| {
                let call = build_grid_blackout_call(run.player(), 0.0);
                phone(run, call, "coal_overdrive");
            }),
            ("pact", 90, "380", 1.0, 0.0, |run| {
                let player = run.player().clone();
                open_council_red_phone(
                    &mut run.nexus,
                    &player,
                    Some("250"),
                    Some("Francia"),
                    true,
                    10,
                )
                .unwrap();
                let call = run.nexus.pending_call.clone().unwrap();
                phone(run, call, "foreign_energy_pact");
            }),
            ("cyber", CYBER_GRID_DAYS, "643", -1.0, 1.0, |run| {
                war_op(run, TacticalWarOp::CyberGridAttack);
            }),
            ("drones", DRONE_GRID_DAYS, "643", -1.0, 0.0, |run| {
                war_op(run, TacticalWarOp::DronePlantStrike);
            }),
            ("energy summit", 90, "380", 0.0, -1.0, |run| {
                crate::diplomacy::hold_summit(
                    "380",
                    &mut run.diplomacy,
                    &mut run.intel,
                    &run.wars,
                    &mut run.nations,
                    10,
                    "250",
                    crate::diplomacy::SummitTrack::Energy,
                    false,
                    0.0,
                )
                .unwrap();
            }),
        ];
        for (name, days, iso, reserve, price, act) in cases {
            let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
            crate::foreign::open_front(
                "380",
                "380",
                "643",
                &mut run.nations,
                &mut run.wars,
                &mut run.intel,
                &mut run.diplomacy,
                0,
            );
            run.advance(10);
            rich(&mut run);
            act(&mut run);
            // Same world, same day, with and without the effect.
            let gap = |run: &Run| {
                let mut with = Run::new("380", ScenarioId::Sandbox2026, 5);
                with.clone_world(run);
                let mut without = Run::new("380", ScenarioId::Sandbox2026, 5);
                without.clone_world(run);
                for nation in &mut without.nations {
                    nation.energy_effects.clear();
                }
                with.advance(1);
                without.advance(1);
                let (a, b) = (with.nation(iso), without.nation(iso));
                (
                    a.energy_reserve_ratio - b.energy_reserve_ratio,
                    a.electricity_price_idx - b.electricity_price_idx,
                )
            };
            let check = |when: &str, (dr, dp): (f64, f64)| {
                assert!(
                    reserve * dr >= 0.0 && (reserve == 0.0) == (dr.abs() < 0.005),
                    "{name} {when}: reserve {dr}"
                );
                assert!(
                    price * dp >= 0.0 && (price == 0.0 || dp.abs() > 0.5),
                    "{name} {when}: price {dp}"
                );
            };
            check("next day", gap(&run));
            run.advance(days - 2);
            check("last day", gap(&run));
            run.advance(1);
            assert_eq!(run.nation(iso).energy_effects.len(), 1, "{name}");
            run.advance(1);
            assert!(run.nation(iso).energy_effects.is_empty(), "{name}");
        }
    }

    #[test]
    fn slowing_data_centers_needs_them_and_frees_their_real_load() {
        use crate::nexus::*;
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(5);
        let idle = build_grid_blackout_call(run.player(), run.nexus.active_ai_power_gw());
        assert!(idle.choices.iter().all(|c| c.id != "throttle_ai"));
        run.nexus.ai_datacenters.push(AiDataCenter {
            region: "Lombardia".into(),
            lat: 45.6,
            lon: 9.7,
            power_gw: 4.0,
            build_days_left: 0,
            active: true,
        });
        run.advance(2);
        let busy = run.player().energy_reserve_ratio;
        let call = build_grid_blackout_call(run.player(), run.nexus.active_ai_power_gw());
        assert!(call.choices.iter().any(|c| c.id == "throttle_ai"));
        phone(&mut run, call, "throttle_ai");
        run.advance(1);
        assert_eq!(run.player().ai_datacenter_load_gw, 0.0);
        assert!(run.player().energy_reserve_ratio > busy);
    }

    /// A run whose player has just received an ultimatum from Russia.
    fn run_with_ultimatum(government: bool, day: u32) -> Run {
        let mut run = Run::new_with_role("380", government, ScenarioId::Sandbox2026, 5);
        run.advance(day);
        let player = run.nations.iter_mut().find(|n| n.iso_num == "380").unwrap();
        player.treasury_b = 80.0;
        run.wars.crisis = Some(crate::war::AiCrisis {
            attacker: "643".into(),
            defender: "380".into(),
            stage: crate::war::CrisisStage::Ultimatum,
            notified: false,
            answered: false,
        });
        run
    }

    fn day_with_call(run: &mut Run) -> Option<crate::nexus::RedPhoneCall> {
        run.advance(1);
        run.last_call.take()
    }

    /// Issue #89: an ultimatum reaches the player once, with three real answers.
    #[test]
    fn the_player_can_answer_an_ultimatum_in_three_ways() {
        use crate::nexus::resolve_ultimatum_choice;
        let mut outcomes = Vec::new();
        for choice in [
            "ultimatum_accept",
            "ultimatum_negotiate",
            "ultimatum_reject",
        ] {
            let mut run = run_with_ultimatum(true, 5);
            let call = day_with_call(&mut run).expect("the phone rings");
            assert_eq!(call.speaker_iso, "643");
            assert!(call.choices.iter().any(|c| c.id == choice));
            assert!(day_with_call(&mut run).is_none(), "it rings only once");
            let (relation, cash) = (run.intel.relation("643", "380"), run.player().treasury_b);
            let day = run.clock.day;
            let mut answer = |government| {
                resolve_ultimatum_choice(
                    "380",
                    &mut run.nexus,
                    &mut run.wars,
                    &mut run.diplomacy,
                    &mut run.nations,
                    &mut run.intel,
                    government,
                    day,
                    choice,
                )
            };
            assert!(answer(false).is_err(), "not from the opposition");
            answer(true).expect("answered");
            assert!(answer(true).is_err(), "only one answer");
            outcomes.push((
                run.intel.relation("643", "380") - relation,
                cash - run.player().treasury_b > 1.0,
                0.0,
                run.wars.crisis.as_ref().map(|c| (c.stage, c.answered)),
                run.diplomacy.initiative.memory_score("643", "380", day),
            ));
        }
        use crate::war::CrisisStage::*;
        assert_eq!(outcomes[0], (20.0, true, 0.0, None, 12.0));
        assert_eq!(outcomes[1], (12.0, false, 0.0, Some((Demand, false)), 0.0));
        assert_eq!(
            outcomes[2],
            (-10.0, false, 0.0, Some((Ultimatum, true)), -12.0)
        );
    }

    #[test]
    fn in_opposition_the_government_answers_the_ultimatum() {
        let mut run = run_with_ultimatum(false, 5);
        assert!(day_with_call(&mut run).is_none());
        let crisis = run.wars.crisis.as_ref().expect("still open");
        assert_eq!(crisis.stage, crate::war::CrisisStage::Demand);
    }

    /// Silence is a refusal: at month end the threat is carried out.
    #[test]
    fn an_ignored_ultimatum_has_consequences() {
        let mut run = run_with_ultimatum(true, 149);
        run.intel.set_relation_pair("643", "380", -80.0);
        run.intel.remove_sanction("380", "643", "380");
        run.diplomacy
            .initiative
            .remember("643", "380", crate::initiative::MemoryKind::Attack, 5);
        run.advance(1);
        assert!(run.wars.crisis.is_none());
        assert!(
            run.wars.at_war("643", "380") || run.intel.sanctions_against("643", "380"),
            "nothing happened"
        );
    }

    /// Issue #89: five passive years change the world without the player, and the
    /// same seed always gives the same story.
    #[test]
    fn nations_act_on_their_own_for_five_years() {
        let story = |iso: &str, seed: u64| {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, seed);
            let alliances = |run: &Run| {
                run.nations
                    .iter()
                    .filter(|n| n.is_major && n.iso_num != iso)
                    .map(|n| (n.iso_num.clone(), n.alliances.clone()))
                    .collect::<Vec<_>>()
            };
            let before = alliances(&run);
            let (mut disputes, mut calls, mut open) = (Vec::new(), 0, None);
            let mut steps = std::collections::BTreeSet::new();
            for _ in 0..1825 {
                run.advance(1);
                run.mandate.outcome = None;
                calls += u32::from(
                    run.last_call
                        .take()
                        .is_some_and(|c| c.id == crate::initiative::ULTIMATUM_CALL),
                );
                if let Some(crisis) = &run.wars.crisis {
                    steps.insert(format!("{:?}", crisis.stage));
                    let pair = (crisis.attacker.clone(), crisis.defender.clone());
                    if open.as_ref() != Some(&pair) {
                        disputes.push((run.clock.day, pair.clone()));
                        open = Some(pair);
                    }
                } else {
                    open = None;
                }
            }
            let after = alliances(&run);
            let changed = before.iter().zip(&after).filter(|(a, b)| a != b).count();
            (
                disputes,
                calls,
                steps,
                changed,
                after,
                run.diplomacy.initiative.clone(),
            )
        };
        std::thread::scope(|scope| {
            for (iso, seed) in [("380", 1), ("380", 2), ("250", 3), ("840", 4)] {
                scope.spawn(move || {
                    let first = story(iso, seed);
                    eprintln!(
                        "{iso}/{seed}: disputes={} calls={} alliances={} memories={}",
                        first.0.len(),
                        first.1,
                        first.3,
                        first.5.memories.len()
                    );
                    assert!(first.0.iter().all(|(_, (attacker, _))| attacker != iso));
                    assert!((2..=20).contains(&first.0.len()), "{iso}/{seed}");
                    assert_eq!(first.2.len(), 3, "{iso}/{seed}: every step is seen");
                    assert!(first.3 >= 1, "{iso}/{seed}: alliances never moved");
                    assert_eq!(first, story(iso, seed), "{iso}/{seed}: not repeatable");
                });
            }
        });
    }

    #[test]
    fn agendas_are_saved_and_older_saves_get_new_ones() {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(3);
        let agendas = run.diplomacy.initiative.agendas.clone();
        let majors = run.nations.iter().filter(|n| n.is_major && !n.annexed);
        assert_eq!(agendas.len(), majors.count());
        assert!(agendas.values().filter(|a| a.rival.is_some()).count() >= 5);
        let mut saved = serde_json::to_value(&run.diplomacy).unwrap();
        let same: crate::diplomacy::DiplomacyState = serde_json::from_value(saved.clone()).unwrap();
        assert_eq!(same.initiative, run.diplomacy.initiative);

        saved.as_object_mut().unwrap().remove("initiative");
        run.diplomacy = serde_json::from_value(saved).unwrap();
        assert!(run.diplomacy.initiative.agendas.is_empty());
        run.advance(1);
        assert_eq!(run.diplomacy.initiative.agendas.len(), agendas.len());
        let old: crate::war::AiCrisis =
            serde_json::from_str(r#"{"attacker":"643","defender":"804"}"#).unwrap();
        assert_eq!(old.stage, crate::war::CrisisStage::Ultimatum);
    }

    /// Aid, sanctions and broken treaties stay in the mind of who lived them.
    #[test]
    fn nations_remember_what_the_player_did() {
        use crate::initiative::{attitude, MemoryKind};
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.advance(2);
        let state = &mut run.diplomacy.initiative;
        state.remember("250", "380", MemoryKind::Aid, 10);
        state.remember("250", "380", MemoryKind::Aid, 20);
        assert_eq!(state.memories.len(), 1);
        assert_eq!(state.memory_score("250", "380", 20), 15.0);
        state.remember("250", "380", MemoryKind::Betrayal, 20);
        assert!(state.memory_score("250", "380", 20) < 0.0);
        assert!(state.memory_score("250", "380", 1500).abs() < 5.0);
        let text = attitude(
            &run.diplomacy.initiative,
            run.nation("250"),
            run.player(),
            &run.wars,
            &run.intel,
            20,
        );
        assert!(text.contains("trattato revocato"), "{text}");
    }

    /// Issue #116: opposition, no capital, no cash, two calls on the same day.
    #[test]
    fn red_phone_is_for_the_government_and_costs_what_it_says() {
        use crate::nexus::*;
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        let index = run.nations.iter().position(|n| n.iso_num == "380").unwrap();
        run.nations[index].treasury_b = -5.0;
        let poor = run.player().clone();
        let open = |run: &mut Run, government, day| {
            open_council_red_phone(&mut run.nexus, &poor, None, None, government, day)
        };
        assert!(open(&mut run, false, 0)
            .unwrap_err()
            .contains("opposizione"));
        assert!(run.nexus.pending_call.is_none());
        open(&mut run, true, 0).expect("first call");

        // Every call keeps at least one free way out, and refuses the rest.
        let calls = [
            build_chokepoint_call(&run.nexus, ChokepointId::Hormuz, &poor, ""),
            build_grid_blackout_call(&poor, 0.0),
            build_spread_emergency_call(&poor),
        ];
        for call in calls {
            let mut free = 0;
            for choice in &call.choices {
                run.nexus.pending_call = Some(call.clone());
                let refused = red_phone_refusal(&run.nexus, &poor, &choice.id).is_some();
                let mut nations = run.nations.clone();
                let result = resolve_red_phone_choice(
                    "380",
                    &mut run.nexus,
                    &mut nations,
                    &mut run.intel,
                    true,
                    0,
                    &choice.id,
                );
                assert_eq!(result.is_err(), refused, "{}", choice.id);
                if refused {
                    assert_eq!(nations[index], run.nations[index]);
                    assert!(run.nexus.pending_call.is_some());
                }
                free += u32::from(!refused);
            }
            assert!(free >= 1, "{}", call.id);
        }

        run.nexus.pending_call = None;
        assert!(open(&mut run, true, 0).unwrap_err().contains("30 giorni"));
        // The wait is saved with the game.
        run.nexus = serde_json::from_str(&serde_json::to_string(&run.nexus).unwrap()).unwrap();
        assert!(open(&mut run, true, 29).is_err());
        open(&mut run, true, 30).expect("after the wait");
    }

    /// Issue #128: the cap follows GDP, and an income never lowers the treasury.
    #[test]
    fn no_income_lowers_a_large_treasury() {
        use crate::nexus::{build_spread_emergency_call, resolve_red_phone_choice};
        use crate::war::{apply_treaty_to_nations, TreatyTerm};
        const CASH: f64 = 4000.0;
        let rich = || {
            let mut run = Run::new("840", ScenarioId::Sandbox2026, 7);
            let usa = run.nations.iter_mut().find(|n| n.iso_num == "840").unwrap();
            usa.treasury_b = CASH;
            run
        };

        let mut run = rich();
        run.nexus.pending_call = Some(build_spread_emergency_call(run.player()));
        resolve_red_phone_choice(
            "840",
            &mut run.nexus,
            &mut run.nations,
            &mut run.intel,
            true,
            10,
            "fiscal_shield",
        )
        .expect("choice");
        let raised = crate::events::scale_treasury_b(1.2, run.player().gdp_b);
        assert!((run.player().treasury_b - CASH - raised).abs() < 1e-6);

        let mut run = rich();
        run.nexus.unlocked_doctrines.push("fis_t1".into());
        let bonus = run.nexus.doctrine_modifiers().monthly_treasury_bonus_b;
        assert!(bonus > 0.0);
        crate::nexus::tick_nexus_daily(
            "840",
            &mut run.nexus,
            &mut run.nations,
            &mut run.market,
            &run.wars,
            30,
            true,
            true,
        );
        assert!((run.player().treasury_b - CASH - bonus).abs() < 0.011);

        // Reparations come month by month: only an annexation takes the cash at once.
        {
            let term = TreatyTerm::Annexation;
            let mut run = rich();
            let loser = run.nations.iter_mut().find(|n| n.iso_num == "124").unwrap();
            loser.treasury_b = 50.0;
            apply_treaty_to_nations(
                &mut run.nations,
                &mut run.intel,
                &mut run.wars.aftermath,
                "840",
                "124",
                term,
                true,
            );
            assert_eq!(run.player().treasury_b, CASH + 50.0, "{term:?}");
        }

        // Small economies keep the classic cap; above it the cash stays as it is.
        let mut italy = crate::economy::economy_for("380").unwrap();
        italy.treasury_b = 2499.0;
        italy.move_treasury(5.0);
        assert_eq!(italy.treasury_b, 2500.0);
        italy.treasury_b = 2600.0;
        italy.move_treasury(5.0);
        assert_eq!(italy.treasury_b, 2600.0);
    }

    #[test]
    fn the_wait_does_not_block_calls_made_by_the_game() {
        use crate::nexus::*;
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
        run.nexus.last_council_call_day = Some(59);
        run.clock.day = 60;
        let index = run.nations.iter().position(|n| n.iso_num == "380").unwrap();
        run.nations[index].spread_bps = 400.0;
        tick_nexus_daily(
            "380",
            &mut run.nexus,
            &mut run.nations,
            &mut run.market,
            &run.wars,
            60,
            true,
            true,
        );
        assert!(run.nexus.pending_call.is_some());
    }

    /// Hungary and Japan used to default without ever being warned.
    #[test]
    fn no_default_comes_without_a_warning() {
        for iso in ["348", "392"] {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 7);
            for _ in 0..1825 {
                let warned = run.mandate.last_default_warning_day;
                run.advance(1);
                run.mandate.streak = 0;
                if run.mandate.outcome.take().as_deref() == Some("Default sovrano") {
                    assert!(warned > 0, "{iso} defaults on day {}", run.clock.day);
                    break;
                }
            }
        }
    }

    #[test]
    fn active_data_centres_weigh_on_the_grid_every_day() {
        use crate::nexus::{AiDataCenter, AI_DATACENTER_POWER_GW};
        let site = |build_days_left| AiDataCenter {
            region: "Lombardia".into(),
            lat: 45.6,
            lon: 9.7,
            power_gw: AI_DATACENTER_POWER_GW,
            build_days_left,
            active: true,
        };
        let mut base = Run::new("380", ScenarioId::Sandbox2026, 5);
        let mut loaded = Run::new("380", ScenarioId::Sandbox2026, 5);
        let mut building = Run::new("380", ScenarioId::Sandbox2026, 5);
        loaded.nexus.ai_datacenters = vec![site(0), site(0), site(0)];
        building.nexus.ai_datacenters = vec![site(90), site(90), site(90)];
        // The factor set at the end of a day enters the next recalculation.
        for run in [&mut base, &mut loaded, &mut building] {
            run.advance(1);
        }
        for _ in 0..35 {
            for run in [&mut base, &mut loaded, &mut building] {
                run.advance(1);
            }
            let day = base.clock.day;
            let (calm, heavy) = (base.player(), loaded.player());
            assert!(
                heavy.energy_reserve_ratio <= calm.energy_reserve_ratio - 0.05,
                "day {day}: {} vs {}",
                heavy.energy_reserve_ratio,
                calm.energy_reserve_ratio
            );
            let extra = heavy.energy_demand_gw() - calm.energy_demand_gw();
            assert!((3.9..=4.5).contains(&extra), "day {day}: +{extra} GW");
            assert!(heavy.electricity_price_idx > calm.electricity_price_idx);
            assert_eq!(
                building.player().energy_reserve_ratio,
                calm.energy_reserve_ratio
            );
        }
        assert!(loaded.player().approval_pct < base.player().approval_pct);
        for dc in &mut loaded.nexus.ai_datacenters {
            dc.active = false;
        }
        base.advance(2);
        loaded.advance(2);
        assert!(
            (loaded.player().energy_reserve_ratio - base.player().energy_reserve_ratio).abs()
                <= 0.011
        );
    }

    #[test]
    fn doctrine_reserve_bills_and_spread_survive_the_daily_recalculation() {
        for (node, energy) in [("nuc_t1", true), ("fis_t1", false)] {
            let mut base = Run::new("380", ScenarioId::Sandbox2026, 5);
            let mut run = Run::new("380", ScenarioId::Sandbox2026, 5);
            run.nexus.unlocked_doctrines.push(node.into());
            for days in [2, 30] {
                base.advance(days);
                run.advance(days);
                let (calm, chosen) = (base.player(), run.player());
                if energy {
                    assert!(chosen.energy_reserve_ratio >= calm.energy_reserve_ratio + 0.02);
                    assert!(chosen.electricity_price_idx <= calm.electricity_price_idx - 8.0);
                } else {
                    assert!(chosen.spread_bps <= calm.spread_bps - 25.0);
                }
            }
        }
    }

    #[test]
    fn scenario_factors_survive_save_and_load() {
        for scenario in [
            ScenarioId::EnergyCrisis2026,
            ScenarioId::DebtRescue,
            ScenarioId::GlobalStorm,
        ] {
            let mut live = Run::new("380", scenario, 9);
            live.advance(10);
            let mut loaded = Run::new("380", ScenarioId::Sandbox2026, 9);
            loaded.advance(10);
            loaded.nexus = serde_json::from_str(&serde_json::to_string(&live.nexus).expect("json"))
                .expect("nexus");
            loaded.nations =
                serde_json::from_str(&serde_json::to_string(&live.nations).expect("json"))
                    .expect("nations");
            live.nexus.pending_vfx.clear();
            assert_eq!(loaded.nexus, live.nexus);
            live.advance(1);
            loaded.advance(1);
            let (a, b) = (live.player(), loaded.player());
            assert_eq!(a.energy_reserve_ratio, b.energy_reserve_ratio);
            assert!((a.spread_bps - b.spread_bps).abs() < 2.0, "{scenario:?}");
        }
    }

    #[test]
    fn no_major_nation_keeps_a_promise_without_acting() {
        use crate::mandate::PromiseStatus;
        let majors: Vec<String> = Run::new("380", ScenarioId::Sandbox2026, 1)
            .nations
            .iter()
            .filter(|nation| nation.is_major || nation.iso_num == "380")
            .map(|nation| nation.iso_num.clone())
            .collect();
        assert!(majors.len() >= 50);
        for iso in &majors {
            let mut run = Run::new(iso, ScenarioId::Sandbox2026, 11);
            assert_eq!(run.mandate.promises.len(), 3, "{iso}");
            for day in [1, 60, 359] {
                let days = day - run.clock.day;
                run.advance(days);
                run.mandate.outcome = None;
                for promise in &run.mandate.promises {
                    assert_eq!(
                        promise.status,
                        PromiseStatus::Active,
                        "{iso} day {day}: {}",
                        promise.id
                    );
                    assert_eq!(promise.hold_days, 0, "{iso} day {day}: {}", promise.id);
                    assert!(
                        day > 1 || promise.progress < 100,
                        "{iso} starts with {} done",
                        promise.id
                    );
                }
                assert!(
                    run.mandate.objectives.iter().all(|goal| !goal.done),
                    "{iso} day {day}: {:?}",
                    run.mandate.objectives
                );
            }
        }
    }

    /// About 1.7 wars in five years, rarely none (48 games): the floor is on the total.
    #[test]
    fn five_years_bring_announced_wars_that_end() {
        let total = std::sync::atomic::AtomicUsize::new(0);
        std::thread::scope(|scope| {
            let total = &total;
            for (iso, seed) in [("380", 1), ("380", 2), ("250", 3), ("840", 4)] {
                scope.spawn(move || {
                    let mut run = Run::new(iso, ScenarioId::Sandbox2026, seed);
                    let mut announced = None;
                    let mut declared = 0;
                    let mut busy_days = 0;
                    for _ in 0..1825 {
                        let fronts = run.wars.fronts.len();
                        run.advance(1);
                        run.mandate.outcome = None;
                        let today = run.clock.day as i32;
                        for war in run.wars.fronts.iter().filter(|w| w.start_day == today) {
                            declared += 1;
                            assert_eq!(
                                announced,
                                Some((war.attacker.clone(), war.defender.clone())),
                                "{iso}/{seed}: war without a crisis first"
                            );
                        }
                        assert!(run.wars.fronts.len() <= fronts + 1);
                        announced = run
                            .wars
                            .crisis
                            .clone()
                            .map(|crisis| (crisis.attacker, crisis.defender));
                        busy_days += u32::from(run.wars.fronts.iter().any(|war| war.start_day > 0));
                    }
                    assert!(declared <= 10, "{iso}/{seed}: {declared} wars");
                    assert!(busy_days < 1700, "{iso}/{seed}: {busy_days} days at war");
                    total.fetch_add(declared, std::sync::atomic::Ordering::Relaxed);
                });
            }
        });
        assert!(total.into_inner() >= 2);
    }

    #[test]
    fn issue127_three_years_live_events_no_repeat_under_cooldown() {
        use crate::events::{resolve_choice, EventState, CRISIS_REPEAT_COOLDOWN_DAYS};
        for iso in ["380", "250", "724", "276", "084"] {
            for seed in 1u64..=3 {
                let mut run = Run::new(iso, ScenarioId::Sandbox2026, seed);
                let mut events = EventState::default();
                let mut seen: std::collections::HashMap<String, u32> =
                    std::collections::HashMap::new();
                let mut roll_seed = seed.wrapping_mul(0x517C_C1B7_2722_0A95) | 1;
                for _ in 0..1080 {
                    super::advance_day(
                        &mut super::WorldDay {
                            player: iso,
                            clock: &mut run.clock,
                            market: &mut run.market,
                            climate: &mut run.climate,
                            wars: &mut run.wars,
                            intel: &mut run.intel,
                            diplomacy: &mut run.diplomacy,
                            campaign: &mut run.campaign,
                            events: &mut events,
                            mandate: &mut run.mandate,
                            nexus: &mut run.nexus,
                            nations: &mut run.nations,
                            news: &mut run.news,
                        },
                        false,
                        &mut || {
                            roll_seed ^= roll_seed << 13;
                            roll_seed ^= roll_seed >> 7;
                            roll_seed ^= roll_seed << 17;
                            (roll_seed >> 11) as f64 / (1u64 << 53) as f64
                        },
                    );
                    run.nexus.pending_call = None;
                    run.mandate.outcome = None;
                    if let Some(pending) = events.pending.clone() {
                        if let Some(&prev) = seen.get(&pending.template_id) {
                            assert!(
                                run.clock.day >= prev + CRISIS_REPEAT_COOLDOWN_DAYS,
                                "{iso}/seed {seed}: {} repeated day {prev} -> {}",
                                pending.template_id,
                                run.clock.day
                            );
                        }
                        seen.insert(pending.template_id.clone(), run.clock.day);
                        let pick = pending
                            .choices
                            .first()
                            .expect("every crisis must have an affordable choice");
                        resolve_choice(
                            iso,
                            &mut events,
                            &mut run.nations,
                            &mut run.campaign,
                            &mut run.intel,
                            &run.market,
                            &run.wars,
                            &run.diplomacy,
                            run.clock.day,
                            &pick.id,
                        )
                        .expect("affordable choice resolves");
                    }
                }
            }
        }
    }

    /// Opposition run up to the first election with every affordable campaign
    /// and parliamentary action taken each day.
    fn active_opposition_run(iso: &str, seed: u64) -> Run {
        use crate::campaign::{execute, CampaignAction};
        use crate::politics::{perform_opposition, OppositionAction};
        let mut active = Run::new_with_role(iso, false, ScenarioId::Sandbox2026, seed);
        for _ in 0..181 {
            let day = active.clock.day;
            if let Some(player) = active.nations.iter_mut().find(|n| n.iso_num == iso) {
                for action in [
                    CampaignAction::FundraiserConvention,
                    CampaignAction::PiazzaRally,
                    CampaignAction::SocialBlitz,
                    CampaignAction::RegionalTour,
                ] {
                    let _ = execute(&mut active.campaign, player, day, action);
                }
                for opp in [
                    OppositionAction::ShadowBudget,
                    OppositionAction::MediaCampaign,
                    OppositionAction::Obstruction,
                ] {
                    let _ = perform_opposition(player, &mut active.campaign, day, opp);
                }
            }
            active.advance(1);
        }
        active
    }

    #[test]
    fn issue137_passive_opposition_rarely_wins_and_active_campaign_helps() {
        let countries = [
            "840", "276", "392", "250", "826", "380", "643", "724", "156", "356", "076", "410",
        ];
        let mut passive_wins = 0usize;
        let mut active_wins = 0usize;
        let mut active_better_support = 0usize;
        for iso in countries {
            let (mut passive_here, mut active_here) = (0usize, 0usize);
            for seed in 1u64..=5 {
                let mut passive = Run::new_with_role(iso, false, ScenarioId::Sandbox2026, seed);
                passive.advance(181);
                if passive.campaign.player_government {
                    passive_here += 1;
                }
                let report_p = passive
                    .campaign
                    .last_election_report
                    .clone()
                    .expect("election report must exist");
                assert!(!report_p.drivers.is_empty());

                let active = active_opposition_run(iso, seed);
                if active.campaign.player_government {
                    active_here += 1;
                }
                let report_a = active
                    .campaign
                    .last_election_report
                    .clone()
                    .expect("active election report");
                if report_a.player_support_after > report_p.player_support_after {
                    active_better_support += 1;
                }
            }
            // One nation can hide inside a good total: UK and France used to win
            // every time while the sum stayed under the limit.
            assert!(
                passive_here <= 2,
                "{iso}: passive opposition won {passive_here}/5 first elections"
            );
            assert!(
                active_here > passive_here,
                "{iso}: campaigning must pay: active={active_here}/5, passive={passive_here}/5"
            );
            passive_wins += passive_here;
            active_wins += active_here;
        }
        eprintln!(
            "issue137: passive_wins={passive_wins}/60, active_wins={active_wins}/60, active_better_support={active_better_support}/60"
        );
        assert!(
            passive_wins <= 12,
            "passive opposition should rarely win first election (<=20%): got {passive_wins}/60"
        );
        assert!(
            active_wins > passive_wins,
            "active campaign must increase wins: active={active_wins}, passive={passive_wins}"
        );
        assert!(
            active_better_support >= 50,
            "active campaign must improve vote share broadly: {active_better_support}/60"
        );
    }
}
