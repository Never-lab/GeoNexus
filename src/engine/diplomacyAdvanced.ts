import {
  MINISTRY_META,
  ensureNationPoliticians,
  getCabinetMap,
  getHeadOfGovernment,
} from '../data/politicians';
import { computeCabinetModifiers } from './cabinet';
import { formatBillions, formatSimDate } from './constants';
import { applyEuFederationMilestone, computeWeightedApproval, prependNews } from './politics';
import { RESEARCH_NODES } from './systems';
import {
  DiplomacyAdvancedState,
  DiplomaticProposal,
  DiplomaticTreaty,
  DossierTier,
  ExchangeOutcome,
  MinistryId,
  Nation,
  OfficialExchangeRecord,
  Politician,
  ResearchNodeId,
  SocialGroupId,
  SummitTrack,
  TreatyType,
  WorldState,
} from './types';

// ============================================================================
// CATALOGS & METADATA (ITALIAN HOI4 WAR-ROOM TONE)
// ============================================================================

export interface TreatyMeta {
  type: TreatyType;
  label: string;
  shortLabel: string;
  description: string;
  politicalCost: number;
  treasuryCostB: number;
  durationDays: number;
  minRelation: number;
  allowsSanctions: boolean;
  relevantMinistry: MinistryId;
  monthlyBonusSummary: string;
  requirementsSummary: string;
}

export const TREATY_ORDER: TreatyType[] = [
  'preferential_trade',
  'energy_corridor',
  'defense_pact',
  'tech_exchange',
  'intel_sharing',
  'non_aggression',
];

export const TREATY_CATALOG: Record<TreatyType, TreatyMeta> = {
  preferential_trade: {
    type: 'preferential_trade',
    label: 'Accordo Commerciale Preferenziale',
    shortLabel: 'Commercio Pref.',
    description:
      'Abbatte i dazi bilaterali, integra le filiere manifatturiere e consolida le esportazioni strategiche tra i due Governi.',
    politicalCost: 10,
    treasuryCostB: 0,
    durationDays: 720,
    minRelation: 15,
    allowsSanctions: false,
    relevantMinistry: 'economy',
    monthlyBonusSummary: '+4% Export bilaterale • +0.08% PIL/anno • -5 bps Spread',
    requirementsSummary: 'Relazioni ≥ +15, nessuna guerra o sanzioni attive',
  },
  energy_corridor: {
    type: 'energy_corridor',
    label: 'Corridoio Energetico',
    shortLabel: 'Corridoio Energia',
    description:
      'Attiva interconnessioni elettriche dedicate e contratti di fornitura a lungo termine per proteggere la rete dai picchi stagionali.',
    politicalCost: 12,
    treasuryCostB: 2.0,
    durationDays: 720,
    minRelation: 20,
    allowsSanctions: false,
    relevantMinistry: 'energy',
    monthlyBonusSummary: '+Capacità elettrica interconnessa • Rete più resiliente • -4 bps Spread',
    requirementsSummary: 'Relazioni ≥ +20, cassa disponibile (-$2.0B), nessuna guerra o sanzioni',
  },
  defense_pact: {
    type: 'defense_pact',
    label: 'Patto di Difesa & Co-produzione',
    shortLabel: 'Patto Difesa',
    description:
      'Coordina gli stati maggiori, avvia programmi congiunti nell’industria aerospaziale e militare e rafforza la deterrenza comune.',
    politicalCost: 16,
    treasuryCostB: 1.5,
    durationDays: 1080,
    minRelation: 45,
    allowsSanctions: false,
    relevantMinistry: 'defense',
    monthlyBonusSummary: '+2.5 Forza Militare • +1.2 Stabilità • -5 bps Spread',
    requirementsSummary: 'Relazioni ≥ +45, blocchi compatibili, cassa (-$1.5B), nessuna guerra o sanzioni',
  },
  tech_exchange: {
    type: 'tech_exchange',
    label: 'Scambio Tecnologico & Chip',
    shortLabel: 'Scambio Tech',
    description:
      'Consorzio bilaterale su semiconduttori, accumulo energetico di rete e laboratori industriali ad alta intensità tecnologica.',
    politicalCost: 14,
    treasuryCostB: 1.0,
    durationDays: 720,
    minRelation: 30,
    allowsSanctions: false,
    relevantMinistry: 'economy',
    monthlyBonusSummary: '+2.2 pt/mese Ricerca • +0.06% PIL/anno • +1.5% Export Tech',
    requirementsSummary: 'Relazioni ≥ +30, cassa (-$1.0B), nessuna guerra o sanzioni',
  },
  intel_sharing: {
    type: 'intel_sharing',
    label: 'Condivisione Intelligence',
    shortLabel: 'Intesa Intel',
    description:
      'Protocollo classificato di scambio dossier, allerta precoce anti-sabotaggio e difesa cibernetica congiunta tra i servizi.',
    politicalCost: 14,
    treasuryCostB: 0,
    durationDays: 720,
    minRelation: 50,
    allowsSanctions: false,
    relevantMinistry: 'intelligence',
    monthlyBonusSummary: '+6 Difesa Controspionaggio • +2 PI/mese Agenzia • +0.8 Stabilità',
    requirementsSummary: 'Relazioni ≥ +50, alta fiducia bilaterale, nessuna guerra o sanzioni',
  },
  non_aggression: {
    type: 'non_aggression',
    label: 'Patto di Non Aggressione',
    shortLabel: 'Non Aggressione',
    description:
      'Impegno diplomatico solenne alla de-escalation strategica e alla risoluzione pacifica delle crisi: rassicura mercati e frontiere.',
    politicalCost: 8,
    treasuryCostB: 0,
    durationDays: 540,
    minRelation: -25,
    allowsSanctions: true,
    relevantMinistry: 'foreign',
    monthlyBonusSummary: '-8 bps Spread sovrano • +1.5 Stabilità • Distensione progressiva',
    requirementsSummary: 'Relazioni ≥ -25, nessuna guerra attiva (negoziabile anche con rivali)',
  },
};

export interface SummitTrackMeta {
  track: SummitTrack;
  ministryId: MinistryId;
  label: string;
  shortLabel: string;
  description: string;
  politicalCost: number;
  treasuryCostB: number;
  cooldownDays: number;
  effectsPreview: string;
}

export const SUMMIT_TRACK_ORDER: SummitTrack[] = [
  'heads_of_government',
  'foreign',
  'economy',
  'energy',
  'defense',
  'intelligence',
];

export const SUMMIT_TRACKS: Record<SummitTrack, SummitTrackMeta> = {
  heads_of_government: {
    track: 'heads_of_government',
    ministryId: 'head_of_government',
    label: 'Vertice Capi di Governo',
    shortLabel: 'Capi di Governo',
    description:
      'Incontro bilaterale ai massimi livelli tra i Capi di Governo: consolida la linea politica, migliora le relazioni e accelera l’integrazione europea (se entrambi UE).',
    politicalCost: 10,
    treasuryCostB: 0.5,
    cooldownDays: 60,
    effectsPreview: 'Relazioni +8/+24 • Stabilità +1.5 • Unità UE +4/+6% (se UE) • Consenso',
  },
  foreign: {
    track: 'foreign',
    ministryId: 'foreign',
    label: 'Consultazioni Affari Esteri',
    shortLabel: 'Esteri',
    description:
      'Colloqui diretti tra i Ministri degli Esteri per sbloccare crisi diplomatiche, costruire fiducia e preparare nuovi trattati bilaterali.',
    politicalCost: 6,
    treasuryCostB: 0,
    cooldownDays: 45,
    effectsPreview: 'Relazioni +10/+26 • Stabilità +1 • +5 CP in caso di Svolta Strategica',
  },
  economy: {
    track: 'economy',
    ministryId: 'economy',
    label: 'Tavolo Economico & Industriale',
    shortLabel: 'Economia',
    description:
      'Vertice tra i dicasteri dell’Economia su commesse industriali, scambi commerciali e attrazione di investimenti produttivi.',
    politicalCost: 7,
    treasuryCostB: 0,
    cooldownDays: 50,
    effectsPreview: 'Dividendo export +$1B–$5.5B • +0.18% PIL • +2.5 pt Linea Chip • Relazioni +6/+16',
  },
  energy: {
    track: 'energy',
    ministryId: 'energy',
    label: 'Cabina di Regia Energia & Reti',
    shortLabel: 'Energia',
    description:
      'Scambio tecnico-ministeriale su interconnessioni elettriche, approvvigionamento gas, accumulo di rete e contenimento bollette.',
    politicalCost: 7,
    treasuryCostB: 0.5,
    cooldownDays: 50,
    effectsPreview: 'Prezzo elettrico -3/-8 pt • +1.4 Infrastrutture • +4.5 pt Accumulo Rete • Partner Energia',
  },
  defense: {
    track: 'defense',
    ministryId: 'defense',
    label: 'Consiglio Difesa & Stati Maggiori',
    shortLabel: 'Difesa',
    description:
      'Riunione congiunta dei Ministri della Difesa su esercitazioni alleate, interoperabilità terra-aria-mare e medicina da campo.',
    politicalCost: 8,
    treasuryCostB: 0.5,
    cooldownDays: 55,
    effectsPreview: '+1.5/+3.6 Forza Militare • Prontezza Forze • +3 pt Medicina da Campo • Stabilità',
  },
  intelligence: {
    track: 'intelligence',
    ministryId: 'intelligence',
    label: 'Scambio Intelligence & Cyber-Difesa',
    shortLabel: 'Intelligence',
    description:
      'Tavolo riservato tra i vertici dei servizi per condivisione di dossier, mitigazione cyber-sabotaggi e rafforzamento del controspionaggio.',
    politicalCost: 8,
    treasuryCostB: 0,
    cooldownDays: 55,
    effectsPreview: '+6/+15 Punti Intelligence • Aggiornamento Dossier • Mitigazione Cyber • Stabilità',
  },
};

// ============================================================================
// PUBLIC RESULT & EVALUATION INTERFACES
// ============================================================================

export interface TreatyAcceptanceReason {
  label: string;
  delta: number;
}

export interface TreatyAcceptanceEvaluation {
  treatyType: TreatyType;
  targetIso: string;
  probabilityPct: number;
  canPropose: boolean;
  blocker?: string;
  reasons: TreatyAcceptanceReason[];
  hostOfficial: Politician | null;
  guestOfficial: Politician | null;
  politicalCost: number;
  treasuryCostB: number;
}

export interface TreatyActionResult {
  state: WorldState;
  ok: boolean;
  accepted?: boolean;
  treaty?: DiplomaticTreaty;
  message: string;
}

export interface SummitActionResult {
  state: WorldState;
  ok: boolean;
  exchange?: OfficialExchangeRecord;
  message: string;
}

export interface ProposalActionResult {
  state: WorldState;
  ok: boolean;
  message: string;
}

export interface TreatyModifiers {
  activeTreatyCount: number;
  tradeBonus: number;
  energyBonusGW: number;
  researchBonus: number;
  militaryBonus: number;
  intelDefenseBonus: number;
  spreadReductionBps: number;
  gdpGrowthBonus: number;
  stabilityBonus: number;
}

export const ZERO_TREATY_MODIFIERS: TreatyModifiers = {
  activeTreatyCount: 0,
  tradeBonus: 0,
  energyBonusGW: 0,
  researchBonus: 0,
  militaryBonus: 0,
  intelDefenseBonus: 0,
  spreadReductionBps: 0,
  gdpGrowthBonus: 0,
  stabilityBonus: 0,
};

// ============================================================================
// PURE DETERMINISTIC HELPERS
// ============================================================================

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round1(v: number): number {
  return Math.round(v * 10) / 10;
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

function hashDeterministic(seed: string): number {
  let h = 2166136261;
  for (let i = 0; i < seed.length; i++) {
    h ^= seed.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

function deterministicRoll(seed: string): number {
  const h = hashDeterministic(seed);
  return Math.round(((h % 10000) / 100) * 100) / 100;
}

function fullName(p: Politician): string {
  return `${p.firstName} ${p.lastName}`;
}

function addUnique(list: string[], item: string): string[] {
  return list.includes(item) ? list : [...list, item];
}

function resolveDossierTier(intelLevel: number): DossierTier {
  if (intelLevel >= 80) return 'compromat';
  if (intelLevel >= 50) return 'detailed';
  if (intelLevel >= 25) return 'basic';
  return 'none';
}

function shiftGroups(
  nation: Nation,
  deltas: Partial<Record<SocialGroupId, number>>
): Nation {
  if (!nation.socialGroups.length) return nation;
  const updatedGroups = nation.socialGroups.map((g) => {
    const d = deltas[g.id] ?? 0;
    return { ...g, approval: round2(clamp(g.approval + d, 0, 100)) };
  });
  return {
    ...nation,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };
}

function withRelationDelta(nation: Nation, otherIso: string, delta: number): Nation {
  const prev = nation.relations[otherIso] ?? 0;
  return {
    ...nation,
    relations: {
      ...nation.relations,
      [otherIso]: Math.round(clamp(prev + delta, -100, 100)),
    },
  };
}

function addResearchPoints(
  nation: Nation,
  nodeId: ResearchNodeId,
  points: number
): { nation: Nation; completedNow: boolean } {
  const node = RESEARCH_NODES.find((n) => n.id === nodeId);
  if (!node) return { nation, completedNow: false };
  const completed = [...(nation.researchCompleted ?? [])];
  if (completed.includes(nodeId)) {
    return { nation, completedNow: false };
  }
  const progress = { ...(nation.researchProgress ?? {}) };
  const nextVal = round1((progress[nodeId] ?? 0) + points);
  if (nextVal >= node.threshold) {
    progress[nodeId] = node.threshold;
    completed.push(nodeId);
    return {
      nation: { ...nation, researchProgress: progress, researchCompleted: completed },
      completedNow: true,
    };
  }
  progress[nodeId] = nextVal;
  return {
    nation: { ...nation, researchProgress: progress, researchCompleted: completed },
    completedNow: false,
  };
}

function computeIdeologyCentroid(nation: Nation): { econ: number; social: number; green: number } {
  let seatsSum = 0;
  let econ = 0;
  let social = 0;
  let green = 0;
  for (let i = 0; i < nation.parties.length; i++) {
    const pt = nation.parties[i];
    if (!pt.inCoalition) continue;
    const w = Math.max(1, pt.seats);
    seatsSum += w;
    econ += pt.econAxis * w;
    social += pt.socialAxis * w;
    green += pt.greenAxis * w;
  }
  if (seatsSum > 0) {
    return { econ: econ / seatsSum, social: social / seatsSum, green: green / seatsSum };
  }
  const leader = getHeadOfGovernment(nation);
  if (leader) {
    return { econ: leader.econAxis, social: leader.socialAxis, green: leader.greenAxis };
  }
  return { econ: 0, social: 0, green: 0 };
}

function ideologyDistance(a: Nation, b: Nation): number {
  const ca = computeIdeologyCentroid(a);
  const cb = computeIdeologyCentroid(b);
  const de = ca.econ - cb.econ;
  const ds = ca.social - cb.social;
  const dg = ca.green - cb.green;
  return Math.sqrt(de * de + ds * ds + dg * dg);
}

function involvesPair(treaty: DiplomaticTreaty, isoA: string, isoB: string): boolean {
  return (
    (treaty.signatoryA === isoA && treaty.signatoryB === isoB) ||
    (treaty.signatoryA === isoB && treaty.signatoryB === isoA)
  );
}

function otherSignatory(treaty: DiplomaticTreaty, nationIso: string): string | null {
  if (treaty.signatoryA === nationIso) return treaty.signatoryB;
  if (treaty.signatoryB === nationIso) return treaty.signatoryA;
  return null;
}

function computeCorridorGW(
  nation: Nation,
  partner: Nation | undefined,
  level: 1 | 2 | 3
): number {
  const levelScale = 0.85 + level * 0.15; // L1=1.0, L2=1.15, L3=1.30
  const demandShare = clamp(nation.energyDemandGW * 0.035, 0.25, 16);
  const partnerCap = partner ? Math.max(0.25, partner.energySupplyGW * 0.08) : 16;
  return round2(Math.min(demandShare, partnerCap) * levelScale);
}

function pushDiplomacyNews(
  news: WorldState['news'],
  day: number,
  category: 'diplomacy' | 'economy' | 'energy' | 'intelligence' | 'war',
  severity: 'info' | 'warning' | 'critical',
  title: string,
  body: string,
  nationIso?: string
): WorldState['news'] {
  const h = hashDeterministic(`${day}:dip4:${title}:${news.length}`);
  return prependNews(news, {
    id: `news_dip4_${day}_${h}`,
    day,
    category,
    severity,
    title,
    body,
    nationIso,
  });
}

// ============================================================================
// PUBLIC SELECTORS & OFFICIAL RESOLUTION HELPERS
// ============================================================================

export function getTrackMinistryId(track: SummitTrack): MinistryId {
  return SUMMIT_TRACKS[track].ministryId;
}

export function getSummitOfficial(
  nation: Nation,
  track: SummitTrack,
  allowFallback = true
): Politician | null {
  const ministryId = getTrackMinistryId(track);
  if (ministryId === 'head_of_government') {
    const head = getHeadOfGovernment(nation);
    if (head) return head;
    return allowFallback ? ensureNationPoliticians(nation)[0] ?? null : null;
  }
  const cab = getCabinetMap(nation);
  const minister = cab[ministryId];
  if (minister) return minister;
  if (!allowFallback) return null;
  return cab.head_of_government ?? ensureNationPoliticians(nation)[0] ?? null;
}

export function getSummitCooldownKey(targetIso: string, track: SummitTrack): string {
  return `${track}:${targetIso}`;
}

export function getSummitCooldownRemaining(
  state: WorldState,
  targetIso: string,
  track: SummitTrack
): number {
  const readyDay = state.diplomacy?.summitCooldowns?.[getSummitCooldownKey(targetIso, track)] ?? 0;
  return Math.max(0, readyDay - state.day);
}

export function getNationActiveTreaties(state: WorldState, nationIso: string): DiplomaticTreaty[] {
  const list = state.diplomacy?.treaties;
  if (!list || list.length === 0) return [];
  return list.filter(
    (t) => t.active && (t.signatoryA === nationIso || t.signatoryB === nationIso)
  );
}

export function getTreatiesBetween(
  state: WorldState,
  isoA: string,
  isoB: string
): DiplomaticTreaty[] {
  const list = state.diplomacy?.treaties;
  if (!list || list.length === 0) return [];
  return list.filter((t) => t.active && involvesPair(t, isoA, isoB));
}

export function getIncomingProposals(
  state: WorldState,
  nationIso: string
): DiplomaticProposal[] {
  const list = state.diplomacy?.proposals;
  if (!list || list.length === 0) return [];
  return list.filter((p) => p.toIso === nationIso && p.expiresDay > state.day);
}

// ============================================================================
// BASELINE 2026 TREATIES & IDEMPOTENT HYDRATION
// ============================================================================

interface BaselineTreatySeed {
  id: string;
  type: TreatyType;
  signatoryA: string;
  signatoryB: string;
  title: string;
  level: 1 | 2 | 3;
  durationDays?: number;
}

const BASELINE_2026_TREATIES: BaselineTreatySeed[] = [
  {
    id: 'treaty_base_it_fr_quirinale',
    type: 'preferential_trade',
    signatoryA: '380',
    signatoryB: '250',
    title: 'Trattato del Quirinale — Cooperazione Industriale e Commerciale',
    level: 2,
    durationDays: 1080,
  },
  {
    id: 'treaty_base_it_de_piano',
    type: 'tech_exchange',
    signatoryA: '380',
    signatoryB: '276',
    title: 'Piano d’Azione Industriale & Tecnologico Roma–Berlino',
    level: 2,
    durationDays: 900,
  },
  {
    id: 'treaty_base_it_us_difesa',
    type: 'defense_pact',
    signatoryA: '380',
    signatoryB: '840',
    title: 'Intesa Difesa & Aerospazio Italia–Stati Uniti',
    level: 1,
    durationDays: 1080,
  },
  {
    id: 'treaty_base_us_uk_defense',
    type: 'defense_pact',
    signatoryA: '840',
    signatoryB: '826',
    title: 'Patto Difesa Atlantica & AUKUS',
    level: 3,
    durationDays: 1440,
  },
  {
    id: 'treaty_base_us_uk_intel',
    type: 'intel_sharing',
    signatoryA: '840',
    signatoryB: '826',
    title: 'Alleanza Five Eyes — Condivisione Intelligence',
    level: 3,
    durationDays: 1440,
  },
  {
    id: 'treaty_base_cn_ru_energy',
    type: 'energy_corridor',
    signatoryA: '156',
    signatoryB: '643',
    title: 'Corridoio Energetico Forza della Siberia',
    level: 2,
    durationDays: 1080,
  },
  {
    id: 'treaty_base_fr_de_aquisgrana',
    type: 'defense_pact',
    signatoryA: '250',
    signatoryB: '276',
    title: 'Trattato di Aquisgrana — Difesa e Industria Comune',
    level: 2,
    durationDays: 1080,
  },
  {
    id: 'treaty_base_no_de_energy',
    type: 'energy_corridor',
    signatoryA: '578',
    signatoryB: '276',
    title: 'Corridoio Energetico Mare del Nord',
    level: 2,
    durationDays: 900,
  },
  {
    id: 'treaty_base_us_jp_tech',
    type: 'tech_exchange',
    signatoryA: '840',
    signatoryB: '392',
    title: 'Consorzio Semiconduttori & Difesa Pacifico',
    level: 2,
    durationDays: 900,
  },
  {
    id: 'treaty_base_us_ca_trade',
    type: 'preferential_trade',
    signatoryA: '840',
    signatoryB: '124',
    title: 'Accordo Commerciale Nordamericano USMCA',
    level: 2,
    durationDays: 1080,
  },
  {
    id: 'treaty_base_in_fr_defense',
    type: 'defense_pact',
    signatoryA: '356',
    signatoryB: '250',
    title: 'Partenariato Strategico Indo-Pacifico',
    level: 1,
    durationDays: 900,
  },
  {
    id: 'treaty_base_de_pl_trade',
    type: 'preferential_trade',
    signatoryA: '276',
    signatoryB: '616',
    title: 'Corridoio Manifatturiero Europa Centrale',
    level: 1,
    durationDays: 900,
  },
];

function buildOpeningProposal(
  state: WorldState,
  seededTreaties: DiplomaticTreaty[]
): DiplomaticProposal | null {
  const playerIso = state.playerNationIso;
  const player = state.nations[playerIso];
  if (!player) return null;

  // Pick a realistic friendly major partner not at war or sanctioned
  const preferredOrder =
    playerIso === '380'
      ? ['578', '724', '250', '276', '826', '840']
      : Object.values(state.nations)
          .filter(
            (n) =>
              n.isoNum !== playerIso &&
              n.isMajor &&
              !player.atWarWith.includes(n.isoNum) &&
              !player.sanctionsAgainst.includes(n.isoNum) &&
              !player.sanctionedBy.includes(n.isoNum)
          )
          .sort((a, b) => (player.relations[b.isoNum] ?? 0) - (player.relations[a.isoNum] ?? 0))
          .map((n) => n.isoNum);

  const partnerIso = preferredOrder.find((iso) => {
    const n = state.nations[iso];
    if (!n || iso === playerIso) return false;
    if (player.atWarWith.includes(iso)) return false;
    if (player.sanctionsAgainst.includes(iso) || player.sanctionedBy.includes(iso)) return false;
    return (player.relations[iso] ?? 0) >= 20;
  });

  if (!partnerIso) return null;
  const partner = state.nations[partnerIso];
  const hasEnergyCorridor = seededTreaties.some(
    (t) => t.active && t.type === 'energy_corridor' && involvesPair(t, playerIso, partnerIso)
  );
  const treatyType: TreatyType = !hasEnergyCorridor ? 'energy_corridor' : 'preferential_trade';
  const meta = TREATY_CATALOG[treatyType];
  const track: SummitTrack = treatyType === 'energy_corridor' ? 'energy' : 'economy';
  const official = getSummitOfficial(partner, track, true);
  const officialName = official ? fullName(official) : `Delegazione ${partner.capital}`;
  const officialRole = official?.roleTitle ?? MINISTRY_META[getTrackMinistryId(track)].label;

  return {
    id: `prop_init_${partnerIso}_${playerIso}_${state.day}`,
    fromIso: partnerIso,
    toIso: playerIso,
    createdDay: state.day,
    expiresDay: state.day + 90,
    kind: 'treaty',
    treatyType,
    title: `${meta.label} con ${partner.name}`,
    message: `${officialName} (${partner.capital}) trasmette una proposta formale per siglare un ${meta.label} con ${player.name}, rafforzando la sicurezza strategica bilaterale.`,
    effectsPreview: `${meta.monthlyBonusSummary} • +8 Relazioni • Costo ridotto (4 CP)`,
    proposerOfficialName: officialName,
    proposerOfficialRole: officialRole,
  };
}

export function ensureWorldDiplomacy(state: WorldState): WorldState {
  const existing = state.diplomacy;
  if (
    existing &&
    Array.isArray(existing.treaties) &&
    Array.isArray(existing.exchanges) &&
    Array.isArray(existing.proposals) &&
    existing.summitCooldowns &&
    typeof existing.summitCooldowns === 'object'
  ) {
    return state;
  }

  const day = state.day ?? 0;
  const nations = state.nations ?? {};
  const treaties: DiplomaticTreaty[] = [];

  for (let i = 0; i < BASELINE_2026_TREATIES.length; i++) {
    const seed = BASELINE_2026_TREATIES[i];
    const nationA = nations[seed.signatoryA];
    const nationB = nations[seed.signatoryB];
    if (!nationA || !nationB) continue;
    if (
      nationA.atWarWith.includes(seed.signatoryB) ||
      nationB.atWarWith.includes(seed.signatoryA)
    ) {
      continue;
    }
    const meta = TREATY_CATALOG[seed.type];
    treaties.push({
      id: seed.id,
      type: seed.type,
      title: seed.title,
      signatoryA: seed.signatoryA,
      signatoryB: seed.signatoryB,
      signedDay: day,
      expiresDay: day + (seed.durationDays ?? meta.durationDays),
      active: true,
      level: seed.level,
      monthlyBonusSummary: meta.monthlyBonusSummary,
    });
  }

  const openingProposal = buildOpeningProposal(state, treaties);
  const diplomacy: DiplomacyAdvancedState = {
    treaties,
    exchanges: [],
    proposals: openingProposal ? [openingProposal] : [],
    summitCooldowns: {},
  };

  return {
    ...state,
    diplomacy,
  };
}

// ============================================================================
// FAST PURE TREATY MODIFIER COMPUTATION (USED IN DAILY & MONTHLY ENGINE)
// ============================================================================

export function computeTreatyModifiers(state: WorldState, nationIso: string): TreatyModifiers {
  const treaties = state.diplomacy?.treaties;
  if (!treaties || treaties.length === 0) return ZERO_TREATY_MODIFIERS;
  const nation = state.nations[nationIso];
  if (!nation) return ZERO_TREATY_MODIFIERS;

  let activeTreatyCount = 0;
  let tradeBonus = 0;
  let energyBonusGW = 0;
  let researchBonus = 0;
  let militaryBonus = 0;
  let intelDefenseBonus = 0;
  let spreadReductionBps = 0;
  let gdpGrowthBonus = 0;
  let stabilityBonus = 0;

  for (let i = 0; i < treaties.length; i++) {
    const t = treaties[i];
    if (!t.active) continue;
    const partnerIso = otherSignatory(t, nationIso);
    if (!partnerIso) continue;
    if (nation.atWarWith.includes(partnerIso)) continue;

    activeTreatyCount += 1;
    const levelScale = 0.8 + t.level * 0.2; // L1=1.0, L2=1.2, L3=1.4

    switch (t.type) {
      case 'preferential_trade':
        tradeBonus += 0.04 * levelScale;
        gdpGrowthBonus += 0.08 * levelScale;
        spreadReductionBps += 5 * levelScale;
        break;
      case 'energy_corridor': {
        const partner = state.nations[partnerIso];
        energyBonusGW += computeCorridorGW(nation, partner, t.level);
        spreadReductionBps += 4 * levelScale;
        break;
      }
      case 'defense_pact':
        militaryBonus += 2.5 * levelScale;
        stabilityBonus += 1.2 * levelScale;
        spreadReductionBps += 5 * levelScale;
        break;
      case 'tech_exchange':
        researchBonus += 2.2 * levelScale;
        gdpGrowthBonus += 0.06 * levelScale;
        tradeBonus += 0.015 * levelScale;
        break;
      case 'intel_sharing':
        intelDefenseBonus += 6 * levelScale;
        stabilityBonus += 0.8 * levelScale;
        break;
      case 'non_aggression':
        spreadReductionBps += 8 * levelScale;
        stabilityBonus += 1.5 * levelScale;
        break;
    }
  }

  if (activeTreatyCount === 0) return ZERO_TREATY_MODIFIERS;

  const maxCorridorGW = Math.max(1, nation.energyDemandGW * 0.25);
  return {
    activeTreatyCount,
    tradeBonus: round2(clamp(tradeBonus, 0, 0.25)),
    energyBonusGW: round2(clamp(energyBonusGW, 0, maxCorridorGW)),
    researchBonus: round2(clamp(researchBonus, 0, 10)),
    militaryBonus: round2(clamp(militaryBonus, 0, 10)),
    intelDefenseBonus: round2(clamp(intelDefenseBonus, 0, 18)),
    spreadReductionBps: round1(clamp(spreadReductionBps, 0, 36)),
    gdpGrowthBonus: round2(clamp(gdpGrowthBonus, 0, 0.55)),
    stabilityBonus: round2(clamp(stabilityBonus, 0, 6)),
  };
}

// ============================================================================
// TREATY ACCEPTANCE EVALUATION
// ============================================================================

function treatyTrackForMinistry(ministry: MinistryId): SummitTrack {
  if (ministry === 'head_of_government') return 'heads_of_government';
  if (
    ministry === 'foreign' ||
    ministry === 'economy' ||
    ministry === 'energy' ||
    ministry === 'defense' ||
    ministry === 'intelligence'
  ) {
    return ministry;
  }
  return 'foreign';
}

function ministerTraitBonus(official: Politician, treatyType: TreatyType): number {
  let bonus = 0;
  if (official.traits.includes('diplomatic_envoy')) bonus += 5;
  if (official.traits.includes('charismatic_orator')) bonus += 3;
  if (
    treatyType === 'preferential_trade' &&
    (official.traits.includes('pragmatic_industrialist') || official.traits.includes('fiscal_hawk'))
  ) {
    bonus += 4;
  }
  if (
    treatyType === 'energy_corridor' &&
    (official.traits.includes('energy_technocrat') || official.traits.includes('green_visionary'))
  ) {
    bonus += 5;
  }
  if (treatyType === 'defense_pact' && official.traits.includes('defense_architect')) {
    bonus += 5;
  }
  if (treatyType === 'intel_sharing' && official.traits.includes('spymaster')) {
    bonus += 5;
  }
  if (treatyType === 'tech_exchange' && official.traits.includes('pragmatic_industrialist')) {
    bonus += 4;
  }
  return bonus;
}

export function evaluateTreatyAcceptance(
  state: WorldState,
  targetIso: string,
  treatyType: TreatyType
): TreatyAcceptanceEvaluation {
  const meta = TREATY_CATALOG[treatyType];
  const playerIso = state.playerNationIso;
  const player = state.nations[playerIso];
  const target = state.nations[targetIso];

  if (!player || !target || targetIso === playerIso) {
    return {
      treatyType,
      targetIso,
      probabilityPct: 0,
      canPropose: false,
      blocker: 'Nazione di destinazione non valida.',
      reasons: [],
      hostOfficial: null,
      guestOfficial: null,
      politicalCost: meta.politicalCost,
      treasuryCostB: meta.treasuryCostB,
    };
  }

  const track = treatyTrackForMinistry(meta.relevantMinistry);
  const hostOfficial = getSummitOfficial(player, track, true);
  const guestOfficial = getSummitOfficial(target, track, true);

  const rel = Math.round(player.relations[targetIso] ?? 0);
  const atWar = player.atWarWith.includes(targetIso) || target.atWarWith.includes(playerIso);
  const hasSanctions =
    player.sanctionsAgainst.includes(targetIso) || player.sanctionedBy.includes(targetIso);
  const activeBetween = getTreatiesBetween(state, playerIso, targetIso);
  const alreadyActive = activeBetween.some((t) => t.type === treatyType);

  let blocker: string | undefined;
  if (state.playerRole !== 'government') {
    blocker = 'Sei all’opposizione: solo il Governo in carica può negoziare trattati internazionali.';
  } else if (target.occupation === 'annexed') {
    blocker = `${target.name} è un territorio annesso e non conduce politica estera autonoma.`;
  } else if (atWar) {
    blocker = `Impossibile negoziare trattati con ${target.name} durante uno stato di guerra.`;
  } else if (hasSanctions && !meta.allowsSanctions) {
    blocker = `Sanzioni attive con ${target.name}: revoca le sanzioni prima di proporre questo trattato.`;
  } else if (alreadyActive) {
    blocker = `Esiste già un ${meta.shortLabel} attivo con ${target.name}: puoi rinnovarlo dall’elenco.`;
  } else if (rel < meta.minRelation) {
    blocker = `Relazioni insufficienti (${rel >= 0 ? '+' : ''}${rel}): servono almeno ${meta.minRelation >= 0 ? '+' : ''}${meta.minRelation}.`;
  } else if (player.politicalCapital < meta.politicalCost) {
    blocker = `Capitale Politico insufficiente (servono ${meta.politicalCost} CP, disponibili ${Math.floor(player.politicalCapital)}).`;
  } else if (meta.treasuryCostB > 0 && player.treasuryB - meta.treasuryCostB < -30) {
    blocker = `Fondi in cassa insufficienti per l’investimento bilaterale (-${formatBillions(meta.treasuryCostB)}).`;
  }

  if (atWar || (hasSanctions && !meta.allowsSanctions) || target.occupation === 'annexed') {
    const reasons: TreatyAcceptanceReason[] = [
      {
        label: atWar
          ? 'Conflitto armato in corso'
          : hasSanctions
            ? 'Regime di sanzioni bilaterali attivo'
            : 'Territorio non sovrano',
        delta: -100,
      },
    ];
    return {
      treatyType,
      targetIso,
      probabilityPct: 0,
      canPropose: false,
      blocker,
      reasons,
      hostOfficial,
      guestOfficial,
      politicalCost: meta.politicalCost,
      treasuryCostB: meta.treasuryCostB,
    };
  }

  const reasons: TreatyAcceptanceReason[] = [];
  const baseByType: Record<TreatyType, number> = {
    preferential_trade: 34,
    energy_corridor: 30,
    defense_pact: 14,
    tech_exchange: 24,
    intel_sharing: 10,
    non_aggression: 42,
  };

  let score = baseByType[treatyType];
  reasons.push({ label: `Base negoziale (${meta.shortLabel})`, delta: score });

  // 1. Bilateral relations
  const relDelta = Math.round(rel * 0.55);
  if (relDelta !== 0) {
    score += relDelta;
    reasons.push({
      label: `Relazioni bilaterali (${rel >= 0 ? '+' : ''}${rel})`,
      delta: relDelta,
    });
  }

  // 2. Shared alliances & geopolitical bloc alignment
  const sharedAlliances = player.alliances.filter((a) => target.alliances.includes(a));
  if (sharedAlliances.length > 0) {
    const allianceBonus =
      (sharedAlliances.length >= 2 ? 18 : 12) +
      ((treatyType === 'defense_pact' || treatyType === 'intel_sharing') &&
      (sharedAlliances.includes('NATO') || sharedAlliances.includes('UE'))
        ? 6
        : 0);
    score += allianceBonus;
    reasons.push({
      label: `Alleanze condivise (${sharedAlliances.join(', ')})`,
      delta: allianceBonus,
    });
  }

  if (player.bloc && target.bloc) {
    if (player.bloc === target.bloc && player.bloc !== 'nonaligned') {
      score += 8;
      reasons.push({ label: 'Allineamento nello stesso blocco geopolitico', delta: 8 });
    } else if (
      (player.bloc === 'western' && target.bloc === 'eastern') ||
      (player.bloc === 'eastern' && target.bloc === 'western')
    ) {
      const blocDrag = treatyType === 'defense_pact' || treatyType === 'intel_sharing' ? -32 : -20;
      score += blocDrag;
      reasons.push({ label: 'Appartenenza a blocchi geopolitici contrapposti', delta: blocDrag });
    }
  }

  // 3. Ideology distance between ruling coalitions
  const dist = ideologyDistance(player, target);
  if (dist <= 0.6) {
    score += 7;
    reasons.push({ label: 'Affinità ideologica tra i due esecutivi', delta: 7 });
  } else if (dist >= 1.25) {
    const ideoDrag = -Math.round(clamp((dist - 1.05) * 11, 4, 18));
    score += ideoDrag;
    reasons.push({ label: 'Distanza ideologica tra i Governi', delta: ideoDrag });
  }

  // 4. Sanctions penalty for non_aggression
  if (hasSanctions && meta.allowsSanctions) {
    score -= 14;
    reasons.push({ label: 'Tensioni dovute a sanzioni attive', delta: -14 });
  }

  // 5. BOTH nations' ministers' competence & charisma + cabinet diplomacy bonus
  const cabMods = computeCabinetModifiers(player);
  if (hostOfficial) {
    const hostBase = Math.round(
      (hostOfficial.competence * 0.55 + hostOfficial.charisma * 0.45 - 58) * 0.36 +
        ministerTraitBonus(hostOfficial, treatyType) +
        cabMods.diplomacyBonus * 12
    );
    if (hostBase !== 0) {
      score += hostBase;
      reasons.push({
        label: `Delegazione ${fullName(hostOfficial)} (Comp. ${hostOfficial.competence}, Car. ${hostOfficial.charisma})`,
        delta: hostBase,
      });
    }
  }

  if (guestOfficial) {
    const guestBase = Math.round(
      (guestOfficial.competence * 0.5 + guestOfficial.charisma * 0.5 - 58) * 0.25 +
        (guestOfficial.traits.includes('diplomatic_envoy') ? 4 : 0)
    );
    if (guestBase !== 0) {
      score += guestBase;
      reasons.push({
        label: `Controparte ${fullName(guestOfficial)} (Comp. ${guestOfficial.competence}, Car. ${guestOfficial.charisma})`,
        delta: guestBase,
      });
    }
  }

  // 6. Treaty-specific strategic synergies
  if (
    treatyType === 'energy_corridor' &&
    (target.energyReserveRatio >= 1.05 || (target.resourceEndowment?.oilGas ?? 0) >= 1.0)
  ) {
    score += 10;
    reasons.push({ label: `Capacità energetica esportabile di ${target.name}`, delta: 10 });
  }
  if (
    treatyType === 'tech_exchange' &&
    ((target.resourceEndowment?.tech ?? 0) >= 0.95 || target.budget.researchGreen >= 1.8)
  ) {
    score += 7;
    reasons.push({ label: 'Complementarità tecnologica e ricerca', delta: 7 });
  }
  if (treatyType === 'preferential_trade' && player.tradePartners.includes(targetIso)) {
    score += 6;
    reasons.push({ label: 'Canali commerciali già consolidati', delta: 6 });
  }
  if (activeBetween.length > 0) {
    const trustBonus = Math.min(10, activeBetween.length * 4);
    score += trustBonus;
    reasons.push({
      label: `Fiducia da ${activeBetween.length} ${activeBetween.length === 1 ? 'trattato attivo' : 'trattati attivi'}`,
      delta: trustBonus,
    });
  }

  const probabilityPct = Math.round(clamp(score, 5, 98));
  return {
    treatyType,
    targetIso,
    probabilityPct,
    canPropose: !blocker,
    blocker,
    reasons,
    hostOfficial,
    guestOfficial,
    politicalCost: meta.politicalCost,
    treasuryCostB: meta.treasuryCostB,
  };
}

// ============================================================================
// PROPOSE, REVOKE & RENEW DETAILED TREATIES
// ============================================================================

export function proposeDetailedTreaty(
  state: WorldState,
  targetIso: string,
  treatyType: TreatyType,
  options?: { rollOverride?: number; customTitle?: string }
): TreatyActionResult {
  const hydrated = ensureWorldDiplomacy(state);
  const evaluation = evaluateTreatyAcceptance(hydrated, targetIso, treatyType);
  const meta = TREATY_CATALOG[treatyType];
  const playerIso = hydrated.playerNationIso;
  const player = hydrated.nations[playerIso];
  const target = hydrated.nations[targetIso];

  if (!evaluation.canPropose || !player || !target) {
    return {
      state: hydrated,
      ok: false,
      accepted: false,
      message: evaluation.blocker ?? 'Impossibile proporre questo trattato.',
    };
  }

  const dip = hydrated.diplomacy!;
  const roll =
    options?.rollOverride !== undefined
      ? clamp(options.rollOverride, 0, 99.99)
      : deterministicRoll(
          `treaty:${hydrated.day}:${playerIso}:${targetIso}:${treatyType}:${dip.treaties.length}:${Math.round(player.politicalCapital)}`
        );

  const accepted = roll < evaluation.probabilityPct;
  const hostLabel = evaluation.hostOfficial
    ? fullName(evaluation.hostOfficial)
    : `Delegazione ${player.capital}`;
  const guestLabel = evaluation.guestOfficial
    ? fullName(evaluation.guestOfficial)
    : `Governo di ${target.capital}`;

  if (!accepted) {
    const spentCp = Math.max(2, Math.ceil(meta.politicalCost * 0.5));
    const worstReason =
      [...evaluation.reasons].sort((a, b) => a.delta - b.delta).find((r) => r.delta < 0)?.label ??
      'mancata convergenza politica sulle clausole bilaterali';

    const nextPlayer = withRelationDelta(
      {
        ...player,
        politicalCapital: round2(clamp(player.politicalCapital - spentCp, 0, 100)),
      },
      targetIso,
      -2
    );
    const nextTarget = withRelationDelta(target, playerIso, -2);
    const news = pushDiplomacyNews(
      hydrated.news,
      hydrated.day,
      'diplomacy',
      'warning',
      `${target.capital} respinge il ${meta.shortLabel} proposto da ${player.name}`,
      `La delegazione di ${guestLabel} ha declinato la proposta di ${hostLabel} (probabilità stimata ${evaluation.probabilityPct}%): ostacolo principale "${worstReason}".`,
      targetIso
    );

    return {
      state: {
        ...hydrated,
        nations: {
          ...hydrated.nations,
          [playerIso]: nextPlayer,
          [targetIso]: nextTarget,
        },
        news,
      },
      ok: false,
      accepted: false,
      message: `${target.name} ha respinto il ${meta.label} (${evaluation.probabilityPct}%): ${worstReason}. (-${spentCp} CP)`,
    };
  }

  const level: 1 | 2 | 3 = evaluation.probabilityPct >= 86 ? 2 : 1;
  const treaty: DiplomaticTreaty = {
    id: `treaty_${treatyType}_${playerIso}_${targetIso}_${hydrated.day}_${dip.treaties.length}`,
    type: treatyType,
    title: options?.customTitle ?? `${meta.label} ${player.name}–${target.name}`,
    signatoryA: playerIso,
    signatoryB: targetIso,
    signedDay: hydrated.day,
    expiresDay: hydrated.day + meta.durationDays,
    active: true,
    level,
    monthlyBonusSummary: meta.monthlyBonusSummary,
  };

  const relBoost =
    treatyType === 'defense_pact' || treatyType === 'intel_sharing'
      ? 12
      : treatyType === 'non_aggression'
        ? 10
        : 8;

  let nextPlayer: Nation = withRelationDelta(
    {
      ...player,
      politicalCapital: round2(clamp(player.politicalCapital - meta.politicalCost, 0, 100)),
      treasuryB: round2(player.treasuryB - meta.treasuryCostB),
      tradePartners:
        treatyType === 'preferential_trade'
          ? addUnique(player.tradePartners, targetIso)
          : player.tradePartners,
      energyPartners:
        treatyType === 'energy_corridor'
          ? addUnique(player.energyPartners, targetIso)
          : player.energyPartners,
      stabilityPct: round2(
        clamp(player.stabilityPct + (treatyType === 'non_aggression' ? 1.5 : 0.8), 0, 100)
      ),
    },
    targetIso,
    relBoost
  );

  if (treatyType === 'preferential_trade' || treatyType === 'tech_exchange') {
    nextPlayer = shiftGroups(nextPlayer, { business: 2.0, workers: 1.0 });
  } else if (treatyType === 'energy_corridor') {
    nextPlayer = shiftGroups(nextPlayer, { business: 1.5, middleClass: 1.5 });
  }

  const nextTarget: Nation = withRelationDelta(
    {
      ...target,
      tradePartners:
        treatyType === 'preferential_trade'
          ? addUnique(target.tradePartners, playerIso)
          : target.tradePartners,
      energyPartners:
        treatyType === 'energy_corridor'
          ? addUnique(target.energyPartners, playerIso)
          : target.energyPartners,
    },
    playerIso,
    relBoost
  );

  const newsCategory: 'diplomacy' | 'economy' | 'energy' | 'intelligence' =
    treatyType === 'preferential_trade' || treatyType === 'tech_exchange'
      ? 'economy'
      : treatyType === 'energy_corridor'
        ? 'energy'
        : treatyType === 'intel_sharing'
          ? 'intelligence'
          : 'diplomacy';

  const news = pushDiplomacyNews(
    hydrated.news,
    hydrated.day,
    newsCategory,
    'info',
    `Trattato firmato: ${treaty.title}`,
    `${hostLabel} (${player.name}) e ${guestLabel} (${target.name}) ratificano l’intesa di Livello ${level}. Effetti: ${meta.monthlyBonusSummary}.`,
    targetIso
  );

  return {
    state: {
      ...hydrated,
      nations: {
        ...hydrated.nations,
        [playerIso]: nextPlayer,
        [targetIso]: nextTarget,
      },
      diplomacy: {
        ...dip,
        treaties: [treaty, ...dip.treaties],
      },
      news,
    },
    ok: true,
    accepted: true,
    treaty,
    message: `Trattato ratificato con ${target.name}: ${meta.label} (Liv. ${level}, +${relBoost} relazioni).`,
  };
}

export function revokeTreaty(state: WorldState, treatyId: string): TreatyActionResult {
  const hydrated = ensureWorldDiplomacy(state);
  const playerIso = hydrated.playerNationIso;
  if (hydrated.playerRole !== 'government') {
    return {
      state: hydrated,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica può revocare trattati internazionali.',
    };
  }

  const dip = hydrated.diplomacy!;
  const treaty = dip.treaties.find((t) => t.id === treatyId && t.active);
  if (!treaty) {
    return { state: hydrated, ok: false, message: 'Trattato attivo non trovato.' };
  }

  const partnerIso = otherSignatory(treaty, playerIso);
  if (!partnerIso) {
    return { state: hydrated, ok: false, message: 'Non sei firmatario di questo trattato.' };
  }

  const player = hydrated.nations[playerIso];
  const partner = hydrated.nations[partnerIso];
  if (!player || !partner) {
    return { state: hydrated, ok: false, message: 'Stato firmatario non trovato.' };
  }

  const relPenalty =
    treaty.type === 'defense_pact' || treaty.type === 'intel_sharing' ? -15 : -10;
  const cpCost = Math.min(player.politicalCapital, 3);

  const nextPlayer = withRelationDelta(
    {
      ...player,
      politicalCapital: round2(clamp(player.politicalCapital - cpCost, 0, 100)),
      stabilityPct: round2(
        clamp(player.stabilityPct - (treaty.type === 'defense_pact' ? 1.5 : 0.5), 0, 100)
      ),
    },
    partnerIso,
    relPenalty
  );
  const nextPartner = withRelationDelta(partner, playerIso, relPenalty);

  const nextTreaties = dip.treaties.map((t) =>
    t.id === treatyId
      ? { ...t, active: false, terminationReason: 'Revocato unilateralmente' }
      : t
  );

  const news = pushDiplomacyNews(
    hydrated.news,
    hydrated.day,
    'diplomacy',
    'warning',
    `${player.name} revoca il trattato con ${partner.name}`,
    `Interrotto unilateralmente "${treaty.title}". Le relazioni bilaterali scendono di ${Math.abs(relPenalty)} punti.`,
    partnerIso
  );

  return {
    state: {
      ...hydrated,
      nations: {
        ...hydrated.nations,
        [playerIso]: nextPlayer,
        [partnerIso]: nextPartner,
      },
      diplomacy: {
        ...dip,
        treaties: nextTreaties,
      },
      news,
    },
    ok: true,
    message: `Trattato "${treaty.title}" revocato (${relPenalty} relazioni con ${partner.name}).`,
  };
}

export function renewTreaty(state: WorldState, treatyId: string): TreatyActionResult {
  const hydrated = ensureWorldDiplomacy(state);
  const playerIso = hydrated.playerNationIso;
  if (hydrated.playerRole !== 'government') {
    return {
      state: hydrated,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica può rinnovare i trattati.',
    };
  }

  const dip = hydrated.diplomacy!;
  const treaty = dip.treaties.find((t) => t.id === treatyId && t.active);
  if (!treaty) {
    return { state: hydrated, ok: false, message: 'Trattato attivo non trovato.' };
  }

  const partnerIso = otherSignatory(treaty, playerIso);
  if (!partnerIso) {
    return { state: hydrated, ok: false, message: 'Non sei firmatario di questo trattato.' };
  }

  const player = hydrated.nations[playerIso];
  const partner = hydrated.nations[partnerIso];
  if (!player || !partner) {
    return { state: hydrated, ok: false, message: 'Stato firmatario non trovato.' };
  }

  const meta = TREATY_CATALOG[treaty.type];
  if (player.atWarWith.includes(partnerIso)) {
    return { state: hydrated, ok: false, message: `Impossibile rinnovare un trattato in stato di guerra con ${partner.name}.` };
  }
  const hasSanctions =
    player.sanctionsAgainst.includes(partnerIso) || player.sanctionedBy.includes(partnerIso);
  if (hasSanctions && !meta.allowsSanctions) {
    return { state: hydrated, ok: false, message: `Sanzioni attive con ${partner.name}: impossibile rinnovare il trattato.` };
  }

  const cpCost = Math.max(5, Math.round(meta.politicalCost * 0.6));
  const treasuryCostB = round2(meta.treasuryCostB * 0.5);
  if (player.politicalCapital < cpCost) {
    return {
      state: hydrated,
      ok: false,
      message: `Capitale Politico insufficiente per il rinnovo (servono ${cpCost} CP).`,
    };
  }
  if (treasuryCostB > 0 && player.treasuryB - treasuryCostB < -30) {
    return {
      state: hydrated,
      ok: false,
      message: `Fondi in cassa insufficienti per il rinnovo (-${formatBillions(treasuryCostB)}).`,
    };
  }

  const rel = player.relations[partnerIso] ?? 0;
  const maxExpiry = hydrated.day + meta.durationDays * 2;
  const nextExpiry = Math.min(maxExpiry, Math.max(hydrated.day, treaty.expiresDay) + meta.durationDays);
  const canUpgrade = treaty.level < 3 && rel >= meta.minRelation + 20;
  const nextLevel = (canUpgrade ? treaty.level + 1 : treaty.level) as 1 | 2 | 3;

  const updatedTreaty: DiplomaticTreaty = {
    ...treaty,
    expiresDay: nextExpiry,
    level: nextLevel,
  };

  const nextPlayer = withRelationDelta(
    {
      ...player,
      politicalCapital: round2(clamp(player.politicalCapital - cpCost, 0, 100)),
      treasuryB: round2(player.treasuryB - treasuryCostB),
    },
    partnerIso,
    5
  );
  const nextPartner = withRelationDelta(partner, playerIso, 5);

  const nextTreaties = dip.treaties.map((t) => (t.id === treatyId ? updatedTreaty : t));
  const upgradedNote = canUpgrade ? ` Potenziato al Livello ${nextLevel}!` : '';
  const news = pushDiplomacyNews(
    hydrated.news,
    hydrated.day,
    'diplomacy',
    'info',
    `Rinnovato trattato: ${treaty.title}`,
    `${player.name} e ${partner.name} estendono l’intesa bilaterale fino al ${formatSimDate(nextExpiry)}.${upgradedNote}`,
    partnerIso
  );

  return {
    state: {
      ...hydrated,
      nations: {
        ...hydrated.nations,
        [playerIso]: nextPlayer,
        [partnerIso]: nextPartner,
      },
      diplomacy: {
        ...dip,
        treaties: nextTreaties,
      },
      news,
    },
    ok: true,
    treaty: updatedTreaty,
    message: `Trattato rinnovato fino al ${formatSimDate(nextExpiry)} (+5 relazioni).${upgradedNote}`,
  };
}

// ============================================================================
// OFFICIAL BILATERAL SUMMITS & EXCHANGES BETWEEN REAL COUNTERPART OFFICIALS
// ============================================================================

function summitTraitBonus(official: Politician, track: SummitTrack): number {
  let b = 0;
  if (official.traits.includes('diplomatic_envoy')) b += 0.1;
  if (official.traits.includes('charismatic_orator')) b += 0.06;
  if (track === 'heads_of_government' && official.traits.includes('iron_chancellor')) b += 0.08;
  if (
    track === 'economy' &&
    (official.traits.includes('pragmatic_industrialist') || official.traits.includes('fiscal_hawk'))
  ) {
    b += 0.09;
  }
  if (
    track === 'energy' &&
    (official.traits.includes('energy_technocrat') || official.traits.includes('green_visionary'))
  ) {
    b += 0.1;
  }
  if (track === 'defense' && official.traits.includes('defense_architect')) b += 0.1;
  if (track === 'intelligence' && official.traits.includes('spymaster')) b += 0.12;
  return b;
}

export function holdOfficialSummit(
  state: WorldState,
  targetIso: string,
  track: SummitTrack,
  options?: { rollOverride?: number; freeOfCost?: boolean; minOutcome?: 'positive' }
): SummitActionResult {
  const hydrated = ensureWorldDiplomacy(state);
  const playerIso = hydrated.playerNationIso;
  const meta = SUMMIT_TRACKS[track];

  if (hydrated.playerRole !== 'government') {
    return {
      state: hydrated,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica può convocare vertici ufficiali tra funzionari.',
    };
  }
  if (targetIso === playerIso) {
    return { state: hydrated, ok: false, message: 'Seleziona una nazione estera per il vertice bilaterale.' };
  }

  const player = hydrated.nations[playerIso];
  const target = hydrated.nations[targetIso];
  if (!player || !target) {
    return { state: hydrated, ok: false, message: 'Nazione di destinazione non trovata.' };
  }
  if (target.occupation === 'annexed') {
    return { state: hydrated, ok: false, message: `${target.name} è un territorio annesso.` };
  }
  if (player.atWarWith.includes(targetIso) || target.atWarWith.includes(playerIso)) {
    return {
      state: hydrated,
      ok: false,
      message: `Impossibile convocare un vertice con ${target.name} durante uno stato di guerra.`,
    };
  }

  const hostOfficial = getSummitOfficial(player, track, false);
  if (!hostOfficial) {
    const mLabel = MINISTRY_META[meta.ministryId].label;
    return {
      state: hydrated,
      ok: false,
      message: `Il dicastero ${mLabel} è vacante: nomina prima un titolare nella scheda Governo.`,
    };
  }
  const guestOfficial = getSummitOfficial(target, track, true);
  if (!guestOfficial) {
    return { state: hydrated, ok: false, message: `Nessun funzionario controparte disponibile in ${target.name}.` };
  }

  const cooldownLeft = getSummitCooldownRemaining(hydrated, targetIso, track);
  if (!options?.freeOfCost && cooldownLeft > 0) {
    return {
      state: hydrated,
      ok: false,
      message: `Vertice ${meta.shortLabel} con ${target.name} in ricarica: disponibile tra ${cooldownLeft} giorni.`,
    };
  }

  const cpCost = options?.freeOfCost ? 0 : meta.politicalCost;
  const treasuryCostB = options?.freeOfCost ? 0 : meta.treasuryCostB;
  if (player.politicalCapital < cpCost) {
    return {
      state: hydrated,
      ok: false,
      message: `Capitale Politico insufficiente per convocare il vertice (servono ${cpCost} CP).`,
    };
  }
  if (treasuryCostB > 0 && player.treasuryB - treasuryCostB < -30) {
    return {
      state: hydrated,
      ok: false,
      message: `Fondi in cassa insufficienti per ospitare la delegazione (-${formatBillions(treasuryCostB)}).`,
    };
  }

  const dip = hydrated.diplomacy!;
  const cabMods = computeCabinetModifiers(player);
  const hostScore = (hostOfficial.competence * 0.55 + hostOfficial.charisma * 0.45) / 100;
  const guestScore = (guestOfficial.competence * 0.55 + guestOfficial.charisma * 0.45) / 100;
  const traitBonus = summitTraitBonus(hostOfficial, track) + summitTraitBonus(guestOfficial, track) * 0.5;
  const synergy = clamp(
    0.52 * hostScore + 0.34 * guestScore + 0.14 * clamp(0.55 + cabMods.diplomacyBonus, 0.1, 1.35) + traitBonus,
    0.32,
    1.18
  );

  const rel = player.relations[targetIso] ?? 0;
  const sharedAlliance = player.alliances.some((a) => target.alliances.includes(a));
  const isSanctioned =
    player.sanctionsAgainst.includes(targetIso) || player.sanctionedBy.includes(targetIso);

  const breakthroughChance = clamp(
    Math.round(18 + synergy * 34 + (rel >= 35 ? 12 : rel < -10 ? -14 : 0) + (sharedAlliance ? 10 : 0) - (isSanctioned ? 22 : 0)),
    6,
    78
  );
  const stalledChance = clamp(
    Math.round(28 - synergy * 20 - (rel >= 20 ? 10 : 0) + (rel < -20 ? 18 : 0) + (isSanctioned ? 18 : 0)),
    5,
    55
  );

  const roll =
    options?.rollOverride !== undefined
      ? clamp(options.rollOverride, 0, 99.99)
      : deterministicRoll(
          `summit:${hydrated.day}:${playerIso}:${targetIso}:${track}:${dip.exchanges.length}:${hostOfficial.id}:${guestOfficial.id}`
        );

  let outcome: ExchangeOutcome = 'positive';
  if (roll < breakthroughChance) {
    outcome = 'breakthrough';
  } else if (roll >= 100 - stalledChance && options?.minOutcome !== 'positive') {
    outcome = 'stalled';
  }

  const outcomeMult = outcome === 'breakthrough' ? 1.45 : outcome === 'positive' ? 1.0 : 0.4;
  const hostName = fullName(hostOfficial);
  const guestName = fullName(guestOfficial);
  const outcomeTag =
    outcome === 'breakthrough'
      ? 'Svolta Strategica'
      : outcome === 'positive'
        ? 'Intesa Positiva'
        : 'Colloqui Cauti';

  let nextPlayer: Nation = {
    ...player,
    politicalCapital: round2(clamp(player.politicalCapital - cpCost, 0, 100)),
    treasuryB: round2(player.treasuryB - treasuryCostB),
  };
  let nextTarget: Nation = { ...target };
  let nextEuProgress = hydrated.euFederationProgress;
  let nextIntelligence = hydrated.intelligence;

  let relGain = 6;
  const effectParts: string[] = [];
  let newsCategory: 'diplomacy' | 'economy' | 'energy' | 'intelligence' = 'diplomacy';

  switch (track) {
    case 'heads_of_government': {
      relGain = Math.round(clamp((10 + synergy * 8) * outcomeMult, 4, 24));
      const stabGain = round2(1.5 * outcomeMult);
      nextPlayer = shiftGroups(
        {
          ...nextPlayer,
          stabilityPct: round2(clamp(nextPlayer.stabilityPct + stabGain, 0, 100)),
        },
        { middleClass: round2(1.2 * outcomeMult), business: round2(1.2 * outcomeMult) }
      );
      effectParts.push(`+${relGain} Relazioni`, `+${stabGain.toFixed(1)} Stabilità`);
      if (player.alliances.includes('UE') && target.alliances.includes('UE') && !hydrated.euFederated) {
        const euBoost = outcome === 'breakthrough' ? 6 : outcome === 'positive' ? 4 : 1;
        nextEuProgress = round2(clamp(hydrated.euFederationProgress + euBoost, 0, 100));
        effectParts.push(`+${euBoost}% Unità UE`);
      }
      if (outcome === 'breakthrough') {
        nextPlayer = {
          ...nextPlayer,
          politicalCapital: round2(clamp(nextPlayer.politicalCapital + 4, 0, 100)),
        };
        effectParts.push('+4 CP');
      }
      break;
    }

    case 'foreign': {
      relGain = Math.round(clamp((12 + synergy * 9) * outcomeMult, 5, 26));
      const stabGain = round2(1.0 * outcomeMult);
      nextPlayer = {
        ...nextPlayer,
        stabilityPct: round2(clamp(nextPlayer.stabilityPct + stabGain, 0, 100)),
      };
      effectParts.push(`+${relGain} Relazioni`, `+${stabGain.toFixed(1)} Stabilità`);
      if (outcome === 'breakthrough') {
        nextPlayer = {
          ...nextPlayer,
          politicalCapital: round2(clamp(nextPlayer.politicalCapital + 5, 0, 100)),
        };
        effectParts.push('+5 CP');
      }
      if (
        outcome !== 'stalled' &&
        player.alliances.includes('UE') &&
        target.alliances.includes('UE') &&
        !hydrated.euFederated
      ) {
        nextEuProgress = round2(clamp(hydrated.euFederationProgress + 2, 0, 100));
        effectParts.push('+2% Unità UE');
      }
      break;
    }

    case 'economy': {
      newsCategory = 'economy';
      relGain = Math.round(clamp((6 + synergy * 6) * outcomeMult, 2, 16));
      const dividendB = round2(
        clamp((1.4 + (player.gdpB / 2400) * 1.8 * synergy) * outcomeMult, 0.6, 5.5)
      );
      const gdpBump = round2(0.18 * outcomeMult);
      const resChip = addResearchPoints(nextPlayer, 'chip_line', round1(2.5 * outcomeMult));
      nextPlayer = shiftGroups(
        {
          ...resChip.nation,
          treasuryB: round2(resChip.nation.treasuryB + dividendB),
          gdpGrowthPct: round2(clamp(resChip.nation.gdpGrowthPct + gdpBump, -9.5, 11)),
        },
        { business: round2(2.0 * outcomeMult), workers: round2(1.0 * outcomeMult) }
      );
      effectParts.push(
        `+${formatBillions(dividendB)} Export`,
        `+${gdpBump.toFixed(2)}% PIL`,
        `+${round1(2.5 * outcomeMult)} pt Ricerca Chip`,
        `+${relGain} Relazioni`
      );
      if (outcome === 'breakthrough' && !isSanctioned && !nextPlayer.tradePartners.includes(targetIso)) {
        nextPlayer = {
          ...nextPlayer,
          tradePartners: addUnique(nextPlayer.tradePartners, targetIso),
        };
        nextTarget = {
          ...nextTarget,
          tradePartners: addUnique(nextTarget.tradePartners, playerIso),
        };
        effectParts.push('Nuovo Partner Commerciale');
      }
      break;
    }

    case 'energy': {
      newsCategory = 'energy';
      relGain = Math.round(clamp((6 + synergy * 6) * outcomeMult, 2, 16));
      const priceRelief = round1(clamp((3 + synergy * 3.5) * outcomeMult, 1.5, 8.5));
      const infraGain = round2(clamp(1.4 * outcomeMult, 0.5, 2.5));
      const resGrid = addResearchPoints(nextPlayer, 'grid_storage', round1(4.5 * outcomeMult));
      nextPlayer = {
        ...resGrid.nation,
        electricityPriceIdx: round1(clamp(resGrid.nation.electricityPriceIdx - priceRelief, 65, 420)),
        infrastructureQuality: round2(clamp(resGrid.nation.infrastructureQuality + infraGain, 0, 100)),
      };
      effectParts.push(
        `Prezzi elettrici -${priceRelief}`,
        `+${infraGain.toFixed(1)} Infrastrutture`,
        `+${round1(4.5 * outcomeMult)} pt Accumulo Rete`,
        `+${relGain} Relazioni`
      );
      if (outcome !== 'stalled' && !isSanctioned && !nextPlayer.energyPartners.includes(targetIso)) {
        nextPlayer = {
          ...nextPlayer,
          energyPartners: addUnique(nextPlayer.energyPartners, targetIso),
        };
        nextTarget = {
          ...nextTarget,
          energyPartners: addUnique(nextTarget.energyPartners, playerIso),
        };
        effectParts.push('Partner Energetico attivato');
      }
      break;
    }

    case 'defense': {
      relGain = Math.round(clamp((6 + synergy * 6) * outcomeMult, 2, 16));
      const milGain = round2(clamp((1.4 + synergy * 1.4) * outcomeMult, 0.5, 3.6));
      const stabGain = round2(1.2 * outcomeMult);
      const resMed = addResearchPoints(nextPlayer, 'field_medicine', round1(3.0 * outcomeMult));
      const nextForces = resMed.nation.forces
        ? {
            land: round2(clamp(resMed.nation.forces.land + 1.2 * outcomeMult, 0, 100)),
            air: round2(clamp(resMed.nation.forces.air + 1.2 * outcomeMult, 0, 100)),
            sea: round2(clamp(resMed.nation.forces.sea + 1.2 * outcomeMult, 0, 100)),
          }
        : resMed.nation.forces;
      nextPlayer = {
        ...resMed.nation,
        militaryStrength: round2(clamp(resMed.nation.militaryStrength + milGain, 0, 100)),
        stabilityPct: round2(clamp(resMed.nation.stabilityPct + stabGain, 0, 100)),
        forces: nextForces,
      };
      effectParts.push(
        `+${milGain.toFixed(1)} Forza Militare`,
        `+${stabGain.toFixed(1)} Stabilità`,
        `+${round1(3.0 * outcomeMult)} pt Medicina`,
        `+${relGain} Relazioni`
      );
      break;
    }

    case 'intelligence': {
      newsCategory = 'intelligence';
      relGain = Math.round(clamp((5 + synergy * 5) * outcomeMult, 2, 14));
      const stabGain = round2(1.2 * outcomeMult);
      const cyberTrim = Math.round(10 * outcomeMult);
      nextPlayer = {
        ...nextPlayer,
        stabilityPct: round2(clamp(nextPlayer.stabilityPct + stabGain, 0, 100)),
        ...(nextPlayer.intelCyberSabotageDays && nextPlayer.intelCyberSabotageDays > 0
          ? { intelCyberSabotageDays: Math.max(0, nextPlayer.intelCyberSabotageDays - cyberTrim) }
          : {}),
      };

      const playerAgency = hydrated.intelligence?.agencies?.[playerIso];
      if (hydrated.intelligence && playerAgency) {
        const ipGain = Math.round(clamp((6 + synergy * 6) * outcomeMult, 3, 15));
        const intelDelta = Math.round(8 * outcomeMult);
        const existingDossier = playerAgency.dossiers[targetIso];
        const nextLevel = Math.round(clamp((existingDossier?.intelLevel ?? 10) + intelDelta, 0, 100));
        const finding = `Briefing bilaterale ${formatSimDate(hydrated.day)}: protocollo scambio con ${guestName} (${target.capital}).`;
        const nextDossier = {
          targetIso,
          intelLevel: nextLevel,
          tier: resolveDossierTier(nextLevel),
          lastUpdatedDay: hydrated.day,
          targetLeaderId: existingDossier?.targetLeaderId ?? getHeadOfGovernment(target)?.id,
          findings: [finding, ...(existingDossier?.findings ?? [])].slice(0, 6),
          vulnerabilities: existingDossier?.vulnerabilities ?? [],
          lastLeakedDay: existingDossier?.lastLeakedDay,
        };
        nextIntelligence = {
          ...hydrated.intelligence,
          agencies: {
            ...hydrated.intelligence.agencies,
            [playerIso]: {
              ...playerAgency,
              intelPoints: round2(clamp(playerAgency.intelPoints + ipGain, 0, 100)),
              dossiers: {
                ...playerAgency.dossiers,
                [targetIso]: nextDossier,
              },
            },
          },
        };
        effectParts.push(`+${ipGain} Punti Intelligence`, `Dossier +${intelDelta}%`);
      } else {
        const resChip = addResearchPoints(nextPlayer, 'chip_line', round1(3.0 * outcomeMult));
        nextPlayer = resChip.nation;
        effectParts.push(`+${round1(3.0 * outcomeMult)} pt Cyber-Ricerca`);
      }
      effectParts.push(`+${stabGain.toFixed(1)} Stabilità`, `+${relGain} Relazioni`);
      break;
    }
  }

  nextPlayer = withRelationDelta(nextPlayer, targetIso, relGain);
  nextTarget = withRelationDelta(nextTarget, playerIso, relGain);

  const effectsSummary = effectParts.join(' • ');
  const headline = `${meta.shortLabel} ${player.capital}–${target.capital}: ${outcomeTag} tra ${hostName} e ${guestName}`;
  const exchange: OfficialExchangeRecord = {
    id: `exch_${track}_${playerIso}_${targetIso}_${hydrated.day}_${dip.exchanges.length}`,
    day: hydrated.day,
    dateStr: formatSimDate(hydrated.day),
    hostIso: playerIso,
    guestIso: targetIso,
    track,
    hostOfficialId: hostOfficial.id,
    guestOfficialId: guestOfficial.id,
    hostOfficialName: hostName,
    guestOfficialName: guestName,
    outcome,
    headline,
    effectsSummary,
  };

  const news = pushDiplomacyNews(
    hydrated.news,
    hydrated.day,
    newsCategory,
    'info',
    headline,
    `Vertice ufficiale (${meta.label}) concluso con esito "${outcomeTag}". Effetti: ${effectsSummary}.`,
    targetIso
  );

  let nextState: WorldState = {
    ...hydrated,
    euFederationProgress: nextEuProgress,
    nations: {
      ...hydrated.nations,
      [playerIso]: nextPlayer,
      [targetIso]: nextTarget,
    },
    intelligence: nextIntelligence,
    diplomacy: {
      ...dip,
      exchanges: [exchange, ...dip.exchanges].slice(0, 50),
      summitCooldowns: {
        ...dip.summitCooldowns,
        [getSummitCooldownKey(targetIso, track)]: hydrated.day + meta.cooldownDays,
      },
    },
    news,
  };

  if (nextState.euFederationProgress >= 100 && !nextState.euFederated) {
    nextState = applyEuFederationMilestone(nextState);
  }

  return {
    state: nextState,
    ok: true,
    exchange,
    message: `${outcomeTag}! ${hostName} e ${guestName}: ${effectsSummary}.`,
  };
}

// ============================================================================
// RESPOND TO INCOMING AI DIPLOMATIC PROPOSALS
// ============================================================================

export function respondToDiplomaticProposal(
  state: WorldState,
  proposalId: string,
  accept: boolean
): ProposalActionResult {
  const hydrated = ensureWorldDiplomacy(state);
  const playerIso = hydrated.playerNationIso;
  if (hydrated.playerRole !== 'government') {
    return {
      state: hydrated,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica può rispondere alle proposte diplomatiche estere.',
    };
  }

  const dip = hydrated.diplomacy!;
  const proposal = dip.proposals.find((p) => p.id === proposalId && p.toIso === playerIso);
  if (!proposal) {
    return { state: hydrated, ok: false, message: 'Proposta diplomatica non trovata o già scaduta.' };
  }

  const player = hydrated.nations[playerIso];
  const sender = hydrated.nations[proposal.fromIso];
  const remainingProposals = dip.proposals.filter((p) => p.id !== proposalId);

  if (!player || !sender) {
    return {
      state: { ...hydrated, diplomacy: { ...dip, proposals: remainingProposals } },
      ok: false,
      message: 'Stato proponente non più disponibile.',
    };
  }

  if (!accept) {
    const nextPlayer = withRelationDelta(player, proposal.fromIso, -3);
    const nextSender = withRelationDelta(sender, playerIso, -3);
    const news = pushDiplomacyNews(
      hydrated.news,
      hydrated.day,
      'diplomacy',
      'info',
      `${player.name} declina la proposta di ${sender.name}`,
      `${player.capital} ha risposto negativamente all’iniziativa "${proposal.title}" avanzata da ${proposal.proposerOfficialName}.`,
      proposal.fromIso
    );
    return {
      state: {
        ...hydrated,
        nations: {
          ...hydrated.nations,
          [playerIso]: nextPlayer,
          [proposal.fromIso]: nextSender,
        },
        diplomacy: {
          ...dip,
          proposals: remainingProposals,
        },
        news,
      },
      ok: true,
      message: `Proposta di ${sender.name} rifiutata (-3 relazioni).`,
    };
  }

  if (player.atWarWith.includes(proposal.fromIso) || sender.atWarWith.includes(playerIso)) {
    return {
      state: { ...hydrated, diplomacy: { ...dip, proposals: remainingProposals } },
      ok: false,
      message: `Impossibile accettare una proposta da ${sender.name} durante uno stato di guerra.`,
    };
  }

  // Proposal accepted!
  if (proposal.kind === 'treaty' && proposal.treatyType) {
    const meta = TREATY_CATALOG[proposal.treatyType];
    const alreadyExists = getTreatiesBetween(hydrated, playerIso, proposal.fromIso).some(
      (t) => t.type === proposal.treatyType
    );
    const cpCost = Math.min(player.politicalCapital, 4);

    if (alreadyExists) {
      const nextPlayer = withRelationDelta(player, proposal.fromIso, 4);
      const nextSender = withRelationDelta(sender, playerIso, 4);
      return {
        state: {
          ...hydrated,
          nations: {
            ...hydrated.nations,
            [playerIso]: nextPlayer,
            [proposal.fromIso]: nextSender,
          },
          diplomacy: { ...dip, proposals: remainingProposals },
        },
        ok: true,
        message: `Un trattato analogo con ${sender.name} era già attivo: confermata la cooperazione (+4 relazioni).`,
      };
    }

    const treaty: DiplomaticTreaty = {
      id: `treaty_ai_${proposal.treatyType}_${proposal.fromIso}_${playerIso}_${hydrated.day}_${dip.treaties.length}`,
      type: proposal.treatyType,
      title: `${meta.label} ${player.name}–${sender.name}`,
      signatoryA: playerIso,
      signatoryB: proposal.fromIso,
      signedDay: hydrated.day,
      expiresDay: hydrated.day + meta.durationDays,
      active: true,
      level: 1,
      monthlyBonusSummary: meta.monthlyBonusSummary,
    };

    const nextPlayer = withRelationDelta(
      {
        ...player,
        politicalCapital: round2(clamp(player.politicalCapital - cpCost, 0, 100)),
        tradePartners:
          proposal.treatyType === 'preferential_trade'
            ? addUnique(player.tradePartners, proposal.fromIso)
            : player.tradePartners,
        energyPartners:
          proposal.treatyType === 'energy_corridor'
            ? addUnique(player.energyPartners, proposal.fromIso)
            : player.energyPartners,
      },
      proposal.fromIso,
      8
    );
    const nextSender = withRelationDelta(
      {
        ...sender,
        tradePartners:
          proposal.treatyType === 'preferential_trade'
            ? addUnique(sender.tradePartners, playerIso)
            : sender.tradePartners,
        energyPartners:
          proposal.treatyType === 'energy_corridor'
            ? addUnique(sender.energyPartners, playerIso)
            : sender.energyPartners,
      },
      playerIso,
      8
    );

    const news = pushDiplomacyNews(
      hydrated.news,
      hydrated.day,
      proposal.treatyType === 'energy_corridor' ? 'energy' : 'diplomacy',
      'info',
      `Accolta proposta di ${sender.name}: firmato ${meta.shortLabel}`,
      `${player.capital} ratifica l’offerta avanzata da ${proposal.proposerOfficialName}: attivo ${treaty.title} (${meta.monthlyBonusSummary}).`,
      proposal.fromIso
    );

    return {
      state: {
        ...hydrated,
        nations: {
          ...hydrated.nations,
          [playerIso]: nextPlayer,
          [proposal.fromIso]: nextSender,
        },
        diplomacy: {
          ...dip,
          proposals: remainingProposals,
          treaties: [treaty, ...dip.treaties],
        },
        news,
      },
      ok: true,
      message: `Accettata la proposta di ${sender.name}: firmato ${meta.label} (+8 relazioni).`,
    };
  }

  if (proposal.kind === 'summit' && proposal.summitTrack) {
    const cleanedState: WorldState = {
      ...hydrated,
      diplomacy: { ...dip, proposals: remainingProposals },
    };
    const summitRes = holdOfficialSummit(cleanedState, proposal.fromIso, proposal.summitTrack, {
      freeOfCost: true,
      minOutcome: 'positive',
    });
    if (summitRes.ok) {
      return {
        state: summitRes.state,
        ok: true,
        message: `Vertice accolto con ${sender.name}: ${summitRes.message}`,
      };
    }
    // Fallback if player's ministry was vacant: still grant cordial exchange bonus
    const nextPlayer = withRelationDelta(player, proposal.fromIso, 8);
    const nextSender = withRelationDelta(sender, playerIso, 8);
    return {
      state: {
        ...cleanedState,
        nations: {
          ...cleanedState.nations,
          [playerIso]: nextPlayer,
          [proposal.fromIso]: nextSender,
        },
      },
      ok: true,
      message: `Delegazione ricevuta da ${sender.name} (+8 relazioni).`,
    };
  }

  // kind === 'aid_exchange'
  const aidB = round2(proposal.aidAmountB ?? 2.5);
  const nextPlayer = withRelationDelta(
    {
      ...player,
      treasuryB: round2(player.treasuryB + aidB),
      stabilityPct: round2(clamp(player.stabilityPct + 1.5, 0, 100)),
    },
    proposal.fromIso,
    10
  );
  const nextSender = withRelationDelta(sender, playerIso, 10);
  const news = pushDiplomacyNews(
    hydrated.news,
    hydrated.day,
    'economy',
    'info',
    `Fondo di cooperazione bilaterale con ${sender.name} (+${formatBillions(aidB)})`,
    `${player.capital} accoglie il pacchetto di co-investimento promosso da ${proposal.proposerOfficialName} (${sender.capital}).`,
    proposal.fromIso
  );

  return {
    state: {
      ...hydrated,
      nations: {
        ...hydrated.nations,
        [playerIso]: nextPlayer,
        [proposal.fromIso]: nextSender,
      },
      diplomacy: {
        ...dip,
        proposals: remainingProposals,
      },
      news,
    },
    ok: true,
    message: `Accettato fondo di cooperazione con ${sender.name}: +${formatBillions(aidB)} in cassa e +10 relazioni.`,
  };
}

// ============================================================================
// WAR TERMINATION & MONTHLY DIPLOMACY SETTLEMENT
// ============================================================================

export function terminateTreatiesForWar(
  state: WorldState,
  isoA: string,
  isoB: string
): WorldState {
  const dip = state.diplomacy;
  if (!dip) return state;

  let changed = false;
  const terminatedTitles: string[] = [];
  const nextTreaties = dip.treaties.map((t) => {
    if (t.active && involvesPair(t, isoA, isoB)) {
      changed = true;
      terminatedTitles.push(t.title);
      return {
        ...t,
        active: false,
        terminationReason: 'Decaduto per stato di guerra',
      };
    }
    return t;
  });

  const nextProposals = dip.proposals.filter(
    (p) =>
      !(
        (p.fromIso === isoA && p.toIso === isoB) ||
        (p.fromIso === isoB && p.toIso === isoA)
      )
  );
  if (nextProposals.length !== dip.proposals.length) {
    changed = true;
  }

  if (!changed) return state;

  let nextNews = state.news;
  const involvesPlayer = isoA === state.playerNationIso || isoB === state.playerNationIso;
  if (involvesPlayer && terminatedTitles.length > 0) {
    const otherIso = isoA === state.playerNationIso ? isoB : isoA;
    const otherName = state.nations[otherIso]?.name ?? otherIso;
    nextNews = pushDiplomacyNews(
      nextNews,
      state.day,
      'war',
      'warning',
      `Trattati decaduti con ${otherName} per scoppio delle ostilità`,
      `Lo stato di guerra ha annullato automaticamente ${terminatedTitles.length} ${terminatedTitles.length === 1 ? 'trattato bilaterale' : 'trattati bilaterali'}: ${terminatedTitles.join('; ')}.`,
      otherIso
    );
  }

  return {
    ...state,
    diplomacy: {
      ...dip,
      treaties: nextTreaties,
      proposals: nextProposals,
    },
    news: nextNews,
  };
}

function generateMonthlyAiProposal(
  state: WorldState,
  day: number,
  activeTreaties: DiplomaticTreaty[],
  existingProposals: DiplomaticProposal[]
): DiplomaticProposal | null {
  if (state.playerRole !== 'government') return null;
  const playerIso = state.playerNationIso;
  const player = state.nations[playerIso];
  if (!player) return null;

  const incomingCount = existingProposals.filter((p) => p.toIso === playerIso).length;
  if (incomingCount >= 3) return null;

  const roll = deterministicRoll(`ai_prop_trigger:${day}:${playerIso}:${incomingCount}`);
  if (roll >= 62) return null;

  const pendingSenders = new Set(
    existingProposals.filter((p) => p.toIso === playerIso).map((p) => p.fromIso)
  );

  const candidates = Object.values(state.nations)
    .filter((n) => {
      if (n.isoNum === playerIso || !n.isMajor) return false;
      if (n.occupation === 'annexed') return false;
      if (pendingSenders.has(n.isoNum)) return false;
      if (player.atWarWith.includes(n.isoNum) || n.atWarWith.includes(playerIso)) return false;
      if (player.sanctionsAgainst.includes(n.isoNum) || player.sanctionedBy.includes(n.isoNum)) {
        return false;
      }
      return (player.relations[n.isoNum] ?? 0) >= 10;
    })
    .sort((a, b) => a.isoNum.localeCompare(b.isoNum));

  if (candidates.length === 0) return null;

  const pickIdx = hashDeterministic(`ai_prop_pick:${day}:${playerIso}`) % candidates.length;
  const sender = candidates[pickIdx];
  const rel = player.relations[sender.isoNum] ?? 0;

  // Prefer offering a treaty the pair does not yet have
  const activeTypesWithSender = new Set(
    activeTreaties
      .filter((t) => involvesPair(t, playerIso, sender.isoNum))
      .map((t) => t.type)
  );

  const candidateTypes: TreatyType[] = [
    'preferential_trade',
    'energy_corridor',
    'tech_exchange',
    'defense_pact',
    'intel_sharing',
    'non_aggression',
  ].filter((tp) => {
    const tType = tp as TreatyType;
    if (activeTypesWithSender.has(tType)) return false;
    return rel >= TREATY_CATALOG[tType].minRelation;
  }) as TreatyType[];

  const kindRoll = hashDeterministic(`ai_prop_kind:${day}:${sender.isoNum}:${playerIso}`) % 100;

  if (candidateTypes.length > 0 && kindRoll < 60) {
    const treatyType =
      candidateTypes[
        hashDeterministic(`ai_prop_ttype:${day}:${sender.isoNum}`) % candidateTypes.length
      ];
    const meta = TREATY_CATALOG[treatyType];
    const track = treatyTrackForMinistry(meta.relevantMinistry);
    const official = getSummitOfficial(sender, track, true);
    const officialName = official ? fullName(official) : `Cancelleria di ${sender.capital}`;

    return {
      id: `prop_tr_${sender.isoNum}_${playerIso}_${day}`,
      fromIso: sender.isoNum,
      toIso: playerIso,
      createdDay: day,
      expiresDay: day + 90,
      kind: 'treaty',
      treatyType,
      title: `Proposta: ${meta.label} con ${sender.name}`,
      message: `${officialName} (${sender.capital}) propone a ${player.capital} di ratificare un ${meta.label} per consolidare l’asse bilaterale.`,
      effectsPreview: `${meta.monthlyBonusSummary} • +8 Relazioni • Costo ridotto (4 CP)`,
      proposerOfficialName: officialName,
      proposerOfficialRole: official?.roleTitle,
    };
  }

  if (kindRoll < 86) {
    const track =
      SUMMIT_TRACK_ORDER[
        hashDeterministic(`ai_prop_track:${day}:${sender.isoNum}`) % SUMMIT_TRACK_ORDER.length
      ];
    const tMeta = SUMMIT_TRACKS[track];
    const official = getSummitOfficial(sender, track, true);
    const officialName = official ? fullName(official) : `Delegazione ${sender.capital}`;

    return {
      id: `prop_sum_${sender.isoNum}_${playerIso}_${day}`,
      fromIso: sender.isoNum,
      toIso: playerIso,
      createdDay: day,
      expiresDay: day + 75,
      kind: 'summit',
      summitTrack: track,
      title: `Invito: ${tMeta.label} a ${sender.capital}`,
      message: `${officialName} invita l’omologo di ${player.name} a un vertice bilaterale su ${tMeta.shortLabel} a costo politico azzerato.`,
      effectsPreview: `${tMeta.effectsPreview} • Gratuito (0 CP) • Esito Positivo garantito`,
      proposerOfficialName: officialName,
      proposerOfficialRole: official?.roleTitle,
    };
  }

  // Mutual industrial/economic cooperation fund
  const official = getSummitOfficial(sender, 'economy', true);
  const officialName = official ? fullName(official) : `Ministero Economia ${sender.capital}`;
  const aidAmountB = round2(clamp(1.5 + (sender.gdpB / 5000) * 2.0, 1.5, 4.5));

  return {
    id: `prop_aid_${sender.isoNum}_${playerIso}_${day}`,
    fromIso: sender.isoNum,
    toIso: playerIso,
    createdDay: day,
    expiresDay: day + 75,
    kind: 'aid_exchange',
    aidAmountB,
    title: `Fondo di Co-Investimento con ${sender.name}`,
    message: `${officialName} (${sender.capital}) propone un fondo bilaterale di investimenti industriali da ${formatBillions(aidAmountB)} destinato a progetti congiunti in ${player.name}.`,
    effectsPreview: `+${formatBillions(aidAmountB)} in cassa • +1.5 Stabilità • +10 Relazioni`,
    proposerOfficialName: officialName,
    proposerOfficialRole: official?.roleTitle,
  };
}

export function settleDiplomacyMonthly(state: WorldState, day: number): WorldState {
  const hydrated = ensureWorldDiplomacy(state);
  const dip = hydrated.diplomacy!;
  const playerIso = hydrated.playerNationIso;
  let nextNews = hydrated.news;
  const nextNations: Record<string, Nation> = { ...hydrated.nations };
  let nextIntelAgencies = hydrated.intelligence ? { ...hydrated.intelligence.agencies } : null;
  let intelChanged = false;

  // 1. Auto-terminate treaties on war and expire outdated treaties
  const processedTreaties: DiplomaticTreaty[] = [];
  for (let i = 0; i < dip.treaties.length; i++) {
    const t = dip.treaties[i];
    if (!t.active) {
      processedTreaties.push(t);
      continue;
    }

    const nationA = nextNations[t.signatoryA];
    const nationB = nextNations[t.signatoryB];
    if (!nationA || !nationB) {
      processedTreaties.push({ ...t, active: false, terminationReason: 'Firmatario non attivo' });
      continue;
    }

    const warring =
      nationA.atWarWith.includes(t.signatoryB) || nationB.atWarWith.includes(t.signatoryA);
    if (warring) {
      processedTreaties.push({ ...t, active: false, terminationReason: 'Decaduto per stato di guerra' });
      if (t.signatoryA === playerIso || t.signatoryB === playerIso) {
        const other = t.signatoryA === playerIso ? nationB : nationA;
        nextNews = pushDiplomacyNews(
          nextNews,
          day,
          'war',
          'warning',
          `Trattato decaduto con ${other.name}: ${t.title}`,
          `Le ostilità tra ${nationA.name} e ${nationB.name} hanno sciolto automaticamente l’intesa bilaterale.`,
          other.isoNum
        );
      }
      continue;
    }

    if (day >= t.expiresDay) {
      processedTreaties.push({ ...t, active: false, terminationReason: 'Scaduto al termine naturale' });
      if (t.signatoryA === playerIso || t.signatoryB === playerIso) {
        const other = t.signatoryA === playerIso ? nationB : nationA;
        nextNews = pushDiplomacyNews(
          nextNews,
          day,
          'diplomacy',
          'info',
          `Trattato scaduto: ${t.title}`,
          `L’accordo con ${other.name} ha raggiunto la scadenza naturale. Puoi rinegoziarlo dalla sezione Trattati.`,
          other.isoNum
        );
      }
      continue;
    }

    processedTreaties.push(t);

    // 2. Apply monthly treaty maintenance benefits (relations drift & intel sharing IP)
    if (
      t.type === 'non_aggression' ||
      t.type === 'preferential_trade' ||
      t.type === 'defense_pact'
    ) {
      const curRel = nationA.relations[t.signatoryB] ?? 0;
      if (curRel < 65) {
        nextNations[t.signatoryA] = withRelationDelta(nationA, t.signatoryB, 1);
        nextNations[t.signatoryB] = withRelationDelta(nationB, t.signatoryA, 1);
      }
    }

    if (t.type === 'intel_sharing' && nextIntelAgencies) {
      const ipBoost = t.level >= 2 ? 2 : 1.5;
      for (const sigIso of [t.signatoryA, t.signatoryB]) {
        const ag = nextIntelAgencies[sigIso];
        if (ag) {
          nextIntelAgencies[sigIso] = {
            ...ag,
            intelPoints: round2(clamp(ag.intelPoints + ipBoost, 0, 100)),
          };
          intelChanged = true;
        }
      }
    }
  }

  // Keep all active treaties + up to 15 most recent inactive treaties
  const activeTreaties = processedTreaties.filter((t) => t.active);
  const inactiveTreaties = processedTreaties.filter((t) => !t.active).slice(0, 15);
  const cleanedTreaties = [...activeTreaties, ...inactiveTreaties];

  // 3. Clean expired & war-invalidated proposals
  const validProposals = dip.proposals.filter((p) => {
    if (day >= p.expiresDay) return false;
    const fromN = nextNations[p.fromIso];
    const toN = nextNations[p.toIso];
    if (!fromN || !toN) return false;
    if (fromN.atWarWith.includes(p.toIso) || toN.atWarWith.includes(p.fromIso)) return false;
    return true;
  });

  // 4. Generate occasional realistic incoming AI diplomatic proposals
  const newProposal = generateMonthlyAiProposal(
    { ...hydrated, nations: nextNations },
    day,
    activeTreaties,
    validProposals
  );
  const nextProposals = newProposal ? [newProposal, ...validProposals] : validProposals;

  if (newProposal) {
    const senderName = nextNations[newProposal.fromIso]?.name ?? newProposal.fromIso;
    nextNews = pushDiplomacyNews(
      nextNews,
      day,
      'diplomacy',
      'info',
      `Nuova proposta diplomatica da ${senderName}: ${newProposal.title}`,
      `${newProposal.proposerOfficialName} ha trasmesso un’offerta formale alla tua cancelleria. Valutala in Mondo → Vertici & Scambi.`,
      newProposal.fromIso
    );
  }

  // Clean expired summit cooldowns
  const nextCooldowns: Record<string, number> = {};
  for (const [key, readyDay] of Object.entries(dip.summitCooldowns)) {
    if (readyDay > day) {
      nextCooldowns[key] = readyDay;
    }
  }

  return {
    ...hydrated,
    nations: nextNations,
    intelligence:
      intelChanged && hydrated.intelligence && nextIntelAgencies
        ? { ...hydrated.intelligence, agencies: nextIntelAgencies }
        : hydrated.intelligence,
    diplomacy: {
      treaties: cleanedTreaties,
      exchanges: dip.exchanges.slice(0, 50),
      proposals: nextProposals,
      summitCooldowns: nextCooldowns,
    },
    news: nextNews,
  };
}
