import { describe, expect, it } from 'vitest';
import { createInitialWorldState } from '../data/world2026';
import {
  MINISTRY_ORDER,
  ensureNationPoliticians,
  getCabinetMap,
  getHeadOfGovernment,
} from '../data/politicians';
import {
  appointMinister,
  computeCabinetModifiers,
  dismissMinister,
  executeCabinetDirective,
  realignCabinetAfterElection,
  recruitTechnocrat,
  resolveMinisterScandal,
  sendMinisterialMission,
  settleCabinetMonthly,
} from './cabinet';
import { advanceSimulationDay, buildPowerPlant } from './simulation';
import { runElection } from './politics';

describe('GeoNexus 2026 — Modulo 1: Politici, Funzionari e Consiglio dei Ministri', () => {
  it('initializes full 9-ministry cabinets and fictional reserve rosters across all 173 real nations', () => {
    const world = createInitialWorldState('380', 'government');
    const nations = Object.values(world.nations);
    expect(nations.length).toBeGreaterThanOrEqual(170);

    for (const nation of nations) {
      expect(nation.politicians).toBeDefined();
      expect(nation.politicians!.length).toBeGreaterThanOrEqual(13);

      const cab = getCabinetMap(nation);
      for (const mId of MINISTRY_ORDER) {
        expect(cab[mId]).not.toBeNull();
      }
      const head = getHeadOfGovernment(nation);
      expect(head).not.toBeNull();
      expect(head!.ministryId).toBe('head_of_government');
    }

    // Verify flagship Italian roster & bespoke portrait keys
    const italy = world.nations['380'];
    const itCab = getCabinetMap(italy);
    expect(itCab.head_of_government?.portraitKey).toBe('it_premier');
    expect(itCab.economy?.portraitKey).toBe('it_economy');
    expect(itCab.foreign?.portraitKey).toBe('it_foreign');
    expect(itCab.defense?.portraitKey).toBe('it_defense');
    expect(itCab.intelligence?.portraitKey).toBe('it_intel');
    expect(italy.politicians!.some((p) => p.portraitKey === 'it_opposition')).toBe(true);
  });

  it('appoints, dismisses, and recruits technocrats while enforcing government role and PM lock', () => {
    let world = createInitialWorldState('380', 'government');
    const italy = world.nations['380'];
    const reserveCandidate = italy.politicians!.find((p) => p.ministryId === null)!;
    expect(reserveCandidate).toBeDefined();

    // Cannot replace head_of_government directly via minister reshuffle
    const blockedPm = appointMinister(world, 'head_of_government', reserveCandidate.id);
    expect(blockedPm.ok).toBe(false);

    // Dismiss economy minister -> vacant ministry reduces filled count & modifier effectiveness
    const modsBefore = computeCabinetModifiers(world.nations['380']);
    const dismissed = dismissMinister(world, 'economy');
    expect(dismissed.ok).toBe(true);
    world = dismissed.state;
    expect(getCabinetMap(world.nations['380']).economy).toBeNull();
    const modsVacant = computeCabinetModifiers(world.nations['380']);
    expect(modsVacant.filledMinistries).toBe(modsBefore.filledMinistries - 1);

    // Recruit independent technocrat targeting vacant economy ministry -> auto-appointed!
    const recruited = recruitTechnocrat(world, 'economy');
    expect(recruited.ok).toBe(true);
    expect(recruited.politician).toBeDefined();
    expect(recruited.politician!.partyId).toBe('independent');
    expect(recruited.politician!.competence).toBeGreaterThanOrEqual(75);
    world = recruited.state;
    expect(getCabinetMap(world.nations['380']).economy?.id).toBe(recruited.politician!.id);

    // Appoint reserve candidate to energy ministry
    const appointed = appointMinister(world, 'energy', reserveCandidate.id);
    expect(appointed.ok).toBe(true);
    world = appointed.state;
    expect(getCabinetMap(world.nations['380']).energy?.id).toBe(reserveCandidate.id);

    // Opposition mode blocks cabinet mutations
    const oppWorld = { ...world, playerRole: 'opposition' as const };
    expect(dismissMinister(oppWorld, 'energy').ok).toBe(false);
    expect(recruitTechnocrat(oppWorld, 'energy').ok).toBe(false);
  });

  it('executes executive cabinet directives with cooldowns and real gameplay effects', () => {
    let world = createInitialWorldState('380', 'government');

    // Start a solar power plant so fast_track_energy accelerates its buildDaysLeft
    const built = buildPowerPlant(world, '380', 'solar');
    expect(built.ok).toBe(true);
    world = built.state;
    const plantBefore = world.nations['380'].powerPlants.find((p) => p.buildDaysLeft > 0)!;
    const daysBefore = plantBefore.buildDaysLeft;

    const fastTrack = executeCabinetDirective(world, 'fast_track_energy');
    expect(fastTrack.ok).toBe(true);
    world = fastTrack.state;
    const plantAfter = world.nations['380'].powerPlants.find((p) => p.id === plantBefore.id)!;
    expect(plantAfter.buildDaysLeft).toBeLessThan(daysBefore);

    // Immediate repeat should be blocked by cooldown
    const blockedRepeat = executeCabinetDirective(world, 'fast_track_energy');
    expect(blockedRepeat.ok).toBe(false);

    // Anti-corruption audit and cabinet council both execute cleanly
    const audit = executeCabinetDirective(world, 'anti_corruption_audit');
    expect(audit.ok).toBe(true);
    world = audit.state;
    const council = executeCabinetDirective(world, 'cabinet_council');
    expect(council.ok).toBe(true);
  });

  it('resolves minister scandals across dismiss, defend, and inquiry options', () => {
    const base = createInitialWorldState('380', 'government');
    const it = base.nations['380'];
    const targetMin = getCabinetMap(it).interior!;
    const scandalWorld = {
      ...base,
      nations: {
        ...base.nations,
        '380': {
          ...it,
          politicians: it.politicians!.map((p) =>
            p.id === targetMin.id
              ? { ...p, inScandal: true, scandalHeadline: 'Inchiesta sugli appalti' }
              : p
          ),
        },
      },
    };

    expect(computeCabinetModifiers(scandalWorld.nations['380']).activeScandals).toBe(1);

    const dismissed = resolveMinisterScandal(scandalWorld, targetMin.id, 'dismiss');
    expect(dismissed.ok).toBe(true);
    expect(computeCabinetModifiers(dismissed.state.nations['380']).activeScandals).toBe(0);
    expect(getCabinetMap(dismissed.state.nations['380']).interior).toBeNull();

    const defended = resolveMinisterScandal(scandalWorld, targetMin.id, 'defend');
    expect(defended.ok).toBe(true);
    expect(computeCabinetModifiers(defended.state.nations['380']).activeScandals).toBe(0);
    expect(getCabinetMap(defended.state.nations['380']).interior?.id).toBe(targetMin.id);

    const inquiry = resolveMinisterScandal(scandalWorld, targetMin.id, 'inquiry');
    expect(inquiry.ok).toBe(true);
    expect(computeCabinetModifiers(inquiry.state.nations['380']).activeScandals).toBe(0);
  });

  it('sends bilateral ministerial missions naming both counterparts and enforces cooldowns', () => {
    let world = createInitialWorldState('380', 'government');
    const relBefore = world.nations['380'].relations['250'] ?? 0;

    const mission = sendMinisterialMission(world, '250', 'foreign');
    expect(mission.ok).toBe(true);
    world = mission.state;
    expect(world.nations['380'].relations['250']).toBeGreaterThanOrEqual(relBefore);
    expect(world.news[0].category).toBe('diplomacy');

    // Immediate duplicate foreign mission blocked by cooldown
    const blocked = sendMinisterialMission(world, '250', 'foreign');
    expect(blocked.ok).toBe(false);

    // Different ministry (economy) works cleanly
    const econMission = sendMinisterialMission(world, '276', 'economy');
    expect(econMission.ok).toBe(true);
  });

  it('realigns cabinet after elections and hydrates legacy saves without politicians', () => {
    const world = createInitialWorldState('380', 'government');
    const italy = world.nations['380'];

    // Legacy save compatibility: strip politicians and hydrate via ensureNationPoliticians
    const legacyItaly = { ...italy, politicians: undefined };
    const hydrated = ensureNationPoliticians(legacyItaly);
    expect(hydrated.length).toBeGreaterThanOrEqual(13);

    // Simulate election turnover where opposition takes power
    const disasterWorld = {
      ...world,
      nations: {
        ...world.nations,
        '380': {
          ...italy,
          approvalPct: 18,
          inflationPct: 11,
          unemploymentPct: 15,
          gdpGrowthPct: -3.2,
          unrestPct: 72,
        },
      },
    };
    const afterElection = runElection(disasterWorld, '380');
    const newHead = getHeadOfGovernment(afterElection.nations['380']);
    expect(newHead).not.toBeNull();
    // Realigned cabinet keeps all 9 ministries staffed cleanly
    const realigned = realignCabinetAfterElection(afterElection.nations['380']);
    const cab = getCabinetMap(realigned);
    for (const mId of MINISTRY_ORDER) {
      expect(cab[mId]).not.toBeNull();
    }

    // Monthly settlement advances tenure & keeps everything finite over 60 simulated days
    let sim = world;
    for (let d = 0; d < 60; d++) {
      sim.pendingEvent = null;
      sim = advanceSimulationDay(sim);
    }
    const pmAfter = getHeadOfGovernment(sim.nations['380'])!;
    expect(pmAfter.tenureDays).toBeGreaterThan(getHeadOfGovernment(world.nations['380'])!.tenureDays);
    const settleCheck = settleCabinetMonthly(sim.nations['380'], sim, 90, true);
    expect(settleCheck.nation.politicians!.length).toBeGreaterThanOrEqual(13);
  });
});
