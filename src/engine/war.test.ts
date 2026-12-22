import { describe, expect, it } from 'vitest';
import { createInitialWorldState } from '../data/world2026';
import { performDiplomaticAction } from './diplomacy';
import { advanceSimulationDay } from './simulation';
import {
  fuelReadiness,
  landMobility,
  setWarCommit,
  settleWarTreaty,
  sideCombatPower,
} from './war';

describe('War command', () => {
  it('declares war only with 25 political capital and records the front', () => {
    let world = createInitialWorldState('380', 'government');
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], politicalCapital: 10 },
      },
    };
    const blocked = performDiplomaticAction(world, '040', 'declare_war');
    expect(blocked.ok).toBe(false);
    expect(blocked.message).toContain('25');

    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], politicalCapital: 40 },
      },
    };
    const opened = performDiplomaticAction(world, '040', 'declare_war');
    expect(opened.ok).toBe(true);
    expect(opened.state.activeWars.some((war) => war.defenderIso === '040' && war.attackerIso === '380')).toBe(true);
    expect(opened.state.nations['380'].politicalCapital).toBe(15);
  });

  it('poor infrastructure and poor fuel cut land, air and sea power', () => {
    const world = createInitialWorldState('380', 'government');
    const italy = world.nations['380'];
    const austria = world.nations['040'];
    const commit = { land: 70, air: 50, sea: 30 };
    const strong = sideCombatPower(
      { ...italy, infrastructureQuality: 88, energyReserveRatio: 1.1 },
      { ...austria, infrastructureQuality: 80 },
      commit,
      'attacker'
    );
    const weakLand = sideCombatPower(
      { ...italy, infrastructureQuality: 36, energyReserveRatio: 1.1 },
      { ...austria, infrastructureQuality: 34 },
      commit,
      'attacker'
    );
    const weakFuel = sideCombatPower(
      {
        ...italy,
        infrastructureQuality: 88,
        energyReserveRatio: 0.55,
        resources: {
          ...italy.resources,
          oilGas: { ...italy.resources.oilGas, shortagePct: 80 },
        },
      },
      { ...austria, infrastructureQuality: 80 },
      commit,
      'attacker'
    );

    expect(landMobility(36)).toBeLessThan(landMobility(88));
    expect(weakLand.land).toBeLessThan(strong.land);
    expect(fuelReadiness({
      ...italy,
      energyReserveRatio: 0.55,
      resources: { ...italy.resources, oilGas: { ...italy.resources.oilGas, shortagePct: 80 } },
    })).toBeLessThan(fuelReadiness({ ...italy, energyReserveRatio: 1.1 }));
    expect(weakFuel.air).toBeLessThan(strong.air);
    expect(weakFuel.sea).toBeLessThan(strong.sea);
  });

  it('refuses peace when the player is losing and the enemy is fresh', () => {
    let world = createInitialWorldState('380', 'government');
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], politicalCapital: 50 },
      },
    };
    const opened = performDiplomaticAction(world, '040', 'declare_war');
    expect(opened.ok).toBe(true);
    world = {
      ...opened.state,
      activeWars: opened.state.activeWars.map((war) =>
        war.attackerIso === '380' && war.defenderIso === '040'
          ? { ...war, attackerProgress: -40 }
          : war
      ),
      nations: {
        ...opened.state.nations,
        '040': { ...opened.state.nations['040'], warExhaustion: 12 },
      },
    };
    const peace = performDiplomaticAction(world, '040', 'propose_peace');
    expect(peace.ok).toBe(false);
    expect(peace.message).toContain('rifiuta');
  });

  it('lets the winner annex the defeated state after capitulation', () => {
    let world = createInitialWorldState('380', 'government');
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], politicalCapital: 60, militaryStrength: 95 },
      },
    };
    const opened = performDiplomaticAction(world, '040', 'declare_war');
    world = {
      ...opened.state,
      activeWars: opened.state.activeWars.map((war) =>
        war.attackerIso === '380' && war.defenderIso === '040'
          ? { ...war, attackerProgress: 99.6 }
          : war
      ),
    };
    const committed = setWarCommit(world, world.activeWars.find((war) => war.defenderIso === '040')!.id, {
      land: 100,
      air: 80,
      sea: 40,
    });
    expect(committed.ok).toBe(true);
    world = advanceSimulationDay(committed.state);
    const war = world.activeWars.find((item) => item.attackerIso === '380' && item.defenderIso === '040');
    expect(war?.phase).toBe('capitulated');
    expect(war?.winnerIso).toBe('380');

    const treaty = settleWarTreaty(world, war!.id, 'annexation');
    expect(treaty.ok).toBe(true);
    expect(treaty.state.nations['040'].controllerIso).toBe('380');
    expect(treaty.state.nations['040'].occupation).toBe('annexed');
    expect(treaty.state.nations['380'].atWarWith).not.toContain('040');
    expect(treaty.state.activeWars.some((item) => item.defenderIso === '040' && item.attackerIso === '380')).toBe(false);
  });
});
