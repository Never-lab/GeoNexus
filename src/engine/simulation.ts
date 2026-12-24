import { checkDynamicCrisisEvent, checkSolarStorm } from '../data/events';
import { LAWS } from '../data/laws';
import {
  MONTHS_IT,
  PLANT_BLUEPRINTS,
  RESOURCE_META,
  formatBillions,
  formatSignedBillions,
  getSimDateParts,
} from './constants';
import { computeCabinetModifiers, settleCabinetMonthly } from './cabinet';
import { ensureCareerAndCampaign, settleCampaignMonthly } from './campaign';
import {
  advanceResearch,
  RESEARCH_NODES,
  researchDone,
  reviewBlocs,
  withSanctionPressure,
} from './systems';
import { computeWeightedApproval, prependNews, runElection } from './politics';
import { advanceWars, ensureWorldWar, recoverForces } from './war';
import {
  advanceIntelligenceDay,
  ensureWorldIntelligence,
  runAutonomousIntelligenceAI,
  settleIntelligenceMonthly,
} from './intelligence';
import {
  TreatyModifiers,
  computeTreatyModifiers,
  ensureWorldDiplomacy,
  settleDiplomacyMonthly,
} from './diplomacyAdvanced';
import { ensureWorldMandate, evaluateMandateProgress } from './mandate';
import {
  ActiveStrike,
  BudgetPolicy,
  CausalInsight,
  GlobalMarket,
  HistoryPoint,
  KpiFactor,
  LawDefinition,
  ClimateState,
  Nation,
  NationKpiBreakdowns,
  PlantType,
  PowerPlant,
  ResearchNodeId,
  ResourceBalance,
  ResourceId,
  SocialGroupState,
  TaxPolicy,
  WorldState,
} from './types';

export const INITIAL_CLIMATE: ClimateState = {
  co2Ppm: 427.2,
  warmingC: 0,
};

export function ensureWorldClimate(state: WorldState): WorldState {
  const climate = state.climate;
  if (
    climate &&
    Number.isFinite(climate.co2Ppm) &&
    Number.isFinite(climate.warmingC)
  ) {
    return state;
  }
  return { ...state, climate: { ...INITIAL_CLIMATE } };
}

export function ensureWorldSystems(state: WorldState): WorldState {
  const withClimate = ensureWorldClimate(state);
  const nations: Record<string, Nation> = {};
  for (const [iso, nation] of Object.entries(withClimate.nations ?? {})) {
    nations[iso] = {
      ...nation,
      researchProgress: nation.researchProgress ?? {},
      researchCompleted: nation.researchCompleted ?? [],
      sanctionInstruments: nation.sanctionInstruments ?? {},
    };
  }
  const reviewed = reviewBlocs({ ...withClimate, nations, news: withClimate.news ?? [] }, withClimate.day ?? 0);
  const withWar = ensureWorldWar({
    ...reviewed,
    solarStormDays: withClimate.solarStormDays ?? 0,
  });
  return ensureWorldMandate(
    ensureWorldDiplomacy(ensureWorldIntelligence(ensureCareerAndCampaign(withWar)))
  );
}

function sumWorldEmissionsMt(nations: Record<string, Nation>): number {
  let total = 0;
  for (const nation of Object.values(nations)) {
    total += Math.max(0, nation.co2EmissionsMt || 0);
  }
  return total;
}

export function advanceClimate(
  prev: ClimateState | undefined,
  nations: Record<string, Nation>
): ClimateState {
  const base = prev && Number.isFinite(prev.co2Ppm) ? prev : INITIAL_CLIMATE;
  const emissions = sumWorldEmissionsMt(nations);
  const reference =
    base.referenceEmissionMt && base.referenceEmissionMt > 0
      ? base.referenceEmissionMt
      : Math.max(1, emissions);
  const ratio = clamp(emissions / reference, 0.35, 2.2);
  const co2Ppm = Math.round((base.co2Ppm + 0.0066 * ratio) * 1000) / 1000;
  const warmingC =
    Math.round(
      (base.warmingC + 0.00035 * ratio + Math.max(0, co2Ppm - INITIAL_CLIMATE.co2Ppm) * 0.00004) * 100000
    ) / 100000;
  return {
    co2Ppm,
    warmingC,
    referenceEmissionMt: reference,
  };
}

export function cropConditions(
  nation: Pick<Nation, 'isoNum' | 'lat'>,
  climate: ClimateState,
  day: number
): { cropYield: number; droughtSeverity: number } {
  const { month } = getSimDateParts(day);
  const absLat = Math.abs(nation.lat);
  const southern = nation.lat < 0;
  const summer = southern ? month === 11 || month <= 1 : month >= 5 && month <= 7;
  const winter = southern ? month >= 5 && month <= 7 : month === 11 || month <= 1;
  const dryBelt = absLat >= 12 && absLat <= 36;
  const wobble = ((Number(nation.isoNum) || 0) % 17) / 100;
  const droughtSeverity = round2(
    clamp(
      0.06 +
        climate.warmingC * 0.4 +
        (dryBelt ? 0.16 : 0) +
        (summer ? 0.1 : 0) -
        (winter ? 0.04 : 0) +
        wobble * 0.15,
      0,
      1
    )
  );
  const winterPenalty = winter && absLat > 48 ? 0.07 : 0;
  const cropYield = round2(clamp(1.03 - droughtSeverity * 0.42 - winterPenalty, 0.55, 1.06));
  return { cropYield, droughtSeverity };
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

const LAW_MAP: Record<string, LawDefinition> = Object.fromEntries(
  LAWS.map((law) => [law.id, law])
);

const TOPOLOGICAL_NON_ENERGY_RESOURCES: ResourceId[] = [
  'minerals',
  'agriculture',
  'manufacturing',
  'tech',
  'services',
  'defense',
];

const TRADE_VALUE_WEIGHT: Record<ResourceId, number> = {
  energy: 0.7,
  oilGas: 1.35,
  minerals: 0.95,
  agriculture: 0.85,
  manufacturing: 1.5,
  tech: 1.75,
  services: 1.25,
  defense: 0.9,
};

interface AggregatedLawEffects {
  gdpGrowthMod: number;
  inflationMod: number;
  unemploymentMod: number;
  stabilityMod: number;
  energyDemandMod: number;
  co2Mod: number;
  healthcareMod: number;
  researchMod: number;
}

function getLawEffects(activeLawIds: string[]): AggregatedLawEffects {
  const agg: AggregatedLawEffects = {
    gdpGrowthMod: 0,
    inflationMod: 0,
    unemploymentMod: 0,
    stabilityMod: 0,
    energyDemandMod: 0,
    co2Mod: 0,
    healthcareMod: 0,
    researchMod: 0,
  };
  for (const id of activeLawIds) {
    const law = LAW_MAP[id];
    if (!law) continue;
    agg.gdpGrowthMod += law.gdpGrowthMod ?? 0;
    agg.inflationMod += law.inflationMod ?? 0;
    agg.unemploymentMod += law.unemploymentMod ?? 0;
    agg.stabilityMod += law.stabilityMod ?? 0;
    agg.energyDemandMod += law.energyDemandMod ?? 0;
    agg.co2Mod += law.co2Mod ?? 0;
    agg.healthcareMod += law.healthcareMod ?? 0;
    agg.researchMod += law.researchMod ?? 0;
  }
  return agg;
}

export const LAFFER_PEAKS: Partial<Record<keyof TaxPolicy, number>> = {
  incomeTax: 40,
  corporateTax: 32,
  vatTax: 24,
  tariffs: 22,
  wealthTax: 8,
};

export function lafferRate(rate: number, peak: number): number {
  const excess = Math.max(0, rate - peak);
  return rate * Math.max(0.45, 1 - excess * 0.011);
}

function computeTotalStrikeIntensity(strikes: ActiveStrike[]): number {
  if (!strikes.length) return 0;
  let total = 0;
  for (const s of strikes) {
    total += s.intensity;
  }
  return clamp(total, 0, 1.5);
}

function deterministicPlantCoords(
  lat: number,
  lon: number,
  index: number
): { lat: number; lon: number } {
  const goldenAngle = 2.399963229728653;
  const angle = index * goldenAngle;
  const radius = 0.65 + Math.min(3.2, Math.sqrt(index + 1) * 0.55);
  const nextLat = clamp(lat + Math.sin(angle) * radius * 0.65, -78, 78);
  let nextLon = lon + Math.cos(angle) * radius;
  if (nextLon > 180) nextLon -= 360;
  if (nextLon < -180) nextLon += 360;
  return { lat: round2(nextLat), lon: round2(nextLon) };
}

export function recalculateNationEconomy(
  nation: Nation,
  market: GlobalMarket,
  day: number,
  treatyMods?: TreatyModifiers
): Nation {
  const { month } = getSimDateParts(day);
  const lawEffects = getLawEffects(nation.activeLawIds);
  const cab = nation.politicians && nation.politicians.length > 0 ? computeCabinetModifiers(nation) : null;
  const strikeIntensity = computeTotalStrikeIntensity(nation.activeStrikes);
  const warCount = nation.atWarWith.length;
  const sanctionCount = nation.sanctionedBy.length;
  const sanctionTrade = nation.sanctionTrade ?? sanctionCount;
  const sanctionFinance = nation.sanctionFinance ?? sanctionCount;
  const sanctionEnergy = nation.sanctionEnergy ?? sanctionCount;

  // 1. Seasonal energy demand wave (winter heating + summer cooling AC peaks in temperate/warm belts)
  const hemiSign = nation.lat >= 0 ? 1 : -1;
  const absLat = Math.abs(nation.lat);
  const seasonCos = Math.cos((2 * Math.PI * month) / 12);
  const winterLoad = Math.max(0, seasonCos * hemiSign) * 0.048;
  const summerCoolingLoad = absLat < 50 ? Math.max(0, -seasonCos * hemiSign) * 0.064 : 0;
  const seasonWave = 1 + winterLoad + summerCoolingLoad - 0.008;
  const electrificationDrift = 1 + Math.min(0.14, (Math.max(0, day) / 365) * 0.022);

  // Baseline electricity demand respects each nation's real 2026 grid baseline and scales with GDP growth
  const gdpScaleRatio =
    nation.baseGdpB > 0 ? Math.pow(Math.max(0.2, nation.gdpB / nation.baseGdpB), 0.78) : 1;
  const rawBaseDemandGW =
    nation.baseEnergyDemandGW && nation.baseEnergyDemandGW > 0
      ? nation.baseEnergyDemandGW * gdpScaleRatio
      : Math.max(
          0.4,
          nation.gdpB * 0.022 + Math.min(nation.populationM * 0.12, nation.gdpB * 0.012)
        );
  const industrialIntensity =
    nation.baseEnergyDemandGW && nation.baseEnergyDemandGW > 0
      ? 1.0
      : clamp(
          1 +
            ((nation.resourceEndowment.manufacturing ?? 1) - 1) * 0.06 +
            ((nation.resourceEndowment.tech ?? 1) - 1) * 0.04,
          0.88,
          1.18
        );
  const lawDemandMult = clamp(1 + lawEffects.energyDemandMod, 0.72, 1.25);
  const cabEnergyMult = cab ? clamp(1 - cab.energyEfficiencyBonus, 0.9, 1.08) : 1.0;
  const gridEfficiencyMult = clamp(1 + (58 - nation.infrastructureQuality) * 0.001, 0.94, 1.06);
  const energyDemandGW = round2(
    Math.max(
      0.3,
      rawBaseDemandGW *
        industrialIntensity *
        lawDemandMult *
        cabEnergyMult *
        gridEfficiencyMult *
        seasonWave *
        electrificationDrift *
        (researchDone(nation, 'grid_storage') ? 0.97 : 1)
    )
  );

  // Operational plant breakdown (needed before oilGas demand & fuel derate)
  let rawOperationalGW = 0;
  let fossilGW = 0;
  let plantMaintMonthlyB = 0;
  let plantCo2Mt = 0;

  for (const p of nation.powerPlants) {
    if (p.buildDaysLeft > 0) continue;
    rawOperationalGW += p.capacityGW;
    if (PLANT_BLUEPRINTS[p.type].needsFuel) {
      fossilGW += p.capacityGW;
    }
    plantMaintMonthlyB += p.maintenanceMonthlyB;
    plantCo2Mt += p.capacityGW * p.co2PerGW * 1.4;
  }
  const fossilShare = rawOperationalGW > 0 ? fossilGW / rawOperationalGW : 0.4;

  // 2. Supply chains: compute oilGas first (no upstream inputs)
  const baseScale = Math.max(10, Math.sqrt(Math.max(1, nation.gdpB)) * 4.5);
  const strikeProdPenalty = Math.min(0.24, strikeIntensity * 0.15);
  const warProdPenalty =
    warCount > 0 ? Math.min(0.28, warCount * 0.08 + nation.warExhaustion * 0.002) : 0;

  const oilGasDemand = round2(baseScale * (0.95 + fossilShare * 0.55));
  const oilGasProd = round2(
    Math.max(
      0.1,
      baseScale *
        (nation.resourceEndowment.oilGas ?? 0.3) *
        (1 - strikeProdPenalty * 0.8) *
        (1 - warProdPenalty * 0.85)
    )
  );
  const oilGasNet = round2(oilGasProd - oilGasDemand);
  let oilGasShortage = 0;
  if (oilGasNet < 0) {
    const gap = -oilGasNet;
    const oilImportCov = clamp(
      0.92 +
        nation.tradePartners.length * 0.02 +
        nation.energyPartners.length * 0.045 +
        ((treatyMods?.energyBonusGW ?? 0) > 0 ? 0.03 : 0) -
        sanctionEnergy * 0.17 -
        warCount * 0.16 -
        nation.taxes.tariffs * 0.004 -
        Math.max(0, (market.prices.oilGas - 110) * 0.0032) -
        market.oilShockLevel * 0.11,
      0.15,
      0.99
    );
    oilGasShortage = round2(clamp(((gap * (1 - oilImportCov)) / Math.max(0.1, oilGasDemand)) * 100, 0, 100));
  }
  const oilGasPriceIdx = round2(
    clamp(
      market.prices.oilGas *
        (1 + (oilGasShortage / 100) * 1.5 + (oilGasNet < 0 ? nation.taxes.tariffs * 0.004 : 0)),
      65,
      360
    )
  );

  const resources: Record<ResourceId, ResourceBalance> = {
    ...nation.resources,
    oilGas: {
      production: oilGasProd,
      demand: oilGasDemand,
      netExport: oilGasNet,
      shortagePct: oilGasShortage,
      localPriceIdx: oilGasPriceIdx,
    },
  };

  // 3. Operational electricity supply (gas/coal lose up to 25% output under severe oilGas shortage)
  const fuelDerate = 1 - Math.min(0.25, (oilGasShortage / 100) * 0.5);
  const strikeEnergyFactor = 1 - Math.min(0.15, strikeIntensity * 0.1);
  const warEnergyFactor = 1 - Math.min(0.16, warCount * 0.06 + nation.warExhaustion * 0.0008);

  let effectiveSupplyGW = 0;
  for (const p of nation.powerPlants) {
    if (p.buildDaysLeft > 0) continue;
    let output = p.capacityGW;
    if (PLANT_BLUEPRINTS[p.type].needsFuel) {
      output *= fuelDerate;
    } else if (p.type === 'solar') {
      output *= 1 - 0.06 * seasonCos * hemiSign;
    } else if (p.type === 'wind') {
      output *= 1 + 0.04 * seasonCos * hemiSign;
    } else if (p.type === 'hydro') {
      output *= 1 - (nation.droughtSeverity ?? 0) * 0.16;
    }
    if (nation.gridShock && (p.type === 'solar' || p.type === 'wind')) {
      output *= 0.78;
    }
    effectiveSupplyGW += output;
  }

  if ((nation.intelGridSabotageDays ?? 0) > 0) {
    effectiveSupplyGW *= 0.84;
  }

  const energySupplyGW = round2(
    Math.max(
      0,
      effectiveSupplyGW * strikeEnergyFactor * warEnergyFactor +
        (treatyMods?.energyBonusGW ?? 0)
    )
  );
  const energyReserveRatio = round2(energyDemandGW > 0 ? energySupplyGW / energyDemandGW : 1.2);
  const deficitPct = Math.max(0, (energyDemandGW - energySupplyGW) / Math.max(0.1, energyDemandGW));
  const surplusPct = Math.max(0, (energySupplyGW - energyDemandGW) / Math.max(0.1, energyDemandGW));

  let rawElecPrice =
    100 +
    (deficitPct > 0 ? deficitPct * 280 : -Math.min(18, surplusPct * 24)) +
    (nation.taxes.energyExcise - 15) * 0.42 +
    fossilShare * ((oilGasPriceIdx - 100) * 0.35);

  if ((nation.intelGridSabotageDays ?? 0) > 0) {
    rawElecPrice += 12;
  }

  if (rawElecPrice > 105) {
    if (nation.activeLawIds.includes('energy_price_cap')) {
      rawElecPrice = 105 + (rawElecPrice - 105) * 0.65;
    }
    if (nation.activeLawIds.includes('nationalize_grid')) {
      rawElecPrice = 105 + (rawElecPrice - 105) * 0.8;
    }
  }
  const electricityPriceIdx = round2(clamp(rawElecPrice, 65, 420));

  resources.energy = {
    production: energySupplyGW,
    demand: energyDemandGW,
    netExport: round2(energySupplyGW - energyDemandGW),
    shortagePct: round2(clamp(deficitPct * 100, 0, 100)),
    localPriceIdx: electricityPriceIdx,
  };

  // 4. Remaining 6 supply chain resources in topological dependency order
  const hasChipsAct = nation.activeLawIds.includes('semiconductor_chips_act');
  const hasAgroLaw = nation.activeLawIds.includes('agro_protection');
  const hasDefenseLaw = nation.activeLawIds.includes('defense_modernization');
  const hasDeregulation = nation.activeLawIds.includes('deregulation_market');

  for (const resId of TOPOLOGICAL_NON_ENERGY_RESOURCES) {
    const meta = RESOURCE_META[resId];
    let demandWeight = 1.0;
    if (resId === 'minerals') {
      demandWeight = 0.92 + (nation.resourceEndowment.manufacturing ?? 1) * 0.14;
    } else if (resId === 'agriculture') {
      const popRatio = nation.populationM / Math.max(10, nation.gdpB * 0.08 + nation.populationM);
      demandWeight = 0.85 + popRatio * 0.45;
    } else if (resId === 'tech') {
      demandWeight = 0.9 + nation.budget.researchGreen * 0.04;
    } else if (resId === 'services') {
      demandWeight = 1.05;
    } else if (resId === 'defense') {
      demandWeight = 0.65 + nation.budget.defense * 0.13 + (warCount > 0 ? 0.55 : 0);
    }

    const sectorDemand = round2(baseScale * demandWeight);

    // Upstream input cascade (energy / minerals / manufacturing / tech shortages propagate here!)
    let inputFactor = 1.0;
    for (const [inpKey, weight] of Object.entries(meta.inputs)) {
      const inpId = inpKey as ResourceId;
      const w = weight ?? 0;
      const inpBal = resources[inpId];
      if (!inpBal) continue;
      const inpShortage = inpBal.shortagePct / 100;
      const inpPriceDrag = Math.max(0, (inpBal.localPriceIdx - 115) / 300);
      inputFactor -= w * (inpShortage * 0.95 + inpPriceDrag * 0.3);
    }
    inputFactor = clamp(inputFactor, 0.35, 1.05);

    const infraBonus = (nation.infrastructureQuality - 55) * 0.0018;
    const eduBonus =
      resId === 'tech' || resId === 'services'
        ? (nation.educationQuality - 55) * 0.0028
        : 0;
    const corpTaxMod =
      resId === 'manufacturing' || resId === 'tech' || resId === 'services'
        ? (24 - nation.taxes.corporateTax) * 0.0035
        : 0;

    let lawBonus = 0;
    if (resId === 'tech' && hasChipsAct) lawBonus += 0.15;
    if (resId === 'tech' && researchDone(nation, 'chip_line')) lawBonus += 0.06;
    if (resId === 'agriculture' && hasAgroLaw) lawBonus += 0.12;
    if (resId === 'defense' && hasDefenseLaw) lawBonus += 0.18;
    if ((resId === 'services' || resId === 'manufacturing') && hasDeregulation) lawBonus += 0.06;

    const sectorWarMod =
      resId === 'defense' && warCount > 0 ? 1.15 : 1 - warProdPenalty;
    const cropFactor =
      resId === 'agriculture' ? clamp(nation.cropYield ?? 1, 0.5, 1.15) : 1;
    const cyberSabotageFactor =
      (nation.intelCyberSabotageDays ?? 0) > 0 &&
      (resId === 'manufacturing' || resId === 'tech')
        ? 0.94
        : 1;

    const endowment = nation.resourceEndowment[resId] ?? 0.85;
    const sectorProd = round2(
      Math.max(
        0.1,
        baseScale *
          endowment *
          inputFactor *
          (1 - strikeProdPenalty) *
          sectorWarMod *
          cropFactor *
          cyberSabotageFactor *
          clamp(1 + infraBonus + eduBonus + corpTaxMod + lawBonus, 0.65, 1.45)
      )
    );

    const netExp = round2(sectorProd - sectorDemand);
    let shortagePct = 0;
    if (netExp < 0) {
      const gap = -netExp;
      const importCov = clamp(
        0.9 +
          nation.tradePartners.length * 0.025 +
          (treatyMods?.tradeBonus ?? 0) * 0.25 -
          sanctionTrade * 0.16 -
          warCount * 0.15 -
          nation.taxes.tariffs * 0.0045 -
          Math.max(0, (market.prices[resId] - 110) * 0.003),
        0.18,
        0.99
      );
      shortagePct = round2(clamp(((gap * (1 - importCov)) / Math.max(0.1, sectorDemand)) * 100, 0, 100));
    }

    const localPriceIdx = round2(
      clamp(
        market.prices[resId] *
          (1 + (shortagePct / 100) * 1.45 + (netExp < 0 ? nation.taxes.tariffs * 0.005 : 0)),
        65,
        350
      )
    );

    resources[resId] = {
      production: sectorProd,
      demand: sectorDemand,
      netExport: netExp,
      shortagePct,
      localPriceIdx,
    };
  }

  // 5. Trade balance (monthly, billions USD)
  const monthlyGdpB = nation.gdpB / 12;
  let weightedNetRatio = 0;
  for (const resId of Object.keys(TRADE_VALUE_WEIGHT) as ResourceId[]) {
    const bal = resources[resId];
    const normDenom = resId === 'energy' ? Math.max(1, energyDemandGW) : baseScale;
    const normNet = bal.netExport / normDenom;
    weightedNetRatio += normNet * (market.prices[resId] / 100) * TRADE_VALUE_WEIGHT[resId];
  }
  const partnerBoost =
    1 + Math.min(0.22, nation.tradePartners.length * 0.025) + (treatyMods?.tradeBonus ?? 0);
  const sanctionPenalty = Math.max(0.4, 1 - sanctionTrade * 0.14);
  const tariffExportDrag = Math.max(0.78, 1 - Math.max(0, nation.taxes.tariffs - 12) * 0.006);
  const tradeMultiplier = weightedNetRatio >= 0 ? partnerBoost * sanctionPenalty * tariffExportDrag : 1 / sanctionPenalty;
  const tradeBalanceMonthlyB = round2(
    clamp(monthlyGdpB * weightedNetRatio * 0.032 * tradeMultiplier, -monthlyGdpB * 0.18, monthlyGdpB * 0.18)
  );

  // 6. CO2 Emissions (Mt/year)
  const nonPowerCo2 = nation.gdpB * 0.032 + nation.populationM * 1.05;
  const greenResearchFactor = clamp(1 - nation.budget.researchGreen * 0.015, 0.78, 1.0);
  const co2LawFactor = clamp(1 + lawEffects.co2Mod, 0.55, 1.2);
  const co2EmissionsMt = round2(
    Math.max(0.5, (plantCo2Mt + nonPowerCo2) * greenResearchFactor * co2LawFactor)
  );

  // 7. Fiscal Accounts (Revenue, Expense, Sovereign Spread, Interest, Balance)
  const taxShareOfGdp =
    lafferRate(nation.taxes.incomeTax, LAFFER_PEAKS.incomeTax ?? 40) * 0.0042 +
    lafferRate(nation.taxes.corporateTax, LAFFER_PEAKS.corporateTax ?? 32) * 0.0028 +
    lafferRate(nation.taxes.vatTax, LAFFER_PEAKS.vatTax ?? 24) * 0.0052 +
    nation.taxes.energyExcise * 0.0012 +
    lafferRate(nation.taxes.tariffs, LAFFER_PEAKS.tariffs ?? 22) * 0.001 +
    lafferRate(nation.taxes.wealthTax, LAFFER_PEAKS.wealthTax ?? 8) * 0.0022 +
    0.068; // Social contributions & non-tax public fees

  const complianceFactor = 0.88 + (nation.stabilityPct / 100) * 0.16;
  const antiEvasionBonus = nation.activeLawIds.includes('anti_corruption_digital') ? 1.045 : 1.0;
  const cabRevenueMult = cab ? clamp(cab.revenueMult, 0.9, 1.12) : 1.0;
  const strikeRevFactor = 1 - Math.min(0.12, strikeIntensity * 0.07);
  const monthlyRevenueB = round2(
    Math.max(
      0.01,
      monthlyGdpB * taxShareOfGdp * complianceFactor * antiEvasionBonus * cabRevenueMult * strikeRevFactor
    )
  );

  const budgetSumPct =
    nation.budget.healthcare +
    nation.budget.education +
    nation.budget.infrastructure +
    nation.budget.defense +
    nation.budget.welfare +
    nation.budget.researchGreen +
    nation.budget.security;
  const warExpenseB = warCount * monthlyGdpB * 0.035;
  const monthlyExpenseB = round2(
    monthlyGdpB * ((budgetSumPct + 8.95) / 100) + plantMaintMonthlyB + warExpenseB
  );

  // Sovereign spread over benchmark (bps) — prices debt, primary deficit, cash overdraft & risk
  const primaryDeficitPctGdp =
    monthlyGdpB > 0 ? ((monthlyExpenseB - monthlyRevenueB) / monthlyGdpB) * 100 : 0;
  const overdraftStressBps =
    nation.treasuryB < 0 ? Math.min(180, -nation.treasuryB * 1.25) : 0;
  let spreadBps =
    34 +
    Math.max(0, nation.debtToGdpPct - 55) * 1.18 +
    Math.max(0, nation.debtToGdpPct - 120) * 1.28 +
    Math.max(0, primaryDeficitPctGdp - 0.5) * 14 +
    overdraftStressBps +
    Math.max(0, 68 - nation.stabilityPct) * 1.65 +
    Math.max(0, nation.unrestPct - 25) * 1.2 +
    warCount * 90 +
    sanctionFinance * 32 +
    deficitPct * 180 -
    clamp(nation.gdpGrowthPct, -2, 4) * 9;

  if (nation.activeLawIds.includes('austerity_debt_brake')) spreadBps -= 35;
  if (nation.activeLawIds.includes('eu_fiscal_union')) spreadBps -= 30;
  if (nation.alliances.includes('UE')) spreadBps -= 22;
  if (nation.alliances.includes('G7')) spreadBps -= 12;
  if (cab) spreadBps += cab.spreadDeltaBps;
  if (treatyMods && treatyMods.spreadReductionBps > 0) {
    spreadBps -= treatyMods.spreadReductionBps;
  }
  spreadBps = round2(clamp(spreadBps, 15, 1200));

  const effectiveYield = clamp((2.5 + nation.inflationPct * 0.25 + spreadBps / 100) / 100, 0.014, 0.16);
  const debtStockB = nation.gdpB * (nation.debtToGdpPct / 100);
  const monthlyInterestB = round2((debtStockB * effectiveYield * 0.88) / 12);
  const monthlyBalanceB = round2(monthlyRevenueB - monthlyExpenseB - monthlyInterestB);

  return {
    ...nation,
    energyDemandGW,
    energySupplyGW,
    energyReserveRatio,
    electricityPriceIdx,
    co2EmissionsMt,
    resources,
    tradeBalanceMonthlyB,
    monthlyRevenueB,
    monthlyExpenseB,
    monthlyInterestB,
    monthlyBalanceB,
    spreadBps,
  };
}

export function buildPowerPlant(
  state: WorldState,
  nationIso: string,
  type: PlantType
): { state: WorldState; ok: boolean; message: string } {
  const nation = state.nations[nationIso];
  const bp = PLANT_BLUEPRINTS[type];
  if (!nation || !bp) {
    return { state, ok: false, message: 'Nazione o tipologia di centrale non valida.' };
  }

  const isPlayer = nationIso === state.playerNationIso;
  if (isPlayer && state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message:
        'Sei all’opposizione: solo il Governo in carica può autorizzare la costruzione di centrali.',
    };
  }

  // Italian nuclear referendum restriction (authentic Geoplanetical mechanic)
  if (
    type === 'nuclear' &&
    nation.isoNum === '380' &&
    !nation.activeLawIds.includes('nuclear_revival')
  ) {
    return {
      state,
      ok: false,
      message:
        'In Italia il nucleare è vietato: il Parlamento deve prima approvare la legge "Piano Nucleare di Nuova Generazione (SMR)".',
    };
  }

  // Treasury check: allow modest deficit borrowing while treasuryB > -30B
  if (nation.treasuryB <= -30) {
    return {
      state,
      ok: false,
      message: `Fondi insufficienti (${formatBillions(nation.treasuryB)}): hai raggiunto il limite di indebitamento straordinario (-$30B). Risanare il bilancio prima di avviare nuovi cantieri.`,
    };
  }

  const nextTreasury = round2(nation.treasuryB - bp.costB);
  let nextDebtToGdp = nation.debtToGdpPct;
  if (nextTreasury < 0) {
    const borrowedB = Math.min(bp.costB, -nextTreasury);
    nextDebtToGdp = round2(
      clamp(nation.debtToGdpPct + (borrowedB / Math.max(1, nation.gdpB)) * 100, 0, 320)
    );
  }

  const idx = nation.powerPlants.length;
  const coords = deterministicPlantCoords(nation.lat, nation.lon, idx);
  const plant: PowerPlant = {
    id: `plant_${nation.isoNum}_${type}_${state.day}_${idx}`,
    name: `${bp.name} #${idx + 1}`,
    type,
    capacityGW: bp.capacityGW,
    lat: coords.lat,
    lon: coords.lon,
    buildDaysLeft: bp.buildDays,
    totalBuildDays: bp.buildDays,
    costB: bp.costB,
    maintenanceMonthlyB: bp.maintenanceMonthlyB,
    co2PerGW: bp.co2PerGW,
  };

  // Immediate public opinion reaction by plant type
  const groupDelta: Partial<Record<SocialGroupState['id'], number>> =
    type === 'solar' || type === 'wind' || type === 'hydro'
      ? { greens: 2, youth: 1 }
      : type === 'coal'
        ? { greens: -5, youth: -2 }
        : type === 'nuclear'
          ? { business: 2, greens: -3 }
          : { business: 1, greens: -1 };

  const updatedGroups = nation.socialGroups.map((g) => ({
    ...g,
    approval: round2(clamp(g.approval + (groupDelta[g.id] ?? 0), 0, 100)),
  }));

  const rawUpdated: Nation = {
    ...nation,
    treasuryB: nextTreasury,
    debtToGdpPct: nextDebtToGdp,
    powerPlants: [...nation.powerPlants, plant],
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };

  const recalculated = recalculateNationEconomy(
    rawUpdated,
    state.market,
    state.day,
    computeTreatyModifiers(state, nationIso)
  );

  const nextNews = isPlayer
    ? prependNews(state.news, {
        day: state.day,
        category: 'energy',
        severity: 'info',
        title: `Avviato cantiere energetico: ${plant.name}`,
        body: `Investimento di ${formatBillions(bp.costB)} per +${bp.capacityGW} GW di nuova capacità. Entrata in esercizio prevista tra ${bp.buildDays} giorni.${nextTreasury < 0 ? ' Finanziato in parte tramite titoli di Stato.' : ''}`,
        nationIso,
      })
    : state.news;

  const updatedState = isPlayer
    ? evaluateMandateProgress(
        {
          ...state,
          nations: { ...state.nations, [nationIso]: recalculated },
          news: nextNews,
        },
        false
      )
    : {
        ...state,
        nations: { ...state.nations, [nationIso]: recalculated },
        news: nextNews,
      };

  return {
    state: updatedState,
    ok: true,
    message: `Cantiere avviato: ${plant.name} (+${bp.capacityGW} GW, pronta in ${bp.buildDays} giorni).`,
  };
}

export function decommissionPowerPlant(
  state: WorldState,
  nationIso: string,
  plantId: string
): WorldState {
  const nation = state.nations[nationIso];
  if (!nation) return state;

  const isPlayer = nationIso === state.playerNationIso;
  if (isPlayer && state.playerRole !== 'government') {
    return state;
  }

  const target = nation.powerPlants.find((p) => p.id === plantId);
  if (!target) return state;

  const refundB = target.buildDaysLeft > 0 ? round2(target.costB * 0.4) : 0;
  const remainingPlants = nation.powerPlants.filter((p) => p.id !== plantId);

  const updatedGroups =
    target.type === 'coal'
      ? nation.socialGroups.map((g) => ({
          ...g,
          approval: round2(
            clamp(g.approval + (g.id === 'greens' ? 3 : g.id === 'youth' ? 1 : 0), 0, 100)
          ),
        }))
      : nation.socialGroups;

  const rawUpdated: Nation = {
    ...nation,
    treasuryB: round2(nation.treasuryB + refundB),
    powerPlants: remainingPlants,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };

  const recalculated = recalculateNationEconomy(
    rawUpdated,
    state.market,
    state.day,
    computeTreatyModifiers(state, nationIso)
  );
  const nextNews = isPlayer
    ? prependNews(state.news, {
        day: state.day,
        category: 'energy',
        severity: 'info',
        title: `Impianto dismesso: ${target.name}`,
        body:
          refundB > 0
            ? `Cantiere annullato con recupero di ${formatBillions(refundB)} in cassa.`
            : `Rimossi ${target.capacityGW} GW dalla rete elettrica nazionale.`,
        nationIso,
      })
    : state.news;

  return {
    ...state,
    nations: { ...state.nations, [nationIso]: recalculated },
    news: nextNews,
  };
}

export function updateTaxes(
  state: WorldState,
  nationIso: string,
  patch: Partial<TaxPolicy>
): WorldState {
  const nation = state.nations[nationIso];
  if (!nation) return state;

  if (nationIso === state.playerNationIso && state.playerRole !== 'government') {
    return state;
  }

  const nextTaxes: TaxPolicy = {
    incomeTax: round2(clamp(patch.incomeTax ?? nation.taxes.incomeTax, 10, 55)),
    corporateTax: round2(clamp(patch.corporateTax ?? nation.taxes.corporateTax, 8, 45)),
    vatTax: round2(clamp(patch.vatTax ?? nation.taxes.vatTax, 5, 30)),
    energyExcise: round2(clamp(patch.energyExcise ?? nation.taxes.energyExcise, 0, 45)),
    tariffs: round2(clamp(patch.tariffs ?? nation.taxes.tariffs, 0, 40)),
    wealthTax: round2(clamp(patch.wealthTax ?? nation.taxes.wealthTax, 0, 15)),
  };

  const recalculated = recalculateNationEconomy(
    { ...nation, taxes: nextTaxes },
    state.market,
    state.day,
    computeTreatyModifiers(state, nationIso)
  );

  const nextState = {
    ...state,
    nations: { ...state.nations, [nationIso]: recalculated },
  };
  return nationIso === state.playerNationIso
    ? evaluateMandateProgress(nextState, false)
    : nextState;
}

export function updateBudget(
  state: WorldState,
  nationIso: string,
  patch: Partial<BudgetPolicy>
): WorldState {
  const nation = state.nations[nationIso];
  if (!nation) return state;

  if (nationIso === state.playerNationIso && state.playerRole !== 'government') {
    return state;
  }

  const nextBudget: BudgetPolicy = {
    healthcare: round2(clamp(patch.healthcare ?? nation.budget.healthcare, 1, 14)),
    education: round2(clamp(patch.education ?? nation.budget.education, 1, 10)),
    infrastructure: round2(clamp(patch.infrastructure ?? nation.budget.infrastructure, 0.5, 10)),
    defense: round2(clamp(patch.defense ?? nation.budget.defense, 0.5, 12)),
    welfare: round2(clamp(patch.welfare ?? nation.budget.welfare, 2, 20)),
    researchGreen: round2(clamp(patch.researchGreen ?? nation.budget.researchGreen, 0.5, 8)),
    security: round2(clamp(patch.security ?? nation.budget.security, 0.5, 6)),
  };

  const recalculated = recalculateNationEconomy(
    { ...nation, budget: nextBudget },
    state.market,
    state.day,
    computeTreatyModifiers(state, nationIso)
  );

  const nextState = {
    ...state,
    nations: { ...state.nations, [nationIso]: recalculated },
  };
  return nationIso === state.playerNationIso
    ? evaluateMandateProgress(nextState, false)
    : nextState;
}

export function resolveCrisisChoice(state: WorldState, choiceId: string): WorldState {
  if (!state.pendingEvent) return state;
  const choice = state.pendingEvent.choices.find((c) => c.id === choiceId);
  if (!choice) return state;

  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { ...state, pendingEvent: null, paused: false };
  }

  const treasuryDelta = choice.treasuryDeltaB ?? 0;
  const nextTreasury = round2(nation.treasuryB + treasuryDelta);
  let nextDebtToGdp = nation.debtToGdpPct;
  if (treasuryDelta < 0 && nextTreasury < 0) {
    const borrowedB = Math.min(-treasuryDelta, -nextTreasury);
    nextDebtToGdp = round2(
      clamp(nation.debtToGdpPct + (borrowedB / Math.max(1, nation.gdpB)) * 100, 0, 320)
    );
  }
  if (choice.debtToGdpDelta) {
    nextDebtToGdp = round2(clamp(nextDebtToGdp + choice.debtToGdpDelta, 0, 320));
  }

  const broadApprovalShift = (choice.approvalDelta ?? 0) * 0.7;
  const updatedGroups = nation.socialGroups.map((g) => {
    const specificDelta = choice.groupDeltas?.[g.id] ?? 0;
    return {
      ...g,
      approval: round2(clamp(g.approval + broadApprovalShift + specificDelta, 0, 100)),
    };
  });

  // Optional player party poll shift (key for Opposition & Parliamentary dilemmas)
  let updatedParties = nation.parties;
  if (choice.playerPartySupportDelta && nation.parties.length > 1) {
    const delta = choice.playerPartySupportDelta;
    const adjusted = nation.parties.map((p) => {
      if (p.isPlayerParty) {
        return { ...p, supportPct: clamp(p.supportPct + delta, 3, 64) };
      }
      if (delta > 0 && p.inCoalition !== (state.playerRole === 'government')) {
        return { ...p, supportPct: clamp(p.supportPct - delta * 0.45, 3, 60) };
      }
      if (delta < 0 && p.inCoalition !== (state.playerRole === 'government')) {
        return { ...p, supportPct: clamp(p.supportPct - delta * 0.35, 3, 60) };
      }
      return p;
    });
    const sum = adjusted.reduce((acc, p) => acc + p.supportPct, 0);
    if (sum > 0) {
      updatedParties = adjusted.map((p) => ({
        ...p,
        supportPct: round2((p.supportPct / sum) * 100),
      }));
    }
  }

  // Optional global diplomatic relations ripple with trade/alliance partners
  let updatedRelations = nation.relations;
  if (choice.globalRelationsDelta) {
    const relShift = choice.globalRelationsDelta;
    updatedRelations = { ...nation.relations };
    for (const partnerIso of Object.keys(updatedRelations)) {
      if (nation.tradePartners.includes(partnerIso) || nation.energyPartners.includes(partnerIso)) {
        updatedRelations[partnerIso] = Math.round(
          clamp(updatedRelations[partnerIso] + relShift, -100, 100)
        );
      }
    }
  }

  let nextPlants = nation.powerPlants;
  if (choice.energyBoostGW && choice.energyBoostGW > 0) {
    const coords = deterministicPlantCoords(nation.lat, nation.lon, nation.powerPlants.length);
    const emergencyUnit: PowerPlant = {
      id: `plant_emg_${nation.isoNum}_${state.day}_${nation.powerPlants.length}`,
      name: `Capacità d’Emergenza Rete (${choice.energyBoostGW} GW)`,
      type: 'gas',
      capacityGW: choice.energyBoostGW,
      lat: coords.lat,
      lon: coords.lon,
      buildDaysLeft: 0,
      totalBuildDays: 0,
      costB: 0,
      maintenanceMonthlyB: 0.14,
      co2PerGW: 2.2,
    };
    nextPlants = [...nation.powerPlants, emergencyUnit];
  }

  const rawUpdated: Nation = {
    ...nation,
    treasuryB: nextTreasury,
    debtToGdpPct: nextDebtToGdp,
    gdpGrowthPct: choice.gdpGrowthDelta
      ? round2(clamp(nation.gdpGrowthPct + choice.gdpGrowthDelta, -9.5, 11.0))
      : nation.gdpGrowthPct,
    politicalCapital: round2(
      clamp(nation.politicalCapital + (choice.politicalCapitalDelta ?? 0), 0, 100)
    ),
    stabilityPct: round2(clamp(nation.stabilityPct + (choice.stabilityDelta ?? 0), 0, 100)),
    inflationPct: round2(clamp(nation.inflationPct + (choice.inflationDelta ?? 0), -1.5, 35)),
    unrestPct: round2(clamp(nation.unrestPct + (choice.unrestDelta ?? 0), 0, 100)),
    powerPlants: nextPlants,
    parties: updatedParties,
    relations: updatedRelations,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };

  const stormStarting = (choice.solarStormDays ?? 0) > 0;
  const recalculated = recalculateNationEconomy(
    stormStarting ? { ...rawUpdated, gridShock: true } : rawUpdated,
    state.market,
    state.day,
    computeTreatyModifiers(state, nation.isoNum)
  );

  // Apply optional career & campaign effects
  let nextCareer = state.career;
  if (nextCareer && (choice.campaignFundsDeltaM || choice.credibilityDelta)) {
    nextCareer = {
      ...nextCareer,
      campaignFundsM: round2(
        Math.max(0, nextCareer.campaignFundsM + (choice.campaignFundsDeltaM ?? 0))
      ),
      credibility: round2(
        clamp(nextCareer.credibility + (choice.credibilityDelta ?? 0), 0, 100)
      ),
    };
  }

  let nextCampaign = state.campaign;
  if (nextCampaign && choice.campaignMomentumDelta) {
    nextCampaign = {
      ...nextCampaign,
      momentum: round2(
        clamp(nextCampaign.momentum + choice.campaignMomentumDelta, -20, 30)
      ),
    };
  }

  const rolePrefix =
    state.pendingEvent.role === 'opposition' || state.playerRole === 'opposition'
      ? 'Mossa dell’Opposizione'
      : 'Decisione di Governo';

  const nextNews = prependNews(state.news, {
    day: state.day,
    category: state.pendingEvent.category === 'social' ? 'crisis' : state.pendingEvent.category,
    severity: 'info',
    title: `${rolePrefix}: ${choice.label}`,
    body: `Risposta a "${state.pendingEvent.title}". Effetti: ${choice.effectsPreview}.`,
    nationIso: nation.isoNum,
  });

  const templateKey = state.pendingEvent.templateId;
  const nextRecentIds = templateKey
    ? [...(state.recentEventIds ?? []).filter((id) => id !== templateKey), templateKey].slice(-12)
    : state.recentEventIds ?? [];

  return evaluateMandateProgress(
    {
      ...state,
      pendingEvent: null,
      lastEventDay: state.day,
      recentEventIds: nextRecentIds,
      paused: false,
      solarStormDays: choice.solarStormDays ?? state.solarStormDays ?? 0,
      career: nextCareer,
      campaign: nextCampaign,
      nations: { ...state.nations, [nation.isoNum]: recalculated },
      news: nextNews,
    },
    false
  );
}

export function buildCausalLog(nation: Nation, state: WorldState): CausalInsight[] {
  const insights: CausalInsight[] = [];

  // 1. Energy insight
  if (nation.energyReserveRatio < 0.98) {
    const deficitPct = Math.round((1 - nation.energyReserveRatio) * 100);
    insights.push({
      id: `causal_energy_${state.day}`,
      category: 'energy',
      headline: `Deficit elettrico del ${deficitPct}% (prezzo indice ${Math.round(nation.electricityPriceIdx)})`,
      detail: `La domanda (${nation.energyDemandGW.toFixed(1)} GW) supera la fornitura (${nation.energySupplyGW.toFixed(1)} GW): l’elettricità cara frena manifattura e tech, spinge l’inflazione e aumenta le proteste.`,
      impact: 'negative',
    });
  } else if (nation.energyReserveRatio >= 1.08) {
    insights.push({
      id: `causal_energy_${state.day}`,
      category: 'energy',
      headline: `Rete elettrica in surplus (+${Math.round((nation.energyReserveRatio - 1) * 100)}%)`,
      detail: `Energia abbondante (${nation.energySupplyGW.toFixed(1)} GW vs ${nation.energyDemandGW.toFixed(1)} GW) mantiene le bollette basse (indice ${Math.round(nation.electricityPriceIdx)}) e sostiene l’industria.`,
      impact: 'positive',
    });
  } else {
    insights.push({
      id: `causal_energy_${state.day}`,
      category: 'energy',
      headline: `Equilibrio energetico sottile (${Math.round(nation.energyReserveRatio * 100)}%)`,
      detail: `La capacità copre appena i picchi stagionali (${nation.energySupplyGW.toFixed(1)} / ${nation.energyDemandGW.toFixed(1)} GW). Nuove centrali eviterebbero rincari improvvisi.`,
      impact: 'neutral',
    });
  }

  // 2. GDP Growth insight
  if (nation.gdpGrowthPct >= 2.0) {
    insights.push({
      id: `causal_gdp_${state.day}`,
      category: 'economy',
      headline: `PIL in espansione (+${nation.gdpGrowthPct.toFixed(2)}%/anno)`,
      detail: `Investimenti pubblici, filiere produttive attive e ${nation.tradePartners.length} partner commerciali sostengono occupazione e gettito fiscale.`,
      impact: 'positive',
    });
  } else if (nation.gdpGrowthPct < 0.4) {
    insights.push({
      id: `causal_gdp_${state.day}`,
      category: 'economy',
      headline: `Economia in frenata (${nation.gdpGrowthPct.toFixed(2)}%/anno)`,
      detail: `La combinazione tra costi energetici (indice ${Math.round(nation.electricityPriceIdx)}), spread (${Math.round(nation.spreadBps)} bps) e pressione fiscale rallenta gli investimenti delle imprese.`,
      impact: 'negative',
    });
  } else {
    insights.push({
      id: `causal_gdp_${state.day}`,
      category: 'economy',
      headline: `Crescita moderata del PIL (+${nation.gdpGrowthPct.toFixed(2)}%/anno)`,
      detail: `Disoccupazione al ${nation.unemploymentPct.toFixed(1)}% e bilancia commerciale mensile di ${formatBillions(nation.tradeBalanceMonthlyB)}.`,
      impact: 'neutral',
    });
  }

  // 3. Fiscal & Spread insight
  if (nation.spreadBps > 200 || nation.monthlyBalanceB < -nation.gdpB * 0.004) {
    insights.push({
      id: `causal_spread_${state.day}`,
      category: 'economy',
      headline: `Pressione sui conti: Spread a ${Math.round(nation.spreadBps)} bps`,
      detail: `Debito al ${nation.debtToGdpPct.toFixed(1)}% del PIL e interessi di ${formatBillions(nation.monthlyInterestB)}/mese pesano sul saldo mensile (${formatBillions(nation.monthlyBalanceB)}).`,
      impact: 'negative',
    });
  } else {
    insights.push({
      id: `causal_spread_${state.day}`,
      category: 'economy',
      headline: `Mercati fiduciosi: Spread contenuto (${Math.round(nation.spreadBps)} bps)`,
      detail: `Il costo del debito resta gestibile (${formatBillions(nation.monthlyInterestB)}/mese) con saldo mensile di ${formatBillions(nation.monthlyBalanceB)}.`,
      impact: 'positive',
    });
  }

  // 4. Inflation insight
  if (nation.inflationPct > 4.2) {
    insights.push({
      id: `causal_infl_${state.day}`,
      category: 'economy',
      headline: `Inflazione elevata al ${nation.inflationPct.toFixed(1)}%`,
      detail: `I rincari su energia, IVA (${nation.taxes.vatTax}%) e filiera alimentare erodono il potere d’acquisto di famiglie e pensionati.`,
      impact: 'negative',
    });
  } else {
    insights.push({
      id: `causal_infl_${state.day}`,
      category: 'economy',
      headline: `Prezzi sotto controllo (inflazione ${nation.inflationPct.toFixed(1)}%)`,
      detail: `La stabilità dei prezzi protegge il reddito disponibile del ceto medio e contiene le tensioni salariali.`,
      impact: 'positive',
    });
  }

  // 5. Social & Approval insight
  const weakestGroup = [...nation.socialGroups].sort((a, b) => a.approval - b.approval)[0];
  const strongestGroup = [...nation.socialGroups].sort((a, b) => b.approval - a.approval)[0];
  if (nation.unrestPct > 40 || nation.activeStrikes.length > 0) {
    insights.push({
      id: `causal_social_${state.day}`,
      category: 'social',
      headline: `Tensioni sociali al ${Math.round(nation.unrestPct)}% (${nation.activeStrikes.length} scioperi attivi)`,
      detail: `Malcontento concentrato tra ${weakestGroup?.name ?? 'lavoratori'} (${Math.round(weakestGroup?.approval ?? 40)}%). Consenso medio al ${nation.approvalPct.toFixed(1)}%.`,
      impact: 'negative',
    });
  } else {
    insights.push({
      id: `causal_social_${state.day}`,
      category: 'social',
      headline: `Clima sociale stabile (consenso ${nation.approvalPct.toFixed(1)}%)`,
      detail: `Forte sostegno da ${strongestGroup?.name ?? 'cittadini'} (${Math.round(strongestGroup?.approval ?? 60)}%), mentre ${weakestGroup?.name ?? 'alcune categorie'} restano da monitorare (${Math.round(weakestGroup?.approval ?? 45)}%).`,
      impact: nation.approvalPct >= 52 ? 'positive' : 'neutral',
    });
  }

  // 6. Cabinet & Geopolitical insights
  if (nation.politicians && nation.politicians.length > 0) {
    const cab = computeCabinetModifiers(nation);
    if (cab.activeScandals > 0) {
      insights.push({
        id: `causal_cab_scandal_${state.day}`,
        category: 'politics',
        headline: `Scandalo nel Consiglio dei Ministri (${cab.activeScandals} caso attivo)`,
        detail: `Le polemiche su un membro del Governo erodono consenso e stabilità: intervieni dalla scheda Governo per chiudere la crisi.`,
        impact: 'negative',
      });
    } else if (cab.filledMinistries < cab.totalMinistries) {
      const vac = cab.totalMinistries - cab.filledMinistries;
      insights.push({
        id: `causal_cab_vacant_${state.day}`,
        category: 'politics',
        headline: `${vac} ${vac === 1 ? 'ministero vacante' : 'ministeri vacanti'} nel Governo`,
        detail: `I dicasteri scoperti riducono l’efficacia amministrativa e rallentano l’azione dell’Esecutivo.`,
        impact: 'negative',
      });
    } else if (cab.avgCompetence >= 78) {
      insights.push({
        id: `causal_cab_strong_${state.day}`,
        category: 'politics',
        headline: `Esecutivo ad alta competenza (${Math.round(cab.avgCompetence)}/100)`,
        detail: `La squadra di governo contribuisce con ${cab.gdpGrowthDelta >= 0 ? '+' : ''}${cab.gdpGrowthDelta.toFixed(2)}% crescita PIL e ${cab.spreadDeltaBps <= 0 ? '' : '+'}${Math.round(cab.spreadDeltaBps)} bps sullo spread.`,
        impact: 'positive',
      });
    }
  }

  if (nation.atWarWith.length > 0) {
    insights.push({
      id: `causal_war_${state.day}`,
      category: 'diplomacy',
      headline: `Economia di guerra attiva (${nation.atWarWith.length} fronti)`,
      detail: `Spese militari straordinarie, sanzioni e logoramento bellico (${Math.round(nation.warExhaustion)}%) penalizzano crescita e stabilità.`,
      impact: 'negative',
    });
  } else if (state.euFederated && nation.alliances.includes('UE')) {
    insights.push({
      id: `causal_eu_${state.day}`,
      category: 'diplomacy',
      headline: `Dividendo degli Stati Uniti d’Europa`,
      detail: `L’integrazione federale abbatte lo spread e aggiunge slancio strutturale al PIL e agli scambi continentali.`,
      impact: 'positive',
    });
  }

  return insights.slice(0, 6);
}

function makeFactor(
  label: string,
  delta: number,
  formatted: string,
  invertGood = false
): KpiFactor {
  const isPos = delta > 0;
  const isNeg = delta < 0;
  const tone: KpiFactor['tone'] =
    !isPos && !isNeg
      ? 'neutral'
      : invertGood
        ? isPos
          ? 'negative'
          : 'positive'
        : isPos
          ? 'positive'
          : 'negative';
  return { label, delta: round2(delta), formatted, tone };
}

export function computeNationBreakdowns(
  state: WorldState,
  nationIso: string
): NationKpiBreakdowns {
  const nation = state.nations[nationIso] ?? Object.values(state.nations)[0];
  const treatyMods = computeTreatyModifiers(state, nation.isoNum);
  const lawEffects = getLawEffects(nation.activeLawIds);
  const cab =
    nation.politicians && nation.politicians.length > 0
      ? computeCabinetModifiers(nation)
      : null;
  const strikeIntensity = computeTotalStrikeIntensity(nation.activeStrikes);
  const warCount = nation.atWarWith.length;
  const sanctionTrade = nation.sanctionTrade ?? nation.sanctionedBy.length;
  const sanctionFinance = nation.sanctionFinance ?? nation.sanctionedBy.length;
  const deficitPct = Math.max(0, 1 - nation.energyReserveRatio);

  // 1. GDP Growth Breakdown
  const gdpFactors: KpiFactor[] = [];
  const gdpPerCapitaK = nation.gdpB / Math.max(0.2, nation.populationM);
  const convergenceBase = round2(0.72 + clamp(2.1 - gdpPerCapitaK / 20, 0, 2.5));
  gdpFactors.push(
    makeFactor('Base strutturale economia', convergenceBase, `+${convergenceBase.toFixed(2)}%`)
  );

  const energyGrowthImpact = round2(
    deficitPct > 0
      ? -(deficitPct * 14.5 + Math.max(0, (nation.electricityPriceIdx - 110) / 100) * 1.2)
      : nation.energyReserveRatio >= 1.07
        ? 0.18
        : -Math.max(0, nation.electricityPriceIdx - 108) * 0.011
  );
  if (Math.abs(energyGrowthImpact) >= 0.03) {
    gdpFactors.push(
      makeFactor(
        deficitPct > 0 ? 'Deficit e caro energia' : 'Sicurezza rete elettrica',
        energyGrowthImpact,
        `${energyGrowthImpact >= 0 ? '+' : ''}${energyGrowthImpact.toFixed(2)}%`
      )
    );
  }

  const avgIndustrialShortage =
    (nation.resources.manufacturing.shortagePct +
      nation.resources.tech.shortagePct +
      nation.resources.minerals.shortagePct +
      nation.resources.services.shortagePct) /
    4;
  const supplyChainDrag = round2(-avgIndustrialShortage * 0.055);
  if (Math.abs(supplyChainDrag) >= 0.03) {
    gdpFactors.push(
      makeFactor('Carenze filiere industriali', supplyChainDrag, `${supplyChainDrag.toFixed(2)}%`)
    );
  }

  const taxStimulus = round2(
    (24 - nation.taxes.corporateTax) * 0.045 + (30 - nation.taxes.incomeTax) * 0.025
  );
  if (Math.abs(taxStimulus) >= 0.03) {
    gdpFactors.push(
      makeFactor(
        taxStimulus >= 0 ? 'Fisco favorevole a imprese/redditi' : 'Pressione fiscale su imprese/redditi',
        taxStimulus,
        `${taxStimulus >= 0 ? '+' : ''}${taxStimulus.toFixed(2)}%`
      )
    );
  }

  const publicInvStimulus = round2(
    (nation.budget.infrastructure - 3.0) * 0.14 +
      (nation.budget.education - 4.5) * 0.09 +
      (nation.budget.researchGreen - 1.8) * 0.18 +
      (researchDone(nation, 'field_medicine') ? 0.12 : 0) +
      ((nation.infrastructureQuality - 55) + (nation.educationQuality - 55)) * 0.0065
  );
  if (Math.abs(publicInvStimulus) >= 0.03) {
    gdpFactors.push(
      makeFactor(
        'Infrastrutture, istruzione & ricerca',
        publicInvStimulus,
        `${publicInvStimulus >= 0 ? '+' : ''}${publicInvStimulus.toFixed(2)}%`
      )
    );
  }

  const debtSpreadDrag = round2(
    -Math.max(0, nation.debtToGdpPct - 95) * 0.0085 - Math.max(0, nation.spreadBps - 115) * 0.005
  );
  if (Math.abs(debtSpreadDrag) >= 0.03) {
    gdpFactors.push(
      makeFactor('Peso debito & spread', debtSpreadDrag, `${debtSpreadDrag.toFixed(2)}%`)
    );
  }

  const tradeGeoBoost = round2(
    Math.min(0.42, nation.tradePartners.length * 0.045) +
      (state.euFederated && nation.alliances.includes('UE') ? 0.85 : 0) +
      treatyMods.gdpGrowthBonus
  );
  if (tradeGeoBoost >= 0.03) {
    gdpFactors.push(
      makeFactor('Export, partner & trattati', tradeGeoBoost, `+${tradeGeoBoost.toFixed(2)}%`)
    );
  }

  const geoShockDrag = round2(
    -(sanctionTrade * 0.55 + warCount * 1.65 + strikeIntensity * 1.45)
  );
  if (geoShockDrag <= -0.03) {
    gdpFactors.push(
      makeFactor('Sanzioni, scioperi o conflitti', geoShockDrag, `${geoShockDrag.toFixed(2)}%`)
    );
  }

  if (Math.abs(lawEffects.gdpGrowthMod) >= 0.03) {
    gdpFactors.push(
      makeFactor(
        'Riforme e leggi attive',
        lawEffects.gdpGrowthMod,
        `${lawEffects.gdpGrowthMod >= 0 ? '+' : ''}${lawEffects.gdpGrowthMod.toFixed(2)}%`
      )
    );
  }
  if (cab && Math.abs(cab.gdpGrowthDelta) >= 0.03) {
    gdpFactors.push(
      makeFactor(
        'Efficacia Consiglio dei Ministri',
        cab.gdpGrowthDelta,
        `${cab.gdpGrowthDelta >= 0 ? '+' : ''}${cab.gdpGrowthDelta.toFixed(2)}%`
      )
    );
  }

  const targetGrowth = clamp(
    convergenceBase +
      energyGrowthImpact +
      supplyChainDrag +
      taxStimulus +
      publicInvStimulus +
      debtSpreadDrag +
      tradeGeoBoost +
      geoShockDrag +
      lawEffects.gdpGrowthMod +
      (cab ? cab.gdpGrowthDelta : 0),
    -9.5,
    11.0
  );

  // 2. Treasury & Monthly Balance Breakdown
  const treasuryFactors: KpiFactor[] = [
    makeFactor('Entrate fiscali mensili', nation.monthlyRevenueB, `+${formatBillions(nation.monthlyRevenueB)}`),
    makeFactor('Spesa pubblica & centrali', -nation.monthlyExpenseB, `-${formatBillions(nation.monthlyExpenseB)}`),
    makeFactor('Interessi sul debito', -nation.monthlyInterestB, `-${formatBillions(nation.monthlyInterestB)}`),
  ];
  const overLafferCount = (Object.entries(LAFFER_PEAKS) as Array<[keyof TaxPolicy, number]>).filter(
    ([k, peak]) => nation.taxes[k] > peak
  ).length;
  if (overLafferCount > 0) {
    treasuryFactors.push({
      label: `${overLafferCount} ${overLafferCount === 1 ? 'aliquota oltre' : 'aliquote oltre'} soglia Laffer`,
      delta: -overLafferCount,
      formatted: 'Evasione ↑',
      tone: 'negative',
    });
  }
  if (nation.treasuryB < 0) {
    treasuryFactors.push({
      label: 'Scoperto di cassa (emissione titoli)',
      delta: nation.treasuryB,
      formatted: formatBillions(nation.treasuryB),
      tone: 'negative',
    });
  }

  // 3. Sovereign Spread & Debt Breakdown
  const spreadFactors: KpiFactor[] = [];
  const monthlyGdpB = Math.max(0.1, nation.gdpB / 12);
  const primaryDeficitPctGdp = ((nation.monthlyExpenseB - nation.monthlyRevenueB) / monthlyGdpB) * 100;
  const debtBps = round2(
    Math.max(0, nation.debtToGdpPct - 55) * 1.18 + Math.max(0, nation.debtToGdpPct - 120) * 1.28
  );
  if (debtBps >= 2) {
    spreadFactors.push(
      makeFactor(`Debito/PIL (${nation.debtToGdpPct.toFixed(0)}%)`, debtBps, `+${Math.round(debtBps)} bps`, true)
    );
  }
  const primaryDefBps = round2(Math.max(0, primaryDeficitPctGdp - 0.5) * 14);
  if (primaryDefBps >= 2) {
    spreadFactors.push(
      makeFactor('Deficit primario mensile', primaryDefBps, `+${Math.round(primaryDefBps)} bps`, true)
    );
  }
  const overdraftBps = nation.treasuryB < 0 ? round2(Math.min(180, -nation.treasuryB * 1.25)) : 0;
  if (overdraftBps >= 2) {
    spreadFactors.push(
      makeFactor('Scoperto di cassa', overdraftBps, `+${Math.round(overdraftBps)} bps`, true)
    );
  }
  const socialRiskBps = round2(
    Math.max(0, 68 - nation.stabilityPct) * 1.65 + Math.max(0, nation.unrestPct - 25) * 1.2
  );
  if (socialRiskBps >= 2) {
    spreadFactors.push(
      makeFactor('Rischio stabilità / tensioni', socialRiskBps, `+${Math.round(socialRiskBps)} bps`, true)
    );
  }
  const energySpreadBps = round2(deficitPct * 180);
  if (energySpreadBps >= 2) {
    spreadFactors.push(
      makeFactor('Deficit rete elettrica', energySpreadBps, `+${Math.round(energySpreadBps)} bps`, true)
    );
  }
  const geoSpreadBps = round2(warCount * 90 + sanctionFinance * 32);
  if (geoSpreadBps >= 2) {
    spreadFactors.push(
      makeFactor('Guerra / sanzioni finanziarie', geoSpreadBps, `+${Math.round(geoSpreadBps)} bps`, true)
    );
  }
  const growthSpreadBps = round2(-clamp(nation.gdpGrowthPct, -2, 4) * 9);
  if (Math.abs(growthSpreadBps) >= 2) {
    spreadFactors.push(
      makeFactor(
        'Dinamica crescita PIL',
        growthSpreadBps,
        `${growthSpreadBps > 0 ? '+' : ''}${Math.round(growthSpreadBps)} bps`,
        true
      )
    );
  }
  const shieldBps =
    -(nation.alliances.includes('UE') ? 22 : 0) -
    (nation.alliances.includes('G7') ? 12 : 0) -
    (nation.activeLawIds.includes('austerity_debt_brake') ? 35 : 0) -
    (nation.activeLawIds.includes('eu_fiscal_union') ? 30 : 0) -
    Math.round(treatyMods.spreadReductionBps);
  if (shieldBps <= -2) {
    spreadFactors.push(
      makeFactor('Scudo alleanze, leggi & trattati', shieldBps, `${Math.round(shieldBps)} bps`, true)
    );
  }
  if (cab && Math.abs(cab.spreadDeltaBps) >= 2) {
    spreadFactors.push(
      makeFactor(
        'Credibilità Ministero Economia',
        cab.spreadDeltaBps,
        `${cab.spreadDeltaBps > 0 ? '+' : ''}${Math.round(cab.spreadDeltaBps)} bps`,
        true
      )
    );
  }

  // 4. Energy Grid Breakdown
  const { month } = getSimDateParts(state.day);
  const hemiSign = nation.lat >= 0 ? 1 : -1;
  const absLat = Math.abs(nation.lat);
  const seasonCos = Math.cos((2 * Math.PI * month) / 12);
  const winterLoad = Math.max(0, seasonCos * hemiSign) * 0.048;
  const summerCoolingLoad = absLat < 50 ? Math.max(0, -seasonCos * hemiSign) * 0.064 : 0;
  const seasonPct = Math.round((winterLoad + summerCoolingLoad - 0.008) * 100);

  let rawOpGW = 0;
  for (const p of nation.powerPlants) {
    if (p.buildDaysLeft <= 0) rawOpGW += p.capacityGW;
  }
  const energyFactors: KpiFactor[] = [
    makeFactor('Centrali operative', rawOpGW, `+${rawOpGW.toFixed(1)} GW`),
  ];
  const derateGW = round2(nation.energySupplyGW - treatyMods.energyBonusGW - rawOpGW);
  if (Math.abs(derateGW) >= 0.2) {
    energyFactors.push(
      makeFactor(
        derateGW < 0 ? 'Resa stagionale / gas / siccità' : 'Surplus resa eolica/stagionale',
        derateGW,
        `${derateGW >= 0 ? '+' : ''}${derateGW.toFixed(1)} GW`
      )
    );
  }
  if (treatyMods.energyBonusGW >= 0.1) {
    energyFactors.push(
      makeFactor('Corridoi energetici (trattati)', treatyMods.energyBonusGW, `+${treatyMods.energyBonusGW.toFixed(1)} GW`)
    );
  }
  energyFactors.push(
    makeFactor(
      seasonPct > 1
        ? `Domanda rete (picco ${winterLoad > summerCoolingLoad ? 'invernale' : 'estivo'} +${seasonPct}%)`
        : 'Domanda elettrica nazionale',
      -nation.energyDemandGW,
      `-${nation.energyDemandGW.toFixed(1)} GW`
    )
  );
  if ((nation.intelGridSabotageDays ?? 0) > 0) {
    energyFactors.push(makeFactor('Sabotaggio rete attivo', -16, '-16% resa'));
  }
  if (nation.gridShock) {
    energyFactors.push(makeFactor('Tempesta solare (rinnovabili)', -22, '-22% solare/eolico'));
  }

  // 5. Public Approval Breakdown
  const approvalFactors: KpiFactor[] = [];
  const inflImpact = round2(-Math.max(0, nation.inflationPct - 2.3) * 2.4);
  if (inflImpact <= -0.4) {
    approvalFactors.push(makeFactor(`Inflazione (${nation.inflationPct.toFixed(1)}%)`, inflImpact, `${inflImpact.toFixed(1)} pt`));
  } else {
    approvalFactors.push(makeFactor(`Prezzi stabili (${nation.inflationPct.toFixed(1)}%)`, 1.2, '+1.2 pt'));
  }

  const billImpact = round2(-Math.max(0, nation.electricityPriceIdx - 103) * 0.22);
  if (billImpact <= -0.4) {
    approvalFactors.push(makeFactor(`Bollette elettriche (idx ${Math.round(nation.electricityPriceIdx)})`, billImpact, `${billImpact.toFixed(1)} pt`));
  }

  const unempImpact = round2(-Math.max(0, nation.unemploymentPct - 6.0) * 1.4);
  if (unempImpact <= -0.4) {
    approvalFactors.push(makeFactor(`Disoccupazione (${nation.unemploymentPct.toFixed(1)}%)`, unempImpact, `${unempImpact.toFixed(1)} pt`));
  }

  const taxApproval = round2(
    -(nation.taxes.incomeTax - 28) * 0.4 - (nation.taxes.vatTax - 19) * 0.5
  );
  if (Math.abs(taxApproval) >= 0.5) {
    approvalFactors.push(
      makeFactor(
        taxApproval >= 0 ? 'Carico fiscale contenuto' : 'Pressione fiscale su famiglie',
        taxApproval,
        `${taxApproval >= 0 ? '+' : ''}${taxApproval.toFixed(1)} pt`
      )
    );
  }

  const welfareApproval = round2((nation.budget.welfare - 12) * 0.8 + (nation.healthcareQuality - 60) * 0.16);
  if (Math.abs(welfareApproval) >= 0.5) {
    approvalFactors.push(
      makeFactor(
        'Welfare & qualità sanità',
        welfareApproval,
        `${welfareApproval >= 0 ? '+' : ''}${welfareApproval.toFixed(1)} pt`
      )
    );
  }

  const growthApproval = round2(nation.gdpGrowthPct * 1.6);
  if (Math.abs(growthApproval) >= 0.5) {
    approvalFactors.push(
      makeFactor('Slancio economia (PIL)', growthApproval, `${growthApproval >= 0 ? '+' : ''}${growthApproval.toFixed(1)} pt`)
    );
  }

  if (cab && Math.abs(cab.approvalDelta * 0.45) >= 0.4) {
    const cabApp = round2(cab.approvalDelta * 0.45);
    approvalFactors.push(
      makeFactor(
        cab.activeScandals > 0 ? 'Scandali nel Governo' : 'Consenso squadra di Governo',
        cabApp,
        `${cabApp >= 0 ? '+' : ''}${cabApp.toFixed(1)} pt`
      )
    );
  }

  const sortByMagnitude = (arr: KpiFactor[]) =>
    arr.sort((a, b) => Math.abs(b.delta) - Math.abs(a.delta)).slice(0, 6);

  return {
    gdp: {
      title: 'Crescita PIL — Fattori',
      summaryValue: `${nation.gdpGrowthPct >= 0 ? '+' : ''}${nation.gdpGrowthPct.toFixed(2)}%/a`,
      subtitle: `Tendenza mensile stimata: ${targetGrowth >= 0 ? '+' : ''}${targetGrowth.toFixed(2)}%/anno`,
      factors: sortByMagnitude(gdpFactors),
    },
    treasury: {
      title: 'Cassa & Bilancio Mensile',
      summaryValue: `${formatSignedBillions(nation.monthlyBalanceB)}/m`,
      subtitle: `Riserve liquide: ${formatBillions(nation.treasuryB)} · Commercio: ${formatSignedBillions(nation.tradeBalanceMonthlyB)}/m`,
      factors: treasuryFactors.slice(0, 5),
    },
    debtSpread: {
      title: 'Debito & Spread Sovrano',
      summaryValue: `${Math.round(nation.spreadBps)} bps`,
      subtitle: `Debito/PIL ${nation.debtToGdpPct.toFixed(1)}% · Interessi ${formatBillions(nation.monthlyInterestB)}/m`,
      factors: sortByMagnitude(spreadFactors),
    },
    energy: {
      title: 'Copertura Rete Elettrica',
      summaryValue: `${Math.round(nation.energyReserveRatio * 100)}%`,
      subtitle: `${nation.energySupplyGW.toFixed(1)} / ${nation.energyDemandGW.toFixed(1)} GW · Prezzo idx ${Math.round(nation.electricityPriceIdx)}`,
      factors: energyFactors.slice(0, 6),
    },
    approval: {
      title: 'Consenso Popolare — Fattori',
      summaryValue: `${nation.approvalPct.toFixed(1)}%`,
      subtitle: `Stabilità ${Math.round(nation.stabilityPct)}% · Tensioni ${Math.round(nation.unrestPct)}%`,
      factors: sortByMagnitude(approvalFactors),
    },
  };
}

function settleNationMonthly(
  nation: Nation,
  state: WorldState,
  nextDay: number,
  isDetailed: boolean
): { nation: Nation; newStrikeTriggered?: ActiveStrike } {
  const treatyMods = computeTreatyModifiers(state, nation.isoNum);
  const fresh = recalculateNationEconomy(nation, state.market, nextDay, treatyMods);
  const lawEffects = getLawEffects(fresh.activeLawIds);
  const cab = fresh.politicians && fresh.politicians.length > 0 ? computeCabinetModifiers(fresh) : null;
  const strikeIntensity = computeTotalStrikeIntensity(fresh.activeStrikes);
  const deficitPct = Math.max(0, 1 - fresh.energyReserveRatio);

  // 1. GDP Growth (annualized %)
  const gdpPerCapitaK = fresh.gdpB / Math.max(0.2, fresh.populationM);
  const convergenceBase = 0.72 + clamp(2.1 - gdpPerCapitaK / 20, 0, 2.5);

  const energyGrowthImpact =
    deficitPct > 0
      ? -(deficitPct * 14.5 + Math.max(0, (fresh.electricityPriceIdx - 110) / 100) * 1.2)
      : fresh.energyReserveRatio >= 1.07
        ? 0.18
        : -Math.max(0, fresh.electricityPriceIdx - 108) * 0.011;

  const avgIndustrialShortage =
    (fresh.resources.manufacturing.shortagePct +
      fresh.resources.tech.shortagePct +
      fresh.resources.minerals.shortagePct +
      fresh.resources.services.shortagePct) /
    4;
  const supplyChainDrag = -avgIndustrialShortage * 0.055;

  const fiscalStimulus =
    (24 - fresh.taxes.corporateTax) * 0.045 +
    (30 - fresh.taxes.incomeTax) * 0.025 +
    (fresh.budget.infrastructure - 3.0) * 0.14 +
    (fresh.budget.education - 4.5) * 0.09 +
    (fresh.budget.researchGreen - 1.8) * 0.18 +
    (researchDone(fresh, 'field_medicine') ? 0.12 : 0) +
    ((fresh.infrastructureQuality - 55) + (fresh.educationQuality - 55)) * 0.0065;

  const debtOverhangDrag = -Math.max(0, fresh.debtToGdpPct - 95) * 0.0085;
  const spreadDrag = -Math.max(0, fresh.spreadBps - 115) * 0.005;
  const geoMod =
    Math.min(0.42, fresh.tradePartners.length * 0.045) -
    (fresh.sanctionTrade ?? fresh.sanctionedBy.length) * 0.55 -
    fresh.atWarWith.length * 1.65 -
    strikeIntensity * 1.45 +
    (state.euFederated && fresh.alliances.includes('UE') ? 0.85 : 0);

  const targetGrowth = clamp(
    convergenceBase +
      energyGrowthImpact +
      supplyChainDrag +
      fiscalStimulus +
      debtOverhangDrag +
      spreadDrag +
      geoMod +
      lawEffects.gdpGrowthMod +
      (cab ? cab.gdpGrowthDelta : 0) +
      treatyMods.gdpGrowthBonus,
    -9.5,
    11.0
  );

  const nextGdpGrowth = round2(fresh.gdpGrowthPct * 0.55 + targetGrowth * 0.45);
  const prevGdpB = fresh.gdpB;
  const nextGdpB = round2(Math.max(0.5, prevGdpB * (1 + nextGdpGrowth / 1200)));

  // 2. Inflation (%)
  const monthlyGdpB = Math.max(0.1, nextGdpB / 12);
  const fiscalDeficitPct = Math.max(0, (-fresh.monthlyBalanceB / monthlyGdpB) * 100);
  const targetInflation = clamp(
    2.0 +
      Math.max(0, fresh.electricityPriceIdx - 100) * 0.038 +
      Math.max(0, fresh.resources.agriculture.localPriceIdx - 100) * 0.022 +
      Math.max(0, fresh.resources.oilGas.localPriceIdx - 100) * 0.018 +
      (fresh.taxes.vatTax - 18) * 0.07 +
      (fresh.taxes.energyExcise - 15) * 0.03 +
      fresh.taxes.tariffs * 0.05 +
      Math.max(0, nextGdpGrowth - 2.8) * 0.25 +
      Math.max(0, fiscalDeficitPct - 4) * 0.12 +
      fresh.atWarWith.length * 1.4 +
      (fresh.sanctionFinance ?? fresh.sanctionedBy.length) * 0.6 +
      lawEffects.inflationMod,
    -1.0,
    35.0
  );
  const nextInflation = round2(fresh.inflationPct * 0.62 + targetInflation * 0.38);

  // 3. Treasury & Debt-to-GDP (no double-counting between cash reserves and sovereign debt)
  const rawNextTreasuryB = fresh.treasuryB + fresh.monthlyBalanceB;
  const nextTreasuryB = round2(clamp(rawNextTreasuryB, -250, 2500));
  const prevDebtB = prevGdpB * (fresh.debtToGdpPct / 100);
  let debtDeltaB = 0;
  if (fresh.monthlyBalanceB < 0 && rawNextTreasuryB < 0) {
    // Only deficit uncovered by positive cash reserves issues new sovereign debt
    debtDeltaB = Math.min(-fresh.monthlyBalanceB, -rawNextTreasuryB);
  } else if (fresh.monthlyBalanceB > 0 && fresh.treasuryB < 0) {
    // Surplus pays down existing negative cash overdraft first; excess builds cash reserves
    debtDeltaB = -Math.min(fresh.monthlyBalanceB, -fresh.treasuryB);
  }
  const nextDebtB = Math.max(0, prevDebtB + debtDeltaB);
  const nominalGdpB = nextGdpB * (1 + Math.max(-0.02, nextInflation / 1200));
  const nextDebtToGdp = round2(clamp((nextDebtB / Math.max(1, nominalGdpB)) * 100, 0, 320));

  // 4. Unemployment (%)
  const deltaUnemp =
    -(nextGdpGrowth - 1.35) * 0.14 +
    deficitPct * 2.2 +
    (fresh.resources.manufacturing.shortagePct / 100) * 0.85 +
    (fresh.taxes.corporateTax - 24) * 0.015 -
    (fresh.educationQuality - 55) * 0.004 +
    lawEffects.unemploymentMod * 0.12;
  const nextUnemployment = round2(clamp(fresh.unemploymentPct + deltaUnemp, 1.8, 35.0));

  // 5. Public service qualities
  const targetHealth = clamp(
    32 +
      fresh.budget.healthcare * 6.2 +
      lawEffects.healthcareMod * 0.8 +
      (researchDone(fresh, 'field_medicine') ? 3 : 0) +
      (cab ? cab.healthcareDelta * 0.7 : 0),
    15,
    99
  );
  const targetEdu = clamp(
    30 + fresh.budget.education * 8.2 + lawEffects.researchMod * 0.5,
    15,
    99
  );
  const targetInfra = clamp(
    32 + fresh.budget.infrastructure * 9.0 + (fresh.energyReserveRatio >= 1 ? 4 : -10),
    15,
    99
  );
  const nextHealth = round2(fresh.healthcareQuality * 0.88 + targetHealth * 0.12);
  const nextEdu = round2(fresh.educationQuality * 0.88 + targetEdu * 0.12);
  const nextInfra = round2(fresh.infrastructureQuality * 0.88 + targetInfra * 0.12);

  // 6. Political capital regeneration (+4 to +7 / month + Cabinet modifier)
  const polGain =
    4.0 +
    (fresh.stabilityPct / 100) * 2.5 +
    (fresh.activeLawIds.includes('electoral_stability') ? 1.5 : 0) +
    (cab ? cab.politicalCapitalDelta : 0);
  const nextPolCap = round2(clamp(fresh.politicalCapital + polGain, 0, 100));

  // 7. Social groups disposable income, approval, and strike risk
  let renewGW = 0;
  let coalPlants = 0;
  let totalOpGW = 0;
  for (const p of fresh.powerPlants) {
    if (p.buildDaysLeft > 0) continue;
    totalOpGW += p.capacityGW;
    if (p.type === 'solar' || p.type === 'wind' || p.type === 'hydro') {
      renewGW += p.capacityGW;
    }
    if (p.type === 'coal') coalPlants += 1;
  }
  const renewableShare = totalOpGW > 0 ? renewGW / totalOpGW : 0.3;

  const baseDisposable = clamp(
    100 +
      (nextGdpGrowth - 1.2) * 1.4 -
      Math.max(0, nextInflation - 2.2) * 2.2 -
      Math.max(0, fresh.electricityPriceIdx - 102) * 0.16 -
      (fresh.taxes.incomeTax - 28) * 0.35 -
      (fresh.taxes.vatTax - 19) * 0.45 -
      Math.max(0, nextUnemployment - 6.5) * 0.8 +
      (fresh.budget.welfare - 12) * 0.4,
    55,
    130
  );

  const fiscalAnxiety =
    Math.max(0, fiscalDeficitPct - 2.5) * 0.75 +
    Math.max(0, fresh.spreadBps - 140) * 0.028 +
    (fresh.treasuryB < 0 ? Math.min(6, -fresh.treasuryB * 0.12) : 0);
  const stagnationFatigue =
    nextDay > 60 && nextGdpGrowth < 1.2 ? (1.2 - nextGdpGrowth) * 2.0 : 0;

  let newStrikeTriggered: ActiveStrike | undefined;
  const updatedGroups: SocialGroupState[] = fresh.socialGroups.map((g) => {
    let groupDisposable = baseDisposable;
    let targetApp = 49;

    switch (g.id) {
      case 'workers':
        groupDisposable -= Math.max(0, nextUnemployment - 6) * 0.6;
        targetApp =
          51 -
          Math.max(0, nextUnemployment - 6) * 2.4 -
          Math.max(0, nextInflation - 2.3) * 2.6 -
          Math.max(0, fresh.electricityPriceIdx - 103) * 0.24 +
          (fresh.budget.welfare - 12) * 0.95 -
          (fresh.taxes.vatTax - 19) * 0.8 -
          (fresh.taxes.incomeTax - 28) * 0.45 -
          stagnationFatigue;
        break;
      case 'middleClass':
        targetApp =
          51 -
          (fresh.taxes.incomeTax - 28) * 0.9 -
          (fresh.taxes.vatTax - 19) * 1.0 -
          Math.max(0, nextInflation - 2.3) * 2.5 -
          Math.max(0, fresh.electricityPriceIdx - 103) * 0.22 +
          (nextHealth - 60) * 0.25 +
          nextGdpGrowth * 2.1 -
          fiscalAnxiety * 0.7 -
          stagnationFatigue;
        break;
      case 'business':
        groupDisposable += (24 - fresh.taxes.corporateTax) * 0.4;
        targetApp =
          53 +
          (24 - fresh.taxes.corporateTax) * 1.25 -
          fresh.taxes.wealthTax * 1.4 -
          Math.max(0, fresh.spreadBps - 125) * 0.09 -
          deficitPct * 95 +
          nextGdpGrowth * 3.4 -
          fiscalAnxiety * 0.9 -
          strikeIntensity * 14;
        break;
      case 'retirees':
        groupDisposable += (fresh.budget.welfare - 12) * 0.6;
        targetApp =
          51 +
          (fresh.budget.welfare - 12) * 1.45 +
          (nextHealth - 60) * 0.42 -
          Math.max(0, nextInflation - 2.3) * 2.8 -
          Math.max(0, fresh.electricityPriceIdx - 103) * 0.18;
        break;
      case 'youth':
        targetApp =
          50 -
          Math.max(0, nextUnemployment - 6.0) * 2.3 +
          (nextEdu - 60) * 0.36 +
          (fresh.budget.researchGreen - 1.8) * 2.6 +
          (renewableShare - 0.35) * 14 +
          nextGdpGrowth * 2.0 -
          stagnationFatigue;
        break;
      case 'farmers':
        targetApp =
          50 -
          (fresh.taxes.energyExcise - 15) * 0.85 +
          clamp(fresh.taxes.tariffs - 5, -5, 14) * 0.65 -
          Math.max(0, nextInflation - 2.6) * 1.7 -
          fresh.resources.agriculture.shortagePct * 0.35;
        break;
      case 'greens':
        targetApp =
          49 +
          (fresh.budget.researchGreen - 1.8) * 3.8 +
          (renewableShare - 0.35) * 32 -
          coalPlants * 4.5 -
          Math.max(0, fresh.co2EmissionsMt / Math.max(20, fresh.gdpB) - 0.18) * 45;
        break;
    }

    targetApp = clamp(
      targetApp - fresh.atWarWith.length * 5 + (cab ? cab.approvalDelta * 0.45 : 0),
      5,
      96
    );
    const nextApp = round2(clamp(g.approval * 0.82 + targetApp * 0.18, 5, 98));
    const nextDisp = round2(clamp(g.disposableIncomeIdx * 0.75 + groupDisposable * 0.25, 50, 135));
    const nextStrikeRisk = round2(
      clamp(
        (52 - nextApp) * 1.45 +
          Math.max(0, 96 - nextDisp) * 1.15 +
          Math.max(0, fresh.electricityPriceIdx - 122) * 0.32 -
          fresh.budget.security * 2.0,
        0,
        100
      )
    );

    // Spontaneous strike trigger when strike risk is high
    if (
      isDetailed &&
      !newStrikeTriggered &&
      nextStrikeRisk > 65 &&
      !fresh.activeStrikes.some((s) => s.groupId === g.id)
    ) {
      const strikeProb = clamp((nextStrikeRisk - 60) / 110, 0.08, 0.48);
      if (Math.random() < strikeProb) {
        const sectorLabel =
          g.id === 'workers'
            ? 'Industria & Trasporti'
            : g.id === 'farmers'
              ? 'Agricoltura & Logistica'
              : g.id === 'business'
                ? 'Serrata Imprese & Servizi'
                : 'Servizi Pubblici';
        newStrikeTriggered = {
          groupId: g.id,
          sector: sectorLabel,
          daysLeft: 18 + Math.floor(Math.random() * 16),
          intensity: round2(clamp(nextStrikeRisk / 120, 0.35, 0.85)),
        };
      }
    }

    return {
      ...g,
      approval: nextApp,
      disposableIncomeIdx: nextDisp,
      strikeRisk: nextStrikeRisk,
    };
  });

  const nextStrikes = newStrikeTriggered
    ? [...fresh.activeStrikes, newStrikeTriggered]
    : fresh.activeStrikes;

  const nextApproval = computeWeightedApproval(updatedGroups);
  const targetUnrest = clamp(
    (54 - nextApproval) * 1.15 +
      Math.max(0, nextInflation - 3.5) * 2.5 +
      Math.max(0, nextUnemployment - 8.0) * 1.8 +
      deficitPct * 95 +
      nextStrikes.length * 10 -
      fresh.budget.security * 2.8 -
      fresh.budget.welfare * 0.65 +
      (cab ? cab.unrestDelta * 0.55 : 0),
    0,
    100
  );
  const nextUnrest = round2(fresh.unrestPct * 0.68 + targetUnrest * 0.32);

  const targetStability = clamp(
    56 +
      (nextApproval - 50) * 0.45 -
      nextUnrest * 0.5 +
      fresh.budget.security * 2.2 -
      fresh.atWarWith.length * 14 -
      Math.max(0, fresh.spreadBps - 220) * 0.04 +
      lawEffects.stabilityMod * 0.6 +
      (cab ? cab.stabilityDelta * 0.55 : 0) +
      treatyMods.stabilityBonus,
    5,
    99
  );
  const nextStability = round2(fresh.stabilityPct * 0.78 + targetStability * 0.22);

  const defCoverage =
    fresh.resources.defense.production / Math.max(5, fresh.resources.defense.demand);
  const targetMil = clamp(
    24 +
      fresh.budget.defense * 9.5 +
      (fresh.activeLawIds.includes('defense_modernization') ? 10 : 0) +
      Math.min(18, defCoverage * 12) +
      (cab ? cab.militaryDelta * 0.5 : 0) +
      treatyMods.militaryBonus,
    10,
    100
  );
  const nextMil = round2(fresh.militaryStrength * 0.9 + targetMil * 0.1);
  const nextWarExhaustion =
    fresh.atWarWith.length > 0
      ? fresh.warExhaustion
      : round2(Math.max(0, fresh.warExhaustion - 4));
  const recovered = recoverForces({ ...fresh, militaryStrength: nextMil, warExhaustion: nextWarExhaustion });

  // Recalculate fresh economic ratios with updated GDP/debt/inflation/stability
  let settled = recalculateNationEconomy(
    {
      ...fresh,
      gdpB: nextGdpB,
      gdpGrowthPct: nextGdpGrowth,
      treasuryB: nextTreasuryB,
      debtToGdpPct: nextDebtToGdp,
      inflationPct: nextInflation,
      unemploymentPct: nextUnemployment,
      healthcareQuality: nextHealth,
      educationQuality: nextEdu,
      infrastructureQuality: nextInfra,
      politicalCapital: nextPolCap,
      socialGroups: updatedGroups,
      activeStrikes: nextStrikes,
      approvalPct: nextApproval,
      unrestPct: nextUnrest,
      stabilityPct: nextStability,
      militaryStrength: nextMil,
      warExhaustion: nextWarExhaustion,
      forces: recovered.forces,
    },
    state.market,
    nextDay,
    treatyMods
  );

  if (isDetailed) {
    const { year, month } = getSimDateParts(nextDay);
    const point: HistoryPoint = {
      day: nextDay,
      label: `${MONTHS_IT[month]} ${String(year).slice(2)}`,
      gdpB: settled.gdpB,
      gdpGrowthPct: settled.gdpGrowthPct,
      approvalPct: settled.approvalPct,
      energyRatioPct: round2(settled.energyReserveRatio * 100),
      inflationPct: settled.inflationPct,
      debtToGdpPct: settled.debtToGdpPct,
      monthlyBalanceB: settled.monthlyBalanceB,
      unemploymentPct: settled.unemploymentPct,
    };
    const nextHistory = [...settled.history, point].slice(-48);
    settled = {
      ...settled,
      history: nextHistory,
      causalLog: buildCausalLog(settled, state),
    };
  }

  return { nation: settled, newStrikeTriggered };
}

function updateGlobalMarketMonthly(
  nations: Record<string, Nation>,
  prevMarket: GlobalMarket,
  activeWarsCount: number
): GlobalMarket {
  const sumProd: Record<ResourceId, number> = {
    energy: 0,
    oilGas: 0,
    minerals: 0,
    agriculture: 0,
    manufacturing: 0,
    tech: 0,
    services: 0,
    defense: 0,
  };
  const sumDem: Record<ResourceId, number> = { ...sumProd };

  for (const nation of Object.values(nations)) {
    for (const r of Object.keys(sumProd) as ResourceId[]) {
      const bal = nation.resources[r];
      if (!bal) continue;
      sumProd[r] += bal.production;
      sumDem[r] += bal.demand;
    }
  }

  const nextPrices = { ...prevMarket.prices };
  const nextRatios = { ...prevMarket.supplyDemandRatio };
  const nextOilShock = round2(
    clamp(prevMarket.oilShockLevel * 0.92 + activeWarsCount * 0.08, 0, 5)
  );

  for (const r of Object.keys(sumProd) as ResourceId[]) {
    const ratio = sumDem[r] > 0 ? sumProd[r] / sumDem[r] : 1.0;
    nextRatios[r] = round2(clamp(ratio, 0.5, 1.8));
    let targetPrice = 100 + (1 - ratio) * 75;
    if (r === 'oilGas') {
      targetPrice += nextOilShock * 14 + activeWarsCount * 4;
    }
    if (r === 'defense') {
      targetPrice += activeWarsCount * 8;
    }
    targetPrice = clamp(targetPrice, 72, 220);
    nextPrices[r] = round2(prevMarket.prices[r] * 0.78 + targetPrice * 0.22);
  }

  return {
    prices: nextPrices,
    supplyDemandRatio: nextRatios,
    oilShockLevel: nextOilShock,
  };
}

function runAutonomousMajorAI(state: WorldState, nextDay: number): WorldState {
  let nextState = state;
  const majorIsos = Object.keys(state.nations).filter(
    (iso) => iso !== state.playerNationIso && state.nations[iso].isMajor
  );

  for (const iso of majorIsos) {
    const nation = nextState.nations[iso];
    if (!nation) continue;

    // 1. Energy AI: build power plants if reserve ratio < 1.02
    const underConstruction = nation.powerPlants.filter((p) => p.buildDaysLeft > 0).length;
    if (nation.energyReserveRatio < 1.02 && underConstruction < 2 && nation.treasuryB > -22) {
      let pick: PlantType = 'solar';
      if (nation.gdpB > 2500 && nation.isoNum !== '380' && nation.treasuryB > 15) {
        pick = Math.random() < 0.4 ? 'nuclear' : 'wind';
      } else if (nation.energyReserveRatio < 0.92) {
        pick = 'gas';
      } else {
        pick = Math.random() < 0.55 ? 'solar' : 'wind';
      }
      const res = buildPowerPlant(nextState, iso, pick);
      if (res.ok) {
        nextState = res.state;
      }
    }

    // 2. Fiscal AI: trim deficit gently if debt > 150%
    const refreshed = nextState.nations[iso];
    if (refreshed && refreshed.debtToGdpPct > 150 && refreshed.monthlyBalanceB < 0) {
      const trimmedBudget: BudgetPolicy = {
        ...refreshed.budget,
        welfare: round2(clamp(refreshed.budget.welfare - 0.3, 2, 20)),
        infrastructure: round2(clamp(refreshed.budget.infrastructure - 0.15, 0.5, 10)),
      };
      const nudgedTaxes: TaxPolicy = {
        ...refreshed.taxes,
        incomeTax: round2(clamp(refreshed.taxes.incomeTax + 0.4, 10, 55)),
        corporateTax: round2(clamp(refreshed.taxes.corporateTax + 0.3, 8, 45)),
      };
      const fiscalFixed = recalculateNationEconomy(
        { ...refreshed, budget: trimmedBudget, taxes: nudgedTaxes },
        nextState.market,
        nextDay,
        computeTreatyModifiers(nextState, iso)
      );
      nextState = {
        ...nextState,
        nations: { ...nextState.nations, [iso]: fiscalFixed },
      };
    }
  }

  // 3. Occasional global geopolitical trade deal or headline (low frequency so news stays crisp)
  if (majorIsos.length >= 2 && Math.random() < 0.25) {
    const idxA = Math.floor(Math.random() * majorIsos.length);
    const isoA = majorIsos[idxA];
    const nationA = nextState.nations[isoA];
    const partnerIso = majorIsos.find(
      (isoB) =>
        isoB !== isoA &&
        !nationA.tradePartners.includes(isoB) &&
        !nationA.atWarWith.includes(isoB) &&
        !nationA.sanctionsAgainst.includes(isoB) &&
        (nationA.relations[isoB] ?? 0) >= 25
    );
    if (partnerIso) {
      const nationB = nextState.nations[partnerIso];
      nextState = {
        ...nextState,
        nations: {
          ...nextState.nations,
          [isoA]: {
            ...nationA,
            tradePartners: [...nationA.tradePartners, partnerIso],
          },
          [partnerIso]: {
            ...nationB,
            tradePartners: [...nationB.tradePartners, isoA],
          },
        },
        news: prependNews(nextState.news, {
          day: nextDay,
          category: 'diplomacy',
          severity: 'info',
          title: `Intesa commerciale globale: ${nationA.name} e ${nationB.name}`,
          body: `Nuovo accordo bilaterale su manifattura e materie prime rafforza gli scambi internazionali.`,
          nationIso: isoA,
        }),
      };
    }
  }

  return nextState;
}

function publishPlayerEnergyNews(
  news: WorldState['news'],
  prev: Nation,
  next: Nation,
  day: number
): WorldState['news'] {
  const prevRatio = prev.energyReserveRatio;
  const nextRatio = next.energyReserveRatio;
  const pct = Math.round(nextRatio * 100);
  const supply = next.energySupplyGW.toFixed(1);
  const demand = next.energyDemandGW.toFixed(1);

  if (prevRatio >= 0.96 && nextRatio < 0.96) {
    return prependNews(news, {
      day,
      category: 'energy',
      severity: 'critical',
      title: `${next.name}: rete elettrica al ${pct}%`,
      body: `La copertura è scesa sotto la soglia critica del 96%. Produzione ${supply} GW, domanda ${demand} GW.`,
      nationIso: next.isoNum,
    });
  }
  if (prevRatio >= 1 && nextRatio < 1) {
    return prependNews(news, {
      day,
      category: 'energy',
      severity: 'warning',
      title: `${next.name}: margine elettrico sotto il 100%`,
      body: `La rete è in tensione al ${pct}%. Produzione ${supply} GW, domanda ${demand} GW.`,
      nationIso: next.isoNum,
    });
  }
  if (prevRatio < 0.96 && nextRatio >= 0.96) {
    return prependNews(news, {
      day,
      category: 'energy',
      severity: 'info',
      title: `${next.name}: rete elettrica di nuovo sopra il 96%`,
      body: `La copertura è risalita al ${pct}%. Produzione ${supply} GW, domanda ${demand} GW.`,
      nationIso: next.isoNum,
    });
  }
  return news;
}

export function advanceSimulationDay(
  state: WorldState,
  rng: () => number = Math.random
): WorldState {
  const nextDay = state.day + 1;
  const isMonthEnd = nextDay % 30 === 0;
  let nextNews = state.news;
  const stormDays = state.solarStormDays ?? 0;
  const shockedNations: Record<string, Nation> = {};
  for (const [iso, nation] of Object.entries(state.nations)) {
    shockedNations[iso] = { ...nation, gridShock: stormDays > 0 };
  }
  const nextNations: Record<string, Nation> = withSanctionPressure(shockedNations);

  // 1. Daily war progression
  const warStep = advanceWars(state.activeWars, nextNations, state.playerNationIso, nextDay, nextNews);
  const nextWars = warStep.wars;
  nextNews = warStep.news;
  for (const [iso, nation] of Object.entries(warStep.nations)) {
    nextNations[iso] = nation;
  }

  // 2. Daily market drift
  const nextMarket: GlobalMarket = {
    ...state.market,
    oilShockLevel: round2(
      clamp(state.market.oilShockLevel * 0.996 + nextWars.length * 0.004, 0, 5)
    ),
  };

  // 3. Daily progression across nations (detailed for player + major; lightweight for minor)
  const nextClimate = advanceClimate(state.climate, nextNations);
  const treatyContextState =
    state.diplomacy && state.diplomacy.treaties.length > 0
      ? { ...state, nations: nextNations }
      : state;
  for (const iso of Object.keys(nextNations)) {
    const nation = nextNations[iso];
    const isPlayer = iso === state.playerNationIso;
    const isDetailed = isPlayer || nation.isMajor;
    const crop = cropConditions(nation, nextClimate, nextDay);
    const croppedNation: Nation = {
      ...nation,
      cropYield: crop.cropYield,
      droughtSeverity: crop.droughtSeverity,
    };
    nextNations[iso] = croppedNation;

    // Progress power plant construction (skilled Energy Minister accelerates active builds!)
    let plantsChanged = false;
    const completedPlants: PowerPlant[] = [];
    const energySpeedBonus =
      isDetailed && croppedNation.politicians && croppedNation.politicians.length > 0
        ? computeCabinetModifiers(croppedNation).energyBuildSpeedBonus
        : 0;
    const extraBuildTick =
      energySpeedBonus > 0.05 && nextDay % Math.max(3, Math.round(1 / energySpeedBonus)) === 0
        ? 1
        : 0;
    const nextPlants = croppedNation.powerPlants.map((p) => {
      if (p.buildDaysLeft <= 0) return p;
      plantsChanged = true;
      const left = Math.max(0, p.buildDaysLeft - 1 - extraBuildTick);
      const updated = { ...p, buildDaysLeft: left };
      if (left === 0) {
        completedPlants.push(updated);
      }
      return updated;
    });

    if (isPlayer && completedPlants.length > 0) {
      for (const cp of completedPlants) {
        nextNews = prependNews(nextNews, {
          day: nextDay,
          category: 'energy',
          severity: 'info',
          title: `Nuova centrale attiva: ${cp.name}`,
          body: `L’impianto è stato connesso alla rete nazionale aggiungendo +${cp.capacityGW} GW di capacità elettrica operativa.`,
          nationIso: iso,
        });
      }
    }

    // Progress active strikes
    let strikesChanged = false;
    let nextStrikes = croppedNation.activeStrikes;
    if (croppedNation.activeStrikes.length > 0) {
      strikesChanged = true;
      nextStrikes = croppedNation.activeStrikes
        .map((s) => ({ ...s, daysLeft: s.daysLeft - 1 }))
        .filter((s) => s.daysLeft > 0);
    }

    // Decrement active intelligence sabotage counters daily
    const prevGridSabotage = croppedNation.intelGridSabotageDays ?? 0;
    const prevCyberSabotage = croppedNation.intelCyberSabotageDays ?? 0;
    const nextGridSabotage = prevGridSabotage > 0 ? Math.max(0, prevGridSabotage - 1) : prevGridSabotage;
    const nextCyberSabotage = prevCyberSabotage > 0 ? Math.max(0, prevCyberSabotage - 1) : prevCyberSabotage;
    const sabotageChanged =
      nextGridSabotage !== prevGridSabotage || nextCyberSabotage !== prevCyberSabotage;

    let updatedNation =
      plantsChanged || strikesChanged || sabotageChanged
        ? {
            ...croppedNation,
            powerPlants: nextPlants,
            activeStrikes: nextStrikes,
            ...(prevGridSabotage > 0 ? { intelGridSabotageDays: nextGridSabotage } : {}),
            ...(prevCyberSabotage > 0 ? { intelCyberSabotageDays: nextCyberSabotage } : {}),
          }
        : croppedNation;

    if (isDetailed) {
      updatedNation = recalculateNationEconomy(
        updatedNation,
        nextMarket,
        nextDay,
        computeTreatyModifiers(treatyContextState, iso)
      );

      // Daily live butterfly ripples when grid is in deficit
      if (updatedNation.energyReserveRatio < 1.0) {
        const deficit = 1 - updatedNation.energyReserveRatio;
        const dailyUnrestBump = deficit * 0.45;
        const dailyApprovalDrop = deficit * 0.25;
        const dailyInflationBump = deficit * 0.04;
        updatedNation = {
          ...updatedNation,
          unrestPct: round2(clamp(updatedNation.unrestPct + dailyUnrestBump, 0, 100)),
          approvalPct: round2(clamp(updatedNation.approvalPct - dailyApprovalDrop, 0, 100)),
          inflationPct: round2(clamp(updatedNation.inflationPct + dailyInflationBump, -1.5, 35)),
        };
      }
    }

    nextNations[iso] = updatedNation;
  }

  const prevPlayer = state.nations[state.playerNationIso];
  const nextPlayer = nextNations[state.playerNationIso];
  if (prevPlayer && nextPlayer) {
    nextNews = publishPlayerEnergyNews(nextNews, prevPlayer, nextPlayer, nextDay);
  }

  const remainingStorm = Math.max(0, stormDays - (stormDays > 0 ? 1 : 0));
  if (remainingStorm === 0 && stormDays > 0) {
    for (const iso of Object.keys(nextNations)) {
      if (nextNations[iso].gridShock) {
        nextNations[iso] = { ...nextNations[iso], gridShock: false };
      }
    }
  }

  let nextState: WorldState = {
    ...state,
    day: nextDay,
    nations: nextNations,
    climate: nextClimate,
    solarStormDays: remainingStorm,
    market: nextMarket,
    news: nextNews,
    activeWars: nextWars,
  };

  // Daily intelligence operations advancement & resolution
  const preIntelNations = nextState.nations;
  nextState = advanceIntelligenceDay(nextState);
  if (nextState.nations !== preIntelNations) {
    let refreshedNations: Record<string, Nation> | null = null;
    for (const iso of Object.keys(nextState.nations)) {
      if (nextState.nations[iso] !== preIntelNations[iso]) {
        if (!refreshedNations) refreshedNations = { ...nextState.nations };
        refreshedNations[iso] = recalculateNationEconomy(
          nextState.nations[iso],
          nextState.market,
          nextDay,
          computeTreatyModifiers(nextState, iso)
        );
      }
    }
    if (refreshedNations) {
      nextState = { ...nextState, nations: refreshedNations };
    }
  }

  // 4. Monthly Settlement (every 30 days)
  if (isMonthEnd) {
    const settledNations: Record<string, Nation> = { ...nextState.nations };
    let monthNews = nextState.news;

    for (const iso of Object.keys(settledNations)) {
      const nation = settledNations[iso];
      const isPlayer = iso === nextState.playerNationIso;
      const isDetailed = isPlayer || nation.isMajor;
      const { nation: settled, newStrikeTriggered } = settleNationMonthly(
        nation,
        nextState,
        nextDay,
        isDetailed
      );
      let finalSettled = settled;
      if (finalSettled.politicians && finalSettled.politicians.length > 0) {
        const cabRes = settleCabinetMonthly(finalSettled, nextState, nextDay, isPlayer);
        finalSettled = cabRes.nation;
        for (const item of cabRes.newsItems) {
          monthNews = prependNews(monthNews, item);
        }
      }
      const prevProgress = finalSettled.researchProgress ?? {};
      const prevCompletedSet = new Set(finalSettled.researchCompleted ?? []);
      const treatyModsForResearch = computeTreatyModifiers(nextState, iso);
      const researched = advanceResearch(finalSettled);
      let researchedCompleted = [...researched.completed];
      const sabotageMult = (finalSettled.intelCyberSabotageDays ?? 0) > 0 ? 0.5 : 1.0;
      const extraResearchPts = treatyModsForResearch.researchBonus * sabotageMult;
      if ((finalSettled.intelCyberSabotageDays ?? 0) > 0 || extraResearchPts > 0) {
        const adjustedProgress: Partial<Record<ResearchNodeId, number>> = {
          ...(researched.nation.researchProgress ?? {}),
        };
        const keptCompleted = [...(finalSettled.researchCompleted ?? [])];
        const newlyCompleted: ResearchNodeId[] = [];
        for (const node of RESEARCH_NODES) {
          if (prevCompletedSet.has(node.id)) continue;
          const prevVal = prevProgress[node.id] ?? 0;
          const baseNext = researched.nation.researchProgress?.[node.id] ?? prevVal;
          const baseDelta = (baseNext - prevVal) * sabotageMult;
          const nextVal = Math.round((prevVal + baseDelta + extraResearchPts) * 10) / 10;
          if (nextVal >= node.threshold) {
            adjustedProgress[node.id] = node.threshold;
            keptCompleted.push(node.id);
            newlyCompleted.push(node.id);
          } else {
            adjustedProgress[node.id] = nextVal;
          }
        }
        finalSettled = {
          ...researched.nation,
          researchProgress: adjustedProgress,
          researchCompleted: keptCompleted,
        };
        researchedCompleted = newlyCompleted;
      } else {
        finalSettled = researched.nation;
      }
      settledNations[iso] = finalSettled;
      if (isPlayer) {
        for (const nodeId of researchedCompleted) {
          const node = RESEARCH_NODES.find((item) => item.id === nodeId);
          monthNews = prependNews(monthNews, {
            day: nextDay,
            category: 'economy',
            severity: 'info',
            title: `Ricerca completata: ${node?.label ?? nodeId}`,
            body: `${finalSettled.name} ha chiuso il programma e ne applica gli effetti industriali.`,
            nationIso: iso,
          });
        }
      }

      if (isPlayer && newStrikeTriggered) {
        monthNews = prependNews(monthNews, {
          day: nextDay,
          category: 'crisis',
          severity: 'warning',
          title: `Sciopero nel settore ${newStrikeTriggered.sector}!`,
          body: `Il forte malcontento sociale e il caro vita hanno innescato una protesta di ${newStrikeTriggered.daysLeft} giorni con impatto su produzione e gettito.`,
          nationIso: iso,
        });
      }
    }

    const updatedMarket = updateGlobalMarketMonthly(
      settledNations,
      nextState.market,
      nextState.activeWars.length
    );

    nextState = {
      ...nextState,
      nations: settledNations,
      market: updatedMarket,
      news: monthNews,
    };

    nextState = reviewBlocs(nextState, nextDay);

    // Autonomous AI for major non-player nations
    nextState = runAutonomousMajorAI(nextState, nextDay);

    // Monthly Modulo 4 diplomacy settlement (expiry, war auto-termination, monthly treaty bonuses & AI proposals)
    nextState = settleDiplomacyMonthly(nextState, nextDay);

    // Monthly intelligence settlement & autonomous AI
    nextState = settleIntelligenceMonthly(nextState);
    nextState = runAutonomousIntelligenceAI(nextState);

    // Monthly campaign momentum, donations, polling drift & promise evaluation
    nextState = settleCampaignMonthly(nextState, nextDay);

    // Check elections for all nations whose term expired
    for (const iso of Object.keys(nextState.nations)) {
      const n = nextState.nations[iso];
      if (n && nextDay >= n.nextElectionDay && n.parties.length > 0) {
        nextState = runElection(nextState, iso);
      }
    }

    // Dynamic Crisis / Dilemma Event check for player nation (both Government and Opposition!)
    const player = nextState.nations[nextState.playerNationIso];
    if (player && !nextState.pendingEvent && !nextState.pendingElectionResult && !nextState.gameOutcome) {
      const crisis =
        checkSolarStorm(nextState, rng) ?? checkDynamicCrisisEvent(nextState, player, rng);
      if (crisis) {
        const isOpp = crisis.role === 'opposition' || nextState.playerRole === 'opposition';
        nextState = {
          ...nextState,
          pendingEvent: crisis,
          lastEventDay: nextDay,
          paused: true,
          news: prependNews(nextState.news, {
            day: nextDay,
            category: crisis.category === 'social' ? 'crisis' : crisis.category,
            severity: isOpp ? 'warning' : 'critical',
            title: isOpp ? `DILEMMA POLITICO: ${crisis.title}` : `EMERGENZA: ${crisis.title}`,
            body: crisis.description,
            nationIso: player.isoNum,
          }),
        };
      }
    }
  }

  // Also trigger exact-day player election if scheduled on a non-month-end day (e.g. snap election)
  if (!isMonthEnd) {
    const playerDaily = nextState.nations[nextState.playerNationIso];
    if (playerDaily && nextDay >= playerDaily.nextElectionDay && playerDaily.parties.length > 0) {
      nextState = runElection(nextState, nextState.playerNationIso, true);
    }
  }

  // Live mandate objectives progress & institutional outcome evaluation
  nextState = evaluateMandateProgress(nextState, isMonthEnd);

  return nextState;
}
