import { describe, expect, it } from 'vitest';
import { LAWS } from '../data/laws';
import {
  EVENT_TEMPLATE_CATALOG,
  checkDynamicCrisisEvent,
} from '../data/events';
import { createInitialWorldState } from '../data/world2026';
import { PLANT_BLUEPRINTS, SOCIAL_GROUP_META } from './constants';
import { performDiplomaticAction } from './diplomacy';
import {
  acknowledgeInstitutionalOutcome,
  evaluateMandateProgress,
  getInstitutionalRiskStatus,
} from './mandate';
import {
  forecastLawVote,
  performOppositionAction,
  proposeLaw,
  runElection,
} from './politics';
import {
  LAFFER_PEAKS,
  advanceSimulationDay,
  buildPowerPlant,
  computeNationBreakdowns,
  cropConditions,
  decommissionPowerPlant,
  ensureWorldClimate,
  ensureWorldSystems,
  lafferRate,
  recalculateNationEconomy,
  resolveCrisisChoice,
  updateBudget,
  updateTaxes,
} from './simulation';
import {
  advanceResearch,
  reviewBlocs,
  warFrontFactor,
  withSanctionPressure,
} from './systems';
import {
  GlobalMarket,
  Nation,
  PlantType,
  PoliticalParty,
  PowerPlant,
  ResourceBalance,
  ResourceId,
  SocialGroupId,
  SocialGroupState,
  WorldState,
} from './types';

function makeEmptyResources(): Record<ResourceId, ResourceBalance> {
  const base: ResourceBalance = {
    production: 100,
    demand: 100,
    netExport: 0,
    shortagePct: 0,
    localPriceIdx: 100,
  };
  return {
    energy: { ...base },
    oilGas: { ...base },
    minerals: { ...base },
    agriculture: { ...base },
    manufacturing: { ...base },
    tech: { ...base },
    services: { ...base },
    defense: { ...base },
  };
}

function makeSocialGroups(initialApproval = 55): SocialGroupState[] {
  const shares: Record<SocialGroupId, number> = {
    workers: 24,
    middleClass: 25,
    business: 11,
    retirees: 18,
    youth: 11,
    farmers: 6,
    greens: 5,
  };
  return (Object.keys(shares) as SocialGroupId[]).map((id) => ({
    id,
    name: SOCIAL_GROUP_META[id].name,
    sharePct: shares[id],
    approval: initialApproval,
    disposableIncomeIdx: 100,
    strikeRisk: 15,
    priorityLabel: SOCIAL_GROUP_META[id].priorityLabel,
  }));
}

function makePowerPlant(
  id: string,
  type: PlantType,
  capacityGW: number,
  buildDaysLeft = 0
): PowerPlant {
  const bp = PLANT_BLUEPRINTS[type];
  return {
    id,
    name: `${bp.name} ${id}`,
    type,
    capacityGW,
    lat: 42,
    lon: 12.5,
    buildDaysLeft,
    totalBuildDays: bp.buildDays,
    costB: bp.costB,
    maintenanceMonthlyB: bp.maintenanceMonthlyB,
    co2PerGW: bp.co2PerGW,
  };
}

function makeDefaultMarket(): GlobalMarket {
  return {
    prices: {
      energy: 100,
      oilGas: 100,
      minerals: 100,
      agriculture: 100,
      manufacturing: 100,
      tech: 100,
      services: 100,
      defense: 100,
    },
    supplyDemandRatio: {
      energy: 1.02,
      oilGas: 1.0,
      minerals: 1.0,
      agriculture: 1.0,
      manufacturing: 1.0,
      tech: 1.0,
      services: 1.0,
      defense: 1.0,
    },
    oilShockLevel: 0,
  };
}

function makeMockNation(overrides: Partial<Nation> = {}): Nation {
  const defaultParties: PoliticalParty[] = [
    {
      id: 'p_center',
      name: 'Alleanza Civica',
      shortName: 'AC',
      color: '#38bdf8',
      seats: 150,
      econAxis: 0.2,
      socialAxis: 0.0,
      greenAxis: 0.1,
      inCoalition: true,
      isPlayerParty: true,
      supportPct: 37.5,
    },
    {
      id: 'p_right',
      name: 'Partito Conservatore',
      shortName: 'PC',
      color: '#6366f1',
      seats: 80,
      econAxis: 0.65,
      socialAxis: 0.55,
      greenAxis: -0.3,
      inCoalition: true,
      isPlayerParty: false,
      supportPct: 20,
    },
    {
      id: 'p_left',
      name: 'Partito Socialdemocratico',
      shortName: 'PS',
      color: '#ef4444',
      seats: 110,
      econAxis: -0.65,
      socialAxis: -0.4,
      greenAxis: 0.45,
      inCoalition: false,
      isPlayerParty: false,
      supportPct: 27.5,
    },
    {
      id: 'p_green',
      name: 'Verdi & Futuro',
      shortName: 'VF',
      color: '#10b981',
      seats: 60,
      econAxis: -0.4,
      socialAxis: -0.65,
      greenAxis: 0.9,
      inCoalition: false,
      isPlayerParty: false,
      supportPct: 15,
    },
  ];

  const nation: Nation = {
    isoNum: '380',
    iso2: 'IT',
    name: 'Italia',
    capital: 'Roma',
    continent: 'Europa',
    lat: 41.9,
    lon: 12.5,
    color: '#22c55e',
    flag: '🇮🇹',
    isMajor: true,
    populationM: 59,
    gdpB: 2350,
    baseGdpB: 2350,
    gdpGrowthPct: 1.1,
    debtToGdpPct: 135,
    treasuryB: 40,
    monthlyRevenueB: 80,
    monthlyExpenseB: 75,
    monthlyInterestB: 7,
    monthlyBalanceB: -2,
    spreadBps: 125,
    inflationPct: 2.3,
    unemploymentPct: 6.8,
    energyDemandGW: 60,
    energySupplyGW: 68,
    energyReserveRatio: 1.13,
    electricityPriceIdx: 100,
    co2EmissionsMt: 300,
    powerPlants: [
      makePowerPlant('g1', 'gas', 34),
      makePowerPlant('h1', 'hydro', 16),
      makePowerPlant('s1', 'solar', 12),
      makePowerPlant('w1', 'wind', 10),
    ],
    resourceEndowment: {
      energy: 1.0,
      oilGas: 0.25,
      minerals: 0.65,
      agriculture: 1.05,
      manufacturing: 1.25,
      tech: 0.95,
      services: 1.15,
      defense: 1.0,
    },
    resources: makeEmptyResources(),
    tradeBalanceMonthlyB: 2,
    taxes: {
      incomeTax: 32,
      corporateTax: 24,
      vatTax: 22,
      energyExcise: 20,
      tariffs: 5,
      wealthTax: 1,
    },
    budget: {
      healthcare: 6.8,
      education: 4.5,
      infrastructure: 3.2,
      defense: 1.9,
      welfare: 14.5,
      researchGreen: 2.0,
      security: 1.8,
    },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Presidente del Consiglio',
    approvalPct: 55,
    stabilityPct: 68,
    unrestPct: 18,
    politicalCapital: 60,
    healthcareQuality: 74,
    educationQuality: 70,
    infrastructureQuality: 68,
    socialGroups: makeSocialGroups(55),
    parties: defaultParties,
    totalSeats: 400,
    activeLawIds: [],
    activeStrikes: [],
    nextElectionDay: 1460,
    electionCycleDays: 1460,
    alliances: ['UE', 'NATO', 'G7'],
    tradePartners: ['276'],
    energyPartners: [],
    sanctionsAgainst: [],
    sanctionedBy: [],
    atWarWith: [],
    militaryStrength: 62,
    warExhaustion: 0,
    relations: { '250': 70, '276': 65, '643': -35 },
    history: [],
    causalLog: [],
    ...overrides,
  };

  return recalculateNationEconomy(nation, makeDefaultMarket(), 0);
}

function makeMockWorldState(overrides: Partial<WorldState> = {}): WorldState {
  const italy = makeMockNation();
  const france = makeMockNation({
    isoNum: '250',
    iso2: 'FR',
    name: 'Francia',
    capital: 'Parigi',
    lat: 48.85,
    lon: 2.35,
    flag: '🇫🇷',
    populationM: 68,
    gdpB: 3100,
    baseGdpB: 3100,
    debtToGdpPct: 112,
    powerPlants: [
      makePowerPlant('fr_n1', 'nuclear', 62),
      makePowerPlant('fr_h1', 'hydro', 24),
      makePowerPlant('fr_w1', 'wind', 16),
    ],
    relations: { '380': 70, '276': 75 },
    tradePartners: ['276'],
  });
  const germany = makeMockNation({
    isoNum: '276',
    iso2: 'DE',
    name: 'Germania',
    capital: 'Berlino',
    lat: 52.52,
    lon: 13.4,
    flag: '🇩🇪',
    populationM: 84,
    gdpB: 4600,
    baseGdpB: 4600,
    debtToGdpPct: 64,
    powerPlants: [
      makePowerPlant('de_w1', 'wind', 55),
      makePowerPlant('de_g1', 'gas', 45),
      makePowerPlant('de_s1', 'solar', 35),
    ],
    relations: { '380': 65, '250': 75 },
    tradePartners: ['380', '250'],
  });
  const rival = makeMockNation({
    isoNum: '643',
    iso2: 'RU',
    name: 'Russia',
    capital: 'Mosca',
    lat: 55.75,
    lon: 37.6,
    flag: '🇷🇺',
    populationM: 144,
    gdpB: 2100,
    baseGdpB: 2100,
    debtToGdpPct: 22,
    alliances: ['BRICS+'],
    tradePartners: [],
    relations: { '380': -35 },
    powerPlants: [
      makePowerPlant('ru_g1', 'gas', 55),
      makePowerPlant('ru_n1', 'nuclear', 28),
    ],
  });

  return {
    version: '1.0.0',
    day: 0,
    paused: false,
    speed: 1,
    playerNationIso: '380',
    playerRole: 'government',
    euFederationProgress: 20,
    euFederated: false,
    nations: {
      '380': italy,
      '250': france,
      '276': germany,
      '643': rival,
    },
    climate: { co2Ppm: 427.2, warmingC: 0 },
    market: makeDefaultMarket(),
    news: [],
    pendingEvent: null,
    activeWars: [],
    lastEventDay: -100,
    ...overrides,
  };
}

describe('GeoNexus 2026 — Simulation Engine', () => {
  it('Butterfly Effect: energy deficit spikes electricity price, hurts GDP growth, raises inflation and unrest', () => {
    const surplusWorld = makeMockWorldState();
    const deficitItaly = makeMockNation({
      powerPlants: [
        makePowerPlant('g_low', 'gas', 28),
        makePowerPlant('h_low', 'hydro', 12),
      ],
    });
    const deficitWorld = makeMockWorldState({
      nations: {
        ...surplusWorld.nations,
        '380': deficitItaly,
      },
    });

    // Immediate energy calculation check
    expect(deficitItaly.energySupplyGW).toBeLessThan(deficitItaly.energyDemandGW);
    expect(deficitItaly.electricityPriceIdx).toBeGreaterThan(150);
    expect(deficitItaly.resources.energy.shortagePct).toBeGreaterThan(20);
    expect(deficitItaly.resources.manufacturing.production).toBeLessThan(
      surplusWorld.nations['380'].resources.manufacturing.production
    );

    // Advance 60 days (2 monthly settlements)
    let sSurplus = surplusWorld;
    let sDeficit = deficitWorld;
    for (let d = 0; d < 60; d++) {
      sSurplus = advanceSimulationDay(sSurplus);
      sDeficit = advanceSimulationDay(sDeficit);
      // Clear any random crisis pause so both worlds compare cleanly
      if (sSurplus.pendingEvent) sSurplus = { ...sSurplus, pendingEvent: null };
      if (sDeficit.pendingEvent) sDeficit = { ...sDeficit, pendingEvent: null };
    }

    const itSurplus = sSurplus.nations['380'];
    const itDeficit = sDeficit.nations['380'];

    expect(itDeficit.electricityPriceIdx).toBeGreaterThan(itSurplus.electricityPriceIdx + 40);
    expect(itDeficit.gdpGrowthPct).toBeLessThan(itSurplus.gdpGrowthPct);
    expect(itDeficit.inflationPct).toBeGreaterThan(itSurplus.inflationPct);
    expect(itDeficit.unrestPct).toBeGreaterThan(itSurplus.unrestPct);
    expect(itDeficit.approvalPct).toBeLessThan(itSurplus.approvalPct);
    expect(itDeficit.history.length).toBe(2);
    expect(itDeficit.causalLog.length).toBeGreaterThanOrEqual(4);
  });

  it('Fiscal sliders: updateTaxes & updateBudget immediately recalculate fiscal balance and respect opposition guard', () => {
    const world = makeMockWorldState();
    const before = world.nations['380'];

    const raisedTaxWorld = updateTaxes(world, '380', { incomeTax: 40, corporateTax: 30 });
    const afterTax = raisedTaxWorld.nations['380'];
    expect(afterTax.monthlyRevenueB).toBeGreaterThan(before.monthlyRevenueB);
    expect(afterTax.monthlyBalanceB).toBeGreaterThan(before.monthlyBalanceB);

    const raisedBudgetWorld = updateBudget(world, '380', { healthcare: 11, welfare: 18 });
    const afterBudget = raisedBudgetWorld.nations['380'];
    expect(afterBudget.monthlyExpenseB).toBeGreaterThan(before.monthlyExpenseB);
    expect(afterBudget.monthlyBalanceB).toBeLessThan(before.monthlyBalanceB);

    // Opposition mode blocks fiscal changes for player nation
    const oppWorld: WorldState = { ...world, playerRole: 'opposition' };
    const blockedTax = updateTaxes(oppWorld, '380', { incomeTax: 15 });
    expect(blockedTax.nations['380'].taxes.incomeTax).toBe(before.taxes.incomeTax);
  });

  it('Power plants: blocks Italian nuclear before SMR law, unlocks after law, progresses build, and allows decommission', () => {
    const world = makeMockWorldState();

    // 1. Italy blocked from nuclear without nuclear_revival law
    const blocked = buildPowerPlant(world, '380', 'nuclear');
    expect(blocked.ok).toBe(false);
    expect(blocked.message).toContain('Piano Nucleare');

    // 2. Unlock nuclear via Parliament
    const passed = proposeLaw(world, 'nuclear_revival', true);
    expect(passed.passed).toBe(true);
    expect(passed.state.nations['380'].activeLawIds).toContain('nuclear_revival');

    // 3. Build nuclear plant now succeeds
    const built = buildPowerPlant(passed.state, '380', 'nuclear');
    expect(built.ok).toBe(true);
    const newPlant = built.state.nations['380'].powerPlants.find((p) => p.type === 'nuclear');
    expect(newPlant).toBeDefined();
    expect(newPlant!.buildDaysLeft).toBe(PLANT_BLUEPRINTS.nuclear.buildDays);

    // 4. Build solar plant and advance its 90 build days until online
    const builtSolar = buildPowerPlant(world, '380', 'solar');
    expect(builtSolar.ok).toBe(true);
    const solarPlant = builtSolar.state.nations['380'].powerPlants.find(
      (p) => p.buildDaysLeft === PLANT_BLUEPRINTS.solar.buildDays
    )!;
    let s = builtSolar.state;
    const supplyBeforeOnline = s.nations['380'].energySupplyGW;
    for (let i = 0; i < PLANT_BLUEPRINTS.solar.buildDays; i++) {
      s = advanceSimulationDay(s);
    }
    const completed = s.nations['380'].powerPlants.find((p) => p.id === solarPlant.id)!;
    expect(completed.buildDaysLeft).toBe(0);
    expect(s.news.some((n) => n.title.includes('Nuova centrale attiva'))).toBe(true);
    expect(s.nations['380'].energySupplyGW).toBeGreaterThan(supplyBeforeOnline);

    // 5. Decommission removes plant and reduces capacity
    const afterDecomm = decommissionPowerPlant(s, '380', completed.id);
    expect(afterDecomm.nations['380'].powerPlants.some((p) => p.id === completed.id)).toBe(false);
    expect(afterDecomm.nations['380'].energySupplyGW).toBeLessThan(s.nations['380'].energySupplyGW);
  });

  it('Politics: forecastLawVote, proposeLaw approval/rejection, concessions, and exclusive laws', () => {
    const world = makeMockWorldState();
    const italy = world.nations['380'];

    const taxCutLaw = LAWS.find((l) => l.id === 'tax_wedge_cut')!;
    const forecast = forecastLawVote(italy, taxCutLaw);
    expect(forecast.yesSeats + forecast.noSeats + forecast.abstainSeats).toBe(italy.totalSeats);
    expect(forecast.willPass).toBe(true);

    const resPass = proposeLaw(world, 'tax_wedge_cut');
    expect(resPass.passed).toBe(true);
    expect(resPass.state.nations['380'].activeLawIds).toContain('tax_wedge_cut');
    expect(resPass.state.nations['380'].politicalCapital).toBeLessThan(italy.politicalCapital);

    // Hostile far-left nationalization rejected by center-right coalition
    const natLaw = LAWS.find((l) => l.id === 'nationalize_grid')!;
    const natForecast = forecastLawVote(italy, natLaw);
    expect(natForecast.willPass).toBe(false);

    const resReject = proposeLaw(world, 'nationalize_grid');
    expect(resReject.passed).toBe(false);
    expect(resReject.state.nations['380'].activeLawIds).not.toContain('nationalize_grid');
    expect(resReject.state.nations['380'].stabilityPct).toBeLessThan(italy.stabilityPct);
    expect(resReject.state.nations['380'].politicalCapital).toBeLessThan(italy.politicalCapital);

    // Concessions boost strictly increases every party's vote score
    const boosted = forecastLawVote(italy, natLaw, 0.25);
    expect(boosted.partyVotes[0].score).toBeGreaterThan(natForecast.partyVotes[0].score);

    // Exclusive laws check
    const pensionRaise = proposeLaw(world, 'pension_age_raise', true);
    expect(pensionRaise.passed).toBe(true);
    const conflictFlex = proposeLaw(pensionRaise.state, 'pension_reform_flex', true);
    expect(conflictFlex.passed).toBe(false);
    expect(conflictFlex.message).toContain('Incompatibile');
  });

  it('Diplomacy: trade deals, sanctions, war & peace, and EU Federation milestone at 100%', () => {
    let world = makeMockWorldState();

    // Trade deal with France (rel = 70 >= 20)
    const td = performDiplomaticAction(world, '250', 'trade_deal');
    expect(td.ok).toBe(true);
    world = td.state;
    expect(world.nations['380'].tradePartners).toContain('250');
    expect(world.nations['250'].tradePartners).toContain('380');

    // Sanctions against rival (Russia) and lift
    const sanc = performDiplomaticAction(world, '643', 'sanction');
    expect(sanc.ok).toBe(true);
    world = sanc.state;
    expect(world.nations['380'].sanctionsAgainst).toContain('643');
    expect(world.nations['643'].sanctionedBy).toContain('380');

    const lift = performDiplomaticAction(world, '643', 'lift_sanction');
    expect(lift.ok).toBe(true);
    world = lift.state;
    expect(world.nations['380'].sanctionsAgainst).not.toContain('643');
    expect(world.nations['643'].sanctionedBy).not.toContain('380');

    // Declare war & propose peace
    const warRes = performDiplomaticAction(world, '643', 'declare_war');
    expect(warRes.ok).toBe(true);
    world = warRes.state;
    expect(world.nations['380'].atWarWith).toContain('643');
    expect(world.activeWars.length).toBe(1);

    const peaceRes = performDiplomaticAction(world, '643', 'propose_peace');
    expect(peaceRes.ok).toBe(true);
    world = peaceRes.state;
    expect(world.nations['380'].atWarWith).not.toContain('643');
    expect(world.activeWars.length).toBe(0);

    // EU Federation reaches 100% -> triggers historic proclamation & bonuses
    const nearFedWorld: WorldState = {
      ...world,
      euFederationProgress: 92,
      nations: {
        ...world.nations,
        '380': { ...world.nations['380'], politicalCapital: 60 },
      },
    };
    const gdpBefore = nearFedWorld.nations['380'].gdpB;
    const spreadBefore = nearFedWorld.nations['380'].spreadBps;
    const fedRes = performDiplomaticAction(nearFedWorld, '250', 'push_eu_federation');
    expect(fedRes.ok).toBe(true);
    expect(fedRes.state.euFederated).toBe(true);
    expect(fedRes.state.euFederationProgress).toBe(100);
    expect(fedRes.state.nations['380'].gdpB).toBeGreaterThan(gdpBefore);
    expect(fedRes.state.nations['380'].spreadBps).toBeLessThan(spreadBefore);
    expect(fedRes.state.news[0].title).toContain('Stati Uniti d’Europa');
  });

  it('Opposition mode actions & elections preserve seat totals and enable toppling a weak government', () => {
    const baseWorld = makeMockWorldState();
    const oppParties = baseWorld.nations['380'].parties.map((p) =>
      p.isPlayerParty
        ? { ...p, inCoalition: false, supportPct: 36, seats: 144 }
        : p.id === 'p_left' || p.id === 'p_green'
          ? { ...p, inCoalition: true, supportPct: 26, seats: 104 }
          : { ...p, inCoalition: false, supportPct: 12, seats: 48 }
    );

    let oppWorld: WorldState = {
      ...baseWorld,
      playerRole: 'opposition',
      nations: {
        ...baseWorld.nations,
        '380': {
          ...baseWorld.nations['380'],
          parties: oppParties,
          approvalPct: 48,
          stabilityPct: 54,
          politicalCapital: 70,
          socialGroups: makeSocialGroups(48),
        },
      },
    };

    // Motion of no confidence fails while incumbent is still above thresholds
    const premature = performOppositionAction(oppWorld, 'no_confidence');
    expect(premature.ok).toBe(false);

    // Run media campaign & shadow budget to erode government approval & boost player party
    const media = performOppositionAction(oppWorld, 'media_campaign');
    expect(media.ok).toBe(true);
    expect(media.state.nations['380'].approvalPct).toBeLessThan(48);

    const shadow = performOppositionAction(media.state, 'shadow_budget');
    expect(shadow.ok).toBe(true);
    const rally = performOppositionAction(shadow.state, 'rally');
    expect(rally.ok).toBe(true);

    // Government approval is now weak (< 42%) -> no confidence triggers snap election!
    expect(rally.state.nations['380'].approvalPct).toBeLessThan(42);
    const topple = performOppositionAction(rally.state, 'no_confidence');
    expect(topple.ok).toBe(true);

    const elected = topple.state.nations['380'];
    const totalSeatsAfter = elected.parties.reduce((acc, p) => acc + p.seats, 0);
    expect(totalSeatsAfter).toBe(elected.totalSeats);
    expect(elected.nextElectionDay).toBeGreaterThan(rally.state.day);
    expect(topple.state.playerRole).toBe('government');
  });

  it('Crisis choice resolution applies emergency energy boost & clears pendingEvent', () => {
    const base = makeMockWorldState();
    const withCrisis: WorldState = {
      ...base,
      paused: true,
      pendingEvent: {
        id: 'evt_test',
        title: 'Emergenza Rete Test',
        category: 'energy',
        description: 'Test descrizione',
        triggeredDay: 30,
        choices: [
          {
            id: 'boost_opt',
            label: 'Turbine mobili',
            description: 'Test',
            effectsPreview: '+4.5 GW',
            treasuryDeltaB: -5,
            stabilityDelta: 4,
            energyBoostGW: 4.5,
          },
        ],
      },
    };

    const supplyBefore = withCrisis.nations['380'].energySupplyGW;
    const resolved = resolveCrisisChoice(withCrisis, 'boost_opt');
    expect(resolved.pendingEvent).toBeNull();
    expect(resolved.paused).toBe(false);
    expect(resolved.nations['380'].energySupplyGW).toBeGreaterThan(supplyBefore + 3.5);
    expect(resolved.nations['380'].treasuryB).toBe(withCrisis.nations['380'].treasuryB - 5);
  });

  it('runElection on incumbent disaster hands government to opposition', () => {
    const base = makeMockWorldState();
    const disasterWorld: WorldState = {
      ...base,
      nations: {
        ...base.nations,
        '380': {
          ...base.nations['380'],
          approvalPct: 20,
          inflationPct: 11,
          unemploymentPct: 16,
          gdpGrowthPct: -3.5,
          unrestPct: 75,
        },
      },
    };

    const after = runElection(disasterWorld, '380');
    const it = after.nations['380'];
    const seatSum = it.parties.reduce((acc, p) => acc + p.seats, 0);
    expect(seatSum).toBe(it.totalSeats);
    expect(after.playerRole).toBe('opposition');
  });

  it('Oil/Gas shortage derates gas & coal power plants and cascades through supply chains', () => {
    const baseMarket = makeDefaultMarket();
    const stressedMarket: GlobalMarket = {
      ...baseMarket,
      oilShockLevel: 4,
      prices: { ...baseMarket.prices, oilGas: 210 },
    };

    const gasHeavyNormal = makeMockNation({
      sanctionedBy: [],
      energyPartners: ['250'],
      tradePartners: ['276'],
      powerPlants: [makePowerPlant('g_only', 'gas', 60)],
    });
    const gasHeavyCutOff = makeMockNation({
      sanctionedBy: ['840', '276', '250'],
      energyPartners: [],
      tradePartners: [],
      powerPlants: [makePowerPlant('g_only', 'gas', 60)],
    });

    const calmCalc = recalculateNationEconomy(gasHeavyNormal, baseMarket, 10);
    const shockCalc = recalculateNationEconomy(gasHeavyCutOff, stressedMarket, 10);

    expect(shockCalc.resources.oilGas.shortagePct).toBeGreaterThan(
      calmCalc.resources.oilGas.shortagePct + 30
    );
    // Max 25% derate on 60 GW gas plant -> drops from ~60 GW to ~45 GW
    expect(shockCalc.energySupplyGW).toBeLessThan(calmCalc.energySupplyGW);
    expect(shockCalc.energySupplyGW).toBeGreaterThanOrEqual(44.5);
    expect(shockCalc.electricityPriceIdx).toBeGreaterThan(calmCalc.electricityPriceIdx);
  });

  it('Performance & news cap: 175 nations advance daily well under 15ms and news stays <= 80', () => {
    const base = makeMockWorldState();
    const nations: Record<string, Nation> = { ...base.nations };
    for (let i = 0; i < 171; i++) {
      const iso = String(900 + i);
      nations[iso] = makeMockNation({
        isoNum: iso,
        iso2: 'XX',
        name: `Nazione ${i}`,
        isMajor: i < 20,
        gdpB: 80 + i * 5,
        baseGdpB: 80 + i * 5,
        populationM: 6 + (i % 20),
        powerPlants: [makePowerPlant(`p_${iso}`, 'gas', 4)],
        tradePartners: [],
        relations: {},
      });
    }

    let bigWorld: WorldState = {
      ...base,
      nations,
      news: Array.from({ length: 85 }, (_, idx) => ({
        id: `n_${idx}`,
        day: 0,
        dateStr: '01 Gen 2026',
        category: 'economy' as const,
        severity: 'info' as const,
        title: `Notizia ${idx}`,
        body: 'Test',
      })),
    };

    // Warmup + measure 10 daily ticks
    bigWorld = advanceSimulationDay(bigWorld);
    const t0 = performance.now();
    for (let d = 0; d < 10; d++) {
      bigWorld = advanceSimulationDay(bigWorld);
    }
    const avgMs = (performance.now() - t0) / 10;
    expect(avgMs).toBeLessThan(15);

    // Ensure news cap is enforced once a new news item arrives (e.g. build a plant)
    const afterBuild = buildPowerPlant(bigWorld, '380', 'solar');
    expect(afterBuild.ok).toBe(true);
    expect(afterBuild.state.news.length).toBeLessThanOrEqual(80);
  });

  it('Climate: CO2 rises, crop yield follows drought, and a weak harvest cuts farm output', () => {
    let state = makeMockWorldState();
    const startPpm = state.climate.co2Ppm;
    for (let i = 0; i < 30; i++) state = advanceSimulationDay(state);

    expect(state.climate.co2Ppm).toBeGreaterThan(startPpm);
    expect(state.climate.warmingC).toBeGreaterThan(0);
    const italy = state.nations['380'];
    expect(italy.cropYield).toBeGreaterThanOrEqual(0.55);
    expect(italy.cropYield).toBeLessThanOrEqual(1.06);
    expect(italy.droughtSeverity).toBeGreaterThanOrEqual(0);

    const dry = cropConditions({ isoNum: '818', lat: 26 }, state.climate, 180);
    const mild = cropConditions({ isoNum: '578', lat: 62 }, state.climate, 180);
    expect(dry.droughtSeverity).toBeGreaterThan(mild.droughtSeverity);

    const normal = recalculateNationEconomy({ ...italy, cropYield: 1 }, state.market, state.day);
    const weak = recalculateNationEconomy({ ...italy, cropYield: 0.6 }, state.market, state.day);
    expect(weak.resources.agriculture.production).toBeLessThan(normal.resources.agriculture.production);

    const legacy = ensureWorldClimate({ ...makeMockWorldState(), climate: undefined as never });
    expect(legacy.climate.co2Ppm).toBe(427.2);
  });

  it('Imported systems: sanction instruments, blocs, research, fronts, and solar storms', () => {
    const base = makeMockWorldState();
    base.nations['380'] = {
      ...base.nations['380'],
      tradePartners: ['276', '643'],
      energyPartners: ['643'],
    };
    base.nations['643'] = {
      ...base.nations['643'],
      tradePartners: ['380'],
      energyPartners: ['380'],
    };

    const tradeHit = performDiplomaticAction(base, '643', 'sanction', { instruments: ['trade'] });
    expect(tradeHit.ok).toBe(true);
    expect(tradeHit.state.nations['380'].sanctionInstruments?.['643']).toEqual(['trade']);
    expect(tradeHit.state.nations['380'].tradePartners).not.toContain('643');
    expect(tradeHit.state.nations['380'].energyPartners).toContain('643');

    const financeHit = performDiplomaticAction(tradeHit.state, '643', 'sanction', { instruments: ['finance'] });
    expect(financeHit.ok).toBe(true);
    expect(financeHit.state.nations['380'].sanctionInstruments?.['643']).toEqual(['trade', 'finance']);
    const pressed = withSanctionPressure(financeHit.state.nations);
    expect(pressed['643'].sanctionTrade).toBe(1);
    expect(pressed['643'].sanctionFinance).toBe(1);
    expect(pressed['643'].sanctionEnergy).toBe(0);

    const clean = recalculateNationEconomy(
      makeMockNation({ sanctionTrade: 0, sanctionFinance: 0, sanctionEnergy: 0 }),
      base.market,
      0
    );
    const financed = recalculateNationEconomy(
      makeMockNation({ sanctionedBy: ['643'], sanctionTrade: 0, sanctionFinance: 1, sanctionEnergy: 0 }),
      base.market,
      0
    );
    expect(financed.spreadBps).toBeGreaterThan(clean.spreadBps);

    const reviewed = reviewBlocs(makeMockWorldState(), 0);
    expect(reviewed.nations['380'].bloc).toBe('western');
    expect(reviewed.nations['643'].bloc).toBe('eastern');

    let researched = makeMockNation({
      budget: { ...makeMockNation().budget, researchGreen: 8 },
    });
    for (let month = 0; month < 4; month++) researched = advanceResearch(researched).nation;
    expect(researched.researchCompleted).toContain('field_medicine');

    const italy = makeMockNation();
    const france = makeMockNation({ isoNum: '250', lat: 48.85, lon: 2.35 });
    const australia = makeMockNation({ isoNum: '036', lat: -25.3, lon: 133.8 });
    expect(warFrontFactor(italy, france)).toBeGreaterThan(warFrontFactor(italy, australia));

    const calm = makeMockNation({
      powerPlants: [makePowerPlant('only_solar', 'solar', 40)],
      gridShock: false,
    });
    const shocked = recalculateNationEconomy({ ...calm, gridShock: true }, base.market, 0);
    expect(shocked.energySupplyGW).toBeLessThan(calm.energySupplyGW);

    let storm = makeMockWorldState({ solarStormDays: 2 });
    storm = advanceSimulationDay(storm);
    expect(storm.solarStormDays).toBe(1);
    expect(storm.nations['380'].gridShock).toBe(true);
    storm = advanceSimulationDay(storm);
    expect(storm.solarStormDays).toBe(0);
    expect(storm.nations['380'].gridShock).toBe(false);

    const pending = makeMockWorldState({
      pendingEvent: {
        id: 'evt_solar_test',
        title: 'Tempesta solare sulla rete',
        category: 'energy',
        description: 'Test',
        triggeredDay: 60,
        choices: [
          {
            id: 'storm_ride',
            label: 'Assorbi',
            description: 'Test',
            effectsPreview: 'Tempesta 10 giorni',
            solarStormDays: 10,
          },
        ],
      },
    });
    const resolved = resolveCrisisChoice(pending, 'storm_ride');
    expect(resolved.solarStormDays).toBe(10);
    expect(resolved.nations['380'].gridShock).toBe(true);
    expect(resolved.nations['380'].energySupplyGW).toBeLessThan(pending.nations['380'].energySupplyGW);

    const legacySystems = ensureWorldSystems({
      ...makeMockWorldState(),
      climate: undefined as never,
      solarStormDays: undefined,
    });
    expect(legacySystems.climate.co2Ppm).toBe(427.2);
    expect(legacySystems.solarStormDays).toBe(0);
    expect(legacySystems.nations['380'].researchCompleted).toEqual([]);
    expect(legacySystems.nations['380'].bloc).toBe('western');
  });

  it('Monthly settlement does not double-count surplus or deficit between treasury cash and sovereign debt', () => {
    const base = makeMockWorldState();
    // 1. Positive cash + strong surplus: cash increases, debt stock is NOT double-counted downward
    const surplusItaly = makeMockNation({
      treasuryB: 50,
      debtToGdpPct: 100,
      taxes: {
        incomeTax: 42,
        corporateTax: 32,
        vatTax: 25,
        energyExcise: 25,
        tariffs: 6,
        wealthTax: 3,
      },
      budget: {
        healthcare: 5,
        education: 3.5,
        infrastructure: 2,
        defense: 1.2,
        welfare: 10,
        researchGreen: 1.2,
        security: 1.2,
      },
    });
    expect(surplusItaly.monthlyBalanceB).toBeGreaterThan(15);

    let surplusState = makeMockWorldState({
      day: 29,
      nations: { ...base.nations, '380': surplusItaly },
    });
    const prevDebtStock = surplusItaly.gdpB * (surplusItaly.debtToGdpPct / 100);
    surplusState = advanceSimulationDay(surplusState);
    const settledSurplus = surplusState.nations['380'];
    const expectedNominalGdp =
      settledSurplus.gdpB * (1 + Math.max(-0.02, settledSurplus.inflationPct / 1200));
    const settledDebtStock = expectedNominalGdp * (settledSurplus.debtToGdpPct / 100);

    expect(settledSurplus.treasuryB).toBeGreaterThan(surplusItaly.treasuryB + 10);
    // Debt stock in dollars stays ~equal to prevDebtStock (tolerance for 2-decimal rounding on debtToGdpPct)
    expect(Math.abs(settledDebtStock - prevDebtStock)).toBeLessThan(1.5);

    // 2. Overdraft deficit (treasury starts at +2, large deficit pushes below 0): only overdraft portion adds to debt
    const deficitItaly = makeMockNation({
      treasuryB: 2,
      debtToGdpPct: 100,
      taxes: {
        incomeTax: 18,
        corporateTax: 14,
        vatTax: 12,
        energyExcise: 5,
        tariffs: 2,
        wealthTax: 0,
      },
      budget: {
        healthcare: 11,
        education: 8,
        infrastructure: 6,
        defense: 5,
        welfare: 18,
        researchGreen: 4,
        security: 3,
      },
    });
    expect(deficitItaly.monthlyBalanceB).toBeLessThan(-20);

    let deficitState = makeMockWorldState({
      day: 29,
      nations: { ...base.nations, '380': deficitItaly },
    });
    const prevDeficitDebt = deficitItaly.gdpB * (deficitItaly.debtToGdpPct / 100);
    deficitState = advanceSimulationDay(deficitState);
    const settledDeficit = deficitState.nations['380'];
    const deficitNominalGdp =
      settledDeficit.gdpB * (1 + Math.max(-0.02, settledDeficit.inflationPct / 1200));
    const settledDeficitDebt = deficitNominalGdp * (settledDeficit.debtToGdpPct / 100);
    const actualOverdraftBorrowed = -settledDeficit.treasuryB;

    expect(settledDeficit.treasuryB).toBeLessThan(0);
    // New debt equals overdraft borrowed (excluding the $2B paid from initial cash reserve)
    expect(Math.abs((settledDeficitDebt - prevDeficitDebt) - actualOverdraftBorrowed)).toBeLessThan(2);

    // 3. Recovery from negative treasury: surplus repays overdraft first and keeps remainder in cash without extra debt drop
    const recoveryItaly = makeMockNation({
      treasuryB: -5,
      debtToGdpPct: 100,
      taxes: surplusItaly.taxes,
      budget: surplusItaly.budget,
    });
    let recoveryState = makeMockWorldState({
      day: 29,
      nations: { ...base.nations, '380': recoveryItaly },
    });
    const prevRecoveryDebt = recoveryItaly.gdpB * (recoveryItaly.debtToGdpPct / 100);
    recoveryState = advanceSimulationDay(recoveryState);
    const settledRecovery = recoveryState.nations['380'];
    const recoveryNominalGdp =
      settledRecovery.gdpB * (1 + Math.max(-0.02, settledRecovery.inflationPct / 1200));
    const settledRecoveryDebt = recoveryNominalGdp * (settledRecovery.debtToGdpPct / 100);

    expect(settledRecovery.treasuryB).toBeGreaterThan(5);
    // Only the $5B overdraft is repaid from debt stock, NOT the full ~$20B+ surplus
    expect(Math.abs((prevRecoveryDebt - settledRecoveryDebt) - 5)).toBeLessThan(1.5);
  });

  it('Issue #31 — Passive 12-month Italy simulation keeps realistic fiscal, energy, growth & approval tension and fires regular crises', () => {
    // Deterministic PRNG (mulberry32) so test is 100% reproducible across runs
    let seed = 2026031;
    const rng = () => {
      seed = (seed + 0x6d2b79f5) | 0;
      let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };

    let state = createInitialWorldState('380', 'government');
    const startIt = state.nations['380'];

    // Realistic starting fiscal position: liquid cash < $45B and structural monthly deficit
    expect(startIt.treasuryB).toBeLessThan(45);
    expect(startIt.monthlyBalanceB).toBeLessThan(-1);
    expect(state.mandateObjectives?.length).toBe(3);

    const firedTemplateIds: string[] = [];
    let summerEnergyRatio = 0;

    for (let d = 0; d < 360; d++) {
      state = advanceSimulationDay(state, rng);
      if (state.day === 180) {
        summerEnergyRatio = state.nations['380'].energyReserveRatio;
      }
      if (state.pendingEvent) {
        firedTemplateIds.push(state.pendingEvent.templateId ?? state.pendingEvent.id);
        // Pick the last (no-spend / status-quo) option to simulate passive governance
        const passiveChoice =
          state.pendingEvent.choices[state.pendingEvent.choices.length - 1];
        state = resolveCrisisChoice(state, passiveChoice.id);
      }
      if (state.gameOutcome && !state.gameOutcome.acknowledged) {
        state = acknowledgeInstitutionalOutcome(state, 'continue');
      }
    }

    const endIt = state.nations['380'];
    // Public finances do NOT magically heal passively
    expect(endIt.treasuryB).toBeLessThan(startIt.treasuryB);
    expect(endIt.debtToGdpPct).toBeGreaterThanOrEqual(startIt.debtToGdpPct - 1.5);
    // Grid does NOT jump to 110% by itself in summer or winter
    expect(summerEnergyRatio).toBeLessThan(1.03);
    expect(endIt.energyReserveRatio).toBeLessThan(1.03);
    // Passive GDP growth and approval stay realistically pressured
    expect(endIt.gdpGrowthPct).toBeLessThan(1.6);
    expect(endIt.approvalPct).toBeLessThan(52);
    // Regular varied crises trigger across 12 months
    expect(firedTemplateIds.length).toBeGreaterThanOrEqual(4);
    expect(new Set(firedTemplateIds).size).toBeGreaterThanOrEqual(4);
  });

  it('Issue #31 — Expanded event catalog (30+ templates) covers Government & Opposition with deterministic RNG and real Opposition dilemmas', () => {
    expect(EVENT_TEMPLATE_CATALOG.length).toBeGreaterThanOrEqual(30);
    const govTemplates = EVENT_TEMPLATE_CATALOG.filter((t) => t.role === 'government');
    const oppTemplates = EVENT_TEMPLATE_CATALOG.filter((t) => t.role === 'opposition');
    expect(govTemplates.length).toBeGreaterThanOrEqual(22);
    expect(oppTemplates.length).toBeGreaterThanOrEqual(8);

    const categories = new Set(EVENT_TEMPLATE_CATALOG.map((t) => t.category));
    expect(categories.has('energy')).toBe(true);
    expect(categories.has('economy')).toBe(true);
    expect(categories.has('politics')).toBe(true);
    expect(categories.has('social')).toBe(true);
    expect(categories.has('diplomacy')).toBe(true);

    // Deterministic repeatability check (Issue #12 friendly)
    const oppBase = createInitialWorldState('380', 'opposition');
    const checkState: WorldState = { ...oppBase, day: 60, lastEventDay: 0 };
    const fixedRngA = () => 0.12;
    const fixedRngB = () => 0.12;
    const evA = checkDynamicCrisisEvent(checkState, checkState.nations['380'], fixedRngA);
    const evB = checkDynamicCrisisEvent(checkState, checkState.nations['380'], fixedRngB);
    expect(evA).not.toBeNull();
    expect(evA?.templateId).toBe(evB?.templateId);
    expect(evA?.role).toBe('opposition');

    // Run 12 months in Opposition mode and verify varied dilemmas fire & apply poll/momentum effects
    let seed = 2026099;
    const rng = () => {
      seed = (seed + 0x6d2b79f5) | 0;
      let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
      t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
      return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
    };

    let oppState = createInitialWorldState('380', 'opposition');
    expect(oppState.mandateObjectives?.length).toBe(3);
    const oppEvents: string[] = [];
    for (let d = 0; d < 360; d++) {
      oppState = advanceSimulationDay(oppState, rng);
      if (oppState.pendingElectionResult) {
        oppState = { ...oppState, pendingElectionResult: null, paused: false };
      }
      if (oppState.pendingEvent) {
        oppEvents.push(oppState.pendingEvent.templateId ?? oppState.pendingEvent.id);
        oppState = resolveCrisisChoice(oppState, oppState.pendingEvent.choices[0].id);
      }
      if (oppState.gameOutcome && !oppState.gameOutcome.acknowledged) {
        oppState = acknowledgeInstitutionalOutcome(oppState, 'continue');
      }
    }
    expect(oppEvents.length).toBeGreaterThanOrEqual(4);
    expect(new Set(oppEvents).size).toBeGreaterThanOrEqual(4);
  });

  it('Issue #31 — Mandate objectives track live victory and institutional crises (sovereign default & no-confidence fall)', () => {
    // 1. Legacy save hydration adds 3 mandate objectives cleanly
    const legacyHydrated = ensureWorldSystems({
      ...makeMockWorldState(),
      mandateObjectives: undefined,
      mandateBaseline: undefined,
    });
    expect(legacyHydrated.mandateObjectives?.length).toBe(3);

    // 2. Completing all 3 Government objectives triggers mandate_victory
    let winState = createInitialWorldState('380', 'government');
    const it = winState.nations['380'];
    const boostedNation: Nation = {
      ...it,
      energyReserveRatio: 1.12,
      activeLawIds: [...it.activeLawIds, 'green_grid_act', 'anti_corruption_digital'],
      monthlyBalanceB: 2.5,
      spreadBps: 110,
      treasuryB: 40,
      approvalPct: 62,
      stabilityPct: 80,
    };
    winState = evaluateMandateProgress(
      {
        ...winState,
        nations: { ...winState.nations, '380': boostedNation },
      },
      false
    );
    expect(winState.mandateObjectives?.every((o) => o.status === 'completed')).toBe(true);
    expect(winState.gameOutcome?.type).toBe('mandate_victory');
    expect(winState.gameOutcome?.severity).toBe('victory');
    expect(winState.paused).toBe(true);

    const resumed = acknowledgeInstitutionalOutcome(winState, 'continue');
    expect(resumed.gameOutcome?.acknowledged).toBe(true);
    expect(resumed.paused).toBe(false);

    // 3. Sovereign Default triggers on severe overdraft + high spread
    const defaultWorld = createInitialWorldState('380', 'government');
    const bankruptItaly: Nation = {
      ...defaultWorld.nations['380'],
      treasuryB: -85,
      spreadBps: 380,
      debtToGdpPct: 165,
    };
    const riskSummary = getInstitutionalRiskStatus(defaultWorld, bankruptItaly);
    expect(riskSummary.fiscalLevel).toBe('critical');

    const defaulted = evaluateMandateProgress(
      {
        ...defaultWorld,
        day: 90,
        nations: { ...defaultWorld.nations, '380': bankruptItaly },
      },
      true
    );
    expect(defaulted.gameOutcome?.type).toBe('sovereign_default');
    expect(defaulted.gameOutcome?.severity).toBe('defeat');
    const afterBailout = acknowledgeInstitutionalOutcome(defaulted, 'continue');
    expect(afterBailout.nations['380'].treasuryB).toBeGreaterThan(0);
    expect(afterBailout.paused).toBe(false);

    // 4. No-Confidence Fall warns on month 1 and triggers on month 2, allowing transition to Opposition
    const weakWorld = createInitialWorldState('380', 'government');
    const weakItaly: Nation = {
      ...weakWorld.nations['380'],
      approvalPct: 22,
      stabilityPct: 23,
    };
    const month1 = evaluateMandateProgress(
      {
        ...weakWorld,
        day: 60,
        nations: { ...weakWorld.nations, '380': weakItaly },
      },
      true
    );
    expect(month1.institutionalCrisisStreak).toBe(1);
    expect(month1.gameOutcome).toBeNull();

    const month2 = evaluateMandateProgress({ ...month1, day: 90 }, true);
    expect(month2.institutionalCrisisStreak).toBe(2);
    expect(month2.gameOutcome?.type).toBe('no_confidence_fall');
    const transitioned = acknowledgeInstitutionalOutcome(month2, 'transition');
    expect(transitioned.playerRole).toBe('opposition');
    expect(transitioned.mandateObjectives?.length).toBe(3);
  });

  it('Issue #26 — Day-0 preview matches Day-1 live KPIs, Effetto Farfalla and initial news', () => {
    const day0 = createInitialWorldState('380', 'government');
    const it0 = day0.nations['380'];
    const day1 = advanceSimulationDay(day0);
    const it1 = day1.nations['380'];

    // StartScreen (Day 0) and HUD/Economia/Energia (Day 1) must expose identical rounded KPIs
    expect(Math.round(it0.energyReserveRatio * 100)).toBe(
      Math.round(it1.energyReserveRatio * 100)
    );
    expect(Math.round(it0.spreadBps)).toBe(Math.round(it1.spreadBps));
    expect(it0.monthlyBalanceB).toBeCloseTo(it1.monthlyBalanceB, 1);

    // Last Day-0 history snapshot must match live Day-0 telemetry
    const lastHist = it0.history[it0.history.length - 1];
    expect(Math.round(lastHist.energyRatioPct)).toBe(
      Math.round(it0.energyReserveRatio * 100)
    );

    // Effetto Farfalla (causalLog) and initial news must reflect live values, not stale hardcoded 104% / 128
    const liveEnergyPctStr = `${Math.round(it0.energyReserveRatio * 100)}%`;
    const liveSpreadStr = `${Math.round(it0.spreadBps)}`;
    const itEnergyNews = day0.news.find((n) => n.id === 'news_init_1');
    const itEconomyNews = day0.news.find((n) => n.id === 'news_init_2');
    expect(itEnergyNews?.title).toContain(liveEnergyPctStr);
    expect(itEconomyNews?.title).toContain(liveSpreadStr);

    const spreadCausal = it0.causalLog.find((c) => c.id.startsWith('causal_spread_'));
    expect(spreadCausal?.headline).toContain(liveSpreadStr);

    // Works across other featured nations too (e.g., Germany '276')
    const de0 = day0.nations['276'];
    const de1 = day1.nations['276'];
    expect(Math.round(de0.energyReserveRatio * 100)).toBe(
      Math.round(de1.energyReserveRatio * 100)
    );
    expect(Math.round(de0.spreadBps)).toBe(Math.round(de1.spreadBps));
  });

  it('Issue #34 — Computes transparent KPI breakdowns, Laffer curve diminishing returns, and party vote factors', () => {
    const world = createInitialWorldState('380', 'government');
    const breakdowns = computeNationBreakdowns(world, '380');

    expect(breakdowns.gdp.factors.length).toBeGreaterThan(0);
    expect(breakdowns.debtSpread.factors.length).toBeGreaterThan(0);
    expect(breakdowns.energy.factors.length).toBeGreaterThan(0);
    expect(breakdowns.approval.factors.length).toBeGreaterThan(0);
    expect(breakdowns.treasury.factors.length).toBeGreaterThanOrEqual(3);

    // Laffer peaks match engine formula and show diminishing efficiency above peak
    expect(LAFFER_PEAKS.incomeTax).toBe(40);
    expect(LAFFER_PEAKS.corporateTax).toBe(32);
    expect(LAFFER_PEAKS.vatTax).toBe(24);
    expect(LAFFER_PEAKS.tariffs).toBe(22);
    expect(LAFFER_PEAKS.wealthTax).toBe(8);
    expect(lafferRate(40, 40)).toBe(40);
    expect(lafferRate(50, 40)).toBeLessThan(50);

    // Vote forecast exposes per-party factors and primary reason, reflecting concessions when enabled
    const law = LAWS[0];
    const baseForecast = forecastLawVote(world.nations['380'], law, 0);
    const concForecast = forecastLawVote(world.nations['380'], law, 0.28);
    expect(baseForecast.partyVotes.length).toBe(world.nations['380'].parties.length);
    for (const pv of baseForecast.partyVotes) {
      expect(pv.factors.length).toBeGreaterThanOrEqual(2);
      expect(pv.primaryReason.length).toBeGreaterThan(3);
    }
    expect(
      concForecast.partyVotes[0].factors.some((f) => f.label === 'Concessioni')
    ).toBe(true);
  });

  it('Issue #35 — Supports distinct parliamentary opposition actions and unified diplomatic treaties', () => {
    // 1. Parliamentary opposition action: obstruction (Ostruzionismo Parlamentare)
    let oppWorld = createInitialWorldState('380', 'opposition');
    const stabBefore = oppWorld.nations['380'].stabilityPct;
    const appBefore = oppWorld.nations['380'].approvalPct;
    const obsRes = performOppositionAction(oppWorld, 'obstruction');
    expect(obsRes.ok).toBe(true);
    expect(obsRes.state.nations['380'].stabilityPct).toBeLessThan(stabBefore);
    expect(obsRes.state.nations['380'].approvalPct).toBeLessThan(appBefore);

    // 2. Legacy trade_deal/energy_deal sync into unified world.diplomacy.treaties
    const govWorld = createInitialWorldState('380', 'government');
    const boostedGov: WorldState = {
      ...govWorld,
      nations: {
        ...govWorld.nations,
        '380': {
          ...govWorld.nations['380'],
          politicalCapital: 90,
          relations: { ...govWorld.nations['380'].relations, '076': 40 },
          tradePartners: govWorld.nations['380'].tradePartners.filter((x) => x !== '076'),
        },
      },
    };
    const tradeRes = performDiplomaticAction(boostedGov, '076', 'trade_deal');
    expect(tradeRes.ok).toBe(true);
    expect(
      tradeRes.state.diplomacy?.treaties.some(
        (t) =>
          t.active &&
          t.type === 'preferential_trade' &&
          (t.signatoryA === '076' || t.signatoryB === '076')
      )
    ).toBe(true);
  });
});
