import {
  BUDGET_ORDER,
  COUNTER_INTEL_POSTURE_CONFIGS,
  COVERT_OPERATIONS,
  COVERT_OP_ORDER,
  DOSSIER_TIER_LABELS_IT,
  FICTIONAL_OPERATIVE_NAMES,
  INTEL_BUDGET_CONFIGS,
  MAJOR_INTELLIGENCE_AGENCIES,
  OperativeCultureKey,
  POSTURE_ORDER,
  SPECIALTY_LABELS_IT,
} from '../data/intelligenceAgencies';
import { ensureNationPoliticians, getCabinetMap, getHeadOfGovernment } from '../data/politicians';
import { formatSimDate } from './constants';
import { computeWeightedApproval, prependNews } from './politics';
import { RESEARCH_NODES } from './systems';
import {
  AgentNetwork,
  CounterIntelPosture,
  CovertOpType,
  CovertOperation,
  DossierTier,
  IntelBudgetLevel,
  IntelligenceAgencyState,
  IntelligenceAgent,
  IntelligenceIncident,
  IntelligenceSpecialty,
  IntelligenceWorldState,
  Nation,
  NewsItem,
  Politician,
  ResearchNodeId,
  SecretDossier,
  WarRecord,
  WorldState,
} from './types';
import { defaultForces } from './war';

// ============================================================================
// DETERMINISTIC HELPERS & PUBLIC TYPES
// ============================================================================

export interface IntelligenceRollOptions {
  /** Percentage roll in [0, 100) used for operation success or sweep detection. */
  rollOverride?: number;
  /** Optional explicit percentage roll in [0, 100) used for operation detection. */
  detectionRollOverride?: number;
  /** Optional specific agent ID to assign to an operation. */
  agentId?: string;
}

export interface IntelligenceActionResult {
  state: WorldState;
  ok: boolean;
  message: string;
}

export interface CovertOpPreview {
  opType: CovertOpType;
  canLaunch: boolean;
  reason?: string;
  successPct: number;
  detectionPct: number;
  costIP: number;
  costB: number;
  costCP: number;
  durationDays: number;
}

export interface IntelWarningStatus {
  hasWarning: boolean;
  compromisedNetworks: number;
  recentHostileIncidents: number;
  readyCompromatCount: number;
  activeSabotage: boolean;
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

export function deterministicHash(seed: string): number {
  let h = 2166136261;
  for (let i = 0; i < seed.length; i++) {
    h ^= seed.charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return h >>> 0;
}

/**
 * Returns a deterministic percentage roll in [0, 100) for repeatable tests and gameplay.
 */
export function deterministicRoll(seed: string): number {
  const h = deterministicHash(seed);
  return Math.round(((h % 10000) / 100) * 100) / 100;
}

function seededInt(seed: string, min: number, max: number): number {
  if (max <= min) return min;
  return min + (deterministicHash(seed) % (max - min + 1));
}

function resolveRolls(
  seed: string,
  options?: IntelligenceRollOptions
): { successRoll: number; detectionRoll: number } {
  const successRoll =
    options?.rollOverride !== undefined
      ? clamp(options.rollOverride, 0, 99.99)
      : deterministicRoll(`${seed}:success`);
  const detectionRoll =
    options?.detectionRollOverride !== undefined
      ? clamp(options.detectionRollOverride, 0, 99.99)
      : options?.rollOverride !== undefined
        ? clamp(100 - options.rollOverride, 0, 99.99)
        : deterministicRoll(`${seed}:detect`);
  return { successRoll, detectionRoll };
}

function resolveCultureKey(nation: Nation): OperativeCultureKey {
  const bp = MAJOR_INTELLIGENCE_AGENCIES[nation.isoNum];
  if (bp) return bp.cultureKey;
  if (nation.continent === 'Europa') return 'europe_central';
  if (nation.continent === 'Asia') return 'east_asia';
  if (nation.continent === 'Americhe') return 'hispanic';
  return 'africa';
}

function shiftNationApproval(nation: Nation, delta: number): Nation {
  if (!nation.socialGroups || nation.socialGroups.length === 0) {
    return {
      ...nation,
      approvalPct: round2(clamp(nation.approvalPct + delta, 0, 100)),
    };
  }
  const updatedGroups = nation.socialGroups.map((g) => ({
    ...g,
    approval: round2(clamp(g.approval + delta, 0, 100)),
  }));
  return {
    ...nation,
    socialGroups: updatedGroups,
    approvalPct: computeWeightedApproval(updatedGroups),
  };
}

function adjustBilateralRelations(
  nations: Record<string, Nation>,
  isoA: string,
  isoB: string,
  delta: number
): void {
  const a = nations[isoA];
  const b = nations[isoB];
  if (a) {
    const cur = a.relations[isoB] ?? 0;
    nations[isoA] = {
      ...a,
      relations: { ...a.relations, [isoB]: Math.round(clamp(cur + delta, -100, 100)) },
    };
  }
  if (b) {
    const cur = b.relations[isoA] ?? 0;
    nations[isoB] = {
      ...b,
      relations: { ...b.relations, [isoA]: Math.round(clamp(cur + delta, -100, 100)) },
    };
  }
}

function pushIncident(
  incidents: IntelligenceIncident[],
  incident: Omit<IntelligenceIncident, 'id' | 'dateStr'> & { id?: string }
): IntelligenceIncident[] {
  const hash = deterministicHash(
    `${incident.day}:${incident.targetIso}:${incident.opType}:${incident.outcome}:${incidents.length}`
  );
  const entry: IntelligenceIncident = {
    id: incident.id ?? `inc_${incident.day}_${hash}`,
    day: incident.day,
    dateStr: formatSimDate(incident.day),
    actorIso: incident.attributed ? incident.actorIso : undefined,
    targetIso: incident.targetIso,
    opType: incident.opType,
    outcome: incident.outcome,
    attributed: incident.attributed,
    headline: incident.headline,
    detail: incident.detail,
  };
  return [entry, ...incidents].slice(0, 60);
}

function pushIntelNews(
  news: NewsItem[],
  day: number,
  severity: NewsItem['severity'],
  title: string,
  body: string,
  nationIso?: string
): NewsItem[] {
  const hash = deterministicHash(`${day}:intel:${title}:${news.length}`);
  return prependNews(news, {
    id: `news_intel_${day}_${hash}`,
    day,
    category: 'intelligence',
    severity,
    title,
    body,
    nationIso,
  });
}

// ============================================================================
// READ & TELEMETRY HELPERS (EXPOSED FOR ENGINE & UI)
// ============================================================================

export function getDossierTier(intelLevel: number): DossierTier {
  if (intelLevel >= 80) return 'compromat';
  if (intelLevel >= 50) return 'detailed';
  if (intelLevel >= 25) return 'basic';
  return 'none';
}

export function getAgencyDirector(nation: Nation): Politician | null {
  return getCabinetMap(nation).intelligence;
}

export function computeCounterIntelDefense(state: WorldState, targetIso: string): number {
  const target = state.nations[targetIso];
  if (!target) return 25;

  if (!target.isMajor) {
    return round2(
      clamp(25 + target.budget.security * 6 + target.stabilityPct * 0.25, 15, 75)
    );
  }

  const agency = state.intelligence?.agencies[targetIso];
  const director = getAgencyDirector(target);
  const budgetBonus =
    agency?.budgetLevel === 'wartime'
      ? 14
      : agency?.budgetLevel === 'expanded'
        ? 8
        : agency?.budgetLevel === 'minimal'
          ? -5
          : 0;
  const postureBonus = agency
    ? COUNTER_INTEL_POSTURE_CONFIGS[agency.counterIntelPosture].detectionBonusPct
    : 0;
  const directorBonus = director ? (director.competence - 55) * 0.2 : 0;
  const spymasterBonus = director?.traits.includes('spymaster') ? 10 : 0;
  const specialtyBonus = agency?.specialty === 'counterintel' ? 8 : 0;

  return round2(
    clamp(
      25 +
        target.budget.security * 5 +
        target.stabilityPct * 0.18 +
        budgetBonus +
        postureBonus +
        directorBonus +
        spymasterBonus +
        specialtyBonus,
      15,
      95
    )
  );
}

function opMatchesSpecialty(
  specialty: IntelligenceSpecialty,
  opType: CovertOpType
): boolean {
  if (specialty === 'humint') {
    return opType === 'infiltrate_network' || opType === 'leak_compromat';
  }
  if (specialty === 'sigint') {
    return opType === 'extract_dossier' || opType === 'industrial_cyber_sabotage';
  }
  if (specialty === 'sabotage') {
    return (
      opType === 'grid_sabotage' ||
      opType === 'military_sabotage' ||
      opType === 'industrial_cyber_sabotage'
    );
  }
  return opType === 'disinformation_unrest' || opType === 'extract_dossier';
}

export function computeCovertOpPreview(
  state: WorldState,
  actorIso: string,
  targetIso: string,
  opType: CovertOpType,
  agentId?: string
): CovertOpPreview {
  const bp = COVERT_OPERATIONS[opType];
  const actor = state.nations[actorIso];
  const target = state.nations[targetIso];
  const agency = state.intelligence?.agencies[actorIso];

  if (!actor || !actor.isMajor || !agency) {
    return {
      opType,
      canLaunch: false,
      reason: 'Solo le Grandi Potenze dispongono di servizi segreti operativi.',
      successPct: bp.baseSuccessPct,
      detectionPct: bp.baseDetectionPct,
      costIP: bp.intelPointsCost,
      costB: bp.treasuryCostB,
      costCP: bp.politicalCost,
      durationDays: bp.durationDays,
    };
  }

  const network = agency.networks[targetIso];
  const dossier = agency.dossiers[targetIso];
  const resolvedAgentId = agentId ?? network?.assignedAgentId;
  const agent = resolvedAgentId
    ? agency.agents.find((a) => a.id === resolvedAgentId && a.status !== 'arrested')
    : undefined;

  const director = getAgencyDirector(actor);
  const budgetCfg = INTEL_BUDGET_CONFIGS[agency.budgetLevel];
  const targetDefense = target ? computeCounterIntelDefense(state, targetIso) : 40;

  const specialtyBonus = opMatchesSpecialty(agency.specialty, opType) ? 8 : 0;
  const directorSkill = director
    ? (director.competence - 55) * 0.16 + (director.traits.includes('spymaster') ? 5 : 0)
    : 0;
  const agentSkill = agent ? (agent.skill - 50) * 0.35 : 0;
  const infilBonus = network ? Math.min(12, network.infiltration * 0.15) : 0;

  const successPct = round1(
    clamp(
      bp.baseSuccessPct +
        budgetCfg.opBonusPct +
        specialtyBonus +
        directorSkill +
        agentSkill +
        infilBonus -
        (targetDefense - 45) * 0.38,
      12,
      95
    )
  );

  const coverReduction = network ? (network.cover - 50) * 0.22 : 0;
  const agentStealth = agent ? (agent.stealth - 50) * 0.25 : 0;
  const directorStealth = director?.traits.includes('spymaster') ? 4 : 0;

  const detectionPct = round1(
    clamp(
      bp.baseDetectionPct +
        (targetDefense - 40) * 0.35 -
        coverReduction -
        agentStealth -
        directorStealth -
        (agency.specialty === 'counterintel' ? 3 : 0),
      5,
      85
    )
  );

  let reason: string | undefined;
  const maxConcurrent = budgetCfg.maxConcurrentOps;
  const runningCount = agency.activeOperations.filter((op) => op.status === 'running').length;
  const cooldownReady = agency.opCooldowns[`${opType}:${targetIso}`] ?? 0;

  if (actorIso === targetIso) {
    reason = 'Non puoi avviare operazioni coperte contro la tua stessa nazione.';
  } else if (actor.occupation === 'annexed') {
    reason = `${actor.name} è annesso e non dispone di sovranità operativa.`;
  } else if (!target || target.occupation === 'annexed') {
    reason = 'Nazione bersaglio non valida o già annessa.';
  } else if (actorIso === state.playerNationIso && state.playerRole !== 'government') {
    reason = 'Sei all’opposizione: solo il Governo dirige le operazioni coperte.';
  } else if (runningCount >= maxConcurrent) {
    reason = `Capacità operativa satura (${runningCount}/${maxConcurrent} missioni simultanee).`;
  } else if (
    agency.activeOperations.some(
      (op) => op.status === 'running' && op.targetIso === targetIso && op.type === opType
    )
  ) {
    reason = 'Esiste già una missione identica in corso contro questo bersaglio.';
  } else if (state.day < cooldownReady) {
    reason = `Operazione in preparazione: disponibile tra ${cooldownReady - state.day} giorni.`;
  } else if ((network?.infiltration ?? 0) < bp.minInfiltration) {
    reason = `Infiltrazione insufficiente (${Math.round(network?.infiltration ?? 0)}% / ${bp.minInfiltration}% richiesti).`;
  } else if ((dossier?.intelLevel ?? 0) < bp.minDossierLevel) {
    reason = `Livello Dossier insufficiente (${Math.round(dossier?.intelLevel ?? 0)} / ${bp.minDossierLevel} richiesti).`;
  } else if (agency.intelPoints < bp.intelPointsCost) {
    reason = `Punti Intelligence insufficienti (${Math.floor(agency.intelPoints)} / ${bp.intelPointsCost} richiesti).`;
  } else if (actor.treasuryB <= -30) {
    reason = 'Cassa pubblica al limite di indebitamento straordinario (-$30B).';
  } else if (actor.politicalCapital < bp.politicalCost) {
    reason = `Capitale Politico insufficiente (${Math.floor(actor.politicalCapital)} / ${bp.politicalCost} richiesti).`;
  }

  return {
    opType,
    canLaunch: !reason,
    reason,
    successPct,
    detectionPct,
    costIP: bp.intelPointsCost,
    costB: bp.treasuryCostB,
    costCP: bp.politicalCost,
    durationDays: bp.durationDays,
  };
}

export function getIntelWarningStatus(
  state: WorldState,
  nationIso: string
): IntelWarningStatus {
  const intel = state.intelligence;
  const nation = state.nations[nationIso];
  const agency = intel?.agencies[nationIso];

  const compromisedNetworks = agency
    ? Object.values(agency.networks).filter((n) => n.compromised || n.cover < 25).length
    : 0;
  const readyCompromatCount = agency
    ? Object.values(agency.dossiers).filter((d) => d.intelLevel >= 80).length
    : 0;
  const recentHostileIncidents = (intel?.incidents ?? []).filter(
    (inc) =>
      inc.targetIso === nationIso &&
      state.day - inc.day <= 30 &&
      (inc.outcome === 'success' || inc.outcome === 'detected')
  ).length;
  const activeSabotage = Boolean(
    (nation?.intelGridSabotageDays ?? 0) > 0 || (nation?.intelCyberSabotageDays ?? 0) > 0
  );

  return {
    hasWarning:
      compromisedNetworks > 0 ||
      recentHostileIncidents > 0 ||
      readyCompromatCount > 0 ||
      activeSabotage,
    compromisedNetworks,
    recentHostileIncidents,
    readyCompromatCount,
    activeSabotage,
  };
}

function buildDossierInsights(
  target: Nation,
  intelLevel: number
): { findings: string[]; vulnerabilities: string[]; targetLeaderId?: string } {
  const tier = getDossierTier(intelLevel);
  const hog = getHeadOfGovernment(target);
  const cab = getCabinetMap(target);
  const findings: string[] = [];
  const vulnerabilities: string[] = [];

  if (tier === 'none') {
    findings.push(`Analisi preliminare su ${target.name}: raccolta fonti aperte in corso.`);
  }

  if (intelLevel >= 25) {
    findings.push(
      `Tesoreria stimata: $${target.treasuryB.toFixed(1)}B • Debito/PIL ${target.debtToGdpPct.toFixed(1)}% • Spread ${Math.round(target.spreadBps)} bps.`
    );
    findings.push(
      `Riserva elettrica ${Math.round(target.energyReserveRatio * 100)}% (${target.energySupplyGW.toFixed(1)}/${target.energyDemandGW.toFixed(1)} GW) • Disordini ${Math.round(target.unrestPct)}%.`
    );
    const completed = target.researchCompleted?.length ?? 0;
    findings.push(
      `Programmi tecnologici completati: ${completed}/3 • Qualità infrastrutture ${Math.round(target.infrastructureQuality)}/100.`
    );
  }

  if (intelLevel >= 50) {
    const f = target.forces ?? defaultForces(target);
    findings.push(
      `Dispositivo militare: Terra ${Math.round(f.land)}, Aria ${Math.round(f.air)}, Mare ${Math.round(f.sea)} • Logoramento ${Math.round(target.warExhaustion)}%.`
    );
    const nonPm = (target.politicians ?? []).filter(
      (p) => p.ministryId !== null && p.ministryId !== 'head_of_government'
    );
    const weakestMin = [...nonPm].sort((a, b) => a.integrity - b.integrity)[0];
    if (weakestMin) {
      findings.push(
        `Profilo esecutivo sensibile: ${weakestMin.firstName} ${weakestMin.lastName} (${weakestMin.roleTitle}, integrità ${weakestMin.integrity}/100).`
      );
    }
  }

  if (intelLevel >= 80) {
    const intelMin = cab.intelligence;
    findings.push(
      `Compromat acquisito su ${hog ? `${hog.firstName} ${hog.lastName}` : target.capital}: comunicazioni riservate pronte per la diffusione.`
    );
    if (intelMin) {
      findings.push(
        `Valutazione apparato sicurezza di ${target.capital}: diretto da ${intelMin.firstName} ${intelMin.lastName} (Comp. ${intelMin.competence}/100).`
      );
    }
  }

  if (target.energyReserveRatio < 1.03) {
    vulnerabilities.push('Rete elettrica vulnerabile (<103% margine operativo)');
  }
  if (target.unrestPct >= 28 || target.activeStrikes.length > 0) {
    vulnerabilities.push('Forte tensione sociale e rischio scioperi');
  }
  if (target.spreadBps >= 180 || target.debtToGdpPct >= 120) {
    vulnerabilities.push('Fragilità finanziaria ed esposizione sullo spread');
  }
  if (target.atWarWith.length > 0 || target.warExhaustion >= 30) {
    vulnerabilities.push('Linee logistiche militari sotto sforzo bellico');
  }
  const hasWeakMinister = (target.politicians ?? []).some(
    (p) => p.ministryId !== null && p.ministryId !== 'head_of_government' && p.integrity < 72
  );
  if (hasWeakMinister || target.stabilityPct < 60) {
    vulnerabilities.push('Vulnerabilità politica interna nel Gabinetto');
  }
  if (vulnerabilities.length === 0) {
    vulnerabilities.push('Nessuna falla critica immediata rilevata');
  }

  return {
    findings: findings.slice(0, 6),
    vulnerabilities: vulnerabilities.slice(0, 5),
    targetLeaderId: hog?.id,
  };
}

// ============================================================================
// OPERATIVE GENERATION & HYDRATION (`ensureWorldIntelligence`)
// ============================================================================

function generateFictionalOperative(
  isoNum: string,
  cultureKey: OperativeCultureKey,
  slotIndex: number,
  recruitedDay: number,
  specialty: IntelligenceSpecialty,
  existingCodenames: Set<string>
): IntelligenceAgent {
  const pool = FICTIONAL_OPERATIVE_NAMES[cultureKey];
  const seed = `agent:${isoNum}:${slotIndex}:${recruitedDay}`;
  const firstIdx = deterministicHash(`${seed}:fn`) % pool.firstNames.length;
  const lastIdx = deterministicHash(`${seed}:ln`) % pool.lastNames.length;
  const codeIdx = deterministicHash(`${seed}:cn`) % pool.codenames.length;
  const baseCode = pool.codenames[codeIdx];

  let num = (slotIndex % 99) + 1;
  let codename = `${baseCode}-${String(num).padStart(2, '0')}`;
  while (existingCodenames.has(codename)) {
    num += 1;
    codename = `${baseCode}-${String(num).padStart(2, '0')}`;
  }
  existingCodenames.add(codename);

  return {
    id: `agent_${isoNum}_${recruitedDay}_${slotIndex}`,
    codename,
    firstName: pool.firstNames[firstIdx],
    lastName: pool.lastNames[lastIdx],
    specialty,
    skill: seededInt(`${seed}:skill`, 62, 86),
    stealth: seededInt(`${seed}:stealth`, 64, 86),
    status: 'ready',
    operationsCompleted: 0,
    recruitedDay,
  };
}

function seedDefaultAgents(
  isoNum: string,
  cultureKey: OperativeCultureKey,
  primarySpecialty: IntelligenceSpecialty
): IntelligenceAgent[] {
  const spec2: IntelligenceSpecialty = primarySpecialty === 'humint' ? 'sigint' : 'humint';
  const spec3: IntelligenceSpecialty =
    primarySpecialty === 'counterintel' ? 'sabotage' : 'counterintel';
  const specs: IntelligenceSpecialty[] = [primarySpecialty, spec2, spec3];
  const usedCodenames = new Set<string>();
  return specs.map((spec, idx) =>
    generateFictionalOperative(isoNum, cultureKey, idx + 1, 0, spec, usedCodenames)
  );
}

function sanitizeAgent(
  raw: IntelligenceAgent,
  fallbackIso: string,
  cultureKey: OperativeCultureKey,
  idx: number,
  usedCodenames: Set<string>
): IntelligenceAgent {
  const validSpecs: IntelligenceSpecialty[] = ['humint', 'sigint', 'sabotage', 'counterintel'];
  const validStatuses: IntelligenceAgent['status'][] = [
    'ready',
    'deployed',
    'compromised',
    'arrested',
  ];
  const pool = FICTIONAL_OPERATIVE_NAMES[cultureKey];
  const codename =
    raw.codename && raw.codename.trim().length > 0
      ? raw.codename
      : `${pool.codenames[idx % pool.codenames.length]}-${String(idx + 1).padStart(2, '0')}`;
  usedCodenames.add(codename);

  return {
    id: raw.id || `agent_${fallbackIso}_0_${idx + 1}`,
    codename,
    firstName: raw.firstName || pool.firstNames[idx % pool.firstNames.length],
    lastName: raw.lastName || pool.lastNames[idx % pool.lastNames.length],
    specialty: validSpecs.includes(raw.specialty) ? raw.specialty : 'humint',
    skill: Math.round(clamp(Number.isFinite(raw.skill) ? raw.skill : 68, 40, 98)),
    stealth: Math.round(clamp(Number.isFinite(raw.stealth) ? raw.stealth : 68, 40, 98)),
    status: validStatuses.includes(raw.status) ? raw.status : 'ready',
    assignedTargetIso: raw.assignedTargetIso,
    operationsCompleted: Math.max(
      0,
      Math.floor(Number.isFinite(raw.operationsCompleted) ? raw.operationsCompleted : 0)
    ),
    recruitedDay: Number.isFinite(raw.recruitedDay) ? raw.recruitedDay : 0,
  };
}

function sanitizeNetwork(
  raw: AgentNetwork,
  targetIso: string,
  validAgentIds: Set<string>,
  fallbackDay: number
): AgentNetwork {
  const strength = round1(clamp(Number.isFinite(raw.strength) ? raw.strength : 0, 0, 100));
  const cover = round1(clamp(Number.isFinite(raw.cover) ? raw.cover : 50, 0, 100));
  const infiltration = round1(
    clamp(Number.isFinite(raw.infiltration) ? raw.infiltration : 0, 0, 100)
  );
  return {
    targetIso,
    strength,
    cover,
    infiltration,
    compromised: Boolean(raw.compromised || cover < 25),
    establishedDay: Number.isFinite(raw.establishedDay) ? raw.establishedDay : fallbackDay,
    lastActiveDay: Number.isFinite(raw.lastActiveDay) ? raw.lastActiveDay : fallbackDay,
    assignedAgentId:
      raw.assignedAgentId && validAgentIds.has(raw.assignedAgentId)
        ? raw.assignedAgentId
        : undefined,
  };
}

function sanitizeDossier(
  raw: SecretDossier,
  targetIso: string,
  targetNation: Nation | undefined,
  fallbackDay: number
): SecretDossier {
  const intelLevel = round1(clamp(Number.isFinite(raw.intelLevel) ? raw.intelLevel : 0, 0, 100));
  const tier = getDossierTier(intelLevel);
  const findings = Array.isArray(raw.findings) ? raw.findings.slice(0, 6) : [];
  const vulnerabilities = Array.isArray(raw.vulnerabilities) ? raw.vulnerabilities.slice(0, 5) : [];

  if (findings.length === 0 && targetNation) {
    const built = buildDossierInsights(targetNation, intelLevel);
    return {
      targetIso,
      intelLevel,
      tier,
      lastUpdatedDay: Number.isFinite(raw.lastUpdatedDay) ? raw.lastUpdatedDay : fallbackDay,
      targetLeaderId: raw.targetLeaderId ?? built.targetLeaderId,
      findings: built.findings,
      vulnerabilities: vulnerabilities.length > 0 ? vulnerabilities : built.vulnerabilities,
      lastLeakedDay: raw.lastLeakedDay,
    };
  }

  return {
    targetIso,
    intelLevel,
    tier,
    lastUpdatedDay: Number.isFinite(raw.lastUpdatedDay) ? raw.lastUpdatedDay : fallbackDay,
    targetLeaderId: raw.targetLeaderId,
    findings,
    vulnerabilities,
    lastLeakedDay: raw.lastLeakedDay,
  };
}

/**
 * Hydrates and normalizes WorldState.intelligence idempotently.
 * Enforces strictly exclusive agency ownership for isMajor === true nations.
 */
export function ensureWorldIntelligence(state: WorldState): WorldState {
  const prevIntel = state.intelligence;
  const hadInitializedAgencies = Boolean(
    prevIntel && prevIntel.agencies && Object.keys(prevIntel.agencies).length > 0
  );
  const nations = state.nations ?? {};
  const nextAgencies: Record<string, IntelligenceAgencyState> = {};

  for (const [iso, nation] of Object.entries(nations)) {
    // Hard invariant: non-major nations MUST NEVER have a dedicated intelligence agency.
    if (!nation || nation.isMajor !== true) {
      continue;
    }

    const bp = MAJOR_INTELLIGENCE_AGENCIES[iso];
    const existing = prevIntel?.agencies?.[iso];
    const cultureKey: OperativeCultureKey = bp?.cultureKey ?? resolveCultureKey(nation);
    const primarySpecialty: IntelligenceSpecialty = bp?.specialty ?? 'counterintel';

    const usedCodenames = new Set<string>();
    const rawAgents = existing?.agents;
    const agents: IntelligenceAgent[] =
      rawAgents && rawAgents.length > 0
        ? rawAgents.map((a, idx) => sanitizeAgent(a, iso, cultureKey, idx, usedCodenames))
        : seedDefaultAgents(iso, cultureKey, primarySpecialty);

    const validAgentIds = new Set(agents.map((a) => a.id));

    const networks: Record<string, AgentNetwork> = {};
    for (const [targetIso, net] of Object.entries(existing?.networks ?? {})) {
      if (targetIso === iso || !nations[targetIso] || !net) continue;
      networks[targetIso] = sanitizeNetwork(net, targetIso, validAgentIds, state.day ?? 0);
    }

    const dossiers: Record<string, SecretDossier> = {};
    for (const [targetIso, dos] of Object.entries(existing?.dossiers ?? {})) {
      if (targetIso === iso || !nations[targetIso] || !dos) continue;
      dossiers[targetIso] = sanitizeDossier(
        dos,
        targetIso,
        nations[targetIso],
        state.day ?? 0
      );
    }

    const activeOperations: CovertOperation[] = (existing?.activeOperations ?? [])
      .filter(
        (op) =>
          op &&
          op.attackerIso === iso &&
          op.targetIso !== iso &&
          Boolean(nations[op.targetIso]) &&
          Boolean(COVERT_OPERATIONS[op.type]) &&
          op.status === 'running'
      )
      .map((op) => ({
        ...op,
        durationDays: Math.max(1, Math.floor(op.durationDays)),
        daysLeft: Math.max(0, Math.floor(op.daysLeft)),
      }));

    const budgetLevel: IntelBudgetLevel =
      existing?.budgetLevel && BUDGET_ORDER.includes(existing.budgetLevel)
        ? existing.budgetLevel
        : 'standard';
    const counterIntelPosture: CounterIntelPosture =
      existing?.counterIntelPosture && POSTURE_ORDER.includes(existing.counterIntelPosture)
        ? existing.counterIntelPosture
        : 'passive';

    const opCooldowns: Partial<Record<string, number>> = {};
    for (const [key, readyDay] of Object.entries(existing?.opCooldowns ?? {})) {
      if (typeof readyDay === 'number' && Number.isFinite(readyDay)) {
        opCooldowns[key] = readyDay;
      }
    }

    nextAgencies[iso] = {
      nationIso: iso,
      agencyId: existing?.agencyId || bp?.agencyId || `agency_${iso}`,
      acronym: existing?.acronym || bp?.acronym || `DIS ${nation.iso2}`,
      fullName: existing?.fullName || bp?.fullName || `Servizio Informazioni ${nation.name}`,
      headquarters: existing?.headquarters || bp?.headquarters || nation.capital,
      specialty: existing?.specialty ?? primarySpecialty,
      budgetLevel,
      intelPoints: round2(
        clamp(Number.isFinite(existing?.intelPoints) ? existing!.intelPoints : 35, 0, 100)
      ),
      counterIntelPosture,
      lastSweepDay:
        typeof existing?.lastSweepDay === 'number' && Number.isFinite(existing.lastSweepDay)
          ? existing.lastSweepDay
          : -999,
      agents,
      networks,
      dossiers,
      activeOperations,
      opCooldowns,
    };
  }

  // Initial wartime networks for Russia (643) <-> Ukraine (804) on fresh initialization / legacy migration
  if (!hadInitializedAgencies && nextAgencies['643'] && nextAgencies['804']) {
    const day = state.day ?? 0;
    const ruWarWithUa =
      nations['643']?.atWarWith?.includes('804') ||
      nations['804']?.atWarWith?.includes('643') ||
      day === 0;
    if (ruWarWithUa) {
      if (!nextAgencies['643'].networks['804']) {
        nextAgencies['643'].networks['804'] = {
          targetIso: '804',
          strength: 15,
          cover: 70,
          infiltration: 15,
          compromised: false,
          establishedDay: day,
          lastActiveDay: day,
        };
      }
      if (!nextAgencies['643'].dossiers['804']) {
        const built = buildDossierInsights(nations['804'], 20);
        nextAgencies['643'].dossiers['804'] = {
          targetIso: '804',
          intelLevel: 20,
          tier: 'none',
          lastUpdatedDay: day,
          targetLeaderId: built.targetLeaderId,
          findings: built.findings,
          vulnerabilities: built.vulnerabilities,
        };
      }
      if (!nextAgencies['804'].networks['643']) {
        nextAgencies['804'].networks['643'] = {
          targetIso: '643',
          strength: 15,
          cover: 70,
          infiltration: 15,
          compromised: false,
          establishedDay: day,
          lastActiveDay: day,
        };
      }
      if (!nextAgencies['804'].dossiers['643']) {
        const built = buildDossierInsights(nations['643'], 20);
        nextAgencies['804'].dossiers['643'] = {
          targetIso: '643',
          intelLevel: 20,
          tier: 'none',
          lastUpdatedDay: day,
          targetLeaderId: built.targetLeaderId,
          findings: built.findings,
          vulnerabilities: built.vulnerabilities,
        };
      }
    }
  }

  const nextIncidents = Array.isArray(prevIntel?.incidents)
    ? prevIntel.incidents.slice(0, 60)
    : [];

  const nextIntelligence: IntelligenceWorldState = {
    agencies: nextAgencies,
    incidents: nextIncidents,
  };

  return {
    ...state,
    intelligence: nextIntelligence,
  };
}

// ============================================================================
// UNIFORM MUTATOR GUARDS
// ============================================================================

interface GuardPass {
  ok: true;
  state: WorldState;
  actor: Nation;
  agency: IntelligenceAgencyState;
  target?: Nation;
}

interface GuardFail {
  ok: false;
  state: WorldState;
  message: string;
}

function guardIntelligenceActor(
  rawState: WorldState,
  actorIso: string,
  targetIso?: string,
  options?: { requireActiveTarget?: boolean }
): GuardPass | GuardFail {
  const state = rawState.intelligence ? rawState : ensureWorldIntelligence(rawState);
  const actor = state.nations[actorIso];
  if (!actor) {
    return { ok: false, state, message: 'Nazione operante non trovata.' };
  }
  if (actor.isMajor !== true) {
    return {
      ok: false,
      state,
      message: `${actor.name} non è una Grande Potenza: non dispone di un servizio di intelligence autonomo.`,
    };
  }
  if (actor.occupation === 'annexed') {
    return {
      ok: false,
      state,
      message: `${actor.name} è un territorio annesso e non può dirigere operazioni di intelligence.`,
    };
  }
  if (actorIso === state.playerNationIso && state.playerRole !== 'government') {
    return {
      ok: false,
      state,
      message: 'Sei all’opposizione: solo il Governo in carica dirige i servizi di intelligence.',
    };
  }

  const agency = state.intelligence?.agencies[actorIso];
  if (!agency) {
    return {
      ok: false,
      state,
      message: `Agenzia di intelligence non disponibile per ${actor.name}.`,
    };
  }

  if (targetIso !== undefined) {
    if (targetIso === actorIso) {
      return {
        ok: false,
        state,
        message: 'Non puoi dirigere operazioni di intelligence contro la tua stessa nazione.',
      };
    }
    const target = state.nations[targetIso];
    if (!target) {
      return { ok: false, state, message: 'Nazione bersaglio non trovata.' };
    }
    if (options?.requireActiveTarget !== false && target.occupation === 'annexed') {
      return {
        ok: false,
        state,
        message: `${target.name} è un territorio annesso e non può essere bersaglio operativo.`,
      };
    }
    return { ok: true, state, actor, agency, target };
  }

  return { ok: true, state, actor, agency };
}

function updateAgencyInState(
  state: WorldState,
  actorIso: string,
  agency: IntelligenceAgencyState
): WorldState {
  const intel = state.intelligence ?? { agencies: {}, incidents: [] };
  return {
    ...state,
    intelligence: {
      ...intel,
      agencies: {
        ...intel.agencies,
        [actorIso]: agency,
      },
    },
  };
}

// ============================================================================
// AGENCY MANAGEMENT & COUNTERINTELLIGENCE MUTATORS
// ============================================================================

export function setBudgetLevel(
  state: WorldState,
  actorIso: string,
  level: IntelBudgetLevel
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso);
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const cfg = INTEL_BUDGET_CONFIGS[level];
  if (!cfg) {
    return { state: gate.state, ok: false, message: 'Livello di bilancio non valido.' };
  }
  if (gate.agency.budgetLevel === level) {
    return {
      state: gate.state,
      ok: false,
      message: `${gate.agency.acronym} opera già con bilancio ${cfg.label}.`,
    };
  }

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    budgetLevel: level,
  };

  return {
    state: updateAgencyInState(gate.state, actorIso, nextAgency),
    ok: true,
    message: `Bilancio ${gate.agency.acronym} impostato su ${cfg.label} ($${cfg.monthlyCostB.toFixed(1)}B/mese, +${cfg.monthlyIntelPoints} IP base/mese).`,
  };
}

export function setCounterIntelPosture(
  state: WorldState,
  actorIso: string,
  posture: CounterIntelPosture
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso);
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const cfg = COUNTER_INTEL_POSTURE_CONFIGS[posture];
  if (!cfg) {
    return { state: gate.state, ok: false, message: 'Postura di controspionaggio non valida.' };
  }
  if (gate.agency.counterIntelPosture === posture) {
    return {
      state: gate.state,
      ok: false,
      message: `La postura di controspionaggio è già impostata su ${cfg.label}.`,
    };
  }

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    counterIntelPosture: posture,
  };

  return {
    state: updateAgencyInState(gate.state, actorIso, nextAgency),
    ok: true,
    message: `Postura di controspionaggio ${gate.agency.acronym}: ${cfg.label} (${cfg.detectionBonusPct > 0 ? `+${cfg.detectionBonusPct}% rilevamento` : 'rilevamento standard'}).`,
  };
}

export function runCounterIntelSweep(
  state: WorldState,
  actorIso: string,
  options?: IntelligenceRollOptions
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso);
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const sweepCostIP = 12;
  const cooldownDays = 30;
  const daysSince = gate.state.day - gate.agency.lastSweepDay;
  if (daysSince < cooldownDays) {
    return {
      state: gate.state,
      ok: false,
      message: `Rastrellamento già eseguito di recente: prossimo ciclo disponibile tra ${cooldownDays - daysSince} giorni.`,
    };
  }
  if (gate.agency.intelPoints < sweepCostIP) {
    return {
      state: gate.state,
      ok: false,
      message: `Punti Intelligence insufficienti per il rastrellamento (${Math.floor(gate.agency.intelPoints)}/${sweepCostIP} IP).`,
    };
  }

  const intel = gate.state.intelligence!;
  const defensePower = computeCounterIntelDefense(gate.state, actorIso);
  const budgetCfg = INTEL_BUDGET_CONFIGS[gate.agency.budgetLevel];

  const nextAgencies: Record<string, IntelligenceAgencyState> = {
    ...intel.agencies,
    [actorIso]: {
      ...gate.agency,
      intelPoints: round2(clamp(gate.agency.intelPoints - sweepCostIP, 0, 100)),
      lastSweepDay: gate.state.day,
    },
  };

  let nextIncidents = intel.incidents;
  let nextNews = gate.state.news;
  const nextNations = { ...gate.state.nations };
  let detectedCount = 0;
  let neutralizedCount = 0;

  for (const [foreignIso, foreignAgency] of Object.entries(intel.agencies)) {
    if (foreignIso === actorIso) continue;
    const net = foreignAgency.networks[actorIso];
    if (!net) continue;

    const foreignNation = nextNations[foreignIso];
    const roll =
      options?.rollOverride !== undefined
        ? clamp(options.rollOverride, 0, 99.99)
        : deterministicRoll(`sweep:${gate.state.day}:${actorIso}:${foreignIso}`);

    const detectChance = clamp(
      defensePower +
        budgetCfg.opBonusPct * 0.5 +
        (100 - net.cover) * 0.45 -
        net.strength * 0.15,
      15,
      96
    );

    if (net.cover < 45 || roll < detectChance) {
      detectedCount += 1;
      const infilDrop = seededInt(`sweep_inf:${gate.state.day}:${foreignIso}`, 20, 40);
      const coverDrop = seededInt(`sweep_cov:${gate.state.day}:${foreignIso}`, 25, 45);
      const nextInfil = round1(Math.max(0, net.infiltration - infilDrop));
      const nextCover = round1(Math.max(0, net.cover - coverDrop));

      const nextForeignNetworks = { ...foreignAgency.networks };
      let nextForeignAgents = foreignAgency.agents;
      let nextForeignOps = foreignAgency.activeOperations;

      if (nextInfil <= 0 || nextCover <= 10) {
        neutralizedCount += 1;
        delete nextForeignNetworks[actorIso];
        if (net.assignedAgentId) {
          nextForeignAgents = foreignAgency.agents.map((a) =>
            a.id === net.assignedAgentId
              ? {
                  ...a,
                  status: nextCover <= 5 ? 'arrested' : 'compromised',
                  assignedTargetIso: undefined,
                }
              : a
          );
        }
        nextForeignOps = foreignAgency.activeOperations.filter(
          (op) => op.targetIso !== actorIso
        );
      } else {
        nextForeignNetworks[actorIso] = {
          ...net,
          infiltration: nextInfil,
          cover: nextCover,
          compromised: nextCover < 25,
          lastActiveDay: gate.state.day,
        };
      }

      nextAgencies[foreignIso] = {
        ...foreignAgency,
        networks: nextForeignNetworks,
        agents: nextForeignAgents,
        activeOperations: nextForeignOps,
      };

      const neutralizedText = nextInfil <= 0 || nextCover <= 10;
      const headline = neutralizedText
        ? `Rete straniera di ${foreignNation?.name ?? foreignIso} smantellata a ${gate.actor.capital}`
        : `Cellula di ${foreignNation?.name ?? foreignIso} individuata dal controspionaggio di ${gate.actor.name}`;
      const detail = neutralizedText
        ? `${gate.agency.acronym} ha neutralizzato una rete clandestina legata a ${foreignAgency.acronym}, arrestando gli informatori chiave.`
        : `${gate.agency.acronym} ha compromesso le comunicazioni di una cellula straniera riducendone la copertura al ${Math.round(nextCover)}%.`;

      nextIncidents = pushIncident(nextIncidents, {
        day: gate.state.day,
        actorIso: foreignIso,
        targetIso: actorIso,
        opType: 'counterintel_sweep',
        outcome: neutralizedText ? 'neutralized' : 'detected',
        attributed: true,
        headline,
        detail,
      });

      if (actorIso === gate.state.playerNationIso || foreignIso === gate.state.playerNationIso) {
        nextNews = pushIntelNews(
          nextNews,
          gate.state.day,
          neutralizedText ? 'warning' : 'info',
          headline,
          detail,
          actorIso
        );
      }

      adjustBilateralRelations(nextNations, actorIso, foreignIso, neutralizedText ? -18 : -10);
    }
  }

  // Containment reduces ongoing sabotage durations on successful sweep or clean lockdown
  let actorUpdated = nextNations[actorIso];
  let containmentMsg = '';
  if (
    (detectedCount > 0 || gate.agency.counterIntelPosture !== 'passive') &&
    ((actorUpdated.intelGridSabotageDays ?? 0) > 0 ||
      (actorUpdated.intelCyberSabotageDays ?? 0) > 0)
  ) {
    actorUpdated = {
      ...actorUpdated,
      intelGridSabotageDays: Math.max(0, (actorUpdated.intelGridSabotageDays ?? 0) - 5),
      intelCyberSabotageDays: Math.max(0, (actorUpdated.intelCyberSabotageDays ?? 0) - 5),
    };
    nextNations[actorIso] = actorUpdated;
    containmentMsg = ' Ripristino infrastrutture accelerato (-5 gg sabotaggi attivi).';
  }

  const nextState: WorldState = {
    ...gate.state,
    nations: nextNations,
    news: nextNews,
    intelligence: {
      agencies: nextAgencies,
      incidents: nextIncidents,
    },
  };

  const summary =
    detectedCount === 0
      ? `Rastrellamento ${gate.agency.acronym} completato: nessuna cellula ostile attiva individuata.${containmentMsg}`
      : `Rastrellamento ${gate.agency.acronym}: individuate ${detectedCount} reti ostili (${neutralizedCount} smantellate).${containmentMsg}`;

  return { state: nextState, ok: true, message: summary };
}

// ============================================================================
// OPERATIVES, NETWORKS & DOSSIER MUTATORS
// ============================================================================

export function recruitAgent(state: WorldState, actorIso: string): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso);
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const costIP = 15;
  const costB = 0.4;
  const activeAgents = gate.agency.agents.filter((a) => a.status !== 'arrested');
  if (activeAgents.length >= 6) {
    return {
      state: gate.state,
      ok: false,
      message: `Organico completo: ${gate.agency.acronym} gestisce al massimo 6 agenti operativi attivi.`,
    };
  }
  if (gate.agency.intelPoints < costIP) {
    return {
      state: gate.state,
      ok: false,
      message: `Punti Intelligence insufficienti per il reclutamento (${Math.floor(gate.agency.intelPoints)}/${costIP} IP).`,
    };
  }
  if (gate.actor.treasuryB <= -30) {
    return {
      state: gate.state,
      ok: false,
      message: 'Cassa pubblica al limite di indebitamento straordinario (-$30B).',
    };
  }

  const usedCodenames = new Set(gate.agency.agents.map((a) => a.codename));
  const cultureKey = resolveCultureKey(gate.actor);
  const specPool: IntelligenceSpecialty[] = [
    gate.agency.specialty,
    'humint',
    'sigint',
    'sabotage',
    'counterintel',
  ];
  const spec =
    specPool[
      deterministicHash(`rec_spec:${actorIso}:${gate.state.day}:${gate.agency.agents.length}`) %
        specPool.length
    ];

  const newAgent = generateFictionalOperative(
    actorIso,
    cultureKey,
    gate.agency.agents.length + 1,
    gate.state.day,
    spec,
    usedCodenames
  );

  const nextActor: Nation = {
    ...gate.actor,
    treasuryB: round2(gate.actor.treasuryB - costB),
  };
  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    intelPoints: round2(clamp(gate.agency.intelPoints - costIP, 0, 100)),
    agents: [...gate.agency.agents, newAgent],
  };

  let nextState = updateAgencyInState(gate.state, actorIso, nextAgency);
  nextState = {
    ...nextState,
    nations: { ...nextState.nations, [actorIso]: nextActor },
  };

  return {
    state: nextState,
    ok: true,
    message: `Reclutato l’agente ${newAgent.codename} (${newAgent.firstName} ${newAgent.lastName}, ${SPECIALTY_LABELS_IT[newAgent.specialty]}).`,
  };
}

export function assignAgentToNetwork(
  state: WorldState,
  actorIso: string,
  targetIso: string,
  agentId: string
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso, targetIso, { requireActiveTarget: true });
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const network = gate.agency.networks[targetIso];
  if (!network) {
    return {
      state: gate.state,
      ok: false,
      message: `Nessuna rete attiva in ${gate.target!.name}: avvia prima "Infiltrazione Rete".`,
    };
  }

  const agent = gate.agency.agents.find((a) => a.id === agentId);
  if (!agent) {
    return { state: gate.state, ok: false, message: 'Agente operativo non trovato.' };
  }
  if (agent.status !== 'ready') {
    const statusLabel: Record<IntelligenceAgent['status'], string> = {
      ready: 'pronto',
      deployed: 'in missione',
      compromised: 'compromesso',
      arrested: 'arrestato',
    };
    return {
      state: gate.state,
      ok: false,
      message: `${agent.codename} non è disponibile (stato attuale: ${statusLabel[agent.status]}).`,
    };
  }

  const prevAssignedId = network.assignedAgentId;
  const nextAgents = gate.agency.agents.map((a) => {
    if (prevAssignedId && a.id === prevAssignedId && a.id !== agentId) {
      return { ...a, status: 'ready' as const, assignedTargetIso: undefined };
    }
    if (a.id === agentId) {
      return { ...a, status: 'deployed' as const, assignedTargetIso: targetIso };
    }
    return a;
  });

  const nextNetwork: AgentNetwork = {
    ...network,
    assignedAgentId: agentId,
    lastActiveDay: gate.state.day,
  };

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    agents: nextAgents,
    networks: {
      ...gate.agency.networks,
      [targetIso]: nextNetwork,
    },
  };

  return {
    state: updateAgencyInState(gate.state, actorIso, nextAgency),
    ok: true,
    message: `${agent.codename} (${agent.firstName} ${agent.lastName}) assegnato alla cellula in ${gate.target!.name}.`,
  };
}

export function exfiltrateNetwork(
  state: WorldState,
  actorIso: string,
  targetIso: string
): IntelligenceActionResult {
  // Allow exfiltration even if target was annexed so operatives are never stranded
  const gate = guardIntelligenceActor(state, actorIso, targetIso, { requireActiveTarget: false });
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const network = gate.agency.networks[targetIso];
  if (!network) {
    return {
      state: gate.state,
      ok: false,
      message: `Nessuna cellula attiva da ripiegare in ${gate.target!.name}.`,
    };
  }

  const nextNetworks = { ...gate.agency.networks };
  delete nextNetworks[targetIso];

  const freedAgent = network.assignedAgentId
    ? gate.agency.agents.find((a) => a.id === network.assignedAgentId)
    : undefined;

  const nextAgents = gate.agency.agents.map((a) => {
    if (a.id === network.assignedAgentId && a.status !== 'arrested') {
      return { ...a, status: 'ready' as const, assignedTargetIso: undefined };
    }
    return a;
  });

  const nextOps = gate.agency.activeOperations.filter((op) => op.targetIso !== targetIso);

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    agents: nextAgents,
    networks: nextNetworks,
    activeOperations: nextOps,
  };

  return {
    state: updateAgencyInState(gate.state, actorIso, nextAgency),
    ok: true,
    message: freedAgent
      ? `Cellula in ${gate.target!.name} ripiegata in sicurezza: ${freedAgent.codename} è rientrato alla base.`
      : `Cellula clandestina in ${gate.target!.name} smobilitata in sicurezza.`,
  };
}

export function exploitDossier(
  state: WorldState,
  actorIso: string,
  targetIso: string
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso, targetIso, { requireActiveTarget: true });
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const dossier = gate.agency.dossiers[targetIso];
  if (!dossier || dossier.intelLevel < 60) {
    return {
      state: gate.state,
      ok: false,
      message: `Livello Dossier su ${gate.target!.name} insufficiente: servono almeno 60 punti (${Math.round(dossier?.intelLevel ?? 0)}/60).`,
    };
  }

  const cooldownDays = 90;
  if (dossier.lastLeakedDay !== undefined && gate.state.day - dossier.lastLeakedDay < cooldownDays) {
    const wait = cooldownDays - (gate.state.day - dossier.lastLeakedDay);
    return {
      state: gate.state,
      ok: false,
      message: `Dossier già sfruttato di recente su ${gate.target!.name}: attendi ${wait} giorni.`,
    };
  }

  const costIP = 10;
  if (gate.agency.intelPoints < costIP) {
    return {
      state: gate.state,
      ok: false,
      message: `Punti Intelligence insufficienti (${Math.floor(gate.agency.intelPoints)}/${costIP} IP).`,
    };
  }

  const prevLevel = dossier.intelLevel;
  const nextLevel = round1(clamp(prevLevel - 15, 0, 100));
  const targetRoster = ensureNationPoliticians(gate.target!);
  const candidateMinisters = targetRoster.filter(
    (p) => p.ministryId !== null && p.ministryId !== 'head_of_government' && !p.inScandal
  );
  const lowIntegrityMin = [...candidateMinisters]
    .filter((p) => p.integrity < 72 || prevLevel >= 80)
    .sort((a, b) => a.integrity - b.integrity)[0];

  let scandalTriggeredOn: Politician | undefined;
  const nextTargetRoster = lowIntegrityMin
    ? targetRoster.map((p) => {
        if (p.id === lowIntegrityMin.id) {
          scandalTriggeredOn = {
            ...p,
            inScandal: true,
            scandalHeadline: `Dossier riservati svelano pressioni e fondi opachi sul dicastero di ${p.firstName} ${p.lastName}.`,
          };
          return scandalTriggeredOn;
        }
        return p;
      })
    : targetRoster;

  let nextTarget: Nation = shiftNationApproval(
    {
      ...gate.target!,
      stabilityPct: round2(clamp(gate.target!.stabilityPct - 5, 0, 100)),
      politicalCapital: round2(clamp(gate.target!.politicalCapital - 8, 0, 100)),
      politicians: nextTargetRoster,
    },
    -4
  );

  const built = buildDossierInsights(nextTarget, nextLevel);
  const nextDossier: SecretDossier = {
    ...dossier,
    intelLevel: nextLevel,
    tier: getDossierTier(nextLevel),
    lastUpdatedDay: gate.state.day,
    lastLeakedDay: gate.state.day,
    targetLeaderId: built.targetLeaderId,
    findings: built.findings,
    vulnerabilities: built.vulnerabilities,
  };

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    intelPoints: round2(clamp(gate.agency.intelPoints - costIP, 0, 100)),
    dossiers: {
      ...gate.agency.dossiers,
      [targetIso]: nextDossier,
    },
  };

  const nextNations = { ...gate.state.nations, [targetIso]: nextTarget };
  adjustBilateralRelations(nextNations, actorIso, targetIso, -15);

  const headline = `Fuga di documenti riservati scuote il Governo di ${gate.target!.name}`;
  const detail = scandalTriggeredOn
    ? `Rivelazioni provenienti da fonti d’intelligence colpiscono ${scandalTriggeredOn.firstName} ${scandalTriggeredOn.lastName} (${scandalTriggeredOn.roleTitle}), aprendo uno scandalo politico a ${gate.target!.capital}.`
    : `Documenti riservati trapelati sulla stampa internazionale incrinano stabilità e consenso dell’esecutivo di ${gate.target!.capital}.`;

  const intel = gate.state.intelligence!;
  const nextIncidents = pushIncident(intel.incidents, {
    day: gate.state.day,
    actorIso,
    targetIso,
    opType: 'extract_dossier',
    outcome: 'success',
    attributed: true,
    headline,
    detail,
  });

  const nextNews =
    actorIso === gate.state.playerNationIso || targetIso === gate.state.playerNationIso
      ? pushIntelNews(gate.state.news, gate.state.day, 'warning', headline, detail, targetIso)
      : gate.state.news;

  let nextState: WorldState = {
    ...gate.state,
    nations: nextNations,
    news: nextNews,
    intelligence: {
      ...intel,
      agencies: {
        ...intel.agencies,
        [actorIso]: nextAgency,
      },
      incidents: nextIncidents,
    },
  };

  return {
    state: nextState,
    ok: true,
    message: scandalTriggeredOn
      ? `Dossier diffuso contro ${gate.target!.name}: scandalo su ${scandalTriggeredOn.firstName} ${scandalTriggeredOn.lastName}, -5 stabilità e -4% consenso.`
      : `Dossier diffuso contro ${gate.target!.name}: -5 stabilità, -4% consenso e -8 CP.`,
  };
}

// ============================================================================
// COVERT OPERATIONS LAUNCH & DAILY RESOLUTION
// ============================================================================

export function launchCovertOperation(
  state: WorldState,
  actorIso: string,
  targetIso: string,
  opType: CovertOpType,
  options?: IntelligenceRollOptions
): IntelligenceActionResult {
  const gate = guardIntelligenceActor(state, actorIso, targetIso, { requireActiveTarget: true });
  if (!gate.ok) return { state: gate.state, ok: false, message: gate.message };

  const bp = COVERT_OPERATIONS[opType];
  if (!bp) {
    return { state: gate.state, ok: false, message: 'Tipologia di operazione coperta non valida.' };
  }

  const preview = computeCovertOpPreview(gate.state, actorIso, targetIso, opType, options?.agentId);
  if (!preview.canLaunch) {
    return {
      state: gate.state,
      ok: false,
      message: preview.reason ?? 'Impossibile avviare l’operazione.',
    };
  }

  const network = gate.agency.networks[targetIso];
  const assignedAgentId = options?.agentId ?? network?.assignedAgentId;
  const chosenAgent = assignedAgentId
    ? gate.agency.agents.find((a) => a.id === assignedAgentId && a.status !== 'arrested')
    : undefined;

  if (options?.agentId && !chosenAgent) {
    return {
      state: gate.state,
      ok: false,
      message: 'Agente selezionato non disponibile per questa missione.',
    };
  }

  const nextActor: Nation = {
    ...gate.actor,
    treasuryB: round2(gate.actor.treasuryB - bp.treasuryCostB),
    politicalCapital: round2(clamp(gate.actor.politicalCapital - bp.politicalCost, 0, 100)),
  };

  const opId = `op_${actorIso}_${targetIso}_${opType}_${gate.state.day}_${gate.agency.activeOperations.length + 1}`;
  const operation: CovertOperation = {
    id: opId,
    type: opType,
    attackerIso: actorIso,
    targetIso,
    startDay: gate.state.day,
    durationDays: bp.durationDays,
    daysLeft: bp.durationDays,
    status: 'running',
    assignedAgentId: chosenAgent?.id,
    rollOverride: options?.rollOverride,
    detectionRollOverride: options?.detectionRollOverride,
  };

  const nextAgents = chosenAgent
    ? gate.agency.agents.map((a) =>
        a.id === chosenAgent.id && a.status === 'ready'
          ? { ...a, status: 'deployed' as const, assignedTargetIso: targetIso }
          : a
      )
    : gate.agency.agents;

  const nextAgency: IntelligenceAgencyState = {
    ...gate.agency,
    intelPoints: round2(clamp(gate.agency.intelPoints - bp.intelPointsCost, 0, 100)),
    agents: nextAgents,
    activeOperations: [...gate.agency.activeOperations, operation],
    opCooldowns: {
      ...gate.agency.opCooldowns,
      [`${opType}:${targetIso}`]: gate.state.day + bp.cooldownDays,
    },
  };

  const nextState: WorldState = {
    ...updateAgencyInState(gate.state, actorIso, nextAgency),
    nations: {
      ...gate.state.nations,
      [actorIso]: nextActor,
    },
  };

  return {
    state: nextState,
    ok: true,
    message: `Operazione "${bp.title}" avviata contro ${gate.target!.name} (${bp.durationDays} giorni, successo stimato ${Math.round(preview.successPct)}%).`,
  };
}

function applyCovertOpSuccess(
  state: WorldState,
  nations: Record<string, Nation>,
  activeWars: WarRecord[],
  agency: IntelligenceAgencyState,
  op: CovertOperation,
  day: number
): {
  agency: IntelligenceAgencyState;
  wars: WarRecord[];
  summary: string;
} {
  const target = nations[op.targetIso];
  const actor = nations[op.attackerIso];
  if (!target || !actor) {
    return { agency, wars: activeWars, summary: 'Bersaglio non più disponibile.' };
  }

  let nextAgency = agency;
  let nextWars = activeWars;
  let summary = '';

  switch (op.type) {
    case 'infiltrate_network': {
      const existing = agency.networks[op.targetIso];
      const nextNet: AgentNetwork = existing
        ? {
            ...existing,
            strength: round1(clamp(existing.strength + 22, 0, 100)),
            infiltration: round1(clamp(existing.infiltration + 18, 0, 100)),
            cover: round1(clamp(existing.cover + 8, 0, 100)),
            compromised: existing.cover + 8 < 25,
            lastActiveDay: day,
          }
        : {
            targetIso: op.targetIso,
            strength: 22,
            cover: 75,
            infiltration: 18,
            compromised: false,
            establishedDay: day,
            lastActiveDay: day,
            assignedAgentId: op.assignedAgentId,
          };
      nextAgency = {
        ...nextAgency,
        networks: { ...nextAgency.networks, [op.targetIso]: nextNet },
      };
      summary = `Rete clandestina in ${target.name} rafforzata (Infiltrazione ${Math.round(nextNet.infiltration)}%, Copertura ${Math.round(nextNet.cover)}%).`;
      break;
    }

    case 'extract_dossier': {
      const prevDossier = agency.dossiers[op.targetIso];
      const nextLevel = round1(clamp((prevDossier?.intelLevel ?? 0) + 28, 0, 100));
      const built = buildDossierInsights(target, nextLevel);
      const nextDossier: SecretDossier = {
        targetIso: op.targetIso,
        intelLevel: nextLevel,
        tier: getDossierTier(nextLevel),
        lastUpdatedDay: day,
        targetLeaderId: built.targetLeaderId,
        findings: built.findings,
        vulnerabilities: built.vulnerabilities,
        lastLeakedDay: prevDossier?.lastLeakedDay,
      };
      nextAgency = {
        ...nextAgency,
        dossiers: { ...nextAgency.dossiers, [op.targetIso]: nextDossier },
      };
      summary = `Dossier su ${target.name} aggiornato al livello ${Math.round(nextLevel)}/100 (${DOSSIER_TIER_LABELS_IT[nextDossier.tier]}).`;
      break;
    }

    case 'disinformation_unrest': {
      const targetAgency = state.intelligence?.agencies[op.targetIso];
      const lockdown = targetAgency?.counterIntelPosture === 'lockdown';
      const unrestDelta = lockdown ? 3.5 : 7;
      const stabilityLoss = lockdown ? 0 : 3.5;

      let updated = shiftNationApproval(
        {
          ...target,
          unrestPct: round2(clamp(target.unrestPct + unrestDelta, 0, 100)),
          stabilityPct: round2(clamp(target.stabilityPct - stabilityLoss, 0, 100)),
        },
        -4.5
      );
      nations[op.targetIso] = updated;
      summary = lockdown
        ? `Campagna di disinformazione parzialmente contenuta dal blocco di sicurezza di ${target.name} (+${unrestDelta} tensioni, -4.5% consenso).`
        : `Campagna di disinformazione riuscita in ${target.name}: +7 tensioni sociali, -4.5% consenso e -3.5 stabilità.`;
      break;
    }

    case 'grid_sabotage': {
      const delayedPlants = target.powerPlants.map((p) =>
        p.buildDaysLeft > 0 ? { ...p, buildDaysLeft: p.buildDaysLeft + 10 } : p
      );
      nations[op.targetIso] = {
        ...target,
        intelGridSabotageDays: Math.max(target.intelGridSabotageDays ?? 0, 25),
        powerPlants: delayedPlants,
      };
      summary = `Sabotaggio della rete elettrica in ${target.name}: blackout e sovraccarichi per 25 giorni, cantieri elettrici ritardati di 10 giorni.`;
      break;
    }

    case 'industrial_cyber_sabotage': {
      const completed = new Set<ResearchNodeId>(target.researchCompleted ?? []);
      const nextProgress: Partial<Record<ResearchNodeId, number>> = {
        ...(target.researchProgress ?? {}),
      };
      for (const node of RESEARCH_NODES) {
        if (completed.has(node.id)) continue;
        const cur = nextProgress[node.id] ?? 0;
        if (cur > 0) {
          nextProgress[node.id] = round1(Math.max(0, cur - 12));
        }
      }
      nations[op.targetIso] = {
        ...target,
        intelCyberSabotageDays: Math.max(target.intelCyberSabotageDays ?? 0, 25),
        infrastructureQuality: round2(clamp(target.infrastructureQuality - 2.5, 5, 100)),
        researchProgress: nextProgress,
      };
      summary = `Intrusione cyber nei distretti industriali di ${target.name}: -2.5 infrastrutture, -12 punti ricerca e 25 giorni di rallentamento tecnologico.`;
      break;
    }

    case 'military_sabotage': {
      const curForces = target.forces ?? defaultForces(target);
      nations[op.targetIso] = {
        ...target,
        forces: {
          land: round2(clamp(curForces.land - 6, 0, 100)),
          air: round2(clamp(curForces.air - 6, 0, 100)),
          sea: round2(clamp(curForces.sea - 6, 0, 100)),
        },
        militaryStrength: round2(clamp(target.militaryStrength - 4, 5, 100)),
      };
      nextWars = activeWars.map((war) => {
        const match =
          (war.attackerIso === op.attackerIso && war.defenderIso === op.targetIso) ||
          (war.attackerIso === op.targetIso && war.defenderIso === op.attackerIso);
        if (!match || (war.phase ?? 'fighting') !== 'fighting') return war;
        const progressDelta = war.attackerIso === op.attackerIso ? 6 : -6;
        return {
          ...war,
          attackerProgress: round2(clamp(war.attackerProgress + progressDelta, -100, 100)),
        };
      });
      summary = `Sabotaggio logistico militare in ${target.name}: -6 alle forze Terra/Aria/Mare e -4 Forza Militare.`;
      break;
    }

    case 'leak_compromat': {
      const roster = ensureNationPoliticians(target);
      const nonPmCandidates = roster.filter(
        (p) => p.ministryId !== null && p.ministryId !== 'head_of_government'
      );
      const picked =
        nonPmCandidates
          .filter((p) => !p.inScandal)
          .sort((a, b) => a.integrity - b.integrity)[0] ?? nonPmCandidates[0];

      let scandalName = '';
      const nextRoster = picked
        ? roster.map((p) => {
            if (p.id === picked.id) {
              scandalName = `${p.firstName} ${p.lastName}`;
              return {
                ...p,
                inScandal: true,
                scandalHeadline: `Rivelazioni compromettenti travolgono ${p.firstName} ${p.lastName} (${p.roleTitle}).`,
              };
            }
            return p;
          })
        : roster;

      nations[op.targetIso] = {
        ...target,
        stabilityPct: round2(clamp(target.stabilityPct - 6, 0, 100)),
        politicalCapital: round2(clamp(target.politicalCapital - 10, 0, 100)),
        politicians: nextRoster,
      };
      summary = scandalName
        ? `Operazione Compromat riuscita a ${target.capital}: scandalo ministeriale su ${scandalName}, -6 stabilità e -10 CP.`
        : `Operazione Compromat riuscita a ${target.capital}: -6 stabilità e -10 Capitale Politico.`;
      break;
    }
  }

  return { agency: nextAgency, wars: nextWars, summary };
}

/**
 * Advances active covert operations by 1 day and resolves completed missions.
 * Note: daily decrement of intelGridSabotageDays and intelCyberSabotageDays occurs in advanceSimulationDay (M2).
 */
export function advanceIntelligenceDay(
  rawState: WorldState,
  options?: IntelligenceRollOptions
): WorldState {
  const state = rawState.intelligence ? rawState : ensureWorldIntelligence(rawState);
  const intel = state.intelligence!;
  const nextAgencies: Record<string, IntelligenceAgencyState> = { ...intel.agencies };
  const nextNations: Record<string, Nation> = { ...state.nations };
  let nextWars = state.activeWars;
  let nextIncidents = intel.incidents;
  let nextNews = state.news;
  let anyChanged = false;

  for (const [actorIso, agency] of Object.entries(intel.agencies)) {
    if (agency.activeOperations.length === 0) continue;
    anyChanged = true;

    let updatedAgency: IntelligenceAgencyState = { ...agency };
    const remainingOps: CovertOperation[] = [];

    for (const op of agency.activeOperations) {
      if (op.status !== 'running') continue;
      const daysLeft = Math.max(0, op.daysLeft - 1);

      if (daysLeft > 0) {
        remainingOps.push({ ...op, daysLeft });
        continue;
      }

      const target = nextNations[op.targetIso];
      const actor = nextNations[actorIso];
      if (!target || !actor || target.occupation === 'annexed' || actor.occupation === 'annexed') {
        if (
          op.assignedAgentId &&
          updatedAgency.networks[op.targetIso]?.assignedAgentId === op.assignedAgentId
        ) {
          updatedAgency = {
            ...updatedAgency,
            networks: {
              ...updatedAgency.networks,
              [op.targetIso]: {
                ...updatedAgency.networks[op.targetIso],
                assignedAgentId: undefined,
              },
            },
          };
        }
        if (op.assignedAgentId) {
          const stillAssignedToNetwork = Object.entries(updatedAgency.networks).some(
            ([netIso, net]) =>
              net.assignedAgentId === op.assignedAgentId &&
              netIso !== op.targetIso &&
              nextNations[netIso]?.occupation !== 'annexed'
          );
          const stillRunningAnotherOp = agency.activeOperations.some(
            (other) =>
              other.id !== op.id &&
              other.status === 'running' &&
              other.assignedAgentId === op.assignedAgentId &&
              nextNations[other.targetIso] &&
              nextNations[other.targetIso].occupation !== 'annexed'
          );
          if (!stillAssignedToNetwork && !stillRunningAnotherOp) {
            updatedAgency = {
              ...updatedAgency,
              agents: updatedAgency.agents.map((a) =>
                a.id === op.assignedAgentId && a.status === 'deployed'
                  ? { ...a, status: 'ready', assignedTargetIso: undefined }
                  : a
              ),
            };
          }
        }
        continue;
      }

      const bp = COVERT_OPERATIONS[op.type];
      const preview = computeCovertOpPreview(
        { ...state, nations: nextNations, intelligence: { ...intel, agencies: nextAgencies } },
        actorIso,
        op.targetIso,
        op.type,
        op.assignedAgentId
      );

      const effectiveOpts: IntelligenceRollOptions = {
        rollOverride: options?.rollOverride ?? op.rollOverride,
        detectionRollOverride: options?.detectionRollOverride ?? op.detectionRollOverride,
        agentId: options?.agentId ?? op.assignedAgentId,
      };
      const { successRoll, detectionRoll } = resolveRolls(
        `op_res:${state.day}:${op.id}`,
        effectiveOpts
      );

      const succeeded = successRoll < preview.successPct;
      const detected = detectionRoll < preview.detectionPct;
      let outcomeDetail = '';

      if (succeeded) {
        const applied = applyCovertOpSuccess(
          state,
          nextNations,
          nextWars,
          updatedAgency,
          op,
          state.day
        );
        updatedAgency = applied.agency;
        nextWars = applied.wars;
        outcomeDetail = applied.summary;

        if (op.assignedAgentId) {
          updatedAgency = {
            ...updatedAgency,
            agents: updatedAgency.agents.map((a) => {
              if (a.id !== op.assignedAgentId) return a;
              const staysDeployed = updatedAgency.networks[op.targetIso]?.assignedAgentId === a.id;
              return {
                ...a,
                operationsCompleted: a.operationsCompleted + 1,
                skill: Math.min(98, a.skill + 1),
                status: staysDeployed ? 'deployed' : 'ready',
                assignedTargetIso: staysDeployed ? op.targetIso : undefined,
              };
            }),
          };
        }
      } else {
        outcomeDetail = `L’operazione "${bp.title}" contro ${target.name} non ha raggiunto gli obiettivi prefissati.`;
      }

      if (detected) {
        const net = updatedAgency.networks[op.targetIso];
        if (net) {
          const nextCover = round1(Math.max(0, net.cover - 30));
          const nextStrength = round1(Math.max(0, net.strength - (succeeded ? 10 : 35)));
          const nextNet: AgentNetwork = {
            ...net,
            cover: nextCover,
            strength: nextStrength,
            compromised: nextCover < 25,
            lastActiveDay: state.day,
          };
          updatedAgency = {
            ...updatedAgency,
            networks: { ...updatedAgency.networks, [op.targetIso]: nextNet },
          };
        }

        if (!succeeded && op.assignedAgentId) {
          const arrested = nextNetIsCritical(updatedAgency.networks[op.targetIso]);
          updatedAgency = {
            ...updatedAgency,
            agents: updatedAgency.agents.map((a) =>
              a.id === op.assignedAgentId
                ? {
                    ...a,
                    status: arrested ? 'arrested' : 'compromised',
                    assignedTargetIso: undefined,
                  }
                : a
            ),
          };
          if (updatedAgency.networks[op.targetIso]?.assignedAgentId === op.assignedAgentId) {
            updatedAgency = {
              ...updatedAgency,
              networks: {
                ...updatedAgency.networks,
                [op.targetIso]: {
                  ...updatedAgency.networks[op.targetIso],
                  assignedAgentId: undefined,
                },
              },
            };
          }
        }

        const relPenalty = succeeded ? -22 : -32;
        adjustBilateralRelations(nextNations, actorIso, op.targetIso, relPenalty);

        const incidentHeadline = succeeded
          ? `${target.name} denuncia attività ostile di ${actor.name} (${bp.shortLabel})`
          : `Tentativo di ${bp.shortLabel} attribuito a ${actor.name} sventato in ${target.name}`;
        const incidentDetail = `${outcomeDetail} Le autorità di ${target.capital} attribuiscono l’azione a ${updatedAgency.acronym}.`;

        nextIncidents = pushIncident(nextIncidents, {
          day: state.day,
          actorIso,
          targetIso: op.targetIso,
          opType: op.type,
          outcome: 'detected',
          attributed: true,
          headline: incidentHeadline,
          detail: incidentDetail,
        });

        if (
          actorIso === state.playerNationIso ||
          op.targetIso === state.playerNationIso
        ) {
          nextNews = pushIntelNews(
            nextNews,
            state.day,
            'critical',
            incidentHeadline,
            incidentDetail,
            op.targetIso
          );
        }
      } else if (succeeded) {
        // Unattributed incident for player-scoped covert successes or major sabotage
        const isOffensiveAlert =
          op.type !== 'infiltrate_network' && op.type !== 'extract_dossier';
        if (isOffensiveAlert || actorIso === state.playerNationIso || op.targetIso === state.playerNationIso) {
          const covertHeadline =
            op.type === 'grid_sabotage'
              ? `Guasto anomalo e sospetto sabotaggio elettrico colpiscono ${target.name}`
              : op.type === 'industrial_cyber_sabotage'
                ? `Attacco cyber paralizza distretti industriali e ricerca in ${target.name}`
                : op.type === 'military_sabotage'
                  ? `Esplosioni e disservizi logistici nelle basi di ${target.name}`
                  : op.type === 'leak_compromat'
                    ? `Fuga di notizie riservate scuote il governo di ${target.name}`
                    : op.type === 'disinformation_unrest'
                      ? `Ondata coordinata di disinformazione alimenta tensioni in ${target.name}`
                      : `Operazione coperta ${updatedAgency.acronym} completata su ${target.name}`;

          nextIncidents = pushIncident(nextIncidents, {
            day: state.day,
            actorIso,
            targetIso: op.targetIso,
            opType: op.type,
            outcome: 'success',
            attributed: false,
            headline: covertHeadline,
            detail: outcomeDetail,
          });

          if (isOffensiveAlert && op.targetIso === state.playerNationIso) {
            nextNews = pushIntelNews(
              nextNews,
              state.day,
              'warning',
              covertHeadline,
              `I servizi di sicurezza segnalano un’azione ostile non rivendicata contro le infrastrutture nazionali.`,
              op.targetIso
            );
          } else if (actorIso === state.playerNationIso) {
            nextNews = pushIntelNews(
              nextNews,
              state.day,
              'info',
              `${updatedAgency.acronym}: missione "${bp.title}" riuscita`,
              outcomeDetail,
              op.targetIso
            );
          }
        }
      } else {
        // Failed quietly
        if (op.assignedAgentId) {
          updatedAgency = {
            ...updatedAgency,
            agents: updatedAgency.agents.map((a) => {
              if (a.id !== op.assignedAgentId) return a;
              const staysDeployed = updatedAgency.networks[op.targetIso]?.assignedAgentId === a.id;
              return {
                ...a,
                status: staysDeployed ? 'deployed' : 'ready',
                assignedTargetIso: staysDeployed ? op.targetIso : undefined,
              };
            }),
          };
        }
        nextIncidents = pushIncident(nextIncidents, {
          day: state.day,
          actorIso,
          targetIso: op.targetIso,
          opType: op.type,
          outcome: 'failed',
          attributed: false,
          headline: `Operazione ${bp.shortLabel} interrotta prima dell’esito`,
          detail: outcomeDetail,
        });
      }
    }

    nextAgencies[actorIso] = {
      ...updatedAgency,
      activeOperations: remainingOps,
    };
  }

  if (!anyChanged) {
    return state;
  }

  return {
    ...state,
    nations: nextNations,
    activeWars: nextWars,
    news: nextNews,
    intelligence: {
      agencies: nextAgencies,
      incidents: nextIncidents,
    },
  };
}

function nextNetIsCritical(net?: AgentNetwork): boolean {
  if (!net) return true;
  return net.cover < 35 || net.strength < 25;
}

// ============================================================================
// MONTHLY SETTLEMENT & AUTONOMOUS AI
// ============================================================================

export function settleIntelligenceMonthly(rawState: WorldState): WorldState {
  const state = rawState.intelligence ? rawState : ensureWorldIntelligence(rawState);
  const intel = state.intelligence!;
  const nextNations: Record<string, Nation> = { ...state.nations };
  const nextAgencies: Record<string, IntelligenceAgencyState> = { ...intel.agencies };

  for (const [iso, agency] of Object.entries(intel.agencies)) {
    const nation = nextNations[iso];
    if (!nation || !nation.isMajor || nation.occupation === 'annexed') continue;

    const budgetCfg = INTEL_BUDGET_CONFIGS[agency.budgetLevel];
    const postureCfg = COUNTER_INTEL_POSTURE_CONFIGS[agency.counterIntelPosture];
    const director = getAgencyDirector(nation);

    // 1. Deduct monthly agency operating cost from treasury
    const nextTreasury = round2(clamp(nation.treasuryB - budgetCfg.monthlyCostB, -250, 2500));
    nextNations[iso] = { ...nation, treasuryB: nextTreasury };

    // 2. Regenerate intelPoints (minus counterintelligence posture upkeep)
    const securityBonus = Math.round(nation.budget.security * 0.8);
    const directorBonus = director ? Math.round((director.competence - 55) / 15) : 0;
    const spymasterBonus = director?.traits.includes('spymaster') ? 2 : 0;
    const netIpGain =
      budgetCfg.monthlyIntelPoints +
      securityBonus +
      directorBonus +
      spymasterBonus -
      postureCfg.monthlyIntelCost;

    const nextIp = round2(clamp(agency.intelPoints + netIpGain, 0, 100));

    // 3. Passive drift on networks and dossiers
    const nextNetworks: Record<string, AgentNetwork> = {};
    const nextDossiers: Record<string, SecretDossier> = { ...agency.dossiers };

    for (const [targetIso, net] of Object.entries(agency.networks)) {
      const target = nextNations[targetIso];
      if (!target || target.occupation === 'annexed') continue;

      const targetAgency = intel.agencies[targetIso];
      const targetPosture = targetAgency?.counterIntelPosture ?? 'passive';
      const coverDelta =
        targetPosture === 'lockdown'
          ? -9
          : targetPosture === 'vigilant'
            ? -4
            : net.compromised
              ? 0
              : net.cover < 85
                ? 2
                : 0;

      const nextCover = round1(clamp(net.cover + coverDelta, 0, 100));
      const compromised = nextCover < 25;

      let nextInfiltration = net.infiltration;
      if (!compromised && nextCover >= 25) {
        const hasAgent = Boolean(net.assignedAgentId);
        const infilGain = hasAgent ? 5 : 2;
        nextInfiltration = round1(clamp(net.infiltration + infilGain, 0, 100));

        // Passive monthly dossier collection from established networks
        if (nextInfiltration >= 15) {
          const prevDos = nextDossiers[targetIso];
          const passiveGain = hasAgent || nextInfiltration >= 45 ? 6 : 3;
          const nextLevel = round1(clamp((prevDos?.intelLevel ?? 0) + passiveGain, 0, 100));
          const built = buildDossierInsights(target, nextLevel);
          nextDossiers[targetIso] = {
            targetIso,
            intelLevel: nextLevel,
            tier: getDossierTier(nextLevel),
            lastUpdatedDay: state.day,
            targetLeaderId: built.targetLeaderId,
            findings: built.findings,
            vulnerabilities: built.vulnerabilities,
            lastLeakedDay: prevDos?.lastLeakedDay,
          };
        }
      }

      nextNetworks[targetIso] = {
        ...net,
        cover: nextCover,
        infiltration: nextInfiltration,
        compromised,
      };
    }

    // 4. Reconcile deployed agents against surviving networks/ops & rehabilitate compromised operatives
    const activeAssignments = new Map<string, string>();
    for (const [targetIso, net] of Object.entries(nextNetworks)) {
      if (net.assignedAgentId) {
        activeAssignments.set(net.assignedAgentId, targetIso);
      }
    }
    for (const op of agency.activeOperations) {
      if (
        op.status === 'running' &&
        op.assignedAgentId &&
        nextNations[op.targetIso] &&
        nextNations[op.targetIso].occupation !== 'annexed' &&
        !activeAssignments.has(op.assignedAgentId)
      ) {
        activeAssignments.set(op.assignedAgentId, op.targetIso);
      }
    }

    const nextAgents = agency.agents.map((a) => {
      if (a.status === 'compromised') {
        return { ...a, status: 'ready' as const, assignedTargetIso: undefined };
      }
      if (a.status === 'deployed') {
        const activeTarget = activeAssignments.get(a.id);
        if (!activeTarget) {
          return { ...a, status: 'ready' as const, assignedTargetIso: undefined };
        }
        if (a.assignedTargetIso !== activeTarget) {
          return { ...a, assignedTargetIso: activeTarget };
        }
      }
      return a;
    });

    nextAgencies[iso] = {
      ...agency,
      intelPoints: nextIp,
      agents: nextAgents,
      networks: nextNetworks,
      dossiers: nextDossiers,
    };
  }

  return {
    ...state,
    nations: nextNations,
    intelligence: {
      ...intel,
      agencies: nextAgencies,
    },
  };
}

export function runAutonomousIntelligenceAI(
  rawState: WorldState,
  options?: IntelligenceRollOptions
): WorldState {
  let state = rawState.intelligence ? rawState : ensureWorldIntelligence(rawState);
  const majorIsos = Object.keys(state.nations).filter(
    (iso) =>
      iso !== state.playerNationIso &&
      state.nations[iso].isMajor === true &&
      state.nations[iso].occupation !== 'annexed'
  );

  let offensiveOpsStarted = 0;
  const maxGlobalOpsPerMonth = 3;

  // Rotate starting offset deterministically by month so all major powers get turns
  const startOffset =
    majorIsos.length > 0 ? deterministicHash(`ai_intel_turn:${state.day}`) % majorIsos.length : 0;

  for (let i = 0; i < majorIsos.length; i++) {
    const iso = majorIsos[(i + startOffset) % majorIsos.length];
    const nation = state.nations[iso];
    const agency = state.intelligence?.agencies[iso];
    if (!nation || !agency) continue;

    // 1. Defensive posture & counterintel sweep
    const atWar = nation.atWarWith.length > 0;
    const recentTargeted = (state.intelligence?.incidents ?? []).some(
      (inc) => inc.targetIso === iso && state.day - inc.day <= 30
    );

    const desiredPosture: CounterIntelPosture =
      atWar && agency.intelPoints >= 20
        ? 'lockdown'
        : (atWar || recentTargeted) && agency.intelPoints >= 12
          ? 'vigilant'
          : agency.intelPoints < 8
            ? 'passive'
            : agency.counterIntelPosture;

    if (desiredPosture !== agency.counterIntelPosture) {
      const postureRes = setCounterIntelPosture(state, iso, desiredPosture);
      if (postureRes.ok) state = postureRes.state;
    }

    const refreshedAgency = state.intelligence?.agencies[iso];
    if (
      refreshedAgency &&
      (atWar || recentTargeted) &&
      refreshedAgency.intelPoints >= 15 &&
      state.day - refreshedAgency.lastSweepDay >= 30
    ) {
      const sweepRes = runCounterIntelSweep(state, iso, options);
      if (sweepRes.ok) state = sweepRes.state;
    }

    // 2. Offensive intelligence AI (globally capped at 3 new ops/month)
    if (offensiveOpsStarted >= maxGlobalOpsPerMonth) continue;

    const currentAgency = state.intelligence?.agencies[iso];
    if (!currentAgency || currentAgency.intelPoints < 12) continue;

    // Prioritize war enemies -> sanctioned targets -> hostile relations (< -20)
    const candidates = Object.values(state.nations)
      .filter((t) => t.isoNum !== iso && t.occupation !== 'annexed')
      .map((t) => {
        const rel = nation.relations[t.isoNum] ?? 0;
        const warScore = nation.atWarWith.includes(t.isoNum) ? 1000 : 0;
        const sanctionScore = nation.sanctionsAgainst.includes(t.isoNum) ? 350 : 0;
        const hostileScore = rel < -20 ? -rel : 0;
        const score = warScore + sanctionScore + hostileScore;
        return { target: t, score, rel };
      })
      .filter((item) => item.score > 20)
      .sort((a, b) => b.score - a.score);

    if (candidates.length === 0) continue;

    const chosen = candidates[0];
    const targetIso = chosen.target.isoNum;
    const net = currentAgency.networks[targetIso];
    const dos = currentAgency.dossiers[targetIso];
    const isAtWarWithTarget = nation.atWarWith.includes(targetIso);

    const candidateOps: CovertOpType[] = [];
    if (!net || net.infiltration < 20) {
      candidateOps.push('infiltrate_network');
    } else if ((dos?.intelLevel ?? 0) < 35) {
      candidateOps.push('extract_dossier');
    } else if (isAtWarWithTarget || chosen.rel < -45) {
      if (isAtWarWithTarget) candidateOps.push('military_sabotage');
      candidateOps.push('grid_sabotage', 'industrial_cyber_sabotage', 'disinformation_unrest');
      if ((dos?.intelLevel ?? 0) >= 70) candidateOps.push('leak_compromat');
      candidateOps.push('extract_dossier', 'infiltrate_network');
    } else {
      candidateOps.push('extract_dossier', 'infiltrate_network');
    }

    for (const opType of candidateOps) {
      const preview = computeCovertOpPreview(state, iso, targetIso, opType);
      if (!preview.canLaunch) continue;
      const launchRes = launchCovertOperation(state, iso, targetIso, opType, options);
      if (launchRes.ok) {
        state = launchRes.state;
        offensiveOpsStarted += 1;
        break;
      }
    }
  }

  return state;
}

export {
  BUDGET_ORDER,
  COUNTER_INTEL_POSTURE_CONFIGS,
  COVERT_OPERATIONS,
  COVERT_OP_ORDER,
  DOSSIER_TIER_LABELS_IT,
  INTEL_BUDGET_CONFIGS,
  POSTURE_ORDER,
  SPECIALTY_LABELS_IT,
};
