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
    let Some(nation) = world
        .nations
        .iter_mut()
        .find(|nation| nation.iso_num == player)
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
        seed: u64,
    }

    impl Run {
        /// Same opening as `ui::session::begin_run` for a government start.
        pub(crate) fn new(iso: &str, scenario: ScenarioId, seed: u64) -> Self {
            let snapshot = opening_snapshot(iso, true);
            let mut market = snapshot.market;
            let mut nations = snapshot.nations;
            let (nexus, _) = initialize_for_scenario(scenario, &mut nations, &mut market, iso);
            let mut run = Self {
                iso: iso.to_string(),
                clock: GameClock::default(),
                market,
                climate: ClimateState::default(),
                wars: ActiveWars::default(),
                intel: IntelState::default(),
                diplomacy: DiplomacyState::default(),
                campaign: CampaignState::default(),
                mandate: MandateState::default(),
                nexus,
                nations,
                news: NewsLog::default(),
                seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1,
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
                    let seed = &mut self.seed;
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
                        &mut || {
                            *seed ^= *seed << 13;
                            *seed ^= *seed >> 7;
                            *seed ^= *seed << 17;
                            (*seed >> 11) as f64 / (1u64 << 53) as f64
                        },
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
}
