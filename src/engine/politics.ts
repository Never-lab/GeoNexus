import { LAWS } from '../data/laws';
import { computeCabinetModifiers, realignCabinetAfterElection } from './cabinet';
import {
  applyElectionToCareerAndCampaign,
  evaluateManifestoSynergy,
} from './campaign';
import { formatSimDate } from './constants';
import {
  LawDefinition,
  Nation,
  NewsItem,
  PlayerRole,
  PoliticalParty,
  SocialGroupId,
  SocialGroupState,
  VoteForecast,
  WorldState,
} from './types';

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

export function prependNews(
  news: NewsItem[],
  entry: Omit<NewsItem, 'id' | 'dateStr'> & { id?: string }
): NewsItem[] {
  const item: NewsItem = {
    id:
      entry.id ??
      `news_${entry.day}_${entry.category}_${Math.floor(Math.random() * 1e6)}`,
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

export function computeWeightedApproval(groups: SocialGroupState[]): number {
  if (!groups.length) return 50;
  let totalWeight = 0;
  let weightedSum = 0;
  for (const g of groups) {
    const w = Math.max(0.1, g.sharePct);
    totalWeight += w;
    weightedSum += g.approval * w;
  }
  return round2(clamp(weightedSum / totalWeight, 0, 100));
}

export function applyEuFederationMilestone(state: WorldState): WorldState {
  if (state.euFederated || state.euFederationProgress < 100) {
    return state;
  }

  const nextNations: Record<string, Nation> = { ...state.nations };
  for (const [iso, nation] of Object.entries(state.nations)) {
    if (!nation.alliances.includes('UE')) continue;

    const updatedGroups = nation.socialGroups.map((g) => {
      let delta = 4;
      if (g.id === 'youth') delta = 12;
      else if (g.id === 'business') delta = 12;
      else if (g.id === 'middleClass') delta = 8;
      else if (g.id === 'greens') delta = 7;
      else if (g.id === 'farmers') delta = -2;
      return {
        ...g,
        approval: round2(clamp(g.approval + delta, 0, 100)),
      };
    });

    const isPlayer = iso === state.playerNationIso;
    nextNations[iso] = {
      ...nation,
      gdpB: round2(nation.gdpB * 1.06),
      gdpGrowthPct: round2(clamp(nation.gdpGrowthPct + 1.2, -9, 11)),
      spreadBps: round2(Math.max(15, nation.spreadBps * 0.45)),
      stabilityPct: round2(clamp(nation.stabilityPct + 14, 0, 100)),
      unrestPct: round2(clamp(nation.unrestPct - 10, 0, 100)),
      treasuryB: round2(nation.treasuryB + (isPlayer ? 25 : 10)),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
    };
  }

  const player = nextNations[state.playerNationIso];
  const news = prependNews(state.news, {
    day: state.day,
    category: 'diplomacy',
    severity: 'critical',
    title: 'EVENTO STORICO: Proclamati gli Stati Uniti d’Europa!',
    body: `Grazie alla spinta diplomatica guidata da ${player?.name ?? 'Roma'}, l’Unione Europea completa l’integrazione politica, fiscale e di difesa: PIL in forte rialzo, crollo dello spread sovrano e nuova stabilità continentale.`,
    nationIso: state.playerNationIso,
  });

  return {
    ...state,
    euFederationProgress: 100,
    euFederated: true,
    nations: nextNations,
    news,
  };
}

export function forecastLawVote(
  nation: Nation,
  law: LawDefinition,
  concessionsBoost = 0
): VoteForecast {
  const catWeights = (() => {
    switch (law.category) {
      case 'energy':
        return { econ: 0.4, social: 0.15, green: 0.45 };
      case 'economy':
        return { econ: 0.6, social: 0.25, green: 0.15 };
      case 'social':
        return { econ: 0.45, social: 0.45, green: 0.1 };
      case 'institutions':
        return { econ: 0.35, social: 0.5, green: 0.15 };
      case 'diplomacy':
        return { econ: 0.25, social: 0.5, green: 0.25 };
    }
  })();

  // Weight each axis by both law category and how strongly polarized the bill is on that axis
  const rawWE = catWeights.econ * (0.35 + Math.abs(law.econAxis));
  const rawWS = catWeights.social * (0.35 + Math.abs(law.socialAxis));
  const rawWG = catWeights.green * (0.35 + Math.abs(law.greenAxis));
  const weightSum = rawWE + rawWS + rawWG || 1;
  const weights = {
    econ: rawWE / weightSum,
    social: rawWS / weightSum,
    green: rawWG / weightSum,
  };

  // Public sentiment resonance for this law weighted by social group share
  let totalShare = 0;
  let weightedPublicDelta = 0;
  for (const group of nation.socialGroups) {
    const share = Math.max(0.1, group.sharePct);
    totalShare += share;
    const delta = law.groupApprovalDelta[group.id] ?? 0;
    weightedPublicDelta += delta * share;
  }
  const avgPublicDelta = totalShare > 0 ? weightedPublicDelta / totalShare : 0;
  const publicMod = clamp(avgPublicDelta * 0.025, -0.22, 0.28);
  const cabVoteBonus =
    nation.politicians && nation.politicians.length > 0
      ? computeCabinetModifiers(nation).lawVoteBonus
      : 0;

  let yesSeats = 0;
  let noSeats = 0;
  let abstainSeats = 0;

  const partyVotes: VoteForecast['partyVotes'] = nation.parties.map((party) => {
    const econMatch = 1 - Math.abs(party.econAxis - law.econAxis);
    const socialMatch = 1 - Math.abs(party.socialAxis - law.socialAxis);
    const greenMatch = 1 - Math.abs(party.greenAxis - law.greenAxis);

    const ideologyMatch =
      econMatch * weights.econ +
      socialMatch * weights.social +
      greenMatch * weights.green;

    const ideologyScore = (ideologyMatch - 0.35) * 1.25;

    let coalitionMod = -0.48;
    if (party.isPlayerParty && party.inCoalition) {
      coalitionMod = 0.45;
    } else if (party.inCoalition) {
      coalitionMod = 0.28;
    }

    const score = round2(ideologyScore + coalitionMod + publicMod + concessionsBoost + cabVoteBonus);

    const factors: VoteForecast['partyVotes'][number]['factors'] = [
      { label: 'Ideologia', delta: round2(ideologyScore) },
      {
        label: party.inCoalition ? 'Coalizione' : 'Opposizione',
        delta: round2(coalitionMod),
      },
    ];
    if (Math.abs(publicMod) >= 0.01) {
      factors.push({ label: 'Opinione pubblica', delta: round2(publicMod) });
    }
    if (Math.abs(cabVoteBonus) >= 0.01) {
      factors.push({ label: 'Gabinetto', delta: round2(cabVoteBonus) });
    }
    if (concessionsBoost > 0) {
      factors.push({ label: 'Concessioni', delta: round2(concessionsBoost) });
    }

    let stance: 'yes' | 'no' | 'abstain';
    if (score >= 0.12) {
      stance = 'yes';
      yesSeats += party.seats;
    } else if (score <= -0.1) {
      stance = 'no';
      noSeats += party.seats;
    } else {
      stance = 'abstain';
      abstainSeats += party.seats;
    }

    const alignedFactors =
      stance === 'yes'
        ? factors.filter((f) => f.delta > 0)
        : stance === 'no'
          ? factors.filter((f) => f.delta < 0)
          : factors;
    const pool = alignedFactors.length > 0 ? alignedFactors : factors;
    const dominant = [...pool].sort((a, b) => Math.abs(b.delta) - Math.abs(a.delta))[0];
    const primaryReason = dominant
      ? `${dominant.label} (${dominant.delta >= 0 ? '+' : ''}${dominant.delta.toFixed(2)})`
      : 'Equilibrio in aula';

    return {
      partyId: party.id,
      partyName: party.name,
      shortName: party.shortName,
      color: party.color,
      seats: party.seats,
      stance,
      score,
      factors,
      primaryReason,
    };
  });

  const quorumMin = Math.ceil(nation.totalSeats * 0.45);
  const willPass = yesSeats > noSeats && yesSeats >= quorumMin;

  return {
    lawId: law.id,
    yesSeats,
    noSeats,
    abstainSeats,
    willPass,
    partyVotes,
  };
}

export function proposeLaw(
  state: WorldState,
  lawId: string,
  useConcessions = false
): { state: WorldState; passed: boolean; forecast: VoteForecast; message: string } {
  const nation = state.nations[state.playerNationIso];
  const law = LAWS.find((l) => l.id === lawId);

  if (!nation || !law) {
    const emptyForecast: VoteForecast = {
      lawId,
      yesSeats: 0,
      noSeats: 0,
      abstainSeats: 0,
      willPass: false,
      partyVotes: [],
    };
    return {
      state,
      passed: false,
      forecast: emptyForecast,
      message: 'Disegno di legge o nazione non trovato.',
    };
  }

  const concessionsBoost = useConcessions ? 0.25 : 0;
  const forecast = forecastLawVote(nation, law, concessionsBoost);

  if (state.playerRole !== 'government') {
    return {
      state,
      passed: false,
      forecast,
      message:
        'Sei all’opposizione: solo il Governo in carica può sottoporre leggi al voto del Parlamento.',
    };
  }

  if (nation.activeLawIds.includes(lawId)) {
    return {
      state,
      passed: false,
      forecast,
      message: `La legge "${law.title}" è già in vigore.`,
    };
  }

  if (law.exclusiveWith && law.exclusiveWith.length > 0) {
    const conflictId = law.exclusiveWith.find((ex) => nation.activeLawIds.includes(ex));
    if (conflictId) {
      const conflictLaw = LAWS.find((l) => l.id === conflictId);
      return {
        state,
        passed: false,
        forecast,
        message: `Incompatibile con la legge già approvata "${conflictLaw?.title ?? conflictId}".`,
      };
    }
  }

  if (law.requiresAlliance && !nation.alliances.includes(law.requiresAlliance)) {
    return {
      state,
      passed: false,
      forecast,
      message: `Questa riforma richiede l’appartenenza all’alleanza ${law.requiresAlliance}.`,
    };
  }

  const totalPoliticalCost = law.politicalCost + (useConcessions ? 10 : 0);
  if (nation.politicalCapital < totalPoliticalCost) {
    return {
      state,
      passed: false,
      forecast,
      message: `Capitale Politico insufficiente: servono ${totalPoliticalCost} punti (disponibili: ${Math.floor(nation.politicalCapital)}).`,
    };
  }

  if (!forecast.willPass) {
    const spentCost = Math.ceil(totalPoliticalCost * 0.5);
    const updatedGroups = nation.socialGroups.map((g) => ({
      ...g,
      approval: round2(clamp(g.approval - 1.5, 0, 100)),
    }));
    const updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(clamp(nation.politicalCapital - spentCost, 0, 100)),
      stabilityPct: round2(clamp(nation.stabilityPct - 3.5, 0, 100)),
      unrestPct: round2(clamp(nation.unrestPct + 2.5, 0, 100)),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
    };

    const nextNews = prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'warning',
      title: `Sconfitta in Parlamento: bocciata "${law.title}"`,
      body: `L’Aula respinge il provvedimento del Governo (${forecast.yesSeats} favorevoli, ${forecast.noSeats} contrari, ${forecast.abstainSeats} astenuti). La maggioranza perde compattezza e capitale politico.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news: nextNews,
      },
      passed: false,
      forecast,
      message: `Legge bocciata dal Parlamento (${forecast.yesSeats} Sì / ${forecast.noSeats} No). Persi ${spentCost} punti di Capitale Politico.`,
    };
  }

  // Law PASSED
  const treasuryDelta = (law.immediateTreasuryB ?? 0) + (useConcessions ? -3 : 0);
  const nextTreasury = round2(nation.treasuryB + treasuryDelta);
  let nextDebtToGdp = nation.debtToGdpPct;
  if (treasuryDelta < 0 && nextTreasury < 0) {
    const borrowedB = Math.min(-treasuryDelta, -nextTreasury);
    nextDebtToGdp = round2(
      clamp(nation.debtToGdpPct + (borrowedB / Math.max(1, nation.gdpB)) * 100, 0, 320)
    );
  } else if (treasuryDelta > 0 && nation.treasuryB < 0) {
    const repaidB = Math.min(treasuryDelta, -nation.treasuryB);
    nextDebtToGdp = round2(
      clamp(nation.debtToGdpPct - (repaidB / Math.max(1, nation.gdpB)) * 100, 0, 320)
    );
  }

  const updatedGroups = nation.socialGroups.map((g) => {
    const delta = law.groupApprovalDelta[g.id] ?? 0;
    return {
      ...g,
      approval: round2(clamp(g.approval + delta, 0, 100)),
    };
  });

  const nextMilitary =
    law.id === 'defense_modernization'
      ? round2(clamp(nation.militaryStrength + 10, 0, 100))
      : nation.militaryStrength;

  const updatedNation: Nation = {
    ...nation,
    activeLawIds: [...nation.activeLawIds, law.id],
    politicalCapital: round2(clamp(nation.politicalCapital - totalPoliticalCost, 0, 100)),
    treasuryB: nextTreasury,
    debtToGdpPct: nextDebtToGdp,
    stabilityPct: round2(clamp(nation.stabilityPct + (law.stabilityMod ?? 0), 0, 100)),
    healthcareQuality: round2(
      clamp(nation.healthcareQuality + (law.healthcareMod ?? 0), 0, 100)
    ),
    educationQuality: round2(
      clamp(nation.educationQuality + (law.researchMod ?? 0) * 0.4, 0, 100)
    ),
    militaryStrength: nextMilitary,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };

  let nextEuProgress = state.euFederationProgress;
  if (law.euUnityBoost && nation.alliances.includes('UE')) {
    nextEuProgress = round2(clamp(state.euFederationProgress + law.euUnityBoost, 0, 100));
  }

  const nextNews = prependNews(state.news, {
    day: state.day,
    category: 'politics',
    severity: 'info',
    title: `Approvata in Parlamento: ${law.title}`,
    body: `Il provvedimento passa con ${forecast.yesSeats} voti favorevoli contro ${forecast.noSeats} contrari${useConcessions ? ' grazie a emendamenti concordati in Aula' : ''}.`,
    nationIso: nation.isoNum,
  });

  let nextState: WorldState = {
    ...state,
    euFederationProgress: nextEuProgress,
    nations: { ...state.nations, [nation.isoNum]: updatedNation },
    news: nextNews,
  };

  if (nextEuProgress >= 100 && !nextState.euFederated) {
    nextState = applyEuFederationMilestone(nextState);
  }

  return {
    state: nextState,
    passed: true,
    forecast,
    message: `Legge "${law.title}" approvata (${forecast.yesSeats} Sì, ${forecast.noSeats} No)!`,
  };
}

function allocateSeatsHamilton(
  parties: PoliticalParty[],
  totalSeats: number,
  hasStabilityBonus: boolean
): number[] {
  if (parties.length === 0 || totalSeats <= 0) return [];
  const sumSupport = parties.reduce((acc, p) => acc + Math.max(0.1, p.supportPct), 0);

  // Optional modest majority bonus when electoral_stability law is enacted
  const bonusSeats = hasStabilityBonus ? Math.max(1, Math.round(totalSeats * 0.05)) : 0;
  const distributable = Math.max(parties.length, totalSeats - bonusSeats);

  const exact = parties.map((p) => (Math.max(0.1, p.supportPct) / sumSupport) * distributable);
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
    for (let i = 1; i < parties.length; i++) {
      if (parties[i].supportPct > parties[topIdx].supportPct) {
        topIdx = i;
      }
    }
    floors[topIdx] += bonusSeats;
  }

  // Guarantee exact sum === totalSeats
  let currentSum = floors.reduce((a, b) => a + b, 0);
  while (currentSum > totalSeats) {
    const idx = floors.findIndex((s) => s > 1);
    if (idx === -1) break;
    floors[idx] -= 1;
    currentSum -= 1;
  }
  while (currentSum < totalSeats) {
    floors[0] += 1;
    currentSum += 1;
  }

  return floors;
}

function partyIdeologyDistance(a: PoliticalParty, b: PoliticalParty): number {
  const de = a.econAxis - b.econAxis;
  const ds = a.socialAxis - b.socialAxis;
  const dg = a.greenAxis - b.greenAxis;
  return Math.sqrt(de * de + ds * ds + dg * dg);
}

export function runElection(
  state: WorldState,
  nationIso: string,
  wasSnapElection = false
): WorldState {
  const nation = state.nations[nationIso];
  if (!nation || nation.parties.length === 0) return state;

  const isPlayerNation = nationIso === state.playerNationIso;
  const groupMap = new Map<SocialGroupId, number>();
  for (const g of nation.socialGroups) {
    groupMap.set(g.id, g.approval);
  }
  const leftMood =
    (((groupMap.get('workers') ?? 50) + (groupMap.get('retirees') ?? 50)) / 2 - 50) * 0.04;
  const marketMood = ((groupMap.get('business') ?? 50) - 50) * 0.04;
  const greenMood =
    (((groupMap.get('greens') ?? 50) + (groupMap.get('youth') ?? 50)) / 2 - 50) * 0.04;

  // Government performance index: positive favors incumbents, negative swings to opposition
  const govPerf =
    (nation.approvalPct - 48) * 0.28 -
    Math.max(0, nation.inflationPct - 3.0) * 1.3 -
    Math.max(0, nation.unemploymentPct - 7.5) * 1.1 +
    (nation.gdpGrowthPct - 1.2) * 1.5 -
    Math.max(0, nation.unrestPct - 35) * 0.16;

  // Campaign propaganda bonus for player party on Election Day
  let playerCampaignBoost = 0;
  if (isPlayerNation && state.campaign && state.career) {
    const playerPartyObj = nation.parties.find((p) => p.isPlayerParty);
    const synergy = evaluateManifestoSynergy(
      nation,
      playerPartyObj,
      state.campaign.selectedPlanks
    );
    playerCampaignBoost = clamp(
      state.campaign.momentum * 0.24 +
        synergy.weightedAppeal * 0.55 * (synergy.coherencePct / 100) +
        (state.career.credibility - 65) * 0.06,
      -5,
      11
    );
  }

  // Deterministic subtle noise seeded by day & party index so results feel organic yet stable
  const rawSupports = nation.parties.map((party, idx) => {
    const perfSwing = party.inCoalition ? govPerf * 0.5 : -govPerf * 0.42;
    const moodSwing =
      party.econAxis < 0
        ? leftMood * Math.abs(party.econAxis)
        : marketMood * Math.abs(party.econAxis);
    const greenSwing = greenMood * party.greenAxis;
    const microShift = Math.sin((state.day + 17) * (idx + 1) * 0.73) * 1.1;
    const campaignSwing = isPlayerNation && party.isPlayerParty ? playerCampaignBoost : 0;
    return clamp(
      party.supportPct + perfSwing + moodSwing + greenSwing + microShift + campaignSwing,
      3,
      64
    );
  });

  const rawTotal = rawSupports.reduce((a, b) => a + b, 0);
  const normalizedSupports = rawSupports.map((s) => round2((s / rawTotal) * 100));

  // Fix rounding drift on largest party so supports sum cleanly to 100
  const supportDiff = round2(100 - normalizedSupports.reduce((a, b) => a + b, 0));
  if (normalizedSupports.length > 0) {
    normalizedSupports[0] = round2(normalizedSupports[0] + supportDiff);
  }

  const prelimParties: PoliticalParty[] = nation.parties.map((p, idx) => ({
    ...p,
    supportPct: normalizedSupports[idx],
  }));

  const hasStabilityBonus = nation.activeLawIds.includes('electoral_stability');
  const allocatedSeats = allocateSeatsHamilton(
    prelimParties,
    nation.totalSeats,
    hasStabilityBonus
  );

  const withSeats: PoliticalParty[] = prelimParties.map((p, idx) => ({
    ...p,
    seats: allocatedSeats[idx],
  }));

  const majorityNeeded = Math.floor(nation.totalSeats / 2) + 1;
  const incumbentSeats = withSeats
    .filter((p) => p.inCoalition)
    .reduce((acc, p) => acc + p.seats, 0);

  let finalParties: PoliticalParty[];
  if (incumbentSeats >= majorityNeeded) {
    // Incumbent coalition keeps parliamentary majority
    finalParties = withSeats;
  } else {
    // Build a new majority coalition led by the strongest opposition party (or overall leader)
    const oppositionParties = withSeats
      .filter((p) => !p.inCoalition)
      .sort((a, b) => b.seats - a.seats);
    const allSorted = [...withSeats].sort((a, b) => b.seats - a.seats);
    const anchor = oppositionParties[0] ?? allSorted[0];

    const chosenIds = new Set<string>([anchor.id]);
    let coalitionSeats = anchor.seats;

    const candidates = withSeats
      .filter((p) => p.id !== anchor.id)
      .sort((a, b) => {
        const distA = partyIdeologyDistance(anchor, a) - (a.inCoalition ? -0.35 : 0.25);
        const distB = partyIdeologyDistance(anchor, b) - (b.inCoalition ? -0.35 : 0.25);
        return distA - distB;
      });

    for (const cand of candidates) {
      if (coalitionSeats >= majorityNeeded) break;
      chosenIds.add(cand.id);
      coalitionSeats += cand.seats;
    }

    finalParties = withSeats.map((p) => ({
      ...p,
      inCoalition: chosenIds.has(p.id),
    }));
  }

  const cycleDays = Math.max(365, nation.electionCycleDays || 1460);
  const isPlayer = nationIso === state.playerNationIso;
  const playerParty = finalParties.find((p) => p.isPlayerParty);
  const nextRole: PlayerRole = isPlayer
    ? playerParty?.inCoalition
      ? 'government'
      : 'opposition'
    : state.playerRole;

  const winningNames = finalParties
    .filter((p) => p.inCoalition)
    .sort((a, b) => b.seats - a.seats)
    .map((p) => `${p.shortName} (${p.seats})`)
    .join(' + ');

  const nextPoliticalCapital =
    isPlayer && nextRole === 'government' && state.playerRole === 'opposition'
      ? Math.max(nation.politicalCapital, 55)
      : nation.politicalCapital;

  const baseUpdatedNation: Nation = {
    ...nation,
    parties: finalParties,
    nextElectionDay: state.day + cycleDays,
    stabilityPct: round2(clamp(nation.stabilityPct + 5, 0, 100)),
    unrestPct: round2(clamp(nation.unrestPct - 8, 0, 100)),
    politicalCapital: round2(nextPoliticalCapital),
  };
  let updatedNation: Nation =
    baseUpdatedNation.politicians && baseUpdatedNation.politicians.length > 0
      ? realignCabinetAfterElection(baseUpdatedNation)
      : baseUpdatedNation;

  let nextCareer = state.career;
  let nextCampaign = state.campaign;
  let nextPendingElectionResult = state.pendingElectionResult ?? null;
  let nextPaused = state.paused;

  if (isPlayer) {
    const careerApplied = applyElectionToCareerAndCampaign(
      state,
      nation,
      updatedNation,
      state.playerRole,
      nextRole,
      wasSnapElection
    );
    updatedNation = careerApplied.nation;
    nextCareer = careerApplied.career;
    nextCampaign = careerApplied.campaign;
    nextPendingElectionResult = careerApplied.report;
    nextPaused = true;
  }

  let nextNews = state.news;
  if (isPlayer) {
    const playerWon = nextRole === 'government';
    nextNews = prependNews(nextNews, {
      day: state.day,
      category: 'politics',
      severity: playerWon ? 'info' : 'critical',
      title: playerWon
        ? `Elezioni in ${nation.name}: la coalizione conquista la maggioranza!`
        : `Svolta Elettorale in ${nation.name}: passi all’Opposizione`,
      body: playerWon
        ? `Le urne premiano la coalizione ${winningNames}. Guidi il nuovo Governo per la legislatura.`
        : `Nuova maggioranza parlamentare formata da ${winningNames}. Il tuo partito (${playerParty?.shortName ?? 'Tuo Partito'}) guiderà l’opposizione in Parlamento.`,
      nationIso,
    });
  } else if (nation.isMajor) {
    nextNews = prependNews(nextNews, {
      day: state.day,
      category: 'politics',
      severity: 'info',
      title: `Elezioni Generali in ${nation.name}`,
      body: `Nuovo equilibrio parlamentare a ${nation.capital}: maggioranza guidata da ${winningNames}.`,
      nationIso,
    });
  }

  return {
    ...state,
    paused: nextPaused,
    playerRole: nextRole,
    nations: {
      ...state.nations,
      [nationIso]: updatedNation,
    },
    career: nextCareer,
    campaign: nextCampaign,
    pendingElectionResult: nextPendingElectionResult,
    news: nextNews,
  };
}

export function performOppositionAction(
  state: WorldState,
  action: 'rally' | 'no_confidence' | 'media_campaign' | 'shadow_budget' | 'obstruction'
): { state: WorldState; message: string; ok: boolean } {
  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { state, ok: false, message: 'Nazione del giocatore non trovata.' };
  }

  if (state.playerRole !== 'opposition') {
    return {
      state,
      ok: false,
      message: 'Questa azione è disponibile soltanto quando sei all’opposizione.',
    };
  }

  const playerParty = nation.parties.find((p) => p.isPlayerParty);
  if (!playerParty) {
    return { state, ok: false, message: 'Partito del giocatore non trovato in Parlamento.' };
  }

  const boostPartySupport = (
    parties: PoliticalParty[],
    playerDelta: number,
    alliesDelta = 0
  ): PoliticalParty[] => {
    const adjusted = parties.map((p) => {
      if (p.isPlayerParty) {
        return { ...p, supportPct: clamp(p.supportPct + playerDelta, 3, 65) };
      }
      if (!p.inCoalition && alliesDelta !== 0) {
        return { ...p, supportPct: clamp(p.supportPct + alliesDelta, 3, 60) };
      }
      if (p.inCoalition) {
        return { ...p, supportPct: clamp(p.supportPct - playerDelta * 0.45, 3, 60) };
      }
      return p;
    });
    const sum = adjusted.reduce((acc, p) => acc + p.supportPct, 0);
    return adjusted.map((p) => ({ ...p, supportPct: round2((p.supportPct / sum) * 100) }));
  };

  if (action === 'rally') {
    const cost = 10;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente (servono ${cost} punti).`,
      };
    }

    const updatedGroups = nation.socialGroups.map((g) => {
      const delta = g.id === 'workers' || g.id === 'youth' ? -4 : -2;
      return { ...g, approval: round2(clamp(g.approval + delta, 0, 100)) };
    });

    const updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(nation.politicalCapital - cost),
      parties: boostPartySupport(nation.parties, 3.5),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
      unrestPct: round2(clamp(nation.unrestPct + 3.5, 0, 100)),
      stabilityPct: round2(clamp(nation.stabilityPct - 2.5, 0, 100)),
    };

    const news = prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'info',
      title: `Grande manifestazione dell’opposizione a ${nation.capital}`,
      body: `Il comizio di ${playerParty.name} riempie le piazze e spinge il partito nei sondaggi mentre cala il consenso del Governo.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news,
      },
      ok: true,
      message: `Manifestazione riuscita! Consenso di ${playerParty.shortName} in salita e pressione sul Governo.`,
    };
  }

  if (action === 'media_campaign') {
    const cost = 12;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente (servono ${cost} punti).`,
      };
    }

    const updatedGroups = nation.socialGroups.map((g) => ({
      ...g,
      approval: round2(clamp(g.approval - 4.5, 0, 100)),
    }));

    const updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(nation.politicalCapital - cost),
      parties: boostPartySupport(nation.parties, 2.6, 0.8),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
      stabilityPct: round2(clamp(nation.stabilityPct - 4.5, 0, 100)),
    };

    const news = prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'warning',
      title: `Campagna mediatica dell’opposizione: Governo sotto pressione`,
      body: `L’inchiesta lanciata da ${playerParty.name} mette in difficoltà la maggioranza su bollette e conti pubblici.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news,
      },
      ok: true,
      message: `Campagna mediatica efficace! Il consenso del Governo scende e la stabilità della maggioranza vacilla.`,
    };
  }

  if (action === 'shadow_budget') {
    const cost = 14;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente (servono ${cost} punti).`,
      };
    }

    const updatedGroups = nation.socialGroups.map((g) => {
      const delta = g.id === 'middleClass' || g.id === 'business' ? -3.5 : -2;
      return { ...g, approval: round2(clamp(g.approval + delta, 0, 100)) };
    });

    const updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(nation.politicalCapital - cost),
      parties: boostPartySupport(nation.parties, 4.4),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
      stabilityPct: round2(clamp(nation.stabilityPct - 2.5, 0, 100)),
    };

    const news = prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'info',
      title: `Contro-Manovra presentata da ${playerParty.name}`,
      body: `Il Governo Ombra illustra un piano economico alternativo convincente per ceto medio e imprese, guadagnando terreno nei sondaggi.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news,
      },
      ok: true,
      message: `Contro-Manovra presentata! Forte balzo nei sondaggi per ${playerParty.shortName}.`,
    };
  }

  if (action === 'obstruction') {
    const cost = 10;
    if (nation.politicalCapital < cost) {
      return {
        state,
        ok: false,
        message: `Capitale Politico insufficiente per l’ostruzionismo (servono ${cost} punti).`,
      };
    }

    const updatedGroups = nation.socialGroups.map((g) => ({
      ...g,
      approval: round2(clamp(g.approval - 2.5, 0, 100)),
    }));

    const updatedNation: Nation = {
      ...nation,
      politicalCapital: round2(nation.politicalCapital - cost),
      parties: boostPartySupport(nation.parties, 1.8, 0.9),
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
      stabilityPct: round2(clamp(nation.stabilityPct - 4.5, 0, 100)),
      unrestPct: round2(clamp(nation.unrestPct + 2.5, 0, 100)),
    };

    const news = prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'warning',
      title: `Ostruzionismo in Aula a ${nation.capital}: lavori parlamentari rallentati`,
      body: `Centinaia di emendamenti presentati da ${playerParty.name} mettono in difficoltà la maggioranza, erodendo la tenuta dell’esecutivo.`,
      nationIso: nation.isoNum,
    });

    return {
      state: {
        ...state,
        nations: { ...state.nations, [nation.isoNum]: updatedNation },
        news,
      },
      ok: true,
      message: `Ostruzionismo efficace! La maggioranza perde stabilità (-4.5%) e consenso in Aula.`,
    };
  }

  // 'no_confidence' — Mozione di Sfiducia
  const cost = 20;
  if (nation.politicalCapital < cost) {
    return {
      state,
      ok: false,
      message: `Capitale Politico insufficiente per la Mozione di Sfiducia (servono ${cost} punti).`,
    };
  }

  const canTopple = nation.approvalPct < 42 || nation.stabilityPct < 45;
  if (!canTopple) {
    return {
      state,
      ok: false,
      message: `La maggioranza regge ancora (Consenso Governo ${nation.approvalPct.toFixed(1)}% >= 42%, Stabilità ${nation.stabilityPct.toFixed(1)}% >= 45%). Indebolisci prima il Governo!`,
    };
  }

  const preElectionNation: Nation = {
    ...nation,
    politicalCapital: round2(nation.politicalCapital - cost),
    stabilityPct: round2(clamp(nation.stabilityPct - 6, 0, 100)),
  };

  const preElectionState: WorldState = {
    ...state,
    nations: { ...state.nations, [nation.isoNum]: preElectionNation },
    news: prependNews(state.news, {
      day: state.day,
      category: 'politics',
      severity: 'critical',
      title: `CADE IL GOVERNO! Approvata la Mozione di Sfiducia in ${nation.name}`,
      body: `Su iniziativa di ${playerParty.name}, il Parlamento sfiducia l’esecutivo in crisi. Convocate elezioni anticipate immediate!`,
      nationIso: nation.isoNum,
    }),
  };

  const postElectionState = runElection(preElectionState, nation.isoNum, true);
  const wonBack = postElectionState.playerRole === 'government';

  return {
    state: postElectionState,
    ok: true,
    message: wonBack
      ? 'Mozione di Sfiducia approvata! Hai vinto le elezioni anticipate e sei tornato al Governo!'
      : 'Mozione di Sfiducia approvata e nuove elezioni tenute, ma la tua coalizione non ha ancora raggiunto la maggioranza assoluta.',
  };
}
