import { prependNews } from './politics';
import {
  BlocId,
  Nation,
  ResearchNodeId,
  SanctionInstrument,
  WorldState,
} from './types';

export const SANCTION_INSTRUMENTS: SanctionInstrument[] = ['trade', 'finance', 'energy'];

export const RESEARCH_NODES: Array<{
  id: ResearchNodeId;
  label: string;
  threshold: number;
}> = [
  { id: 'grid_storage', label: 'Accumulo di rete', threshold: 100 },
  { id: 'chip_line', label: 'Linea chip', threshold: 120 },
  { id: 'field_medicine', label: 'Medicina da campo', threshold: 90 },
];

export const BLOC_LABEL: Record<BlocId, string> = {
  western: 'Occidentale',
  eastern: 'Orientale',
  nonaligned: 'Non allineato',
};

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

export function instrumentsFrom(sender: Nation | undefined, targetIso: string): SanctionInstrument[] {
  if (!sender || !sender.sanctionsAgainst.includes(targetIso)) return [];
  const listed = sender.sanctionInstruments?.[targetIso];
  return listed && listed.length > 0 ? listed : [...SANCTION_INSTRUMENTS];
}

export function sanctionPressure(
  nation: Nation,
  nations: Record<string, Nation>
): { trade: number; finance: number; energy: number } {
  let trade = 0;
  let finance = 0;
  let energy = 0;
  for (const iso of nation.sanctionedBy) {
    const instruments = instrumentsFrom(nations[iso], nation.isoNum);
    if (instruments.includes('trade')) trade += 1;
    if (instruments.includes('finance')) finance += 1;
    if (instruments.includes('energy')) energy += 1;
  }
  return { trade, finance, energy };
}

export function withSanctionPressure(
  nations: Record<string, Nation>
): Record<string, Nation> {
  const next: Record<string, Nation> = {};
  for (const [iso, nation] of Object.entries(nations)) {
    const pressure = sanctionPressure(nation, nations);
    next[iso] = {
      ...nation,
      sanctionTrade: pressure.trade,
      sanctionFinance: pressure.finance,
      sanctionEnergy: pressure.energy,
    };
  }
  return next;
}

export function capitalDistanceKm(a: Nation, b: Nation): number {
  const toRad = Math.PI / 180;
  const dLat = (b.lat - a.lat) * toRad;
  const dLon = (b.lon - a.lon) * toRad;
  const lat1 = a.lat * toRad;
  const lat2 = b.lat * toRad;
  const h =
    Math.sin(dLat / 2) ** 2 +
    Math.cos(lat1) * Math.cos(lat2) * Math.sin(dLon / 2) ** 2;
  return 6371 * 2 * Math.atan2(Math.sqrt(h), Math.sqrt(1 - h));
}

export function warFrontFactor(attacker: Nation, defender: Nation): number {
  const km = capitalDistanceKm(attacker, defender);
  return clamp(1.12 - km / 14000, 0.38, 1.08);
}

export function allyDefenseBonus(defender: Nation, nations: Record<string, Nation>): number {
  let allies = 0;
  for (const other of Object.values(nations)) {
    if (other.isoNum === defender.isoNum) continue;
    if (defender.atWarWith.includes(other.isoNum)) continue;
    const shared = other.alliances.some((id) => defender.alliances.includes(id));
    const relation = defender.relations[other.isoNum] ?? 0;
    if (shared && relation >= 40) allies += 1;
  }
  return Math.min(0.18, allies * 0.03);
}

function blocScore(nation: Nation, pole: Nation | undefined, allianceBias: number): number {
  if (!pole) return allianceBias;
  const relation = nation.relations[pole.isoNum] ?? 0;
  const trade = nation.tradePartners.includes(pole.isoNum) ? 12 : 0;
  const sanctioned = nation.sanctionedBy.includes(pole.isoNum) || nation.sanctionsAgainst.includes(pole.isoNum) ? -18 : 0;
  const war = nation.atWarWith.includes(pole.isoNum) ? -40 : 0;
  return relation * 0.45 + trade + sanctioned + war + allianceBias;
}

export function chooseBloc(nation: Nation, nations: Record<string, Nation>): BlocId {
  const westernBias =
    (nation.alliances.includes('NATO') ? 16 : 0) + (nation.alliances.includes('UE') ? 10 : 0);
  const easternBias = nation.alliances.includes('BRICS+') ? 18 : 0;
  const western = Math.max(
    blocScore(nation, nations['840'], westernBias),
    blocScore(nation, nations['276'], westernBias * 0.6)
  );
  const eastern = Math.max(
    blocScore(nation, nations['156'], easternBias),
    blocScore(nation, nations['643'], easternBias)
  );
  if (western < 18 && eastern < 18) return 'nonaligned';
  if (Math.abs(western - eastern) < 6) return 'nonaligned';
  return western > eastern ? 'western' : 'eastern';
}

export function reviewBlocs(state: WorldState, day: number): WorldState {
  const nations: Record<string, Nation> = { ...state.nations };
  let news = state.news;
  for (const iso of Object.keys(nations)) {
    const nation = nations[iso];
    const bloc = chooseBloc(nation, state.nations);
    if (nation.bloc === bloc) continue;
    nations[iso] = { ...nation, bloc };
    if (iso === state.playerNationIso && nation.bloc) {
      news = prependNews(news, {
        day,
        category: 'diplomacy',
        severity: 'info',
        title: `Allineamento aggiornato: ${BLOC_LABEL[bloc]}`,
        body: `La revisione mensile colloca ${nation.name} nel blocco ${BLOC_LABEL[bloc]}.`,
        nationIso: iso,
      });
    }
  }
  return { ...state, nations, news };
}

export function advanceResearch(nation: Nation): { nation: Nation; completed: ResearchNodeId[] } {
  const progress = { ...(nation.researchProgress ?? {}) };
  const completed = [...(nation.researchCompleted ?? [])];
  const gained: ResearchNodeId[] = [];
  const points = Math.max(0.5, nation.budget.researchGreen) * 3.4;
  for (const node of RESEARCH_NODES) {
    if (completed.includes(node.id)) continue;
    const next = (progress[node.id] ?? 0) + points;
    if (next >= node.threshold) {
      progress[node.id] = node.threshold;
      completed.push(node.id);
      gained.push(node.id);
    } else {
      progress[node.id] = Math.round(next * 10) / 10;
    }
  }
  return {
    nation: { ...nation, researchProgress: progress, researchCompleted: completed },
    completed: gained,
  };
}

export function researchDone(nation: Nation, id: ResearchNodeId): boolean {
  return Boolean(nation.researchCompleted?.includes(id));
}
