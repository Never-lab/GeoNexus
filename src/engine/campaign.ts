import {
  buildMinistryRoleTitle,
  ensureNationPoliticians,
  getHeadOfGovernment,
} from '../data/politicians';
import { formatSimDate, getSimDateParts, MONTHS_IT } from './constants';
import {
  CampaignActionId,
  CampaignLogEntry,
  CampaignPlankId,
  CareerStartConfig,
  ElectionCampaignState,
  ElectionPartyOutcome,
  ElectionPromise,
  ElectionResultReport,
  Nation,
  NewsItem,
  PlayerCareerRank,
  PlayerCareerState,
  PlayerRole,
  PoliticalParty,
  Politician,
  SocialGroupId,
  SocialGroupState,
  WorldState,
} from './types';

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round1(v: number): number {
  return Math.round(v * 10) / 10;
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

function hashDeterministic(input: string): number {
  let h = 2166136261;
  for (let i = 0; i < input.length; i++) {
    h ^= input.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function deterministicUnit(seed: string): number {
  return (hashDeterministic(seed) % 100000) / 100000;
}

function computeWeightedApprovalLocal(groups: SocialGroupState[]): number {
  if (!groups.length) return 50;
  let totalW = 0;
  let sum = 0;
  for (const g of groups) {
    const w = Math.max(0.1, g.sharePct);
    totalW += w;
    sum += g.approval * w;
  }
  return round2(clamp(sum / totalW, 0, 100));
}

function prependCampaignNews(
  news: NewsItem[],
  entry: Omit<NewsItem, 'id' | 'dateStr'> & { id?: string }
): NewsItem[] {
  const hash = hashDeterministic(`${entry.day}:${entry.title}:${news.length}`);
  const item: NewsItem = {
    id: entry.id ?? `news_camp_${entry.day}_${hash}`,
    day: entry.day,
    dateStr: formatSimDate(entry.day),
    category: entry.category,
    severity: entry.severity,
    title: entry.title,
    body: entry.body,
    nationIso: entry.nationIso,
  };
  return [item, ...news].slice(0, 80);
}

// ============================================================================
// CAREER PORTRAIT PRESETS (100% REAL HOI4 OIL-PAINTED PORTRAITS)
// ============================================================================

export interface CareerPortraitPreset {
  key: string;
  label: string;
  gender: 'M' | 'F';
}

export const CAREER_PORTRAIT_PRESETS: CareerPortraitPreset[] = [
  { key: 'pool_m_1', label: 'Statista Moderato', gender: 'M' },
  { key: 'pool_f_1', label: 'Leader Progressista', gender: 'F' },
  { key: 'pool_m_2', label: 'Economista & Giurista', gender: 'M' },
  { key: 'pool_f_2', label: 'Riformatrice Tecnica', gender: 'F' },
  { key: 'pool_m_3', label: 'Tribuno Nazionale', gender: 'M' },
  { key: 'pool_f_3', label: 'Portavoce Istituzionale', gender: 'F' },
  { key: 'pool_m_4', label: 'Giovane Dirigente', gender: 'M' },
  { key: 'pool_m_5', label: 'Stratega Parlamentare', gender: 'M' },
];

// ============================================================================
// CAREER RANKS & PROGRESSION
// ============================================================================

export interface CareerRankMeta {
  id: PlayerCareerRank;
  title: string;
  minXp: number;
  rallyBonus: number; // multiplier bonus e.g. 0.08 = +8%
  cpBonusLabel: string;
}

export const CAREER_RANKS: CareerRankMeta[] = [
  {
    id: 'activist',
    title: 'Dirigente Territoriale',
    minXp: 0,
    rallyBonus: 0,
    cpBonusLabel: 'Base carriera politica',
  },
  {
    id: 'deputy',
    title: 'Deputato & Portavoce',
    minXp: 90,
    rallyBonus: 0.08,
    cpBonusLabel: '+8% efficacia comizi e campagne',
  },
  {
    id: 'party_leader',
    title: 'Segretario di Partito',
    minXp: 210,
    rallyBonus: 0.16,
    cpBonusLabel: '+16% efficacia propaganda & +$0.8M fondi/mese',
  },
  {
    id: 'opposition_chief',
    title: 'Leader dell’Opposizione',
    minXp: 360,
    rallyBonus: 0.24,
    cpBonusLabel: '+24% impatto dibattiti TV & slancio elettorale',
  },
  {
    id: 'head_of_government',
    title: 'Capo del Governo',
    minXp: 500,
    rallyBonus: 0.28,
    cpBonusLabel: 'Guida l’Esecutivo e il Consiglio dei Ministri',
  },
  {
    id: 'statesman',
    title: 'Statista Nazionale',
    minXp: 850,
    rallyBonus: 0.35,
    cpBonusLabel: '+35% autorevolezza istituzionale & credibilità',
  },
];

export function resolveCareerRank(
  xp: number,
  role: PlayerRole,
  electionsWon: number
): PlayerCareerRank {
  if (role === 'government') {
    if (electionsWon >= 2 || xp >= 850) return 'statesman';
    return 'head_of_government';
  }
  if (xp >= 360) return 'opposition_chief';
  if (xp >= 210) return 'party_leader';
  if (xp >= 90) return 'deputy';
  return 'activist';
}

export function getCareerRankMeta(rank: PlayerCareerRank): CareerRankMeta {
  return CAREER_RANKS.find((r) => r.id === rank) ?? CAREER_RANKS[0];
}

export function getNextCareerRankMeta(rank: PlayerCareerRank): CareerRankMeta | null {
  const idx = CAREER_RANKS.findIndex((r) => r.id === rank);
  if (idx < 0 || idx >= CAREER_RANKS.length - 1) return null;
  return CAREER_RANKS[idx + 1];
}

// ============================================================================
// 10 MANIFESTO / PROPAGANDA IDEAS (PROGRAMMA ELETTORALE)
// ============================================================================

export interface CampaignPlankMeta {
  id: CampaignPlankId;
  title: string;
  shortTitle: string;
  tagline: string;
  category: 'economy' | 'social' | 'energy' | 'security' | 'institutions';
  econAxis: number; // -1..1
  socialAxis: number; // -1..1
  greenAxis: number; // -1..1
  groupAppeal: Partial<Record<SocialGroupId, number>>; // -2..+4
  relatedLawIds?: string[];
  promiseTargetSummary: string;
  checkFulfilled: (nation: Nation, euProgress: number) => boolean;
}

export const CAMPAIGN_PLANKS: CampaignPlankMeta[] = [
  {
    id: 'flat_tax_imprese',
    title: 'Taglio Tasse & Flat Tax Imprese',
    shortTitle: 'Flat Tax & Imprese',
    tagline: 'Meno pressione fiscale su partite IVA, aziende e ceto medio produttivo.',
    category: 'economy',
    econAxis: 0.78,
    socialAxis: 0.25,
    greenAxis: -0.2,
    groupAppeal: { business: 4, middleClass: 2.5, farmers: 1.5, workers: -0.5 },
    relatedLawIds: ['tax_wedge_cut', 'deregulation_market'],
    promiseTargetSummary: 'IRPEF ≤ 32% o IRES ≤ 21% oppure Cuneo Fiscale / Liberalizzazioni',
    checkFulfilled: (n) =>
      n.taxes.incomeTax <= 32 ||
      n.taxes.corporateTax <= 21 ||
      n.activeLawIds.includes('tax_wedge_cut') ||
      n.activeLawIds.includes('deregulation_market'),
  },
  {
    id: 'salario_welfare',
    title: 'Salario Minimo & Sanità Pubblica',
    shortTitle: 'Salario & Sanità',
    tagline: 'Rafforzare stipendi, ospedali pubblici e pensioni contro le disuguaglianze.',
    category: 'social',
    econAxis: -0.75,
    socialAxis: -0.35,
    greenAxis: 0.15,
    groupAppeal: { workers: 4, retirees: 3, youth: 2, business: -1 },
    relatedLawIds: ['minimum_wage', 'healthcare_hiring'],
    promiseTargetSummary: 'Sanità ≥ 7.4% PIL o Welfare ≥ 17% PIL o legge Salario Minimo / Ospedali',
    checkFulfilled: (n) =>
      n.budget.healthcare >= 7.4 ||
      n.budget.welfare >= 17 ||
      n.activeLawIds.includes('minimum_wage') ||
      n.activeLawIds.includes('healthcare_hiring'),
  },
  {
    id: 'scudo_bollette',
    title: 'Scudo Bollette & Stop Carovita',
    shortTitle: 'Scudo Bollette',
    tagline: 'Taglio accise energetiche e tutela immediata del potere d’acquisto.',
    category: 'economy',
    econAxis: -0.3,
    socialAxis: 0.05,
    greenAxis: -0.1,
    groupAppeal: { workers: 3, retirees: 3, middleClass: 2.8, farmers: 1.8 },
    relatedLawIds: ['energy_price_cap'],
    promiseTargetSummary: 'Accise energia ≤ 18%, IVA ≤ 20%, Inflazione ≤ 2.4% o legge Scudo Bollette',
    checkFulfilled: (n) =>
      n.taxes.energyExcise <= 18 ||
      n.taxes.vatTax <= 20 ||
      n.inflationPct <= 2.4 ||
      n.activeLawIds.includes('energy_price_cap'),
  },
  {
    id: 'sicurezza_confini',
    title: 'Sicurezza, Ordine & Confini',
    shortTitle: 'Sicurezza & Ordine',
    tagline: 'Più risorse a forze dell’ordine, controllo confini e difesa nazionale.',
    category: 'security',
    econAxis: 0.35,
    socialAxis: 0.85,
    greenAxis: -0.3,
    groupAppeal: { retirees: 3.2, farmers: 2.5, business: 1.5, middleClass: 1.2, youth: -0.8 },
    relatedLawIds: ['defense_modernization'],
    promiseTargetSummary: 'Sicurezza ≥ 2.5% PIL o Difesa ≥ 2.2% PIL oppure Stabilità ≥ 76%',
    checkFulfilled: (n) =>
      n.budget.security >= 2.5 ||
      n.budget.defense >= 2.2 ||
      n.stabilityPct >= 76 ||
      n.activeLawIds.includes('defense_modernization'),
  },
  {
    id: 'transizione_verde',
    title: 'Rivoluzione Rinnovabili & Clima',
    shortTitle: 'Transizione Verde',
    tagline: 'Accelerazione su solare, eolico, efficienza energetica e decarbonizzazione.',
    category: 'energy',
    econAxis: -0.35,
    socialAxis: -0.55,
    greenAxis: 0.92,
    groupAppeal: { greens: 4.5, youth: 3.2, middleClass: 1.2, farmers: -0.4 },
    relatedLawIds: ['green_grid_act'],
    promiseTargetSummary: 'Ricerca & Green ≥ 2.2% PIL o approva Decreto Transizione Verde',
    checkFulfilled: (n) =>
      n.budget.researchGreen >= 2.2 ||
      n.activeLawIds.includes('green_grid_act'),
  },
  {
    id: 'nucleare_industria',
    title: 'Nucleare SMR & Sovranità Industriale',
    shortTitle: 'Nucleare & Industria',
    tagline: 'Energia sicura 24/7 con reattori di nuova generazione per rilanciare le fabbriche.',
    category: 'energy',
    econAxis: 0.35,
    socialAxis: 0.15,
    greenAxis: -0.05,
    groupAppeal: { business: 3.5, workers: 2.4, middleClass: 1.8, greens: -1.4 },
    relatedLawIds: ['nuclear_revival'],
    promiseTargetSummary: 'Approva Piano Nucleare SMR oppure Margine Elettrico ≥ 108%',
    checkFulfilled: (n) =>
      n.activeLawIds.includes('nuclear_revival') || n.energyReserveRatio >= 1.08,
  },
  {
    id: 'europa_forte',
    title: 'Europa Forte & Difesa Comune',
    shortTitle: 'Europa Forte',
    tagline: 'Integrazione europea, debito comune, autonomia strategica e spread basso.',
    category: 'institutions',
    econAxis: 0.1,
    socialAxis: -0.5,
    greenAxis: 0.45,
    groupAppeal: { youth: 3, business: 2.6, middleClass: 2.4, greens: 1.8, farmers: -0.6 },
    relatedLawIds: ['eu_fiscal_union', 'eu_federal_referendum'],
    promiseTargetSummary: 'Spread ≤ 115 bps oppure Integrazione UE ≥ 35% o legge Pro-UE',
    checkFulfilled: (n, euProgress) =>
      n.spreadBps <= 115 ||
      euProgress >= 35 ||
      n.activeLawIds.includes('eu_fiscal_union') ||
      n.activeLawIds.includes('eu_federal_referendum'),
  },
  {
    id: 'sovranita_agricola',
    title: 'Tutela Agricoltura & Made-in-Nation',
    shortTitle: 'Filiera & Agricoltura',
    tagline: 'Difesa delle produzioni nazionali, dazi selettivi e sostegno alle filiere locali.',
    category: 'economy',
    econAxis: -0.1,
    socialAxis: 0.55,
    greenAxis: -0.25,
    groupAppeal: { farmers: 4.5, workers: 2.2, retirees: 1.8, business: 0.6 },
    relatedLawIds: ['agro_protection'],
    promiseTargetSummary: 'Dazi ≥ 8%, Infrastrutture ≥ 3.1%, PIL ≥ 1.6% o legge Sovranità Alimentare',
    checkFulfilled: (n) =>
      n.taxes.tariffs >= 8 ||
      n.budget.infrastructure >= 3.1 ||
      n.gdpGrowthPct >= 1.6 ||
      n.activeLawIds.includes('agro_protection'),
  },
  {
    id: 'giovani_digitale',
    title: 'Piano Giovani, Università & AI',
    shortTitle: 'Giovani & AI',
    tagline: 'Investimenti massicci in istruzione, ricerca tecnologica, casa e occupazione giovanile.',
    category: 'social',
    econAxis: -0.15,
    socialAxis: -0.65,
    greenAxis: 0.45,
    groupAppeal: { youth: 4.5, middleClass: 2.5, business: 2, greens: 1.5 },
    relatedLawIds: ['housing_youth_plan', 'semiconductor_chips_act'],
    promiseTargetSummary: 'Istruzione ≥ 5.0%, Ricerca ≥ 2.2%, Disoccupazione ≤ 5.8% o Piano Casa / AI',
    checkFulfilled: (n) =>
      n.budget.education >= 5.0 ||
      n.budget.researchGreen >= 2.2 ||
      n.unemploymentPct <= 5.8 ||
      n.activeLawIds.includes('housing_youth_plan') ||
      n.activeLawIds.includes('semiconductor_chips_act'),
  },
  {
    id: 'mani_pulite',
    title: 'Trasparenza, Taglio Sprechi & Legalità',
    shortTitle: 'Mani Pulite',
    tagline: 'Zero tolleranza su scandali, conti in ordine e riforma della macchina statale.',
    category: 'institutions',
    econAxis: 0.05,
    socialAxis: 0.05,
    greenAxis: 0.1,
    groupAppeal: { middleClass: 3.2, youth: 2.5, workers: 2.2, retirees: 2.0 },
    relatedLawIds: ['anti_corruption_digital'],
    promiseTargetSummary: 'Nessuno scandalo attivo nei ministeri con Stabilità ≥ 72% o Stato Digitale',
    checkFulfilled: (n) => {
      const hasScandal = (n.politicians ?? []).some((p) => p.ministryId && p.inScandal);
      return !hasScandal && (n.stabilityPct >= 72 || n.activeLawIds.includes('anti_corruption_digital'));
    },
  },
];

export const MAX_CAMPAIGN_PLANKS = 3;

export function getPlankMeta(id: CampaignPlankId): CampaignPlankMeta {
  return CAMPAIGN_PLANKS.find((p) => p.id === id) ?? CAMPAIGN_PLANKS[0];
}

// ============================================================================
// 6 PROPAGANDA & CAMPAIGN ACTIONS
// ============================================================================

export interface CampaignActionMeta {
  id: CampaignActionId;
  title: string;
  subtitle: string;
  description: string;
  politicalCost: number;
  fundsCostM: number;
  cooldownDays: number;
  careerXp: number;
  targetSummary: string;
}

export const CAMPAIGN_ACTIONS: CampaignActionMeta[] = [
  {
    id: 'piazza_rally',
    title: 'Comizio Nazionale in Piazza',
    subtitle: 'Mobilitazione diretta & slancio elettorale',
    description:
      'Riempi la piazza principale presentando le tue 3 idee di programma: spinge subito i sondaggi del partito e l’entusiasmo degli elettori.',
    politicalCost: 8,
    fundsCostM: 1.2,
    cooldownDays: 20,
    careerXp: 35,
    targetSummary: '+2.4% / +4.8% sondaggi • +6 Slancio • +35 XP Carriera',
  },
  {
    id: 'tv_debate',
    title: 'Dibattito Televisivo in Prima Serata',
    subtitle: 'Sfida diretta contro il leader rivale',
    description:
      'Confronto live in TV nazionale: scala con Carisma, Competenza e Coerenza delle tue idee. Una grande prova sposta milioni di indecisi!',
    politicalCost: 10,
    fundsCostM: 0.8,
    cooldownDays: 30,
    careerXp: 50,
    targetSummary: 'Alto impatto (-1% / +6.2% sondaggi) • +8 Slancio • +50 XP',
  },
  {
    id: 'social_blitz',
    title: 'Campagna Social & Video Virali',
    subtitle: 'Propaganda digitale mirata ad alta frequenza',
    description:
      'Lancia clip brevi, infografiche e sponsorizzazioni sulle tue idee chiave per conquistare Giovani, Ceto Medio e astensionisti.',
    politicalCost: 5,
    fundsCostM: 0.9,
    cooldownDays: 14,
    careerXp: 25,
    targetSummary: '+1.6% / +3.2% sondaggi • +4 Slancio • +25 XP',
  },
  {
    id: 'regional_tour',
    title: 'Tour Territoriale nelle Province',
    subtitle: 'Mercati, fabbriche e piazze locali',
    description:
      'Incontra lavoratori, agricoltori, pensionati e imprese locali su tutto il territorio nazionale consolidando la base e l’affluenza.',
    politicalCost: 7,
    fundsCostM: 1.0,
    cooldownDays: 22,
    careerXp: 32,
    targetSummary: '+2.0% / +3.8% sondaggi • +2.5% Affluenza • +32 XP',
  },
  {
    id: 'opponent_dossier',
    title: 'Dossier Mediatico contro gli Avversari',
    subtitle: 'Attacco mirato su bollette, inflazione e crisi',
    description:
      'Smaschera i punti deboli della coalizione rivale davanti alla stampa: più forte se economia o energia sono in difficoltà, ma attenzione al contraccolpo!',
    politicalCost: 9,
    fundsCostM: 1.1,
    cooldownDays: 28,
    careerXp: 30,
    targetSummary: '-3.5% rivale • +1.8% / +4.2% tuo partito • Rischio credibilità',
  },
  {
    id: 'fundraiser_convention',
    title: 'Convention & Raccolta Fondi',
    subtitle: 'Tesseramento, donatori e macchina elettorale',
    description:
      'Organizza la convention programmatica del tuo partito: ricarica Fondi Campagna, Capitale Politico e consolida la credibilità del leader.',
    politicalCost: 0,
    fundsCostM: 0,
    cooldownDays: 35,
    careerXp: 40,
    targetSummary: '+$2.8M–$4.2M Fondi • +12 CP • +3 Credibilità • +40 XP',
  },
];

export function getCampaignActionMeta(id: CampaignActionId): CampaignActionMeta {
  return CAMPAIGN_ACTIONS.find((a) => a.id === id) ?? CAMPAIGN_ACTIONS[0];
}

// ============================================================================
// SYNERGY, DEFAULT PLANKS & SEAT PROJECTION
// ============================================================================

export function pickDefaultPlanksForParty(party: PoliticalParty | undefined): CampaignPlankId[] {
  if (!party) return ['scudo_bollette', 'mani_pulite', 'giovani_digitale'];
  const scored = CAMPAIGN_PLANKS.map((plank) => {
    const dist =
      Math.abs(plank.econAxis - party.econAxis) * 0.45 +
      Math.abs(plank.socialAxis - party.socialAxis) * 0.35 +
      Math.abs(plank.greenAxis - party.greenAxis) * 0.2;
    return { id: plank.id, dist };
  }).sort((a, b) => a.dist - b.dist);

  return scored.slice(0, MAX_CAMPAIGN_PLANKS).map((s) => s.id);
}

export interface ManifestoEvaluation {
  coherencePct: number; // 0..100
  weightedAppeal: number; // -2..+4
  groupScores: Record<SocialGroupId, number>;
  topGroups: SocialGroupId[];
}

export function evaluateManifestoSynergy(
  nation: Nation,
  party: PoliticalParty | undefined,
  selectedPlanks: CampaignPlankId[]
): ManifestoEvaluation {
  const groupScores: Record<SocialGroupId, number> = {
    workers: 0,
    middleClass: 0,
    business: 0,
    retirees: 0,
    youth: 0,
    farmers: 0,
    greens: 0,
  };

  if (selectedPlanks.length === 0) {
    return {
      coherencePct: 45,
      weightedAppeal: 0,
      groupScores,
      topGroups: [],
    };
  }

  let coherenceSum = 0;
  for (const plankId of selectedPlanks) {
    const plank = getPlankMeta(plankId);
    if (party) {
      const dist =
        Math.abs(plank.econAxis - party.econAxis) * 0.45 +
        Math.abs(plank.socialAxis - party.socialAxis) * 0.35 +
        Math.abs(plank.greenAxis - party.greenAxis) * 0.2;
      coherenceSum += clamp(100 - dist * 58, 25, 100);
    } else {
      coherenceSum += 75;
    }

    for (const [gid, val] of Object.entries(plank.groupAppeal)) {
      groupScores[gid as SocialGroupId] = round1(
        groupScores[gid as SocialGroupId] + (val ?? 0)
      );
    }
  }

  const coherencePct = Math.round(coherenceSum / selectedPlanks.length);
  let totalShare = 0;
  let weightedSum = 0;
  for (const g of nation.socialGroups) {
    const share = Math.max(0.1, g.sharePct);
    totalShare += share;
    weightedSum += (groupScores[g.id] ?? 0) * share;
  }

  const weightedAppeal = round2(totalShare > 0 ? weightedSum / totalShare : 0);
  const topGroups = (Object.entries(groupScores) as Array<[SocialGroupId, number]>)
    .filter(([, score]) => score >= 2)
    .sort((a, b) => b[1] - a[1])
    .slice(0, 3)
    .map(([gid]) => gid);

  return {
    coherencePct,
    weightedAppeal,
    groupScores,
    topGroups,
  };
}

export interface ProjectedPartySeat {
  partyId: string;
  shortName: string;
  name: string;
  color: string;
  supportPct: number;
  projectedSeats: number;
  currentSeats: number;
  inCoalition: boolean;
  isPlayerParty: boolean;
}

export function projectElectionSeats(nation: Nation): {
  parties: ProjectedPartySeat[];
  majorityNeeded: number;
  playerPartySeats: number;
  playerBlocSeats: number;
} {
  const totalSeats = Math.max(1, nation.totalSeats);
  const majorityNeeded = Math.floor(totalSeats / 2) + 1;
  const list = nation.parties;
  if (list.length === 0) {
    return { parties: [], majorityNeeded, playerPartySeats: 0, playerBlocSeats: 0 };
  }

  const hasBonus = nation.activeLawIds.includes('electoral_stability');
  const bonusSeats = hasBonus ? Math.max(1, Math.round(totalSeats * 0.05)) : 0;
  const distributable = Math.max(list.length, totalSeats - bonusSeats);
  const sumSupport = list.reduce((acc, p) => acc + Math.max(0.1, p.supportPct), 0);

  const exact = list.map((p) => (Math.max(0.1, p.supportPct) / sumSupport) * distributable);
  const floors = exact.map((e) => Math.floor(e));
  let assigned = floors.reduce((a, b) => a + b, 0);
  const remainders = exact
    .map((e, idx) => ({ idx, rem: e - floors[idx] }))
    .sort((a, b) => b.rem - a.rem);
  let r = 0;
  while (assigned < distributable && remainders.length > 0) {
    floors[remainders[r % remainders.length].idx] += 1;
    assigned += 1;
    r += 1;
  }
  if (bonusSeats > 0) {
    let topIdx = 0;
    for (let i = 1; i < list.length; i++) {
      if (list[i].supportPct > list[topIdx].supportPct) topIdx = i;
    }
    floors[topIdx] += bonusSeats;
  }

  const projected: ProjectedPartySeat[] = list.map((p, idx) => ({
    partyId: p.id,
    shortName: p.shortName,
    name: p.name,
    color: p.color,
    supportPct: p.supportPct,
    projectedSeats: floors[idx],
    currentSeats: p.seats,
    inCoalition: p.inCoalition,
    isPlayerParty: p.isPlayerParty,
  }));

  const playerParty = projected.find((p) => p.isPlayerParty);
  const playerPartySeats = playerParty?.projectedSeats ?? 0;
  const playerBlocSeats = playerParty
    ? projected
        .filter((p) => p.inCoalition === playerParty.inCoalition)
        .reduce((acc, p) => acc + p.projectedSeats, 0)
    : 0;

  return {
    parties: projected.sort((a, b) => b.supportPct - a.supportPct),
    majorityNeeded,
    playerPartySeats,
    playerBlocSeats,
  };
}

// ============================================================================
// INITIALIZATION & HYDRATION
// ============================================================================

function findOrCreatePlayerPolitician(
  nation: Nation,
  playerRole: PlayerRole,
  careerConfig?: CareerStartConfig
): { nation: Nation; politicianId: string; partyId: string } {
  const existingRoster = ensureNationPoliticians(nation);
  let parties = nation.parties.map((p) => ({ ...p }));

  if (careerConfig?.enabled) {
    // Select user's chosen party (or strongest opposition party)
    const chosenParty =
      parties.find((p) => p.id === careerConfig.partyId) ??
      parties.filter((p) => !p.inCoalition).sort((a, b) => b.supportPct - a.supportPct)[0] ??
      parties[0];

    const chosenPartyId = chosenParty?.id ?? 'independent';

    // Ensure the career player's party starts in opposition so they climb to govern!
    const allInCoalitionAfter = parties.every((p) => p.id === chosenPartyId || !p.inCoalition);
    parties = parties.map((p) => {
      if (p.id === chosenPartyId) {
        return {
          ...p,
          isPlayerParty: true,
          inCoalition: false,
        };
      }
      if (allInCoalitionAfter) {
        // Guarantee there is an incumbent coalition to challenge
        return { ...p, isPlayerParty: false, inCoalition: true };
      }
      return { ...p, isPlayerParty: false };
    });

    const firstName = careerConfig.firstName.trim() || 'Lorenzo';
    const lastName = careerConfig.lastName.trim() || 'Conti';
    const politicianId = `pol_${nation.isoNum}_player_career`;
    const partyObj = parties.find((p) => p.id === chosenPartyId);

    const customPolitician: Politician = {
      id: politicianId,
      firstName,
      lastName,
      age: 41,
      gender: careerConfig.gender,
      birthplace: nation.capital,
      partyId: chosenPartyId,
      roleTitle: `Candidato Leader · ${partyObj?.shortName ?? 'Movimento'}`,
      ministryId: null,
      ideologyLabel: partyObj?.name ?? 'Riformista Nazionale',
      econAxis: partyObj?.econAxis ?? 0,
      socialAxis: partyObj?.socialAxis ?? 0,
      greenAxis: partyObj?.greenAxis ?? 0,
      bio: `Figura emergente della politica in ${nation.name}, alla guida della campagna elettorale di ${partyObj?.name ?? 'nuovo movimento'} con l’obiettivo di conquistare la maggioranza parlamentare.`,
      background: 'Carriera Politica — Candidato del Giocatore',
      competence: 78,
      loyalty: 100,
      charisma: 82,
      integrity: 84,
      ambition: 90,
      traits: ['charismatic_orator', 'reformist_jurist'],
      portrait: {
        skinTone: '#d9b59a',
        hairColor: '#3a2d24',
        hairStyle: careerConfig.gender === 'F' ? 'wavy_bob' : 'short_part',
        suitColor: '#25303d',
        tieColor: '#7a3338',
        bgTone: '#1f262e',
        glasses: false,
        beard: 'none',
        ageLines: 1,
      },
      portraitKey: careerConfig.portraitKey || (careerConfig.gender === 'F' ? 'pool_f_1' : 'pool_m_1'),
      tenureDays: 0,
    };

    const filteredRoster = existingRoster.filter((p) => p.id !== politicianId);
    const updatedNation: Nation = {
      ...nation,
      parties,
      politicians: [...filteredRoster, customPolitician],
      // In Career Mode, put the first general election 180 days away so campaign starts right away!
      nextElectionDay: 180,
      politicalCapital: Math.max(nation.politicalCapital, 45),
    };

    return {
      nation: updatedNation,
      politicianId,
      partyId: chosenPartyId,
    };
  }

  // Standard start (Government or Opposition): bind to existing Premier or Opposition Leader
  const playerParty =
    parties.find((p) => p.isPlayerParty) ??
    (playerRole === 'government'
      ? parties.filter((p) => p.inCoalition).sort((a, b) => b.seats - a.seats)[0]
      : parties.filter((p) => !p.inCoalition).sort((a, b) => b.seats - a.seats)[0]) ??
    parties[0];

  const partyId = playerParty?.id ?? 'independent';
  let chosenPol: Politician | undefined;

  if (playerRole === 'government') {
    chosenPol = getHeadOfGovernment({ ...nation, politicians: existingRoster }) ?? existingRoster[0];
  } else {
    chosenPol =
      existingRoster.find((p) => p.partyId === partyId && p.ministryId === null) ??
      existingRoster.find((p) => p.ministryId === null) ??
      existingRoster[0];
  }

  return {
    nation: { ...nation, politicians: existingRoster },
    politicianId: chosenPol?.id ?? `pol_${nation.isoNum}_pm`,
    partyId,
  };
}

export function initializeCareerAndCampaign(
  state: WorldState,
  careerConfig?: CareerStartConfig
): WorldState {
  const nation = state.nations[state.playerNationIso];
  if (!nation) return state;

  const effectiveRole: PlayerRole = careerConfig?.enabled ? 'opposition' : state.playerRole;
  const { nation: updatedNation, politicianId, partyId } = findOrCreatePlayerPolitician(
    nation,
    effectiveRole,
    careerConfig
  );

  const playerParty = updatedNation.parties.find((p) => p.id === partyId);
  const initialPlanks =
    careerConfig?.enabled && careerConfig.initialPlanks.length > 0
      ? careerConfig.initialPlanks.slice(0, MAX_CAMPAIGN_PLANKS)
      : pickDefaultPlanksForParty(playerParty);

  const proj = projectElectionSeats(updatedNation);
  const initialXp = effectiveRole === 'government' ? 520 : careerConfig?.enabled ? 35 : 220;
  const initialRank = resolveCareerRank(initialXp, effectiveRole, effectiveRole === 'government' ? 1 : 0);

  const career: PlayerCareerState = {
    enabled: Boolean(careerConfig?.enabled || effectiveRole === 'opposition'),
    politicianId,
    partyId,
    rank: initialRank,
    careerXp: initialXp,
    campaignFundsM: careerConfig?.enabled ? 4.8 : 6.0,
    credibility: 78,
    electionsWon: effectiveRole === 'government' ? 1 : 0,
    electionsContested: 0,
    promises: [],
  };

  const daysToElection = Math.max(0, updatedNation.nextElectionDay - state.day);
  const dateParts = getSimDateParts(state.day);
  const snapLabel = `${MONTHS_IT[dateParts.month]} ${dateParts.year}`;

  const campaign: ElectionCampaignState = {
    active: Boolean(careerConfig?.enabled) || daysToElection <= 180,
    selectedPlanks: initialPlanks,
    momentum: careerConfig?.enabled ? 3 : 0,
    turnoutBoost: 0,
    actionCooldowns: {},
    pollHistory: [
      {
        day: state.day,
        label: snapLabel,
        playerSupportPct: playerParty?.supportPct ?? 22,
        coalitionProjectedSeats: proj.playerBlocSeats,
      },
    ],
    log: careerConfig?.enabled
      ? [
          {
            id: `camp_init_${state.day}`,
            day: state.day,
            dateStr: formatSimDate(state.day),
            actionId: 'milestone',
            headline: `Candidatura lanciata con ${playerParty?.name ?? 'il tuo partito'}`,
            detail: `Elezioni fissate tra ${daysToElection} giorni: scegli le tue 3 idee di programma e conquista la maggioranza!`,
            pollDelta: 0,
            tone: 'positive',
          },
        ]
      : [],
    announcedElectionDay: daysToElection <= 180 ? updatedNation.nextElectionDay : undefined,
  };

  let news = state.news;
  if (careerConfig?.enabled) {
    const pol = updatedNation.politicians?.find((p) => p.id === politicianId);
    news = prependCampaignNews(news, {
      day: state.day,
      category: 'politics',
      severity: 'info',
      title: `Nuova sfida politica in ${updatedNation.name}: ${pol ? `${pol.firstName} ${pol.lastName}` : 'Nuovo Leader'} scende in campo!`,
      body: `Aperta la corsa alle elezioni tra 180 giorni: ${playerParty?.name ?? 'il movimento'} presenta il programma elettorale per conquistare la guida del Paese.`,
      nationIso: updatedNation.isoNum,
    });
  }

  return {
    ...state,
    playerRole: effectiveRole,
    nations: {
      ...state.nations,
      [updatedNation.isoNum]: updatedNation,
    },
    career,
    campaign,
    pendingElectionResult: state.pendingElectionResult ?? null,
    news,
  };
}

export function ensureCareerAndCampaign(state: WorldState): WorldState {
  if (state.career && state.campaign) {
    return state;
  }
  return initializeCareerAndCampaign(state);
}

// ============================================================================
// PLAYER ACTIONS: MANIFESTO PLANKS, PROPAGANDA OPERATIONS, SNAP ELECTIONS
// ============================================================================

export function toggleCampaignPlank(
  state: WorldState,
  plankId: CampaignPlankId
): { state: WorldState; ok: boolean; message: string } {
  const hydrated = ensureCareerAndCampaign(state);
  const campaign = hydrated.campaign!;
  const current = campaign.selectedPlanks;
  const plank = getPlankMeta(plankId);

  if (current.includes(plankId)) {
    if (current.length <= 1) {
      return {
        state: hydrated,
        ok: false,
        message: 'Devi mantenere almeno 1 idea attiva nel programma elettorale.',
      };
    }
    const nextPlanks = current.filter((id) => id !== plankId);
    return {
      state: {
        ...hydrated,
        campaign: {
          ...campaign,
          selectedPlanks: nextPlanks,
        },
      },
      ok: true,
      message: `Rimossa dal programma: "${plank.shortTitle}".`,
    };
  }

  if (current.length >= MAX_CAMPAIGN_PLANKS) {
    return {
      state: hydrated,
      ok: false,
      message: `Puoi selezionare al massimo ${MAX_CAMPAIGN_PLANKS} idee chiave: deselezionane prima una.`,
    };
  }

  const nextPlanks = [...current, plankId];
  return {
    state: {
      ...hydrated,
      campaign: {
        ...campaign,
        selectedPlanks: nextPlanks,
      },
    },
    ok: true,
    message: `Aggiunta al programma elettorale: "${plank.shortTitle}".`,
  };
}

function adjustPartiesAfterPropaganda(
  parties: PoliticalParty[],
  playerPartyId: string,
  playerDelta: number,
  rivalDelta: number,
  playerInCoalition: boolean
): PoliticalParty[] {
  const rivals = parties.filter((p) => p.inCoalition !== playerInCoalition);
  const mainRival = [...rivals].sort((a, b) => b.supportPct - a.supportPct)[0];

  const adjusted = parties.map((p) => {
    if (p.id === playerPartyId) {
      return { ...p, supportPct: clamp(p.supportPct + playerDelta, 3, 62) };
    }
    if (mainRival && p.id === mainRival.id && rivalDelta !== 0) {
      return { ...p, supportPct: clamp(p.supportPct + rivalDelta, 3, 58) };
    }
    if (p.inCoalition !== playerInCoalition) {
      return { ...p, supportPct: clamp(p.supportPct - playerDelta * 0.38, 3, 58) };
    }
    return { ...p, supportPct: clamp(p.supportPct + playerDelta * 0.14, 3, 58) };
  });

  const sum = adjusted.reduce((acc, p) => acc + p.supportPct, 0);
  if (sum <= 0) return adjusted;
  const normalized = adjusted.map((p) => ({
    ...p,
    supportPct: round2((p.supportPct / sum) * 100),
  }));
  const drift = round2(100 - normalized.reduce((acc, p) => acc + p.supportPct, 0));
  if (normalized.length > 0) {
    normalized[0] = { ...normalized[0], supportPct: round2(normalized[0].supportPct + drift) };
  }
  return normalized;
}

export function executeCampaignAction(
  state: WorldState,
  actionId: CampaignActionId
): { state: WorldState; ok: boolean; message: string } {
  const hydrated = ensureCareerAndCampaign(state);
  const nation = hydrated.nations[hydrated.playerNationIso];
  const career = hydrated.career!;
  const campaign = hydrated.campaign!;

  if (!nation) {
    return { state: hydrated, ok: false, message: 'Nazione non trovata.' };
  }

  const meta = getCampaignActionMeta(actionId);
  const readyDay = campaign.actionCooldowns[actionId] ?? 0;
  if (hydrated.day < readyDay) {
    const left = readyDay - hydrated.day;
    return {
      state: hydrated,
      ok: false,
      message: `"${meta.title}" sarà nuovamente disponibile tra ${left} giorni.`,
    };
  }

  if (nation.politicalCapital < meta.politicalCost) {
    return {
      state: hydrated,
      ok: false,
      message: `Capitale Politico insufficiente: servono ${meta.politicalCost} CP (disponibili: ${Math.floor(nation.politicalCapital)}).`,
    };
  }

  if (career.campaignFundsM < meta.fundsCostM) {
    return {
      state: hydrated,
      ok: false,
      message: `Fondi Campagna insufficienti: servono $${meta.fundsCostM.toFixed(1)}M (disponibili: $${career.campaignFundsM.toFixed(1)}M). Organizza una Convention per raccogliere fondi!`,
    };
  }

  const playerParty =
    nation.parties.find((p) => p.id === career.partyId) ??
    nation.parties.find((p) => p.isPlayerParty) ??
    nation.parties[0];
  if (!playerParty) {
    return { state: hydrated, ok: false, message: 'Nessun partito associato alla tua carriera.' };
  }

  const politician = (nation.politicians ?? []).find((p) => p.id === career.politicianId);
  const charisma = politician?.charisma ?? 72;
  const competence = politician?.competence ?? 72;
  const integrity = politician?.integrity ?? 75;
  const rankMeta = getCareerRankMeta(career.rank);
  const synergy = evaluateManifestoSynergy(nation, playerParty, campaign.selectedPlanks);

  // Skill & coherence multiplier (0.85 .. 1.45)
  const skillMult =
    (0.75 + (charisma / 100) * 0.35 + (synergy.coherencePct / 100) * 0.22 + rankMeta.rallyBonus) *
    (0.85 + (career.credibility / 100) * 0.25);

  const roll = deterministicUnit(
    `${nation.isoNum}:${hydrated.day}:${actionId}:${career.careerXp}:${campaign.log.length}`
  );

  let pollDelta = 0;
  let rivalDelta = 0;
  let momentumDelta = 0;
  let turnoutDelta = 0;
  let credibilityDelta = 0;
  let fundsDeltaM = -meta.fundsCostM;
  let cpDelta = -meta.politicalCost;
  let govApprovalDelta = 0;
  let groupSpecificDeltas: Partial<Record<SocialGroupId, number>> = {};
  let headline = meta.title;
  let detail = '';
  let tone: CampaignLogEntry['tone'] = 'positive';

  if (actionId === 'piazza_rally') {
    pollDelta = round2(clamp((2.2 + Math.max(0, synergy.weightedAppeal) * 0.65) * skillMult, 1.8, 5.2));
    momentumDelta = 6;
    turnoutDelta = 1.5;
    govApprovalDelta = hydrated.playerRole === 'government' ? 2.0 : -1.8;
    for (const gid of synergy.topGroups) {
      groupSpecificDeltas[gid] = hydrated.playerRole === 'government' ? 2.5 : -2.2;
    }
    const ideaNames = campaign.selectedPlanks.map((id) => getPlankMeta(id).shortTitle).join(', ');
    headline = `Grande comizio di ${playerParty.shortName} a ${nation.capital}`;
    detail = `Piazza gremita sulle idee "${ideaNames}": ${playerParty.shortName} sale di +${pollDelta.toFixed(1)}% nei sondaggi.`;
  } else if (actionId === 'tv_debate') {
    const debateScore = (charisma * 0.45 + competence * 0.4 + synergy.coherencePct * 0.15) / 100;
    const outcome = debateScore + (roll - 0.38) * 0.35;
    if (outcome >= 0.72) {
      pollDelta = round2(clamp(3.6 + (outcome - 0.72) * 8.5, 3.6, 6.2));
      rivalDelta = -2.2;
      momentumDelta = 9;
      credibilityDelta = 3;
      govApprovalDelta = hydrated.playerRole === 'government' ? 2.6 : -2.6;
      headline = `Trionfo nel dibattito TV in prima serata!`;
      detail = `${politician ? `${politician.firstName} ${politician.lastName}` : playerParty.shortName} domina il confronto sui temi del programma: +${pollDelta.toFixed(1)}% nei sondaggi!`;
    } else if (outcome >= 0.46) {
      pollDelta = round2(clamp(1.6 + (outcome - 0.46) * 5.0, 1.6, 3.2));
      rivalDelta = -0.8;
      momentumDelta = 4;
      credibilityDelta = 1;
      headline = `Solida prova al dibattito televisivo`;
      detail = `Confronto equilibrato ma convincente sulle proposte chiave: +${pollDelta.toFixed(1)}% di consensi.`;
    } else {
      pollDelta = -0.8;
      momentumDelta = -2;
      credibilityDelta = -2;
      tone = 'negative';
      headline = `Dibattito TV in salita tra polemiche`;
      detail = `Una replica imprecisa sulle coperture finanziarie frena la rimonta (${pollDelta.toFixed(1)}% nei sondaggi).`;
    }
  } else if (actionId === 'social_blitz') {
    pollDelta = round2(clamp((1.5 + (synergy.groupScores.youth + synergy.groupScores.middleClass) * 0.14) * skillMult, 1.3, 3.4));
    momentumDelta = 4;
    turnoutDelta = 1.0;
    groupSpecificDeltas = {
      youth: hydrated.playerRole === 'government' ? 2.5 : -2.2,
      middleClass: hydrated.playerRole === 'government' ? 1.5 : -1.5,
    };
    headline = `Campagna social virale per ${playerParty.shortName}`;
    detail = `Milioni di visualizzazioni sulle proposte di programma: +${pollDelta.toFixed(1)}% nei sondaggi tra giovani e ceto medio.`;
  } else if (actionId === 'regional_tour') {
    pollDelta = round2(clamp((1.9 + (synergy.groupScores.workers + synergy.groupScores.farmers) * 0.14) * skillMult, 1.6, 4.0));
    momentumDelta = 4.5;
    turnoutDelta = 2.5;
    credibilityDelta = 2;
    groupSpecificDeltas = {
      workers: hydrated.playerRole === 'government' ? 2.0 : -1.8,
      farmers: hydrated.playerRole === 'government' ? 2.4 : -2.0,
      retirees: hydrated.playerRole === 'government' ? 1.8 : -1.5,
    };
    headline = `Tour nelle province di ${nation.name}`;
    detail = `Tappe tra fabbriche, mercati e distretti agricoli: +${pollDelta.toFixed(1)}% nei sondaggi e +2.5% di mobilitazione al voto.`;
  } else if (actionId === 'opponent_dossier') {
    const economicWeakness =
      Math.max(0, nation.inflationPct - 2.6) * 0.65 +
      Math.max(0, 1.0 - nation.energyReserveRatio) * 14 +
      Math.max(0, nation.unemploymentPct - 6.8) * 0.45;
    const backfire = roll < 0.2 && integrity < 75;
    if (backfire) {
      pollDelta = -0.6;
      credibilityDelta = -5;
      momentumDelta = -2;
      tone = 'negative';
      headline = `Dossier mediatico respinto: polemica sul tono della campagna`;
      detail = `Gli avversari smentiscono le accuse in diretta TV: -5 Credibilità e lieve flessione nei sondaggi.`;
    } else {
      pollDelta = round2(clamp((1.8 + economicWeakness * 0.55) * (0.85 + charisma / 220), 1.7, 4.4));
      rivalDelta = round2(-clamp(2.4 + economicWeakness * 0.45, 2.2, 4.8));
      momentumDelta = 5;
      credibilityDelta = -1;
      govApprovalDelta = hydrated.playerRole === 'government' ? 1.5 : -3.5;
      headline = `Dossier scottante colpisce la coalizione rivale`;
      detail = `La campagna d’attacco erode i rivali (${rivalDelta.toFixed(1)}%) e spinge ${playerParty.shortName} (+${pollDelta.toFixed(1)}%).`;
    }
  } else {
    // fundraiser_convention
    const raisedM = round1(2.6 + (playerParty.supportPct / 100) * 3.5 + (charisma / 100) * 1.1);
    fundsDeltaM = raisedM;
    cpDelta = 12;
    credibilityDelta = 3;
    momentumDelta = 2;
    pollDelta = 0.6;
    headline = `Convention programmatica: raccolti $${raisedM.toFixed(1)}M`;
    detail = `Militanti e donatori sostengono la campagna (+$${raisedM.toFixed(1)}M fondi, +12 Capitale Politico, +3 Credibilità).`;
  }

  const nextParties = adjustPartiesAfterPropaganda(
    nation.parties,
    playerParty.id,
    pollDelta,
    rivalDelta,
    playerParty.inCoalition
  );
  const updatedGroups = nation.socialGroups.map((g) => {
    const extra = groupSpecificDeltas[g.id] ?? 0;
    return {
      ...g,
      approval: round2(clamp(g.approval + govApprovalDelta + extra, 0, 100)),
    };
  });

  const nextNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital + cpDelta, 0, 100)),
    parties: nextParties,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApprovalLocal(updatedGroups),
  };

  const nextXp = career.careerXp + meta.careerXp;
  const nextRank = resolveCareerRank(nextXp, hydrated.playerRole, career.electionsWon);
  const promoted = nextRank !== career.rank;

  const nextCareer: PlayerCareerState = {
    ...career,
    careerXp: nextXp,
    rank: nextRank,
    campaignFundsM: round1(Math.max(0, career.campaignFundsM + fundsDeltaM)),
    credibility: Math.round(clamp(career.credibility + credibilityDelta, 10, 100)),
  };

  const nextPlayerParty = nextParties.find((p) => p.id === playerParty.id);
  const proj = projectElectionSeats(nextNation);
  const dateParts = getSimDateParts(hydrated.day);
  const snapLabel = `${dateParts.date} ${MONTHS_IT[dateParts.month]}`;

  const logEntry: CampaignLogEntry = {
    id: `camp_${hydrated.day}_${actionId}_${campaign.log.length}`,
    day: hydrated.day,
    dateStr: formatSimDate(hydrated.day),
    actionId,
    headline,
    detail,
    pollDelta,
    tone,
  };

  const extraLog: CampaignLogEntry[] = promoted
    ? [
        {
          id: `camp_rank_${hydrated.day}_${nextRank}`,
          day: hydrated.day,
          dateStr: formatSimDate(hydrated.day),
          actionId: 'milestone',
          headline: `Promozione Carriera: ${getCareerRankMeta(nextRank).title}!`,
          detail: `La tua ascesa politica sblocca: ${getCareerRankMeta(nextRank).cpBonusLabel}.`,
          pollDelta: 0,
          tone: 'positive',
        },
        logEntry,
      ]
    : [logEntry];

  const nextCampaign: ElectionCampaignState = {
    ...campaign,
    active: true,
    momentum: round1(clamp(campaign.momentum + momentumDelta, -20, 30)),
    turnoutBoost: round1(clamp(campaign.turnoutBoost + turnoutDelta, -5, 12)),
    actionCooldowns: {
      ...campaign.actionCooldowns,
      [actionId]: hydrated.day + meta.cooldownDays,
    },
    pollHistory: [
      ...campaign.pollHistory,
      {
        day: hydrated.day,
        label: snapLabel,
        playerSupportPct: nextPlayerParty?.supportPct ?? playerParty.supportPct,
        coalitionProjectedSeats: proj.playerBlocSeats,
      },
    ].slice(-24),
    log: [...extraLog, ...campaign.log].slice(0, 20),
  };

  let nextNews = prependCampaignNews(hydrated.news, {
    day: hydrated.day,
    category: 'politics',
    severity: tone === 'negative' ? 'warning' : 'info',
    title: headline,
    body: detail,
    nationIso: nation.isoNum,
  });

  if (promoted) {
    nextNews = prependCampaignNews(nextNews, {
      day: hydrated.day,
      category: 'politics',
      severity: 'info',
      title: `Carriera Politica: nominato ${getCareerRankMeta(nextRank).title}!`,
      body: `Cresce il peso politico di ${politician ? `${politician.firstName} ${politician.lastName}` : playerParty.shortName} in ${nation.name}.`,
      nationIso: nation.isoNum,
    });
  }

  return {
    state: {
      ...hydrated,
      nations: {
        ...hydrated.nations,
        [nation.isoNum]: nextNation,
      },
      career: nextCareer,
      campaign: nextCampaign,
      news: nextNews,
    },
    ok: true,
    message: promoted
      ? `${headline} — Promosso a ${getCareerRankMeta(nextRank).title}!`
      : detail,
  };
}

export function callSnapElection(
  state: WorldState
): { state: WorldState; ok: boolean; message: string } {
  const hydrated = ensureCareerAndCampaign(state);
  const nation = hydrated.nations[hydrated.playerNationIso];
  if (!nation) return { state: hydrated, ok: false, message: 'Nazione non trovata.' };

  if (hydrated.playerRole !== 'government') {
    return {
      state: hydrated,
      ok: false,
      message: 'Solo il Capo del Governo può sciogliere le Camere (all’opposizione usa la Mozione di Sfiducia).',
    };
  }

  const daysLeft = nation.nextElectionDay - hydrated.day;
  if (daysLeft <= 95) {
    return {
      state: hydrated,
      ok: false,
      message: `Le elezioni sono già imminenti (tra ${Math.max(0, daysLeft)} giorni)!`,
    };
  }

  const cost = 15;
  if (nation.politicalCapital < cost) {
    return {
      state: hydrated,
      ok: false,
      message: `Servono ${cost} CP per convocare elezioni anticipate.`,
    };
  }

  const targetElectionDay = hydrated.day + 90;
  const updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(nation.politicalCapital - cost),
    nextElectionDay: targetElectionDay,
  };

  const news = prependCampaignNews(hydrated.news, {
    day: hydrated.day,
    category: 'politics',
    severity: 'critical',
    title: `Elezioni Anticipate convocate in ${nation.name}!`,
    body: `Il Capo del Governo scioglie le Camere e fissa il voto tra 90 giorni (${formatSimDate(targetElectionDay)}). Si apre subito la campagna elettorale!`,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...hydrated,
      nations: { ...hydrated.nations, [nation.isoNum]: updatedNation },
      campaign: {
        ...hydrated.campaign!,
        active: true,
        announcedElectionDay: targetElectionDay,
        log: [
          {
            id: `camp_snap_${hydrated.day}`,
            day: hydrated.day,
            dateStr: formatSimDate(hydrated.day),
            actionId: 'milestone' as const,
            headline: `Camere sciolte: elezioni tra 90 giorni`,
            detail: `Voto fissato al ${formatSimDate(targetElectionDay)}. Prepara il programma e lancia la campagna!`,
            pollDelta: 0,
            tone: 'neutral' as const,
          },
          ...hydrated.campaign!.log,
        ].slice(0, 20),
      },
      news,
    },
    ok: true,
    message: `Elezioni anticipate fissate al ${formatSimDate(targetElectionDay)} (tra 90 giorni)!`,
  };
}

// ============================================================================
// MONTHLY CAMPAIGN DRIFT & PROMISE EVALUATION
// ============================================================================

export function settleCampaignMonthly(state: WorldState, day: number): WorldState {
  const hydrated = ensureCareerAndCampaign(state);
  const nation = hydrated.nations[hydrated.playerNationIso];
  const career = hydrated.career!;
  const campaign = hydrated.campaign!;
  if (!nation) return hydrated;

  const daysToElection = Math.max(0, nation.nextElectionDay - day);
  const shouldBeActive = campaign.active || daysToElection <= 180 || career.enabled;

  // Monthly passive party donations
  const rankIdx = CAREER_RANKS.findIndex((r) => r.id === career.rank);
  const monthlyDonationM = round1(0.7 + Math.max(0, rankIdx) * 0.35);

  // Decay momentum gently toward 0
  const nextMomentum = round1(campaign.momentum * 0.82);

  // Organic poll drift driven by manifesto appeal + momentum + macro conditions
  const playerParty =
    nation.parties.find((p) => p.id === career.partyId) ??
    nation.parties.find((p) => p.isPlayerParty);

  let nextParties = nation.parties;
  if (playerParty && shouldBeActive) {
    const synergy = evaluateManifestoSynergy(nation, playerParty, campaign.selectedPlanks);
    const momentumDrift = campaign.momentum * 0.045;
    const ideaDrift = (synergy.weightedAppeal * 0.12) * (synergy.coherencePct / 100);
    const credibilityDrift = (career.credibility - 65) * 0.008;
    const totalDrift = clamp(momentumDrift + ideaDrift + credibilityDrift, -1.2, 1.6);
    if (Math.abs(totalDrift) >= 0.05) {
      nextParties = adjustPartiesAfterPropaganda(
        nation.parties,
        playerParty.id,
        round2(totalDrift),
        0,
        playerParty.inCoalition
      );
    }
  }

  // Evaluate active election promises while in Government
  let approvalDelta = 0;
  let credibilityDelta = 0;
  let nextNews = hydrated.news;
  const newLogEntries: CampaignLogEntry[] = [];

  const updatedPromises: ElectionPromise[] = career.promises.map((prom) => {
    if (prom.status !== 'active') return prom;
    const plank = getPlankMeta(prom.plankId);
    if (hydrated.playerRole === 'government' && plank.checkFulfilled(nation, hydrated.euFederationProgress)) {
      approvalDelta += 3.0;
      credibilityDelta += 6;
      newLogEntries.push({
        id: `prom_ok_${day}_${prom.plankId}`,
        day,
        dateStr: formatSimDate(day),
        actionId: 'promise',
        headline: `Promessa mantenuta: ${prom.title}`,
        detail: `Gli elettori premiano la coerenza del Governo (+3% consenso, +6 Credibilità).`,
        pollDelta: 1.5,
        tone: 'positive',
      });
      nextNews = prependCampaignNews(nextNews, {
        day,
        category: 'politics',
        severity: 'info',
        title: `Promessa elettorale mantenuta: ${prom.title}!`,
        body: `Il Governo centra uno degli impegni chiave del programma elettorale, rafforzando fiducia e consenso popolare.`,
        nationIso: nation.isoNum,
      });
      return { ...prom, status: 'fulfilled' };
    }
    if (day >= prom.deadlineDay) {
      approvalDelta -= 2.5;
      credibilityDelta -= 7;
      newLogEntries.push({
        id: `prom_fail_${day}_${prom.plankId}`,
        day,
        dateStr: formatSimDate(day),
        actionId: 'promise',
        headline: `Promessa non mantenuta: ${prom.title}`,
        detail: `Scaduto il primo anno di mandato senza attuazione (-2.5% consenso, -7 Credibilità).`,
        pollDelta: -1.5,
        tone: 'negative',
      });
      nextNews = prependCampaignNews(nextNews, {
        day,
        category: 'politics',
        severity: 'warning',
        title: `Promessa elettorale mancata: ${prom.title}`,
        body: `L’opposizione attacca l’esecutivo per il mancato rispetto del programma elettorale: cala la credibilità del Governo.`,
        nationIso: nation.isoNum,
      });
      return { ...prom, status: 'broken' };
    }
    return prom;
  });

  // Announce official election campaign opening once when <= 180 days remain
  let announcedElectionDay = campaign.announcedElectionDay;
  if (daysToElection <= 180 && daysToElection > 0 && announcedElectionDay !== nation.nextElectionDay) {
    announcedElectionDay = nation.nextElectionDay;
    nextNews = prependCampaignNews(nextNews, {
      day,
      category: 'politics',
      severity: 'warning',
      title: `CAMPAGNA ELETTORALE APERTA in ${nation.name}!`,
      body: `Mancano ${daysToElection} giorni al voto (${formatSimDate(nation.nextElectionDay)}). Scegli le tue idee di propaganda e scendi in campo nel pannello Politica → Campagna!`,
      nationIso: nation.isoNum,
    });
    newLogEntries.push({
      id: `camp_open_${day}`,
      day,
      dateStr: formatSimDate(day),
      actionId: 'milestone',
      headline: `Campagna Elettorale ufficiale avviata!`,
      detail: `${daysToElection} giorni al voto del ${formatSimDate(nation.nextElectionDay)}.`,
      pollDelta: 0,
      tone: 'neutral',
    });
  }

  let updatedNation: Nation = {
    ...nation,
    parties: nextParties,
  };
  if (approvalDelta !== 0) {
    const groups = updatedNation.socialGroups.map((g) => ({
      ...g,
      approval: round2(clamp(g.approval + approvalDelta, 0, 100)),
    }));
    updatedNation = {
      ...updatedNation,
      socialGroups: groups,
      approvalPct: computeWeightedApprovalLocal(groups),
    };
  }

  const refreshedPlayerParty = updatedNation.parties.find((p) => p.id === career.partyId);
  const proj = projectElectionSeats(updatedNation);
  const dateParts = getSimDateParts(day);
  const snapLabel = `${MONTHS_IT[dateParts.month]} ${dateParts.year}`;

  const nextCareer: PlayerCareerState = {
    ...career,
    campaignFundsM: round1(clamp(career.campaignFundsM + monthlyDonationM, 0, 40)),
    credibility: Math.round(clamp(career.credibility + credibilityDelta, 10, 100)),
    promises: updatedPromises,
  };

  const nextCampaign: ElectionCampaignState = {
    ...campaign,
    active: shouldBeActive,
    momentum: nextMomentum,
    announcedElectionDay,
    pollHistory: [
      ...campaign.pollHistory,
      {
        day,
        label: snapLabel,
        playerSupportPct: refreshedPlayerParty?.supportPct ?? 20,
        coalitionProjectedSeats: proj.playerBlocSeats,
      },
    ].slice(-24),
    log: [...newLogEntries, ...campaign.log].slice(0, 20),
  };

  return {
    ...hydrated,
    nations: {
      ...hydrated.nations,
      [updatedNation.isoNum]: updatedNation,
    },
    career: nextCareer,
    campaign: nextCampaign,
    news: nextNews,
  };
}

// ============================================================================
// POST-ELECTION CAREER & PROMISE HANDLER (CALLED BY runElection)
// ============================================================================

export function applyElectionToCareerAndCampaign(
  state: WorldState,
  prevNation: Nation,
  nextNation: Nation,
  prevRole: PlayerRole,
  nextRole: PlayerRole,
  wasSnapElection: boolean
): { nation: Nation; career: PlayerCareerState; campaign: ElectionCampaignState; report: ElectionResultReport } {
  const hydrated = ensureCareerAndCampaign(state);
  const career = hydrated.career!;
  const campaign = hydrated.campaign!;

  const playerWon = nextRole === 'government';
  const majorityNeeded = Math.floor(nextNation.totalSeats / 2) + 1;

  // If the player won in Career Mode (or returned to Government), promote their custom politician to Head of Government!
  let patchedNation = nextNation;
  if (playerWon && patchedNation.politicians && patchedNation.politicians.length > 0) {
    const careerPol = patchedNation.politicians.find((p) => p.id === career.politicianId);
    if (careerPol) {
      const updatedRoster = patchedNation.politicians.map((p) => {
        if (p.id === careerPol.id) {
          return {
            ...p,
            ministryId: 'head_of_government' as const,
            roleTitle: buildMinistryRoleTitle('head_of_government', patchedNation.leaderTitle),
            loyalty: 100,
          };
        }
        if (p.ministryId === 'head_of_government') {
          return {
            ...p,
            ministryId: null,
            roleTitle: 'Ex Capo del Governo (Riserva)',
          };
        }
        return p;
      });
      patchedNation = { ...patchedNation, politicians: updatedRoster };
    }
  }

  const newLeader = getHeadOfGovernment(patchedNation);
  const partyOutcomes: ElectionPartyOutcome[] = patchedNation.parties
    .map((p) => {
      const prev = prevNation.parties.find((op) => op.id === p.id);
      return {
        partyId: p.id,
        partyName: p.name,
        shortName: p.shortName,
        color: p.color,
        prevSupportPct: prev?.supportPct ?? p.supportPct,
        supportPct: p.supportPct,
        prevSeats: prev?.seats ?? p.seats,
        seats: p.seats,
        inCoalition: p.inCoalition,
        isPlayerParty: p.isPlayerParty,
      };
    })
    .sort((a, b) => b.seats - a.seats);

  const coalitionSeats = partyOutcomes
    .filter((p) => p.inCoalition)
    .reduce((acc, p) => acc + p.seats, 0);
  const winningCoalitionNames = partyOutcomes
    .filter((p) => p.inCoalition)
    .map((p) => `${p.shortName} (${p.seats})`)
    .join(' + ');

  const xpEarned = playerWon ? (prevRole === 'opposition' ? 180 : 120) : 65;
  const nextXp = career.careerXp + xpEarned;
  const nextWins = career.electionsWon + (playerWon ? 1 : 0);
  const nextRank = resolveCareerRank(nextXp, nextRole, nextWins);

  const newPromises: ElectionPromise[] = playerWon
    ? campaign.selectedPlanks.map((plankId) => {
        const meta = getPlankMeta(plankId);
        return {
          plankId,
          title: meta.title,
          targetSummary: meta.promiseTargetSummary,
          madeOnDay: state.day,
          deadlineDay: state.day + 365,
          status: 'active' as const,
        };
      })
    : [];

  const nextCareer: PlayerCareerState = {
    ...career,
    rank: nextRank,
    careerXp: nextXp,
    electionsWon: nextWins,
    electionsContested: career.electionsContested + 1,
    promises: newPromises,
    campaignFundsM: round1(Math.max(career.campaignFundsM, 3.5)),
  };

  const turnoutPct = round1(
    clamp(61 + campaign.turnoutBoost + (campaign.momentum > 0 ? campaign.momentum * 0.2 : 0), 48, 86)
  );

  const report: ElectionResultReport = {
    day: state.day,
    dateStr: formatSimDate(state.day),
    nationIso: patchedNation.isoNum,
    nationName: patchedNation.name,
    totalSeats: patchedNation.totalSeats,
    majorityNeeded,
    turnoutPct,
    prevRole,
    nextRole,
    playerWon,
    wasSnapElection,
    coalitionSeats,
    winningCoalitionNames,
    newLeaderName: newLeader ? `${newLeader.firstName} ${newLeader.lastName}` : patchedNation.leaderTitle,
    newLeaderId: newLeader?.id,
    careerXpEarned: xpEarned,
    partyOutcomes,
    activatedPromises: newPromises.map((p) => p.title),
  };

  const playerOutcome = partyOutcomes.find((p) => p.isPlayerParty);
  const nextCampaign: ElectionCampaignState = {
    ...campaign,
    active: !playerWon, // Stay campaign-ready if in opposition; cool down after winning until next window
    momentum: playerWon ? 4 : -2,
    turnoutBoost: 0,
    announcedElectionDay: undefined,
    log: [
      {
        id: `camp_elec_${state.day}`,
        day: state.day,
        dateStr: formatSimDate(state.day),
        actionId: 'election' as const,
        headline: playerWon
          ? `VITTORIA ELETTORALE: ${playerOutcome?.shortName ?? 'Coalizione'} al Governo!`
          : `Risultato Elezioni: ${winningCoalitionNames} ottiene la maggioranza`,
        detail: playerWon
          ? `Affluenza ${turnoutPct}% • Maggioranza di ${coalitionSeats}/${patchedNation.totalSeats} seggi (+${xpEarned} XP Carriera).`
          : `Affluenza ${turnoutPct}% • Il tuo partito conquista ${playerOutcome?.seats ?? 0} seggi (${playerOutcome?.supportPct.toFixed(1) ?? '0'}%).`,
        pollDelta: round1((playerOutcome?.supportPct ?? 0) - (playerOutcome?.prevSupportPct ?? 0)),
        tone: (playerWon ? 'positive' : 'negative') as CampaignLogEntry['tone'],
      },
      ...campaign.log,
    ].slice(0, 20),
  };

  return {
    nation: patchedNation,
    career: nextCareer,
    campaign: nextCampaign,
    report,
  };
}
