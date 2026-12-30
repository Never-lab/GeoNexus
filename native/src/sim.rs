//! One simulated day without UI: the exact step the game clock runs, shared with
//! the long-run tests so both always apply the ticks in the same order.

use crate::campaign::CampaignState;
use crate::diplomacy::DiplomacyState;
use crate::economy::{advance_world, player_iso, ClimateState, GlobalMarket, NationEconomy};
use crate::events::EventState;
use crate::game::GameClock;
use crate::intel::IntelState;
use crate::mandate::{self, MandateState};
use crate::news::NewsLog;
use crate::nexus::{tick_nexus_daily, NexusState};
use crate::war::ActiveWars;

/// Mutable view over every piece of state a day can change.
pub struct WorldDay<'a> {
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

/// Economic tick, then Nexus tick, then mandate evaluation.
pub fn advance_day(
    world: &mut WorldDay,
    show_quarterly_briefing: bool,
    rng: &mut impl FnMut() -> f64,
) {
    let war_news = advance_world(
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
    );
    world.news.push_drafts(&war_news);
    let day = world.clock.day;
    let month_end = world.clock.is_month_end();
    let nexus_news = tick_nexus_daily(
        world.nexus,
        world.nations,
        world.market,
        world.wars,
        day,
        month_end,
        world.campaign.player_government,
    );
    world.news.push_drafts(&nexus_news);
    let strategic = crate::choices::strategic(world.nexus, world.diplomacy);
    let player = player_iso();
    if let Some(item) = mandate::advance_occupation(world.mandate, world.nations, player, day) {
        world.news.push_drafts(&[item]);
    }
    let Some(nation) = world
        .nations
        .iter_mut()
        .find(|nation| nation.iso_num == player && !nation.is_annexed())
    else {
        return;
    };
    let promise_news = mandate::evaluate_live(
        world.mandate,
        nation,
        world.campaign,
        &strategic,
        world.news,
        day,
        month_end,
        show_quarterly_briefing,
    );
    world.news.push_drafts(&promise_news);
}

#[cfg(test)]
pub(crate) mod harness {
    use super::*;
    use crate::economy::{opening_snapshot, with_test_player};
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
            };
            let strategic = with_test_player(iso, || {
                crate::choices::strategic(&run.nexus, &run.diplomacy)
            });
            let nation = run.player().clone();
            mandate::open_mandate(&mut run.mandate, &nation, &run.campaign, &strategic, 0);
            run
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
            let iso = self.iso.clone();
            with_test_player(&iso, || {
                for _ in 0..days {
                    let rng = &mut self.rng;
                    advance_day(
                        &mut WorldDay {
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
                    self.nexus.pending_call = None;
                }
            });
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

    fn won_war(iso: &str) -> Run {
        let mut run = Run::new("380", ScenarioId::Sandbox2026, 7);
        crate::economy::with_test_player("380", || {
            crate::foreign::open_front(
                "380",
                iso,
                &mut run.nations,
                &mut run.wars,
                &mut run.intel,
                &mut run.diplomacy,
                0,
            );
        });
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
        crate::war::apply_treaty_to_nations(&mut run.nations, &mut run.intel, "643", "380", term);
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
        crate::economy::with_test_player("380", || {
            let index = run.nations.iter().position(|n| n.iso_num == "380").unwrap();
            run.nations[index].political_capital = 100.0;
            run.nations[index].treasury_b = 500.0;
            let war = crate::foreign::act(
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
                crate::nexus::unlock_doctrine(&mut run.nexus, player, true, day, "nuc_t1")
                    .unwrap_err();
            for refusal in [war, bill, vote, doctrine] {
                assert!(refusal.contains("sotto occupazione di Russia"), "{refusal}");
            }
        });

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
        crate::nexus::evaluate_scenario_progress(&run.nexus, run.player(), run.clock.day)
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
            player.political_capital = 50.0;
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
        resolve_red_phone_choice(&mut run.nexus, &mut run.nations, 10, "fiscal_shield")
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

    #[test]
    fn five_years_bring_announced_wars_that_end() {
        std::thread::scope(|scope| {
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
                    assert!(
                        (1..=10).contains(&declared),
                        "{iso}/{seed}: {declared} wars"
                    );
                    assert!(busy_days < 1700, "{iso}/{seed}: {busy_days} days at war");
                });
            }
        });
    }

    #[test]
    fn issue127_three_years_live_events_no_repeat_under_cooldown() {
        use crate::economy::with_test_player;
        use crate::events::{resolve_choice, EventState, CRISIS_REPEAT_COOLDOWN_DAYS};
        for iso in ["380", "250", "724", "276", "084"] {
            for seed in 1u64..=3 {
                let mut run = Run::new(iso, ScenarioId::Sandbox2026, seed);
                let mut events = EventState::default();
                let mut seen: std::collections::HashMap<String, u32> =
                    std::collections::HashMap::new();
                let mut roll_seed = seed.wrapping_mul(0x517C_C1B7_2722_0A95) | 1;
                with_test_player(iso, || {
                    for _ in 0..1080 {
                        super::advance_day(
                            &mut super::WorldDay {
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
                            let cp = run.player().political_capital;
                            let pick = pending
                                .choices
                                .iter()
                                .find(|c| c.required_cp <= cp)
                                .expect("every crisis must have an affordable choice");
                            resolve_choice(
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
                });
            }
        }
    }

    #[test]
    fn issue137_passive_opposition_rarely_wins_and_active_campaign_helps() {
        use crate::campaign::{execute, CampaignAction};
        use crate::politics::{perform_opposition, OppositionAction};
        let countries = [
            "840", "276", "392", "250", "826", "380", "643", "724", "156", "356", "076", "410",
        ];
        let mut passive_wins = 0usize;
        let mut active_wins = 0usize;
        let mut active_better_support = 0usize;
        for iso in countries {
            for seed in 1u64..=5 {
                let mut passive = Run::new_with_role(iso, false, ScenarioId::Sandbox2026, seed);
                passive.advance(181);
                if passive.campaign.player_government {
                    passive_wins += 1;
                }
                let report_p = passive
                    .campaign
                    .last_election_report
                    .clone()
                    .expect("election report must exist");
                assert!(!report_p.drivers.is_empty());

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
                if active.campaign.player_government {
                    active_wins += 1;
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
