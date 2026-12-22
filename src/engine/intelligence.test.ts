import { describe, expect, it } from 'vitest';
import {
  BUDGET_ORDER,
  COUNTER_INTEL_POSTURE_CONFIGS,
  COVERT_OPERATIONS,
  COVERT_OP_ORDER,
  DOSSIER_TIER_LABELS_IT,
  FICTIONAL_OPERATIVE_NAMES,
  INTEL_BUDGET_CONFIGS,
  MAJOR_INTELLIGENCE_AGENCIES,
  POSTURE_ORDER,
  SPECIALTY_LABELS_IT,
} from '../data/intelligenceAgencies';
import { getCabinetMap } from '../data/politicians';
import { createInitialWorldState } from '../data/world2026';
import { performDiplomaticAction } from './diplomacy';
import {
  advanceIntelligenceDay,
  assignAgentToNetwork,
  computeCounterIntelDefense,
  computeCovertOpPreview,
  ensureWorldIntelligence,
  exfiltrateNetwork,
  exploitDossier,
  getAgencyDirector,
  getDossierTier,
  getIntelWarningStatus,
  launchCovertOperation,
  recruitAgent,
  runAutonomousIntelligenceAI,
  runCounterIntelSweep,
  setBudgetLevel,
  setCounterIntelPosture,
  settleIntelligenceMonthly,
} from './intelligence';
import {
  advanceSimulationDay,
  buildPowerPlant,
  ensureWorldSystems,
  recalculateNationEconomy,
} from './simulation';
import { CovertOpType, WorldState } from './types';

function makeFreshWorld(): WorldState {
  const base = createInitialWorldState('380', 'government');
  return ensureWorldIntelligence(base);
}

function advanceOpToCompletion(
  startState: WorldState,
  days: number,
  rollOverride = 1,
  detectionRollOverride = 99
): WorldState {
  let s = startState;
  for (let i = 0; i < days; i++) {
    s = advanceIntelligenceDay({ ...s, day: s.day + 1 }, { rollOverride, detectionRollOverride });
  }
  return s;
}

function prepareInfiltratedState(
  actorIso = '380',
  targetIso = '643',
  infiltration = 55,
  intelLevel = 85
): WorldState {
  let world = makeFreshWorld();
  const agency = world.intelligence!.agencies[actorIso];
  const target = world.nations[targetIso];
  world = {
    ...world,
    nations: {
      ...world.nations,
      [actorIso]: {
        ...world.nations[actorIso],
        treasuryB: 100,
        politicalCapital: 95,
      },
    },
    intelligence: {
      ...world.intelligence!,
      agencies: {
        ...world.intelligence!.agencies,
        [actorIso]: {
          ...agency,
          intelPoints: 95,
          networks: {
            ...agency.networks,
            [targetIso]: {
              targetIso,
              strength: 60,
              cover: 82,
              infiltration,
              compromised: false,
              establishedDay: 0,
              lastActiveDay: 0,
            },
          },
          dossiers: {
            ...agency.dossiers,
            [targetIso]: {
              targetIso,
              intelLevel,
              tier: getDossierTier(intelLevel),
              lastUpdatedDay: 0,
              findings: [`Analisi su ${target.name}`],
              vulnerabilities: ['Falla di test'],
            },
          },
        },
      },
    },
  };
  return world;
}

describe('GeoNexus 2026 — Modulo 3: Intelligence Nazionale, Operazioni Coperte & Controspionaggio', () => {
  it('assigns dedicated real-world agencies exclusively to all 51 isMajor nations and 0 non-major nations', () => {
    const world = createInitialWorldState('380', 'government');
    const nations = Object.values(world.nations);
    expect(nations.length).toBeGreaterThanOrEqual(170);

    const majors = nations.filter((n) => n.isMajor);
    const nonMajors = nations.filter((n) => !n.isMajor);
    expect(majors.length).toBe(51);
    expect(Object.keys(MAJOR_INTELLIGENCE_AGENCIES).length).toBe(51);

    const agencies = world.intelligence?.agencies ?? {};
    expect(Object.keys(agencies).length).toBe(51);

    for (const major of majors) {
      const bp = MAJOR_INTELLIGENCE_AGENCIES[major.isoNum];
      expect(bp).toBeDefined();
      const ag = agencies[major.isoNum];
      expect(ag).toBeDefined();
      expect(ag.acronym).toBe(bp.acronym);
      expect(ag.fullName).toBe(bp.fullName);
      expect(ag.headquarters).toBe(bp.headquarters);
    }

    expect(agencies['380'].acronym).toBe('AISE / AISI');
    expect(agencies['840'].acronym).toBe('CIA');
    expect(agencies['826'].acronym).toBe('MI6 (SIS)');
    expect(agencies['250'].acronym).toBe('DGSE');
    expect(agencies['276'].acronym).toBe('BND');
    expect(agencies['643'].acronym).toBe('SVR');
    expect(agencies['156'].acronym).toBe('MSS');

    // Non-major invariant: zero entries in intelligence.agencies & mutators blocked
    for (const minor of nonMajors) {
      expect(agencies[minor.isoNum]).toBeUndefined();
      const def = computeCounterIntelDefense(world, minor.isoNum);
      expect(def).toBeGreaterThanOrEqual(15);
      expect(def).toBeLessThanOrEqual(75);
    }

    const sampleMinor = nonMajors[0];
    expect(setBudgetLevel(world, sampleMinor.isoNum, 'expanded').ok).toBe(false);
    expect(setCounterIntelPosture(world, sampleMinor.isoNum, 'vigilant').ok).toBe(false);
    expect(runCounterIntelSweep(world, sampleMinor.isoNum).ok).toBe(false);
    expect(recruitAgent(world, sampleMinor.isoNum).ok).toBe(false);
    expect(launchCovertOperation(world, sampleMinor.isoNum, '380', 'infiltrate_network').ok).toBe(
      false
    );

    // Major power CAN target a non-major nation
    const vsMinor = launchCovertOperation(world, '380', sampleMinor.isoNum, 'infiltrate_network', {
      rollOverride: 5,
      detectionRollOverride: 95,
    });
    expect(vsMinor.ok).toBe(true);
    expect(vsMinor.state.intelligence!.agencies[sampleMinor.isoNum]).toBeUndefined();
  });

  it('enforces strictly fictional personnel (directors, portrait linkage, operatives) and recruitment cap', () => {
    const world = makeFreshWorld();
    const italy = world.nations['380'];
    const itDirector = getAgencyDirector(italy);
    expect(itDirector).not.toBeNull();
    expect(itDirector!.id).toBe('pol_380_intelligence');
    expect(itDirector!.portraitKey).toBe('it_intel');
    expect(itDirector!.firstName).toBe('Roberto');
    expect(itDirector!.lastName).toBe('Sarti');

    const forbiddenRealSurnames = new Set([
      'Putin',
      'Biden',
      'Trump',
      'Meloni',
      'Macron',
      'Burns',
      'Moore',
      'Naryshkin',
      'Caravelli',
      'Parente',
      'Scholz',
      'Starmer',
    ]);

    for (const pool of Object.values(FICTIONAL_OPERATIVE_NAMES)) {
      for (const ln of pool.lastNames) {
        expect(forbiddenRealSurnames.has(ln)).toBe(false);
      }
    }

    for (const major of Object.values(world.nations).filter((n) => n.isMajor)) {
      const director = getAgencyDirector(major);
      expect(director).not.toBeNull();
      expect(director!.ministryId).toBe('intelligence');
      expect(forbiddenRealSurnames.has(director!.lastName)).toBe(false);

      const ag = world.intelligence!.agencies[major.isoNum];
      expect(ag.agents.length).toBe(3);
      for (const agent of ag.agents) {
        expect(agent.firstName.trim().length).toBeGreaterThan(0);
        expect(agent.lastName.trim().length).toBeGreaterThan(0);
        expect(agent.codename.trim().length).toBeGreaterThan(2);
        expect(agent.skill).toBeGreaterThanOrEqual(40);
        expect(agent.skill).toBeLessThanOrEqual(98);
        expect(agent.stealth).toBeGreaterThanOrEqual(40);
        expect(agent.stealth).toBeLessThanOrEqual(98);
        expect(agent.status).toBe('ready');
        expect(forbiddenRealSurnames.has(agent.lastName)).toBe(false);
      }
    }

    // Recruit up to 6 active operatives (starting 3 -> +3 = 6), then block 7th
    let sim = prepareInfiltratedState('380', '643');
    for (let i = 0; i < 3; i++) {
      const ipBefore = sim.intelligence!.agencies['380'].intelPoints;
      const treasBefore = sim.nations['380'].treasuryB;
      const rec = recruitAgent(sim, '380');
      expect(rec.ok).toBe(true);
      sim = rec.state;
      expect(sim.intelligence!.agencies['380'].intelPoints).toBeCloseTo(ipBefore - 15, 1);
      expect(sim.nations['380'].treasuryB).toBeCloseTo(treasBefore - 0.4, 2);
    }
    expect(sim.intelligence!.agencies['380'].agents.length).toBe(6);
    const codenames = new Set(sim.intelligence!.agencies['380'].agents.map((a) => a.codename));
    expect(codenames.size).toBe(6);

    const blocked7th = recruitAgent(sim, '380');
    expect(blocked7th.ok).toBe(false);
    expect(blocked7th.message).toContain('6');
  });

  it('enforces uniform guards (opposition, annexed actor/target, self-target) while allowing exfiltration from annexed targets', () => {
    const base = prepareInfiltratedState('380', '643', 60, 85);
    const agentId = base.intelligence!.agencies['380'].agents[0].id;

    // 1. Opposition guard blocks ALL player mutators
    const oppWorld: WorldState = { ...base, playerRole: 'opposition' };
    expect(setBudgetLevel(oppWorld, '380', 'expanded').ok).toBe(false);
    expect(setCounterIntelPosture(oppWorld, '380', 'vigilant').ok).toBe(false);
    expect(runCounterIntelSweep(oppWorld, '380').ok).toBe(false);
    expect(recruitAgent(oppWorld, '380').ok).toBe(false);
    expect(assignAgentToNetwork(oppWorld, '380', '643', agentId).ok).toBe(false);
    expect(exfiltrateNetwork(oppWorld, '380', '643').ok).toBe(false);
    expect(exploitDossier(oppWorld, '380', '643').ok).toBe(false);
    const oppOp = launchCovertOperation(oppWorld, '380', '643', 'extract_dossier');
    expect(oppOp.ok).toBe(false);
    expect(oppOp.message.toLowerCase()).toContain('opposizione');

    // 2. Annexed actor guard
    const annexedActor: WorldState = {
      ...base,
      nations: {
        ...base.nations,
        '380': { ...base.nations['380'], occupation: 'annexed' },
      },
    };
    expect(setBudgetLevel(annexedActor, '380', 'expanded').ok).toBe(false);
    expect(launchCovertOperation(annexedActor, '380', '643', 'extract_dossier').ok).toBe(false);

    // 3. Self-targeting blocked
    expect(launchCovertOperation(base, '380', '380', 'infiltrate_network').ok).toBe(false);

    // 4. Target annexed blocks offensive/deployment actions, EXCEPT exfiltrateNetwork rescues deployed operative
    const deployedRes = assignAgentToNetwork(base, '380', '643', agentId);
    expect(deployedRes.ok).toBe(true);
    const withAnnexedTarget: WorldState = {
      ...deployedRes.state,
      nations: {
        ...deployedRes.state.nations,
        '643': { ...deployedRes.state.nations['643'], occupation: 'annexed' },
      },
    };
    expect(launchCovertOperation(withAnnexedTarget, '380', '643', 'extract_dossier').ok).toBe(false);
    expect(exploitDossier(withAnnexedTarget, '380', '643').ok).toBe(false);
    expect(
      assignAgentToNetwork(
        withAnnexedTarget,
        '380',
        '643',
        withAnnexedTarget.intelligence!.agencies['380'].agents[1].id
      ).ok
    ).toBe(false);

    const exfil = exfiltrateNetwork(withAnnexedTarget, '380', '643');
    expect(exfil.ok).toBe(true);
    expect(exfil.state.intelligence!.agencies['380'].networks['643']).toBeUndefined();
    const rescuedAgent = exfil.state.intelligence!.agencies['380'].agents.find(
      (a) => a.id === agentId
    )!;
    expect(rescuedAgent.status).toBe('ready');
    expect(rescuedAgent.assignedTargetIso).toBeUndefined();
  });

  it('deploys networks, assigns operatives, advances dossier tiers, and exploits compromat dossiers with cooldown', () => {
    let world = makeFreshWorld();
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], treasuryB: 100, politicalCapital: 95 },
      },
      intelligence: {
        ...world.intelligence!,
        agencies: {
          ...world.intelligence!.agencies,
          '380': { ...world.intelligence!.agencies['380'], intelPoints: 100 },
        },
      },
    };

    // 1. Infiltrate France ('250')
    const infilStart = launchCovertOperation(world, '380', '250', 'infiltrate_network', {
      rollOverride: 2,
      detectionRollOverride: 98,
    });
    expect(infilStart.ok).toBe(true);
    world = advanceOpToCompletion(
      infilStart.state,
      COVERT_OPERATIONS.infiltrate_network.durationDays
    );
    const net = world.intelligence!.agencies['380'].networks['250'];
    expect(net).toBeDefined();
    expect(net.infiltration).toBeGreaterThanOrEqual(18);
    expect(net.strength).toBeGreaterThanOrEqual(22);
    expect(net.cover).toBe(75);
    expect(net.compromised).toBe(false);

    // 2. Assign operative and verify preview bonus
    const agent = world.intelligence!.agencies['380'].agents[0];
    const previewBefore = computeCovertOpPreview(world, '380', '250', 'extract_dossier');
    const assigned = assignAgentToNetwork(world, '380', '250', agent.id);
    expect(assigned.ok).toBe(true);
    world = assigned.state;
    const assignedAgent = world.intelligence!.agencies['380'].agents.find((a) => a.id === agent.id)!;
    expect(assignedAgent.status).toBe('deployed');
    expect(assignedAgent.assignedTargetIso).toBe('250');

    const previewAfter = computeCovertOpPreview(world, '380', '250', 'extract_dossier');
    expect(previewAfter.successPct).toBeGreaterThanOrEqual(previewBefore.successPct);
    expect(previewAfter.detectionPct).toBeLessThanOrEqual(previewBefore.detectionPct);

    // 3. Extract dossier across tiers: none -> basic -> detailed -> compromat
    expect(getDossierTier(0)).toBe('none');
    for (let cycle = 0; cycle < 3; cycle++) {
      world = {
        ...world,
        day: world.day + 25,
        intelligence: {
          ...world.intelligence!,
          agencies: {
            ...world.intelligence!.agencies,
            '380': { ...world.intelligence!.agencies['380'], intelPoints: 100 },
          },
        },
      };
      const ext = launchCovertOperation(world, '380', '250', 'extract_dossier', {
        rollOverride: 2,
        detectionRollOverride: 98,
      });
      expect(ext.ok).toBe(true);
      world = advanceOpToCompletion(ext.state, COVERT_OPERATIONS.extract_dossier.durationDays);
    }

    const dossier = world.intelligence!.agencies['380'].dossiers['250'];
    expect(dossier).toBeDefined();
    expect(dossier.intelLevel).toBeGreaterThanOrEqual(80);
    expect(dossier.tier).toBe('compromat');
    expect(dossier.findings.length).toBeGreaterThan(0);
    expect(dossier.findings.length).toBeLessThanOrEqual(6);
    expect(dossier.vulnerabilities.length).toBeGreaterThan(0);
    expect(dossier.vulnerabilities.length).toBeLessThanOrEqual(5);
    expect(getIntelWarningStatus(world, '380').readyCompromatCount).toBeGreaterThanOrEqual(1);

    // 4. Exploit dossier: impacts stability, approval, politicalCapital, relations, and minister scandal
    const frBefore = world.nations['250'];
    const relBefore = world.nations['380'].relations['250'] ?? 0;
    const exploitRes = exploitDossier(world, '380', '250');
    expect(exploitRes.ok).toBe(true);
    world = exploitRes.state;

    const frAfter = world.nations['250'];
    expect(frAfter.stabilityPct).toBeCloseTo(frBefore.stabilityPct - 5, 1);
    expect(frAfter.approvalPct).toBeLessThan(frBefore.approvalPct);
    expect(frAfter.politicalCapital).toBeCloseTo(Math.max(0, frBefore.politicalCapital - 8), 1);
    expect(world.nations['380'].relations['250']).toBe(relBefore - 15);
    expect(
      (frAfter.politicians ?? []).some(
        (p) => p.ministryId !== 'head_of_government' && p.inScandal === true
      )
    ).toBe(true);
    expect(world.intelligence!.agencies['380'].dossiers['250'].intelLevel).toBeLessThan(
      dossier.intelLevel
    );
    expect(world.news[0].category).toBe('intelligence');

    // Immediate repeat blocked by 90-day cooldown
    expect(exploitDossier(world, '380', '250').ok).toBe(false);
  });

  it('supports counterintelligence postures, monthly cover decay, sweeps, sabotage containment, and cooldowns', () => {
    let world = makeFreshWorld();
    const defPassive = computeCounterIntelDefense(world, '380');

    // Duplicate switch rejected
    expect(setCounterIntelPosture(world, '380', 'passive').ok).toBe(false);
    expect(setBudgetLevel(world, '380', 'standard').ok).toBe(false);

    const vig = setCounterIntelPosture(world, '380', 'vigilant');
    expect(vig.ok).toBe(true);
    const defVigilant = computeCounterIntelDefense(vig.state, '380');
    expect(defVigilant).toBeGreaterThan(defPassive);

    const lock = setCounterIntelPosture(vig.state, '380', 'lockdown');
    expect(lock.ok).toBe(true);
    const defLockdown = computeCounterIntelDefense(lock.state, '380');
    expect(defLockdown).toBeGreaterThan(defVigilant);

    // Plant a foreign SVR ('643') cell inside Italy ('380') with assigned agent and low cover
    const svr = lock.state.intelligence!.agencies['643'];
    const svrAgent = svr.agents[0];
    let withIntrusion: WorldState = {
      ...lock.state,
      nations: {
        ...lock.state.nations,
        '380': {
          ...lock.state.nations['380'],
          intelGridSabotageDays: 18,
          intelCyberSabotageDays: 14,
        },
      },
      intelligence: {
        ...lock.state.intelligence!,
        agencies: {
          ...lock.state.intelligence!.agencies,
          '380': {
            ...lock.state.intelligence!.agencies['380'],
            intelPoints: 50,
          },
          '643': {
            ...svr,
            agents: svr.agents.map((a) =>
              a.id === svrAgent.id
                ? { ...a, status: 'deployed', assignedTargetIso: '380' }
                : a
            ),
            networks: {
              ...svr.networks,
              '380': {
                targetIso: '380',
                strength: 45,
                cover: 35,
                infiltration: 25,
                compromised: false,
                establishedDay: 0,
                lastActiveDay: 0,
                assignedAgentId: svrAgent.id,
              },
            },
          },
        },
      },
    };

    // Monthly settlement applies lockdown cover decay (-9) & budget/posture IP delta
    const settled = settleIntelligenceMonthly(withIntrusion);
    expect(settled.intelligence!.agencies['643'].networks['380'].cover).toBe(26);
    expect(settled.nations['380'].treasuryB).toBeLessThan(withIntrusion.nations['380'].treasuryB);

    // Sweep detects/neutralizes foreign network and trims active sabotage by 5 days
    const relBefore = settled.nations['380'].relations['643'] ?? 0;
    const swept = runCounterIntelSweep(settled, '380', { rollOverride: 1 });
    expect(swept.ok).toBe(true);
    world = swept.state;

    // Network infiltration 25 - (20..40) or cover 26 - (25..45) -> neutralized!
    const netAfter = world.intelligence!.agencies['643'].networks['380'];
    const agentAfter = world.intelligence!.agencies['643'].agents.find(
      (a) => a.id === svrAgent.id
    )!;
    if (!netAfter) {
      expect(['arrested', 'compromised']).toContain(agentAfter.status);
    } else {
      expect(netAfter.cover).toBeLessThan(26);
    }

    expect(world.nations['380'].intelGridSabotageDays).toBe(13);
    expect(world.nations['380'].intelCyberSabotageDays).toBe(9);
    expect(world.nations['380'].relations['643']).toBeLessThan(relBefore);
    expect(
      world.intelligence!.incidents.some(
        (inc) => inc.opType === 'counterintel_sweep' && inc.targetIso === '380' && inc.attributed
      )
    ).toBe(true);
    expect(world.news.some((n) => n.category === 'intelligence')).toBe(true);

    // 30-day cooldown blocks immediate repeat sweep
    const blockedSweep = runCounterIntelSweep(world, '380', { rollOverride: 1 });
    expect(blockedSweep.ok).toBe(false);
    expect(blockedSweep.message).toContain('30');
  });

  it('executes all sabotage & covert ops deterministically, including simulation economy/research/war sign effects and detection', () => {
    // 1. disinformation_unrest (standard vs lockdown shield)
    const baseDisinfo = prepareInfiltratedState('380', '643', 45, 50);
    const unrestBefore = baseDisinfo.nations['643'].unrestPct;
    const appBefore = baseDisinfo.nations['643'].approvalPct;
    const stabBefore = baseDisinfo.nations['643'].stabilityPct;

    const disRes = launchCovertOperation(baseDisinfo, '380', '643', 'disinformation_unrest', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(disRes.ok).toBe(true);
    const disDone = advanceOpToCompletion(
      disRes.state,
      COVERT_OPERATIONS.disinformation_unrest.durationDays
    );
    expect(disDone.nations['643'].unrestPct).toBeCloseTo(unrestBefore + 7, 1);
    expect(disDone.nations['643'].approvalPct).toBeLessThan(appBefore);
    expect(disDone.nations['643'].stabilityPct).toBeCloseTo(stabBefore - 3.5, 1);

    // 2. grid_sabotage + recalculateNationEconomy + advanceSimulationDay decrement
    let baseGrid = prepareInfiltratedState('380', '643', 50, 50);
    const plantBuild = buildPowerPlant(baseGrid, '643', 'solar');
    expect(plantBuild.ok).toBe(true);
    baseGrid = plantBuild.state;
    const buildingBefore = baseGrid.nations['643'].powerPlants.find((p) => p.buildDaysLeft > 0)!;
    const supplyBeforeGrid = baseGrid.nations['643'].energySupplyGW;
    const priceBeforeGrid = baseGrid.nations['643'].electricityPriceIdx;

    const gridOp = launchCovertOperation(baseGrid, '380', '643', 'grid_sabotage', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(gridOp.ok).toBe(true);
    const gridDone = advanceOpToCompletion(gridOp.state, COVERT_OPERATIONS.grid_sabotage.durationDays);
    expect(gridDone.nations['643'].intelGridSabotageDays).toBe(25);
    const buildingAfter = gridDone.nations['643'].powerPlants.find(
      (p) => p.id === buildingBefore.id
    )!;
    expect(buildingAfter.buildDaysLeft).toBe(buildingBefore.buildDaysLeft + 10);

    const recalcGrid = recalculateNationEconomy(gridDone.nations['643'], gridDone.market, gridDone.day);
    expect(recalcGrid.energySupplyGW).toBeLessThan(supplyBeforeGrid * 0.9);
    expect(recalcGrid.electricityPriceIdx).toBeGreaterThan(priceBeforeGrid);

    const tickedGrid = advanceSimulationDay({ ...gridDone, pendingEvent: null });
    expect(tickedGrid.nations['643'].intelGridSabotageDays).toBe(24);

    // 3. industrial_cyber_sabotage + recalculateNationEconomy manufacturing/tech + monthly research halving
    let baseCyber = prepareInfiltratedState('380', '643', 50, 50);
    baseCyber = {
      ...baseCyber,
      nations: {
        ...baseCyber.nations,
        '643': {
          ...baseCyber.nations['643'],
          researchProgress: { grid_storage: 40, chip_line: 20 },
          researchCompleted: [],
        },
      },
    };
    const infraBefore = baseCyber.nations['643'].infrastructureQuality;

    const cyberOp = launchCovertOperation(baseCyber, '380', '643', 'industrial_cyber_sabotage', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(cyberOp.ok).toBe(true);
    const cyberDone = advanceOpToCompletion(
      cyberOp.state,
      COVERT_OPERATIONS.industrial_cyber_sabotage.durationDays
    );
    expect(cyberDone.nations['643'].intelCyberSabotageDays).toBe(25);
    expect(cyberDone.nations['643'].infrastructureQuality).toBeCloseTo(infraBefore - 2.5, 2);
    expect(cyberDone.nations['643'].researchProgress?.grid_storage).toBeCloseTo(28, 1);
    expect(cyberDone.nations['643'].researchProgress?.chip_line).toBeCloseTo(8, 1);

    const cyberBaseline = recalculateNationEconomy(
      { ...cyberDone.nations['643'], intelCyberSabotageDays: 0 },
      cyberDone.market,
      cyberDone.day
    );
    const recalcCyber = recalculateNationEconomy(
      cyberDone.nations['643'],
      cyberDone.market,
      cyberDone.day
    );
    expect(recalcCyber.resources.manufacturing.production).toBeLessThan(
      cyberBaseline.resources.manufacturing.production
    );
    expect(recalcCyber.resources.tech.production).toBeLessThan(
      cyberBaseline.resources.tech.production
    );

    const tickedCyber = advanceSimulationDay({ ...cyberDone, pendingEvent: null });
    expect(tickedCyber.nations['643'].intelCyberSabotageDays).toBe(24);

    // Compare 1 monthly research tick (day 29 -> day 30) with and without cyber sabotage
    const cleanMonthWorld: WorldState = {
      ...baseCyber,
      day: 29,
      pendingEvent: null,
      nations: {
        ...baseCyber.nations,
        '643': {
          ...baseCyber.nations['643'],
          intelCyberSabotageDays: 0,
          researchProgress: { grid_storage: 10 },
        },
      },
    };
    const sabotagedMonthWorld: WorldState = {
      ...cleanMonthWorld,
      nations: {
        ...cleanMonthWorld.nations,
        '643': {
          ...cleanMonthWorld.nations['643'],
          intelCyberSabotageDays: 25,
        },
      },
    };
    const cleanDay30 = advanceSimulationDay(cleanMonthWorld);
    const sabotagedDay30 = advanceSimulationDay(sabotagedMonthWorld);
    expect(sabotagedDay30.nations['643'].intelCyberSabotageDays).toBeLessThan(25);
    expect(sabotagedDay30.nations['643'].intelCyberSabotageDays).toBeGreaterThan(0);
    expect(sabotagedDay30.nations['643'].researchProgress?.grid_storage ?? 0).toBeLessThan(
      cleanDay30.nations['643'].researchProgress?.grid_storage ?? 0
    );

    // 4. military_sabotage: verifies forces degradation & BOTH attackerIso and defenderIso war progress sign
    let baseMil = prepareInfiltratedState('380', '643', 55, 55);
    const warRes = performDiplomaticAction(baseMil, '643', 'declare_war');
    expect(warRes.ok).toBe(true);
    baseMil = warRes.state;
    const warId = baseMil.activeWars.find(
      (w) => w.attackerIso === '380' && w.defenderIso === '643'
    )!.id;
    const forcesBefore = { ...baseMil.nations['643'].forces! };
    const milStrBefore = baseMil.nations['643'].militaryStrength;

    const milOpAttacker = launchCovertOperation(baseMil, '380', '643', 'military_sabotage', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(milOpAttacker.ok).toBe(true);
    const milAttackerDone = advanceOpToCompletion(
      milOpAttacker.state,
      COVERT_OPERATIONS.military_sabotage.durationDays
    );
    expect(milAttackerDone.nations['643'].forces!.land).toBeCloseTo(forcesBefore.land - 6, 1);
    expect(milAttackerDone.nations['643'].forces!.air).toBeCloseTo(forcesBefore.air - 6, 1);
    expect(milAttackerDone.nations['643'].forces!.sea).toBeCloseTo(forcesBefore.sea - 6, 1);
    expect(milAttackerDone.nations['643'].militaryStrength).toBeCloseTo(milStrBefore - 4, 1);
    expect(milAttackerDone.activeWars.find((w) => w.id === warId)!.attackerProgress).toBeCloseTo(
      6,
      1
    );

    // Defender ('643') sabotaging attacker ('380') shifts attackerProgress by -6
    const defenderInfiltrated = prepareInfiltratedState('643', '380', 55, 55);
    const defWorld: WorldState = {
      ...defenderInfiltrated,
      activeWars: [
        {
          id: 'war_test_380_643',
          attackerIso: '380',
          defenderIso: '643',
          startDay: 0,
          intensity: 60,
          attackerProgress: 10,
          phase: 'fighting',
        },
      ],
      nations: {
        ...defenderInfiltrated.nations,
        '380': { ...defenderInfiltrated.nations['380'], atWarWith: ['643'] },
        '643': {
          ...defenderInfiltrated.nations['643'],
          atWarWith: ['380'],
          treasuryB: 100,
          politicalCapital: 95,
        },
      },
    };
    const milOpDefender = launchCovertOperation(defWorld, '643', '380', 'military_sabotage', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(milOpDefender.ok).toBe(true);
    const milDefenderDone = advanceOpToCompletion(
      milOpDefender.state,
      COVERT_OPERATIONS.military_sabotage.durationDays
    );
    expect(
      milDefenderDone.activeWars.find((w) => w.id === 'war_test_380_643')!.attackerProgress
    ).toBeCloseTo(4, 1);

    // 5. leak_compromat
    const baseCompromat = prepareInfiltratedState('380', '643', 50, 80);
    const stabBeforeLeak = baseCompromat.nations['643'].stabilityPct;
    const cpBeforeLeak = baseCompromat.nations['643'].politicalCapital;
    const leakOp = launchCovertOperation(baseCompromat, '380', '643', 'leak_compromat', {
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(leakOp.ok).toBe(true);
    const leakDone = advanceOpToCompletion(
      leakOp.state,
      COVERT_OPERATIONS.leak_compromat.durationDays
    );
    expect(leakDone.nations['643'].stabilityPct).toBeCloseTo(stabBeforeLeak - 6, 1);
    expect(leakDone.nations['643'].politicalCapital).toBeCloseTo(cpBeforeLeak - 10, 1);
    expect(
      (leakDone.nations['643'].politicians ?? []).some(
        (p) => p.ministryId !== 'head_of_government' && p.inScandal === true
      )
    ).toBe(true);

    // 6. Detection & attribution on failed op (rollOverride: 99, detectionRollOverride: 1)
    let baseFail = prepareInfiltratedState('380', '643', 55, 80);
    const failAgentId = baseFail.intelligence!.agencies['380'].agents[0].id;
    baseFail = assignAgentToNetwork(baseFail, '380', '643', failAgentId).state;
    // Lower cover to 40 so -30 drop -> 10 (compromised & critical -> arrested)
    baseFail = {
      ...baseFail,
      intelligence: {
        ...baseFail.intelligence!,
        agencies: {
          ...baseFail.intelligence!.agencies,
          '380': {
            ...baseFail.intelligence!.agencies['380'],
            networks: {
              ...baseFail.intelligence!.agencies['380'].networks,
              '643': {
                ...baseFail.intelligence!.agencies['380'].networks['643'],
                cover: 40,
                strength: 50,
              },
            },
          },
        },
      },
    };
    const relBeforeFail = baseFail.nations['380'].relations['643'] ?? 0;
    const blownOp = launchCovertOperation(baseFail, '380', '643', 'grid_sabotage', {
      rollOverride: 99,
      detectionRollOverride: 1,
      agentId: failAgentId,
    });
    expect(blownOp.ok).toBe(true);
    const blownDone = advanceOpToCompletion(
      blownOp.state,
      COVERT_OPERATIONS.grid_sabotage.durationDays,
      99,
      1
    );
    const netBlown = blownDone.intelligence!.agencies['380'].networks['643'];
    expect(netBlown.cover).toBe(10);
    expect(netBlown.compromised).toBe(true);
    expect(netBlown.strength).toBe(15);
    const agentBlown = blownDone.intelligence!.agencies['380'].agents.find(
      (a) => a.id === failAgentId
    )!;
    expect(['arrested', 'compromised']).toContain(agentBlown.status);
    expect(blownDone.nations['380'].relations['643']).toBe(
      Math.max(-100, relBeforeFail - 32)
    );
    expect(
      blownDone.intelligence!.incidents.some(
        (inc) =>
          inc.attributed &&
          inc.actorIso === '380' &&
          inc.targetIso === '643' &&
          inc.outcome === 'detected'
      )
    ).toBe(true);
    expect(
      blownDone.news.some((n) => n.category === 'intelligence' && n.severity === 'critical')
    ).toBe(true);
  });

  it('runs autonomous AI major-power intelligence activity over 90 days with zero NaN and < 15ms daily tick average', () => {
    let world = createInitialWorldState('380', 'government');

    // Warmup tick + 90-day soak test
    world = advanceSimulationDay(world);
    world = { ...world, pendingEvent: null };

    const t0 = performance.now();
    for (let d = 0; d < 90; d++) {
      world = advanceSimulationDay(world);
      if (world.pendingEvent) {
        world = { ...world, pendingEvent: null };
      }
    }
    const avgMs = (performance.now() - t0) / 90;

    expect(avgMs).toBeLessThan(15);
    expect(world.day).toBe(91);
    expect(world.intelligence).toBeDefined();
    expect(world.intelligence!.incidents.length).toBeGreaterThan(0);
    expect(world.intelligence!.incidents.length).toBeLessThanOrEqual(60);

    // Check autonomous AI agencies acted (sweeps, posture shifts, ops, networks, or dossiers)
    const agencies = Object.values(world.intelligence!.agencies);
    expect(agencies.length).toBe(51);
    const aiAgencies = agencies.filter((ag) => ag.nationIso !== '380');
    const aiDidSweepOrPosture = aiAgencies.some(
      (ag) => ag.lastSweepDay >= 0 || ag.counterIntelPosture !== 'passive'
    );
    const aiHasOpsOrNetworks = aiAgencies.some(
      (ag) =>
        ag.activeOperations.length > 0 ||
        Object.keys(ag.networks).length > 0 ||
        Object.keys(ag.dossiers).length > 0
    );
    expect(aiDidSweepOrPosture).toBe(true);
    expect(aiHasOpsOrNetworks).toBe(true);

    // Check direct monthly AI helper produces activity cleanly
    const aiCheck = runAutonomousIntelligenceAI(
      { ...world, day: 120 },
      { rollOverride: 2, detectionRollOverride: 95 }
    );
    expect(Object.keys(aiCheck.intelligence!.agencies).length).toBe(51);

    // Zero NaN across all nations
    for (const nation of Object.values(world.nations)) {
      expect(Number.isFinite(nation.gdpB)).toBe(true);
      expect(Number.isFinite(nation.treasuryB)).toBe(true);
      expect(Number.isFinite(nation.approvalPct)).toBe(true);
      expect(Number.isFinite(nation.stabilityPct)).toBe(true);
      expect(Number.isFinite(nation.energySupplyGW)).toBe(true);
      expect(Number.isFinite(nation.electricityPriceIdx)).toBe(true);
      if (nation.isMajor) {
        const ag = world.intelligence!.agencies[nation.isoNum];
        expect(ag).toBeDefined();
        expect(Number.isFinite(ag.intelPoints)).toBe(true);
      } else {
        expect(world.intelligence!.agencies[nation.isoNum]).toBeUndefined();
      }
    }
  });

  it('hydrates legacy saves without intelligence via ensureWorldSystems idempotently and strips stale non-major agencies', () => {
    const fresh = createInitialWorldState('380', 'government');
    const minorIso = Object.values(fresh.nations).find((n) => !n.isMajor)!.isoNum;

    // 1. Legacy save missing intelligence and sabotage day counters
    const legacyNations = Object.fromEntries(
      Object.entries(fresh.nations).map(([iso, n]) => [
        iso,
        {
          ...n,
          intelGridSabotageDays: undefined,
          intelCyberSabotageDays: undefined,
        },
      ])
    );
    const legacyWorld: WorldState = {
      ...fresh,
      nations: legacyNations,
      intelligence: undefined,
    };

    const hydrated1 = ensureWorldSystems(legacyWorld);
    expect(hydrated1.intelligence).toBeDefined();
    expect(Object.keys(hydrated1.intelligence!.agencies).length).toBe(51);
    expect(hydrated1.intelligence!.agencies['380'].agents.length).toBe(3);
    expect(hydrated1.intelligence!.agencies[minorIso]).toBeUndefined();
    expect(hydrated1.intelligence!.agencies['643'].networks['804']).toBeDefined();
    expect(hydrated1.intelligence!.agencies['804'].networks['643']).toBeDefined();

    // 2. Idempotency
    const hydrated2 = ensureWorldSystems(hydrated1);
    expect(Object.keys(hydrated2.intelligence!.agencies)).toEqual(
      Object.keys(hydrated1.intelligence!.agencies)
    );
    expect(hydrated2.intelligence!.agencies['380'].agents).toEqual(
      hydrated1.intelligence!.agencies['380'].agents
    );
    expect(hydrated2.intelligence!.incidents.length).toBe(hydrated1.intelligence!.incidents.length);

    // 3. Stale non-major agency & out-of-range numeric clamping
    const corrupted: WorldState = {
      ...hydrated1,
      intelligence: {
        ...hydrated1.intelligence!,
        agencies: {
          ...hydrated1.intelligence!.agencies,
          '380': {
            ...hydrated1.intelligence!.agencies['380'],
            intelPoints: 999,
          },
          [minorIso]: {
            ...hydrated1.intelligence!.agencies['380'],
            nationIso: minorIso,
          },
        },
      },
    };
    const cleaned = ensureWorldSystems(corrupted);
    expect(cleaned.intelligence!.agencies[minorIso]).toBeUndefined();
    expect(cleaned.intelligence!.agencies['380'].intelPoints).toBe(100);
  });

  it('keeps all intelligence catalogs, operations, dossier tiers, and director portraits in Italian', () => {
    for (const opType of COVERT_OP_ORDER) {
      const bp = COVERT_OPERATIONS[opType as CovertOpType];
      expect(bp.title.trim().length).toBeGreaterThan(3);
      expect(bp.shortLabel.trim().length).toBeGreaterThan(2);
      expect(bp.description.trim().length).toBeGreaterThan(10);
      expect(bp.effectsSummary.trim().length).toBeGreaterThan(5);
    }
    for (const b of BUDGET_ORDER) {
      expect(INTEL_BUDGET_CONFIGS[b].label.trim().length).toBeGreaterThan(2);
      expect(INTEL_BUDGET_CONFIGS[b].description.trim().length).toBeGreaterThan(10);
    }
    for (const p of POSTURE_ORDER) {
      expect(COUNTER_INTEL_POSTURE_CONFIGS[p].label.trim().length).toBeGreaterThan(2);
      expect(COUNTER_INTEL_POSTURE_CONFIGS[p].description.trim().length).toBeGreaterThan(10);
    }
    expect(Object.keys(SPECIALTY_LABELS_IT).length).toBe(4);
    expect(Object.keys(DOSSIER_TIER_LABELS_IT).length).toBe(4);

    const world = makeFreshWorld();
    const cab = getCabinetMap(world.nations['380']);
    expect(cab.intelligence?.portraitKey).toBe('it_intel');
    expect(cab.intelligence?.roleTitle).toContain('Intelligence');
  });

  it('does not permanently strand or soft-lock operatives across target annexation, aborted ops, or compromised status', () => {
    // 1. Target annexed before monthly settlement must release the network's assigned operative
    let world = prepareInfiltratedState('380', '250', 45, 50);
    const agent0Id = world.intelligence!.agencies['380'].agents[0].id;
    const assigned = assignAgentToNetwork(world, '380', '250', agent0Id);
    expect(assigned.ok).toBe(true);

    const withAnnexedTarget: WorldState = {
      ...assigned.state,
      nations: {
        ...assigned.state.nations,
        '250': { ...assigned.state.nations['250'], occupation: 'annexed' },
      },
    };
    const afterMonthly = settleIntelligenceMonthly(withAnnexedTarget);
    const agent0AfterMonth = afterMonthly.intelligence!.agencies['380'].agents.find(
      (a) => a.id === agent0Id
    )!;
    expect(agent0AfterMonth.status).toBe('ready');
    expect(agent0AfterMonth.assignedTargetIso).toBeUndefined();

    // 2. Running operation with options.agentId whose target becomes annexed mid-op must release operative
    let worldOp = makeFreshWorld();
    const agent1Id = worldOp.intelligence!.agencies['380'].agents[1].id;
    worldOp = {
      ...worldOp,
      nations: {
        ...worldOp.nations,
        '380': { ...worldOp.nations['380'], treasuryB: 100, politicalCapital: 95 },
      },
      intelligence: {
        ...worldOp.intelligence!,
        agencies: {
          ...worldOp.intelligence!.agencies,
          '380': { ...worldOp.intelligence!.agencies['380'], intelPoints: 100 },
        },
      },
    };
    const opStarted = launchCovertOperation(worldOp, '380', '250', 'infiltrate_network', {
      agentId: agent1Id,
      rollOverride: 1,
      detectionRollOverride: 99,
    });
    expect(opStarted.ok).toBe(true);
    let midOpAnnexed: WorldState = {
      ...opStarted.state,
      nations: {
        ...opStarted.state.nations,
        '250': { ...opStarted.state.nations['250'], occupation: 'annexed' },
      },
    };
    midOpAnnexed = advanceOpToCompletion(
      midOpAnnexed,
      COVERT_OPERATIONS.infiltrate_network.durationDays
    );
    const agent1AfterAbortedOp = midOpAnnexed.intelligence!.agencies['380'].agents.find(
      (a) => a.id === agent1Id
    )!;
    expect(agent1AfterAbortedOp.status).toBe('ready');
    expect(agent1AfterAbortedOp.assignedTargetIso).toBeUndefined();

    // 3. Compromised operatives must recover over monthly settlement (or not permanently block all 6 slots)
    let worldComp = prepareInfiltratedState('380', '643', 45, 50);
    for (let i = 0; i < 3; i++) {
      worldComp = recruitAgent(worldComp, '380').state;
    }
    worldComp = {
      ...worldComp,
      intelligence: {
        ...worldComp.intelligence!,
        agencies: {
          ...worldComp.intelligence!.agencies,
          '380': {
            ...worldComp.intelligence!.agencies['380'],
            intelPoints: 100,
            agents: worldComp.intelligence!.agencies['380'].agents.map((a) => ({
              ...a,
              status: 'compromised' as const,
              assignedTargetIso: undefined,
            })),
          },
        },
      },
    };
    const settledComp = settleIntelligenceMonthly(worldComp);
    const hasReadyAfterRecovery = settledComp.intelligence!.agencies['380'].agents.some(
      (a) => a.status === 'ready'
    );
    const canRecruitReplacement = recruitAgent(settledComp, '380').ok;
    expect(hasReadyAfterRecovery || canRecruitReplacement).toBe(true);
  });
});
