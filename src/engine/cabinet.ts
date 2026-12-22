import {
  MINISTRY_META,
  MINISTRY_ORDER,
  buildMinistryRoleTitle,
  ensureNationPoliticians,
  generateProceduralPolitician,
} from '../data/politicians';
import { formatBillions, formatSimDate } from './constants';
import {
  CabinetDirectiveId,
  CabinetModifiers,
  MinistryId,
  Nation,
  NewsItem,
  PoliticalParty,
  Politician,
  PoliticianTraitId,
  SocialGroupId,
  SocialGroupState,
  WorldState,
} from './types';

// ============================================================================
// INTERNAL PURE HELPERS (NO CIRCULAR IMPORTS WITH politics.ts)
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

function fullName(p: Politician): string {
  return `${p.firstName} ${p.lastName}`;
}

function computeWeightedApprovalLocal(groups: SocialGroupState[]): number {
  if (!groups.length) return 50;
  let totalWeight = 0;
  let weightedSum = 0;
  for (let i = 0; i < groups.length; i++) {
    const g = groups[i];
    const w = Math.max(0.1, g.sharePct);
    totalWeight += w;
    weightedSum += g.approval * w;
  }
  return round2(clamp(weightedSum / totalWeight, 0, 100));
}

function shiftAllSocialGroups(
  nation: Nation,
  deltaAll: number,
  specificDeltas?: Partial<Record<SocialGroupId, number>>
): Nation {
  const updatedGroups = nation.socialGroups.map((g) => {
    const extra = specificDeltas?.[g.id] ?? 0;
    return {
      ...g,
      approval: round2(clamp(g.approval + deltaAll + extra, 0, 100)),
    };
  });
  return {
    ...nation,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApprovalLocal(updatedGroups),
  };
}

function prependCabinetNews(
  news: NewsItem[],
  entry: Omit<NewsItem, 'id' | 'dateStr'> & { id?: string }
): NewsItem[] {
  const idHash = hashDeterministic(`${entry.day}:${entry.category}:${entry.title}:${news.length}`);
  const item: NewsItem = {
    id: entry.id ?? `news_cab_${entry.day}_${idHash}`,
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

function buildReserveRoleTitle(p: Politician, nation: Nation): string {
  if (p.partyId === 'independent') {
    return 'Tecnocrate Indipendente (Riserva)';
  }
  const party = nation.parties.find((pt) => pt.id === p.partyId);
  if (!party) {
    return 'Esponente Parlamentare (Riserva)';
  }
  return party.inCoalition
    ? `Esponente di Maggioranza (${party.shortName})`
    : `Leader / Parlamentare ${party.shortName} (Opposizione)`;
}

// ============================================================================
// EXECUTIVE DIRECTIVES METADATA
// ============================================================================

export interface DirectiveMeta {
  id: CabinetDirectiveId;
  title: string;
  subtitle: string;
  description: string;
  politicalCost: number;
  treasuryCostB: number;
  cooldownDays: number;
  effectsSummary: string;
}

export const CABINET_DIRECTIVES: DirectiveMeta[] = [
  {
    id: 'cabinet_council',
    title: 'Consiglio dei Ministri Straordinario',
    subtitle: 'Coesione dell’Esecutivo e Patto di Maggioranza',
    description:
      'Riunisci la squadra di governo a porte chiuse per ricompattare la linea politica, ricucire gli attriti di coalizione e rafforzare la disciplina ministeriale.',
    politicalCost: 8,
    treasuryCostB: 0,
    cooldownDays: 60,
    effectsSummary: '+10 Lealtà a tutti i ministri • +4 Stabilità • -2.5 Tensioni sociali',
  },
  {
    id: 'fast_track_energy',
    title: 'Decreto Energia Fast-Track',
    subtitle: 'Sblocco Cantieri e Rete Elettrica Nazionale',
    description:
      'Commissaria le procedure autorizzative e mobilita squadre tecniche d’emergenza per accelerare tutte le centrali elettriche attualmente in costruzione.',
    politicalCost: 10,
    treasuryCostB: 1.5,
    cooldownDays: 90,
    effectsSummary: '-35 giorni ai cantieri energetici attivi • +1.5 Qualità Infrastrutture',
  },
  {
    id: 'anti_corruption_audit',
    title: 'Audit Anti-Corruzione e Recupero Fiscale',
    subtitle: 'Trasparenza Ministeriale e Contrasto all’Evasione',
    description:
      'Attiva un’ispezione indipendente su appalti, dicasteri e riscossione fiscale per blindare l’integrità del Governo e recuperare risorse sottratte all’erario.',
    politicalCost: 12,
    treasuryCostB: 0.5,
    cooldownDays: 120,
    effectsSummary: '+8 Integrità al Governo • +3 Stabilità • Recupero fiscale (+$1.5B–$10B)',
  },
  {
    id: 'public_address',
    title: 'Discorso alla Nazione',
    subtitle: 'Appello Diretto del Capo del Governo',
    description:
      'Il Capo del Governo si rivolge a reti unificate al Paese per illustrare i risultati dell’esecutivo: l’impatto scala direttamente con il Carisma del Premier.',
    politicalCost: 8,
    treasuryCostB: 0,
    cooldownDays: 60,
    effectsSummary: 'Consenso +2/+6% (in base al Carisma del Premier) • +2 Stabilità • -4 Tensioni',
  },
];

// ============================================================================
// CABINET MODIFIERS (ULTRA-FAST PURE COMPUTATION: < 0.05ms PER NATION)
// ============================================================================

const BIT_PM = 1 << 0;
const BIT_ECON = 1 << 1;
const BIT_FOR = 1 << 2;
const BIT_DEF = 1 << 3;
const BIT_INT = 1 << 4;
const BIT_ENE = 1 << 5;
const BIT_HEA = 1 << 6;
const BIT_JUS = 1 << 7;
const BIT_INTEL = 1 << 8;

export function computeCabinetModifiers(nation: Nation): CabinetModifiers {
  const politicians =
    nation.politicians && nation.politicians.length > 0
      ? nation.politicians
      : ensureNationPoliticians(nation);

  let gdpGrowthDelta = 0;
  let spreadDeltaBps = 0;
  let revenueMult = 1.0;
  let energyBuildSpeedBonus = 0;
  let energyEfficiencyBonus = 0;
  let stabilityDelta = 0;
  let unrestDelta = 0;
  let approvalDelta = 0;
  let healthcareDelta = 0;
  let militaryDelta = 0;
  let politicalCapitalDelta = 0;
  let diplomacyBonus = 0;
  let lawVoteBonus = 0;
  let scandalRiskReduction = 0;

  let filledMask = 0;
  let filledMinistries = 0;
  let compSum = 0;
  let loySum = 0;
  let activeScandals = 0;

  for (let i = 0; i < politicians.length; i++) {
    const p = politicians[i];
    const mId = p.ministryId;
    if (mId === null) continue;

    let bit = 0;
    if (mId === 'head_of_government') bit = BIT_PM;
    else if (mId === 'economy') bit = BIT_ECON;
    else if (mId === 'foreign') bit = BIT_FOR;
    else if (mId === 'defense') bit = BIT_DEF;
    else if (mId === 'interior') bit = BIT_INT;
    else if (mId === 'energy') bit = BIT_ENE;
    else if (mId === 'health') bit = BIT_HEA;
    else if (mId === 'justice') bit = BIT_JUS;
    else if (mId === 'intelligence') bit = BIT_INTEL;

    if (bit === 0 || (filledMask & bit) !== 0) continue;
    filledMask |= bit;
    filledMinistries += 1;
    compSum += p.competence;
    loySum += p.loyalty;

    const compNorm = (p.competence - 50) / 50; // -0.98 .. +1.0
    const charNorm = (p.charisma - 50) / 50;
    const integNorm = (p.integrity - 50) / 50;
    const loyScale = p.loyalty < 40 ? 0.55 + (p.loyalty / 40) * 0.45 : 1.0;
    const eff = compNorm > 0 ? compNorm * loyScale : compNorm * (2 - loyScale);

    // Ministry-specific core impact
    switch (mId) {
      case 'head_of_government':
        stabilityDelta += eff * 3.5;
        politicalCapitalDelta += eff * 2.2;
        approvalDelta += charNorm * 2.6;
        lawVoteBonus += eff * 0.07 + charNorm * 0.04;
        break;
      case 'economy':
        gdpGrowthDelta += eff * 0.45;
        spreadDeltaBps -= eff * 18;
        revenueMult += eff * 0.035;
        break;
      case 'foreign':
        diplomacyBonus += eff * 0.26 + charNorm * 0.12;
        gdpGrowthDelta += eff * 0.1;
        break;
      case 'defense':
        militaryDelta += eff * 4.5;
        stabilityDelta += eff * 1.1;
        break;
      case 'interior':
        stabilityDelta += eff * 3.8;
        unrestDelta -= eff * 4.4;
        break;
      case 'energy':
        energyBuildSpeedBonus += eff * 0.22;
        energyEfficiencyBonus += eff * 0.038;
        break;
      case 'health':
        healthcareDelta += eff * 5.0;
        approvalDelta += eff * 1.6;
        break;
      case 'justice':
        stabilityDelta += eff * 2.4;
        scandalRiskReduction += integNorm * 0.22 + eff * 0.12;
        revenueMult += integNorm * 0.014;
        break;
      case 'intelligence':
        stabilityDelta += eff * 2.1;
        unrestDelta -= eff * 2.0;
        militaryDelta += eff * 2.0;
        scandalRiskReduction += eff * 0.15;
        break;
    }

    // Trait modifiers (all 14 traits)
    const traits = p.traits;
    for (let t = 0; t < traits.length; t++) {
      const tr = traits[t];
      switch (tr) {
        case 'iron_chancellor':
          stabilityDelta += 2.2;
          lawVoteBonus += 0.06;
          politicalCapitalDelta += 1.0;
          break;
        case 'fiscal_hawk':
          spreadDeltaBps -= 12;
          revenueMult += 0.018;
          approvalDelta -= 0.6;
          break;
        case 'charismatic_orator':
          approvalDelta += 2.0;
          politicalCapitalDelta += 0.8;
          diplomacyBonus += 0.06;
          break;
        case 'diplomatic_envoy':
          diplomacyBonus += 0.2;
          spreadDeltaBps -= 4;
          break;
        case 'energy_technocrat':
          energyBuildSpeedBonus += 0.14;
          energyEfficiencyBonus += 0.025;
          break;
        case 'defense_architect':
          militaryDelta += 3.5;
          stabilityDelta += 0.8;
          break;
        case 'welfare_champion':
          healthcareDelta += 2.5;
          approvalDelta += 1.5;
          unrestDelta -= 1.8;
          break;
        case 'populist_tribune':
          approvalDelta += 1.8;
          spreadDeltaBps += 8;
          unrestDelta -= 1.2;
          lawVoteBonus += 0.04;
          break;
        case 'green_visionary':
          energyEfficiencyBonus += 0.022;
          energyBuildSpeedBonus += 0.08;
          approvalDelta += 0.6;
          break;
        case 'spymaster':
          scandalRiskReduction += 0.18;
          unrestDelta -= 2.0;
          militaryDelta += 1.5;
          break;
        case 'reformist_jurist':
          scandalRiskReduction += 0.16;
          stabilityDelta += 1.6;
          revenueMult += 0.012;
          break;
        case 'backroom_broker':
          lawVoteBonus += 0.1;
          politicalCapitalDelta += 1.4;
          scandalRiskReduction -= 0.08;
          break;
        case 'pragmatic_industrialist':
          gdpGrowthDelta += 0.22;
          energyBuildSpeedBonus += 0.06;
          break;
        case 'controversial_figure':
          approvalDelta -= 1.6;
          unrestDelta += 1.8;
          scandalRiskReduction -= 0.22;
          politicalCapitalDelta += 0.5;
          break;
      }
    }

    // Active scandal drag
    if (p.inScandal) {
      activeScandals += 1;
      approvalDelta -= 4.2;
      stabilityDelta -= 3.5;
      unrestDelta += 3.0;
      politicalCapitalDelta -= 1.5;
      spreadDeltaBps += 8;
    }
  }

  // Vacancy penalties
  const totalMinistries = 9;
  const vacancies = totalMinistries - filledMinistries;
  if (vacancies > 0) {
    stabilityDelta -= vacancies * 1.4;
    politicalCapitalDelta -= vacancies * 0.7;
    gdpGrowthDelta -= vacancies * 0.08;
    unrestDelta += vacancies * 1.0;

    if ((filledMask & BIT_ECON) === 0) {
      spreadDeltaBps += 14;
      revenueMult -= 0.025;
    }
    if ((filledMask & BIT_ENE) === 0) {
      energyBuildSpeedBonus -= 0.12;
      energyEfficiencyBonus -= 0.02;
    }
    if ((filledMask & BIT_INT) === 0) {
      unrestDelta += 2.5;
    }
    if ((filledMask & BIT_HEA) === 0) {
      healthcareDelta -= 3.0;
    }
    if ((filledMask & BIT_DEF) === 0) {
      militaryDelta -= 3.0;
    }
    if ((filledMask & BIT_FOR) === 0) {
      diplomacyBonus -= 0.15;
    }
    if ((filledMask & BIT_JUS) === 0) {
      scandalRiskReduction -= 0.12;
    }
  }

  return {
    gdpGrowthDelta: round2(clamp(gdpGrowthDelta, -1.2, 1.2)),
    spreadDeltaBps: round1(clamp(spreadDeltaBps, -55, 80)),
    revenueMult: round2(clamp(revenueMult, 0.9, 1.12)),
    energyBuildSpeedBonus: round2(clamp(energyBuildSpeedBonus, -0.25, 0.45)),
    energyEfficiencyBonus: round2(clamp(energyEfficiencyBonus, -0.08, 0.12)),
    stabilityDelta: round2(clamp(stabilityDelta, -16, 16)),
    unrestDelta: round2(clamp(unrestDelta, -14, 18)),
    approvalDelta: round2(clamp(approvalDelta, -14, 12)),
    healthcareDelta: round2(clamp(healthcareDelta, -10, 12)),
    militaryDelta: round2(clamp(militaryDelta, -10, 14)),
    politicalCapitalDelta: round2(clamp(politicalCapitalDelta, -8, 8)),
    diplomacyBonus: round2(clamp(diplomacyBonus, -0.3, 0.75)),
    lawVoteBonus: round2(clamp(lawVoteBonus, -0.18, 0.3)),
    scandalRiskReduction: round2(clamp(scandalRiskReduction, -0.45, 0.65)),
    avgCompetence: filledMinistries > 0 ? round1(compSum / filledMinistries) : 0,
    avgLoyalty: filledMinistries > 0 ? round1(loySum / filledMinistries) : 0,
    filledMinistries,
    totalMinistries,
    activeScandals,
  };
}

// ============================================================================
// APPOINT & DISMISS MINISTERS
// ============================================================================

export function appointMinister(
  state: WorldState,
  ministryId: MinistryId,
  politicianId: string
): { state: WorldState; ok: boolean; message: string } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica può nominare o sostituire i ministri.',
    };
  }
  if (ministryId === 'head_of_government') {
    return {
      state,
      ok: false,
      message:
        'Il Capo del Governo non può essere sostituito tramite un normale rimpasto ministeriale: cambia solo attraverso le elezioni politiche.',
    };
  }

  const roster = ensureNationPoliticians(nation);
  const candidate = roster.find((p) => p.id === politicianId);
  if (!candidate) {
    return { state, ok: false, message: 'Candidato non trovato nell’elenco politico nazionale.' };
  }
  if (candidate.ministryId === 'head_of_government') {
    return {
      state,
      ok: false,
      message: `${fullName(candidate)} è il Capo del Governo e non può essere spostato in un altro dicastero.`,
    };
  }
  if (candidate.ministryId === ministryId) {
    return {
      state,
      ok: false,
      message: `${fullName(candidate)} guida già il dicastero ${MINISTRY_META[ministryId].label}.`,
    };
  }

  const incumbent = roster.find((p) => p.ministryId === ministryId) ?? null;
  const incumbentParty = incumbent
    ? nation.parties.find((pt) => pt.id === incumbent.partyId) ?? null
    : null;
  const candidateParty = nation.parties.find((pt) => pt.id === candidate.partyId) ?? null;

  const dismissingLoyalAlly =
    incumbent !== null &&
    incumbentParty !== null &&
    incumbentParty.inCoalition &&
    incumbent.loyalty >= 65 &&
    !incumbent.inScandal;

  const politicalCost = dismissingLoyalAlly ? 10 : 6;
  if (nation.politicalCapital < politicalCost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per la nomina: servono ${politicalCost} punti (disponibili: ${Math.floor(nation.politicalCapital)}).`,
    };
  }

  const isBipartisanPick = candidateParty !== null && !candidateParty.inCoalition;
  const sameCoalitionPartner =
    candidateParty !== null && candidateParty.inCoalition && !candidateParty.isPlayerParty;

  const nextRoster = roster.map((p) => {
    if (incumbent && p.id === incumbent.id) {
      return {
        ...p,
        ministryId: null,
        roleTitle: buildReserveRoleTitle(p, nation),
        loyalty: Math.round(clamp(p.loyalty - (p.inScandal ? 6 : 16), 5, 100)),
        inScandal: false,
        scandalHeadline: undefined,
      };
    }
    if (p.id === candidate.id) {
      return {
        ...p,
        ministryId,
        roleTitle: buildMinistryRoleTitle(ministryId, nation.leaderTitle),
        tenureDays: 0,
        loyalty: Math.round(clamp(p.loyalty + 14, 15, 100)),
      };
    }
    // Coalition loyalty ripple
    if (p.ministryId !== null && p.ministryId !== 'head_of_government') {
      if (dismissingLoyalAlly && incumbent && p.partyId === incumbent.partyId) {
        return { ...p, loyalty: Math.round(clamp(p.loyalty - 6, 5, 100)) };
      }
      if (sameCoalitionPartner && p.partyId === candidate.partyId) {
        return { ...p, loyalty: Math.round(clamp(p.loyalty + 4, 5, 100)) };
      }
      if (isBipartisanPick && p.partyId !== 'independent') {
        return { ...p, loyalty: Math.round(clamp(p.loyalty - 3, 5, 100)) };
      }
    }
    return p;
  });

  const stabilityShift = dismissingLoyalAlly ? -2.0 : isBipartisanPick ? -1.0 : 1.0;
  let updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital - politicalCost, 0, 100)),
    stabilityPct: round2(clamp(nation.stabilityPct + stabilityShift, 0, 100)),
    politicians: nextRoster,
  };

  if (isBipartisanPick) {
    updatedNation = shiftAllSocialGroups(updatedNation, 0, { middleClass: 1.5 });
  }

  const mLabel = MINISTRY_META[ministryId].label;
  const body = incumbent
    ? `${fullName(candidate)} subentra a ${fullName(incumbent)} alla guida del dicastero ${mLabel}.${isBipartisanPick ? ' L’apertura trasversale sorprende il Parlamento.' : ''}`
    : `${fullName(candidate)} giura come nuovo titolare del dicastero ${mLabel}, colmando la vacanza nell’esecutivo.`;

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: 'politics',
    severity: 'info',
    title: `Rimpasto a ${nation.capital}: ${fullName(candidate)} nominato a ${MINISTRY_META[ministryId].shortLabel}`,
    body,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: updatedNation },
      news: nextNews,
    },
    ok: true,
    message: `${fullName(candidate)} nominato a ${mLabel} (-${politicalCost} CP).`,
  };
}

export function dismissMinister(
  state: WorldState,
  ministryId: MinistryId
): { state: WorldState; ok: boolean; message: string } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: non puoi revocare i ministri dell’esecutivo.',
    };
  }
  if (ministryId === 'head_of_government') {
    return {
      state,
      ok: false,
      message:
        'Non puoi revocare il Capo del Governo: la guida dell’esecutivo cambia solo con le elezioni.',
    };
  }

  const roster = ensureNationPoliticians(nation);
  const incumbent = roster.find((p) => p.ministryId === ministryId);
  if (!incumbent) {
    return {
      state,
      ok: false,
      message: `Il dicastero ${MINISTRY_META[ministryId].label} è già vacante.`,
    };
  }

  const party = nation.parties.find((pt) => pt.id === incumbent.partyId) ?? null;
  const cost = incumbent.inScandal
    ? 2
    : party && party.inCoalition && incumbent.loyalty >= 65
      ? 6
      : 4;

  if (nation.politicalCapital < cost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per la revoca: servono ${cost} punti.`,
    };
  }

  const nextRoster = roster.map((p) => {
    if (p.id === incumbent.id) {
      return {
        ...p,
        ministryId: null,
        roleTitle: buildReserveRoleTitle(p, nation),
        loyalty: Math.round(clamp(p.loyalty - 15, 5, 100)),
        inScandal: false,
        scandalHeadline: undefined,
      };
    }
    return p;
  });

  const updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital - cost, 0, 100)),
    stabilityPct: round2(clamp(nation.stabilityPct + (incumbent.inScandal ? 1.5 : -1.5), 0, 100)),
    politicians: nextRoster,
  };

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: 'politics',
    severity: 'warning',
    title: `${fullName(incumbent)} lascia il dicastero ${MINISTRY_META[ministryId].shortLabel}`,
    body: `Il Governo di ${nation.capital} revoca la delega a ${MINISTRY_META[ministryId].label}. Il ministero resta momentaneamente vacante in attesa di una nuova nomina.`,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: updatedNation },
      news: nextNews,
    },
    ok: true,
    message: `${fullName(incumbent)} revocato da ${MINISTRY_META[ministryId].label} (-${cost} CP).`,
  };
}

// ============================================================================
// RECRUIT INDEPENDENT TECHNOCRAT
// ============================================================================

const TECHNOCRAT_TRAITS_BY_MINISTRY: Record<MinistryId, PoliticianTraitId[]> = {
  head_of_government: ['pragmatic_industrialist', 'fiscal_hawk'],
  economy: ['fiscal_hawk', 'pragmatic_industrialist'],
  foreign: ['diplomatic_envoy', 'pragmatic_industrialist'],
  defense: ['defense_architect', 'spymaster'],
  interior: ['reformist_jurist', 'iron_chancellor'],
  energy: ['energy_technocrat', 'green_visionary'],
  health: ['welfare_champion', 'reformist_jurist'],
  justice: ['reformist_jurist', 'fiscal_hawk'],
  intelligence: ['spymaster', 'defense_architect'],
};

export function recruitTechnocrat(
  state: WorldState,
  preferredMinistry?: MinistryId
): { state: WorldState; ok: boolean; message: string; politician?: Politician } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo può reclutare tecnici indipendenti.',
    };
  }

  const cost = 12;
  if (nation.politicalCapital < cost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per reclutare un tecnico: servono ${cost} punti (disponibili: ${Math.floor(nation.politicalCapital)}).`,
    };
  }

  const roster = ensureNationPoliticians(nation);
  const usedNames = new Set(roster.map((p) => fullName(p)));

  const assignableMinistry: MinistryId | null =
    preferredMinistry && preferredMinistry !== 'head_of_government'
      ? preferredMinistry
      : null;
  const isTargetVacant =
    assignableMinistry !== null && !roster.some((p) => p.ministryId === assignableMinistry);
  const directMinistry: MinistryId | null = isTargetVacant ? assignableMinistry : null;

  const techCount = roster.filter((p) => p.id.startsWith(`pol_${nation.isoNum}_recruited_`)).length;
  const newId = `pol_${nation.isoNum}_recruited_${state.day}_${techCount + 1}`;

  const politician = generateProceduralPolitician({
    id: newId,
    isoNum: nation.isoNum,
    nationName: nation.name,
    capital: nation.capital,
    continent: nation.continent,
    leaderTitle: nation.leaderTitle,
    ministryId: directMinistry,
    party: null,
    isMajor: nation.isMajor,
    usedNames,
    salt: 900 + state.day * 13 + roster.length * 41,
    forceTechnocrat: true,
    preferredMinistryForBio: assignableMinistry ?? 'economy',
  });

  // Guarantee tailored elite technocrat profile (competence 76..92, integrity 78..94)
  const specialty = assignableMinistry ?? 'economy';
  politician.traits = TECHNOCRAT_TRAITS_BY_MINISTRY[specialty].slice(0, 2);
  politician.competence = clamp(politician.competence, 76, 92);
  politician.integrity = clamp(politician.integrity, 78, 94);
  politician.tenureDays = 0;

  const updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital - cost, 0, 100)),
    politicians: [...roster, politician],
  };

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: 'politics',
    severity: 'info',
    title: directMinistry
      ? `Nomina tecnica a ${nation.capital}: ${fullName(politician)} a ${MINISTRY_META[directMinistry].shortLabel}`
      : `Nuovo profilo tecnico indipendente reclutato da ${nation.capital}`,
    body: directMinistry
      ? `Il Governo affida il dicastero vacante ${MINISTRY_META[directMinistry].label} al tecnico indipendente ${fullName(politician)} (Competenza ${politician.competence}/100).`
      : `${fullName(politician)} (Competenza ${politician.competence}/100, Integrità ${politician.integrity}/100) entra nella riserva tecnica del Governo ed è pronto per un incarico ministeriale.`,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: updatedNation },
      news: nextNews,
    },
    ok: true,
    message: directMinistry
      ? `Reclutato e nominato ${fullName(politician)} a ${MINISTRY_META[directMinistry].label} (Comp. ${politician.competence}, -${cost} CP).`
      : `Reclutato il tecnico indipendente ${fullName(politician)} (Comp. ${politician.competence}, -${cost} CP).`,
    politician,
  };
}

// ============================================================================
// EXECUTE CABINET DIRECTIVE
// ============================================================================

export function executeCabinetDirective(
  state: WorldState,
  directiveId: CabinetDirectiveId
): { state: WorldState; ok: boolean; message: string } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo può emanare direttive esecutive.',
    };
  }

  const meta = CABINET_DIRECTIVES.find((d) => d.id === directiveId);
  if (!meta) {
    return { state, ok: false, message: 'Direttiva esecutiva non riconosciuta.' };
  }

  const lastDay = nation.lastCabinetActionDay?.[directiveId];
  if (lastDay !== undefined && state.day - lastDay < meta.cooldownDays) {
    const remaining = meta.cooldownDays - (state.day - lastDay);
    return {
      state,
      ok: false,
      message: `Direttiva "${meta.title}" in ricarica: disponibile tra ${remaining} giorni.`,
    };
  }

  if (nation.politicalCapital < meta.politicalCost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente: servono ${meta.politicalCost} punti (disponibili: ${Math.floor(nation.politicalCapital)}).`,
    };
  }

  if (meta.treasuryCostB > 0 && nation.treasuryB - meta.treasuryCostB < -30) {
    return {
      state,
      ok: false,
      message: `Cassa pubblica insufficiente per finanziare "${meta.title}" (-${formatBillions(meta.treasuryCostB)}).`,
    };
  }

  const roster = ensureNationPoliticians(nation);
  const nextActions: Record<string, number> = {
    ...(nation.lastCabinetActionDay ?? {}),
    [directiveId]: state.day,
  };

  let updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital - meta.politicalCost, 0, 100)),
    treasuryB: round2(nation.treasuryB - meta.treasuryCostB),
    lastCabinetActionDay: nextActions,
  };

  let newsTitle = '';
  let newsBody = '';
  let newsCategory: NewsItem['category'] = 'politics';
  let resultMsg = '';

  switch (directiveId) {
    case 'cabinet_council': {
      const nextRoster = roster.map((p) =>
        p.ministryId !== null
          ? { ...p, loyalty: Math.round(clamp(p.loyalty + 10, 5, 100)) }
          : p
      );
      updatedNation = {
        ...updatedNation,
        stabilityPct: round2(clamp(updatedNation.stabilityPct + 4, 0, 100)),
        unrestPct: round2(clamp(updatedNation.unrestPct - 2.5, 0, 100)),
        politicians: nextRoster,
      };
      const pm = nextRoster.find((p) => p.ministryId === 'head_of_government');
      newsTitle = `Consiglio dei Ministri straordinario a ${nation.capital}: patto di legislatura rilanciato`;
      newsBody = `${pm ? fullName(pm) : 'Il Capo del Governo'} riunisce tutti i ministri e ricompatta la squadra di governo (+10 Lealtà al Gabinetto, +4 Stabilità).`;
      resultMsg = 'Consiglio dei Ministri completato: +10 Lealtà ai ministri, +4 Stabilità e tensioni interne ridotte.';
      break;
    }

    case 'fast_track_energy': {
      let acceleratedCount = 0;
      const nextPlants = updatedNation.powerPlants.map((pl) => {
        if (pl.buildDaysLeft > 0) {
          acceleratedCount += 1;
          return {
            ...pl,
            buildDaysLeft: Math.max(1, pl.buildDaysLeft - 35),
          };
        }
        return pl;
      });
      updatedNation = {
        ...updatedNation,
        powerPlants: nextPlants,
        infrastructureQuality: round2(clamp(updatedNation.infrastructureQuality + 1.5, 0, 100)),
      };
      newsCategory = 'energy';
      newsTitle = `Decreto Energia Fast-Track approvato a ${nation.capital}`;
      newsBody =
        acceleratedCount > 0
          ? `Procedure accelerate su ${acceleratedCount} cantieri energetici (-35 giorni di attesa) e investimenti sulla rete elettrica (+1.5 Infrastrutture).`
          : `Semplificate le autorizzazioni di rete e rafforzata la capacità trasmissiva (+1.5 Infrastrutture). I prossimi cantieri beneficeranno di iter più rapidi.`;
      resultMsg =
        acceleratedCount > 0
          ? `Decreto Energia attuato: ${acceleratedCount} centrali in costruzione accelerate di 35 giorni e +1.5 Infrastrutture.`
          : 'Decreto Energia attuato: nessun cantiere attivo da accelerare, ma +1.5 Qualità Infrastrutture.';
      break;
    }

    case 'anti_corruption_audit': {
      const recoveryB = round2(clamp(nation.gdpB * 0.0011, 1.5, 10.0));
      const nextRoster = roster.map((p) => {
        if (p.ministryId === null) return p;
        const loyShift = p.integrity < 55 ? -3 : 2;
        return {
          ...p,
          integrity: Math.round(clamp(p.integrity + 8, 1, 100)),
          loyalty: Math.round(clamp(p.loyalty + loyShift, 5, 100)),
        };
      });
      updatedNation = {
        ...updatedNation,
        treasuryB: round2(updatedNation.treasuryB + recoveryB),
        stabilityPct: round2(clamp(updatedNation.stabilityPct + 3, 0, 100)),
        unrestPct: round2(clamp(updatedNation.unrestPct - 1.5, 0, 100)),
        politicians: nextRoster,
      };
      newsCategory = 'economy';
      newsTitle = `Audit Anti-Corruzione: recuperati ${formatBillions(recoveryB)} per il bilancio pubblico`;
      newsBody = `I controlli straordinari su appalti e riscossione in ${nation.name} alzano l’integrità dei dicasteri (+8) e garantiscono un recupero netto immediato alle casse dello Stato.`;
      resultMsg = `Audit completato: +8 Integrità al Governo, +3 Stabilità e +${formatBillions(recoveryB)} recuperati in cassa.`;
      break;
    }

    case 'public_address': {
      const pm = roster.find((p) => p.ministryId === 'head_of_government');
      const charisma = pm ? pm.charisma : 62;
      const approvalBoost = round2(clamp(2.0 + ((charisma - 40) / 60) * 4.0, 1.5, 6.2));
      const unrestDrop = round2(clamp(2.5 + (charisma / 100) * 3.5, 2.5, 6.0));
      updatedNation = shiftAllSocialGroups(updatedNation, approvalBoost);
      updatedNation = {
        ...updatedNation,
        stabilityPct: round2(clamp(updatedNation.stabilityPct + 2, 0, 100)),
        unrestPct: round2(clamp(updatedNation.unrestPct - unrestDrop, 0, 100)),
      };
      newsTitle = `Discorso alla Nazione di ${pm ? fullName(pm) : nation.leaderTitle}: consenso in crescita`;
      newsBody = `L’intervento televisivo da ${nation.capital} convince l’opinione pubblica (+${approvalBoost.toFixed(1)}% consenso medio) e allenta le tensioni sociali (-${unrestDrop.toFixed(1)}).`;
      resultMsg = `Discorso alla Nazione riuscito! Consenso +${approvalBoost.toFixed(1)}% (Carisma ${charisma}/100) e tensioni -${unrestDrop.toFixed(1)}.`;
      break;
    }
  }

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: newsCategory,
    severity: 'info',
    title: newsTitle,
    body: newsBody,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: updatedNation },
      news: nextNews,
    },
    ok: true,
    message: resultMsg,
  };
}

// ============================================================================
// RESOLVE MINISTER SCANDAL
// ============================================================================

export function resolveMinisterScandal(
  state: WorldState,
  politicianId: string,
  choice: 'dismiss' | 'defend' | 'inquiry'
): { state: WorldState; ok: boolean; message: string } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica gestisce gli scandali ministeriali.',
    };
  }

  const roster = ensureNationPoliticians(nation);
  const target = roster.find((p) => p.id === politicianId);
  if (!target || !target.inScandal) {
    return {
      state,
      ok: false,
      message: 'Nessuno scandalo attivo trovato per questo esponente.',
    };
  }

  if (choice === 'dismiss') {
    if (target.ministryId === 'head_of_government') {
      return {
        state,
        ok: false,
        message:
          'Il Capo del Governo non può essere rimosso con un decreto ministeriale: avvia un’inchiesta istituzionale o difendi la linea politica.',
      };
    }
    const cost = 5;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente (servono ${cost} punti).`,
      };
    }

    const formerMinistry = target.ministryId ? MINISTRY_META[target.ministryId].label : 'Governo';
    const nextRoster = roster.map((p) =>
      p.id === target.id
        ? {
            ...p,
            ministryId: null,
            roleTitle: buildReserveRoleTitle(p, nation),
            loyalty: Math.round(clamp(p.loyalty - 20, 5, 100)),
            inScandal: false,
            scandalHeadline: undefined,
          }
        : p
    );

    let updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(clamp(nation.politicalCapital - cost, 0, 100)),
      stabilityPct: round2(clamp(nation.stabilityPct + 2, 0, 100)),
      unrestPct: round2(clamp(nation.unrestPct - 2, 0, 100)),
      politicians: nextRoster,
    };
    updatedNation = shiftAllSocialGroups(updatedNation, -2);

    const nextNews = prependCabinetNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'warning',
      title: `Scandalo chiuso con le dimissioni: ${fullName(target)} lascia ${formerMinistry}`,
      body: `Il Governo rimuove il ministro travolto dalle polemiche per tutelare la stabilità istituzionale (+2 Stabilità). Il dicastero è ora vacante.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news: nextNews,
      },
      ok: true,
      message: `${fullName(target)} rimosso dall’incarico: scandalo chiuso (+2 Stabilità, -2 Consenso, -5 CP).`,
    };
  }

  if (choice === 'defend') {
    const cost = 10;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente per fare quadrato (servono ${cost} punti).`,
      };
    }

    const nextRoster = roster.map((p) =>
      p.id === target.id
        ? {
            ...p,
            loyalty: Math.round(clamp(p.loyalty + 12, 5, 100)),
            integrity: Math.round(clamp(p.integrity - 10, 15, 100)),
            inScandal: false,
            scandalHeadline: undefined,
          }
        : p
    );

    let updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(clamp(nation.politicalCapital - cost, 0, 100)),
      stabilityPct: round2(clamp(nation.stabilityPct - 3, 0, 100)),
      unrestPct: round2(clamp(nation.unrestPct + 3, 0, 100)),
      politicians: nextRoster,
    };
    updatedNation = shiftAllSocialGroups(updatedNation, -5);

    const nextNews = prependCabinetNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'warning',
      title: `Il Governo fa quadrato su ${fullName(target)}: opposizione all’attacco`,
      body: `La maggioranza respinge le richieste di dimissioni e blinda il ministro (+12 Lealtà), ma la scelta costa caro in consenso (-5%) e stabilità (-3).`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news: nextNews,
      },
      ok: true,
      message: `Hai difeso ${fullName(target)}: resta in carica (+12 Lealtà), ma -5% Consenso e -3 Stabilità (-10 CP).`,
    };
  }

  // choice === 'inquiry'
  const cost = 8;
  const treasuryCostB = 1.5;
  if (nation.politicalCapital < cost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per la commissione d’inchiesta (servono ${cost} punti).`,
    };
  }
  if (nation.treasuryB - treasuryCostB < -30) {
    return {
      state,
      ok: false,
      message: `Fondi in cassa insufficienti per l’audit istituzionale (-${formatBillions(treasuryCostB)}).`,
    };
  }

  const nextRoster = roster.map((p) => {
    if (p.id === target.id) {
      return {
        ...p,
        loyalty: Math.round(clamp(p.loyalty - 14, 5, 100)),
        integrity: Math.round(clamp(p.integrity + 3, 1, 100)),
        inScandal: false,
        scandalHeadline: undefined,
      };
    }
    if (p.ministryId !== null) {
      return {
        ...p,
        integrity: Math.round(clamp(p.integrity + 2, 1, 100)),
      };
    }
    return p;
  });

  const updatedNation: Nation = {
    ...nation,
    politicalCapital: round2(clamp(nation.politicalCapital - cost, 0, 100)),
    treasuryB: round2(nation.treasuryB - treasuryCostB),
    stabilityPct: round2(clamp(nation.stabilityPct + 3, 0, 100)),
    unrestPct: round2(clamp(nation.unrestPct - 2, 0, 100)),
    politicians: nextRoster,
  };

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: 'politics',
    severity: 'info',
    title: `Inchiesta istituzionale chiude il caso ${fullName(target)}`,
    body: `L’audit indipendente ordinato da ${nation.capital} impone nuove regole di trasparenza (+3 Stabilità, +2 Integrità al Gabinetto), ridimensionando le polemiche.`,
    nationIso: nation.isoNum,
  });

  return {
    state: {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: updatedNation },
      news: nextNews,
    },
    ok: true,
    message: `Inchiesta istituzionale conclusa: scandalo chiuso, +3 Stabilità, +2 Integrità al Governo (-8 CP, -$1.5B).`,
  };
}

// ============================================================================
// BILATERAL MINISTERIAL MISSIONS
// ============================================================================

export function sendMinisterialMission(
  state: WorldState,
  targetIso: string,
  ministryId: 'foreign' | 'economy' | 'energy' | 'defense'
): { state: WorldState; ok: boolean; message: string } {
  const playerIso = state.playerNationIso;
  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo può inviare missioni ministeriali ufficiali all’estero.',
    };
  }
  if (targetIso === playerIso) {
    return {
      state,
      ok: false,
      message: 'Non puoi inviare una missione ministeriale estera nella tua stessa nazione.',
    };
  }

  const player = state.nations[playerIso];
  const target = state.nations[targetIso];
  if (!player || !target) {
    return { state, ok: false, message: 'Nazione di destinazione non trovata.' };
  }
  if (player.atWarWith.includes(targetIso)) {
    return {
      state,
      ok: false,
      message: `Impossibile inviare una delegazione ministeriale a ${target.capital}: sei in guerra con ${target.name}.`,
    };
  }

  const playerRoster = ensureNationPoliticians(player);
  const myMinister = playerRoster.find((p) => p.ministryId === ministryId);
  if (!myMinister) {
    return {
      state,
      ok: false,
      message: `Il dicastero ${MINISTRY_META[ministryId].label} è vacante: nomina prima un ministro prima di inviare una missione a ${target.capital}.`,
    };
  }

  const cooldownKey = `mission_${ministryId}`;
  const cooldownDays = 45;
  const lastMissionDay = player.lastCabinetActionDay?.[cooldownKey];
  if (lastMissionDay !== undefined && state.day - lastMissionDay < cooldownDays) {
    const remaining = cooldownDays - (state.day - lastMissionDay);
    return {
      state,
      ok: false,
      message: `La delegazione di ${MINISTRY_META[ministryId].shortLabel} è rientrata da poco: nuova missione disponibile tra ${remaining} giorni.`,
    };
  }

  const cpCost = 6;
  if (player.politicalCapital < cpCost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per la missione diplomatica (servono ${cpCost} punti).`,
    };
  }

  const targetRoster = ensureNationPoliticians(target);
  const counterpart =
    targetRoster.find((p) => p.ministryId === ministryId) ??
    targetRoster.find((p) => p.ministryId === 'head_of_government') ??
    targetRoster[0];

  const myScore = (myMinister.competence * 0.6 + myMinister.charisma * 0.4) / 100;
  const cpScore = counterpart
    ? (counterpart.competence * 0.6 + counterpart.charisma * 0.4) / 100
    : 0.65;

  let traitBonus = 0;
  if (ministryId === 'foreign' && myMinister.traits.includes('diplomatic_envoy')) traitBonus = 0.14;
  if (
    ministryId === 'economy' &&
    (myMinister.traits.includes('pragmatic_industrialist') || myMinister.traits.includes('fiscal_hawk'))
  ) {
    traitBonus = 0.12;
  }
  if (
    ministryId === 'energy' &&
    (myMinister.traits.includes('energy_technocrat') || myMinister.traits.includes('green_visionary'))
  ) {
    traitBonus = 0.14;
  }
  if (ministryId === 'defense' && myMinister.traits.includes('defense_architect')) {
    traitBonus = 0.14;
  }

  const synergy = clamp(0.65 * myScore + 0.35 * cpScore + traitBonus, 0.35, 1.0);
  const currentRel = player.relations[targetIso] ?? 0;
  const sharedAlliance = player.alliances.some((al) => target.alliances.includes(al));
  const isSanctioned =
    player.sanctionsAgainst.includes(targetIso) || player.sanctionedBy.includes(targetIso);

  let relGain = 6;
  let nextPlayer: Nation = {
    ...player,
    politicalCapital: round2(clamp(player.politicalCapital - cpCost, 0, 100)),
    lastCabinetActionDay: {
      ...(player.lastCabinetActionDay ?? {}),
      [cooldownKey]: state.day,
    },
    politicians: playerRoster.map((p) =>
      p.id === myMinister.id
        ? { ...p, loyalty: Math.round(clamp(p.loyalty + 3, 5, 100)) }
        : p
    ),
  };
  let nextTarget: Nation = { ...target };

  const myName = fullName(myMinister);
  const cpName = counterpart ? fullName(counterpart) : `l’omologo di ${target.name}`;

  let newsCategory: NewsItem['category'] = 'diplomacy';
  let newsTitle = '';
  let newsBody = '';
  let resultMsg = '';

  switch (ministryId) {
    case 'foreign': {
      relGain = Math.round(clamp(8 + synergy * 7, 8, 15));
      if (currentRel + relGain > 10) {
        nextPlayer.stabilityPct = round2(clamp(nextPlayer.stabilityPct + 1, 0, 100));
      }
      newsCategory = 'diplomacy';
      newsTitle = `Vertice Esteri ${player.capital}–${target.capital}: intesa tra ${myName} e ${cpName}`;
      newsBody = `Colloquio bilaterale di alto livello tra ${myName} (${player.name}) e ${cpName} (${target.name}): rafforzato il dialogo politico e la cooperazione internazionale (+${relGain} relazioni).`;
      resultMsg = `Missione Esteri riuscita con ${target.name}: ${myName} e ${cpName} firmano un memorandum d’intesa (+${relGain} relazioni).`;
      break;
    }

    case 'economy': {
      relGain = Math.round(clamp(5 + synergy * 4, 5, 9));
      const dividendB = round2(
        clamp(1.5 + (player.gdpB / 2200) * 1.6 * synergy + (target.gdpB > 1500 ? 0.45 : 0), 1.5, 4.0)
      );
      nextPlayer.treasuryB = round2(nextPlayer.treasuryB + dividendB);
      nextPlayer = shiftAllSocialGroups(nextPlayer, 0, { business: 1.5 });
      newsCategory = 'economy';
      newsTitle = `Missione economica a ${target.capital}: ${myName} e ${cpName} firmano commesse per ${formatBillions(dividendB)}`;
      newsBody = `I titolari dell’Economia di ${player.capital} e ${target.capital} sbloccano nuovi contratti industriali ed export bilaterali (+${formatBillions(dividendB)} in cassa, +${relGain} relazioni).`;
      resultMsg = `Missione Economia completata: ${myName} e ${cpName} sbloccano +${formatBillions(dividendB)} di dividendo export (+${relGain} relazioni).`;
      break;
    }

    case 'energy': {
      relGain = Math.round(clamp(5 + synergy * 4, 5, 9));
      const hasEnergySurplus =
        (target.resourceEndowment?.oilGas ?? 0) >= 1.1 ||
        target.energyReserveRatio >= 1.12 ||
        (target.resources?.oilGas?.netExport ?? 0) > 0 ||
        (target.resources?.energy?.netExport ?? 0) > 0;

      let energyDetail = '';
      if (hasEnergySurplus && !isSanctioned) {
        const priceRelief = round1(clamp(3 + synergy * 3, 3, 6));
        nextPlayer.electricityPriceIdx = round1(clamp(nextPlayer.electricityPriceIdx - priceRelief, 65, 420));
        nextPlayer.infrastructureQuality = round2(clamp(nextPlayer.infrastructureQuality + 0.8, 0, 100));
        if (currentRel + relGain >= 15 && !nextPlayer.energyPartners.includes(targetIso)) {
          nextPlayer.energyPartners = [...nextPlayer.energyPartners, targetIso];
          if (!nextTarget.energyPartners.includes(playerIso)) {
            nextTarget.energyPartners = [...nextTarget.energyPartners, playerIso];
          }
          energyDetail = ` Avviato partenariato energetico diretto e alleggerimento prezzi elettrici (-${priceRelief} pt).`;
        } else {
          energyDetail = ` Contratti spot di fornitura e interconnessioni riducono le tensioni elettriche (-${priceRelief} pt).`;
        }
      } else {
        nextPlayer.infrastructureQuality = round2(clamp(nextPlayer.infrastructureQuality + 0.8, 0, 100));
        nextPlayer = shiftAllSocialGroups(nextPlayer, 0, { greens: 1.5, business: 1.0 });
        energyDetail = ' Firmato protocollo congiunto su reti intelligenti e tecnologie rinnovabili (+0.8 Infrastrutture).';
      }

      newsCategory = 'energy';
      newsTitle = `Dossier Energia ${player.capital}–${target.capital}: accordo tra ${myName} e ${cpName}`;
      newsBody = `I ministri dell’Energia ${myName} (${player.name}) e ${cpName} (${target.name}) consolidano la sicurezza energetica bilaterale (+${relGain} relazioni).${energyDetail}`;
      resultMsg = `Missione Energia riuscita a ${target.capital}: +${relGain} relazioni.${energyDetail}`;
      break;
    }

    case 'defense': {
      const friendlyOrAllied = sharedAlliance || currentRel >= 10;
      relGain = friendlyOrAllied
        ? Math.round(clamp(5 + synergy * 5, 5, 10))
        : Math.round(clamp(4 + synergy * 2, 4, 6));
      const milGain = friendlyOrAllied && !isSanctioned ? 1.5 : 0.6;
      nextPlayer.militaryStrength = round2(clamp(nextPlayer.militaryStrength + milGain, 0, 100));

      newsCategory = 'diplomacy';
      newsTitle = friendlyOrAllied
        ? `Esercitazioni congiunte ${player.name}–${target.name}: intesa tra ${myName} e ${cpName}`
        : `Colloqui Difesa ${player.capital}–${target.capital} tra ${myName} e ${cpName}`;
      newsBody = friendlyOrAllied
        ? `I ministri della Difesa di ${player.capital} e ${target.capital} varano manovre congiunte e cooperazione industriale militare (+${milGain} Forza Militare, +${relGain} relazioni).`
        : `Aperto un canale tecnico tra gli stati maggiori di ${player.name} e ${target.name} per prevenire incidenti strategici (+${relGain} relazioni, +${milGain} Prontezza).`;
      resultMsg = friendlyOrAllied
        ? `Missione Difesa con ${target.name}: esercitazioni congiunte approvate da ${myName} e ${cpName} (+${relGain} relazioni, +${milGain} Forza Militare).`
        : `Missione Difesa con ${target.name}: canale di de-escalation aperto da ${myName} e ${cpName} (+${relGain} relazioni).`;
      break;
    }
  }

  const nextRel = Math.round(clamp(currentRel + relGain, -100, 100));
  nextPlayer = {
    ...nextPlayer,
    relations: { ...nextPlayer.relations, [targetIso]: nextRel },
  };
  nextTarget = {
    ...nextTarget,
    relations: { ...nextTarget.relations, [playerIso]: nextRel },
  };

  const nextNews = prependCabinetNews(state.news, {
    day: state.day,
    category: newsCategory,
    severity: 'info',
    title: newsTitle,
    body: newsBody,
    nationIso: targetIso,
  });

  return {
    state: {
      ...state,
      nations: {
        ...state.nations,
        [playerIso]: nextPlayer,
        [targetIso]: nextTarget,
      },
      news: nextNews,
    },
    ok: true,
    message: resultMsg,
  };
}

// ============================================================================
// MONTHLY CABINET SETTLEMENT (TENURE, LOYALTY DRIFT, RESIGNATIONS, SCANDALS)
// ============================================================================

const SCANDAL_HEADLINES: Record<MinistryId, string[]> = {
  head_of_government: [
    'Polemiche sui consulenti esterni di Palazzo Chigi e sugli incarichi fiduciari',
  ],
  economy: [
    'Fuga di bozze riservate della manovra finanziaria scatena tensioni in Borsa',
    'Conflitto di interessi contestato su un fondo di investimento partecipato da ex soci del ministro',
  ],
  foreign: [
    'Registrazione fuori onda imbarazzante durante un vertice diplomatico internazionale',
    'Spese di rappresentanza delle delegazioni estere sotto la lente della Corte dei Conti',
  ],
  defense: [
    'Indagine giornalistica su una commessa di forniture logistiche assegnata senza gara pubblica',
    'Dichiarazioni non concordate sulla postura militare accendono uno scontro tra alleati',
  ],
  interior: [
    'Scontro istituzionale sulla gestione dell’ordine pubblico dopo dure dichiarazioni televisive',
    'Fuga di dossier riservati dal dicastero solleva interrogazioni urgenti in Parlamento',
  ],
  energy: [
    'Inchiesta mediatica su concessioni energetiche e consulenze concesse a ex lobbisti del gas',
    'Ritardi contestati su una gara rinnovabili finiscono al centro del dibattito parlamentare',
  ],
  health: [
    'Polemica sugli appalti di forniture ospedaliere gestiti in procedura d’urgenza',
    'Nomine dirigenziali nelle aziende sanitarie contestate dalle opposizioni per favoritismo',
  ],
  justice: [
    'Intercettazioni e frizioni con l’ordine giudiziario accendono la bufera sul dicastero',
    'Emendamento notturno sulla trasparenza amministrativa scatena le critiche della stampa',
  ],
  intelligence: [
    'Violazione di protocolli su documenti classificati provoca l’allarme del comitato parlamentare',
    'Sospette fughe di notizie da uffici di sicurezza mettono in imbarazzo il vertice del comparto',
  ],
};

function computeCoalitionCenter(parties: PoliticalParty[]): {
  econ: number;
  social: number;
  green: number;
  coalitionIds: Set<string>;
} {
  let seatsSum = 0;
  let econ = 0;
  let social = 0;
  let green = 0;
  const coalitionIds = new Set<string>();

  for (let i = 0; i < parties.length; i++) {
    const p = parties[i];
    if (!p.inCoalition) continue;
    coalitionIds.add(p.id);
    const w = Math.max(1, p.seats);
    seatsSum += w;
    econ += p.econAxis * w;
    social += p.socialAxis * w;
    green += p.greenAxis * w;
  }

  if (seatsSum === 0) {
    return { econ: 0, social: 0, green: 0, coalitionIds };
  }
  return {
    econ: econ / seatsSum,
    social: social / seatsSum,
    green: green / seatsSum,
    coalitionIds,
  };
}

export function settleCabinetMonthly(
  nation: Nation,
  state: WorldState,
  nextDay: number,
  isPlayer: boolean
): { nation: Nation; newsItems: Array<Omit<NewsItem, 'id' | 'dateStr'>> } {
  const roster = ensureNationPoliticians(nation);
  const newsItems: Array<Omit<NewsItem, 'id' | 'dateStr'>> = [];
  const center = computeCoalitionCenter(nation.parties);

  const approvalDrift = clamp((nation.approvalPct - 48) * 0.055, -2.5, 2.0);
  let hasActiveScandal = false;

  const updatedRoster: Politician[] = roster.map((p) => {
    if (p.ministryId === null) return p;

    if (p.inScandal) {
      hasActiveScandal = true;
    }

    const de = p.econAxis - center.econ;
    const ds = p.socialAxis - center.social;
    const dg = p.greenAxis - center.green;
    const ideoDist = Math.sqrt(de * de + ds * ds + dg * dg);

    let loyDelta = approvalDrift;
    if (p.ministryId === 'head_of_government') {
      loyDelta = approvalDrift * 0.35 + 0.5;
    } else {
      if (ideoDist < 0.45) loyDelta += 0.6;
      else if (ideoDist > 0.95) loyDelta -= 1.3;

      if (p.partyId !== 'independent' && !center.coalitionIds.has(p.partyId)) {
        loyDelta -= 1.6;
      }
      if (p.inScandal) {
        loyDelta -= 3.0;
      }
      if (nation.unrestPct > 55) {
        loyDelta -= 0.8;
      }
    }

    const nextLoyalty = Math.round(clamp(p.loyalty + loyDelta, 5, 100));
    const nextTenure = p.tenureDays + 30;

    // Resignation in protest for extremely disloyal & ambitious non-PM ministers
    if (
      p.ministryId !== 'head_of_government' &&
      nextLoyalty < 18 &&
      p.ambition > 78
    ) {
      const mLabel = MINISTRY_META[p.ministryId].label;
      if (isPlayer || nation.isMajor) {
        newsItems.push({
          day: nextDay,
          category: 'politics',
          severity: 'warning',
          title: `Dimissioni clamorose a ${nation.capital}: ${fullName(p)} lascia ${MINISTRY_META[p.ministryId].shortLabel}`,
          body: `In aperto dissenso con la linea dell’esecutivo, ${fullName(p)} rimette il mandato al dicastero ${mLabel}. Il ministero resta vacante.`,
          nationIso: nation.isoNum,
        });
      }
      return {
        ...p,
        ministryId: null,
        roleTitle: buildReserveRoleTitle(p, nation),
        loyalty: nextLoyalty,
        tenureDays: nextTenure,
        inScandal: false,
        scandalHeadline: undefined,
      };
    }

    return {
      ...p,
      loyalty: nextLoyalty,
      tenureDays: nextTenure,
    };
  });

  // Deterministic controlled scandal trigger for player government (max 1 active scandal at a time)
  if (isPlayer && state.playerRole === 'government' && !hasActiveScandal) {
    const mods = computeCabinetModifiers({ ...nation, politicians: updatedRoster });
    for (let i = 0; i < updatedRoster.length; i++) {
      const p = updatedRoster[i];
      if (p.ministryId === null || p.ministryId === 'head_of_government') continue;

      const isControversial = p.traits.includes('controversial_figure');
      const isLowIntegrity = p.integrity < 55;
      if (!isControversial && !isLowIntegrity) continue;

      let chance = 0.045;
      if (isLowIntegrity) chance += (55 - p.integrity) * 0.0028;
      if (isControversial) chance += 0.045;
      chance *= clamp(1 - mods.scandalRiskReduction, 0.35, 1.45);
      chance = clamp(chance, 0.015, 0.16);

      const roll = deterministicUnit(`scandal:${nation.isoNum}:${nextDay}:${p.id}`);
      if (roll < chance) {
        const pool = SCANDAL_HEADLINES[p.ministryId];
        const headline =
          pool[hashDeterministic(`${nation.isoNum}:${nextDay}:${p.id}:hl`) % pool.length];
        updatedRoster[i] = {
          ...p,
          inScandal: true,
          scandalHeadline: headline,
        };
        newsItems.push({
          day: nextDay,
          category: 'politics',
          severity: 'warning',
          title: `Bufera sul Governo: caso ${fullName(p)} (${MINISTRY_META[p.ministryId].shortLabel})`,
          body: `${headline}. Puoi intervenire nel pannello Governo per revocare il ministro, difenderlo o aprire un’inchiesta istituzionale.`,
          nationIso: nation.isoNum,
        });
        break;
      }
    }
  }

  return {
    nation: {
      ...nation,
      politicians: updatedRoster,
    },
    newsItems,
  };
}

// ============================================================================
// REALIGN CABINET AFTER ELECTIONS
// ============================================================================

function scoreCandidateForMinistry(p: Politician, ministryId: MinistryId): number {
  let score = p.competence * 0.7 + p.integrity * 0.2 + p.loyalty * 0.1;
  if (ministryId === 'economy' && (p.traits.includes('fiscal_hawk') || p.traits.includes('pragmatic_industrialist'))) {
    score += 18;
  } else if (ministryId === 'foreign' && p.traits.includes('diplomatic_envoy')) {
    score += 18;
  } else if (ministryId === 'defense' && p.traits.includes('defense_architect')) {
    score += 18;
  } else if (ministryId === 'energy' && (p.traits.includes('energy_technocrat') || p.traits.includes('green_visionary'))) {
    score += 18;
  } else if (ministryId === 'health' && p.traits.includes('welfare_champion')) {
    score += 18;
  } else if (ministryId === 'justice' && p.traits.includes('reformist_jurist')) {
    score += 18;
  } else if (ministryId === 'intelligence' && p.traits.includes('spymaster')) {
    score += 20;
  } else if (ministryId === 'interior' && (p.traits.includes('iron_chancellor') || p.traits.includes('populist_tribune'))) {
    score += 14;
  }
  return score;
}

export function realignCabinetAfterElection(nation: Nation): Nation {
  const originalRoster = ensureNationPoliticians(nation);
  const coalitionParties = [...nation.parties]
    .filter((p) => p.inCoalition)
    .sort((a, b) => b.seats - a.seats);

  const leadParty = coalitionParties[0] ?? nation.parties[0] ?? null;
  const coalitionIds = new Set(coalitionParties.map((p) => p.id));

  // Clone roster so we never mutate input objects
  const roster: Politician[] = originalRoster.map((p) => ({ ...p }));
  const usedNames = new Set(roster.map((p) => fullName(p)));

  // 1. Appoint Head of Government from the largest governing coalition party
  const currentPm = roster.find((p) => p.ministryId === 'head_of_government') ?? null;
  let newPm: Politician | null = null;

  if (currentPm && leadParty && currentPm.partyId === leadParty.id) {
    // Continuity: incumbent PM leads the winning largest coalition party
    newPm = currentPm;
    newPm.loyalty = Math.max(88, newPm.loyalty);
    newPm.inScandal = false;
    newPm.scandalHeadline = undefined;
  } else if (leadParty) {
    const leadCandidates = roster
      .filter((p) => p.partyId === leadParty.id)
      .sort(
        (a, b) =>
          b.ambition * 0.4 + b.charisma * 0.35 + b.competence * 0.25 -
          (a.ambition * 0.4 + a.charisma * 0.35 + a.competence * 0.25)
      );

    if (leadCandidates.length > 0) {
      newPm = leadCandidates[0];
    } else {
      // Generate a fresh leader for the winning party if none existed in the roster
      newPm = generateProceduralPolitician({
        id: `pol_${nation.isoNum}_elec_pm_${leadParty.id}_${roster.length}`,
        isoNum: nation.isoNum,
        nationName: nation.name,
        capital: nation.capital,
        continent: nation.continent,
        leaderTitle: nation.leaderTitle,
        ministryId: 'head_of_government',
        party: leadParty,
        isMajor: nation.isMajor,
        usedNames,
        salt: 1200 + nation.nextElectionDay + roster.length * 19,
      });
      roster.push(newPm);
    }

    if (currentPm && currentPm.id !== newPm.id) {
      currentPm.ministryId = null;
      currentPm.roleTitle = buildReserveRoleTitle(currentPm, nation);
      currentPm.tenureDays = 0;
      currentPm.inScandal = false;
      currentPm.scandalHeadline = undefined;
    }

    newPm.ministryId = 'head_of_government';
    newPm.roleTitle = nation.leaderTitle || 'Capo del Governo';
    newPm.tenureDays = 0;
    newPm.loyalty = Math.max(90, newPm.loyalty);
    newPm.inScandal = false;
    newPm.scandalHeadline = undefined;
  }

  // 2. Return opposing-party incumbents (and any duplicate/non-coalition ministers) to reserve
  const filled = new Set<MinistryId>();
  if (newPm) {
    filled.add('head_of_government');
  }

  for (let i = 0; i < roster.length; i++) {
    const p = roster[i];
    if (p.ministryId === null || p.ministryId === 'head_of_government') continue;

    const eligible = p.partyId === 'independent' || coalitionIds.has(p.partyId);
    if (!eligible || filled.has(p.ministryId)) {
      p.ministryId = null;
      p.roleTitle = buildReserveRoleTitle(p, nation);
      p.inScandal = false;
      p.scandalHeadline = undefined;
    } else {
      filled.add(p.ministryId);
      p.loyalty = Math.round(clamp(p.loyalty + 6, 50, 96));
    }
  }

  // 3. Fill all vacant ministries from eligible reserve coalition/independent politicians,
  //    generating fresh coalition ministers if reserve depth runs out
  const reservePool = () =>
    roster.filter(
      (p) =>
        p.ministryId === null &&
        (p.partyId === 'independent' || coalitionIds.has(p.partyId))
    );

  for (let mIdx = 0; mIdx < MINISTRY_ORDER.length; mIdx++) {
    const mId = MINISTRY_ORDER[mIdx];
    if (filled.has(mId)) continue;

    const candidates = reservePool().sort(
      (a, b) => scoreCandidateForMinistry(b, mId) - scoreCandidateForMinistry(a, mId)
    );

    if (candidates.length > 0) {
      const chosen = candidates[0];
      chosen.ministryId = mId;
      chosen.roleTitle = buildMinistryRoleTitle(mId, nation.leaderTitle);
      chosen.tenureDays = 0;
      chosen.loyalty = Math.round(clamp(Math.max(chosen.loyalty, 74) + 6, 60, 95));
      chosen.inScandal = false;
      chosen.scandalHeadline = undefined;
      filled.add(mId);
    } else {
      const assignedParty =
        mId === 'intelligence'
          ? null
          : coalitionParties.length > 0
            ? coalitionParties[mIdx % coalitionParties.length]
            : leadParty;

      const freshMinister = generateProceduralPolitician({
        id: `pol_${nation.isoNum}_elec_${mId}_${nation.nextElectionDay}_${roster.length}`,
        isoNum: nation.isoNum,
        nationName: nation.name,
        capital: nation.capital,
        continent: nation.continent,
        leaderTitle: nation.leaderTitle,
        ministryId: mId,
        party: assignedParty,
        isMajor: nation.isMajor,
        usedNames,
        salt: 1500 + mIdx * 37 + nation.nextElectionDay,
        forceTechnocrat: assignedParty === null,
      });
      freshMinister.tenureDays = 0;
      roster.push(freshMinister);
      filled.add(mId);
    }
  }

  // Refresh reserve role titles so former ministers reflect their updated opposition/coalition status
  for (let i = 0; i < roster.length; i++) {
    const p = roster[i];
    if (p.ministryId === null && !p.roleTitle.includes('Segretaria') && !p.roleTitle.includes('Presidente')) {
      p.roleTitle = buildReserveRoleTitle(p, nation);
    }
  }

  return {
    ...nation,
    politicians: roster,
  };
}
