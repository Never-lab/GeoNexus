import { describe, expect, it } from 'vitest';
import { LAWS } from '../data/laws';
import { createInitialWorldState } from '../data/world2026';
import { getHeadOfGovernment } from '../data/politicians';
import {
  CAMPAIGN_ACTIONS,
  CAMPAIGN_PLANKS,
  MAX_CAMPAIGN_PLANKS,
  callSnapElection,
  evaluateManifestoSynergy,
  executeCampaignAction,
  projectElectionSeats,
  settleCampaignMonthly,
  toggleCampaignPlank,
} from './campaign';
import { runElection } from './politics';
import { advanceSimulationDay, ensureWorldSystems, updateTaxes } from './simulation';
import { CareerStartConfig } from './types';

describe('GeoNexus 2026 — Modulo 2: Carriera Politica, Propaganda & Elezioni', () => {
  const sampleCareerConfig: CareerStartConfig = {
    enabled: true,
    firstName: 'Marco',
    lastName: 'Bellavista',
    gender: 'M',
    portraitKey: 'pool_m_1',
    partyId: 'it_pd',
    initialPlanks: ['salario_welfare', 'scudo_bollette', 'giovani_digitale'],
  };

  it('initializes Political Career mode with custom politician, portrait, party, 3 planks, and 180-day election countdown', () => {
    const world = createInitialWorldState('380', 'opposition', sampleCareerConfig);
    const italy = world.nations['380'];

    expect(world.playerRole).toBe('opposition');
    expect(world.career?.enabled).toBe(true);
    expect(world.career?.partyId).toBe('it_pd');
    expect(world.campaign?.active).toBe(true);
    expect(world.campaign?.selectedPlanks).toEqual(sampleCareerConfig.initialPlanks);
    expect(italy.nextElectionDay).toBe(180);

    const playerParty = italy.parties.find((p) => p.isPlayerParty);
    expect(playerParty?.id).toBe('it_pd');
    expect(playerParty?.inCoalition).toBe(false);

    const customPol = italy.politicians?.find((p) => p.id === world.career?.politicianId);
    expect(customPol).toBeDefined();
    expect(customPol?.firstName).toBe('Marco');
    expect(customPol?.lastName).toBe('Bellavista');
    expect(customPol?.portraitKey).toBe('pool_m_1');
  });

  it('enforces 1..3 manifesto propaganda ideas and calculates ideological coherence & target appeal', () => {
    let world = createInitialWorldState('380', 'opposition', sampleCareerConfig);
    const italy = world.nations['380'];
    const party = italy.parties.find((p) => p.id === 'it_pd')!;

    // Already at 3 planks -> adding a 4th fails cleanly
    const fourth = toggleCampaignPlank(world, 'flat_tax_imprese');
    expect(fourth.ok).toBe(false);

    // Deselect one, select another -> succeeds
    const removed = toggleCampaignPlank(world, 'giovani_digitale');
    expect(removed.ok).toBe(true);
    world = removed.state;
    expect(world.campaign!.selectedPlanks.length).toBe(2);

    const added = toggleCampaignPlank(world, 'transizione_verde');
    expect(added.ok).toBe(true);
    world = added.state;
    expect(world.campaign!.selectedPlanks.length).toBe(MAX_CAMPAIGN_PLANKS);

    const synergy = evaluateManifestoSynergy(italy, party, world.campaign!.selectedPlanks);
    expect(synergy.coherencePct).toBeGreaterThanOrEqual(50);
    expect(synergy.coherencePct).toBeLessThanOrEqual(100);
    expect(synergy.topGroups.length).toBeGreaterThan(0);

    // Ensure all 10 planks & 6 actions have valid Italian definitions
    expect(CAMPAIGN_PLANKS.length).toBe(10);
    expect(CAMPAIGN_ACTIONS.length).toBe(6);
  });

  it('executes propaganda actions, enforces cooldowns, raises polls, grants Career XP & rank promotions', () => {
    let world = createInitialWorldState('380', 'opposition', sampleCareerConfig);
    const supportBefore = world.nations['380'].parties.find((p) => p.id === 'it_pd')!.supportPct;
    const xpBefore = world.career!.careerXp;

    // 1. Launch national piazza rally
    const rally = executeCampaignAction(world, 'piazza_rally');
    expect(rally.ok).toBe(true);
    world = rally.state;
    const supportAfterRally = world.nations['380'].parties.find((p) => p.id === 'it_pd')!.supportPct;
    expect(supportAfterRally).toBeGreaterThan(supportBefore);
    expect(world.career!.careerXp).toBeGreaterThan(xpBefore);
    expect(world.campaign!.momentum).toBeGreaterThan(3);

    // Immediate repeat blocked by cooldown
    expect(executeCampaignAction(world, 'piazza_rally').ok).toBe(false);

    // 2. Social blitz + Regional tour + Fundraiser convention -> earns enough XP to promote from 'activist' to 'deputy'
    const social = executeCampaignAction(world, 'social_blitz');
    expect(social.ok).toBe(true);
    world = social.state;

    const fund = executeCampaignAction(world, 'fundraiser_convention');
    expect(fund.ok).toBe(true);
    world = fund.state;
    expect(world.career!.rank).toBe('deputy');

    const proj = projectElectionSeats(world.nations['380']);
    expect(proj.majorityNeeded).toBe(201);
    expect(proj.parties.reduce((acc, p) => acc + p.projectedSeats, 0)).toBe(400);
  });

  it('wins elections after a strong propaganda campaign, promotes custom politician to Head of Government, opens Election Night report, and tracks promises', () => {
    let world = createInitialWorldState('380', 'opposition', sampleCareerConfig);

    // Simulate a surging campaign & unpopular incumbent right before Election Day
    const italy = world.nations['380'];
    world = {
      ...world,
      day: 180,
      nations: {
        ...world.nations,
        '380': {
          ...italy,
          approvalPct: 24,
          inflationPct: 7.5,
          unemploymentPct: 11.2,
          gdpGrowthPct: -1.4,
          unrestPct: 55,
          parties: italy.parties.map((p) =>
            p.id === 'it_pd'
              ? { ...p, supportPct: 44 }
              : p.inCoalition
                ? { ...p, supportPct: Math.max(5, p.supportPct * 0.55) }
                : p
          ),
        },
      },
      campaign: {
        ...world.campaign!,
        momentum: 22,
      },
    };

    const postElection = runElection(world, '380');
    expect(postElection.playerRole).toBe('government');
    expect(postElection.paused).toBe(true);
    expect(postElection.pendingElectionResult).not.toBeNull();
    expect(postElection.pendingElectionResult!.playerWon).toBe(true);
    expect(postElection.pendingElectionResult!.prevRole).toBe('opposition');
    expect(postElection.pendingElectionResult!.nextRole).toBe('government');
    expect(postElection.career!.electionsWon).toBe(1);
    expect(postElection.career!.rank).toBe('head_of_government');
    expect(postElection.career!.promises.length).toBe(3);

    // Custom politician Marco Bellavista is now the actual Head of Government!
    const newHead = getHeadOfGovernment(postElection.nations['380']);
    expect(newHead?.id).toBe(postElection.career!.politicianId);
    expect(newHead?.firstName).toBe('Marco');
    expect(newHead?.lastName).toBe('Bellavista');

    // Fulfill the 'scudo_bollette' promise by cutting energy excise to 16% and settling a month
    const cutTaxes = updateTaxes(postElection, '380', { energyExcise: 16 });
    const afterMonth = settleCampaignMonthly(cutTaxes, 210);
    const scudoPromise = afterMonth.career!.promises.find((p) => p.plankId === 'scudo_bollette');
    expect(scudoPromise?.status).toBe('fulfilled');
    expect(afterMonth.career!.credibility).toBeGreaterThan(postElection.career!.credibility);
  });

  it('supports calling snap elections from Government and hydrates legacy saves cleanly', () => {
    let world = createInitialWorldState('380', 'government');
    const snap = callSnapElection(world);
    expect(snap.ok).toBe(true);
    world = snap.state;
    expect(world.nations['380'].nextElectionDay).toBe(90);
    expect(world.campaign!.active).toBe(true);

    // Simulate 35 days with zero NaN & clean monthly campaign settlement
    let sim = world;
    for (let i = 0; i < 35; i++) {
      sim.pendingEvent = null;
      sim = advanceSimulationDay(sim);
    }
    expect(sim.campaign!.pollHistory.length).toBeGreaterThanOrEqual(2);

    // Legacy save without career/campaign gets hydrated automatically
    const legacy = { ...world, career: undefined, campaign: undefined };
    const hydrated = ensureWorldSystems(legacy);
    expect(hydrated.career).toBeDefined();
    expect(hydrated.campaign).toBeDefined();
    expect(hydrated.campaign!.selectedPlanks.length).toBe(3);
  });

  it('references only valid law IDs in CAMPAIGN_PLANKS and fulfills promises when those real laws are enacted', () => {
    const validLawIds = new Set(LAWS.map((law) => law.id));

    for (const plank of CAMPAIGN_PLANKS) {
      for (const lawId of plank.relatedLawIds ?? []) {
        expect(validLawIds.has(lawId)).toBe(true);
      }
    }

    const baseWorld = createInitialWorldState('380', 'government');
    // Baseline nation that fails all numeric fallback thresholds so fulfillment must come purely from activeLawIds
    const strictNation = {
      ...baseWorld.nations['380'],
      taxes: {
        incomeTax: 40,
        corporateTax: 30,
        vatTax: 25,
        energyExcise: 26,
        tariffs: 2,
        wealthTax: 0,
      },
      budget: {
        healthcare: 5,
        education: 3,
        infrastructure: 2,
        defense: 1,
        welfare: 10,
        researchGreen: 1,
        security: 1,
      },
      inflationPct: 4.5,
      stabilityPct: 55,
      energyReserveRatio: 0.95,
      spreadBps: 180,
      gdpGrowthPct: 0.4,
      unemploymentPct: 9.5,
      activeLawIds: [] as string[],
      politicians: (baseWorld.nations['380'].politicians ?? []).map((p) => ({
        ...p,
        inScandal: false,
      })),
    };

    const lawToPlankChecks: Array<{ plankId: string; lawId: string }> = [
      { plankId: 'flat_tax_imprese', lawId: 'tax_wedge_cut' },
      { plankId: 'flat_tax_imprese', lawId: 'deregulation_market' },
      { plankId: 'salario_welfare', lawId: 'minimum_wage' },
      { plankId: 'salario_welfare', lawId: 'healthcare_hiring' },
      { plankId: 'scudo_bollette', lawId: 'energy_price_cap' },
      { plankId: 'sicurezza_confini', lawId: 'defense_modernization' },
      { plankId: 'transizione_verde', lawId: 'green_grid_act' },
      { plankId: 'nucleare_industria', lawId: 'nuclear_revival' },
      { plankId: 'europa_forte', lawId: 'eu_fiscal_union' },
      { plankId: 'europa_forte', lawId: 'eu_federal_referendum' },
      { plankId: 'sovranita_agricola', lawId: 'agro_protection' },
      { plankId: 'giovani_digitale', lawId: 'housing_youth_plan' },
      { plankId: 'giovani_digitale', lawId: 'semiconductor_chips_act' },
      { plankId: 'mani_pulite', lawId: 'anti_corruption_digital' },
    ];

    for (const { plankId, lawId } of lawToPlankChecks) {
      const plank = CAMPAIGN_PLANKS.find((p) => p.id === plankId)!;
      expect(plank.checkFulfilled(strictNation, 10)).toBe(false);
      expect(
        plank.checkFulfilled({ ...strictNation, activeLawIds: [lawId] }, 10)
      ).toBe(true);
    }
  });
});
