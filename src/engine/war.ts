import { prependNews } from './politics';
import { allyDefenseBonus, warFrontFactor } from './systems';
import {
  CampaignDirective,
  ForceCommit,
  Nation,
  NationForces,
  NewsItem,
  ReinforcementPriority,
  TreatyTerm,
  WarRecord,
  WorldState,
} from './types';

export const WAR_DECLARE_COST = 25;
export const PEACE_COST = 10;

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

export function defaultForces(nation: Nation): NationForces {
  const mil = nation.militaryStrength || 40;
  const tech = nation.resourceEndowment?.tech ?? 1;
  return {
    land: round2(clamp(mil, 8, 100)),
    air: round2(clamp(mil * (0.62 + Math.min(0.28, tech * 0.12)), 6, 100)),
    sea: round2(clamp(mil * 0.74, 5, 100)),
  };
}

export const DIRECTIVE_LABEL: Record<CampaignDirective, string> = {
  hold: 'Tenere',
  limited: 'Pressione limitata',
  offensive: 'Offensiva',
};

export const PRIORITY_LABEL: Record<ReinforcementPriority, string> = {
  auto: 'Auto',
  high: 'Alta',
  medium: 'Media',
  low: 'Bassa',
};

export function staffCommit(directive: CampaignDirective, effort: number): ForceCommit {
  const mix =
    directive === 'hold'
      ? { land: 0.38, air: 0.42, sea: 0.28 }
      : directive === 'offensive'
        ? { land: 1, air: 0.88, sea: 0.58 }
        : { land: 0.72, air: 0.55, sea: 0.36 };
  return {
    land: Math.round(clamp(effort * mix.land, 0, 100)),
    air: Math.round(clamp(effort * mix.air, 0, 100)),
    sea: Math.round(clamp(effort * mix.sea, 0, 100)),
  };
}

export function defaultCommit(): ForceCommit {
  return staffCommit('limited', 75);
}

export function landMobility(infrastructureQuality: number): number {
  return clamp(0.38 + (infrastructureQuality / 100) * 0.78, 0.38, 1.16);
}

export function fuelReadiness(nation: Nation): number {
  const energy = clamp(0.45 + nation.energyReserveRatio * 0.5, 0.4, 1.15);
  const oilShort = nation.resources?.oilGas?.shortagePct ?? 0;
  const oil = clamp(1 - oilShort / 140, 0.35, 1.05);
  return round2(energy * oil);
}

export function ensureNationWar(nation: Nation): Nation {
  return {
    ...nation,
    forces: nation.forces ?? defaultForces(nation),
  };
}

export function ensureWarRecord(war: WarRecord): WarRecord {
  return {
    ...war,
    attackerCommit: war.attackerCommit ?? defaultCommit(),
    defenderCommit: war.defenderCommit ?? defaultCommit(),
    attackerDirective: war.attackerDirective ?? 'limited',
    defenderDirective: war.defenderDirective ?? 'limited',
    attackerPriority: war.attackerPriority ?? 'auto',
    defenderPriority: war.defenderPriority ?? 'auto',
    phase: war.phase ?? 'fighting',
  };
}

export function ensureWorldWar(state: WorldState): WorldState {
  const nations: Record<string, Nation> = {};
  for (const [iso, nation] of Object.entries(state.nations ?? {})) {
    nations[iso] = ensureNationWar(nation);
  }
  return {
    ...state,
    nations,
    activeWars: (state.activeWars ?? []).map(ensureWarRecord),
  };
}

export function findWar(state: WorldState, isoA: string, isoB: string): WarRecord | undefined {
  return state.activeWars.find(
    (war) =>
      (war.attackerIso === isoA && war.defenderIso === isoB) ||
      (war.attackerIso === isoB && war.defenderIso === isoA)
  );
}

export function playerFrontProgress(war: WarRecord, playerIso: string): number {
  return war.attackerIso === playerIso ? war.attackerProgress : -war.attackerProgress;
}

function commitOf(war: WarRecord, iso: string): ForceCommit {
  if (war.attackerIso === iso) return war.attackerCommit ?? defaultCommit();
  return war.defenderCommit ?? defaultCommit();
}

export function sideCombatPower(
  nation: Nation,
  opponent: Nation,
  commit: ForceCommit,
  role: 'attacker' | 'defender'
): { total: number; land: number; air: number; sea: number; mobility: number; fuel: number } {
  const forces = nation.forces ?? defaultForces(nation);
  const ready = 1 - nation.warExhaustion * 0.004;
  const mobility = landMobility(nation.infrastructureQuality);
  const theater = role === 'attacker' ? landMobility(opponent.infrastructureQuality) : 1;
  const fuel = fuelReadiness(nation);
  const land = forces.land * (commit.land / 100) * mobility * theater * ready;
  const air = forces.air * (commit.air / 100) * fuel * ready;
  const sea = forces.sea * (commit.sea / 100) * fuel * ready;
  return {
    total: land * 1.15 + air * 0.7 + sea * 0.55,
    land,
    air,
    sea,
    mobility: round2(mobility * theater),
    fuel,
  };
}

function committedElsewhere(
  wars: WarRecord[],
  iso: string,
  warId: string,
  branch: keyof ForceCommit
): number {
  let used = 0;
  for (const war of wars) {
    if (war.id === warId) continue;
    if (war.attackerIso !== iso && war.defenderIso !== iso) continue;
    used += commitOf(war, iso)[branch];
  }
  return used;
}

function aiCommit(nation: Nation, role: 'attacker' | 'defender'): ForceCommit {
  const fuel = fuelReadiness(nation);
  return {
    land: role === 'attacker' ? 72 : 78,
    air: Math.round(clamp(38 + fuel * 22, 20, 70)),
    sea: Math.round(clamp(18 + fuel * 16, 10, 45)),
  };
}

function withCommit(war: WarRecord, iso: string, commit: ForceCommit): WarRecord {
  if (war.attackerIso === iso) return { ...war, attackerCommit: commit };
  return { ...war, defenderCommit: commit };
}

function directiveOf(war: WarRecord, iso: string): CampaignDirective {
  return (war.attackerIso === iso ? war.attackerDirective : war.defenderDirective) ?? 'limited';
}

function priorityOf(war: WarRecord, iso: string): ReinforcementPriority {
  return (war.attackerIso === iso ? war.attackerPriority : war.defenderPriority) ?? 'auto';
}

function priorityWeight(priority: ReinforcementPriority): number {
  if (priority === 'high') return 3;
  if (priority === 'low') return 1;
  return 2;
}

function singleFrontEffort(priority: ReinforcementPriority): number {
  if (priority === 'high') return 100;
  if (priority === 'medium') return 70;
  if (priority === 'low') return 40;
  return 75;
}

function withOrder(
  war: WarRecord,
  iso: string,
  directive: CampaignDirective,
  priority: ReinforcementPriority
): WarRecord {
  if (war.attackerIso === iso) {
    return { ...war, attackerDirective: directive, attackerPriority: priority };
  }
  return { ...war, defenderDirective: directive, defenderPriority: priority };
}

export function allocatePlayerFronts(state: WorldState): WorldState {
  const playerIso = state.playerNationIso;
  const fronts = state.activeWars.filter(
    (war) =>
      (war.phase ?? 'fighting') === 'fighting' &&
      (war.attackerIso === playerIso || war.defenderIso === playerIso)
  );
  if (fronts.length === 0) return state;

  const weights = fronts.map((war) => priorityWeight(priorityOf(ensureWarRecord(war), playerIso)));
  const weightSum = weights.reduce((sum, weight) => sum + weight, 0);

  return {
    ...state,
    activeWars: state.activeWars.map((raw) => {
      const index = fronts.findIndex((front) => front.id === raw.id);
      if (index < 0) return raw;
      const war = ensureWarRecord(raw);
      const effort =
        fronts.length === 1
          ? singleFrontEffort(priorityOf(war, playerIso))
          : Math.round((100 * weights[index]) / weightSum);
      return withCommit(war, playerIso, staffCommit(directiveOf(war, playerIso), effort));
    }),
  };
}

function requirePlayerFront(
  state: WorldState,
  warId: string
): { war: WarRecord } | { error: string } {
  if (state.playerRole !== 'government') {
    return { error: 'Sei all’opposizione: solo il Governo dirige la campagna.' };
  }
  const war = state.activeWars.find((item) => item.id === warId);
  if (!war || (war.phase ?? 'fighting') !== 'fighting') {
    return { error: 'Questo fronte non accetta più ordini.' };
  }
  if (war.attackerIso !== state.playerNationIso && war.defenderIso !== state.playerNationIso) {
    return { error: 'Puoi dirigere solo i tuoi fronti.' };
  }
  return { war };
}

export function setWarDirective(
  state: WorldState,
  warId: string,
  directive: CampaignDirective
): { state: WorldState; ok: boolean; message: string } {
  const gate = requirePlayerFront(state, warId);
  if ('error' in gate) return { state, ok: false, message: gate.error };
  const playerIso = state.playerNationIso;
  const war = ensureWarRecord(gate.war);
  const next = allocatePlayerFronts({
    ...state,
    activeWars: state.activeWars.map((item) =>
      item.id === warId ? withOrder(war, playerIso, directive, priorityOf(war, playerIso)) : item
    ),
  });
  return {
    state: next,
    ok: true,
    message: `Direttiva: ${DIRECTIVE_LABEL[directive]}. Lo stato maggiore schiera le forze.`,
  };
}

export function setWarPriority(
  state: WorldState,
  warId: string,
  priority: ReinforcementPriority
): { state: WorldState; ok: boolean; message: string } {
  const gate = requirePlayerFront(state, warId);
  if ('error' in gate) return { state, ok: false, message: gate.error };
  const playerIso = state.playerNationIso;
  const war = ensureWarRecord(gate.war);
  const next = allocatePlayerFronts({
    ...state,
    activeWars: state.activeWars.map((item) =>
      item.id === warId ? withOrder(war, playerIso, directiveOf(war, playerIso), priority) : item
    ),
  });
  return {
    state: next,
    ok: true,
    message: `Priorità rinforzi: ${PRIORITY_LABEL[priority]}.`,
  };
}

export function frontBrief(
  state: WorldState,
  war: WarRecord,
  playerIso: string
): {
  control: number;
  air: number;
  sea: number;
  supply: number;
  ownPower: number;
  enemyPower: number;
  causes: string[];
} {
  const ready = ensureWarRecord(war);
  const enemyIso = ready.attackerIso === playerIso ? ready.defenderIso : ready.attackerIso;
  const player = state.nations[playerIso];
  const enemy = state.nations[enemyIso];
  const playerRole = ready.attackerIso === playerIso ? 'attacker' : 'defender';
  const enemyRole = playerRole === 'attacker' ? 'defender' : 'attacker';
  const own = sideCombatPower(player, enemy, commitOf(ready, playerIso), playerRole);
  const foe = sideCombatPower(enemy, player, commitOf(ready, enemyIso), enemyRole);
  const enemyPower =
    playerRole === 'attacker' ? foe.total * (1 + allyDefenseBonus(enemy, state.nations)) : foe.total;
  const ownPower =
    playerRole === 'defender' ? own.total * (1 + allyDefenseBonus(player, state.nations)) : own.total;
  const progress = playerFrontProgress(ready, playerIso);
  const causes: string[] = [];
  if (own.mobility < 0.72) causes.push('Le infrastrutture rallentano i mezzi di terra.');
  if (playerRole === 'attacker' && landMobility(enemy.infrastructureQuality) < 0.7) {
    causes.push('Il teatro nemico ha strade scarse: l’avanzata di terra costa di più.');
  }
  if (own.fuel < 0.78) causes.push('Energia o petrolio scarsi: aria e mare rendono poco.');
  if (warFrontFactor(ready.attackerIso === playerIso ? player : enemy, ready.attackerIso === playerIso ? enemy : player) < 0.72) {
    causes.push('La distanza tra le capitali allunga il fronte.');
  }
  if (ownPower + 1 < enemyPower) causes.push('La potenza schierata è sotto quella avversaria.');
  else causes.push('La potenza schierata regge il confronto.');
  if (progress <= -20) causes.push('Il fronte arretra: prima di alzare la direttiva, guarda il rifornimento.');

  const airShare = own.air + foe.air <= 0 ? 50 : (own.air / (own.air + foe.air)) * 100;
  const seaShare = own.sea + foe.sea <= 0 ? 50 : (own.sea / (own.sea + foe.sea)) * 100;
  return {
    control: Math.round(clamp((progress + 100) / 2, 0, 100)),
    air: Math.round(clamp(airShare, 0, 100)),
    sea: Math.round(clamp(seaShare, 0, 100)),
    supply: Math.round(clamp(Math.min(own.mobility, own.fuel) * 100, 0, 100)),
    ownPower: round2(ownPower),
    enemyPower: round2(enemyPower),
    causes,
  };
}

export function setWarCommit(
  state: WorldState,
  warId: string,
  commit: ForceCommit
): { state: WorldState; ok: boolean; message: string } {
  if (state.playerRole !== 'government') {
    return { state, ok: false, message: 'Sei all’opposizione: solo il Governo schiera le forze.' };
  }
  const war = state.activeWars.find((item) => item.id === warId);
  if (!war || (war.phase ?? 'fighting') !== 'fighting') {
    return { state, ok: false, message: 'Questo fronte non accetta più ordini di schieramento.' };
  }
  const playerIso = state.playerNationIso;
  if (war.attackerIso !== playerIso && war.defenderIso !== playerIso) {
    return { state, ok: false, message: 'Puoi schierare forze solo sui tuoi fronti.' };
  }

  const nextCommit: ForceCommit = {
    land: Math.round(clamp(commit.land, 0, 100)),
    air: Math.round(clamp(commit.air, 0, 100)),
    sea: Math.round(clamp(commit.sea, 0, 100)),
  };
  for (const branch of ['land', 'air', 'sea'] as const) {
    const free = 100 - committedElsewhere(state.activeWars, playerIso, warId, branch);
    if (nextCommit[branch] > free) {
      return {
        state,
        ok: false,
        message: `Forze ${branch === 'land' ? 'di terra' : branch === 'air' ? 'aeree' : 'navali'} insufficienti: restano ${free} punti su questo fronte.`,
      };
    }
  }

  return {
    state: {
      ...state,
      activeWars: state.activeWars.map((item) =>
        item.id === warId ? withCommit(ensureWarRecord(item), playerIso, nextCommit) : item
      ),
    },
    ok: true,
    message: 'Schieramento aggiornato.',
  };
}

function endHostilities(
  nations: Record<string, Nation>,
  winnerIso: string,
  loserIso: string
): void {
  const winner = nations[winnerIso];
  const loser = nations[loserIso];
  if (!winner || !loser) return;
  nations[winnerIso] = {
    ...winner,
    atWarWith: winner.atWarWith.filter((id) => id !== loserIso),
    warExhaustion: round2(Math.max(0, winner.warExhaustion - 20)),
    stabilityPct: round2(clamp(winner.stabilityPct + 4, 0, 100)),
  };
  nations[loserIso] = {
    ...loser,
    atWarWith: loser.atWarWith.filter((id) => id !== winnerIso),
    warExhaustion: round2(Math.max(0, loser.warExhaustion - 20)),
    stabilityPct: round2(clamp(loser.stabilityPct + 2, 0, 100)),
    relations: { ...loser.relations, [winnerIso]: -35 },
  };
  nations[winnerIso] = {
    ...nations[winnerIso],
    relations: { ...nations[winnerIso].relations, [loserIso]: -35 },
  };
}

function applyTreatyToNations(
  nations: Record<string, Nation>,
  winnerIso: string,
  loserIso: string,
  term: TreatyTerm
): string {
  const winner = nations[winnerIso];
  const loser = nations[loserIso];
  if (!winner || !loser) return 'Trattato non applicabile.';

  if (term === 'reparations') {
    const purse = Math.max(0, loser.treasuryB);
    const paid = round2(Math.min(purse, Math.max(2, loser.gdpB * 0.04)));
    nations[loserIso] = { ...loser, treasuryB: round2(loser.treasuryB - paid) };
    nations[winnerIso] = { ...winner, treasuryB: round2(winner.treasuryB + paid) };
    endHostilities(nations, winnerIso, loserIso);
    return `${loser.name} paga riparazioni per ${paid.toFixed(1)} miliardi.`;
  }

  if (term === 'occupation' || term === 'annexation') {
    nations[loserIso] = {
      ...loser,
      controllerIso: winnerIso,
      occupation: term === 'annexation' ? 'annexed' : 'occupied',
      stabilityPct: round2(clamp(loser.stabilityPct - 8, 0, 100)),
    };
    endHostilities(nations, winnerIso, loserIso);
    return term === 'annexation'
      ? `${loser.name} è ammesso come territorio di ${winner.name}.`
      : `${winner.name} occupa ${loser.name}.`;
  }

  endHostilities(nations, winnerIso, loserIso);
  return `Cessate il fuoco tra ${winner.name} e ${loser.name}, senza cessioni.`;
}

export function settleWarTreaty(
  state: WorldState,
  warId: string,
  term: TreatyTerm
): { state: WorldState; ok: boolean; message: string } {
  if (state.playerRole !== 'government') {
    return { state, ok: false, message: 'Sei all’opposizione: solo il Governo firma i trattati.' };
  }
  const war = state.activeWars.find((item) => item.id === warId);
  if (!war || war.phase !== 'capitulated' || !war.winnerIso || !war.loserIso) {
    return { state, ok: false, message: 'Il trattato si firma solo dopo la capitolazione.' };
  }
  if (war.winnerIso !== state.playerNationIso) {
    return { state, ok: false, message: 'Solo il vincitore detta i termini del trattato.' };
  }

  const nations = { ...state.nations };
  const detail = applyTreatyToNations(nations, war.winnerIso, war.loserIso, term);
  const winner = nations[war.winnerIso];
  const loser = nations[war.loserIso];
  return {
    state: {
      ...state,
      nations,
      activeWars: state.activeWars.filter((item) => item.id !== warId),
      news: prependNews(state.news, {
        day: state.day,
        category: 'war',
        severity: 'warning',
        title: `Trattato firmato: ${winner?.name ?? war.winnerIso} e ${loser?.name ?? war.loserIso}`,
        body: detail,
        nationIso: war.loserIso,
      }),
    },
    ok: true,
    message: detail,
  };
}

function capitulation(
  war: WarRecord,
  atk: Nation,
  def: Nation
): { winnerIso: string; loserIso: string } | null {
  const atkBroken = war.attackerProgress <= -100 || (atk.warExhaustion >= 78 && war.attackerProgress <= -55);
  const defBroken = war.attackerProgress >= 100 || (def.warExhaustion >= 78 && war.attackerProgress >= 55);
  if (defBroken && !atkBroken) return { winnerIso: atk.isoNum, loserIso: def.isoNum };
  if (atkBroken && !defBroken) return { winnerIso: def.isoNum, loserIso: atk.isoNum };
  if (atkBroken && defBroken) {
    return war.attackerProgress >= 0
      ? { winnerIso: atk.isoNum, loserIso: def.isoNum }
      : { winnerIso: def.isoNum, loserIso: atk.isoNum };
  }
  if (atk.warExhaustion > 88 && def.warExhaustion > 88) {
    return war.attackerProgress >= 0
      ? { winnerIso: atk.isoNum, loserIso: def.isoNum }
      : { winnerIso: def.isoNum, loserIso: atk.isoNum };
  }
  return null;
}

function attrit(nation: Nation, commit: ForceCommit): Nation {
  const forces = nation.forces ?? defaultForces(nation);
  return {
    ...nation,
    forces: {
      land: round2(clamp(forces.land - 0.035 * (commit.land / 100), 4, 100)),
      air: round2(clamp(forces.air - 0.03 * (commit.air / 100), 3, 100)),
      sea: round2(clamp(forces.sea - 0.025 * (commit.sea / 100), 3, 100)),
    },
  };
}

export function recoverForces(nation: Nation): Nation {
  const current = nation.forces ?? defaultForces(nation);
  const target = defaultForces(nation);
  const rate = nation.atWarWith.length > 0 ? 0.04 : 0.1;
  return {
    ...nation,
    forces: {
      land: round2(current.land * (1 - rate) + target.land * rate),
      air: round2(current.air * (1 - rate) + target.air * rate),
      sea: round2(current.sea * (1 - rate) + target.sea * rate),
    },
  };
}

export function advanceWars(
  wars: WarRecord[],
  nationsIn: Record<string, Nation>,
  playerIso: string,
  day: number,
  newsIn: NewsItem[]
): { wars: WarRecord[]; nations: Record<string, Nation>; news: NewsItem[] } {
  const nations: Record<string, Nation> = { ...nationsIn };
  let news = newsIn;
  const nextWars: WarRecord[] = [];

  for (const raw of wars) {
    let war = ensureWarRecord(raw);
    const atk0 = nations[war.attackerIso];
    const def0 = nations[war.defenderIso];
    if (!atk0 || !def0) continue;
    nations[war.attackerIso] = ensureNationWar(atk0);
    nations[war.defenderIso] = ensureNationWar(def0);

    if (war.phase === 'capitulated') {
      if (war.winnerIso && war.winnerIso !== playerIso && war.loserIso) {
        const detail = applyTreatyToNations(nations, war.winnerIso, war.loserIso, 'occupation');
        news = prependNews(news, {
          day,
          category: 'war',
          severity: 'critical',
          title: `Capitolazione: ${nations[war.loserIso]?.name ?? war.loserIso}`,
          body: detail,
          nationIso: war.loserIso,
        });
        continue;
      }
      nextWars.push(war);
      continue;
    }

    if (war.attackerIso !== playerIso) {
      war = withCommit(war, war.attackerIso, aiCommit(nations[war.attackerIso], 'attacker'));
    }
    if (war.defenderIso !== playerIso) {
      war = withCommit(war, war.defenderIso, aiCommit(nations[war.defenderIso], 'defender'));
    }

    const atk = nations[war.attackerIso];
    const def = nations[war.defenderIso];
    const atkPower = sideCombatPower(atk, def, war.attackerCommit ?? defaultCommit(), 'attacker').total;
    const defPower =
      sideCombatPower(def, atk, war.defenderCommit ?? defaultCommit(), 'defender').total *
      (1 + allyDefenseBonus(def, nations));
    const pace = (landMobility(atk.infrastructureQuality) + landMobility(def.infrastructureQuality)) / 2;
    const delta = clamp((atkPower - defPower) * 0.04 * warFrontFactor(atk, def) * pace, -1.6, 1.6);

    const updated: WarRecord = {
      ...war,
      attackerProgress: round2(clamp(war.attackerProgress + delta, -100, 100)),
      intensity: round2(clamp(war.intensity * 0.999 + 0.05, 25, 100)),
    };

    nations[war.attackerIso] = attrit(
      { ...atk, warExhaustion: round2(clamp(atk.warExhaustion + 0.25, 0, 100)) },
      updated.attackerCommit ?? defaultCommit()
    );
    nations[war.defenderIso] = attrit(
      { ...def, warExhaustion: round2(clamp(def.warExhaustion + 0.25, 0, 100)) },
      updated.defenderCommit ?? defaultCommit()
    );

    const ended = capitulation(updated, nations[war.attackerIso], nations[war.defenderIso]);
    const involvesPlayer = war.attackerIso === playerIso || war.defenderIso === playerIso;
    if (!ended) {
      nextWars.push(updated);
      continue;
    }

    const winner = nations[ended.winnerIso];
    const loser = nations[ended.loserIso];
    if (involvesPlayer && ended.winnerIso === playerIso) {
      nextWars.push({
        ...updated,
        phase: 'capitulated',
        winnerIso: ended.winnerIso,
        loserIso: ended.loserIso,
      });
      news = prependNews(news, {
        day,
        category: 'war',
        severity: 'critical',
        title: `${loser.name} capitola davanti a ${winner.name}`,
        body: 'Il fronte è crollato. Dalla sezione Guerra puoi dettare il trattato.',
        nationIso: loser.isoNum,
      });
      continue;
    }

    const mutual = nations[war.attackerIso].warExhaustion > 88 && nations[war.defenderIso].warExhaustion > 88;
    const term: TreatyTerm = mutual && Math.abs(updated.attackerProgress) < 55 ? 'status_quo' : 'occupation';
    const detail = applyTreatyToNations(nations, ended.winnerIso, ended.loserIso, term);
    news = prependNews(news, {
      day,
      category: 'war',
      severity: 'warning',
      title: mutual ? `Armistizio tra ${atk.name} e ${def.name}` : `${loser.name} cede il fronte a ${winner.name}`,
      body: detail,
      nationIso: loser.isoNum,
    });
  }

  return { wars: nextWars, nations, news };
}

export function ceasefireRefusal(state: WorldState, targetIso: string): string | null {
  const war = findWar(state, state.playerNationIso, targetIso);
  if (!war) return null;
  if ((war.phase ?? 'fighting') === 'capitulated') {
    return 'La guerra è già decisa: il trattato si firma dalla sezione Guerra.';
  }
  const progress = playerFrontProgress(war, state.playerNationIso);
  const opponent = state.nations[targetIso];
  if (progress < -20 && opponent && opponent.warExhaustion < 55) {
    return `${opponent.name} rifiuta la pace: il fronte è a tuo sfavore (${Math.round(progress)}) e il loro logoramento è ancora basso (${Math.round(opponent.warExhaustion)}%).`;
  }
  return null;
}
