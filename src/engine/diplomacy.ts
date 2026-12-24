import { getCabinetMap } from '../data/politicians';
import { computeCabinetModifiers } from './cabinet';
import { applyEuFederationMilestone, computeWeightedApproval, prependNews } from './politics';
import { AllianceId, Nation, SanctionInstrument, WarRecord, WorldState } from './types';
import { SANCTION_INSTRUMENTS } from './systems';
import {
  TREATY_CATALOG,
  ensureWorldDiplomacy,
  terminateTreatiesForWar,
} from './diplomacyAdvanced';
import { allocatePlayerFronts, ceasefireRefusal, defaultCommit, PEACE_COST, WAR_DECLARE_COST } from './war';

export type DiplomaticActionId =
  | 'improve'
  | 'denounce'
  | 'trade_deal'
  | 'energy_deal'
  | 'alliance_request'
  | 'sanction'
  | 'lift_sanction'
  | 'aid'
  | 'declare_war'
  | 'propose_peace'
  | 'push_eu_federation';

function clamp(v: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, v));
}

function round2(v: number): number {
  return Math.round(v * 100) / 100;
}

function getRelation(nation: Nation, otherIso: string): number {
  return nation.relations[otherIso] ?? 0;
}

function withUpdatedRelation(nation: Nation, otherIso: string, newVal: number): Nation {
  return {
    ...nation,
    relations: {
      ...nation.relations,
      [otherIso]: Math.round(clamp(newVal, -100, 100)),
    },
  };
}

function addUnique(list: string[], item: string): string[] {
  return list.includes(item) ? list : [...list, item];
}

function removeItem(list: string[], item: string): string[] {
  return list.filter((x) => x !== item);
}

function shiftGroups(
  nation: Nation,
  deltas: Partial<Record<Nation['socialGroups'][number]['id'], number>>
): Nation {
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

export function performDiplomaticAction(
  state: WorldState,
  targetIso: string,
  action: DiplomaticActionId,
  options?: { instruments?: SanctionInstrument[] }
): { state: WorldState; ok: boolean; message: string } {
  const playerIso = state.playerNationIso;
  if (targetIso === playerIso) {
    return {
      state,
      ok: false,
      message: 'Non puoi intraprendere azioni diplomatiche verso la tua stessa nazione.',
    };
  }

  if (state.playerRole !== 'government') {
    return {
      state,
      ok: false,
      message: 'Sei all’opposizione: solo il Governo in carica gestisce la politica estera.',
    };
  }

  const player = state.nations[playerIso];
  const target = state.nations[targetIso];
  if (!player || !target) {
    return { state, ok: false, message: 'Nazione selezionata non trovata.' };
  }

  const rel = getRelation(player, targetIso);
  const isAtWar = player.atWarWith.includes(targetIso);
  const isSanctioning = player.sanctionsAgainst.includes(targetIso);
  const isSanctionedBy = player.sanctionedBy.includes(targetIso);
  const dipMult =
    player.politicians && player.politicians.length > 0
      ? clamp(1 + computeCabinetModifiers(player).diplomacyBonus, 0.75, 1.45)
      : 1.0;
  const foreignMin =
    player.politicians && player.politicians.length > 0
      ? getCabinetMap(player).foreign
      : null;
  const foreignMinLabel = foreignMin
    ? `Il Ministro ${foreignMin.firstName} ${foreignMin.lastName}`
    : 'Il Ministero degli Esteri';

  const commit = (
    nextPlayer: Nation,
    nextTarget: Nation,
    message: string,
    opts?: {
      newsTitle?: string;
      newsBody?: string;
      newsCategory?: 'diplomacy' | 'war' | 'economy' | 'energy';
      newsSeverity?: 'info' | 'warning' | 'critical';
      activeWars?: WarRecord[];
      euFederationProgress?: number;
    }
  ): { state: WorldState; ok: boolean; message: string } => {
    let news = state.news;
    if (opts?.newsTitle && opts?.newsBody) {
      news = prependNews(news, {
        day: state.day,
        category: opts.newsCategory ?? 'diplomacy',
        severity: opts.newsSeverity ?? 'info',
        title: opts.newsTitle,
        body: opts.newsBody,
        nationIso: targetIso,
      });
    }

    let nextState: WorldState = {
      ...state,
      euFederationProgress: opts?.euFederationProgress ?? state.euFederationProgress,
      activeWars: opts?.activeWars ?? state.activeWars,
      nations: {
        ...state.nations,
        [playerIso]: nextPlayer,
        [targetIso]: nextTarget,
      },
      news,
    };

    if (nextState.euFederationProgress >= 100 && !nextState.euFederated) {
      nextState = applyEuFederationMilestone(nextState);
    }

    return { state: nextState, ok: true, message };
  };

  switch (action) {
    case 'improve': {
      const cost = 5;
      if (isAtWar) {
        return {
          state,
          ok: false,
          message: `Sei in guerra con ${target.name}: proponi prima un trattato di pace.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }
      const relGain = Math.round(14 * dipMult);
      const nextRel = clamp(rel + relGain, -100, 100);
      const nextPlayer = withUpdatedRelation(
        { ...player, politicalCapital: round2(player.politicalCapital - cost) },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(target, playerIso, nextRel);
      return commit(
        nextPlayer,
        nextTarget,
        `Missione diplomatica positiva con ${target.name} (+${relGain} → ${nextRel > 0 ? '+' : ''}${Math.round(nextRel)}).`,
        {
          newsTitle: `Distensione diplomatica tra ${player.name} e ${target.name}`,
          newsBody: `${foreignMinLabel} apre un nuovo canale di dialogo bilaterale con ${target.capital}, rafforzando la fiducia reciproca.`,
        }
      );
    }

    case 'denounce': {
      const cost = 4;
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }
      const nextRel = clamp(rel - 22, -100, 100);
      const nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          stabilityPct: round2(clamp(player.stabilityPct + 1, 0, 100)),
        },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(target, playerIso, nextRel);
      return commit(
        nextPlayer,
        nextTarget,
        `Hai condannato pubblicamente la linea politica di ${target.name} (relazioni: ${Math.round(nextRel)}).`,
        {
          newsTitle: `${player.name} condanna ufficialmente ${target.name}`,
          newsBody: `Dure dichiarazioni diplomatiche raffreddano i rapporti bilaterali tra ${player.capital} e ${target.capital}.`,
          newsSeverity: 'warning',
        }
      );
    }

    case 'trade_deal': {
      const cost = 10;
      if (isAtWar || isSanctioning || isSanctionedBy) {
        return {
          state,
          ok: false,
          message: `Impossibile firmare un accordo commerciale con ${target.name} in presenza di guerra o sanzioni.`,
        };
      }
      if (player.tradePartners.includes(targetIso)) {
        return {
          state,
          ok: false,
          message: `Esiste già un accordo commerciale attivo con ${target.name}.`,
        };
      }
      if (rel < 20) {
        return {
          state,
          ok: false,
          message: `Relazioni insufficienti con ${target.name} (${rel}): servono almeno +20 per un accordo commerciale.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }
      const nextRel = clamp(rel + 10, -100, 100);
      let nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          tradePartners: addUnique(player.tradePartners, targetIso),
        },
        targetIso,
        nextRel
      );
      nextPlayer = shiftGroups(nextPlayer, { business: 3, workers: 1 });

      const nextTarget = withUpdatedRelation(
        {
          ...target,
          tradePartners: addUnique(target.tradePartners, playerIso),
        },
        playerIso,
        nextRel
      );

      const res = commit(
        nextPlayer,
        nextTarget,
        `Firmato accordo commerciale strategico con ${target.name}! Export e catene di fornitura rafforzati.`,
        {
          newsTitle: `Accordo Commerciale siglato tra ${player.name} e ${target.name}`,
          newsBody: `Riduzione delle barriere doganali e nuove commesse industriali spingono l’interscambio bilaterale.`,
          newsCategory: 'economy',
        }
      );
      const hydrated = ensureWorldDiplomacy(res.state);
      const dip = hydrated.diplomacy!;
      const alreadyHasTreaty = dip.treaties.some(
        (t) =>
          t.active &&
          t.type === 'preferential_trade' &&
          ((t.signatoryA === playerIso && t.signatoryB === targetIso) ||
            (t.signatoryA === targetIso && t.signatoryB === playerIso))
      );
      if (alreadyHasTreaty) return { ...res, state: hydrated };
      const meta = TREATY_CATALOG.preferential_trade;
      return {
        ...res,
        state: {
          ...hydrated,
          diplomacy: {
            ...dip,
            treaties: [
              {
                id: `treaty_preferential_trade_${playerIso}_${targetIso}_${state.day}`,
                type: 'preferential_trade',
                title: `${meta.label} ${player.name}–${target.name}`,
                signatoryA: playerIso,
                signatoryB: targetIso,
                signedDay: state.day,
                expiresDay: state.day + meta.durationDays,
                active: true,
                level: 1,
                monthlyBonusSummary: meta.monthlyBonusSummary,
              },
              ...dip.treaties,
            ],
          },
        },
      };
    }

    case 'energy_deal': {
      const cost = 12;
      const feeB = 2;
      if (isAtWar || isSanctioning || isSanctionedBy) {
        return {
          state,
          ok: false,
          message: `Impossibile stipulare forniture energetiche con ${target.name} durante conflitti o sanzioni.`,
        };
      }
      if (player.energyPartners.includes(targetIso)) {
        return {
          state,
          ok: false,
          message: `Hai già un partenariato energetico attivo con ${target.name}.`,
        };
      }
      if (rel < 25) {
        return {
          state,
          ok: false,
          message: `Relazioni insufficienti con ${target.name} (${rel}): servono almeno +25 per un accordo energetico.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }
      if (player.treasuryB <= -30) {
        return {
          state,
          ok: false,
          message: `Cassa pubblica esaurita: impossibile finanziare le interconnessioni energetiche (-$2B).`,
        };
      }

      const nextRel = clamp(rel + 8, -100, 100);
      let nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          treasuryB: round2(player.treasuryB - feeB),
          energyPartners: addUnique(player.energyPartners, targetIso),
        },
        targetIso,
        nextRel
      );
      nextPlayer = shiftGroups(nextPlayer, { business: 2, workers: 2 });

      const nextTarget = withUpdatedRelation(
        {
          ...target,
          energyPartners: addUnique(target.energyPartners, playerIso),
        },
        playerIso,
        nextRel
      );

      const res = commit(
        nextPlayer,
        nextTarget,
        `Accordo energetico firmato con ${target.name}! Sicurezza di gas ed energia rafforzata.`,
        {
          newsTitle: `Intesa Energetica tra ${player.name} e ${target.name}`,
          newsBody: `Nuovi contratti di fornitura a lungo termine e interconnessioni riducono il rischio di shock energetici.`,
          newsCategory: 'energy',
        }
      );
      const hydrated = ensureWorldDiplomacy(res.state);
      const dip = hydrated.diplomacy!;
      const alreadyHasTreaty = dip.treaties.some(
        (t) =>
          t.active &&
          t.type === 'energy_corridor' &&
          ((t.signatoryA === playerIso && t.signatoryB === targetIso) ||
            (t.signatoryA === targetIso && t.signatoryB === playerIso))
      );
      if (alreadyHasTreaty) return { ...res, state: hydrated };
      const meta = TREATY_CATALOG.energy_corridor;
      return {
        ...res,
        state: {
          ...hydrated,
          diplomacy: {
            ...dip,
            treaties: [
              {
                id: `treaty_energy_corridor_${playerIso}_${targetIso}_${state.day}`,
                type: 'energy_corridor',
                title: `${meta.label} ${player.name}–${target.name}`,
                signatoryA: playerIso,
                signatoryB: targetIso,
                signedDay: state.day,
                expiresDay: state.day + meta.durationDays,
                active: true,
                level: 1,
                monthlyBonusSummary: meta.monthlyBonusSummary,
              },
              ...dip.treaties,
            ],
          },
        },
      };
    }

    case 'alliance_request': {
      const cost = 18;
      if (isAtWar || isSanctioning || isSanctionedBy) {
        return {
          state,
          ok: false,
          message: `Impossibile formare un’alleanza con ${target.name} in presenza di guerra o sanzioni.`,
        };
      }
      if (rel < 60) {
        return {
          state,
          ok: false,
          message: `Servono relazioni di almeno +60 con ${target.name} per proporre un’alleanza strategica (attuali: ${rel}).`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }

      const sharedAlliances = player.alliances.filter((a) => target.alliances.includes(a));
      const targetExclusive = target.alliances.find((a) => !player.alliances.includes(a));
      const playerExclusive = player.alliances.find((a) => !target.alliances.includes(a));

      let nextPlayerAlliances: AllianceId[] = [...player.alliances];
      let nextTargetAlliances: AllianceId[] = [...target.alliances];
      let allianceDesc = 'alleanza strategica bilaterale';

      if (targetExclusive) {
        nextPlayerAlliances = [...nextPlayerAlliances, targetExclusive];
        allianceDesc = `ingresso nel blocco ${targetExclusive}`;
      } else if (playerExclusive) {
        nextTargetAlliances = [...nextTargetAlliances, playerExclusive];
        allianceDesc = `adesione di ${target.name} al blocco ${playerExclusive}`;
      } else if (sharedAlliances.length > 0 && player.tradePartners.includes(targetIso)) {
        return {
          state,
          ok: false,
          message: `Sei già pienamente alleato con ${target.name} (${sharedAlliances.join(', ')}).`,
        };
      }

      const nextRel = clamp(rel + 15, -100, 100);
      const nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          alliances: nextPlayerAlliances,
          tradePartners: addUnique(player.tradePartners, targetIso),
          stabilityPct: round2(clamp(player.stabilityPct + 2, 0, 100)),
        },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(
        {
          ...target,
          alliances: nextTargetAlliances,
          tradePartners: addUnique(target.tradePartners, playerIso),
        },
        playerIso,
        nextRel
      );

      return commit(
        nextPlayer,
        nextTarget,
        `Alleanza siglata con ${target.name} (${allianceDesc})!`,
        {
          newsTitle: `Nuova Alleanza Strategica: ${player.name} e ${target.name}`,
          newsBody: `I due governi ratificano un patto di cooperazione politica, commerciale e di sicurezza (${allianceDesc}).`,
        }
      );
    }

    case 'sanction': {
      const requested = (options?.instruments?.length ? options.instruments : SANCTION_INSTRUMENTS).filter(
        (item, index, list) => SANCTION_INSTRUMENTS.includes(item) && list.indexOf(item) === index
      );
      const current = isSanctioning
        ? player.sanctionInstruments?.[targetIso]?.length
          ? player.sanctionInstruments[targetIso]
          : [...SANCTION_INSTRUMENTS]
        : [];
      const added = requested.filter((item) => !current.includes(item));
      if (added.length === 0) {
        return {
          state,
          ok: false,
          message: `Queste sanzioni sono già attive contro ${target.name}.`,
        };
      }
      const cost = isSanctioning ? 4 : 8;
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }

      const nextInstruments = [...current, ...added];
      const cutTrade = added.includes('trade');
      const cutEnergy = added.includes('energy');
      const nextRel = clamp(rel - (isSanctioning ? 8 : 35), -100, 100);
      const nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          sanctionsAgainst: addUnique(player.sanctionsAgainst, targetIso),
          sanctionInstruments: {
            ...(player.sanctionInstruments ?? {}),
            [targetIso]: nextInstruments,
          },
          tradePartners: cutTrade ? removeItem(player.tradePartners, targetIso) : player.tradePartners,
          energyPartners: cutEnergy ? removeItem(player.energyPartners, targetIso) : player.energyPartners,
        },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(
        {
          ...target,
          sanctionedBy: addUnique(target.sanctionedBy, playerIso),
          tradePartners: cutTrade ? removeItem(target.tradePartners, playerIso) : target.tradePartners,
          energyPartners: cutEnergy ? removeItem(target.energyPartners, playerIso) : target.energyPartners,
        },
        playerIso,
        nextRel
      );

      const labels = added
        .map((item) => (item === 'trade' ? 'commerciali' : item === 'finance' ? 'finanziarie' : 'energetiche'))
        .join(', ');
      return commit(
        nextPlayer,
        nextTarget,
        `Sanzioni ${labels} imposte contro ${target.name}.`,
        {
          newsTitle: `${player.name} impone sanzioni ${labels} a ${target.name}`,
          newsBody: `Il pacchetto colpisce ${labels}. Gli strumenti già attivi restano in vigore.`,
          newsSeverity: 'warning',
        }
      );
    }

    case 'lift_sanction': {
      const cost = 5;
      if (!isSanctioning) {
        return {
          state,
          ok: false,
          message: `Non ci sono sanzioni attive da revocare contro ${target.name}.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }

      const nextRel = clamp(rel + 15, -100, 100);
      const nextInstruments = { ...(player.sanctionInstruments ?? {}) };
      delete nextInstruments[targetIso];
      const nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          sanctionsAgainst: removeItem(player.sanctionsAgainst, targetIso),
          sanctionInstruments: nextInstruments,
        },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(
        {
          ...target,
          sanctionedBy: removeItem(target.sanctionedBy, playerIso),
        },
        playerIso,
        nextRel
      );

      return commit(
        nextPlayer,
        nextTarget,
        `Sanzioni contro ${target.name} revocate.`,
        {
          newsTitle: `${player.name} revoca le sanzioni verso ${target.name}`,
          newsBody: `Segnale di apertura sui mercati internazionali: riprendono i contatti commerciali tra i due Paesi.`,
        }
      );
    }

    case 'aid': {
      const cost = 4;
      const aidB = 4;
      if (isAtWar) {
        return {
          state,
          ok: false,
          message: `Impossibile inviare aiuti economici a ${target.name} durante una guerra.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }
      if (player.treasuryB <= -25) {
        return {
          state,
          ok: false,
          message: `Fondi in cassa insufficienti per inviare un pacchetto di aiuti da $4B.`,
        };
      }

      const nextRel = clamp(rel + 24, -100, 100);
      const nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          treasuryB: round2(player.treasuryB - aidB),
          stabilityPct: round2(clamp(player.stabilityPct + 1, 0, 100)),
        },
        targetIso,
        nextRel
      );
      const nextTarget = withUpdatedRelation(
        {
          ...target,
          treasuryB: round2(target.treasuryB + aidB),
        },
        playerIso,
        nextRel
      );

      return commit(
        nextPlayer,
        nextTarget,
        `Pacchetto di cooperazione da $4B inviato a ${target.name} (relazioni: ${nextRel > 0 ? '+' : ''}${Math.round(nextRel)}).`,
        {
          newsTitle: `${player.name} invia aiuti economici a ${target.name}`,
          newsBody: `Un fondo bilaterale da $4B rafforza l’influenza diplomatica di ${player.capital} e migliora sensibilmente i rapporti.`,
        }
      );
    }

    case 'declare_war': {
      const cost = WAR_DECLARE_COST;
      if (player.occupation === 'annexed') {
        return {
          state,
          ok: false,
          message: `${player.name} è un territorio annesso: non può dichiarare guerra.`,
        };
      }
      if (target.controllerIso && target.controllerIso !== target.isoNum) {
        const holder = state.nations[target.controllerIso];
        return {
          state,
          ok: false,
          message: `${target.name} è sotto controllo di ${holder?.name ?? target.controllerIso}. Dichiara guerra a quello Stato.`,
        };
      }
      if (isAtWar) {
        return {
          state,
          ok: false,
          message: `Sei già in stato di guerra con ${target.name}.`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente per dichiarare guerra (servono ${cost} punti, ne hai ${Math.round(player.politicalCapital)}).`,
        };
      }

      let nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          atWarWith: addUnique(player.atWarWith, targetIso),
          tradePartners: removeItem(player.tradePartners, targetIso),
          energyPartners: removeItem(player.energyPartners, targetIso),
          stabilityPct: round2(clamp(player.stabilityPct - 10, 0, 100)),
          unrestPct: round2(clamp(player.unrestPct + 8, 0, 100)),
        },
        targetIso,
        -100
      );
      nextPlayer = shiftGroups(nextPlayer, { greens: -10, youth: -8, middleClass: -5 });

      const nextTarget = withUpdatedRelation(
        {
          ...target,
          atWarWith: addUnique(target.atWarWith, playerIso),
          tradePartners: removeItem(target.tradePartners, playerIso),
          energyPartners: removeItem(target.energyPartners, playerIso),
          stabilityPct: round2(clamp(target.stabilityPct - 8, 0, 100)),
        },
        playerIso,
        -100
      );

      const newWar: WarRecord = {
        id: `war_${playerIso}_${targetIso}_${state.day}`,
        attackerIso: playerIso,
        defenderIso: targetIso,
        startDay: state.day,
        intensity: 65,
        attackerProgress: 0,
        attackerCommit: defaultCommit(),
        defenderCommit: defaultCommit(),
        attackerDirective: 'limited',
        defenderDirective: 'limited',
        attackerPriority: 'auto',
        defenderPriority: 'auto',
        phase: 'fighting',
      };

      const opened = commit(
        nextPlayer,
        nextTarget,
        `Stato di guerra dichiarato contro ${target.name}. Costo: ${cost} Capitale Politico. Dirigi la campagna dalla sezione Guerra.`,
        {
          newsTitle: `ULTIMA ORA: ${player.name} dichiara guerra a ${target.name}!`,
          newsBody: `Le borse crollano e i mercati energetici entrano in tensione dopo l’apertura delle ostilità tra ${player.name} e ${target.name}.`,
          newsCategory: 'war',
          newsSeverity: 'critical',
          activeWars: [...state.activeWars, newWar],
        }
      );
      const brokenTreatiesState = terminateTreatiesForWar(opened.state, playerIso, targetIso);
      return { ...opened, state: allocatePlayerFronts(brokenTreatiesState) };
    }

    case 'propose_peace': {
      const cost = PEACE_COST;
      if (!isAtWar) {
        return {
          state,
          ok: false,
          message: `Non sei in guerra con ${target.name}.`,
        };
      }
      const refusal = ceasefireRefusal(state, targetIso);
      if (refusal) {
        return { state, ok: false, message: refusal };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente per negoziare la pace (servono ${cost} punti, ne hai ${Math.round(player.politicalCapital)}).`,
        };
      }

      let nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          atWarWith: removeItem(player.atWarWith, targetIso),
          warExhaustion: round2(Math.max(0, player.warExhaustion - 20)),
          stabilityPct: round2(clamp(player.stabilityPct + 6, 0, 100)),
          unrestPct: round2(clamp(player.unrestPct - 8, 0, 100)),
        },
        targetIso,
        -35
      );
      nextPlayer = shiftGroups(nextPlayer, { middleClass: 5, youth: 6, business: 4 });

      const nextTarget = withUpdatedRelation(
        {
          ...target,
          atWarWith: removeItem(target.atWarWith, playerIso),
          warExhaustion: round2(Math.max(0, target.warExhaustion - 20)),
          stabilityPct: round2(clamp(target.stabilityPct + 6, 0, 100)),
        },
        playerIso,
        -35
      );

      const remainingWars = state.activeWars.filter(
        (w) =>
          !(
            (w.attackerIso === playerIso && w.defenderIso === targetIso) ||
            (w.attackerIso === targetIso && w.defenderIso === playerIso)
          )
      );

      return commit(
        nextPlayer,
        nextTarget,
        `Trattato di pace firmato con ${target.name}! Le ostilità sono cessate.`,
        {
          newsTitle: `PACE FIRMATA tra ${player.name} e ${target.name}`,
          newsBody: `Cessate il fuoco immediato e rientro dell’emergenza bellica: sollievo sui mercati e nell’opinione pubblica.`,
          newsCategory: 'diplomacy',
          newsSeverity: 'info',
          activeWars: remainingWars,
        }
      );
    }

    case 'push_eu_federation': {
      const cost = 14;
      if (state.euFederated) {
        return {
          state,
          ok: false,
          message: 'Gli Stati Uniti d’Europa sono già stati proclamati!',
        };
      }
      if (!player.alliances.includes('UE') || !target.alliances.includes('UE')) {
        return {
          state,
          ok: false,
          message: `Entrambe le nazioni devono appartenere all’Unione Europea per spingere la Federazione.`,
        };
      }
      if (isAtWar || isSanctioning || isSanctionedBy) {
        return {
          state,
          ok: false,
          message: `Impossibile negoziare l’integrazione europea con ${target.name} durante conflitti o sanzioni.`,
        };
      }
      if (rel < 55) {
        return {
          state,
          ok: false,
          message: `Servono relazioni almeno a +55 con ${target.name} per un vertice federale UE (attuali: ${rel}).`,
        };
      }
      if (player.politicalCapital < cost) {
        return {
          state,
          ok: false,
          message: `Capitale Politico insufficiente (servono ${cost} punti).`,
        };
      }

      const progressGain = rel >= 80 ? 15 : 12;
      const nextProgress = round2(clamp(state.euFederationProgress + progressGain, 0, 100));
      const nextRel = clamp(rel + 8, -100, 100);

      let nextPlayer = withUpdatedRelation(
        {
          ...player,
          politicalCapital: round2(player.politicalCapital - cost),
          tradePartners: addUnique(player.tradePartners, targetIso),
        },
        targetIso,
        nextRel
      );
      nextPlayer = shiftGroups(nextPlayer, { youth: 3, business: 2 });

      const nextTarget = withUpdatedRelation(
        {
          ...target,
          tradePartners: addUnique(target.tradePartners, playerIso),
        },
        playerIso,
        nextRel
      );

      const reached100 = nextProgress >= 100;
      return commit(
        nextPlayer,
        nextTarget,
        reached100
          ? `Traguardo storico raggiunto (100%)! Proclamati gli Stati Uniti d’Europa!`
          : `Vertice bilaterale con ${target.name} riuscito: Federazione Europea al ${Math.round(nextProgress)}% (+${progressGain}%).`,
        {
          euFederationProgress: nextProgress,
          newsTitle: reached100
            ? undefined
            : `Vertice per la Federazione Europea: intesa ${player.name}–${target.name}`,
          newsBody: reached100
            ? undefined
            : `Nuovo passo avanti verso gli Stati Uniti d’Europa (avanzamento: ${Math.round(nextProgress)}%).`,
        }
      );
    }
  }
}
