import {
  PLANT_BLUEPRINTS,
  RESOURCE_ORDER,
  SOCIAL_GROUP_META,
  formatSimDate,
} from '../engine/constants';
import { reviewBlocs, withSanctionPressure } from '../engine/systems';
import { ensureWorldWar } from '../engine/war';
import { ensureWorldIntelligence } from '../engine/intelligence';
import { computeTreatyModifiers, ensureWorldDiplomacy } from '../engine/diplomacyAdvanced';
import { initializeCareerAndCampaign } from '../engine/campaign';
import { ensureWorldMandate } from '../engine/mandate';
import {
  buildCausalLog,
  cropConditions,
  recalculateNationEconomy,
} from '../engine/simulation';
import {
  AllianceId,
  BudgetPolicy,
  CareerStartConfig,
  CausalInsight,
  GlobalMarket,
  HistoryPoint,
  Nation,
  NewsItem,
  PlantType,
  PlayerRole,
  PoliticalParty,
  PowerPlant,
  ResourceBalance,
  ResourceId,
  SocialGroupId,
  SocialGroupState,
  TaxPolicy,
  WarRecord,
  WorldState,
} from '../engine/types';
import { COUNTRY_CATALOG } from './countryCatalog';
import { GeoCountryFeature, loadWorldGeography } from './geoLoader';
import { getHoi4BaseColor, HOI4_MINOR_PALETTE } from './hoi4Palette';
import { generateNationPoliticians } from './politicians';

export const FEATURED_NATIONS: string[] = [
  '380', // Italia
  '840', // Stati Uniti
  '156', // Cina
  '276', // Germania
  '250', // Francia
  '826', // Regno Unito
  '643', // Russia
  '804', // Ucraina
  '392', // Giappone
  '356', // India
  '076', // Brasile
  '792', // Turchia
];

const SOCIAL_GROUP_ORDER: SocialGroupId[] = [
  'workers',
  'middleClass',
  'business',
  'retirees',
  'youth',
  'farmers',
  'greens',
];

interface PlantSeed {
  name: string;
  type: PlantType;
  capacityGW: number;
  lat: number;
  lon: number;
}

interface PartySeed {
  id: string;
  name: string;
  shortName: string;
  color: string;
  seats: number;
  econAxis: number;
  socialAxis: number;
  greenAxis: number;
  inCoalition: boolean;
  supportPct: number;
}

interface MajorNationSeed {
  capital: string;
  lat: number;
  lon: number;
  color: string;
  populationM: number;
  gdpB: number;
  gdpGrowthPct: number;
  debtToGdpPct: number;
  spreadBps: number;
  inflationPct: number;
  unemploymentPct: number;
  energyDemandGW: number;
  plants?: PlantSeed[];
  plantMix?: Array<{ type: PlantType; share: number; label: string; dLat: number; dLon: number }>;
  reserveTarget?: number;
  endowment: Record<ResourceId, number>;
  taxes: TaxPolicy;
  budget: BudgetPolicy;
  governmentType: string;
  leaderTitle: string;
  stabilityPct: number;
  unrestPct: number;
  politicalCapital: number;
  healthcareQuality: number;
  educationQuality: number;
  infrastructureQuality: number;
  baseApproval: number;
  socialShares: Record<SocialGroupId, number>;
  groupApprovalOffsets?: Partial<Record<SocialGroupId, number>>;
  totalSeats: number;
  parties?: PartySeed[];
  partyArchetype?:
    | 'eu_center_right'
    | 'eu_center_left'
    | 'nordic_coalition'
    | 'presidential_market'
    | 'presidential_mixed'
    | 'dominant_bloc'
    | 'gulf_council';
  alliances: AllianceId[];
  tradePartners?: string[];
  energyPartners?: string[];
  militaryStrength: number;
  warExhaustion?: number;
  hasNuclearActive?: boolean;
  nextElectionDay: number;
  electionCycleDays: number;
  customCausalLog?: CausalInsight[];
}

interface MinorNationHint {
  capital: string;
  populationM: number;
  gdpB: number;
  debtToGdpPct?: number;
  inflationPct?: number;
  oilRich?: boolean;
  mineralRich?: boolean;
  hasNuclearActive?: boolean;
}

// ============================================================================
// ALLIANCE MEMBERSHIPS (2026)
// ============================================================================

const EU_MEMBERS = new Set<string>([
  '380', '276', '250', '724', '616', '528', '056', '752', '040', '300',
  '620', '246', '208', '372', '348', '642', '203', '100', '191', '196',
  '233', '428', '440', '442', '703', '705',
]);

const NATO_MEMBERS = new Set<string>([
  '840', '124', '826', '250', '276', '380', '724', '616', '528', '056',
  '752', '578', '300', '620', '246', '208', '348', '642', '203', '792',
  '008', '100', '191', '233', '352', '428', '440', '442', '499', '807',
  '703', '705',
]);

const G7_MEMBERS = new Set<string>(['840', '124', '826', '250', '276', '380', '392']);

const BRICS_MEMBERS = new Set<string>([
  '076', '643', '356', '156', '710', '818', '231', '364', '784', '360', '682',
]);

const ASEAN_MEMBERS = new Set<string>([
  '360', '704', '764', '458', '608', '104', '116', '418', '096',
]);

const MERCOSUR_MEMBERS = new Set<string>(['076', '032', '858', '600', '068']);

// ============================================================================
// 51 HAND-CRAFTED MAJOR NATIONS (2026 REALISTIC PROFILES)
// ============================================================================

const MAJOR_NATION_SEEDS: Record<string, MajorNationSeed> = {
  // 1. ITALIA — EXTRA DETAILED FLAGSHIP NATION
  '380': {
    capital: 'Roma',
    lat: 41.9,
    lon: 12.5,
    color: '#10b981',
    populationM: 58.9,
    gdpB: 2370,
    gdpGrowthPct: 0.9,
    debtToGdpPct: 137.0,
    spreadBps: 128,
    inflationPct: 2.1,
    unemploymentPct: 6.4,
    energyDemandGW: 48.0,
    plants: [
      { name: 'Polo Ciclo Combinato Pianura Padana', type: 'gas', capacityGW: 16.5, lat: 45.3, lon: 9.8 },
      { name: 'Rete Idroelettrica Arco Alpino', type: 'hydro', capacityGW: 10.2, lat: 46.2, lon: 10.4 },
      { name: 'Ciclo Combinato & Geotermico Centro', type: 'gas', capacityGW: 7.8, lat: 42.4, lon: 11.8 },
      { name: 'Distretto Solare Sicilia', type: 'solar', capacityGW: 6.4, lat: 37.5, lon: 14.2 },
      { name: 'Parchi Solari Puglia & Basilicata', type: 'solar', capacityGW: 4.0, lat: 41.1, lon: 16.4 },
      { name: 'Parco Eolico Tirreno & Sardegna', type: 'wind', capacityGW: 5.0, lat: 40.1, lon: 9.1 },
    ],
    endowment: {
      energy: 0.78,
      oilGas: 0.22,
      minerals: 0.45,
      agriculture: 1.18,
      manufacturing: 1.38,
      tech: 0.92,
      services: 1.25,
      defense: 1.15,
    },
    taxes: {
      incomeTax: 36,
      corporateTax: 24,
      vatTax: 22,
      energyExcise: 24,
      tariffs: 4,
      wealthTax: 1.5,
    },
    budget: {
      healthcare: 6.8,
      education: 4.3,
      infrastructure: 2.6,
      defense: 1.7,
      welfare: 16.5,
      researchGreen: 1.6,
      security: 2.0,
    },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Presidente del Consiglio',
    stabilityPct: 71,
    unrestPct: 24,
    politicalCapital: 68,
    healthcareQuality: 78,
    educationQuality: 74,
    infrastructureQuality: 73,
    baseApproval: 51,
    socialShares: {
      workers: 22,
      middleClass: 26,
      business: 11,
      retirees: 21,
      youth: 9,
      farmers: 6,
      greens: 5,
    },
    groupApprovalOffsets: {
      business: 6,
      farmers: 8,
      retirees: 2,
      middleClass: -1,
      workers: -5,
      youth: -9,
      greens: -14,
    },
    totalSeats: 400,
    parties: [
      {
        id: 'it_avs',
        name: 'Alleanza Verdi e Sinistra',
        shortName: 'AVS',
        color: '#22c55e',
        seats: 18,
        econAxis: -0.82,
        socialAxis: -0.78,
        greenAxis: 0.92,
        inCoalition: false,
        supportPct: 6.4,
      },
      {
        id: 'it_m5s',
        name: 'Movimento 5 Stelle',
        shortName: 'M5S',
        color: '#facc15',
        seats: 50,
        econAxis: -0.6,
        socialAxis: -0.25,
        greenAxis: 0.5,
        inCoalition: false,
        supportPct: 12.6,
      },
      {
        id: 'it_pd',
        name: 'Partito Democratico',
        shortName: 'PD',
        color: '#ef4444',
        seats: 78,
        econAxis: -0.45,
        socialAxis: -0.55,
        greenAxis: 0.55,
        inCoalition: false,
        supportPct: 22.8,
      },
      {
        id: 'it_az',
        name: 'Azione / Liberali',
        shortName: 'AZ',
        color: '#8b5cf6',
        seats: 20,
        econAxis: 0.35,
        socialAxis: -0.35,
        greenAxis: 0.2,
        inCoalition: false,
        supportPct: 5.7,
      },
      {
        id: 'it_fdi',
        name: "Fratelli d'Italia / Destra Nazionale",
        shortName: 'FdI',
        color: '#1d4ed8',
        seats: 120,
        econAxis: 0.45,
        socialAxis: 0.75,
        greenAxis: -0.35,
        inCoalition: true,
        supportPct: 29.5,
      },
      {
        id: 'it_lega',
        name: 'Lega / Autonomia',
        shortName: 'Lega',
        color: '#059669',
        seats: 66,
        econAxis: 0.55,
        socialAxis: 0.8,
        greenAxis: -0.55,
        inCoalition: true,
        supportPct: 9.2,
      },
      {
        id: 'it_fi',
        name: 'Forza Italia / Moderati',
        shortName: 'FI',
        color: '#38bdf8',
        seats: 48,
        econAxis: 0.65,
        socialAxis: 0.25,
        greenAxis: -0.1,
        inCoalition: true,
        supportPct: 9.8,
      },
    ],
    alliances: ['UE', 'NATO', 'G7'],
    tradePartners: ['276', '250', '840', '724', '756', '826', '156', '616'],
    energyPartners: ['012', '578', '634', '250', '756', '840'],
    militaryStrength: 76,
    hasNuclearActive: false,
    nextElectionDay: 630,
    electionCycleDays: 1825,
    customCausalLog: [
      {
        id: 'it_init_energy',
        category: 'energy',
        headline: 'Margine elettrico stretto (104%): forte esposizione al gas',
        detail:
          'Oltre metà della generazione stabile dipende dal gas importato (Algeria, Norvegia, Qatar). Senza nuovi impianti rinnovabili o la legge sul nucleare SMR, i picchi di domanda rischiano di alzare le bollette.',
        impact: 'negative',
      },
      {
        id: 'it_init_debt',
        category: 'economy',
        headline: 'Debito al 137% del PIL e Spread BTP-Bund a 128 punti',
        detail:
          'Il servizio del debito assorbe circa $9B al mese. Crescita industriale e disciplina fiscale sono decisive per evitare tensioni sui titoli di Stato.',
        impact: 'neutral',
      },
      {
        id: 'it_init_mfg',
        category: 'economy',
        headline: 'Export manifatturiero e agroalimentare trainano la bilancia commerciale',
        detail:
          'Meccanica, farmaceutica, difesa e Made in Italy mantengono l’Italia seconda potenza manifatturiera europea, sostenendo l’occupazione al Nord e al Centro.',
        impact: 'positive',
      },
    ],
  },

  // 2. STATI UNITI
  '840': {
    capital: 'Washington D.C.',
    lat: 38.9,
    lon: -77.0,
    color: '#3b82f6',
    populationM: 339.5,
    gdpB: 29800,
    gdpGrowthPct: 2.2,
    debtToGdpPct: 124.5,
    spreadBps: 45,
    inflationPct: 2.5,
    unemploymentPct: 4.1,
    energyDemandGW: 510.0,
    plants: [
      { name: 'Parco Gas Naturale Texas ERCOT', type: 'gas', capacityGW: 135.0, lat: 31.5, lon: -99.2 },
      { name: 'Flotta Nucleare East Coast & Midwest', type: 'nuclear', capacityGW: 102.0, lat: 40.5, lon: -81.0 },
      { name: 'Termoelettrico Appalachi & Pianure', type: 'coal', capacityGW: 92.0, lat: 38.5, lon: -86.2 },
      { name: 'Corridoio Eolico Great Plains', type: 'wind', capacityGW: 90.0, lat: 41.2, lon: -98.5 },
      { name: 'Distretto Solare California & Arizona', type: 'solar', capacityGW: 84.0, lat: 34.4, lon: -115.6 },
      { name: 'Sistema Idroelettrico Pacific Northwest', type: 'hydro', capacityGW: 68.0, lat: 46.8, lon: -119.5 },
    ],
    endowment: {
      energy: 1.16,
      oilGas: 1.58,
      minerals: 1.05,
      agriculture: 1.48,
      manufacturing: 1.08,
      tech: 1.78,
      services: 1.62,
      defense: 1.92,
    },
    taxes: { incomeTax: 28, corporateTax: 21, vatTax: 8, energyExcise: 8, tariffs: 10, wealthTax: 0 },
    budget: { healthcare: 8.2, education: 4.8, infrastructure: 2.2, defense: 3.4, welfare: 10.4, researchGreen: 2.1, security: 2.0 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente degli Stati Uniti',
    stabilityPct: 74,
    unrestPct: 26,
    politicalCapital: 66,
    healthcareQuality: 76,
    educationQuality: 83,
    infrastructureQuality: 78,
    baseApproval: 49,
    socialShares: { workers: 24, middleClass: 27, business: 14, retirees: 15, youth: 12, farmers: 3, greens: 5 },
    totalSeats: 435,
    parties: [
      { id: 'us_prog', name: 'Caucus Progressista', shortName: 'PROG', color: '#0ea5e9', seats: 64, econAxis: -0.68, socialAxis: -0.75, greenAxis: 0.85, inCoalition: false, supportPct: 15.5 },
      { id: 'us_dem', name: 'Partito Democratico', shortName: 'DEM', color: '#2563eb', seats: 134, econAxis: -0.25, socialAxis: -0.45, greenAxis: 0.55, inCoalition: false, supportPct: 30.0 },
      { id: 'us_ind', name: 'Indipendenti & Centristi', shortName: 'IND', color: '#a855f7', seats: 11, econAxis: 0.15, socialAxis: -0.05, greenAxis: 0.1, inCoalition: false, supportPct: 3.5 },
      { id: 'us_gop', name: 'Partito Repubblicano', shortName: 'GOP', color: '#ef4444', seats: 164, econAxis: 0.72, socialAxis: 0.62, greenAxis: -0.45, inCoalition: true, supportPct: 36.5 },
      { id: 'us_free', name: 'Freedom Caucus / Populisti', shortName: 'FREE', color: '#b91c1c', seats: 62, econAxis: 0.86, socialAxis: 0.85, greenAxis: -0.75, inCoalition: true, supportPct: 14.5 },
    ],
    alliances: ['NATO', 'G7'],
    tradePartners: ['124', '484', '156', '276', '392', '826', '410', '380'],
    energyPartners: ['124', '484', '682', '578', '826'],
    militaryStrength: 99,
    hasNuclearActive: true,
    nextElectionDay: 306,
    electionCycleDays: 1460,
  },

  // 3. CINA
  '156': {
    capital: 'Pechino',
    lat: 39.9,
    lon: 116.4,
    color: '#ef4444',
    populationM: 1406.0,
    gdpB: 19450,
    gdpGrowthPct: 4.4,
    debtToGdpPct: 88.5,
    spreadBps: 92,
    inflationPct: 1.3,
    unemploymentPct: 5.1,
    energyDemandGW: 1080.0,
    plants: [
      { name: 'Impianti Carbone Shanxi & Mongolia Interna', type: 'coal', capacityGW: 470.0, lat: 38.2, lon: 112.1 },
      { name: 'Mega-Idroelettrico Tre Gole & Sichuan', type: 'hydro', capacityGW: 215.0, lat: 30.8, lon: 110.9 },
      { name: 'Parchi Solari Deserto Gobi & Qinghai', type: 'solar', capacityGW: 195.0, lat: 37.0, lon: 98.5 },
      { name: 'Eolico Costiero & Xinjiang', type: 'wind', capacityGW: 155.0, lat: 42.5, lon: 88.2 },
      { name: 'Reattori Nucleari Guangdong & Fujian', type: 'nuclear', capacityGW: 82.0, lat: 23.1, lon: 114.6 },
      { name: 'Centrali Gas Delta Yangtze', type: 'gas', capacityGW: 75.0, lat: 31.2, lon: 120.5 },
    ],
    endowment: {
      energy: 1.09,
      oilGas: 0.52,
      minerals: 1.56,
      agriculture: 1.02,
      manufacturing: 1.88,
      tech: 1.52,
      services: 1.05,
      defense: 1.58,
    },
    taxes: { incomeTax: 22, corporateTax: 25, vatTax: 13, energyExcise: 12, tariffs: 11, wealthTax: 1 },
    budget: { healthcare: 4.8, education: 4.1, infrastructure: 5.8, defense: 2.1, welfare: 7.2, researchGreen: 3.1, security: 2.6 },
    governmentType: 'Repubblica Popolare',
    leaderTitle: 'Presidente della RPC',
    stabilityPct: 79,
    unrestPct: 17,
    politicalCapital: 82,
    healthcareQuality: 74,
    educationQuality: 81,
    infrastructureQuality: 88,
    baseApproval: 66,
    socialShares: { workers: 29, middleClass: 25, business: 10, retirees: 13, youth: 11, farmers: 9, greens: 3 },
    totalSeats: 300,
    parties: [
      { id: 'cn_pcc_core', name: 'PCC — Direzione Centrale', shortName: 'PCC', color: '#dc2626', seats: 148, econAxis: -0.35, socialAxis: 0.65, greenAxis: 0.25, inCoalition: true, supportPct: 49.0 },
      { id: 'cn_pcc_tech', name: 'PCC — Blocco Tecnocratico & Industriale', shortName: 'TECH', color: '#f97316', seats: 68, econAxis: 0.25, socialAxis: 0.35, greenAxis: 0.45, inCoalition: true, supportPct: 22.5 },
      { id: 'cn_pcc_prov', name: 'Delegati Provinciali & Sviluppo', shortName: 'PROV', color: '#eab308', seats: 38, econAxis: 0.1, socialAxis: 0.4, greenAxis: -0.1, inCoalition: true, supportPct: 13.0 },
      { id: 'cn_ref', name: 'Lega Riformista di Mercato', shortName: 'RIF', color: '#38bdf8', seats: 28, econAxis: 0.58, socialAxis: -0.15, greenAxis: 0.2, inCoalition: false, supportPct: 9.5 },
      { id: 'cn_green', name: 'Fronte Civico & Ecologista', shortName: 'ECO', color: '#10b981', seats: 18, econAxis: -0.45, socialAxis: -0.35, greenAxis: 0.78, inCoalition: false, supportPct: 6.0 },
    ],
    alliances: ['BRICS+'],
    tradePartners: ['840', '276', '392', '410', '704', '036', '076', '643'],
    energyPartners: ['643', '682', '398', '036', '360', '634'],
    militaryStrength: 94,
    hasNuclearActive: true,
    nextElectionDay: 790,
    electionCycleDays: 1825,
  },

  // 4. GERMANIA
  '276': {
    capital: 'Berlino',
    lat: 52.5,
    lon: 13.4,
    color: '#f59e0b',
    populationM: 84.4,
    gdpB: 4680,
    gdpGrowthPct: 0.8,
    debtToGdpPct: 64.0,
    spreadBps: 0,
    inflationPct: 2.2,
    unemploymentPct: 3.6,
    energyDemandGW: 68.0,
    plants: [
      { name: 'Eolico Mare del Nord & Bassa Sassonia', type: 'wind', capacityGW: 24.5, lat: 53.8, lon: 8.6 },
      { name: 'Ciclo Combinato Renania & Baviera', type: 'gas', capacityGW: 21.0, lat: 49.4, lon: 10.6 },
      { name: 'Fotovoltaico Baviera & Baden', type: 'solar', capacityGW: 15.2, lat: 48.4, lon: 11.4 },
      { name: 'Termoelettrico Lusazia & Ruhr', type: 'coal', capacityGW: 10.8, lat: 51.4, lon: 14.1 },
      { name: 'Idroelettrico Alpi Bavaresi', type: 'hydro', capacityGW: 3.2, lat: 47.6, lon: 11.2 },
    ],
    endowment: {
      energy: 0.86,
      oilGas: 0.16,
      minerals: 0.62,
      agriculture: 0.98,
      manufacturing: 1.68,
      tech: 1.38,
      services: 1.32,
      defense: 1.24,
    },
    taxes: { incomeTax: 39, corporateTax: 29, vatTax: 19, energyExcise: 26, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 8.4, education: 4.9, infrastructure: 2.9, defense: 2.1, welfare: 16.0, researchGreen: 2.7, security: 1.8 },
    governmentType: 'Repubblica Federale Parlamentare',
    leaderTitle: 'Cancelliere Federale',
    stabilityPct: 76,
    unrestPct: 21,
    politicalCapital: 66,
    healthcareQuality: 85,
    educationQuality: 84,
    infrastructureQuality: 82,
    baseApproval: 52,
    socialShares: { workers: 24, middleClass: 28, business: 12, retirees: 18, youth: 9, farmers: 3, greens: 6 },
    totalSeats: 630,
    parties: [
      { id: 'de_linke', name: 'Die Linke / Sinistra', shortName: 'LINKE', color: '#be123c', seats: 48, econAxis: -0.82, socialAxis: -0.65, greenAxis: 0.65, inCoalition: false, supportPct: 7.5 },
      { id: 'de_gruene', name: 'Bündnis 90 / Die Grünen', shortName: 'GRÜNE', color: '#16a34a', seats: 84, econAxis: -0.35, socialAxis: -0.75, greenAxis: 0.95, inCoalition: false, supportPct: 13.5 },
      { id: 'de_spd', name: 'Partito Socialdemocratico (SPD)', shortName: 'SPD', color: '#dc2626', seats: 126, econAxis: -0.32, socialAxis: -0.35, greenAxis: 0.45, inCoalition: true, supportPct: 19.5 },
      { id: 'de_fdp', name: 'Liberali Democratici (FDP)', shortName: 'FDP', color: '#facc15', seats: 36, econAxis: 0.72, socialAxis: -0.25, greenAxis: 0.05, inCoalition: false, supportPct: 6.0 },
      { id: 'de_cdu', name: 'CDU / CSU Unione Cristiano-Democratica', shortName: 'CDU', color: '#1e293b', seats: 214, econAxis: 0.48, socialAxis: 0.42, greenAxis: -0.05, inCoalition: true, supportPct: 33.5 },
      { id: 'de_afd', name: 'Alternative für Deutschland', shortName: 'AfD', color: '#0284c7', seats: 122, econAxis: 0.68, socialAxis: 0.88, greenAxis: -0.78, inCoalition: false, supportPct: 20.0 },
    ],
    alliances: ['UE', 'NATO', 'G7'],
    tradePartners: ['840', '250', '528', '156', '380', '616', '040', '756'],
    energyPartners: ['578', '528', '250', '840', '634'],
    militaryStrength: 81,
    hasNuclearActive: false,
    nextElectionDay: 1180,
    electionCycleDays: 1460,
  },

  // 5. FRANCIA
  '250': {
    capital: 'Parigi',
    lat: 48.85,
    lon: 2.35,
    color: '#6366f1',
    populationM: 68.4,
    gdpB: 3210,
    gdpGrowthPct: 1.2,
    debtToGdpPct: 113.5,
    spreadBps: 74,
    inflationPct: 2.0,
    unemploymentPct: 7.4,
    energyDemandGW: 62.0,
    plants: [
      { name: 'Parco Nucleare Valle della Loira & Rodano', type: 'nuclear', capacityGW: 44.5, lat: 47.4, lon: 1.6 },
      { name: 'Idroelettrico Alpi Francesi & Pirenei', type: 'hydro', capacityGW: 12.2, lat: 45.4, lon: 6.2 },
      { name: 'Eolico Normandia & Bretagna', type: 'wind', capacityGW: 7.8, lat: 48.9, lon: -1.3 },
      { name: 'Solare Occitania & Provenza', type: 'solar', capacityGW: 6.1, lat: 43.8, lon: 4.2 },
      { name: 'Ciclo Combinato Gas Nord', type: 'gas', capacityGW: 4.8, lat: 50.2, lon: 3.1 },
    ],
    endowment: {
      energy: 1.28,
      oilGas: 0.14,
      minerals: 0.55,
      agriculture: 1.42,
      manufacturing: 1.22,
      tech: 1.32,
      services: 1.44,
      defense: 1.56,
    },
    taxes: { incomeTax: 38, corporateTax: 25, vatTax: 20, energyExcise: 22, tariffs: 4, wealthTax: 2.5 },
    budget: { healthcare: 8.6, education: 5.4, infrastructure: 2.8, defense: 2.1, welfare: 18.2, researchGreen: 2.4, security: 2.0 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 68,
    unrestPct: 31,
    politicalCapital: 58,
    healthcareQuality: 85,
    educationQuality: 82,
    infrastructureQuality: 85,
    baseApproval: 45,
    socialShares: { workers: 23, middleClass: 27, business: 10, retirees: 19, youth: 10, farmers: 5, greens: 6 },
    totalSeats: 577,
    parties: [
      { id: 'fr_lfi', name: 'La France Insoumise & Sinistra', shortName: 'LFI', color: '#dc2626', seats: 96, econAxis: -0.84, socialAxis: -0.7, greenAxis: 0.72, inCoalition: false, supportPct: 16.5 },
      { id: 'fr_ps', name: 'Partito Socialista & Ecologisti', shortName: 'PS-ECO', color: '#ec4899', seats: 88, econAxis: -0.42, socialAxis: -0.58, greenAxis: 0.78, inCoalition: false, supportPct: 15.2 },
      { id: 'fr_ren', name: 'Renaissance / Centro Liberale', shortName: 'ENS', color: '#f59e0b', seats: 168, econAxis: 0.35, socialAxis: -0.25, greenAxis: 0.25, inCoalition: true, supportPct: 26.8 },
      { id: 'fr_lr', name: 'Les Républicains', shortName: 'LR', color: '#2563eb', seats: 126, econAxis: 0.58, socialAxis: 0.45, greenAxis: -0.15, inCoalition: true, supportPct: 18.5 },
      { id: 'fr_rn', name: 'Rassemblement National', shortName: 'RN', color: '#1e3a8a', seats: 99, econAxis: 0.3, socialAxis: 0.85, greenAxis: -0.6, inCoalition: false, supportPct: 23.0 },
    ],
    alliances: ['UE', 'NATO', 'G7'],
    tradePartners: ['276', '380', '724', '056', '840', '826', '156', '756'],
    energyPartners: ['578', '012', '840', '634', '276', '380'],
    militaryStrength: 89,
    hasNuclearActive: true,
    nextElectionDay: 475,
    electionCycleDays: 1825,
  },

  // 6. REGNO UNITO
  '826': {
    capital: 'Londra',
    lat: 51.5,
    lon: -0.12,
    color: '#ec4899',
    populationM: 68.7,
    gdpB: 3640,
    gdpGrowthPct: 1.4,
    debtToGdpPct: 103.5,
    spreadBps: 88,
    inflationPct: 2.6,
    unemploymentPct: 4.3,
    energyDemandGW: 44.0,
    plants: [
      { name: 'Eolico Offshore Mare del Nord & Scozia', type: 'wind', capacityGW: 18.2, lat: 55.8, lon: -1.8 },
      { name: 'Ciclo Combinato Inghilterra & Galles', type: 'gas', capacityGW: 17.5, lat: 52.8, lon: -1.5 },
      { name: 'Reattori Nucleari Sizewell & Hinkley', type: 'nuclear', capacityGW: 7.6, lat: 51.2, lon: -3.1 },
      { name: 'Fotovoltaico Sud Inghilterra', type: 'solar', capacityGW: 4.2, lat: 50.9, lon: -1.2 },
      { name: 'Idroelettrico Highlands Scozzesi', type: 'hydro', capacityGW: 2.1, lat: 56.9, lon: -4.4 },
    ],
    endowment: {
      energy: 1.04,
      oilGas: 0.72,
      minerals: 0.54,
      agriculture: 0.85,
      manufacturing: 1.05,
      tech: 1.44,
      services: 1.72,
      defense: 1.54,
    },
    taxes: { incomeTax: 33, corporateTax: 25, vatTax: 20, energyExcise: 18, tariffs: 5, wealthTax: 1 },
    budget: { healthcare: 8.9, education: 5.1, infrastructure: 2.4, defense: 2.4, welfare: 12.6, researchGreen: 2.1, security: 1.9 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 75,
    unrestPct: 22,
    politicalCapital: 72,
    healthcareQuality: 78,
    educationQuality: 85,
    infrastructureQuality: 80,
    baseApproval: 50,
    socialShares: { workers: 23, middleClass: 28, business: 13, retirees: 17, youth: 11, farmers: 2, greens: 6 },
    totalSeats: 650,
    parties: [
      { id: 'uk_green', name: 'Green Party', shortName: 'GRN', color: '#10b981', seats: 14, econAxis: -0.68, socialAxis: -0.75, greenAxis: 0.95, inCoalition: false, supportPct: 6.8 },
      { id: 'uk_lab', name: 'Labour Party', shortName: 'LAB', color: '#e11d48', seats: 382, econAxis: -0.32, socialAxis: -0.45, greenAxis: 0.58, inCoalition: true, supportPct: 37.5 },
      { id: 'uk_ld', name: 'Liberal Democrats', shortName: 'LD', color: '#f59e0b', seats: 74, econAxis: 0.15, socialAxis: -0.5, greenAxis: 0.45, inCoalition: false, supportPct: 13.5 },
      { id: 'uk_con', name: 'Conservative Party', shortName: 'CON', color: '#2563eb', seats: 136, econAxis: 0.65, socialAxis: 0.48, greenAxis: -0.2, inCoalition: false, supportPct: 24.8 },
      { id: 'uk_ref', name: 'Reform UK', shortName: 'REF', color: '#06b6d4', seats: 44, econAxis: 0.78, socialAxis: 0.82, greenAxis: -0.72, inCoalition: false, supportPct: 17.4 },
    ],
    alliances: ['NATO', 'G7'],
    tradePartners: ['840', '276', '528', '250', '372', '156', '380'],
    energyPartners: ['578', '840', '634', '250', '528'],
    militaryStrength: 88,
    hasNuclearActive: true,
    nextElectionDay: 1280,
    electionCycleDays: 1825,
  },

  // 7. SPAGNA
  '724': {
    capital: 'Madrid',
    lat: 40.4,
    lon: -3.7,
    color: '#eab308',
    populationM: 48.8,
    gdpB: 1760,
    gdpGrowthPct: 2.3,
    debtToGdpPct: 104.0,
    spreadBps: 76,
    inflationPct: 2.4,
    unemploymentPct: 10.8,
    energyDemandGW: 34.0,
    plants: [
      { name: 'Solare Andalusia & Estremadura', type: 'solar', capacityGW: 11.2, lat: 37.6, lon: -5.1 },
      { name: 'Eolico Galizia & Castiglia', type: 'wind', capacityGW: 10.6, lat: 42.3, lon: -6.5 },
      { name: 'Ciclo Combinato Catalogna & Valencia', type: 'gas', capacityGW: 8.4, lat: 40.9, lon: 0.4 },
      { name: 'Nucleare Almaraz & Ascó', type: 'nuclear', capacityGW: 6.5, lat: 39.8, lon: -5.6 },
      { name: 'Idroelettrico Duero & Pirenei', type: 'hydro', capacityGW: 4.5, lat: 41.7, lon: -6.1 },
    ],
    endowment: { energy: 1.18, oilGas: 0.14, minerals: 0.65, agriculture: 1.38, manufacturing: 1.12, tech: 1.02, services: 1.46, defense: 0.96 },
    taxes: { incomeTax: 34, corporateTax: 25, vatTax: 21, energyExcise: 18, tariffs: 4, wealthTax: 2 },
    budget: { healthcare: 7.4, education: 4.6, infrastructure: 2.8, defense: 1.4, welfare: 15.2, researchGreen: 2.0, security: 1.9 },
    governmentType: 'Monarchia Parlamentare',
    leaderTitle: 'Presidente del Governo',
    stabilityPct: 71,
    unrestPct: 24,
    politicalCapital: 60,
    healthcareQuality: 83,
    educationQuality: 78,
    infrastructureQuality: 84,
    baseApproval: 50,
    socialShares: { workers: 24, middleClass: 25, business: 10, retirees: 18, youth: 11, farmers: 6, greens: 6 },
    totalSeats: 350,
    parties: [
      { id: 'es_sum', name: 'Sumar / Sinistra Verde', shortName: 'SUM', color: '#ec4899', seats: 38, econAxis: -0.78, socialAxis: -0.75, greenAxis: 0.88, inCoalition: true, supportPct: 11.2 },
      { id: 'es_psoe', name: 'Partito Socialista (PSOE)', shortName: 'PSOE', color: '#ef4444', seats: 124, econAxis: -0.4, socialAxis: -0.52, greenAxis: 0.62, inCoalition: true, supportPct: 31.8 },
      { id: 'es_reg', name: 'Gruppi Regionali & Autonomisti', shortName: 'REG', color: '#14b8a6', seats: 26, econAxis: -0.1, socialAxis: -0.15, greenAxis: 0.25, inCoalition: true, supportPct: 7.5 },
      { id: 'es_pp', name: 'Partido Popular', shortName: 'PP', color: '#2563eb', seats: 128, econAxis: 0.55, socialAxis: 0.42, greenAxis: -0.15, inCoalition: false, supportPct: 34.5 },
      { id: 'es_vox', name: 'Vox', shortName: 'VOX', color: '#16a34a', seats: 34, econAxis: 0.72, socialAxis: 0.86, greenAxis: -0.68, inCoalition: false, supportPct: 15.0 },
    ],
    alliances: ['UE', 'NATO'],
    tradePartners: ['250', '276', '380', '620', '826', '840', '504'],
    energyPartners: ['012', '840', '566', '250', '620'],
    militaryStrength: 71,
    hasNuclearActive: true,
    nextElectionDay: 560,
    electionCycleDays: 1460,
  },

  // 8. POLONIA
  '616': {
    capital: 'Varsavia',
    lat: 52.2,
    lon: 21.0,
    color: '#fb7185',
    populationM: 37.5,
    gdpB: 920,
    gdpGrowthPct: 3.2,
    debtToGdpPct: 55.0,
    spreadBps: 145,
    inflationPct: 3.4,
    unemploymentPct: 3.2,
    energyDemandGW: 24.0,
    plants: [
      { name: 'Centrali Carbone Bełchatów & Slesia', type: 'coal', capacityGW: 13.4, lat: 51.2, lon: 19.3 },
      { name: 'Eolico Baltico & Pomerania', type: 'wind', capacityGW: 5.8, lat: 54.4, lon: 17.6 },
      { name: 'Fotovoltaico Polonia Centrale', type: 'solar', capacityGW: 4.4, lat: 52.1, lon: 18.4 },
      { name: 'Ciclo Combinato Gas Mazovia', type: 'gas', capacityGW: 3.2, lat: 52.4, lon: 20.6 },
    ],
    endowment: { energy: 0.94, oilGas: 0.25, minerals: 1.08, agriculture: 1.32, manufacturing: 1.34, tech: 1.05, services: 1.12, defense: 1.28 },
    taxes: { incomeTax: 26, corporateTax: 19, vatTax: 23, energyExcise: 18, tariffs: 4, wealthTax: 0 },
    budget: { healthcare: 5.8, education: 4.8, infrastructure: 3.6, defense: 4.1, welfare: 13.0, researchGreen: 1.6, security: 2.1 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 76,
    unrestPct: 19,
    politicalCapital: 68,
    healthcareQuality: 71,
    educationQuality: 79,
    infrastructureQuality: 76,
    baseApproval: 54,
    socialShares: { workers: 26, middleClass: 25, business: 11, retirees: 16, youth: 10, farmers: 8, greens: 4 },
    totalSeats: 460,
    parties: [
      { id: 'pl_lew', name: 'Lewica (Sinistra)', shortName: 'LEW', color: '#e11d48', seats: 30, econAxis: -0.68, socialAxis: -0.68, greenAxis: 0.7, inCoalition: true, supportPct: 8.6 },
      { id: 'pl_ko', name: 'Coalizione Civica (KO)', shortName: 'KO', color: '#f97316', seats: 162, econAxis: 0.2, socialAxis: -0.35, greenAxis: 0.4, inCoalition: true, supportPct: 33.2 },
      { id: 'pl_td', name: 'Terza Via (Centro-Agrario)', shortName: 'TD', color: '#eab308', seats: 62, econAxis: 0.28, socialAxis: 0.15, greenAxis: 0.2, inCoalition: true, supportPct: 12.8 },
      { id: 'pl_pis', name: 'Diritto e Giustizia (PiS)', shortName: 'PiS', color: '#1d4ed8', seats: 182, econAxis: -0.15, socialAxis: 0.82, greenAxis: -0.45, inCoalition: false, supportPct: 33.8 },
      { id: 'pl_kon', name: 'Konfederacja', shortName: 'KON', color: '#0f172a', seats: 24, econAxis: 0.88, socialAxis: 0.85, greenAxis: -0.75, inCoalition: false, supportPct: 11.6 },
    ],
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '203', '250', '380', '528', '826', '804'],
    energyPartners: ['578', '840', '634', '276', '752'],
    militaryStrength: 78,
    hasNuclearActive: false,
    nextElectionDay: 650,
    electionCycleDays: 1460,
  },

  // 9. PAESI BASSI
  '528': {
    capital: 'Amsterdam',
    lat: 52.37,
    lon: 4.9,
    color: '#fb923c',
    populationM: 18.0,
    gdpB: 1220,
    gdpGrowthPct: 1.5,
    debtToGdpPct: 48.0,
    spreadBps: 24,
    inflationPct: 2.5,
    unemploymentPct: 3.7,
    energyDemandGW: 18.0,
    plantMix: [
      { type: 'gas', share: 0.42, label: 'Ciclo Combinato Rotterdam & Eemshaven', dLat: -0.4, dLon: -0.4 },
      { type: 'wind', share: 0.34, label: 'Eolico Offshore Mare del Nord', dLat: 0.6, dLon: -0.6 },
      { type: 'solar', share: 0.19, label: 'Solare Brabante & Zelanda', dLat: -0.7, dLon: 0.5 },
      { type: 'nuclear', share: 0.05, label: 'Reattore Borssele', dLat: -0.9, dLon: -1.1 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 1.05, oilGas: 0.55, minerals: 0.42, agriculture: 1.55, manufacturing: 1.24, tech: 1.62, services: 1.65, defense: 0.94 },
    taxes: { incomeTax: 37, corporateTax: 25, vatTax: 21, energyExcise: 24, tariffs: 4, wealthTax: 2 },
    budget: { healthcare: 8.2, education: 5.2, infrastructure: 3.1, defense: 2.0, welfare: 13.8, researchGreen: 2.5, security: 1.8 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 78,
    unrestPct: 16,
    politicalCapital: 64,
    healthcareQuality: 87,
    educationQuality: 86,
    infrastructureQuality: 89,
    baseApproval: 52,
    socialShares: { workers: 21, middleClass: 30, business: 14, retirees: 16, youth: 10, farmers: 3, greens: 6 },
    totalSeats: 150,
    partyArchetype: 'eu_center_right',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '056', '826', '250', '840', '156', '380'],
    energyPartners: ['578', '840', '826', '276'],
    militaryStrength: 62,
    hasNuclearActive: true,
    nextElectionDay: 680,
    electionCycleDays: 1460,
  },

  // 10. BELGIO
  '056': {
    capital: 'Bruxelles',
    lat: 50.85,
    lon: 4.35,
    color: '#fde047',
    populationM: 11.8,
    gdpB: 670,
    gdpGrowthPct: 1.2,
    debtToGdpPct: 106.5,
    spreadBps: 56,
    inflationPct: 2.4,
    unemploymentPct: 5.5,
    energyDemandGW: 13.0,
    plantMix: [
      { type: 'nuclear', share: 0.36, label: 'Nucleare Doel & Tihange', dLat: 0.3, dLon: 0.1 },
      { type: 'gas', share: 0.32, label: 'Gas Fiandre & Vallonia', dLat: -0.3, dLon: 0.4 },
      { type: 'wind', share: 0.21, label: 'Eolico Offshore Ostenda', dLat: 0.4, dLon: -1.1 },
      { type: 'solar', share: 0.11, label: 'Fotovoltaico Anversa', dLat: 0.2, dLon: 0.5 },
    ],
    reserveTarget: 1.09,
    endowment: { energy: 0.98, oilGas: 0.12, minerals: 0.5, agriculture: 1.08, manufacturing: 1.28, tech: 1.26, services: 1.54, defense: 0.88 },
    taxes: { incomeTax: 41, corporateTax: 25, vatTax: 21, energyExcise: 21, tariffs: 4, wealthTax: 1.5 },
    budget: { healthcare: 8.5, education: 5.8, infrastructure: 2.7, defense: 1.4, welfare: 16.8, researchGreen: 2.2, security: 1.8 },
    governmentType: 'Monarchia Federale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 73,
    unrestPct: 22,
    politicalCapital: 58,
    healthcareQuality: 85,
    educationQuality: 84,
    infrastructureQuality: 84,
    baseApproval: 50,
    socialShares: { workers: 23, middleClass: 29, business: 12, retirees: 17, youth: 10, farmers: 3, greens: 6 },
    totalSeats: 150,
    partyArchetype: 'eu_center_right',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '250', '528', '826', '840', '380'],
    energyPartners: ['250', '578', '528', '634'],
    militaryStrength: 51,
    hasNuclearActive: true,
    nextElectionDay: 1120,
    electionCycleDays: 1825,
  },

  // 11. SVEZIA
  '752': {
    capital: 'Stoccolma',
    lat: 59.33,
    lon: 18.07,
    color: '#0ea5e9',
    populationM: 10.6,
    gdpB: 635,
    gdpGrowthPct: 1.7,
    debtToGdpPct: 33.5,
    spreadBps: 18,
    inflationPct: 2.0,
    unemploymentPct: 7.6,
    energyDemandGW: 22.0,
    plantMix: [
      { type: 'hydro', share: 0.42, label: 'Idroelettrico Norrland', dLat: 4.2, dLon: -1.5 },
      { type: 'nuclear', share: 0.30, label: 'Nucleare Forsmark & Ringhals', dLat: 0.8, dLon: -0.2 },
      { type: 'wind', share: 0.24, label: 'Eolico Baltico & Gotland', dLat: -1.5, dLon: 0.4 },
      { type: 'solar', share: 0.04, label: 'Solare Scania', dLat: -3.2, dLon: -3.5 },
    ],
    reserveTarget: 1.24,
    endowment: { energy: 1.38, oilGas: 0.12, minerals: 1.44, agriculture: 0.94, manufacturing: 1.42, tech: 1.56, services: 1.48, defense: 1.38 },
    taxes: { incomeTax: 40, corporateTax: 21, vatTax: 25, energyExcise: 26, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 8.8, education: 6.4, infrastructure: 3.1, defense: 2.4, welfare: 15.0, researchGreen: 3.2, security: 2.0 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 83,
    unrestPct: 14,
    politicalCapital: 70,
    healthcareQuality: 88,
    educationQuality: 88,
    infrastructureQuality: 87,
    baseApproval: 56,
    socialShares: { workers: 22, middleClass: 30, business: 12, retirees: 16, youth: 10, farmers: 2, greens: 8 },
    totalSeats: 349,
    partyArchetype: 'nordic_coalition',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '578', '208', '246', '528', '840'],
    energyPartners: ['578', '246', '208', '276'],
    militaryStrength: 68,
    hasNuclearActive: true,
    nextElectionDay: 255,
    electionCycleDays: 1460,
  },

  // 12. NORVEGIA
  '578': {
    capital: 'Oslo',
    lat: 59.91,
    lon: 10.75,
    color: '#0284c7',
    populationM: 5.6,
    gdpB: 530,
    gdpGrowthPct: 1.8,
    debtToGdpPct: 41.0,
    spreadBps: 15,
    inflationPct: 2.3,
    unemploymentPct: 3.8,
    energyDemandGW: 19.0,
    plantMix: [
      { type: 'hydro', share: 0.84, label: 'Sistema Idroelettrico Fiordi', dLat: 1.5, dLon: -2.8 },
      { type: 'wind', share: 0.14, label: 'Eolico Mare di Norvegia', dLat: 3.2, dLon: -0.6 },
      { type: 'gas', share: 0.02, label: 'Turbine Gas Piattaforme', dLat: 0.4, dLon: -4.2 },
    ],
    reserveTarget: 1.32,
    endowment: { energy: 1.62, oilGas: 2.35, minerals: 1.12, agriculture: 0.78, manufacturing: 1.05, tech: 1.24, services: 1.48, defense: 1.04 },
    taxes: { incomeTax: 36, corporateTax: 22, vatTax: 25, energyExcise: 22, tariffs: 3, wealthTax: 3 },
    budget: { healthcare: 8.6, education: 6.2, infrastructure: 3.4, defense: 2.3, welfare: 15.2, researchGreen: 2.8, security: 1.6 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 89,
    unrestPct: 9,
    politicalCapital: 76,
    healthcareQuality: 91,
    educationQuality: 89,
    infrastructureQuality: 88,
    baseApproval: 62,
    socialShares: { workers: 21, middleClass: 31, business: 12, retirees: 16, youth: 10, farmers: 2, greens: 8 },
    totalSeats: 169,
    partyArchetype: 'nordic_coalition',
    alliances: ['NATO'],
    tradePartners: ['276', '826', '752', '528', '250', '380'],
    energyPartners: ['276', '826', '250', '380', '752'],
    militaryStrength: 61,
    hasNuclearActive: false,
    nextElectionDay: 1340,
    electionCycleDays: 1460,
  },

  // 13. SVIZZERA
  '756': {
    capital: 'Berna',
    lat: 46.95,
    lon: 7.45,
    color: '#f43f5e',
    populationM: 9.0,
    gdpB: 960,
    gdpGrowthPct: 1.6,
    debtToGdpPct: 37.5,
    spreadBps: 8,
    inflationPct: 1.3,
    unemploymentPct: 2.4,
    energyDemandGW: 10.2,
    plantMix: [
      { type: 'hydro', share: 0.58, label: 'Idroelettrico Vallese & Grigioni', dLat: -0.5, dLon: 1.1 },
      { type: 'nuclear', share: 0.28, label: 'Nucleare Leibstadt & Gösgen', dLat: 0.6, dLon: 0.7 },
      { type: 'solar', share: 0.14, label: 'Fotovoltaico Altopiano', dLat: 0.2, dLon: 0.2 },
    ],
    reserveTarget: 1.18,
    endowment: { energy: 1.22, oilGas: 0.08, minerals: 0.48, agriculture: 0.88, manufacturing: 1.52, tech: 1.68, services: 1.85, defense: 0.96 },
    taxes: { incomeTax: 24, corporateTax: 15, vatTax: 8, energyExcise: 18, tariffs: 2, wealthTax: 2.5 },
    budget: { healthcare: 7.5, education: 5.5, infrastructure: 3.2, defense: 0.9, welfare: 11.8, researchGreen: 3.1, security: 1.5 },
    governmentType: 'Confederazione Direttoriale',
    leaderTitle: 'Presidente della Confederazione',
    stabilityPct: 93,
    unrestPct: 6,
    politicalCapital: 80,
    healthcareQuality: 93,
    educationQuality: 92,
    infrastructureQuality: 94,
    baseApproval: 68,
    socialShares: { workers: 19, middleClass: 32, business: 16, retirees: 16, youth: 9, farmers: 2, greens: 6 },
    totalSeats: 200,
    partyArchetype: 'eu_center_right',
    alliances: [],
    tradePartners: ['276', '840', '380', '250', '156', '826', '040'],
    energyPartners: ['250', '276', '380', '040', '578'],
    militaryStrength: 56,
    hasNuclearActive: true,
    nextElectionDay: 655,
    electionCycleDays: 1460,
  },

  // 14. AUSTRIA
  '040': {
    capital: 'Vienna',
    lat: 48.2,
    lon: 16.37,
    color: '#fb7185',
    populationM: 9.2,
    gdpB: 545,
    gdpGrowthPct: 1.1,
    debtToGdpPct: 79.0,
    spreadBps: 42,
    inflationPct: 2.5,
    unemploymentPct: 5.1,
    energyDemandGW: 10.5,
    plantMix: [
      { type: 'hydro', share: 0.58, label: 'Idroelettrico Danubio & Tirolo', dLat: -0.8, dLon: -3.2 },
      { type: 'gas', share: 0.20, label: 'Gas Vienna & Stiria', dLat: -0.4, dLon: -0.6 },
      { type: 'wind', share: 0.13, label: 'Eolico Burgenland', dLat: -0.3, dLon: 0.5 },
      { type: 'solar', share: 0.09, label: 'Solare Carinzia', dLat: -1.4, dLon: -2.0 },
    ],
    reserveTarget: 1.14,
    endowment: { energy: 1.16, oilGas: 0.22, minerals: 0.72, agriculture: 1.08, manufacturing: 1.38, tech: 1.24, services: 1.44, defense: 0.82 },
    taxes: { incomeTax: 37, corporateTax: 23, vatTax: 20, energyExcise: 20, tariffs: 4, wealthTax: 0.5 },
    budget: { healthcare: 8.2, education: 5.1, infrastructure: 2.9, defense: 1.1, welfare: 16.5, researchGreen: 2.4, security: 1.7 },
    governmentType: 'Repubblica Federale Parlamentare',
    leaderTitle: 'Cancelliere Federale',
    stabilityPct: 79,
    unrestPct: 16,
    politicalCapital: 62,
    healthcareQuality: 86,
    educationQuality: 83,
    infrastructureQuality: 86,
    baseApproval: 51,
    socialShares: { workers: 23, middleClass: 29, business: 12, retirees: 18, youth: 9, farmers: 4, greens: 5 },
    totalSeats: 183,
    partyArchetype: 'eu_center_right',
    alliances: ['UE'],
    tradePartners: ['276', '380', '756', '840', '203', '348'],
    energyPartners: ['276', '380', '578', '756'],
    militaryStrength: 46,
    hasNuclearActive: false,
    nextElectionDay: 1365,
    electionCycleDays: 1825,
  },

  // 15. GRECIA
  '300': {
    capital: 'Atene',
    lat: 37.98,
    lon: 23.73,
    color: '#38bdf8',
    populationM: 10.3,
    gdpB: 262,
    gdpGrowthPct: 2.1,
    debtToGdpPct: 152.0,
    spreadBps: 105,
    inflationPct: 2.6,
    unemploymentPct: 9.6,
    energyDemandGW: 8.8,
    plantMix: [
      { type: 'gas', share: 0.36, label: 'Ciclo Combinato Attica & Corinto', dLat: 0.1, dLon: -0.7 },
      { type: 'solar', share: 0.28, label: 'Solare Tessaglia & Peloponneso', dLat: 1.3, dLon: -1.4 },
      { type: 'wind', share: 0.24, label: 'Eolico Egeo & Creta', dLat: -2.4, dLon: 1.2 },
      { type: 'hydro', share: 0.12, label: 'Idroelettrico Epiro', dLat: 1.6, dLon: -2.7 },
    ],
    reserveTarget: 1.1,
    endowment: { energy: 1.02, oilGas: 0.18, minerals: 0.78, agriculture: 1.26, manufacturing: 0.88, tech: 0.86, services: 1.54, defense: 1.02 },
    taxes: { incomeTax: 33, corporateTax: 22, vatTax: 24, energyExcise: 22, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 6.1, education: 4.1, infrastructure: 2.5, defense: 3.1, welfare: 14.8, researchGreen: 1.4, security: 2.1 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 72,
    unrestPct: 25,
    politicalCapital: 66,
    healthcareQuality: 74,
    educationQuality: 73,
    infrastructureQuality: 72,
    baseApproval: 51,
    socialShares: { workers: 23, middleClass: 25, business: 12, retirees: 20, youth: 9, farmers: 7, greens: 4 },
    totalSeats: 300,
    partyArchetype: 'eu_center_right',
    alliances: ['UE', 'NATO'],
    tradePartners: ['380', '276', '100', '250', '724', '840'],
    energyPartners: ['012', '840', '818', '380', '634'],
    militaryStrength: 65,
    hasNuclearActive: false,
    nextElectionDay: 540,
    electionCycleDays: 1460,
  },

  // 16. PORTOGALLO
  '620': {
    capital: 'Lisbona',
    lat: 38.72,
    lon: -9.14,
    color: '#16a34a',
    populationM: 10.6,
    gdpB: 310,
    gdpGrowthPct: 1.9,
    debtToGdpPct: 95.0,
    spreadBps: 58,
    inflationPct: 2.3,
    unemploymentPct: 6.3,
    energyDemandGW: 8.4,
    plantMix: [
      { type: 'wind', share: 0.34, label: 'Eolico Costa Atlantica', dLat: 1.6, dLon: 0.6 },
      { type: 'hydro', share: 0.30, label: 'Idroelettrico Douro & Tago', dLat: 2.4, dLon: 1.4 },
      { type: 'solar', share: 0.21, label: 'Solare Alentejo & Algarve', dLat: -0.9, dLon: 1.2 },
      { type: 'gas', share: 0.15, label: 'Gas Sines', dLat: -0.8, dLon: 0.3 },
    ],
    reserveTarget: 1.15,
    endowment: { energy: 1.16, oilGas: 0.1, minerals: 0.84, agriculture: 1.18, manufacturing: 1.04, tech: 1.06, services: 1.42, defense: 0.8 },
    taxes: { incomeTax: 34, corporateTax: 21, vatTax: 23, energyExcise: 20, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 7.2, education: 4.7, infrastructure: 2.4, defense: 1.5, welfare: 14.5, researchGreen: 1.9, security: 1.7 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 76,
    unrestPct: 18,
    politicalCapital: 62,
    healthcareQuality: 80,
    educationQuality: 78,
    infrastructureQuality: 80,
    baseApproval: 52,
    socialShares: { workers: 24, middleClass: 25, business: 10, retirees: 19, youth: 10, farmers: 6, greens: 6 },
    totalSeats: 230,
    partyArchetype: 'eu_center_right',
    alliances: ['UE', 'NATO'],
    tradePartners: ['724', '250', '276', '826', '840', '380'],
    energyPartners: ['724', '840', '566', '012'],
    militaryStrength: 48,
    hasNuclearActive: false,
    nextElectionDay: 820,
    electionCycleDays: 1460,
  },

  // 17. FINLANDIA
  '246': {
    capital: 'Helsinki',
    lat: 60.17,
    lon: 24.94,
    color: '#60a5fa',
    populationM: 5.6,
    gdpB: 315,
    gdpGrowthPct: 1.4,
    debtToGdpPct: 78.0,
    spreadBps: 44,
    inflationPct: 1.9,
    unemploymentPct: 7.8,
    energyDemandGW: 13.5,
    plantMix: [
      { type: 'nuclear', share: 0.42, label: 'Nucleare Olkiluoto & Loviisa', dLat: 1.1, dLon: -3.2 },
      { type: 'wind', share: 0.28, label: 'Eolico Ostrobotnia', dLat: 3.6, dLon: -1.8 },
      { type: 'hydro', share: 0.24, label: 'Idroelettrico Lapponia', dLat: 6.0, dLon: 0.5 },
      { type: 'gas', share: 0.06, label: 'Cogenerazione Helsinki', dLat: 0.2, dLon: 0.1 },
    ],
    reserveTarget: 1.18,
    endowment: { energy: 1.24, oilGas: 0.1, minerals: 1.18, agriculture: 0.85, manufacturing: 1.32, tech: 1.54, services: 1.38, defense: 1.18 },
    taxes: { incomeTax: 39, corporateTax: 20, vatTax: 25, energyExcise: 24, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 8.2, education: 6.3, infrastructure: 2.9, defense: 2.5, welfare: 16.5, researchGreen: 2.9, security: 1.8 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 85,
    unrestPct: 12,
    politicalCapital: 70,
    healthcareQuality: 88,
    educationQuality: 92,
    infrastructureQuality: 87,
    baseApproval: 57,
    socialShares: { workers: 22, middleClass: 29, business: 12, retirees: 18, youth: 9, farmers: 3, greens: 7 },
    totalSeats: 200,
    partyArchetype: 'nordic_coalition',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '752', '528', '840', '156', '233'],
    energyPartners: ['752', '578', '840', '233'],
    militaryStrength: 65,
    hasNuclearActive: true,
    nextElectionDay: 460,
    electionCycleDays: 1460,
  },

  // 18. DANIMARCA
  '208': {
    capital: 'Copenaghen',
    lat: 55.68,
    lon: 12.57,
    color: '#ef4444',
    populationM: 6.0,
    gdpB: 430,
    gdpGrowthPct: 2.1,
    debtToGdpPct: 29.0,
    spreadBps: 16,
    inflationPct: 2.0,
    unemploymentPct: 4.8,
    energyDemandGW: 6.6,
    plantMix: [
      { type: 'wind', share: 0.64, label: 'Eolico Offshore Jutland & Baltico', dLat: 0.4, dLon: -3.5 },
      { type: 'solar', share: 0.22, label: 'Solare Zelanda & Fionia', dLat: -0.2, dLon: -1.8 },
      { type: 'gas', share: 0.14, label: 'Cogenerazione Copenaghen', dLat: 0.0, dLon: -0.1 },
    ],
    reserveTarget: 1.2,
    endowment: { energy: 1.26, oilGas: 0.62, minerals: 0.42, agriculture: 1.48, manufacturing: 1.38, tech: 1.48, services: 1.56, defense: 1.02 },
    taxes: { incomeTax: 43, corporateTax: 22, vatTax: 25, energyExcise: 26, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 8.8, education: 6.5, infrastructure: 2.9, defense: 2.4, welfare: 16.0, researchGreen: 3.1, security: 1.7 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 88,
    unrestPct: 10,
    politicalCapital: 74,
    healthcareQuality: 90,
    educationQuality: 90,
    infrastructureQuality: 89,
    baseApproval: 60,
    socialShares: { workers: 21, middleClass: 30, business: 13, retirees: 16, youth: 10, farmers: 2, greens: 8 },
    totalSeats: 179,
    partyArchetype: 'nordic_coalition',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '752', '840', '528', '578', '826'],
    energyPartners: ['578', '752', '276', '826'],
    militaryStrength: 55,
    hasNuclearActive: false,
    nextElectionDay: 300,
    electionCycleDays: 1460,
  },

  // 19. IRLANDA
  '372': {
    capital: 'Dublino',
    lat: 53.35,
    lon: -6.26,
    color: '#22c55e',
    populationM: 5.4,
    gdpB: 585,
    gdpGrowthPct: 2.9,
    debtToGdpPct: 42.0,
    spreadBps: 34,
    inflationPct: 2.1,
    unemploymentPct: 4.4,
    energyDemandGW: 6.5,
    plantMix: [
      { type: 'gas', share: 0.48, label: 'Ciclo Combinato Dublino & Cork', dLat: -1.4, dLon: -2.0 },
      { type: 'wind', share: 0.42, label: 'Eolico Atlantico Occidentale', dLat: 0.3, dLon: -2.8 },
      { type: 'solar', share: 0.10, label: 'Fotovoltaico Leinster', dLat: -0.6, dLon: -0.4 },
    ],
    reserveTarget: 1.08,
    endowment: { energy: 0.96, oilGas: 0.24, minerals: 0.56, agriculture: 1.46, manufacturing: 1.38, tech: 1.72, services: 1.74, defense: 0.62 },
    taxes: { incomeTax: 31, corporateTax: 15, vatTax: 23, energyExcise: 20, tariffs: 4, wealthTax: 0.5 },
    budget: { healthcare: 6.8, education: 4.5, infrastructure: 2.8, defense: 0.6, welfare: 10.5, researchGreen: 2.0, security: 1.5 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Taoiseach',
    stabilityPct: 83,
    unrestPct: 14,
    politicalCapital: 68,
    healthcareQuality: 81,
    educationQuality: 85,
    infrastructureQuality: 80,
    baseApproval: 56,
    socialShares: { workers: 21, middleClass: 30, business: 15, retirees: 12, youth: 13, farmers: 4, greens: 5 },
    totalSeats: 174,
    partyArchetype: 'eu_center_right',
    alliances: ['UE'],
    tradePartners: ['840', '826', '276', '056', '528', '250'],
    energyPartners: ['826', '578', '250', '840'],
    militaryStrength: 34,
    hasNuclearActive: false,
    nextElectionDay: 1420,
    electionCycleDays: 1825,
  },

  // 20. UNGHERIA
  '348': {
    capital: 'Budapest',
    lat: 47.5,
    lon: 19.04,
    color: '#15803d',
    populationM: 9.5,
    gdpB: 235,
    gdpGrowthPct: 2.2,
    debtToGdpPct: 73.5,
    spreadBps: 210,
    inflationPct: 3.9,
    unemploymentPct: 4.4,
    energyDemandGW: 6.8,
    plantMix: [
      { type: 'nuclear', share: 0.44, label: 'Centrale Nucleare Paks', dLat: -0.9, dLon: -0.2 },
      { type: 'solar', share: 0.28, label: 'Solare Grande Pianura', dLat: -0.6, dLon: 1.4 },
      { type: 'gas', share: 0.28, label: 'Ciclo Combinato Dunamenti', dLat: -0.2, dLon: -0.1 },
    ],
    reserveTarget: 1.07,
    endowment: { energy: 0.94, oilGas: 0.22, minerals: 0.56, agriculture: 1.38, manufacturing: 1.32, tech: 1.04, services: 1.06, defense: 0.86 },
    taxes: { incomeTax: 18, corporateTax: 10, vatTax: 27, energyExcise: 17, tariffs: 4, wealthTax: 0 },
    budget: { healthcare: 5.5, education: 4.5, infrastructure: 3.2, defense: 2.1, welfare: 12.2, researchGreen: 1.5, security: 2.2 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 73,
    unrestPct: 24,
    politicalCapital: 72,
    healthcareQuality: 69,
    educationQuality: 74,
    infrastructureQuality: 74,
    baseApproval: 52,
    socialShares: { workers: 26, middleClass: 24, business: 11, retirees: 18, youth: 9, farmers: 8, greens: 4 },
    totalSeats: 199,
    parties: [
      { id: 'hu_dk', name: 'Coalizione Democratica', shortName: 'DK', color: '#2563eb', seats: 18, econAxis: -0.45, socialAxis: -0.55, greenAxis: 0.45, inCoalition: false, supportPct: 9.2 },
      { id: 'hu_tisza', name: 'Tisza / Riformisti Europei', shortName: 'TISZA', color: '#0ea5e9', seats: 54, econAxis: 0.2, socialAxis: -0.15, greenAxis: 0.35, inCoalition: false, supportPct: 33.0 },
      { id: 'hu_mom', name: 'Momentum & Verdi', shortName: 'MOM', color: '#10b981', seats: 10, econAxis: -0.15, socialAxis: -0.65, greenAxis: 0.82, inCoalition: false, supportPct: 5.4 },
      { id: 'hu_fid', name: 'Fidesz — Unione Civica', shortName: 'FIDESZ', color: '#f97316', seats: 108, econAxis: 0.38, socialAxis: 0.88, greenAxis: -0.35, inCoalition: true, supportPct: 45.2 },
      { id: 'hu_mh', name: 'Mi Hazánk (Patria Nostra)', shortName: 'MH', color: '#15803d', seats: 9, econAxis: 0.55, socialAxis: 0.92, greenAxis: -0.55, inCoalition: false, supportPct: 7.2 },
    ],
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '040', '642', '380', '703', '156'],
    energyPartners: ['643', '040', '642', '703'],
    militaryStrength: 49,
    hasNuclearActive: true,
    nextElectionDay: 102,
    electionCycleDays: 1460,
  },

  // 21. ROMANIA
  '642': {
    capital: 'Bucarest',
    lat: 44.43,
    lon: 26.1,
    color: '#facc15',
    populationM: 18.9,
    gdpB: 395,
    gdpGrowthPct: 2.8,
    debtToGdpPct: 53.5,
    spreadBps: 195,
    inflationPct: 4.1,
    unemploymentPct: 5.3,
    energyDemandGW: 9.2,
    plantMix: [
      { type: 'hydro', share: 0.32, label: 'Idroelettrico Porte di Ferro', dLat: 0.3, dLon: -3.5 },
      { type: 'nuclear', share: 0.22, label: 'Nucleare Cernavodă', dLat: -0.1, dLon: 1.9 },
      { type: 'wind', share: 0.20, label: 'Eolico Dobrugia', dLat: 0.5, dLon: 2.4 },
      { type: 'gas', share: 0.16, label: 'Gas Ploiești & Mar Nero', dLat: 0.6, dLon: 0.1 },
      { type: 'coal', share: 0.10, label: 'Lignite Oltenia', dLat: 0.5, dLon: -2.6 },
    ],
    reserveTarget: 1.13,
    endowment: { energy: 1.12, oilGas: 0.78, minerals: 0.92, agriculture: 1.42, manufacturing: 1.18, tech: 1.16, services: 1.08, defense: 0.98 },
    taxes: { incomeTax: 20, corporateTax: 16, vatTax: 19, energyExcise: 16, tariffs: 4, wealthTax: 0 },
    budget: { healthcare: 5.4, education: 4.0, infrastructure: 3.4, defense: 2.5, welfare: 12.0, researchGreen: 1.3, security: 2.0 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 70,
    unrestPct: 24,
    politicalCapital: 62,
    healthcareQuality: 67,
    educationQuality: 72,
    infrastructureQuality: 69,
    baseApproval: 49,
    socialShares: { workers: 27, middleClass: 22, business: 10, retirees: 17, youth: 9, farmers: 11, greens: 4 },
    totalSeats: 330,
    partyArchetype: 'eu_center_left',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '380', '250', '348', '616', '792'],
    energyPartners: ['578', '300', '792', '840'],
    militaryStrength: 59,
    hasNuclearActive: true,
    nextElectionDay: 1065,
    electionCycleDays: 1460,
  },

  // 22. REPUBBLICA CECA
  '203': {
    capital: 'Praga',
    lat: 50.08,
    lon: 14.44,
    color: '#38bdf8',
    populationM: 10.9,
    gdpB: 355,
    gdpGrowthPct: 2.1,
    debtToGdpPct: 44.5,
    spreadBps: 78,
    inflationPct: 2.4,
    unemploymentPct: 2.8,
    energyDemandGW: 10.6,
    plantMix: [
      { type: 'nuclear', share: 0.42, label: 'Nucleare Temelín & Dukovany', dLat: -0.9, dLon: 0.1 },
      { type: 'coal', share: 0.34, label: 'Termoelettrico Boemia Nord', dLat: 0.5, dLon: -0.8 },
      { type: 'solar', share: 0.14, label: 'Solare Moravia', dLat: -0.8, dLon: 2.3 },
      { type: 'gas', share: 0.10, label: 'Gas Praga & Ostrava', dLat: -0.2, dLon: 3.4 },
    ],
    reserveTarget: 1.15,
    endowment: { energy: 1.14, oilGas: 0.16, minerals: 0.88, agriculture: 1.06, manufacturing: 1.56, tech: 1.24, services: 1.22, defense: 1.12 },
    taxes: { incomeTax: 24, corporateTax: 21, vatTax: 21, energyExcise: 19, tariffs: 4, wealthTax: 0 },
    budget: { healthcare: 7.4, education: 4.8, infrastructure: 3.1, defense: 2.0, welfare: 13.5, researchGreen: 1.9, security: 1.8 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 79,
    unrestPct: 16,
    politicalCapital: 66,
    healthcareQuality: 81,
    educationQuality: 82,
    infrastructureQuality: 80,
    baseApproval: 53,
    socialShares: { workers: 26, middleClass: 27, business: 12, retirees: 18, youth: 9, farmers: 4, greens: 4 },
    totalSeats: 200,
    partyArchetype: 'eu_center_right',
    alliances: ['UE', 'NATO'],
    tradePartners: ['276', '616', '703', '040', '250', '380'],
    energyPartners: ['276', '578', '840', '703'],
    militaryStrength: 55,
    hasNuclearActive: true,
    nextElectionDay: 1380,
    electionCycleDays: 1460,
  },

  // 23. RUSSIA
  '643': {
    capital: 'Mosca',
    lat: 55.75,
    lon: 37.62,
    color: '#b91c1c',
    populationM: 143.5,
    gdpB: 2190,
    gdpGrowthPct: 1.4,
    debtToGdpPct: 22.5,
    spreadBps: 420,
    inflationPct: 7.8,
    unemploymentPct: 2.9,
    energyDemandGW: 155.0,
    plants: [
      { name: 'Centrali Gas Mosca & Volga', type: 'gas', capacityGW: 78.0, lat: 55.2, lon: 43.5 },
      { name: 'Idroelettrico Siberia & Angara', type: 'hydro', capacityGW: 34.0, lat: 56.1, lon: 92.9 },
      { name: 'Reattori Nucleari Rosatom Ovest', type: 'nuclear', capacityGW: 31.0, lat: 58.6, lon: 31.4 },
      { name: 'Carbone Kuzbass & Urali', type: 'coal', capacityGW: 28.0, lat: 54.8, lon: 84.5 },
      { name: 'Gas & Eolico Mar Caspio', type: 'gas', capacityGW: 11.0, lat: 47.2, lon: 41.5 },
    ],
    endowment: { energy: 1.42, oilGas: 2.4, minerals: 1.92, agriculture: 1.45, manufacturing: 0.96, tech: 0.72, services: 0.84, defense: 1.72 },
    taxes: { incomeTax: 18, corporateTax: 25, vatTax: 20, energyExcise: 18, tariffs: 15, wealthTax: 1 },
    budget: { healthcare: 4.0, education: 3.6, infrastructure: 2.8, defense: 6.8, welfare: 10.5, researchGreen: 0.9, security: 3.8 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente della Federazione',
    stabilityPct: 68,
    unrestPct: 26,
    politicalCapital: 78,
    healthcareQuality: 65,
    educationQuality: 74,
    infrastructureQuality: 68,
    baseApproval: 61,
    socialShares: { workers: 29, middleClass: 21, business: 9, retirees: 20, youth: 10, farmers: 8, greens: 3 },
    totalSeats: 450,
    parties: [
      { id: 'ru_kprf', name: 'Partito Comunista (KPRF)', shortName: 'KPRF', color: '#dc2626', seats: 57, econAxis: -0.78, socialAxis: 0.48, greenAxis: -0.25, inCoalition: false, supportPct: 14.2 },
      { id: 'ru_sr', name: 'Russia Giusta', shortName: 'SR', color: '#f59e0b', seats: 28, econAxis: -0.35, socialAxis: 0.55, greenAxis: -0.1, inCoalition: true, supportPct: 7.4 },
      { id: 'ru_nl', name: 'Nuova Gente (Riformisti)', shortName: 'NL', color: '#06b6d4', seats: 22, econAxis: 0.45, socialAxis: -0.15, greenAxis: 0.25, inCoalition: false, supportPct: 7.8 },
      { id: 'ru_er', name: 'Russia Unita', shortName: 'ER', color: '#1d4ed8', seats: 318, econAxis: 0.22, socialAxis: 0.84, greenAxis: -0.48, inCoalition: true, supportPct: 61.5 },
      { id: 'ru_ldpr', name: 'Partito Nazionalista (LDPR)', shortName: 'LDPR', color: '#4f46e5', seats: 25, econAxis: 0.35, socialAxis: 0.92, greenAxis: -0.65, inCoalition: false, supportPct: 9.1 },
    ],
    alliances: ['BRICS+'],
    tradePartners: ['156', '356', '792', '398', '112', '784', '076'],
    energyPartners: ['156', '356', '792', '112', '348'],
    militaryStrength: 91,
    warExhaustion: 38,
    hasNuclearActive: true,
    nextElectionDay: 260,
    electionCycleDays: 1825,
    customCausalLog: [
      {
        id: 'ru_init_war',
        category: 'diplomacy',
        headline: 'Economia di guerra e sanzioni occidentali al quarto anno',
        detail:
          'La spesa militare al 6.8% del PIL sostiene l’industria bellica ma alimenta l’inflazione al 7.8% e l’isolamento dai mercati tecnologici occidentali.',
        impact: 'negative',
      },
      {
        id: 'ru_init_energy',
        category: 'energy',
        headline: 'Export energetico riorientato verso Cina, India e Turchia',
        detail:
          'Gasdotti e petrolio asiatico garantiscono valuta estera ma a prezzi scontati rispetto ai vecchi contratti europei.',
        impact: 'neutral',
      },
      {
        id: 'ru_init_labor',
        category: 'economy',
        headline: 'Carenza di manodopera industriale e tassi elevati',
        detail:
          'La disoccupazione ai minimi storici (2.9%) nasconde un deficit di lavoratori qualificati nei settori civili.',
        impact: 'negative',
      },
    ],
  },

  // 24. UCRAINA — STRESSED GRID ~0.88 DUE TO ACTIVE WAR
  '804': {
    capital: 'Kyiv',
    lat: 50.45,
    lon: 30.52,
    color: '#facc15',
    populationM: 36.2,
    gdpB: 196,
    gdpGrowthPct: 2.4,
    debtToGdpPct: 96.0,
    spreadBps: 540,
    inflationPct: 9.2,
    unemploymentPct: 14.5,
    energyDemandGW: 16.5,
    plants: [
      { name: 'Nucleare Rivne, Khmelnytskyi & Sud Ucraina', type: 'nuclear', capacityGW: 7.8, lat: 51.3, lon: 25.9 },
      { name: 'Idroelettrico Cascata Dnepr', type: 'hydro', capacityGW: 2.8, lat: 49.0, lon: 33.2 },
      { name: 'Termoelettrico & Gas Ovest', type: 'gas', capacityGW: 2.2, lat: 49.4, lon: 24.6 },
      { name: 'Solare & Eolico Carpazi e Sud', type: 'solar', capacityGW: 1.7, lat: 47.4, lon: 29.8 },
    ],
    // Sum = 7.8 + 2.8 + 2.2 + 1.7 = 14.5 GW -> 14.5 / 16.5 = 0.879 (~0.88!)
    endowment: { energy: 0.72, oilGas: 0.44, minerals: 1.48, agriculture: 1.92, manufacturing: 0.86, tech: 1.08, services: 0.82, defense: 1.44 },
    taxes: { incomeTax: 22, corporateTax: 18, vatTax: 20, energyExcise: 12, tariffs: 6, wealthTax: 0 },
    budget: { healthcare: 4.5, education: 4.2, infrastructure: 3.5, defense: 11.2, welfare: 9.2, researchGreen: 1.1, security: 3.4 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Presidente dell’Ucraina',
    stabilityPct: 58,
    unrestPct: 32,
    politicalCapital: 64,
    healthcareQuality: 61,
    educationQuality: 74,
    infrastructureQuality: 52,
    baseApproval: 57,
    socialShares: { workers: 27, middleClass: 21, business: 9, retirees: 19, youth: 10, farmers: 11, greens: 3 },
    totalSeats: 450,
    parties: [
      { id: 'ua_bat', name: 'Batkivshchyna (Patria)', shortName: 'BAT', color: '#e11d48', seats: 34, econAxis: -0.45, socialAxis: 0.2, greenAxis: 0.1, inCoalition: false, supportPct: 9.2 },
      { id: 'ua_sn', name: 'Servitore del Popolo', shortName: 'SN', color: '#22c55e', seats: 242, econAxis: 0.2, socialAxis: -0.15, greenAxis: 0.3, inCoalition: true, supportPct: 48.0 },
      { id: 'ua_hol', name: 'Holos / Riformisti', shortName: 'HOL', color: '#f97316', seats: 32, econAxis: 0.45, socialAxis: -0.4, greenAxis: 0.45, inCoalition: true, supportPct: 8.5 },
      { id: 'ua_es', name: 'Solidarietà Europea', shortName: 'ES', color: '#2563eb', seats: 78, econAxis: 0.5, socialAxis: 0.45, greenAxis: 0.15, inCoalition: false, supportPct: 21.8 },
      { id: 'ua_ind', name: 'Gruppi Indipendenti & Ricostruzione', shortName: 'IND', color: '#94a3b8', seats: 64, econAxis: 0.1, socialAxis: 0.35, greenAxis: -0.1, inCoalition: false, supportPct: 12.5 },
    ],
    alliances: [],
    tradePartners: ['616', '276', '380', '642', '840', '792', '156'],
    energyPartners: ['616', '642', '703', '276', '840'],
    militaryStrength: 79,
    warExhaustion: 46,
    hasNuclearActive: true,
    nextElectionDay: 540,
    electionCycleDays: 1825,
    customCausalLog: [
      {
        id: 'ua_init_grid',
        category: 'energy',
        headline: 'Rete elettrica sotto deficit critico (88%) per i danni bellici',
        detail:
          'Gli attacchi alle infrastrutture termoelettriche costringono a importazioni di emergenza dall’UE e rendono prioritaria la generazione distribuita.',
        impact: 'negative',
      },
      {
        id: 'ua_init_war',
        category: 'diplomacy',
        headline: 'Conflitto aperto sul fronte orientale e mobilitazione totale',
        detail:
          'La spesa per la difesa supera l’11% del PIL; il sostegno finanziario e militare di UE e Stati Uniti resta vitale per la tenuta dello Stato.',
        impact: 'negative',
      },
      {
        id: 'ua_init_agro',
        category: 'economy',
        headline: 'Corridoio cerealicolo del Mar Nero operativo',
        detail:
          'L’export agricolo e la rapida crescita dell’industria droni/difesa sostengono la ripresa produttiva.',
        impact: 'positive',
      },
    ],
  },

  // 25. TURCHIA
  '792': {
    capital: 'Ankara',
    lat: 39.93,
    lon: 32.85,
    color: '#e11d48',
    populationM: 86.2,
    gdpB: 1340,
    gdpGrowthPct: 3.1,
    debtToGdpPct: 31.0,
    spreadBps: 275,
    inflationPct: 24.5,
    unemploymentPct: 8.8,
    energyDemandGW: 46.0,
    plants: [
      { name: 'Idroelettrico Eufrate & Anatolia Est', type: 'hydro', capacityGW: 15.2, lat: 37.5, lon: 38.4 },
      { name: 'Ciclo Combinato Marmara & Egeo', type: 'gas', capacityGW: 13.8, lat: 40.6, lon: 29.3 },
      { name: 'Termoelettrico Anatolia Centrale', type: 'coal', capacityGW: 11.4, lat: 38.6, lon: 35.1 },
      { name: 'Solare Konya & Eolico Smirne', type: 'solar', capacityGW: 6.2, lat: 37.9, lon: 32.5 },
      { name: 'Eolico Costa Egea', type: 'wind', capacityGW: 4.2, lat: 38.5, lon: 27.2 },
    ],
    endowment: { energy: 1.04, oilGas: 0.28, minerals: 1.15, agriculture: 1.38, manufacturing: 1.42, tech: 1.04, services: 1.28, defense: 1.48 },
    taxes: { incomeTax: 26, corporateTax: 25, vatTax: 20, energyExcise: 22, tariffs: 9, wealthTax: 0.5 },
    budget: { healthcare: 4.8, education: 4.3, infrastructure: 3.4, defense: 2.3, welfare: 10.5, researchGreen: 1.4, security: 2.5 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 67,
    unrestPct: 28,
    politicalCapital: 69,
    healthcareQuality: 74,
    educationQuality: 73,
    infrastructureQuality: 77,
    baseApproval: 49,
    socialShares: { workers: 27, middleClass: 23, business: 12, retirees: 12, youth: 14, farmers: 9, greens: 3 },
    totalSeats: 600,
    parties: [
      { id: 'tr_dem', name: 'Partito Uguaglianza & Popoli (DEM)', shortName: 'DEM', color: '#8b5cf6', seats: 57, econAxis: -0.68, socialAxis: -0.62, greenAxis: 0.65, inCoalition: false, supportPct: 9.4 },
      { id: 'tr_chp', name: 'Partito Popolare Repubblicano (CHP)', shortName: 'CHP', color: '#ef4444', seats: 148, econAxis: -0.35, socialAxis: -0.45, greenAxis: 0.45, inCoalition: false, supportPct: 30.8 },
      { id: 'tr_iyi', name: 'Buon Partito (İYİ)', shortName: 'IYI', color: '#0ea5e9', seats: 43, econAxis: 0.35, socialAxis: 0.3, greenAxis: 0.05, inCoalition: false, supportPct: 8.6 },
      { id: 'tr_akp', name: 'Partito Giustizia e Sviluppo (AKP)', shortName: 'AKP', color: '#f59e0b', seats: 296, econAxis: 0.45, socialAxis: 0.78, greenAxis: -0.25, inCoalition: true, supportPct: 40.2 },
      { id: 'tr_mhp', name: 'Movimento Nazionalista (MHP)', shortName: 'MHP', color: '#991b1b', seats: 56, econAxis: 0.32, socialAxis: 0.9, greenAxis: -0.45, inCoalition: true, supportPct: 11.0 },
    ],
    alliances: ['NATO'],
    tradePartners: ['276', '380', '840', '826', '643', '156', '724'],
    energyPartners: ['643', '031', '364', '012', '840'],
    militaryStrength: 83,
    hasNuclearActive: false,
    nextElectionDay: 865,
    electionCycleDays: 1825,
  },

  // 26. GIAPPONE
  '392': {
    capital: 'Tokyo',
    lat: 35.68,
    lon: 139.69,
    color: '#f43f5e',
    populationM: 123.2,
    gdpB: 4320,
    gdpGrowthPct: 1.1,
    debtToGdpPct: 248.0,
    spreadBps: 32,
    inflationPct: 2.3,
    unemploymentPct: 2.5,
    energyDemandGW: 122.0,
    plants: [
      { name: 'Ciclo Combinato GNL Baia di Tokyo & Osaka', type: 'gas', capacityGW: 44.0, lat: 35.4, lon: 139.8 },
      { name: 'Termoelettrico Kyushu & Tohoku', type: 'coal', capacityGW: 34.0, lat: 33.8, lon: 130.9 },
      { name: 'Solare Honshu & Kyushu', type: 'solar', capacityGW: 24.5, lat: 34.7, lon: 135.5 },
      { name: 'Reattori Nucleari Kansai & Kyushu', type: 'nuclear', capacityGW: 16.5, lat: 35.6, lon: 135.8 },
      { name: 'Idroelettrico Alpi Giapponesi', type: 'hydro', capacityGW: 15.0, lat: 36.6, lon: 137.7 },
    ],
    endowment: { energy: 0.88, oilGas: 0.08, minerals: 0.44, agriculture: 0.72, manufacturing: 1.72, tech: 1.68, services: 1.48, defense: 1.32 },
    taxes: { incomeTax: 33, corporateTax: 29, vatTax: 10, energyExcise: 16, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 9.2, education: 4.1, infrastructure: 3.1, defense: 1.8, welfare: 16.2, researchGreen: 2.7, security: 1.5 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 83,
    unrestPct: 10,
    politicalCapital: 68,
    healthcareQuality: 92,
    educationQuality: 90,
    infrastructureQuality: 93,
    baseApproval: 52,
    socialShares: { workers: 24, middleClass: 27, business: 12, retirees: 24, youth: 7, farmers: 2, greens: 4 },
    totalSeats: 465,
    parties: [
      { id: 'jp_jcp', name: 'Partito Comunista & Sinistra', shortName: 'JCP', color: '#dc2626', seats: 24, econAxis: -0.78, socialAxis: -0.6, greenAxis: 0.75, inCoalition: false, supportPct: 6.8 },
      { id: 'jp_cdp', name: 'Partito Costituzionale Democratico', shortName: 'CDP', color: '#2563eb', seats: 142, econAxis: -0.35, socialAxis: -0.45, greenAxis: 0.52, inCoalition: false, supportPct: 28.5 },
      { id: 'jp_ish', name: 'Nippon Ishin (Innovazione)', shortName: 'ISH', color: '#22c55e', seats: 54, econAxis: 0.58, socialAxis: 0.25, greenAxis: 0.05, inCoalition: false, supportPct: 12.2 },
      { id: 'jp_kom', name: 'Komeito', shortName: 'KOM', color: '#f59e0b', seats: 36, econAxis: 0.1, socialAxis: 0.15, greenAxis: 0.25, inCoalition: true, supportPct: 10.5 },
      { id: 'jp_ldp', name: 'Partito Liberal Democratico (LDP)', shortName: 'LDP', color: '#0284c7', seats: 209, econAxis: 0.52, socialAxis: 0.62, greenAxis: -0.12, inCoalition: true, supportPct: 42.0 },
    ],
    alliances: ['G7'],
    tradePartners: ['840', '156', '410', '036', '158', '276', '380'],
    energyPartners: ['036', '682', '784', '634', '840', '360'],
    militaryStrength: 83,
    hasNuclearActive: true,
    nextElectionDay: 1010,
    electionCycleDays: 1460,
  },

  // 27. COREA DEL SUD
  '410': {
    capital: 'Seul',
    lat: 37.57,
    lon: 126.98,
    color: '#6366f1',
    populationM: 51.4,
    gdpB: 1860,
    gdpGrowthPct: 2.1,
    debtToGdpPct: 55.0,
    spreadBps: 52,
    inflationPct: 2.2,
    unemploymentPct: 2.9,
    energyDemandGW: 76.0,
    plantMix: [
      { type: 'nuclear', share: 0.32, label: 'Nucleare Kori & Hanul', dLat: -1.8, dLon: 2.1 },
      { type: 'gas', share: 0.30, label: 'GNL Incheon & Pyeongtaek', dLat: -0.3, dLon: -0.4 },
      { type: 'coal', share: 0.26, label: 'Termoelettrico Chungnam', dLat: -1.1, dLon: -0.3 },
      { type: 'solar', share: 0.12, label: 'Solare Jeolla', dLat: -2.2, dLon: -0.1 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 0.92, oilGas: 0.08, minerals: 0.45, agriculture: 0.68, manufacturing: 1.78, tech: 1.82, services: 1.34, defense: 1.54 },
    taxes: { incomeTax: 28, corporateTax: 24, vatTax: 10, energyExcise: 14, tariffs: 5, wealthTax: 1 },
    budget: { healthcare: 6.5, education: 5.0, infrastructure: 3.1, defense: 2.8, welfare: 10.2, researchGreen: 3.4, security: 1.7 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 75,
    unrestPct: 21,
    politicalCapital: 62,
    healthcareQuality: 89,
    educationQuality: 91,
    infrastructureQuality: 90,
    baseApproval: 50,
    socialShares: { workers: 25, middleClass: 29, business: 13, retirees: 16, youth: 10, farmers: 3, greens: 4 },
    totalSeats: 300,
    partyArchetype: 'presidential_mixed',
    alliances: [],
    tradePartners: ['156', '840', '704', '392', '158', '036', '276'],
    energyPartners: ['682', '036', '634', '840', '784'],
    militaryStrength: 84,
    hasNuclearActive: true,
    nextElectionDay: 840,
    electionCycleDays: 1460,
  },

  // 28. INDIA
  '356': {
    capital: 'Nuova Delhi',
    lat: 28.61,
    lon: 77.21,
    color: '#f97316',
    populationM: 1452.0,
    gdpB: 4380,
    gdpGrowthPct: 6.5,
    debtToGdpPct: 81.5,
    spreadBps: 175,
    inflationPct: 4.8,
    unemploymentPct: 7.4,
    energyDemandGW: 245.0,
    plants: [
      { name: 'Centrali Carbone Jharkhand & Maharashtra', type: 'coal', capacityGW: 152.0, lat: 23.4, lon: 84.8 },
      { name: 'Parchi Solari Rajasthan & Gujarat', type: 'solar', capacityGW: 52.0, lat: 26.8, lon: 71.9 },
      { name: 'Idroelettrico Himalaya & Deccan', type: 'hydro', capacityGW: 31.0, lat: 31.4, lon: 77.4 },
      { name: 'Eolico Tamil Nadu & Gujarat', type: 'wind', capacityGW: 24.0, lat: 10.8, lon: 78.2 },
      { name: 'Nucleare Kudankulam & Tarapur', type: 'nuclear', capacityGW: 11.5, lat: 19.8, lon: 72.7 },
    ],
    endowment: { energy: 1.05, oilGas: 0.42, minerals: 1.32, agriculture: 1.48, manufacturing: 1.34, tech: 1.54, services: 1.42, defense: 1.42 },
    taxes: { incomeTax: 22, corporateTax: 25, vatTax: 18, energyExcise: 18, tariffs: 14, wealthTax: 0.5 },
    budget: { healthcare: 3.4, education: 4.1, infrastructure: 4.8, defense: 2.4, welfare: 7.4, researchGreen: 1.8, security: 2.1 },
    governmentType: 'Repubblica Federale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 74,
    unrestPct: 23,
    politicalCapital: 72,
    healthcareQuality: 60,
    educationQuality: 66,
    infrastructureQuality: 67,
    baseApproval: 62,
    socialShares: { workers: 24, middleClass: 21, business: 10, retirees: 7, youth: 19, farmers: 16, greens: 3 },
    totalSeats: 543,
    parties: [
      { id: 'in_left', name: 'Fronte di Sinistra', shortName: 'LEFT', color: '#dc2626', seats: 24, econAxis: -0.78, socialAxis: -0.45, greenAxis: 0.45, inCoalition: false, supportPct: 5.5 },
      { id: 'in_inc', name: 'Indian National Congress (INC)', shortName: 'INC', color: '#0ea5e9', seats: 118, econAxis: -0.25, socialAxis: -0.3, greenAxis: 0.35, inCoalition: false, supportPct: 24.2 },
      { id: 'in_reg_opp', name: 'Coalizione Stati & Regionali', shortName: 'INDIA', color: '#10b981', seats: 96, econAxis: -0.35, socialAxis: -0.1, greenAxis: 0.2, inCoalition: false, supportPct: 18.8 },
      { id: 'in_nda', name: 'Alleati NDA Regionali', shortName: 'NDA', color: '#fbbf24', seats: 61, econAxis: 0.25, socialAxis: 0.35, greenAxis: 0.05, inCoalition: true, supportPct: 12.0 },
      { id: 'in_bjp', name: 'Bharatiya Janata Party (BJP)', shortName: 'BJP', color: '#f97316', seats: 244, econAxis: 0.52, socialAxis: 0.78, greenAxis: -0.1, inCoalition: true, supportPct: 39.5 },
    ],
    alliances: ['BRICS+'],
    tradePartners: ['840', '156', '784', '643', '682', '276', '392'],
    energyPartners: ['643', '682', '368', '784', '634', '840'],
    militaryStrength: 89,
    hasNuclearActive: true,
    nextElectionDay: 1220,
    electionCycleDays: 1825,
  },

  // 29. INDONESIA
  '360': {
    capital: 'Giacarta',
    lat: -6.2,
    lon: 106.85,
    color: '#ef4444',
    populationM: 282.0,
    gdpB: 1520,
    gdpGrowthPct: 5.1,
    debtToGdpPct: 39.5,
    spreadBps: 145,
    inflationPct: 2.9,
    unemploymentPct: 4.9,
    energyDemandGW: 56.0,
    plantMix: [
      { type: 'coal', share: 0.56, label: 'Termoelettrico Giava & Kalimantan', dLat: -1.1, dLon: 4.8 },
      { type: 'gas', share: 0.22, label: 'Ciclo Combinato Sumatra & Giacarta', dLat: 1.5, dLon: -4.2 },
      { type: 'hydro', share: 0.14, label: 'Idroelettrico & Geotermico Giava', dLat: -1.4, dLon: 1.2 },
      { type: 'solar', share: 0.08, label: 'Solare Sulawesi & Bali', dLat: -2.2, dLon: 8.4 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 1.12, oilGas: 1.24, minerals: 1.72, agriculture: 1.46, manufacturing: 1.22, tech: 0.94, services: 1.05, defense: 0.92 },
    taxes: { incomeTax: 21, corporateTax: 22, vatTax: 12, energyExcise: 10, tariffs: 8, wealthTax: 0 },
    budget: { healthcare: 3.4, education: 3.8, infrastructure: 3.8, defense: 1.1, welfare: 6.8, researchGreen: 1.2, security: 1.8 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 76,
    unrestPct: 19,
    politicalCapital: 72,
    healthcareQuality: 64,
    educationQuality: 69,
    infrastructureQuality: 68,
    baseApproval: 61,
    socialShares: { workers: 26, middleClass: 23, business: 10, retirees: 7, youth: 17, farmers: 14, greens: 3 },
    totalSeats: 580,
    partyArchetype: 'presidential_mixed',
    alliances: ['ASEAN', 'BRICS+'],
    tradePartners: ['156', '840', '392', '356', '410', '036'],
    energyPartners: ['036', '682', '458', '156'],
    militaryStrength: 72,
    hasNuclearActive: false,
    nextElectionDay: 1140,
    electionCycleDays: 1825,
  },

  // 30. VIETNAM
  '704': {
    capital: 'Hanoi',
    lat: 21.03,
    lon: 105.85,
    color: '#dc2626',
    populationM: 100.8,
    gdpB: 495,
    gdpGrowthPct: 6.2,
    debtToGdpPct: 36.5,
    spreadBps: 150,
    inflationPct: 3.4,
    unemploymentPct: 2.3,
    energyDemandGW: 44.0,
    plantMix: [
      { type: 'coal', share: 0.44, label: 'Termoelettrico Nord & Delta Rosso', dLat: 0.2, dLon: 0.9 },
      { type: 'hydro', share: 0.28, label: 'Idroelettrico Son La & Altopiani', dLat: 0.4, dLon: -1.8 },
      { type: 'solar', share: 0.16, label: 'Solare Sud & Ninh Thuan', dLat: -9.5, dLon: 3.0 },
      { type: 'gas', share: 0.12, label: 'Gas Phu My Sud', dLat: -10.4, dLon: 1.2 },
    ],
    reserveTarget: 1.07,
    endowment: { energy: 1.04, oilGas: 0.88, minerals: 1.14, agriculture: 1.52, manufacturing: 1.58, tech: 1.22, services: 1.02, defense: 0.98 },
    taxes: { incomeTax: 19, corporateTax: 20, vatTax: 10, energyExcise: 12, tariffs: 7, wealthTax: 0 },
    budget: { healthcare: 4.1, education: 4.4, infrastructure: 4.8, defense: 2.3, welfare: 6.5, researchGreen: 1.4, security: 2.2 },
    governmentType: 'Repubblica Socialista',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 81,
    unrestPct: 12,
    politicalCapital: 78,
    healthcareQuality: 70,
    educationQuality: 76,
    infrastructureQuality: 72,
    baseApproval: 67,
    socialShares: { workers: 29, middleClass: 21, business: 10, retirees: 8, youth: 15, farmers: 14, greens: 3 },
    totalSeats: 500,
    partyArchetype: 'dominant_bloc',
    alliances: ['ASEAN'],
    tradePartners: ['156', '840', '410', '392', '276', '764'],
    energyPartners: ['360', '036', '643', '458'],
    militaryStrength: 68,
    hasNuclearActive: false,
    nextElectionDay: 140,
    electionCycleDays: 1825,
  },

  // 31. TAIWAN
  '158': {
    capital: 'Taipei',
    lat: 25.03,
    lon: 121.56,
    color: '#06b6d4',
    populationM: 23.4,
    gdpB: 840,
    gdpGrowthPct: 3.4,
    debtToGdpPct: 28.0,
    spreadBps: 48,
    inflationPct: 2.0,
    unemploymentPct: 3.3,
    energyDemandGW: 38.0,
    plantMix: [
      { type: 'gas', share: 0.45, label: 'Ciclo Combinato Taoyuan & Kaohsiung', dLat: -2.2, dLon: -1.1 },
      { type: 'coal', share: 0.35, label: 'Termoelettrico Taichung', dLat: -0.9, dLon: -0.9 },
      { type: 'solar', share: 0.11, label: 'Solare Tainan', dLat: -2.0, dLon: -1.3 },
      { type: 'wind', share: 0.09, label: 'Eolico Offshore Stretto', dLat: -0.6, dLon: -1.2 },
    ],
    reserveTarget: 1.06,
    endowment: { energy: 0.84, oilGas: 0.06, minerals: 0.42, agriculture: 0.72, manufacturing: 1.72, tech: 2.15, services: 1.38, defense: 1.24 },
    taxes: { incomeTax: 22, corporateTax: 20, vatTax: 5, energyExcise: 12, tariffs: 4, wealthTax: 0.5 },
    budget: { healthcare: 6.2, education: 4.8, infrastructure: 2.9, defense: 2.6, welfare: 9.2, researchGreen: 3.2, security: 1.8 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 76,
    unrestPct: 17,
    politicalCapital: 64,
    healthcareQuality: 90,
    educationQuality: 89,
    infrastructureQuality: 88,
    baseApproval: 54,
    socialShares: { workers: 24, middleClass: 30, business: 15, retirees: 15, youth: 9, farmers: 2, greens: 5 },
    totalSeats: 113,
    partyArchetype: 'presidential_market',
    alliances: [],
    tradePartners: ['840', '156', '392', '410', '276', '528'],
    energyPartners: ['036', '634', '840', '682'],
    militaryStrength: 74,
    hasNuclearActive: false,
    nextElectionDay: 740,
    electionCycleDays: 1460,
  },

  // 32. THAILANDIA
  '764': {
    capital: 'Bangkok',
    lat: 13.75,
    lon: 100.5,
    color: '#a855f7',
    populationM: 71.7,
    gdpB: 560,
    gdpGrowthPct: 2.9,
    debtToGdpPct: 63.5,
    spreadBps: 112,
    inflationPct: 1.6,
    unemploymentPct: 1.2,
    energyDemandGW: 34.0,
    plantMix: [
      { type: 'gas', share: 0.58, label: 'Gas Golfo di Thailandia & Rayong', dLat: -0.9, dLon: 0.8 },
      { type: 'coal', share: 0.18, label: 'Lignite Mae Moh Nord', dLat: 4.5, dLon: -0.8 },
      { type: 'solar', share: 0.14, label: 'Solare Pianura Centrale', dLat: 1.4, dLon: 0.2 },
      { type: 'hydro', share: 0.10, label: 'Idroelettrico Nord', dLat: 3.4, dLon: -1.4 },
    ],
    reserveTarget: 1.16,
    endowment: { energy: 1.04, oilGas: 0.65, minerals: 0.82, agriculture: 1.54, manufacturing: 1.38, tech: 1.08, services: 1.36, defense: 0.82 },
    taxes: { incomeTax: 20, corporateTax: 20, vatTax: 7, energyExcise: 14, tariffs: 7, wealthTax: 0 },
    budget: { healthcare: 4.6, education: 4.0, infrastructure: 3.2, defense: 1.4, welfare: 7.5, researchGreen: 1.3, security: 2.0 },
    governmentType: 'Monarchia Costituzionale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 68,
    unrestPct: 25,
    politicalCapital: 60,
    healthcareQuality: 76,
    educationQuality: 72,
    infrastructureQuality: 74,
    baseApproval: 51,
    socialShares: { workers: 26, middleClass: 23, business: 11, retirees: 13, youth: 11, farmers: 13, greens: 3 },
    totalSeats: 500,
    partyArchetype: 'presidential_mixed',
    alliances: ['ASEAN'],
    tradePartners: ['156', '840', '392', '458', '704', '360'],
    energyPartners: ['784', '682', '634', '458'],
    militaryStrength: 63,
    hasNuclearActive: false,
    nextElectionDay: 495,
    electionCycleDays: 1460,
  },

  // 33. ARABIA SAUDITA
  '682': {
    capital: 'Riad',
    lat: 24.71,
    lon: 46.67,
    color: '#16a34a',
    populationM: 37.5,
    gdpB: 1180,
    gdpGrowthPct: 3.7,
    debtToGdpPct: 29.0,
    spreadBps: 98,
    inflationPct: 2.0,
    unemploymentPct: 4.8,
    energyDemandGW: 72.0,
    plantMix: [
      { type: 'gas', share: 0.74, label: 'Turbine Gas Provincia Orientale & Riad', dLat: 1.4, dLon: 2.8 },
      { type: 'solar', share: 0.22, label: 'Mega-Solare Sudair & NEOM', dLat: 3.2, dLon: -8.5 },
      { type: 'wind', share: 0.04, label: 'Eolico Dumat Al-Jandal', dLat: 5.1, dLon: -6.8 },
    ],
    reserveTarget: 1.18,
    endowment: { energy: 1.56, oilGas: 2.5, minerals: 1.05, agriculture: 0.42, manufacturing: 0.94, tech: 0.98, services: 1.24, defense: 1.22 },
    taxes: { incomeTax: 10, corporateTax: 18, vatTax: 15, energyExcise: 5, tariffs: 6, wealthTax: 0 },
    budget: { healthcare: 5.5, education: 5.6, infrastructure: 5.4, defense: 6.5, welfare: 8.8, researchGreen: 1.9, security: 3.2 },
    governmentType: 'Monarchia Assoluta',
    leaderTitle: 'Principe Ereditario & Premier',
    stabilityPct: 82,
    unrestPct: 12,
    politicalCapital: 84,
    healthcareQuality: 78,
    educationQuality: 76,
    infrastructureQuality: 84,
    baseApproval: 67,
    socialShares: { workers: 26, middleClass: 25, business: 16, retirees: 7, youth: 21, farmers: 3, greens: 2 },
    totalSeats: 150,
    partyArchetype: 'gulf_council',
    alliances: ['BRICS+'],
    tradePartners: ['156', '356', '392', '410', '840', '784', '276'],
    energyPartners: ['156', '356', '392', '410', '840', '818'],
    militaryStrength: 78,
    hasNuclearActive: false,
    nextElectionDay: 1460,
    electionCycleDays: 1460,
  },

  // 34. EMIRATI ARABI UNITI
  '784': {
    capital: 'Abu Dhabi',
    lat: 24.45,
    lon: 54.38,
    color: '#14b8a6',
    populationM: 10.6,
    gdpB: 565,
    gdpGrowthPct: 4.1,
    debtToGdpPct: 31.0,
    spreadBps: 72,
    inflationPct: 2.3,
    unemploymentPct: 2.7,
    energyDemandGW: 32.0,
    plantMix: [
      { type: 'gas', share: 0.56, label: 'Ciclo Combinato Abu Dhabi & Dubai', dLat: 0.6, dLon: 0.9 },
      { type: 'nuclear', share: 0.25, label: 'Nucleare Barakah', dLat: -0.5, dLon: -2.1 },
      { type: 'solar', share: 0.19, label: 'Parco Solare Al Dhafra & MBR', dLat: -0.3, dLon: 0.7 },
    ],
    reserveTarget: 1.22,
    endowment: { energy: 1.54, oilGas: 2.35, minerals: 0.86, agriculture: 0.35, manufacturing: 1.06, tech: 1.32, services: 1.68, defense: 1.18 },
    taxes: { incomeTax: 10, corporateTax: 10, vatTax: 5, energyExcise: 6, tariffs: 5, wealthTax: 0 },
    budget: { healthcare: 4.8, education: 4.5, infrastructure: 4.8, defense: 4.8, welfare: 7.2, researchGreen: 2.6, security: 2.6 },
    governmentType: 'Federazione di Emirati',
    leaderTitle: 'Presidente degli EAU',
    stabilityPct: 88,
    unrestPct: 7,
    politicalCapital: 85,
    healthcareQuality: 85,
    educationQuality: 82,
    infrastructureQuality: 92,
    baseApproval: 72,
    socialShares: { workers: 28, middleClass: 25, business: 19, retirees: 5, youth: 19, farmers: 1, greens: 3 },
    totalSeats: 100,
    partyArchetype: 'gulf_council',
    alliances: ['BRICS+'],
    tradePartners: ['356', '156', '682', '840', '392', '792', '276'],
    energyPartners: ['392', '356', '156', '410', '276'],
    militaryStrength: 68,
    hasNuclearActive: true,
    nextElectionDay: 1460,
    electionCycleDays: 1460,
  },

  // 35. QATAR
  '634': {
    capital: 'Doha',
    lat: 25.29,
    lon: 51.53,
    color: '#9f1239',
    populationM: 3.1,
    gdpB: 235,
    gdpGrowthPct: 2.8,
    debtToGdpPct: 40.5,
    spreadBps: 65,
    inflationPct: 2.0,
    unemploymentPct: 0.4,
    energyDemandGW: 11.2,
    plantMix: [
      { type: 'gas', share: 0.86, label: 'Ciclo Combinato Ras Laffan & Doha', dLat: 0.5, dLon: 0.0 },
      { type: 'solar', share: 0.14, label: 'Parco Solare Al Kharsaah', dLat: -0.1, dLon: -0.4 },
    ],
    reserveTarget: 1.26,
    endowment: { energy: 1.65, oilGas: 2.6, minerals: 0.65, agriculture: 0.25, manufacturing: 0.92, tech: 1.12, services: 1.54, defense: 0.96 },
    taxes: { incomeTax: 10, corporateTax: 10, vatTax: 5, energyExcise: 4, tariffs: 5, wealthTax: 0 },
    budget: { healthcare: 4.4, education: 4.2, infrastructure: 4.5, defense: 4.2, welfare: 7.4, researchGreen: 1.8, security: 2.4 },
    governmentType: 'Emirato Costituzionale',
    leaderTitle: 'Emiro del Qatar',
    stabilityPct: 89,
    unrestPct: 6,
    politicalCapital: 84,
    healthcareQuality: 84,
    educationQuality: 81,
    infrastructureQuality: 90,
    baseApproval: 73,
    socialShares: { workers: 30, middleClass: 25, business: 18, retirees: 4, youth: 20, farmers: 1, greens: 2 },
    totalSeats: 100,
    partyArchetype: 'gulf_council',
    alliances: [],
    tradePartners: ['156', '356', '392', '410', '380', '826', '276'],
    energyPartners: ['156', '356', '410', '380', '826', '276'],
    militaryStrength: 54,
    hasNuclearActive: false,
    nextElectionDay: 1460,
    electionCycleDays: 1460,
  },

  // 36. ISRAELE
  '376': {
    capital: 'Gerusalemme',
    lat: 31.77,
    lon: 35.21,
    color: '#2563eb',
    populationM: 10.0,
    gdpB: 560,
    gdpGrowthPct: 2.6,
    debtToGdpPct: 67.5,
    spreadBps: 155,
    inflationPct: 3.2,
    unemploymentPct: 3.4,
    energyDemandGW: 15.2,
    plantMix: [
      { type: 'gas', share: 0.68, label: 'Ciclo Combinato Leviathan & Ashdod', dLat: 0.1, dLon: -0.5 },
      { type: 'solar', share: 0.22, label: 'Solare Deserto del Negev', dLat: -1.1, dLon: -0.3 },
      { type: 'coal', share: 0.10, label: 'Termoelettrico Hadera', dLat: 0.7, dLon: -0.3 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 1.14, oilGas: 1.28, minerals: 0.72, agriculture: 1.05, manufacturing: 1.24, tech: 1.95, services: 1.56, defense: 1.88 },
    taxes: { incomeTax: 31, corporateTax: 23, vatTax: 18, energyExcise: 20, tariffs: 4, wealthTax: 0.5 },
    budget: { healthcare: 7.4, education: 5.8, infrastructure: 2.6, defense: 6.2, welfare: 10.8, researchGreen: 3.6, security: 3.4 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 62,
    unrestPct: 36,
    politicalCapital: 54,
    healthcareQuality: 87,
    educationQuality: 85,
    infrastructureQuality: 82,
    baseApproval: 44,
    socialShares: { workers: 21, middleClass: 28, business: 16, retirees: 12, youth: 15, farmers: 3, greens: 5 },
    totalSeats: 120,
    parties: [
      { id: 'il_lab', name: 'Democratici & Sinistra', shortName: 'DEM', color: '#ef4444', seats: 14, econAxis: -0.55, socialAxis: -0.68, greenAxis: 0.65, inCoalition: false, supportPct: 11.5 },
      { id: 'il_ya', name: 'Yesh Atid / Centro Liberale', shortName: 'YA', color: '#0ea5e9', seats: 24, econAxis: 0.2, socialAxis: -0.45, greenAxis: 0.35, inCoalition: false, supportPct: 20.0 },
      { id: 'il_nu', name: 'Unità Nazionale', shortName: 'NU', color: '#38bdf8', seats: 18, econAxis: 0.32, socialAxis: 0.05, greenAxis: 0.15, inCoalition: false, supportPct: 16.5 },
      { id: 'il_lik', name: 'Likud', shortName: 'LIK', color: '#1d4ed8', seats: 36, econAxis: 0.62, socialAxis: 0.68, greenAxis: -0.25, inCoalition: true, supportPct: 29.0 },
      { id: 'il_rel', name: 'Blocco Religioso & Destra', shortName: 'REL', color: '#312e81', seats: 28, econAxis: 0.1, socialAxis: 0.92, greenAxis: -0.55, inCoalition: true, supportPct: 23.0 },
    ],
    alliances: [],
    tradePartners: ['840', '156', '276', '826', '356', '380'],
    energyPartners: ['818', '300', '840', '031'],
    militaryStrength: 86,
    hasNuclearActive: false,
    nextElectionDay: 300,
    electionCycleDays: 1460,
  },

  // 37. IRAN
  '364': {
    capital: 'Teheran',
    lat: 35.69,
    lon: 51.39,
    color: '#15803d',
    populationM: 89.8,
    gdpB: 430,
    gdpGrowthPct: 2.5,
    debtToGdpPct: 35.0,
    spreadBps: 480,
    inflationPct: 31.0,
    unemploymentPct: 8.6,
    energyDemandGW: 66.0,
    plantMix: [
      { type: 'gas', share: 0.78, label: 'Turbine Gas South Pars & Teheran', dLat: -3.2, dLon: 0.6 },
      { type: 'hydro', share: 0.14, label: 'Idroelettrico Zagros & Karun', dLat: -3.6, dLon: -2.1 },
      { type: 'nuclear', share: 0.05, label: 'Centrale Nucleare Bushehr', dLat: -6.8, dLon: -0.5 },
      { type: 'solar', share: 0.03, label: 'Solare Yazd', dLat: -3.8, dLon: 2.9 },
    ],
    reserveTarget: 1.03,
    endowment: { energy: 1.15, oilGas: 2.15, minerals: 1.38, agriculture: 1.05, manufacturing: 0.92, tech: 0.78, services: 0.82, defense: 1.38 },
    taxes: { incomeTax: 18, corporateTax: 22, vatTax: 10, energyExcise: 6, tariffs: 18, wealthTax: 1 },
    budget: { healthcare: 4.2, education: 3.8, infrastructure: 2.6, defense: 4.2, welfare: 8.5, researchGreen: 0.9, security: 3.6 },
    governmentType: 'Repubblica Islamica',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 58,
    unrestPct: 37,
    politicalCapital: 62,
    healthcareQuality: 68,
    educationQuality: 73,
    infrastructureQuality: 64,
    baseApproval: 45,
    socialShares: { workers: 26, middleClass: 22, business: 10, retirees: 9, youth: 19, farmers: 11, greens: 3 },
    totalSeats: 290,
    partyArchetype: 'dominant_bloc',
    alliances: ['BRICS+'],
    tradePartners: ['156', '643', '792', '784', '356', '586'],
    energyPartners: ['156', '792', '368', '643'],
    militaryStrength: 78,
    hasNuclearActive: true,
    nextElectionDay: 780,
    electionCycleDays: 1460,
  },

  // 38. PAKISTAN
  '586': {
    capital: 'Islamabad',
    lat: 33.69,
    lon: 73.04,
    color: '#047857',
    populationM: 247.0,
    gdpB: 385,
    gdpGrowthPct: 3.2,
    debtToGdpPct: 72.0,
    spreadBps: 440,
    inflationPct: 11.5,
    unemploymentPct: 6.8,
    energyDemandGW: 34.0,
    plantMix: [
      { type: 'gas', share: 0.34, label: 'Ciclo Combinato Punjab & Sindh', dLat: -4.2, dLon: -2.4 },
      { type: 'hydro', share: 0.30, label: 'Idroelettrico Tarbela & Mangla', dLat: 0.4, dLon: -0.3 },
      { type: 'coal', share: 0.16, label: 'Carbone Thar', dLat: -8.6, dLon: -2.9 },
      { type: 'nuclear', share: 0.14, label: 'Nucleare Karachi & Chashma', dLat: -8.8, dLon: -6.0 },
      { type: 'solar', share: 0.06, label: 'Solare Bahawalpur', dLat: -4.3, dLon: -1.4 },
    ],
    reserveTarget: 1.03,
    endowment: { energy: 0.86, oilGas: 0.48, minerals: 0.92, agriculture: 1.44, manufacturing: 0.96, tech: 0.82, services: 0.94, defense: 1.32 },
    taxes: { incomeTax: 18, corporateTax: 26, vatTax: 18, energyExcise: 14, tariffs: 15, wealthTax: 0 },
    budget: { healthcare: 2.6, education: 2.8, infrastructure: 2.5, defense: 3.4, welfare: 5.5, researchGreen: 0.8, security: 2.8 },
    governmentType: 'Repubblica Federale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 55,
    unrestPct: 38,
    politicalCapital: 54,
    healthcareQuality: 54,
    educationQuality: 55,
    infrastructureQuality: 57,
    baseApproval: 44,
    socialShares: { workers: 24, middleClass: 17, business: 9, retirees: 6, youth: 23, farmers: 19, greens: 2 },
    totalSeats: 336,
    partyArchetype: 'presidential_mixed',
    alliances: [],
    tradePartners: ['156', '840', '784', '682', '826', '276'],
    energyPartners: ['682', '634', '784', '156'],
    militaryStrength: 79,
    hasNuclearActive: true,
    nextElectionDay: 1120,
    electionCycleDays: 1825,
  },

  // 39. CANADA
  '124': {
    capital: 'Ottawa',
    lat: 45.42,
    lon: -75.7,
    color: '#f87171',
    populationM: 41.5,
    gdpB: 2320,
    gdpGrowthPct: 1.8,
    debtToGdpPct: 105.0,
    spreadBps: 38,
    inflationPct: 2.1,
    unemploymentPct: 6.2,
    energyDemandGW: 105.0,
    plants: [
      { name: 'Mega-Idroelettrico Québec & British Columbia', type: 'hydro', capacityGW: 68.0, lat: 52.8, lon: -73.4 },
      { name: 'Nucleare Ontario CANDU', type: 'nuclear', capacityGW: 17.5, lat: 44.3, lon: -81.5 },
      { name: 'Ciclo Combinato Alberta & Saskatchewan', type: 'gas', capacityGW: 21.0, lat: 52.4, lon: -113.5 },
      { name: 'Eolico & Solare Praterie e Ontario', type: 'wind', capacityGW: 16.5, lat: 49.8, lon: -104.2 },
    ],
    endowment: { energy: 1.48, oilGas: 1.92, minerals: 1.74, agriculture: 1.54, manufacturing: 1.12, tech: 1.38, services: 1.48, defense: 1.02 },
    taxes: { incomeTax: 33, corporateTax: 26, vatTax: 13, energyExcise: 18, tariffs: 4, wealthTax: 1 },
    budget: { healthcare: 8.5, education: 5.4, infrastructure: 2.9, defense: 1.5, welfare: 12.8, researchGreen: 2.3, security: 1.7 },
    governmentType: 'Monarchia Federale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 83,
    unrestPct: 14,
    politicalCapital: 66,
    healthcareQuality: 85,
    educationQuality: 88,
    infrastructureQuality: 84,
    baseApproval: 52,
    socialShares: { workers: 22, middleClass: 30, business: 13, retirees: 15, youth: 11, farmers: 3, greens: 6 },
    totalSeats: 343,
    partyArchetype: 'eu_center_right',
    alliances: ['NATO', 'G7'],
    tradePartners: ['840', '156', '484', '826', '392', '276'],
    energyPartners: ['840', '392', '276', '826'],
    militaryStrength: 69,
    hasNuclearActive: true,
    nextElectionDay: 1350,
    electionCycleDays: 1460,
  },

  // 40. MESSICO
  '484': {
    capital: 'Città del Messico',
    lat: 19.43,
    lon: -99.13,
    color: '#10b981',
    populationM: 131.5,
    gdpB: 1890,
    gdpGrowthPct: 2.1,
    debtToGdpPct: 51.5,
    spreadBps: 168,
    inflationPct: 4.0,
    unemploymentPct: 2.9,
    energyDemandGW: 62.0,
    plantMix: [
      { type: 'gas', share: 0.56, label: 'Ciclo Combinato Monterrey & Veracruz', dLat: 4.5, dLon: -1.1 },
      { type: 'hydro', share: 0.16, label: 'Idroelettrico Chiapas & Grijalva', dLat: -2.6, dLon: 5.8 },
      { type: 'solar', share: 0.14, label: 'Solare Sonora & Chihuahua', dLat: 9.2, dLon: -9.8 },
      { type: 'wind', share: 0.10, label: 'Eolico Oaxaca', dLat: -2.8, dLon: 3.9 },
      { type: 'nuclear', share: 0.04, label: 'Nucleare Laguna Verde', dLat: 0.3, dLon: 2.7 },
    ],
    reserveTarget: 1.08,
    endowment: { energy: 1.02, oilGas: 1.24, minerals: 1.38, agriculture: 1.32, manufacturing: 1.48, tech: 1.06, services: 1.18, defense: 0.78 },
    taxes: { incomeTax: 24, corporateTax: 30, vatTax: 16, energyExcise: 14, tariffs: 7, wealthTax: 0 },
    budget: { healthcare: 4.4, education: 4.5, infrastructure: 2.8, defense: 0.9, welfare: 8.6, researchGreen: 1.1, security: 2.8 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente del Messico',
    stabilityPct: 68,
    unrestPct: 28,
    politicalCapital: 72,
    healthcareQuality: 67,
    educationQuality: 69,
    infrastructureQuality: 70,
    baseApproval: 60,
    socialShares: { workers: 28, middleClass: 23, business: 10, retirees: 9, youth: 16, farmers: 11, greens: 3 },
    totalSeats: 500,
    partyArchetype: 'presidential_mixed',
    alliances: [],
    tradePartners: ['840', '156', '124', '276', '392', '076'],
    energyPartners: ['840', '124', '170'],
    militaryStrength: 63,
    hasNuclearActive: true,
    nextElectionDay: 1610,
    electionCycleDays: 2190,
  },

  // 41. BRASILE
  '076': {
    capital: 'Brasilia',
    lat: -15.79,
    lon: -47.88,
    color: '#22c55e',
    populationM: 213.0,
    gdpB: 2340,
    gdpGrowthPct: 2.3,
    debtToGdpPct: 79.5,
    spreadBps: 215,
    inflationPct: 4.4,
    unemploymentPct: 6.9,
    energyDemandGW: 112.0,
    plants: [
      { name: 'Mega-Idroelettrico Itaipu & Belo Monte', type: 'hydro', capacityGW: 72.0, lat: -22.5, lon: -53.8 },
      { name: 'Eolico Nord-Est & Bahia', type: 'wind', capacityGW: 24.5, lat: -8.5, lon: -40.2 },
      { name: 'Fotovoltaico Minas Gerais', type: 'solar', capacityGW: 16.5, lat: -18.8, lon: -44.2 },
      { name: 'Gas Naturale Rio & San Paolo', type: 'gas', capacityGW: 14.5, lat: -23.1, lon: -45.8 },
      { name: 'Nucleare Angra', type: 'nuclear', capacityGW: 3.2, lat: -23.0, lon: -44.4 },
    ],
    endowment: { energy: 1.34, oilGas: 1.54, minerals: 1.72, agriculture: 2.05, manufacturing: 1.15, tech: 1.02, services: 1.18, defense: 1.08 },
    taxes: { incomeTax: 25, corporateTax: 32, vatTax: 20, energyExcise: 15, tariffs: 11, wealthTax: 0.5 },
    budget: { healthcare: 5.5, education: 5.2, infrastructure: 2.6, defense: 1.4, welfare: 12.6, researchGreen: 1.7, security: 2.6 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente del Brasile',
    stabilityPct: 70,
    unrestPct: 25,
    politicalCapital: 62,
    healthcareQuality: 71,
    educationQuality: 69,
    infrastructureQuality: 68,
    baseApproval: 51,
    socialShares: { workers: 27, middleClass: 23, business: 10, retirees: 11, youth: 14, farmers: 11, greens: 4 },
    totalSeats: 513,
    parties: [
      { id: 'br_pt', name: 'Partito dei Lavoratori (PT)', shortName: 'PT', color: '#dc2626', seats: 92, econAxis: -0.62, socialAxis: -0.52, greenAxis: 0.65, inCoalition: true, supportPct: 24.5 },
      { id: 'br_psb', name: 'Socialisti & Verdi', shortName: 'PSB', color: '#10b981', seats: 54, econAxis: -0.35, socialAxis: -0.45, greenAxis: 0.78, inCoalition: true, supportPct: 11.5 },
      { id: 'br_cent', name: 'Centrão (MDB / PSD / União)', shortName: 'CENT', color: '#f59e0b', seats: 168, econAxis: 0.25, socialAxis: 0.25, greenAxis: 0.05, inCoalition: true, supportPct: 28.0 },
      { id: 'br_pp', name: 'Progressistas & Repubblicani', shortName: 'PP', color: '#0284c7', seats: 96, econAxis: 0.55, socialAxis: 0.58, greenAxis: -0.25, inCoalition: false, supportPct: 15.0 },
      { id: 'br_pl', name: 'Partito Liberale (PL)', shortName: 'PL', color: '#1d4ed8', seats: 103, econAxis: 0.75, socialAxis: 0.82, greenAxis: -0.65, inCoalition: false, supportPct: 21.0 },
    ],
    alliances: ['BRICS+', 'MERCOSUR'],
    tradePartners: ['156', '840', '032', '276', '528', '380', '152'],
    energyPartners: ['032', '840', '156', '600'],
    militaryStrength: 75,
    hasNuclearActive: true,
    nextElectionDay: 276,
    electionCycleDays: 1460,
  },

  // 42. ARGENTINA
  '032': {
    capital: 'Buenos Aires',
    lat: -34.6,
    lon: -58.38,
    color: '#38bdf8',
    populationM: 46.8,
    gdpB: 660,
    gdpGrowthPct: 3.4,
    debtToGdpPct: 86.0,
    spreadBps: 520,
    inflationPct: 28.0,
    unemploymentPct: 7.5,
    energyDemandGW: 26.0,
    plantMix: [
      { type: 'gas', share: 0.52, label: 'Ciclo Combinato Vaca Muerta & Buenos Aires', dLat: -3.5, dLon: -8.5 },
      { type: 'hydro', share: 0.25, label: 'Idroelettrico Yacyretá & Patagonia', dLat: -5.8, dLon: -10.2 },
      { type: 'wind', share: 0.14, label: 'Eolico Patagonia', dLat: -11.2, dLon: -9.5 },
      { type: 'nuclear', share: 0.09, label: 'Nucleare Atucha & Embalse', dLat: 0.6, dLon: -1.1 },
    ],
    reserveTarget: 1.08,
    endowment: { energy: 1.15, oilGas: 1.56, minerals: 1.44, agriculture: 1.96, manufacturing: 0.96, tech: 1.04, services: 1.08, defense: 0.82 },
    taxes: { incomeTax: 24, corporateTax: 28, vatTax: 21, energyExcise: 12, tariffs: 12, wealthTax: 1 },
    budget: { healthcare: 5.2, education: 4.5, infrastructure: 2.2, defense: 1.0, welfare: 11.4, researchGreen: 1.1, security: 2.2 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente della Nazione',
    stabilityPct: 62,
    unrestPct: 34,
    politicalCapital: 60,
    healthcareQuality: 74,
    educationQuality: 75,
    infrastructureQuality: 67,
    baseApproval: 48,
    socialShares: { workers: 26, middleClass: 24, business: 11, retirees: 14, youth: 13, farmers: 9, greens: 3 },
    totalSeats: 257,
    partyArchetype: 'presidential_market',
    alliances: ['MERCOSUR'],
    tradePartners: ['076', '156', '840', '152', '276', '380'],
    energyPartners: ['076', '152', '840'],
    militaryStrength: 55,
    hasNuclearActive: true,
    nextElectionDay: 660,
    electionCycleDays: 1460,
  },

  // 43. COLOMBIA
  '170': {
    capital: 'Bogotà',
    lat: 4.71,
    lon: -74.07,
    color: '#fbbf24',
    populationM: 52.8,
    gdpB: 415,
    gdpGrowthPct: 2.6,
    debtToGdpPct: 58.0,
    spreadBps: 245,
    inflationPct: 4.9,
    unemploymentPct: 9.8,
    energyDemandGW: 14.2,
    plantMix: [
      { type: 'hydro', share: 0.68, label: 'Idroelettrico Ande & Ituango', dLat: 2.2, dLon: -1.6 },
      { type: 'gas', share: 0.22, label: 'Gas Costa Caraibica', dLat: 5.5, dLon: -0.9 },
      { type: 'solar', share: 0.10, label: 'Solare La Guajira', dLat: 6.6, dLon: 1.4 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 1.16, oilGas: 1.32, minerals: 1.24, agriculture: 1.48, manufacturing: 0.94, tech: 0.92, services: 1.12, defense: 0.96 },
    taxes: { incomeTax: 24, corporateTax: 33, vatTax: 19, energyExcise: 14, tariffs: 8, wealthTax: 1 },
    budget: { healthcare: 5.4, education: 4.6, infrastructure: 2.7, defense: 3.0, welfare: 8.8, researchGreen: 1.2, security: 3.1 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 65,
    unrestPct: 30,
    politicalCapital: 56,
    healthcareQuality: 72,
    educationQuality: 70,
    infrastructureQuality: 65,
    baseApproval: 47,
    socialShares: { workers: 27, middleClass: 22, business: 10, retirees: 10, youth: 16, farmers: 11, greens: 4 },
    totalSeats: 188,
    partyArchetype: 'presidential_mixed',
    alliances: [],
    tradePartners: ['840', '156', '484', '076', '276', '724'],
    energyPartners: ['840', '076', '484'],
    militaryStrength: 62,
    hasNuclearActive: false,
    nextElectionDay: 150,
    electionCycleDays: 1460,
  },

  // 44. CILE
  '152': {
    capital: 'Santiago',
    lat: -33.45,
    lon: -70.66,
    color: '#e11d48',
    populationM: 19.8,
    gdpB: 350,
    gdpGrowthPct: 2.4,
    debtToGdpPct: 41.5,
    spreadBps: 118,
    inflationPct: 3.4,
    unemploymentPct: 8.1,
    energyDemandGW: 15.5,
    plantMix: [
      { type: 'solar', share: 0.34, label: 'Mega-Solare Deserto Atacama', dLat: 9.8, dLon: 1.4 },
      { type: 'hydro', share: 0.28, label: 'Idroelettrico Biobío & Maule', dLat: -3.4, dLon: -1.2 },
      { type: 'wind', share: 0.18, label: 'Eolico Coquimbo & Sud', dLat: 3.2, dLon: -0.5 },
      { type: 'gas', share: 0.20, label: 'GNL Valparaíso & Mejillones', dLat: 0.5, dLon: -0.9 },
    ],
    reserveTarget: 1.16,
    endowment: { energy: 1.24, oilGas: 0.24, minerals: 2.25, agriculture: 1.38, manufacturing: 0.96, tech: 1.06, services: 1.24, defense: 0.92 },
    taxes: { incomeTax: 25, corporateTax: 27, vatTax: 19, energyExcise: 15, tariffs: 5, wealthTax: 0.5 },
    budget: { healthcare: 6.2, education: 5.2, infrastructure: 2.9, defense: 1.7, welfare: 10.6, researchGreen: 1.8, security: 2.2 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 75,
    unrestPct: 20,
    politicalCapital: 64,
    healthcareQuality: 78,
    educationQuality: 77,
    infrastructureQuality: 79,
    baseApproval: 51,
    socialShares: { workers: 24, middleClass: 27, business: 12, retirees: 14, youth: 12, farmers: 6, greens: 5 },
    totalSeats: 155,
    partyArchetype: 'presidential_market',
    alliances: [],
    tradePartners: ['156', '840', '392', '076', '410', '032'],
    energyPartners: ['032', '840', '604'],
    militaryStrength: 58,
    hasNuclearActive: false,
    nextElectionDay: 1410,
    electionCycleDays: 1460,
  },

  // 45. AUSTRALIA
  '036': {
    capital: 'Canberra',
    lat: -35.28,
    lon: 149.13,
    color: '#14b8a6',
    populationM: 27.3,
    gdpB: 1840,
    gdpGrowthPct: 2.2,
    debtToGdpPct: 50.5,
    spreadBps: 42,
    inflationPct: 2.7,
    unemploymentPct: 4.1,
    energyDemandGW: 46.0,
    plants: [
      { name: 'Termoelettrico Nuovo Galles & Queensland', type: 'coal', capacityGW: 21.0, lat: -27.5, lon: 151.2 },
      { name: 'Parchi Solari Outback & Victoria', type: 'solar', capacityGW: 13.8, lat: -33.2, lon: 145.6 },
      { name: 'Eolico Australia Meridionale & Tasmania', type: 'wind', capacityGW: 9.8, lat: -36.8, lon: 140.4 },
      { name: 'Gas Naturale Western Australia', type: 'gas', capacityGW: 7.4, lat: -31.8, lon: 116.5 },
      { name: 'Idroelettrico Snowy Mountains', type: 'hydro', capacityGW: 4.2, lat: -36.3, lon: 148.4 },
    ],
    endowment: { energy: 1.48, oilGas: 1.88, minerals: 2.2, agriculture: 1.62, manufacturing: 0.94, tech: 1.28, services: 1.54, defense: 1.18 },
    taxes: { incomeTax: 33, corporateTax: 30, vatTax: 10, energyExcise: 14, tariffs: 3, wealthTax: 0.5 },
    budget: { healthcare: 7.6, education: 5.5, infrastructure: 3.2, defense: 2.2, welfare: 11.4, researchGreen: 2.2, security: 1.8 },
    governmentType: 'Monarchia Federale Parlamentare',
    leaderTitle: 'Primo Ministro',
    stabilityPct: 86,
    unrestPct: 11,
    politicalCapital: 72,
    healthcareQuality: 89,
    educationQuality: 88,
    infrastructureQuality: 85,
    baseApproval: 57,
    socialShares: { workers: 22, middleClass: 30, business: 14, retirees: 15, youth: 10, farmers: 3, greens: 6 },
    totalSeats: 151,
    partyArchetype: 'eu_center_left',
    alliances: [],
    tradePartners: ['156', '392', '410', '840', '356', '826'],
    energyPartners: ['392', '156', '410', '158', '840'],
    militaryStrength: 74,
    hasNuclearActive: false,
    nextElectionDay: 1120,
    electionCycleDays: 1095,
  },

  // 46. EGITTO
  '818': {
    capital: 'Il Cairo',
    lat: 30.04,
    lon: 31.24,
    color: '#d97706',
    populationM: 115.5,
    gdpB: 410,
    gdpGrowthPct: 3.9,
    debtToGdpPct: 91.0,
    spreadBps: 410,
    inflationPct: 16.5,
    unemploymentPct: 7.1,
    energyDemandGW: 38.0,
    plantMix: [
      { type: 'gas', share: 0.72, label: 'Ciclo Combinato Delta Nilo & Zohr', dLat: 0.8, dLon: 0.4 },
      { type: 'hydro', share: 0.12, label: 'Diga di Assuan', dLat: -6.0, dLon: 1.6 },
      { type: 'solar', share: 0.11, label: 'Parco Solare Benban', dLat: -5.5, dLon: 1.5 },
      { type: 'wind', share: 0.05, label: 'Eolico Golfo di Suez', dLat: -1.8, dLon: 1.8 },
    ],
    reserveTarget: 1.07,
    endowment: { energy: 1.04, oilGas: 1.18, minerals: 0.88, agriculture: 1.12, manufacturing: 0.96, tech: 0.84, services: 1.24, defense: 1.24 },
    taxes: { incomeTax: 20, corporateTax: 23, vatTax: 14, energyExcise: 10, tariffs: 12, wealthTax: 0 },
    budget: { healthcare: 3.4, education: 3.8, infrastructure: 4.2, defense: 2.2, welfare: 7.4, researchGreen: 1.0, security: 3.0 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 65,
    unrestPct: 28,
    politicalCapital: 72,
    healthcareQuality: 61,
    educationQuality: 63,
    infrastructureQuality: 68,
    baseApproval: 52,
    socialShares: { workers: 26, middleClass: 19, business: 9, retirees: 7, youth: 23, farmers: 14, greens: 2 },
    totalSeats: 596,
    partyArchetype: 'dominant_bloc',
    alliances: ['BRICS+', 'UA_AFRICA'],
    tradePartners: ['156', '682', '840', '380', '792', '784'],
    energyPartners: ['682', '376', '380', '300'],
    militaryStrength: 77,
    hasNuclearActive: false,
    nextElectionDay: 1460,
    electionCycleDays: 1825,
  },

  // 47. SUDAFRICA
  '710': {
    capital: 'Pretoria',
    lat: -25.75,
    lon: 28.19,
    color: '#10b981',
    populationM: 63.2,
    gdpB: 425,
    gdpGrowthPct: 1.7,
    debtToGdpPct: 75.5,
    spreadBps: 295,
    inflationPct: 4.6,
    unemploymentPct: 31.2,
    energyDemandGW: 34.0,
    plantMix: [
      { type: 'coal', share: 0.66, label: 'Termoelettrico Mpumalanga', dLat: -0.4, dLon: 1.4 },
      { type: 'solar', share: 0.14, label: 'Solare Capo Settentrionale', dLat: -3.2, dLon: -6.2 },
      { type: 'wind', share: 0.12, label: 'Eolico Capo Orientale', dLat: -7.1, dLon: -2.4 },
      { type: 'nuclear', share: 0.08, label: 'Nucleare Koeberg', dLat: -7.9, dLon: -9.7 },
    ],
    reserveTarget: 1.03,
    endowment: { energy: 0.94, oilGas: 0.42, minerals: 2.1, agriculture: 1.24, manufacturing: 1.08, tech: 0.96, services: 1.28, defense: 0.98 },
    taxes: { incomeTax: 29, corporateTax: 27, vatTax: 15, energyExcise: 15, tariffs: 9, wealthTax: 0.5 },
    budget: { healthcare: 5.2, education: 6.0, infrastructure: 2.6, defense: 1.1, welfare: 11.2, researchGreen: 1.4, security: 3.1 },
    governmentType: 'Repubblica Parlamentare',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 63,
    unrestPct: 34,
    politicalCapital: 58,
    healthcareQuality: 62,
    educationQuality: 65,
    infrastructureQuality: 66,
    baseApproval: 47,
    socialShares: { workers: 29, middleClass: 20, business: 11, retirees: 9, youth: 21, farmers: 7, greens: 3 },
    totalSeats: 400,
    partyArchetype: 'eu_center_left',
    alliances: ['BRICS+', 'UA_AFRICA'],
    tradePartners: ['156', '276', '840', '356', '392', '826'],
    energyPartners: ['682', '566', '508', '156'],
    militaryStrength: 62,
    hasNuclearActive: true,
    nextElectionDay: 1245,
    electionCycleDays: 1825,
  },

  // 48. NIGERIA
  '566': {
    capital: 'Abuja',
    lat: 9.06,
    lon: 7.49,
    color: '#059669',
    populationM: 232.0,
    gdpB: 315,
    gdpGrowthPct: 3.4,
    debtToGdpPct: 47.0,
    spreadBps: 495,
    inflationPct: 19.5,
    unemploymentPct: 11.4,
    energyDemandGW: 16.0,
    plantMix: [
      { type: 'gas', share: 0.66, label: 'Turbine Gas Delta del Niger & Lagos', dLat: -2.6, dLon: -3.2 },
      { type: 'hydro', share: 0.24, label: 'Idroelettrico Kainji & Shiroro', dLat: 0.8, dLon: -2.9 },
      { type: 'solar', share: 0.10, label: 'Solare Kano & Nord', dLat: 2.9, dLon: 1.0 },
    ],
    reserveTarget: 1.03,
    endowment: { energy: 0.94, oilGas: 1.98, minerals: 1.08, agriculture: 1.38, manufacturing: 0.88, tech: 0.88, services: 1.12, defense: 0.92 },
    taxes: { incomeTax: 18, corporateTax: 28, vatTax: 10, energyExcise: 8, tariffs: 14, wealthTax: 0 },
    budget: { healthcare: 2.8, education: 3.1, infrastructure: 3.2, defense: 1.4, welfare: 4.5, researchGreen: 0.8, security: 3.0 },
    governmentType: 'Repubblica Federale Presidenziale',
    leaderTitle: 'Presidente della Federazione',
    stabilityPct: 58,
    unrestPct: 36,
    politicalCapital: 60,
    healthcareQuality: 50,
    educationQuality: 53,
    infrastructureQuality: 52,
    baseApproval: 46,
    socialShares: { workers: 24, middleClass: 16, business: 10, retirees: 5, youth: 26, farmers: 17, greens: 2 },
    totalSeats: 360,
    partyArchetype: 'presidential_mixed',
    alliances: ['UA_AFRICA'],
    tradePartners: ['156', '356', '528', '724', '250', '840'],
    energyPartners: ['724', '250', '356', '528', '380'],
    militaryStrength: 62,
    hasNuclearActive: false,
    nextElectionDay: 420,
    electionCycleDays: 1460,
  },

  // 49. ALGERIA
  '012': {
    capital: 'Algeri',
    lat: 36.75,
    lon: 3.04,
    color: '#22c55e',
    populationM: 46.9,
    gdpB: 268,
    gdpGrowthPct: 3.3,
    debtToGdpPct: 52.0,
    spreadBps: 240,
    inflationPct: 5.4,
    unemploymentPct: 11.2,
    energyDemandGW: 19.5,
    plantMix: [
      { type: 'gas', share: 0.88, label: 'Turbine Gas Hassi R’Mel & Algeri', dLat: -3.2, dLon: 0.2 },
      { type: 'solar', share: 0.12, label: 'Solare Sahara Settentrionale', dLat: -4.8, dLon: 1.8 },
    ],
    reserveTarget: 1.18,
    endowment: { energy: 1.42, oilGas: 2.25, minerals: 1.14, agriculture: 0.88, manufacturing: 0.84, tech: 0.72, services: 0.92, defense: 1.18 },
    taxes: { incomeTax: 22, corporateTax: 24, vatTax: 19, energyExcise: 8, tariffs: 15, wealthTax: 0 },
    budget: { healthcare: 4.5, education: 5.2, infrastructure: 3.6, defense: 5.4, welfare: 9.6, researchGreen: 1.0, security: 2.8 },
    governmentType: 'Repubblica Semipresidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 71,
    unrestPct: 22,
    politicalCapital: 72,
    healthcareQuality: 66,
    educationQuality: 68,
    infrastructureQuality: 67,
    baseApproval: 56,
    socialShares: { workers: 26, middleClass: 21, business: 9, retirees: 9, youth: 21, farmers: 12, greens: 2 },
    totalSeats: 407,
    partyArchetype: 'dominant_bloc',
    alliances: ['UA_AFRICA'],
    tradePartners: ['380', '250', '724', '156', '792', '276'],
    energyPartners: ['380', '724', '250', '792', '300'],
    militaryStrength: 70,
    hasNuclearActive: false,
    nextElectionDay: 1345,
    electionCycleDays: 1825,
  },

  // 50. MAROCCO
  '504': {
    capital: 'Rabat',
    lat: 34.02,
    lon: -6.83,
    color: '#dc2626',
    populationM: 38.1,
    gdpB: 162,
    gdpGrowthPct: 3.5,
    debtToGdpPct: 69.5,
    spreadBps: 190,
    inflationPct: 2.8,
    unemploymentPct: 12.1,
    energyDemandGW: 10.2,
    plantMix: [
      { type: 'coal', share: 0.42, label: 'Termoelettrico Jorf Lasfar & Safi', dLat: -1.1, dLon: -1.8 },
      { type: 'solar', share: 0.28, label: 'Complesso Solare Noor Ouarzazate', dLat: -3.1, dLon: -0.1 },
      { type: 'wind', share: 0.22, label: 'Eolico Tangeri & Tarfaya', dLat: 1.6, dLon: 1.1 },
      { type: 'gas', share: 0.08, label: 'Ciclo Combinato Tahaddart', dLat: 1.4, dLon: 0.9 },
    ],
    reserveTarget: 1.11,
    endowment: { energy: 1.04, oilGas: 0.22, minerals: 1.62, agriculture: 1.32, manufacturing: 1.24, tech: 0.96, services: 1.24, defense: 0.96 },
    taxes: { incomeTax: 24, corporateTax: 22, vatTax: 20, energyExcise: 14, tariffs: 10, wealthTax: 0 },
    budget: { healthcare: 4.2, education: 5.1, infrastructure: 3.8, defense: 3.6, welfare: 7.4, researchGreen: 1.6, security: 2.5 },
    governmentType: 'Monarchia Costituzionale',
    leaderTitle: 'Capo del Governo',
    stabilityPct: 76,
    unrestPct: 18,
    politicalCapital: 72,
    healthcareQuality: 65,
    educationQuality: 67,
    infrastructureQuality: 74,
    baseApproval: 57,
    socialShares: { workers: 25, middleClass: 21, business: 11, retirees: 9, youth: 19, farmers: 12, greens: 3 },
    totalSeats: 395,
    partyArchetype: 'eu_center_right',
    alliances: ['UA_AFRICA'],
    tradePartners: ['724', '250', '380', '276', '840', '156'],
    energyPartners: ['724', '840', '682', '250'],
    militaryStrength: 62,
    hasNuclearActive: false,
    nextElectionDay: 250,
    electionCycleDays: 1825,
  },

  // 51. KAZAKISTAN
  '398': {
    capital: 'Astana',
    lat: 51.17,
    lon: 71.45,
    color: '#0ea5e9',
    populationM: 20.3,
    gdpB: 295,
    gdpGrowthPct: 4.2,
    debtToGdpPct: 24.5,
    spreadBps: 155,
    inflationPct: 7.2,
    unemploymentPct: 4.7,
    energyDemandGW: 19.0,
    plantMix: [
      { type: 'coal', share: 0.58, label: 'Termoelettrico Ekibastuz & Pavlodar', dLat: 0.6, dLon: 3.8 },
      { type: 'gas', share: 0.24, label: 'Gas Ovest & Almaty', dLat: -4.2, dLon: -14.5 },
      { type: 'hydro', share: 0.12, label: 'Idroelettrico Irtysh', dLat: -1.4, dLon: 11.2 },
      { type: 'wind', share: 0.06, label: 'Eolico Steppe Centrali', dLat: -0.6, dLon: 1.5 },
    ],
    reserveTarget: 1.12,
    endowment: { energy: 1.32, oilGas: 2.05, minerals: 2.15, agriculture: 1.38, manufacturing: 0.92, tech: 0.86, services: 1.02, defense: 0.88 },
    taxes: { incomeTax: 15, corporateTax: 20, vatTax: 12, energyExcise: 10, tariffs: 9, wealthTax: 0 },
    budget: { healthcare: 4.0, education: 4.4, infrastructure: 3.6, defense: 1.2, welfare: 8.2, researchGreen: 1.1, security: 2.2 },
    governmentType: 'Repubblica Presidenziale',
    leaderTitle: 'Presidente della Repubblica',
    stabilityPct: 75,
    unrestPct: 18,
    politicalCapital: 74,
    healthcareQuality: 69,
    educationQuality: 75,
    infrastructureQuality: 71,
    baseApproval: 59,
    socialShares: { workers: 26, middleClass: 23, business: 11, retirees: 11, youth: 16, farmers: 10, greens: 3 },
    totalSeats: 98,
    partyArchetype: 'dominant_bloc',
    alliances: [],
    tradePartners: ['156', '643', '380', '528', '276', '792'],
    energyPartners: ['156', '380', '643', '276'],
    militaryStrength: 58,
    hasNuclearActive: false,
    nextElectionDay: 810,
    electionCycleDays: 1825,
  },
};

// ============================================================================
// REALISTIC METADATA FOR NOTABLE NON-MAJOR NATIONS (SO EVERY NATION FEELS REAL)
// ============================================================================

const MINOR_NATION_HINTS: Record<string, MinorNationHint> = {
  '554': { capital: 'Wellington', populationM: 5.3, gdpB: 268, debtToGdpPct: 45, inflationPct: 2.4 },
  '458': { capital: 'Kuala Lumpur', populationM: 34.8, gdpB: 455, debtToGdpPct: 64, inflationPct: 2.3, oilRich: true },
  '608': { capital: 'Manila', populationM: 118.5, gdpB: 490, debtToGdpPct: 60, inflationPct: 3.4 },
  '050': { capital: 'Dacca', populationM: 174.0, gdpB: 465, debtToGdpPct: 39, inflationPct: 8.2 },
  '604': { capital: 'Lima', populationM: 34.5, gdpB: 290, debtToGdpPct: 34, inflationPct: 2.6, mineralRich: true },
  '862': { capital: 'Caracas', populationM: 28.8, gdpB: 108, debtToGdpPct: 145, inflationPct: 38.0, oilRich: true },
  '218': { capital: 'Quito', populationM: 18.4, gdpB: 124, debtToGdpPct: 56, inflationPct: 2.1, oilRich: true },
  '858': { capital: 'Montevideo', populationM: 3.4, gdpB: 84, debtToGdpPct: 62, inflationPct: 4.8 },
  '600': { capital: 'Asunción', populationM: 6.9, gdpB: 46, debtToGdpPct: 39, inflationPct: 3.8 },
  '068': { capital: 'La Paz', populationM: 12.5, gdpB: 48, debtToGdpPct: 82, inflationPct: 5.5, mineralRich: true },
  '192': { capital: 'L’Avana', populationM: 11.0, gdpB: 96, debtToGdpPct: 95, inflationPct: 22.0 },
  '214': { capital: 'Santo Domingo', populationM: 11.4, gdpB: 132, debtToGdpPct: 58, inflationPct: 3.7 },
  '188': { capital: 'San José', populationM: 5.2, gdpB: 96, debtToGdpPct: 60, inflationPct: 1.8 },
  '591': { capital: 'Panama', populationM: 4.5, gdpB: 89, debtToGdpPct: 59, inflationPct: 1.9 },
  '320': { capital: 'Città del Guatemala', populationM: 18.4, gdpB: 114, debtToGdpPct: 28, inflationPct: 3.6 },
  '100': { capital: 'Sofia', populationM: 6.4, gdpB: 112, debtToGdpPct: 24, inflationPct: 2.7, hasNuclearActive: true },
  '191': { capital: 'Zagabria', populationM: 3.85, gdpB: 94, debtToGdpPct: 59, inflationPct: 2.8 },
  '703': { capital: 'Bratislava', populationM: 5.4, gdpB: 146, debtToGdpPct: 58, inflationPct: 2.9, hasNuclearActive: true },
  '705': { capital: 'Lubiana', populationM: 2.12, gdpB: 75, debtToGdpPct: 67, inflationPct: 2.3, hasNuclearActive: true },
  '440': { capital: 'Vilnius', populationM: 2.88, gdpB: 86, debtToGdpPct: 39, inflationPct: 2.4 },
  '428': { capital: 'Riga', populationM: 1.86, gdpB: 47, debtToGdpPct: 45, inflationPct: 2.3 },
  '233': { capital: 'Tallinn', populationM: 1.37, gdpB: 45, debtToGdpPct: 23, inflationPct: 3.1 },
  '442': { capital: 'Lussemburgo', populationM: 0.68, gdpB: 94, debtToGdpPct: 27, inflationPct: 2.2 },
  '196': { capital: 'Nicosia', populationM: 1.28, gdpB: 36, debtToGdpPct: 69, inflationPct: 2.3 },
  '352': { capital: 'Reykjavík', populationM: 0.4, gdpB: 34, debtToGdpPct: 61, inflationPct: 4.2 },
  '688': { capital: 'Belgrado', populationM: 6.6, gdpB: 88, debtToGdpPct: 49, inflationPct: 3.9 },
  '112': { capital: 'Minsk', populationM: 9.1, gdpB: 75, debtToGdpPct: 42, inflationPct: 6.0, hasNuclearActive: true },
  '008': { capital: 'Tirana', populationM: 2.75, gdpB: 26, debtToGdpPct: 58, inflationPct: 2.5 },
  '070': { capital: 'Sarajevo', populationM: 3.2, gdpB: 29, debtToGdpPct: 31, inflationPct: 2.8 },
  '498': { capital: 'Chișinău', populationM: 2.5, gdpB: 18, debtToGdpPct: 36, inflationPct: 4.8 },
  '807': { capital: 'Skopje', populationM: 1.82, gdpB: 17, debtToGdpPct: 56, inflationPct: 3.4 },
  '499': { capital: 'Podgorica', populationM: 0.62, gdpB: 8.5, debtToGdpPct: 61, inflationPct: 3.2 },
  '268': { capital: 'Tbilisi', populationM: 3.7, gdpB: 35, debtToGdpPct: 38, inflationPct: 2.9 },
  '051': { capital: 'Yerevan', populationM: 2.95, gdpB: 27, debtToGdpPct: 49, inflationPct: 2.4, hasNuclearActive: true },
  '031': { capital: 'Baku', populationM: 10.2, gdpB: 82, debtToGdpPct: 21, inflationPct: 3.2, oilRich: true },
  '860': { capital: 'Tashkent', populationM: 37.2, gdpB: 118, debtToGdpPct: 36, inflationPct: 8.5, mineralRich: true },
  '795': { capital: 'Aşgabat', populationM: 6.6, gdpB: 68, debtToGdpPct: 14, inflationPct: 5.4, oilRich: true },
  '368': { capital: 'Baghdad', populationM: 46.0, gdpB: 278, debtToGdpPct: 46, inflationPct: 4.2, oilRich: true },
  '414': { capital: 'Madinat al-Kuwait', populationM: 4.9, gdpB: 168, debtToGdpPct: 8, inflationPct: 2.6, oilRich: true },
  '512': { capital: 'Mascate', populationM: 5.1, gdpB: 115, debtToGdpPct: 35, inflationPct: 1.5, oilRich: true },
  '400': { capital: 'Amman', populationM: 11.5, gdpB: 55, debtToGdpPct: 89, inflationPct: 2.4 },
  '422': { capital: 'Beirut', populationM: 5.3, gdpB: 22, debtToGdpPct: 175, inflationPct: 28.0 },
  '760': { capital: 'Damasco', populationM: 23.8, gdpB: 24, debtToGdpPct: 110, inflationPct: 35.0 },
  '887': { capital: 'Sana’a', populationM: 35.0, gdpB: 21, debtToGdpPct: 76, inflationPct: 24.0 },
  '144': { capital: 'Colombo', populationM: 22.0, gdpB: 92, debtToGdpPct: 108, inflationPct: 4.5 },
  '104': { capital: 'Naypyidaw', populationM: 54.8, gdpB: 68, debtToGdpPct: 62, inflationPct: 14.0 },
  '116': { capital: 'Phnom Penh', populationM: 17.2, gdpB: 48, debtToGdpPct: 36, inflationPct: 2.9 },
  '524': { capital: 'Katmandu', populationM: 31.2, gdpB: 46, debtToGdpPct: 44, inflationPct: 5.2 },
  '496': { capital: 'Ulan Bator', populationM: 3.5, gdpB: 24, debtToGdpPct: 46, inflationPct: 6.4, mineralRich: true },
  '408': { capital: 'Pyongyang', populationM: 26.2, gdpB: 32, debtToGdpPct: 48, inflationPct: 9.0 },
  '004': { capital: 'Kabul', populationM: 43.0, gdpB: 18, debtToGdpPct: 18, inflationPct: 6.5 },
  '231': { capital: 'Addis Abeba', populationM: 130.0, gdpB: 168, debtToGdpPct: 38, inflationPct: 18.0 },
  '404': { capital: 'Nairobi', populationM: 56.5, gdpB: 122, debtToGdpPct: 69, inflationPct: 5.4 },
  '834': { capital: 'Dodoma', populationM: 68.5, gdpB: 88, debtToGdpPct: 44, inflationPct: 3.5 },
  '288': { capital: 'Accra', populationM: 34.8, gdpB: 82, debtToGdpPct: 79, inflationPct: 14.5, mineralRich: true },
  '384': { capital: 'Yamoussoukro', populationM: 29.8, gdpB: 90, debtToGdpPct: 57, inflationPct: 3.4 },
  '686': { capital: 'Dakar', populationM: 18.6, gdpB: 38, debtToGdpPct: 72, inflationPct: 3.2, oilRich: true },
  '024': { capital: 'Luanda', populationM: 37.8, gdpB: 118, debtToGdpPct: 66, inflationPct: 16.0, oilRich: true },
  '788': { capital: 'Tunisi', populationM: 12.6, gdpB: 54, debtToGdpPct: 82, inflationPct: 6.8 },
  '434': { capital: 'Tripoli', populationM: 7.0, gdpB: 52, debtToGdpPct: 32, inflationPct: 3.8, oilRich: true },
  '180': { capital: 'Kinshasa', populationM: 106.0, gdpB: 76, debtToGdpPct: 24, inflationPct: 12.5, mineralRich: true },
  '120': { capital: 'Yaoundé', populationM: 29.3, gdpB: 54, debtToGdpPct: 43, inflationPct: 4.8 },
  '800': { capital: 'Kampala', populationM: 50.0, gdpB: 58, debtToGdpPct: 50, inflationPct: 4.1 },
  '894': { capital: 'Lusaka', populationM: 21.2, gdpB: 31, debtToGdpPct: 84, inflationPct: 9.8, mineralRich: true },
  '716': { capital: 'Harare', populationM: 17.0, gdpB: 36, debtToGdpPct: 76, inflationPct: 18.0, mineralRich: true },
  '508': { capital: 'Maputo', populationM: 34.8, gdpB: 25, debtToGdpPct: 91, inflationPct: 5.5, oilRich: true },
  '450': { capital: 'Antananarivo', populationM: 31.2, gdpB: 18, debtToGdpPct: 52, inflationPct: 7.4 },
  '516': { capital: 'Windhoek', populationM: 2.7, gdpB: 14, debtToGdpPct: 66, inflationPct: 4.6, mineralRich: true },
  '072': { capital: 'Gaborone', populationM: 2.7, gdpB: 22, debtToGdpPct: 21, inflationPct: 3.4, mineralRich: true },
  '729': { capital: 'Khartum', populationM: 49.0, gdpB: 28, debtToGdpPct: 148, inflationPct: 42.0 },
  '598': { capital: 'Port Moresby', populationM: 10.6, gdpB: 33, debtToGdpPct: 52, inflationPct: 4.4, oilRich: true },
  '630': { capital: 'San Juan', populationM: 3.2, gdpB: 122, debtToGdpPct: 68, inflationPct: 2.3 },
  '328': { capital: 'Georgetown', populationM: 0.82, gdpB: 26, debtToGdpPct: 25, inflationPct: 3.4, oilRich: true },
};

// ============================================================================
// DETERMINISTIC HELPERS
// ============================================================================

function hashIso(isoNum: string): number {
  let h = 2166136261;
  for (let i = 0; i < isoNum.length; i++) {
    h ^= isoNum.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return Math.abs(h);
}

function seededUnit(isoNum: string, salt: number): number {
  const h = hashIso(`${isoNum}:${salt}`);
  return (h % 10000) / 10000;
}

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round1(v: number): number {
  return Math.round(v * 10) / 10;
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

const MINOR_COLOR_PALETTE = HOI4_MINOR_PALETTE;

function buildPowerPlant(
  isoNum: string,
  idx: number,
  seed: PlantSeed
): PowerPlant {
  const bp = PLANT_BLUEPRINTS[seed.type];
  const scale = seed.capacityGW / bp.capacityGW;
  // Legacy baseline grid upkeep is scaled gently so huge national fleets remain fiscally realistic
  const maintenanceMonthlyB = round2(Math.max(0.01, bp.maintenanceMonthlyB * scale * 0.34));
  const costB = round2(Math.max(0.4, bp.costB * scale));
  return {
    id: `pl_${isoNum}_${idx + 1}`,
    name: seed.name,
    type: seed.type,
    capacityGW: round2(seed.capacityGW),
    lat: round2(clamp(seed.lat, -75, 78)),
    lon: round2(clamp(seed.lon, -179, 179)),
    buildDaysLeft: 0,
    totalBuildDays: bp.buildDays,
    costB,
    maintenanceMonthlyB,
    co2PerGW: bp.co2PerGW,
  };
}

function buildArchetypeParties(
  isoNum: string,
  totalSeats: number,
  archetype: NonNullable<MajorNationSeed['partyArchetype']>
): PoliticalParty[] {
  const templates: Record<
    NonNullable<MajorNationSeed['partyArchetype']>,
    Array<Omit<PartySeed, 'id' | 'seats' | 'supportPct'> & { share: number }>
  > = {
    eu_center_right: [
      { name: 'Sinistra Verde', shortName: 'VER', color: '#22c55e', econAxis: -0.72, socialAxis: -0.72, greenAxis: 0.9, inCoalition: false, share: 0.11 },
      { name: 'Partito Socialdemocratico', shortName: 'SOC', color: '#ef4444', econAxis: -0.4, socialAxis: -0.45, greenAxis: 0.5, inCoalition: false, share: 0.21 },
      { name: 'Centro Liberale', shortName: 'LIB', color: '#f59e0b', econAxis: 0.35, socialAxis: -0.25, greenAxis: 0.25, inCoalition: true, share: 0.22 },
      { name: 'Unione Cristiano-Conservatrice', shortName: 'CON', color: '#2563eb', econAxis: 0.55, socialAxis: 0.48, greenAxis: -0.15, inCoalition: true, share: 0.33 },
      { name: 'Destra Sovranista', shortName: 'SOV', color: '#1e3a8a', econAxis: 0.68, socialAxis: 0.85, greenAxis: -0.65, inCoalition: false, share: 0.13 },
    ],
    eu_center_left: [
      { name: 'Ecologisti & Sinistra', shortName: 'ECO', color: '#10b981', econAxis: -0.76, socialAxis: -0.72, greenAxis: 0.9, inCoalition: true, share: 0.14 },
      { name: 'Alleanza Socialdemocratica', shortName: 'PSD', color: '#ef4444', econAxis: -0.42, socialAxis: -0.48, greenAxis: 0.55, inCoalition: true, share: 0.34 },
      { name: 'Partito Riformista di Centro', shortName: 'RIF', color: '#eab308', econAxis: 0.18, socialAxis: -0.18, greenAxis: 0.28, inCoalition: true, share: 0.12 },
      { name: 'Partito Popolare Moderato', shortName: 'MOD', color: '#2563eb', econAxis: 0.52, socialAxis: 0.42, greenAxis: -0.15, inCoalition: false, share: 0.26 },
      { name: 'Blocco Nazional-Conservatore', shortName: 'NAZ', color: '#0f172a', econAxis: 0.65, socialAxis: 0.82, greenAxis: -0.62, inCoalition: false, share: 0.14 },
    ],
    nordic_coalition: [
      { name: 'Sinistra Ecologica', shortName: 'V-ECO', color: '#16a34a', econAxis: -0.74, socialAxis: -0.75, greenAxis: 0.92, inCoalition: false, share: 0.12 },
      { name: 'Socialdemocratici', shortName: 'SD', color: '#e11d48', econAxis: -0.38, socialAxis: -0.52, greenAxis: 0.6, inCoalition: false, share: 0.26 },
      { name: 'Partito di Centro & Agrario', shortName: 'CEN', color: '#14b8a6', econAxis: 0.15, socialAxis: -0.15, greenAxis: 0.45, inCoalition: true, share: 0.15 },
      { name: 'Partito Moderato Liberale', shortName: 'MOD', color: '#2563eb', econAxis: 0.55, socialAxis: 0.15, greenAxis: 0.2, inCoalition: true, share: 0.28 },
      { name: 'Conservatori Nazionali', shortName: 'KON', color: '#1e3a8a', econAxis: 0.62, socialAxis: 0.75, greenAxis: -0.45, inCoalition: true, share: 0.19 },
    ],
    presidential_market: [
      { name: 'Fronte Progressista', shortName: 'PRG', color: '#dc2626', econAxis: -0.72, socialAxis: -0.6, greenAxis: 0.68, inCoalition: false, share: 0.14 },
      { name: 'Partito Democratico Sociale', shortName: 'PDS', color: '#f97316', econAxis: -0.32, socialAxis: -0.35, greenAxis: 0.4, inCoalition: false, share: 0.24 },
      { name: 'Alleanza Civica', shortName: 'CIV', color: '#a855f7', econAxis: 0.18, socialAxis: -0.1, greenAxis: 0.2, inCoalition: true, share: 0.16 },
      { name: 'Partito Liberale di Mercato', shortName: 'PLM', color: '#2563eb', econAxis: 0.68, socialAxis: 0.35, greenAxis: -0.15, inCoalition: true, share: 0.32 },
      { name: 'Destra Tradizionale', shortName: 'TRA', color: '#1e293b', econAxis: 0.78, socialAxis: 0.82, greenAxis: -0.55, inCoalition: true, share: 0.14 },
    ],
    presidential_mixed: [
      { name: 'Movimento Popolare', shortName: 'POP', color: '#dc2626', econAxis: -0.65, socialAxis: -0.35, greenAxis: 0.45, inCoalition: true, share: 0.22 },
      { name: 'Coalizione Nazionale Riformista', shortName: 'CNR', color: '#f59e0b', econAxis: -0.18, socialAxis: 0.1, greenAxis: 0.2, inCoalition: true, share: 0.34 },
      { name: 'Verdi & Civici', shortName: 'CIV', color: '#10b981', econAxis: -0.25, socialAxis: -0.5, greenAxis: 0.82, inCoalition: false, share: 0.08 },
      { name: 'Partito Impresa & Mercato', shortName: 'PIM', color: '#0284c7', econAxis: 0.56, socialAxis: 0.32, greenAxis: -0.15, inCoalition: false, share: 0.22 },
      { name: 'Blocco Conservatore', shortName: 'CON', color: '#4f46e5', econAxis: 0.62, socialAxis: 0.76, greenAxis: -0.48, inCoalition: false, share: 0.14 },
    ],
    dominant_bloc: [
      { name: 'Ala Sociale & Lavoro', shortName: 'SOC', color: '#ef4444', econAxis: -0.62, socialAxis: 0.15, greenAxis: 0.15, inCoalition: false, share: 0.12 },
      { name: 'Fronte Riformista Civico', shortName: 'RIF', color: '#38bdf8', econAxis: 0.32, socialAxis: -0.3, greenAxis: 0.4, inCoalition: false, share: 0.14 },
      { name: 'Blocco Tecnocratico', shortName: 'TEC', color: '#f59e0b', econAxis: 0.25, socialAxis: 0.3, greenAxis: 0.15, inCoalition: true, share: 0.18 },
      { name: 'Partito di Governo Nazionale', shortName: 'GOV', color: '#1d4ed8', econAxis: 0.15, socialAxis: 0.72, greenAxis: -0.22, inCoalition: true, share: 0.48 },
      { name: 'Conservatori Tradizionalisti', shortName: 'TRA', color: '#0f766e', econAxis: 0.42, socialAxis: 0.86, greenAxis: -0.5, inCoalition: false, share: 0.08 },
    ],
    gulf_council: [
      { name: 'Commissione Riforme & Giovani', shortName: 'GIO', color: '#38bdf8', econAxis: 0.28, socialAxis: -0.2, greenAxis: 0.45, inCoalition: false, share: 0.14 },
      { name: 'Comitato Sviluppo Economico', shortName: 'SVI', color: '#f59e0b', econAxis: 0.65, socialAxis: 0.2, greenAxis: 0.25, inCoalition: true, share: 0.26 },
      { name: 'Consiglio Reale & Governo', shortName: 'GOV', color: '#16a34a', econAxis: 0.45, socialAxis: 0.68, greenAxis: 0.05, inCoalition: true, share: 0.44 },
      { name: 'Camera Commercio & Finanza', shortName: 'FIN', color: '#0ea5e9', econAxis: 0.78, socialAxis: 0.35, greenAxis: -0.1, inCoalition: false, share: 0.1 },
      { name: 'Assemblea Tradizionale', shortName: 'TRA', color: '#7c3aed', econAxis: 0.2, socialAxis: 0.88, greenAxis: -0.35, inCoalition: false, share: 0.06 },
    ],
  };

  const rows = templates[archetype];
  let assigned = 0;
  return rows.map((r, idx) => {
    const seats =
      idx === rows.length - 1
        ? Math.max(1, totalSeats - assigned)
        : Math.max(1, Math.round(r.share * totalSeats));
    assigned += seats;
    return {
      id: `p_${isoNum}_${idx + 1}`,
      name: r.name,
      shortName: r.shortName,
      color: r.color,
      seats,
      econAxis: r.econAxis,
      socialAxis: r.socialAxis,
      greenAxis: r.greenAxis,
      inCoalition: r.inCoalition,
      isPlayerParty: false,
      supportPct: round1(r.share * 100),
    };
  });
}

function finalizeParties(
  rawParties: PoliticalParty[],
  totalSeats: number,
  isPlayerNation: boolean,
  playerRole: PlayerRole
): PoliticalParty[] {
  const parties = rawParties.map((p) => ({ ...p, isPlayerParty: false }));

  // Enforce exact seat sum === totalSeats
  const sum = parties.reduce((s, p) => s + p.seats, 0);
  if (sum !== totalSeats && parties.length > 0) {
    const largest = parties.reduce((a, b) => (b.seats > a.seats ? b : a), parties[0]);
    largest.seats = Math.max(1, largest.seats + (totalSeats - sum));
  }

  // Ensure at least one coalition party and one opposition party
  if (!parties.some((p) => p.inCoalition) && parties.length > 0) {
    parties[0].inCoalition = true;
  }
  if (!parties.some((p) => !p.inCoalition) && parties.length > 1) {
    parties[parties.length - 1].inCoalition = false;
  }

  // Assign player party if this is the player's nation
  if (isPlayerNation) {
    const pool =
      playerRole === 'government'
        ? parties.filter((p) => p.inCoalition)
        : parties.filter((p) => !p.inCoalition);
    const chosen = (pool.length > 0 ? pool : parties).reduce(
      (best, cur) => (cur.seats > best.seats ? cur : best),
      (pool.length > 0 ? pool : parties)[0]
    );
    chosen.isPlayerParty = true;
  }

  return parties;
}

function buildSocialGroups(
  shares: Record<SocialGroupId, number>,
  baseApproval: number,
  inflationPct: number,
  unemploymentPct: number,
  unrestPct: number,
  offsets?: Partial<Record<SocialGroupId, number>>
): SocialGroupState[] {
  // Normalize shares to sum exactly to 100
  const rawSum = SOCIAL_GROUP_ORDER.reduce((s, id) => s + shares[id], 0);
  let assigned = 0;
  const normShares: Record<SocialGroupId, number> = { ...shares };
  SOCIAL_GROUP_ORDER.forEach((id, idx) => {
    if (idx === SOCIAL_GROUP_ORDER.length - 1) {
      normShares[id] = Math.max(1, 100 - assigned);
    } else {
      normShares[id] = Math.max(1, Math.round((shares[id] / Math.max(1, rawSum)) * 100));
      assigned += normShares[id];
    }
  });

  const inflationDrag = Math.max(0, inflationPct - 2.5) * 1.4;
  const unempDrag = Math.max(0, unemploymentPct - 5.5) * 0.9;

  return SOCIAL_GROUP_ORDER.map((id) => {
    const meta = SOCIAL_GROUP_META[id];
    const offset = offsets?.[id] ?? 0;
    const approval = round1(clamp(baseApproval + offset, 18, 86));
    const incomeDelta =
      id === 'business'
        ? 4 - inflationDrag * 0.4
        : id === 'workers' || id === 'youth'
          ? -inflationDrag * 0.85 - unempDrag * 0.7
          : -inflationDrag * 0.65;
    const disposableIncomeIdx = round1(clamp(100 + incomeDelta, 72, 118));
    const strikeBase =
      id === 'workers' || id === 'farmers'
        ? (100 - approval) * 0.45 + unrestPct * 0.42
        : id === 'youth' || id === 'greens'
          ? (100 - approval) * 0.35 + unrestPct * 0.35
          : (100 - approval) * 0.25 + unrestPct * 0.25;
    return {
      id,
      name: meta.name,
      sharePct: normShares[id],
      approval,
      disposableIncomeIdx,
      strikeRisk: round1(clamp(strikeBase, 4, 85)),
      priorityLabel: meta.priorityLabel,
    };
  });
}

function buildResources(
  gdpB: number,
  energyDemandGW: number,
  energySupplyGW: number,
  electricityPriceIdx: number,
  endowment: Record<ResourceId, number>,
  isWarOrSanctioned: boolean
): { resources: Record<ResourceId, ResourceBalance>; tradeBalanceMonthlyB: number } {
  const gdpScale = Math.pow(Math.max(4, gdpB), 0.76);
  const sectorWeights: Record<ResourceId, number> = {
    energy: 1,
    oilGas: 0.42,
    minerals: 0.36,
    agriculture: 0.32,
    manufacturing: 0.54,
    tech: 0.46,
    services: 0.68,
    defense: 0.24,
  };

  const resources = {} as Record<ResourceId, ResourceBalance>;
  let weightedNet = 0;

  for (const id of RESOURCE_ORDER) {
    if (id === 'energy') {
      const shortagePct =
        energyDemandGW > energySupplyGW
          ? round1(clamp(((energyDemandGW - energySupplyGW) / energyDemandGW) * 100, 0, 100))
          : 0;
      resources.energy = {
        production: round2(energySupplyGW),
        demand: round2(energyDemandGW),
        netExport: round2(energySupplyGW - energyDemandGW),
        shortagePct,
        localPriceIdx: round1(electricityPriceIdx),
      };
      continue;
    }

    const demand = round2(gdpScale * sectorWeights[id]);
    const production = round2(demand * endowment[id]);
    const netExport = round2(production - demand);
    const deficitRatio = demand > production ? (demand - production) / Math.max(0.1, demand) : 0;
    const shortagePct = isWarOrSanctioned
      ? round1(clamp(deficitRatio * 34, 0, 55))
      : round1(clamp(deficitRatio * 8, 0, 18));
    const localPriceIdx = round1(
      clamp(
        100 +
          (1 - endowment[id]) * 14 +
          (isWarOrSanctioned && deficitRatio > 0.15 ? 16 : 0),
        78,
        155
      )
    );
    resources[id] = {
      production,
      demand,
      netExport,
      shortagePct,
      localPriceIdx,
    };

    const valueWeight = id === 'oilGas' || id === 'tech' || id === 'manufacturing' ? 1.25 : 0.85;
    weightedNet += ((endowment[id] - 1.0) * valueWeight) / 7;
  }

  // Monthly trade balance in Billions USD (realistic ~ -3% to +8% of GDP / 12)
  const tradeBalanceMonthlyB = round2(clamp(weightedNet * 0.095, -0.04, 0.085) * (gdpB / 12));
  return { resources, tradeBalanceMonthlyB };
}

function lafferInit(rate: number, peak: number): number {
  const excess = Math.max(0, rate - peak);
  return rate * Math.max(0.45, 1 - excess * 0.011);
}

function computeFiscalFlow(
  gdpB: number,
  debtToGdpPct: number,
  spreadBps: number,
  taxes: TaxPolicy,
  budget: BudgetPolicy,
  powerPlants: PowerPlant[]
): {
  monthlyRevenueB: number;
  monthlyExpenseB: number;
  monthlyInterestB: number;
  monthlyBalanceB: number;
  treasuryB: number;
} {
  const taxShare =
    lafferInit(taxes.incomeTax, 40) * 0.0042 +
    lafferInit(taxes.corporateTax, 32) * 0.0028 +
    lafferInit(taxes.vatTax, 24) * 0.0052 +
    taxes.energyExcise * 0.0012 +
    lafferInit(taxes.tariffs, 22) * 0.001 +
    lafferInit(taxes.wealthTax, 8) * 0.0022 +
    0.068;

  const budgetPct =
    budget.healthcare +
    budget.education +
    budget.infrastructure +
    budget.defense +
    budget.welfare +
    budget.researchGreen +
    budget.security;

  const plantMaintB = powerPlants.reduce((s, p) => s + p.maintenanceMonthlyB, 0);
  const monthlyRevenueB = round2(((gdpB * taxShare) / 12) * 1.02);
  const monthlyExpenseB = round2((gdpB * ((budgetPct + 8.95) / 100)) / 12 + plantMaintB);

  const debtB = gdpB * (debtToGdpPct / 100);
  const effectiveAnnualRate = clamp((2.5 + spreadBps / 100) / 100, 0.014, 0.16) * 0.88;
  const monthlyInterestB = round2((debtB * effectiveAnnualRate) / 12);
  const monthlyBalanceB = round2(monthlyRevenueB - monthlyExpenseB - monthlyInterestB);
  const liquidityFactor = clamp(
    0.021 - Math.max(0, debtToGdpPct - 50) * 0.00015,
    0.007,
    0.021
  );
  const treasuryB = round2(Math.max(1.5, gdpB * liquidityFactor));

  return {
    monthlyRevenueB,
    monthlyExpenseB,
    monthlyInterestB,
    monthlyBalanceB,
    treasuryB,
  };
}

function buildInitialHistory(
  isoNum: string,
  gdpB: number,
  gdpGrowthPct: number,
  approvalPct: number,
  energyReserveRatio: number,
  inflationPct: number,
  debtToGdpPct: number,
  monthlyBalanceB: number,
  unemploymentPct: number
): HistoryPoint[] {
  const labels = ['Lug 25', 'Ago 25', 'Set 25', 'Ott 25', 'Nov 25', 'Dic 25'];
  const days = [-155, -124, -93, -62, -31, 0];
  const monthlyGrowth = gdpGrowthPct / 100 / 12;
  const phase = seededUnit(isoNum, 77) * Math.PI * 2;

  return labels.map((label, idx) => {
    const stepsBack = labels.length - 1 - idx; // 5 .. 0
    const wave = stepsBack === 0 ? 0 : Math.sin(phase + idx * 1.15);
    const histGdp = round1(gdpB / Math.pow(1 + monthlyGrowth, stepsBack));
    const histGrowth = round2(gdpGrowthPct + (stepsBack === 0 ? 0 : wave * 0.18));
    const histApproval = round1(clamp(approvalPct + (stepsBack === 0 ? 0 : wave * 1.9 - stepsBack * 0.15), 15, 92));
    const histEnergyRatio = round1(
      clamp(energyReserveRatio * 100 + (stepsBack === 0 ? 0 : stepsBack * 0.45 + wave * 1.1), 65, 165)
    );
    const histInflation = round2(Math.max(0.2, inflationPct + (stepsBack === 0 ? 0 : stepsBack * 0.08 + wave * 0.15)));
    const histDebt = round1(Math.max(5, debtToGdpPct - stepsBack * 0.15 + (stepsBack === 0 ? 0 : wave * 0.3)));
    const histBalance = round2(monthlyBalanceB * (stepsBack === 0 ? 1 : 0.96 + wave * 0.06));
    const histUnemp = round1(Math.max(0.4, unemploymentPct + (stepsBack === 0 ? 0 : wave * 0.18)));

    return {
      day: days[idx],
      label,
      gdpB: histGdp,
      gdpGrowthPct: histGrowth,
      approvalPct: histApproval,
      energyRatioPct: histEnergyRatio,
      inflationPct: histInflation,
      debtToGdpPct: histDebt,
      monthlyBalanceB: histBalance,
      unemploymentPct: histUnemp,
    };
  });
}

function buildDefaultCausalLog(nation: {
  isoNum: string;
  name: string;
  energyReserveRatio: number;
  debtToGdpPct: number;
  spreadBps: number;
  inflationPct: number;
  gdpGrowthPct: number;
  tradeBalanceMonthlyB: number;
  unemploymentPct: number;
  alliances: AllianceId[];
}): CausalInsight[] {
  const insights: CausalInsight[] = [];

  if (nation.energyReserveRatio < 0.98) {
    insights.push({
      id: `cl_${nation.isoNum}_en`,
      category: 'energy',
      headline: `Deficit energetico (${Math.round(nation.energyReserveRatio * 100)}%): rete vulnerabile`,
      detail: `La capacità elettrica di ${nation.name} è inferiore alla domanda di picco. Investire subito in nuove centrali evita blackout e frenate industriali.`,
      impact: 'negative',
    });
  } else if (nation.energyReserveRatio < 1.07) {
    insights.push({
      id: `cl_${nation.isoNum}_en`,
      category: 'energy',
      headline: `Margine elettrico contenuto (${Math.round(nation.energyReserveRatio * 100)}%)`,
      detail: `La rete di ${nation.name} copre i consumi ma con scarsa riserva. La crescita economica richiederà nuova potenza installata entro l’anno.`,
      impact: 'neutral',
    });
  } else {
    insights.push({
      id: `cl_${nation.isoNum}_en`,
      category: 'energy',
      headline: `Rete elettrica solida (${Math.round(nation.energyReserveRatio * 100)}% riserva)`,
      detail: `${nation.name} dispone di margine energetico adeguato per sostenere l’espansione industriale e contenere i costi in bolletta.`,
      impact: 'positive',
    });
  }

  if (nation.inflationPct >= 8.0) {
    insights.push({
      id: `cl_${nation.isoNum}_macro`,
      category: 'economy',
      headline: `Inflazione elevata al ${nation.inflationPct.toFixed(1)}% erode il potere d’acquisto`,
      detail: `Il carovita pesa su famiglie e lavoratori, aumentando il rischio di tensioni sociali e scioperi se non compensato da misure mirate.`,
      impact: 'negative',
    });
  } else if (nation.debtToGdpPct >= 100) {
    insights.push({
      id: `cl_${nation.isoNum}_macro`,
      category: 'economy',
      headline: `Debito pubblico al ${nation.debtToGdpPct.toFixed(0)}% del PIL (Spread ${nation.spreadBps} bps)`,
      detail: `Gli interessi sul debito restringono lo spazio fiscale di ${nation.name}: mantenere la fiducia dei mercati resta decisivo.`,
      impact: 'neutral',
    });
  } else if (nation.gdpGrowthPct >= 3.0) {
    insights.push({
      id: `cl_${nation.isoNum}_macro`,
      category: 'economy',
      headline: `Espansione economica vivace (+${nation.gdpGrowthPct.toFixed(1)}%/anno)`,
      detail: `Domanda interna e investimenti spingono il PIL di ${nation.name}, generando entrate fiscali aggiuntive ma maggiore richiesta di energia.`,
      impact: 'positive',
    });
  } else {
    insights.push({
      id: `cl_${nation.isoNum}_macro`,
      category: 'economy',
      headline: `Crescita moderata (+${nation.gdpGrowthPct.toFixed(1)}%) e inflazione al ${nation.inflationPct.toFixed(1)}%`,
      detail: `Il quadro macroeconomico di ${nation.name} è stabile, con margini di riforma su fiscalità, produttività e infrastrutture.`,
      impact: 'neutral',
    });
  }

  if (nation.tradeBalanceMonthlyB >= 0) {
    insights.push({
      id: `cl_${nation.isoNum}_trade`,
      category: 'diplomacy',
      headline: `Surplus commerciale e integrazione nelle filiere globali`,
      detail: `Le esportazioni sostengono la valuta e le imprese nazionali${nation.alliances.length > 0 ? ` nell’ambito di ${nation.alliances.join(', ')}` : ''}.`,
      impact: 'positive',
    });
  } else {
    insights.push({
      id: `cl_${nation.isoNum}_trade`,
      category: 'social',
      headline: `Disoccupazione al ${nation.unemploymentPct.toFixed(1)}% e dipendenza da importazioni`,
      detail: `Rafforzare filiere locali, istruzione e accordi commerciali può ridurre la vulnerabilità agli shock esteri.`,
      impact: 'neutral',
    });
  }

  return insights;
}

function getAlliancesForIso(isoNum: string, continent: string): AllianceId[] {
  const list: AllianceId[] = [];
  if (EU_MEMBERS.has(isoNum)) list.push('UE');
  if (NATO_MEMBERS.has(isoNum)) list.push('NATO');
  if (G7_MEMBERS.has(isoNum)) list.push('G7');
  if (BRICS_MEMBERS.has(isoNum)) list.push('BRICS+');
  if (ASEAN_MEMBERS.has(isoNum)) list.push('ASEAN');
  if (MERCOSUR_MEMBERS.has(isoNum)) list.push('MERCOSUR');
  if (continent === 'Africa' && isoNum !== '732') list.push('UA_AFRICA');
  return list;
}

// ============================================================================
// NATION BUILDERS (MAJOR + DETERMINISTIC MINOR)
// ============================================================================

function createMajorNation(
  geo: GeoCountryFeature,
  seed: MajorNationSeed,
  isPlayerNation: boolean,
  playerRole: PlayerRole
): Nation {
  const isoNum = geo.isoNum;
  const cat = COUNTRY_CATALOG[isoNum];
  const name = cat?.name ?? geo.englishName;
  const iso2 = cat?.iso2 ?? 'XX';
  const continent = cat?.continent ?? 'Europa';
  const flag = cat?.flag ?? '🏳️';

  // Power plants
  let plantSeeds: PlantSeed[];
  if (seed.plants && seed.plants.length > 0) {
    plantSeeds = seed.plants;
  } else {
    const reserveTarget = seed.reserveTarget ?? 1.12;
    const targetGW = seed.energyDemandGW * reserveTarget;
    const mix = seed.plantMix ?? [
      { type: 'gas' as PlantType, share: 0.45, label: `Polo Gas ${seed.capital}`, dLat: 0.4, dLon: 0.4 },
      { type: 'solar' as PlantType, share: 0.25, label: `Solare ${name}`, dLat: -0.6, dLon: 0.5 },
      { type: 'hydro' as PlantType, share: 0.2, label: `Idroelettrico ${name}`, dLat: 0.5, dLon: -0.6 },
      { type: 'wind' as PlantType, share: 0.1, label: `Eolico ${name}`, dLat: -0.3, dLon: -0.5 },
    ];
    plantSeeds = mix.map((m) => ({
      name: m.label,
      type: m.type,
      capacityGW: round2(Math.max(0.4, targetGW * m.share)),
      lat: seed.lat + m.dLat,
      lon: seed.lon + m.dLon,
    }));
  }

  const powerPlants = plantSeeds.map((ps, idx) => buildPowerPlant(isoNum, idx, ps));
  const energySupplyGW = round2(powerPlants.reduce((s, p) => s + p.capacityGW, 0));
  const energyReserveRatio = Number((energySupplyGW / Math.max(0.1, seed.energyDemandGW)).toFixed(3));
  const co2EmissionsMt = round1(powerPlants.reduce((s, p) => s + p.capacityGW * p.co2PerGW, 0));

  const gasCoalShare =
    powerPlants
      .filter((p) => p.type === 'gas' || p.type === 'coal')
      .reduce((s, p) => s + p.capacityGW, 0) / Math.max(1, energySupplyGW);
  const reservePressure =
    energyReserveRatio < 1
      ? (1 - energyReserveRatio) * 320
      : energyReserveRatio < 1.07
        ? (1.07 - energyReserveRatio) * 180
        : -(energyReserveRatio - 1.07) * 50;
  const importPenalty = seed.endowment.oilGas < 0.4 ? gasCoalShare * 18 : -seed.endowment.oilGas * 6;
  const electricityPriceIdx = round1(clamp(98 + reservePressure + importPenalty, 74, 156));

  const socialGroups = buildSocialGroups(
    seed.socialShares,
    seed.baseApproval,
    seed.inflationPct,
    seed.unemploymentPct,
    seed.unrestPct,
    seed.groupApprovalOffsets
  );
  const approvalPct = round1(
    socialGroups.reduce((s, g) => s + (g.approval * g.sharePct) / 100, 0)
  );

  const rawParties: PoliticalParty[] = seed.parties
    ? seed.parties.map((p) => ({ ...p, isPlayerParty: false }))
    : buildArchetypeParties(isoNum, seed.totalSeats, seed.partyArchetype ?? 'eu_center_right');
  const parties = finalizeParties(rawParties, seed.totalSeats, isPlayerNation, playerRole);

  const isWarOrSanctioned = isoNum === '643' || isoNum === '804' || isoNum === '364';
  const { resources, tradeBalanceMonthlyB } = buildResources(
    seed.gdpB,
    seed.energyDemandGW,
    energySupplyGW,
    electricityPriceIdx,
    seed.endowment,
    isWarOrSanctioned
  );

  const fiscal = computeFiscalFlow(
    seed.gdpB,
    seed.debtToGdpPct,
    seed.spreadBps,
    seed.taxes,
    seed.budget,
    powerPlants
  );

  const activeLawIds: string[] = [];
  if (seed.hasNuclearActive) {
    activeLawIds.push('nuclear_revival');
  }

  const history = buildInitialHistory(
    isoNum,
    seed.gdpB,
    seed.gdpGrowthPct,
    approvalPct,
    energyReserveRatio,
    seed.inflationPct,
    seed.debtToGdpPct,
    fiscal.monthlyBalanceB,
    seed.unemploymentPct
  );

  const causalLog =
    seed.customCausalLog ??
    buildDefaultCausalLog({
      isoNum,
      name,
      energyReserveRatio,
      debtToGdpPct: seed.debtToGdpPct,
      spreadBps: seed.spreadBps,
      inflationPct: seed.inflationPct,
      gdpGrowthPct: seed.gdpGrowthPct,
      tradeBalanceMonthlyB,
      unemploymentPct: seed.unemploymentPct,
      alliances: seed.alliances,
    });

  return {
    isoNum,
    iso2,
    name,
    capital: seed.capital,
    continent,
    lat: seed.lat,
    lon: seed.lon,
    color: getHoi4BaseColor(isoNum),
    flag,
    isMajor: true,

    populationM: seed.populationM,
    gdpB: seed.gdpB,
    baseGdpB: seed.gdpB,
    gdpGrowthPct: seed.gdpGrowthPct,
    debtToGdpPct: seed.debtToGdpPct,
    treasuryB: fiscal.treasuryB,
    monthlyRevenueB: fiscal.monthlyRevenueB,
    monthlyExpenseB: fiscal.monthlyExpenseB,
    monthlyInterestB: fiscal.monthlyInterestB,
    monthlyBalanceB: fiscal.monthlyBalanceB,
    spreadBps: seed.spreadBps,
    inflationPct: seed.inflationPct,
    unemploymentPct: seed.unemploymentPct,

    energyDemandGW: seed.energyDemandGW,
    baseEnergyDemandGW: seed.energyDemandGW,
    energySupplyGW,
    energyReserveRatio,
    electricityPriceIdx,
    co2EmissionsMt,
    powerPlants,

    resourceEndowment: seed.endowment,
    resources,
    tradeBalanceMonthlyB,

    taxes: { ...seed.taxes },
    budget: { ...seed.budget },

    governmentType: seed.governmentType,
    leaderTitle: seed.leaderTitle,
    approvalPct,
    stabilityPct: seed.stabilityPct,
    unrestPct: seed.unrestPct,
    politicalCapital: seed.politicalCapital,
    healthcareQuality: seed.healthcareQuality,
    educationQuality: seed.educationQuality,
    infrastructureQuality: seed.infrastructureQuality,
    socialGroups,
    parties,
    politicians: generateNationPoliticians({
      isoNum,
      iso2,
      name,
      capital: seed.capital,
      continent,
      leaderTitle: seed.leaderTitle,
      parties,
      isMajor: true,
    }),
    totalSeats: seed.totalSeats,
    activeLawIds,
    activeStrikes: [],
    nextElectionDay: seed.nextElectionDay,
    electionCycleDays: seed.electionCycleDays,

    alliances: [...seed.alliances],
    tradePartners: [...(seed.tradePartners ?? [])],
    energyPartners: [...(seed.energyPartners ?? [])],
    sanctionsAgainst: [],
    sanctionedBy: [],
    atWarWith: [],
    militaryStrength: seed.militaryStrength,
    warExhaustion: seed.warExhaustion ?? 0,
    relations: {},

    history,
    causalLog,
  };
}

function createMinorNation(
  geo: GeoCountryFeature,
  isPlayerNation: boolean,
  playerRole: PlayerRole
): Nation {
  const isoNum = geo.isoNum;
  const cat = COUNTRY_CATALOG[isoNum];
  const name = cat?.name ?? geo.englishName;
  const iso2 = cat?.iso2 ?? 'XX';
  const continent = cat?.continent ?? 'Europa';
  const flag = cat?.flag ?? '🏳️';
  const [lat, lon] = geo.centroid;
  const hint = MINOR_NATION_HINTS[isoNum];
  const alliances = getAlliancesForIso(isoNum, continent);

  const u1 = seededUnit(isoNum, 1);
  const u2 = seededUnit(isoNum, 2);
  const u3 = seededUnit(isoNum, 3);
  const u4 = seededUnit(isoNum, 4);
  const u5 = seededUnit(isoNum, 5);

  // Continental baselines
  const contDefaults: Record<
    string,
    {
      gdpPerCapitaK: number;
      growth: number;
      inflation: number;
      unemp: number;
      debt: number;
      spread: number;
      stability: number;
      hc: number;
      edu: number;
      infra: number;
      govType: string;
      leader: string;
      archetype: NonNullable<MajorNationSeed['partyArchetype']>;
      socialShares: Record<SocialGroupId, number>;
    }
  > = {
    Europa: {
      gdpPerCapitaK: 28,
      growth: 2.1,
      inflation: 2.8,
      unemp: 6.2,
      debt: 52,
      spread: 110,
      stability: 74,
      hc: 76,
      edu: 79,
      infra: 76,
      govType: 'Repubblica Parlamentare',
      leader: 'Primo Ministro',
      archetype: 'eu_center_right',
      socialShares: { workers: 24, middleClass: 27, business: 12, retirees: 17, youth: 10, farmers: 5, greens: 5 },
    },
    Americhe: {
      gdpPerCapitaK: 11.5,
      growth: 2.4,
      inflation: 4.5,
      unemp: 7.4,
      debt: 58,
      spread: 245,
      stability: 64,
      hc: 67,
      edu: 68,
      infra: 64,
      govType: 'Repubblica Presidenziale',
      leader: 'Presidente della Repubblica',
      archetype: 'presidential_mixed',
      socialShares: { workers: 26, middleClass: 22, business: 10, retirees: 10, youth: 16, farmers: 12, greens: 4 },
    },
    Asia: {
      gdpPerCapitaK: 8.5,
      growth: 4.2,
      inflation: 4.6,
      unemp: 5.2,
      debt: 49,
      spread: 220,
      stability: 67,
      hc: 63,
      edu: 67,
      infra: 65,
      govType: 'Repubblica Parlamentare',
      leader: 'Primo Ministro',
      archetype: 'dominant_bloc',
      socialShares: { workers: 26, middleClass: 20, business: 10, retirees: 8, youth: 19, farmers: 15, greens: 2 },
    },
    Africa: {
      gdpPerCapitaK: 2.6,
      growth: 3.9,
      inflation: 7.8,
      unemp: 10.5,
      debt: 61,
      spread: 380,
      stability: 57,
      hc: 50,
      edu: 53,
      infra: 51,
      govType: 'Repubblica Presidenziale',
      leader: 'Presidente della Repubblica',
      archetype: 'presidential_mixed',
      socialShares: { workers: 23, middleClass: 15, business: 8, retirees: 5, youth: 26, farmers: 21, greens: 2 },
    },
    Oceania: {
      gdpPerCapitaK: 18.0,
      growth: 2.5,
      inflation: 3.2,
      unemp: 5.0,
      debt: 48,
      spread: 140,
      stability: 76,
      hc: 73,
      edu: 74,
      infra: 71,
      govType: 'Democrazia Parlamentare',
      leader: 'Primo Ministro',
      archetype: 'eu_center_left',
      socialShares: { workers: 23, middleClass: 26, business: 12, retirees: 12, youth: 14, farmers: 8, greens: 5 },
    },
  };

  const base = contDefaults[continent] ?? contDefaults.Europa;
  const populationM = hint?.populationM ?? round1(1.4 + u1 * 18.5);
  const gdpB =
    hint?.gdpB ??
    round1(Math.max(4.5, populationM * base.gdpPerCapitaK * (0.65 + u2 * 0.7)));
  const gdpGrowthPct = round1(clamp(base.growth + (u3 - 0.45) * 2.2, -0.5, 7.2));
  const debtToGdpPct = round1(hint?.debtToGdpPct ?? clamp(base.debt + (u4 - 0.5) * 32, 14, 125));
  const inflationPct = round1(hint?.inflationPct ?? clamp(base.inflation + (u5 - 0.45) * 4.5, 1.2, 24));
  const unemploymentPct = round1(clamp(base.unemp + (u2 - 0.5) * 5.0, 1.8, 22.0));
  const spreadBps = Math.round(
    clamp(
      base.spread + Math.max(0, debtToGdpPct - 60) * 1.4 + Math.max(0, inflationPct - 4) * 9 - (alliances.includes('UE') ? 75 : 0),
      28,
      620
    )
  );

  // Energy sizing proportional to GDP & population
  const energyDemandGW = round2(Math.max(0.6, Math.pow(gdpB, 0.72) * 0.19 + populationM * 0.04));
  const reserveTarget = round2(1.06 + u3 * 0.12); // 1.06 .. 1.18
  const targetSupplyGW = energyDemandGW * reserveTarget;

  const isOilRich = Boolean(hint?.oilRich);
  const isMineralRich = Boolean(hint?.mineralRich);
  const hasNuclear = Boolean(hint?.hasNuclearActive);

  // Build 3-4 tailored regional plants around centroid
  const mix: Array<{ type: PlantType; share: number; label: string; dLat: number; dLon: number }> = [];
  if (hasNuclear) {
    mix.push(
      { type: 'nuclear', share: 0.34, label: `Centrale Nucleare ${name}`, dLat: 0.3, dLon: -0.3 },
      { type: 'gas', share: 0.32, label: `Ciclo Combinato ${name}`, dLat: -0.2, dLon: 0.3 },
      { type: 'hydro', share: 0.2, label: `Idroelettrico ${name}`, dLat: 0.4, dLon: 0.4 },
      { type: 'solar', share: 0.14, label: `Parco Solare ${name}`, dLat: -0.4, dLon: -0.2 }
    );
  } else if (isOilRich) {
    mix.push(
      { type: 'gas', share: 0.68, label: `Polo Gas ${name}`, dLat: 0.2, dLon: 0.3 },
      { type: 'solar', share: 0.2, label: `Parco Solare ${name}`, dLat: -0.3, dLon: -0.2 },
      { type: 'hydro', share: 0.12, label: `Idroelettrico ${name}`, dLat: 0.3, dLon: -0.3 }
    );
  } else if (continent === 'Europa') {
    mix.push(
      { type: 'gas', share: 0.38, label: `Ciclo Combinato ${name}`, dLat: 0.2, dLon: 0.2 },
      { type: 'hydro', share: 0.26, label: `Idroelettrico ${name}`, dLat: 0.4, dLon: -0.3 },
      { type: 'wind', share: 0.2, label: `Parco Eolico ${name}`, dLat: -0.3, dLon: 0.3 },
      { type: 'solar', share: 0.16, label: `Fotovoltaico ${name}`, dLat: -0.2, dLon: -0.3 }
    );
  } else if (continent === 'Africa' || continent === 'Americhe') {
    mix.push(
      { type: 'hydro', share: 0.44, label: `Bacino Idroelettrico ${name}`, dLat: 0.4, dLon: -0.3 },
      { type: 'gas', share: 0.34, label: `Centrale Termica ${name}`, dLat: -0.2, dLon: 0.3 },
      { type: 'solar', share: 0.22, label: `Impianto Solare ${name}`, dLat: -0.4, dLon: -0.2 }
    );
  } else {
    mix.push(
      { type: 'coal', share: 0.4, label: `Termoelettrico ${name}`, dLat: 0.3, dLon: 0.3 },
      { type: 'gas', share: 0.3, label: `Ciclo Combinato ${name}`, dLat: -0.2, dLon: -0.3 },
      { type: 'hydro', share: 0.18, label: `Idroelettrico ${name}`, dLat: 0.4, dLon: -0.2 },
      { type: 'solar', share: 0.12, label: `Parco Solare ${name}`, dLat: -0.3, dLon: 0.2 }
    );
  }

  const powerPlants = mix.map((m, idx) =>
    buildPowerPlant(isoNum, idx, {
      name: m.label,
      type: m.type,
      capacityGW: round2(Math.max(0.2, targetSupplyGW * m.share)),
      lat: lat + m.dLat,
      lon: lon + m.dLon,
    })
  );

  const energySupplyGW = round2(powerPlants.reduce((s, p) => s + p.capacityGW, 0));
  const energyReserveRatio = Number((energySupplyGW / Math.max(0.1, energyDemandGW)).toFixed(3));
  const co2EmissionsMt = round1(powerPlants.reduce((s, p) => s + p.capacityGW * p.co2PerGW, 0));
  const electricityPriceIdx = round1(
    clamp(100 + (1.12 - energyReserveRatio) * 85 - (isOilRich ? 10 : 0), 80, 128)
  );

  const endowment: Record<ResourceId, number> = {
    energy: round2(clamp(0.9 + (energyReserveRatio - 1) * 1.4, 0.72, 1.45)),
    oilGas: round2(isOilRich ? 1.85 + u1 * 0.45 : clamp(0.25 + u1 * 0.65, 0.15, 1.15)),
    minerals: round2(isMineralRich ? 1.65 + u2 * 0.45 : clamp(0.55 + u2 * 0.75, 0.35, 1.4)),
    agriculture: round2(clamp(0.85 + u3 * 0.7, 0.55, 1.65)),
    manufacturing: round2(clamp((continent === 'Europa' ? 0.95 : 0.7) + u4 * 0.5, 0.5, 1.38)),
    tech: round2(clamp((continent === 'Europa' || isoNum === '554' ? 0.9 : 0.6) + u5 * 0.48, 0.45, 1.35)),
    services: round2(clamp(0.82 + u1 * 0.48, 0.65, 1.45)),
    defense: round2(clamp(0.55 + u4 * 0.45, 0.4, 1.15)),
  };

  const taxes: TaxPolicy = {
    incomeTax: Math.round(clamp((continent === 'Europa' ? 28 : 21) + (u1 - 0.5) * 10, 12, 42)),
    corporateTax: Math.round(clamp((continent === 'Europa' ? 20 : 23) + (u2 - 0.5) * 8, 10, 34)),
    vatTax: Math.round(clamp((continent === 'Europa' ? 20 : 14) + (u3 - 0.5) * 6, 7, 25)),
    energyExcise: Math.round(clamp((continent === 'Europa' ? 18 : 11) + (u4 - 0.5) * 8, 4, 28)),
    tariffs: Math.round(alliances.includes('UE') ? 4 : clamp(8 + u5 * 8, 3, 18)),
    wealthTax: continent === 'Europa' && u2 > 0.65 ? 1 : 0,
  };

  const budget: BudgetPolicy = {
    healthcare: round1(clamp((continent === 'Europa' ? 6.2 : 4.1) + (u1 - 0.5) * 2.0, 2.2, 9.0)),
    education: round1(clamp((continent === 'Europa' ? 4.8 : 4.0) + (u2 - 0.5) * 1.4, 2.2, 6.8)),
    infrastructure: round1(clamp(3.0 + (u3 - 0.5) * 1.4, 1.6, 5.2)),
    defense: round1(clamp((alliances.includes('NATO') ? 2.1 : 1.5) + u4 * 1.1, 0.7, 4.5)),
    welfare: round1(clamp((continent === 'Europa' ? 12.2 : 7.0) + (u5 - 0.5) * 3.0, 3.5, 16.5)),
    researchGreen: round1(clamp((continent === 'Europa' ? 1.7 : 1.0) + u1 * 0.7, 0.6, 2.8)),
    security: round1(clamp(1.9 + u2 * 1.0, 1.1, 3.4)),
  };

  const stabilityPct = Math.round(clamp(base.stability + (u3 - 0.5) * 16 - Math.max(0, inflationPct - 10) * 0.6, 38, 88));
  const unrestPct = Math.round(clamp(100 - stabilityPct - 6, 8, 56));
  const baseApproval = Math.round(clamp(50 + (stabilityPct - 65) * 0.45, 36, 72));
  const socialGroups = buildSocialGroups(
    base.socialShares,
    baseApproval,
    inflationPct,
    unemploymentPct,
    unrestPct
  );
  const approvalPct = round1(
    socialGroups.reduce((s, g) => s + (g.approval * g.sharePct) / 100, 0)
  );

  const totalSeats = Math.round(clamp(80 + Math.sqrt(populationM) * 22, 90, 280));
  const rawParties = buildArchetypeParties(isoNum, totalSeats, base.archetype);
  const parties = finalizeParties(rawParties, totalSeats, isPlayerNation, playerRole);

  const isSanctionedState = isoNum === '112' || isoNum === '408' || isoNum === '760';
  const { resources, tradeBalanceMonthlyB } = buildResources(
    gdpB,
    energyDemandGW,
    energySupplyGW,
    electricityPriceIdx,
    endowment,
    isSanctionedState
  );

  const fiscal = computeFiscalFlow(gdpB, debtToGdpPct, spreadBps, taxes, budget, powerPlants);

  const activeLawIds: string[] = [];
  if (hasNuclear) {
    activeLawIds.push('nuclear_revival');
  }

  const history = buildInitialHistory(
    isoNum,
    gdpB,
    gdpGrowthPct,
    approvalPct,
    energyReserveRatio,
    inflationPct,
    debtToGdpPct,
    fiscal.monthlyBalanceB,
    unemploymentPct
  );

  const causalLog = buildDefaultCausalLog({
    isoNum,
    name,
    energyReserveRatio,
    debtToGdpPct,
    spreadBps,
    inflationPct,
    gdpGrowthPct,
    tradeBalanceMonthlyB,
    unemploymentPct,
    alliances,
  });

  const color = getHoi4BaseColor(isoNum);
  const militaryStrength = Math.round(
    clamp(18 + Math.log10(Math.max(2, gdpB)) * 14 + (alliances.includes('NATO') ? 6 : 0) + u4 * 10, 16, 68)
  );

  return {
    isoNum,
    iso2,
    name,
    capital: hint?.capital ?? `Capitale (${name})`,
    continent,
    lat: round2(lat),
    lon: round2(lon),
    color,
    flag,
    isMajor: false,

    populationM,
    gdpB,
    baseGdpB: gdpB,
    gdpGrowthPct,
    debtToGdpPct,
    treasuryB: fiscal.treasuryB,
    monthlyRevenueB: fiscal.monthlyRevenueB,
    monthlyExpenseB: fiscal.monthlyExpenseB,
    monthlyInterestB: fiscal.monthlyInterestB,
    monthlyBalanceB: fiscal.monthlyBalanceB,
    spreadBps,
    inflationPct,
    unemploymentPct,

    energyDemandGW,
    baseEnergyDemandGW: energyDemandGW,
    energySupplyGW,
    energyReserveRatio,
    electricityPriceIdx,
    co2EmissionsMt,
    powerPlants,

    resourceEndowment: endowment,
    resources,
    tradeBalanceMonthlyB,

    taxes,
    budget,

    governmentType: base.govType,
    leaderTitle: base.leader,
    approvalPct,
    stabilityPct,
    unrestPct,
    politicalCapital: 62,
    healthcareQuality: Math.round(clamp(base.hc + (u1 - 0.5) * 14, 34, 90)),
    educationQuality: Math.round(clamp(base.edu + (u2 - 0.5) * 14, 34, 90)),
    infrastructureQuality: Math.round(clamp(base.infra + (u3 - 0.5) * 14, 34, 90)),
    socialGroups,
    parties,
    politicians: generateNationPoliticians({
      isoNum,
      iso2,
      name,
      capital: hint?.capital ?? `Capitale (${name})`,
      continent,
      leaderTitle: base.leader,
      parties,
      isMajor: false,
    }),
    totalSeats,
    activeLawIds,
    activeStrikes: [],
    nextElectionDay: Math.round(240 + u4 * 1150),
    electionCycleDays: 1460,

    alliances,
    tradePartners: [],
    energyPartners: [],
    sanctionsAgainst: [],
    sanctionedBy: [],
    atWarWith: [],
    militaryStrength,
    warExhaustion: 0,
    relations: {},

    history,
    causalLog,
  };
}

// ============================================================================
// DIPLOMACY, RELATIONS, SANCTIONS, TRADE & ACTIVE WARS
// ============================================================================

const BILATERAL_OVERRIDES: Array<[string, string, number]> = [
  // Russia-Ukraine war & Western alignment
  ['643', '804', -98],
  ['643', '840', -88],
  ['643', '826', -88],
  ['643', '616', -90],
  ['643', '276', -78],
  ['643', '250', -80],
  ['643', '380', -74],
  ['643', '724', -74],
  ['643', '528', -82],
  ['643', '752', -84],
  ['643', '246', -86],
  ['643', '578', -80],
  ['643', '208', -80],
  ['643', '203', -82],
  ['643', '642', -78],
  ['643', '124', -84],
  ['643', '392', -72],
  ['643', '036', -76],
  ['643', '348', -12],
  ['643', '792', 12],
  ['643', '156', 74],
  ['643', '364', 70],
  ['643', '112', 88],
  ['643', '408', 72],
  ['643', '356', 58],
  ['643', '398', 46],
  ['643', '076', 36],
  ['643', '710', 44],

  // Ukraine Western backing
  ['804', '840', 82],
  ['804', '826', 86],
  ['804', '616', 82],
  ['804', '276', 78],
  ['804', '250', 78],
  ['804', '380', 76],
  ['804', '724', 74],
  ['804', '528', 78],
  ['804', '752', 82],
  ['804', '246', 82],
  ['804', '124', 82],
  ['804', '392', 70],
  ['804', '348', -14],
  ['804', '112', -84],
  ['804', '364', -78],

  // US - China & Indo-Pacific
  ['840', '156', -28],
  ['840', '158', 78],
  ['840', '392', 85],
  ['840', '410', 83],
  ['840', '036', 86],
  ['840', '826', 86],
  ['840', '124', 82],
  ['840', '380', 75],
  ['840', '276', 72],
  ['840', '250', 70],
  ['840', '376', 84],
  ['840', '356', 54],
  ['840', '704', 42],
  ['840', '364', -90],
  ['840', '408', -90],
  ['840', '862', -62],

  // China regional & global
  ['156', '158', -78],
  ['156', '392', -26],
  ['156', '356', -18],
  ['156', '586', 76],
  ['156', '408', 64],
  ['156', '364', 58],
  ['156', '076', 54],
  ['156', '360', 48],
  ['156', '682', 46],
  ['156', '784', 50],
  ['156', '398', 58],
  ['156', '036', 14],
  ['156', '704', 20],
  ['156', '276', 14],
  ['156', '380', 12],
  ['156', '250', 10],
  ['156', '348', 46],

  // Middle East & Mediterranean
  ['376', '364', -94],
  ['376', '792', -50],
  ['376', '276', 58],
  ['376', '380', 50],
  ['376', '784', 32],
  ['376', '818', 14],
  ['376', '682', 4],
  ['364', '682', -16],
  ['364', '826', -74],
  ['364', '250', -68],
  ['364', '276', -66],
  ['364', '380', -56],
  ['300', '792', -24],
  ['012', '504', -60],

  // South Asia & Korean Peninsula
  ['356', '586', -74],
  ['356', '250', 64],
  ['356', '392', 66],
  ['356', '380', 54],
  ['356', '784', 66],
  ['410', '408', -92],
  ['410', '392', 56],

  // Italy key European & Mediterranean partnerships
  ['380', '276', 74],
  ['380', '250', 70],
  ['380', '724', 78],
  ['380', '300', 76],
  ['380', '756', 76],
  ['380', '040', 68],
  ['380', '826', 70],
  ['380', '616', 68],
  ['380', '392', 74],
  ['380', '012', 60],
  ['380', '578', 66],
  ['380', '634', 56],
  ['380', '818', 46],
  ['380', '788', 50],
  ['380', '504', 52],
  ['380', '032', 64],
  ['380', '076', 58],
  ['380', '348', 42],

  // EU internal special friction
  ['348', '276', 28],
  ['348', '250', 22],
  ['348', '616', 26],
  ['348', '752', 18],
];

function seedDiplomacy(nations: Record<string, Nation>): WarRecord[] {
  const allIsos = Object.keys(nations);
  const existingSet = new Set(allIsos);
  const majorIsos = allIsos.filter((iso) => nations[iso].isMajor);

  // 1. Alliance & regional baseline relations between all major nations and key neighbors
  const setSymRelation = (a: string, b: string, val: number) => {
    if (a === b || !existingSet.has(a) || !existingSet.has(b)) return;
    const clamped = Math.round(clamp(val, -100, 100));
    nations[a].relations[b] = clamped;
    nations[b].relations[a] = clamped;
  };

  for (let i = 0; i < majorIsos.length; i++) {
    const aIso = majorIsos[i];
    const a = nations[aIso];
    for (let j = i + 1; j < majorIsos.length; j++) {
      const bIso = majorIsos[j];
      const b = nations[bIso];

      let score = 6;
      const sharedEU = a.alliances.includes('UE') && b.alliances.includes('UE');
      const sharedNATO = a.alliances.includes('NATO') && b.alliances.includes('NATO');
      const sharedG7 = a.alliances.includes('G7') && b.alliances.includes('G7');
      const sharedBRICS = a.alliances.includes('BRICS+') && b.alliances.includes('BRICS+');
      const sharedASEAN = a.alliances.includes('ASEAN') && b.alliances.includes('ASEAN');
      const sharedMercosur = a.alliances.includes('MERCOSUR') && b.alliances.includes('MERCOSUR');
      const sharedAU = a.alliances.includes('UA_AFRICA') && b.alliances.includes('UA_AFRICA');

      if (sharedEU) score = Math.max(score, 66);
      if (sharedNATO) score = Math.max(score, 58);
      if (sharedEU && sharedNATO) score = 72;
      if (sharedG7) score = Math.max(score, 74);
      if (sharedBRICS) score = Math.max(score, 46);
      if (sharedASEAN) score = Math.max(score, 54);
      if (sharedMercosur) score = Math.max(score, 56);
      if (sharedAU) score = Math.max(score, 32);

      if (score === 6 && a.continent === b.continent) {
        score = 18;
      }

      // Slight deterministic flavor
      const jitter = Math.round((seededUnit(aIso + bIso, 9) - 0.5) * 10);
      setSymRelation(aIso, bIso, score + jitter);
    }
  }

  // Also link every minor nation to major nations in its alliances / continent + top global powers
  for (const iso of allIsos) {
    const n = nations[iso];
    if (n.isMajor) continue;
    for (const mIso of majorIsos) {
      const m = nations[mIso];
      const sharedAlliance = n.alliances.some((al) => m.alliances.includes(al));
      if (sharedAlliance) {
        setSymRelation(iso, mIso, n.alliances.includes('UE') && m.alliances.includes('UE') ? 68 : 48);
      } else if (n.continent === m.continent) {
        setSymRelation(iso, mIso, 22);
      } else if (mIso === '840' || mIso === '156' || mIso === '380') {
        setSymRelation(iso, mIso, 12);
      }
    }
  }

  // 2. Apply explicit 2026 geopolitical bilateral overrides
  for (const [a, b, val] of BILATERAL_OVERRIDES) {
    setSymRelation(a, b, val);
  }

  // 3. Apply symmetric sanctions (2026 regime)
  const addSanction = (fromIso: string, targetIso: string) => {
    if (!existingSet.has(fromIso) || !existingSet.has(targetIso) || fromIso === targetIso) return;
    if (!nations[fromIso].sanctionsAgainst.includes(targetIso)) {
      nations[fromIso].sanctionsAgainst.push(targetIso);
    }
    if (!nations[targetIso].sanctionedBy.includes(fromIso)) {
      nations[targetIso].sanctionedBy.push(fromIso);
    }
  };

  const westernSanctioners = [
    '840', '826', '124', '392', '036', '756', '578', '804',
    '380', '276', '250', '724', '616', '528', '056', '752',
    '040', '300', '620', '246', '208', '372', '642', '203',
  ];

  for (const sIso of westernSanctioners) {
    addSanction(sIso, '643'); // Russia
    addSanction(sIso, '364'); // Iran
    addSanction(sIso, '112'); // Belarus
    addSanction(sIso, '408'); // North Korea
  }

  // Russia counter-sanctions
  const russianCounterTargets = ['840', '826', '124', '392', '036', '380', '276', '250', '724', '616', '528', '752', '246', '578'];
  for (const tIso of russianCounterTargets) {
    addSanction('643', tIso);
  }

  // 4. Filter tradePartners / energyPartners to existing non-hostile nations & populate for minor nations
  const globalEnergyExporters = ['578', '682', '634', '784', '012', '840', '036', '124', '643'].filter((x) =>
    existingSet.has(x)
  );
  const globalTradeHubs = ['840', '156', '276', '250', '380', '392', '826', '356', '076'].filter((x) =>
    existingSet.has(x)
  );

  for (const iso of allIsos) {
    const n = nations[iso];
    const blocked = new Set([...n.sanctionsAgainst, ...n.sanctionedBy, iso]);

    n.tradePartners = Array.from(new Set(n.tradePartners)).filter(
      (p) => existingSet.has(p) && !blocked.has(p)
    );
    n.energyPartners = Array.from(new Set(n.energyPartners)).filter(
      (p) => existingSet.has(p) && !blocked.has(p)
    );

    if (n.tradePartners.length < 3) {
      const candidates = [
        ...majorIsos.filter((m) => !blocked.has(m) && nations[m].continent === n.continent),
        ...globalTradeHubs.filter((m) => !blocked.has(m)),
      ];
      for (const c of candidates) {
        if (!n.tradePartners.includes(c)) n.tradePartners.push(c);
        if (n.tradePartners.length >= 4) break;
      }
    }

    if (n.energyPartners.length < 2) {
      const candidates = globalEnergyExporters.filter(
        (e) => !blocked.has(e) && (n.relations[e] ?? 0) >= -20
      );
      for (const c of candidates) {
        if (!n.energyPartners.includes(c)) n.energyPartners.push(c);
        if (n.energyPartners.length >= 3) break;
      }
    }
  }

  // 5. Active Russia-Ukraine War (2022 -> 2026)
  const activeWars: WarRecord[] = [];
  if (existingSet.has('643') && existingSet.has('804')) {
    nations['643'].atWarWith = ['804'];
    nations['804'].atWarWith = ['643'];
    activeWars.push({
      id: 'war_ru_ua_2022',
      attackerIso: '643',
      defenderIso: '804',
      startDay: -1407,
      intensity: 68,
      attackerProgress: 12,
    });
  }

  return activeWars;
}

// ============================================================================
// INITIAL GLOBAL MARKET & NEWS (01 Gen 2026)
// ============================================================================

function computeInitialMarket(nations: Record<string, Nation>): GlobalMarket {
  const prices: Record<ResourceId, number> = {
    energy: 106,
    oilGas: 108,
    minerals: 104,
    agriculture: 103,
    manufacturing: 100,
    tech: 105,
    services: 100,
    defense: 112,
  };

  const supplyDemandRatio = {} as Record<ResourceId, number>;
  const nationList = Object.values(nations);

  for (const res of RESOURCE_ORDER) {
    let totalProd = 0;
    let totalDem = 0;
    for (const n of nationList) {
      totalProd += n.resources[res].production;
      totalDem += n.resources[res].demand;
    }
    supplyDemandRatio[res] = round2(clamp(totalProd / Math.max(1, totalDem), 0.85, 1.25));
  }

  return {
    prices,
    supplyDemandRatio,
    oilShockLevel: 5,
  };
}

function buildInitialNews(nations: Record<string, Nation>): NewsItem[] {
  const dateStr = formatSimDate(0); // '01 Gen 2026'
  const italy = nations['380'];
  const ukraine = nations['804'];
  const itEnergyPct = Math.round((italy?.energyReserveRatio ?? 0.98) * 100);
  const itSpreadBps = Math.round(italy?.spreadBps ?? 128);
  const itDebtPct = Math.round(italy?.debtToGdpPct ?? 137);
  const uaEnergyPct = Math.round((ukraine?.energyReserveRatio ?? 0.88) * 100);

  return [
    {
      id: 'news_init_1',
      day: 0,
      dateStr,
      category: 'energy',
      severity: itEnergyPct < 100 ? 'warning' : 'info',
      title: `Italia: rete elettrica al ${itEnergyPct}% nei picchi invernali, aperto il dossier nucleare e rinnovabili`,
      body: `Con oltre metà della generazione stabile legata al gas estero (${italy?.energySupplyGW.toFixed(1) ?? '48.0'} GW su ${italy?.energyDemandGW.toFixed(1) ?? '49.0'} GW richiesti), il Parlamento italiano valuta nuovi parchi solari/eolici e la legge sul nucleare SMR per mettere in sicurezza industria e bollette.`,
      nationIso: '380',
    },
    {
      id: 'news_init_2',
      day: 0,
      dateStr,
      category: 'economy',
      severity: itSpreadBps >= 180 ? 'warning' : 'info',
      title: `Legge di Bilancio 2026: mercati vigili su debito pubblico e Spread BTP-Bund a ${itSpreadBps} punti`,
      body: `Gli investitori internazionali osservano la traiettoria dei conti pubblici italiani ed europei tra stimoli alla crescita manifatturiera e sostenibilità del debito al ${itDebtPct}% del PIL.`,
      nationIso: '380',
    },
    {
      id: 'news_init_3',
      day: 0,
      dateStr,
      category: 'war',
      severity: 'critical',
      title: 'Fronte orientale 2026: rete ucraina sotto pressione e regime di sanzioni alla Russia confermato',
      body: `Prosegue il conflitto ad alta intensità tra Mosca e Kyiv. Le infrastrutture energetiche ucraine operano con copertura al ${uaEnergyPct}% mentre l’economia russa affronta inflazione e isolamento tecnologico.`,
      nationIso: '804',
    },
    {
      id: 'news_init_4',
      day: 0,
      dateStr,
      category: 'economy',
      severity: 'warning',
      title: 'Corsa globale a semiconduttori, AI e dazi: Washington e Pechino alzano la competizione',
      body: 'Stati Uniti e Cina rilanciano investimenti miliardari in chip, supercomputer ed energia per data center, ridisegnando le catene globali di fornitura e la domanda di minerali critici.',
      nationIso: '840',
    },
    {
      id: 'news_init_5',
      day: 0,
      dateStr,
      category: 'diplomacy',
      severity: 'info',
      title: 'Vertice UE di Capodanno: rilanciati difesa comune, interconnessioni elettriche e unione fiscale',
      body: 'Le capitali europee discutono una più stretta integrazione strategica per ridurre lo spread sovrano e rafforzare l’autonomia energetica del continente nel decennio 2026–2035.',
      nationIso: '276',
    },
  ];
}

// ============================================================================
// PUBLIC FACTORY
// ============================================================================

export function createInitialWorldState(
  playerNationIso: string,
  playerRole: PlayerRole,
  careerConfig?: CareerStartConfig
): WorldState {
  const effectiveRole: PlayerRole = careerConfig?.enabled ? 'opposition' : playerRole;
  const geoFeatures = loadWorldGeography();
  const validIsos = new Set(geoFeatures.map((g) => g.isoNum));
  const resolvedPlayerIso = validIsos.has(playerNationIso)
    ? playerNationIso
    : validIsos.has('380')
      ? '380'
      : geoFeatures[0]?.isoNum ?? '380';

  const nations: Record<string, Nation> = {};

  for (const geo of geoFeatures) {
    const isPlayer = geo.isoNum === resolvedPlayerIso;
    const majorSeed = MAJOR_NATION_SEEDS[geo.isoNum];
    if (majorSeed) {
      nations[geo.isoNum] = createMajorNation(geo, majorSeed, isPlayer, effectiveRole);
    } else {
      nations[geo.isoNum] = createMinorNation(geo, isPlayer, effectiveRole);
    }
  }

  const activeWars = seedDiplomacy(nations);
  const initialMarket = computeInitialMarket(nations);
  const initialClimate = { co2Ppm: 427.2, warmingC: 0 };

  const seededWorld = ensureWorldDiplomacy(
    ensureWorldIntelligence(
      ensureWorldWar(
        reviewBlocs(
          {
            version: '1.1.0',
            day: 0,
            paused: true,
            speed: 1,
            playerNationIso: resolvedPlayerIso,
            playerRole: effectiveRole,
            euFederationProgress: 22,
            euFederated: false,
            nations,
            climate: initialClimate,
            solarStormDays: 0,
            market: initialMarket,
            news: [],
            pendingEvent: null,
            pendingElectionResult: null,
            activeWars,
            lastEventDay: 0,
            recentEventIds: [],
          },
          0
        )
      )
    )
  );

  // Day-0 live synchronization pass: evaluate every nation with the exact same pipeline as tick 1
  // so StartScreen, HUD, Economy, Energy, Stato (Effetto Farfalla) and initial News never diverge.
  const pressuredNations = withSanctionPressure(seededWorld.nations);
  const evaluatedNations: Record<string, Nation> = {};
  const evaluationContext: WorldState = {
    ...seededWorld,
    nations: pressuredNations,
  };

  for (const iso of Object.keys(pressuredNations)) {
    const rawNation = pressuredNations[iso];
    const crop = cropConditions(rawNation, initialClimate, 0);
    const cropped: Nation = {
      ...rawNation,
      cropYield: crop.cropYield,
      droughtSeverity: crop.droughtSeverity,
    };
    const recalculated = recalculateNationEconomy(
      cropped,
      initialMarket,
      0,
      computeTreatyModifiers(evaluationContext, iso)
    );

    const syncedHistory =
      recalculated.history.length > 0
        ? recalculated.history.map((pt, idx) =>
            idx === recalculated.history.length - 1
              ? {
                  ...pt,
                  gdpB: recalculated.gdpB,
                  gdpGrowthPct: recalculated.gdpGrowthPct,
                  approvalPct: recalculated.approvalPct,
                  energyRatioPct: round2(recalculated.energyReserveRatio * 100),
                  inflationPct: recalculated.inflationPct,
                  debtToGdpPct: recalculated.debtToGdpPct,
                  monthlyBalanceB: recalculated.monthlyBalanceB,
                  unemploymentPct: recalculated.unemploymentPct,
                }
              : pt
          )
        : recalculated.history;

    const syncedNation: Nation = {
      ...recalculated,
      history: syncedHistory,
      causalLog:
        recalculated.isMajor || iso === resolvedPlayerIso
          ? buildCausalLog(recalculated, evaluationContext)
          : recalculated.causalLog,
    };

    evaluatedNations[iso] = syncedNation;
  }

  const syncedMarket = computeInitialMarket(evaluatedNations);
  const news = buildInitialNews(evaluatedNations);

  const finalizedWorld: WorldState = {
    ...seededWorld,
    nations: evaluatedNations,
    market: {
      ...syncedMarket,
      prices: initialMarket.prices,
      oilShockLevel: initialMarket.oilShockLevel,
    },
    news,
  };

  return ensureWorldMandate(initializeCareerAndCampaign(finalizedWorld, careerConfig));
}
