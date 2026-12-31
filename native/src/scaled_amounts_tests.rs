//! Prices and gains weigh the same on every economy, and the amount shown is
//! the amount that moves (#214, #219).

use crate::cabinet::{directive_effects, execute_cabinet_directive, CabinetDirectiveId};
use crate::diplomacy::{respond_with_news, DiplomacyState, Proposal, ProposalKind};
use crate::economy::{economy_for, format_billions, NationEconomy};
use crate::foreign::{act, ForeignAction};
use crate::intel::{self, BudgetLevel, IntelState, OpKind};
use crate::nexus::{self, NexusState};
use crate::war::{ActiveWars, AidKind};

/// Estonia, Italy, United States.
const SIZES: [&str; 3] = ["233", "380", "840"];

fn nation(iso: &str) -> NationEconomy {
    let mut nation = economy_for(iso).expect(iso);
    nation.political_capital = 100.0;
    nation
}

/// Every amount as a share of GDP must match the Italian one: 3%, plus the
/// rounding to one million.
fn assert_same_weight(label: &str, amount_b: impl Fn(&str) -> f64) {
    let italy = amount_b("380") / nation("380").gdp_b;
    assert!(italy != 0.0, "{label}");
    for iso in SIZES {
        let gdp_b = nation(iso).gdp_b;
        let (paid, fair) = (amount_b(iso), italy * gdp_b);
        assert!(
            (paid - fair).abs() <= fair.abs() * 0.03 + 0.001,
            "{label} {iso}: {paid} instead of {fair}"
        );
    }
}

#[test]
fn issue214_doctrines_and_data_centers_charge_the_price_shown() {
    for iso in SIZES {
        for node in nexus::DOCTRINE_NODES.iter().filter(|node| node.tier == 1) {
            let mut player = nation(iso);
            let before = player.treasury_b;
            let shown = nexus::doctrine_cost_b(node, player.gdp_b);
            nexus::unlock_doctrine(&mut NexusState::default(), &mut player, true, 0, node.id)
                .expect(node.id);
            assert!(
                (before - player.treasury_b - shown).abs() < 0.006,
                "{iso} {}",
                node.id
            );
        }
        let mut player = nation(iso);
        let mut state = NexusState::default();
        let before = player.treasury_b;
        let shown = nexus::ai_datacenter_cost_b(&state, player.gdp_b);
        nexus::build_ai_datacenter(
            &mut state,
            &mut player,
            true,
            0,
            "Capitale".into(),
            0.0,
            0.0,
            None,
        )
        .expect("data center");
        assert!((before - player.treasury_b - shown).abs() < 0.006, "{iso}");
    }
    let ai = nexus::DOCTRINE_NODES.iter().find(|n| n.id == "ai_t1");
    let estonia = nexus::doctrine_cost_b(ai.unwrap(), nation("233").gdp_b);
    assert_eq!(estonia, 0.4, "the amount paid in the issue");
}

#[test]
fn issue219_secret_services_weigh_the_same() {
    for level in BudgetLevel::ALL {
        assert_same_weight(level.label(), |iso| {
            let mut nations = vec![nation(iso)];
            let mut intel = IntelState::default();
            intel::ensure_player_agency(iso, &mut intel, &nations);
            // The default level cannot be set twice.
            let _ = intel::set_budget_level(iso, &mut intel, &nations, true, level);
            let before = nations[0].treasury_b;
            intel::settle_month(iso, &mut intel, &mut nations, 30);
            let paid = before - nations[0].treasury_b;
            assert!((paid - level.monthly_cost(nations[0].gdp_b)).abs() < 1e-6);
            paid
        });
    }
    for kind in OpKind::ALL {
        assert_same_weight(kind.label(), |iso| kind.ui_cost(nation(iso).gdp_b).1);
    }
    assert_same_weight("operation", |iso| {
        let mut nations = vec![nation(iso), nation("076")];
        let mut intel = IntelState::default();
        intel::ensure_player_agency(iso, &mut intel, &nations);
        intel.add_points(iso, 100.0);
        let before = nations[0].treasury_b;
        intel::launch_player_op(
            iso,
            &mut intel,
            &mut nations,
            &ActiveWars::with_fronts(Vec::new()),
            0,
            true,
            "076",
            OpKind::InfiltrateNetwork,
        )
        .expect("launch");
        let paid = before - nations[0].treasury_b;
        let shown = OpKind::InfiltrateNetwork.ui_cost(nations[0].gdp_b).1;
        assert!((paid - shown).abs() < 1e-6, "{iso}");
        paid
    });
    assert_same_weight("recruit", |iso| {
        let mut nations = vec![nation(iso)];
        let mut intel = IntelState::default();
        intel::ensure_player_agency(iso, &mut intel, &nations);
        intel.add_points(iso, 100.0);
        let before = nations[0].treasury_b;
        intel::recruit_agent(iso, &mut intel, &mut nations, 0, true).expect("recruit");
        before - nations[0].treasury_b
    });
}

#[test]
fn issue219_aid_weighs_the_same_and_reaches_the_partner() {
    assert_same_weight("aid", |iso| {
        let mut nations = vec![nation(iso), nation("076")];
        let before = [nations[0].treasury_b, nations[1].treasury_b];
        act(
            iso,
            ForeignAction::Aid,
            &mut IntelState::default(),
            &mut ActiveWars::with_fronts(Vec::new()),
            &mut DiplomacyState::default(),
            &mut nations,
            "076",
            true,
            0,
        )
        .expect("aid");
        let paid = before[0] - nations[0].treasury_b;
        assert!((nations[1].treasury_b - before[1] - paid).abs() < 1e-6);
        paid
    });
    for kind in AidKind::ALL {
        assert_same_weight(kind.label(), |iso| kind.cost_b(nation(iso).gdp_b));
    }
}

#[test]
fn issue219_decrees_weigh_the_same_and_the_audit_runs_dry() {
    assert_same_weight("fast track", |iso| {
        let mut player = nation(iso);
        let before = player.treasury_b;
        execute_cabinet_directive(&mut player, CabinetDirectiveId::FastTrackEnergy, true, 0)
            .expect("decree");
        before - player.treasury_b
    });
    let audit = CabinetDirectiveId::AntiCorruptionAudit;
    // Same cabinet integrity: only the size of the economy differs.
    let audits = |iso: &str| -> Vec<f64> {
        let mut player = nation(iso);
        for person in &mut player.politicians {
            person.integrity = 71.0;
        }
        (0..5)
            .map(|round| {
                player.political_capital = 100.0;
                let cost_b = audit.meta().cost_b(player.gdp_b);
                let shown = directive_effects(&player, audit).gains.join(" ");
                let before = player.treasury_b;
                execute_cabinet_directive(&mut player, audit, true, round * 120).expect("audit");
                let net = player.treasury_b - before;
                let recovered = ((net + cost_b) * 1000.0).round() / 1000.0;
                if recovered > 0.0 {
                    assert!(shown.contains(&format_billions(recovered)), "{shown}");
                }
                net
            })
            .collect()
    };
    assert_same_weight("audit", |iso| audits(iso)[0]);
    for iso in SIZES {
        let nets = audits(iso);

        assert!(nets.windows(2).all(|pair| pair[1] < pair[0]), "{nets:?}");
        assert!(nets[4] <= 0.0, "{iso}: a clean cabinet has nothing left");
    }
}

#[test]
fn issue219_red_phone_austerity_weighs_the_same() {
    assert_same_weight("Decreto Rigore", |iso| {
        let mut nations = vec![nation(iso)];
        let call = nexus::build_spread_emergency_call(&nations[0]);
        let preview = call.choices[0].preview.clone();
        let mut state = NexusState {
            pending_call: Some(call),
            ..Default::default()
        };
        let before = nations[0].treasury_b;
        let (message, _) = nexus::resolve_red_phone_choice(
            iso,
            &mut state,
            &mut nations,
            &mut IntelState::default(),
            true,
            0,
            "fiscal_shield",
        )
        .expect("decree");
        let gained = nations[0].treasury_b - before;
        let shown = format!("+{}", format_billions(gained));
        assert!(preview.contains(&shown), "{preview} / {shown}");
        assert!(message.contains(&shown), "{message} / {shown}");
        gained
    });
}

#[test]
fn issue219_co_investment_fund_leaves_the_cash_of_who_offers_it() {
    for iso in SIZES {
        let mut nations = vec![nation(iso), nation("076")];
        let before = [nations[0].treasury_b, nations[1].treasury_b];
        let mut diplomacy = DiplomacyState {
            proposals: vec![Proposal {
                id: "fund".into(),
                from_iso: "076".into(),
                to_iso: iso.into(),
                expires_day: 90,
                kind: ProposalKind::AidExchange,
                treaty: None,
                track: None,
                aid_b: Some(0.047),
                title: "Fondo".into(),
            }],
            ..Default::default()
        };
        respond_with_news(
            iso,
            &mut diplomacy,
            &mut IntelState::default(),
            &ActiveWars::with_fronts(Vec::new()),
            &mut nations,
            1,
            true,
            "fund",
            true,
            0.0,
        )
        .expect("accept");
        assert!((nations[0].treasury_b - before[0] - 0.047).abs() < 1e-6);
        assert!((before[1] - nations[1].treasury_b - 0.047).abs() < 1e-6);
    }
}
