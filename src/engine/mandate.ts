import { formatSimDate } from './constants';
import { computeWeightedApproval, prependNews, runElection } from './politics';
import {
  InstitutionalOutcome,
  MandateBaseline,
  MandateObjective,
  MandateObjectiveStatus,
  Nation,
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

export interface InstitutionalRiskSummary {
  fiscalLevel: 'ok' | 'warn' | 'critical';
  fiscalLabel: string;
  fiscalDetail: string;
  politicalLevel: 'ok' | 'warn' | 'critical';
  politicalLabel: string;
  politicalDetail: string;
}

export function getInstitutionalRiskStatus(
  state: WorldState,
  nation: Nation
): InstitutionalRiskSummary {
  if (state.playerRole === 'opposition') {
    const gapToNoConf = round1(nation.approvalPct - 42);
    const daysToVote = Math.max(0, nation.nextElectionDay - state.day);
    return {
      fiscalLevel: nation.monthlyBalanceB < -2 || nation.spreadBps > 165 ? 'warn' : 'ok',
      fiscalLabel: nation.monthlyBalanceB < -2 ? 'Conti Governo in deficit' : 'Conti sotto controllo',
      fiscalDetail:
        nation.monthlyBalanceB < -2
          ? `Deficit ${nation.monthlyBalanceB.toFixed(1)}B/m e spread ${Math.round(nation.spreadBps)} bps: leva d’attacco per l’opposizione.`
          : `Saldo ${nation.monthlyBalanceB >= 0 ? '+' : ''}${nation.monthlyBalanceB.toFixed(1)}B/m · Spread ${Math.round(nation.spreadBps)} bps.`,
      politicalLevel: nation.approvalPct <= 42 ? 'critical' : nation.approvalPct <= 48 ? 'warn' : 'ok',
      politicalLabel:
        nation.approvalPct <= 42
          ? 'Sfiducia attivabile!'
          : `Voto tra ${daysToVote} gg`,
      politicalDetail:
        nation.approvalPct <= 42
          ? `Il Governo è al ${nation.approvalPct.toFixed(1)}% (≤42%): puoi presentare la mozione di sfiducia in Politica.`
          : `Servono altri ${gapToNoConf.toFixed(1)} punti di calo sul Governo per sbloccare la sfiducia anticipata.`,
    };
  }

  // Government role risk assessment
  const fiscalCritical =
    (nation.treasuryB <= -32 && nation.spreadBps >= 250) ||
    nation.treasuryB <= -65 ||
    (nation.debtToGdpPct >= 165 && nation.treasuryB <= -20);
  const fiscalWarn =
    nation.treasuryB < 5 ||
    nation.monthlyBalanceB < -nation.gdpB * 0.0018 ||
    nation.spreadBps >= 180;

  const fiscalLevel: 'ok' | 'warn' | 'critical' = fiscalCritical
    ? 'critical'
    : fiscalWarn
      ? 'warn'
      : 'ok';
  const fiscalLabel = fiscalCritical
    ? 'Allerta Default Sovrano'
    : fiscalWarn
      ? 'Pressione sui Conti'
      : 'Solvibilità Sicura';
  const fiscalDetail = fiscalCritical
    ? `Cassa ${nation.treasuryB.toFixed(1)}B e spread ${Math.round(nation.spreadBps)} bps: default a Cassa ≤ -$80B & Spread ≥ 360 bps (o Cassa ≤ -$120B).`
    : fiscalWarn
      ? `Saldo ${nation.monthlyBalanceB >= 0 ? '+' : ''}${nation.monthlyBalanceB.toFixed(1)}B/m · Spread ${Math.round(nation.spreadBps)} bps. Riduci il deficit prima che la cassa scenda sotto -$80B.`
      : `Cassa ${nation.treasuryB.toFixed(1)}B · Spread ${Math.round(nation.spreadBps)} bps · Debito ${nation.debtToGdpPct.toFixed(0)}% PIL.`;

  const streak = state.institutionalCrisisStreak ?? 0;
  const polCritical =
    streak >= 1 ||
    nation.approvalPct <= 28 ||
    nation.stabilityPct <= 26 ||
    nation.unrestPct >= 75;
  const polWarn =
    nation.approvalPct < 42 || nation.stabilityPct < 52 || nation.unrestPct >= 48;

  const politicalLevel: 'ok' | 'warn' | 'critical' = polCritical
    ? 'critical'
    : polWarn
      ? 'warn'
      : 'ok';
  const politicalLabel = polCritical
    ? streak >= 1
      ? 'Crisi di Governo (1 mese a sfiducia!)'
      : 'Rischio Sfiducia Alto'
    : polWarn
      ? 'Maggioranza in Tensione'
      : 'Tenuta Stabile';
  const politicalDetail = polCritical
    ? `Consenso ${nation.approvalPct.toFixed(0)}% · Stabilità ${nation.stabilityPct.toFixed(0)}%: caduta esecutivo se Consenso ≤ 26% o Stabilità ≤ 24% per 2 mesi.`
    : polWarn
      ? `Consenso ${nation.approvalPct.toFixed(0)}% · Proteste ${nation.unrestPct.toFixed(0)}%: rafforza il consenso per evitare sfiducia.`
      : `Consenso ${nation.approvalPct.toFixed(0)}% · Stabilità ${nation.stabilityPct.toFixed(0)}% · Proteste ${nation.unrestPct.toFixed(0)}%.`;

  return {
    fiscalLevel,
    fiscalLabel,
    fiscalDetail,
    politicalLevel,
    politicalLabel,
    politicalDetail,
  };
}

export function createInitialMandate(state: WorldState): {
  mandateObjectives: MandateObjective[];
  mandateBaseline: MandateBaseline;
} {
  const nation = state.nations[state.playerNationIso];
  const playerParty = nation?.parties.find((p) => p.isPlayerParty);
  const startDay = state.day ?? 0;

  const baseline: MandateBaseline = {
    startDay,
    role: state.playerRole,
    debtToGdpPct: nation?.debtToGdpPct ?? 100,
    energyReserveRatio: nation?.energyReserveRatio ?? 1.0,
    plantCount: nation?.powerPlants.length ?? 0,
    activeLawsCount: nation?.activeLawIds.length ?? 0,
    playerPartySupportPct: playerParty?.supportPct ?? 20,
  };

  if (!nation) {
    return { mandateObjectives: [], mandateBaseline: baseline };
  }

  const deadlineGov = Math.max(startDay + 360, Math.min(nation.nextElectionDay, startDay + 720));
  const deadlineOpp = Math.max(startDay + 180, nation.nextElectionDay);

  if (state.playerRole === 'opposition') {
    const startSup = round1(baseline.playerPartySupportPct);
    const targetSup = round1(Math.min(54, startSup + 6));
    const objectives: MandateObjective[] = [
      {
        id: `obj_opp_polls_${startDay}`,
        metricId: 'opp_poll_surge',
        category: 'opposition',
        title: 'Onda nei Sondaggi',
        description: `Porta ${playerParty?.shortName ?? 'il tuo partito'} almeno al ${targetSup.toFixed(1)}% (+6 punti rispetto all’avvio).`,
        targetLabel: `Sondaggi ≥ ${targetSup.toFixed(1)}%`,
        currentValue: startSup,
        targetValue: targetSup,
        progressPct: 0,
        status: 'active',
        deadlineDay: deadlineOpp,
        recommendedTab: 'politics',
      },
      {
        id: `obj_opp_weaken_${startDay}`,
        metricId: 'opp_weaken_incumbent',
        category: 'opposition',
        title: 'Logoramento dell’Esecutivo',
        description: 'Erodi il consenso del Governo fino alla soglia di sfiducia parlamentare (≤ 42%).',
        targetLabel: 'Consenso Governo ≤ 42%',
        currentValue: round1(nation.approvalPct),
        targetValue: 42,
        progressPct: clamp(Math.round(((62 - nation.approvalPct) / 20) * 100), 0, 100),
        status: nation.approvalPct <= 42 ? 'completed' : 'active',
        deadlineDay: deadlineOpp,
        recommendedTab: 'politics',
      },
      {
        id: `obj_opp_win_${startDay}`,
        metricId: 'opp_win_election',
        category: 'politics',
        title: 'Conquista del Governo',
        description: 'Vinci le elezioni o fai cadere l’Esecutivo per guidare la nuova maggioranza.',
        targetLabel: 'Assumi la guida del Governo',
        currentValue: 0,
        targetValue: 1,
        progressPct: 0,
        status: 'active',
        deadlineDay: deadlineOpp + 30,
        recommendedTab: 'politics',
      },
    ];
    return { mandateObjectives: objectives, mandateBaseline: baseline };
  }

  // Government role: 3 strategic legislature objectives tailored to the nation's real starting weaknesses
  const startEnergyPct = Math.round(nation.energyReserveRatio * 100);
  const targetEnergyPct = startEnergyPct < 103 ? 106 : Math.min(116, startEnergyPct + 5);

  const highDebtOrDeficit = nation.debtToGdpPct >= 95 || nation.monthlyBalanceB < -0.5;
  const targetDebt = round1(Math.max(25, nation.debtToGdpPct - 3.0));

  const objectives: MandateObjective[] = [
    {
      id: `obj_gov_energy_${startDay}`,
      metricId: 'energy_security',
      category: 'energy',
      title: 'Sicurezza della Rete Elettrica',
      description: `Metti al sicuro i picchi stagionali raggiungendo ≥ ${targetEnergyPct}% di copertura con almeno 1 nuovo impianto o riforma energetica.`,
      targetLabel: `Energia ≥ ${targetEnergyPct}% + investimento`,
      currentValue: startEnergyPct,
      targetValue: targetEnergyPct,
      progressPct: 0,
      status: 'active',
      deadlineDay: deadlineGov,
      recommendedTab: 'energy',
    },
    {
      id: `obj_gov_reforms_${startDay}`,
      metricId: 'key_reform',
      category: 'politics',
      title: 'Riforme Chiave di Legislatura',
      description: 'Approva almeno 2 nuove leggi strutturali in Parlamento per modernizzare economia, energia o welfare.',
      targetLabel: '2 nuove leggi approvate',
      currentValue: 0,
      targetValue: 2,
      progressPct: 0,
      status: 'active',
      deadlineDay: deadlineGov,
      recommendedTab: 'politics',
    },
    highDebtOrDeficit
      ? {
          id: `obj_gov_fiscal_${startDay}`,
          metricId: 'fiscal_sustainability',
          category: 'economy',
          title: 'Sostenibilità Conti & Spread',
          description: `Raggiungi il pareggio mensile (≥ $0B) con Spread ≤ 145 bps, oppure porta il Debito/PIL sotto il ${targetDebt.toFixed(1)}% con cassa positiva.`,
          targetLabel: `Pareggio ≥ $0B & Spread ≤ 145`,
          currentValue: round1(nation.monthlyBalanceB),
          targetValue: 0,
          progressPct: 0,
          status: 'active',
          deadlineDay: deadlineGov,
          recommendedTab: 'economy',
        }
      : {
          id: `obj_gov_consensus_${startDay}`,
          metricId: 'consensus_stability',
          category: 'politics',
          title: 'Crescita & Consenso Nazionale',
          description: 'Consolida il mandato con Consenso ≥ 58%, Stabilità ≥ 76% e cassa pubblica in attivo.',
          targetLabel: 'Consenso ≥ 58% & Stabilità ≥ 76%',
          currentValue: round1(nation.approvalPct),
          targetValue: 58,
          progressPct: 0,
          status: 'active',
          deadlineDay: deadlineGov,
          recommendedTab: 'politics',
        },
  ];

  return { mandateObjectives: objectives, mandateBaseline: baseline };
}

function buildMetricsSnapshot(
  nation: Nation,
  objectives: MandateObjective[]
): InstitutionalOutcome['metricsSnapshot'] {
  return {
    gdpB: round1(nation.gdpB),
    debtToGdpPct: round1(nation.debtToGdpPct),
    spreadBps: Math.round(nation.spreadBps),
    approvalPct: round1(nation.approvalPct),
    stabilityPct: round1(nation.stabilityPct),
    energyRatioPct: Math.round(nation.energyReserveRatio * 100),
    objectivesCompleted: objectives.filter((o) => o.status === 'completed').length,
  };
}

export function evaluateMandateProgress(
  state: WorldState,
  isMonthEnd = false
): WorldState {
  const nation = state.nations[state.playerNationIso];
  if (!nation) return state;

  let objectives = state.mandateObjectives;
  let baseline = state.mandateBaseline;
  if (!objectives || objectives.length === 0 || !baseline) {
    const init = createInitialMandate(state);
    objectives = init.mandateObjectives;
    baseline = init.mandateBaseline;
  }

  let news = state.news;
  const playerParty = nation.parties.find((p) => p.isPlayerParty);
  const newLawsCount = Math.max(0, nation.activeLawIds.length - baseline.activeLawsCount);
  const builtNewPlant = nation.powerPlants.length > baseline.plantCount;
  const passedEnergyLaw =
    nation.activeLawIds.includes('green_grid_act') ||
    nation.activeLawIds.includes('nuclear_revival') ||
    nation.activeLawIds.includes('energy_price_cap');
  const energyActionDone = builtNewPlant || passedEnergyLaw;

  let changed = false;
  const updatedObjectives: MandateObjective[] = objectives.map((obj) => {
    if (obj.status === 'completed') return obj;

    let currentValue = obj.currentValue;
    let progressPct = obj.progressPct;
    let fulfilled = false;

    switch (obj.metricId) {
      case 'energy_security': {
        const curPct = Math.round(nation.energyReserveRatio * 100);
        currentValue = curPct;
        const ratioProgress = clamp((curPct - 90) / Math.max(4, obj.targetValue - 90), 0, 1);
        progressPct = Math.round(ratioProgress * 70 + (energyActionDone ? 30 : 0));
        fulfilled = curPct >= obj.targetValue && energyActionDone;
        break;
      }
      case 'key_reform': {
        currentValue = newLawsCount;
        progressPct = clamp(Math.round((newLawsCount / Math.max(1, obj.targetValue)) * 100), 0, 100);
        fulfilled = newLawsCount >= obj.targetValue;
        break;
      }
      case 'fiscal_sustainability': {
        currentValue = round1(nation.monthlyBalanceB);
        const balancedAndCalm = nation.monthlyBalanceB >= 0 && nation.spreadBps <= 145;
        const debtTarget = baseline!.debtToGdpPct - 3.0;
        const debtCutClean = nation.debtToGdpPct <= debtTarget && nation.treasuryB >= 0;
        const balProgress = clamp((nation.monthlyBalanceB + 8) / 8, 0, 1);
        const spreadProgress = clamp((220 - nation.spreadBps) / 75, 0, 1);
        const debtProgress = clamp((baseline!.debtToGdpPct - nation.debtToGdpPct) / 3.0, 0, 1);
        progressPct = Math.round(
          Math.max(balProgress * 65 + spreadProgress * 35, debtProgress * 100)
        );
        fulfilled = balancedAndCalm || debtCutClean;
        break;
      }
      case 'consensus_stability': {
        currentValue = round1(nation.approvalPct);
        const appProg = clamp((nation.approvalPct - 40) / 18, 0, 1);
        const stabProg = clamp((nation.stabilityPct - 55) / 21, 0, 1);
        progressPct = Math.round(appProg * 55 + stabProg * 45);
        fulfilled =
          nation.approvalPct >= 58 && nation.stabilityPct >= 76 && nation.treasuryB >= 0;
        break;
      }
      case 'opp_poll_surge': {
        const sup = round1(playerParty?.supportPct ?? baseline!.playerPartySupportPct);
        currentValue = sup;
        const gained = sup - baseline!.playerPartySupportPct;
        const needed = Math.max(1, obj.targetValue - baseline!.playerPartySupportPct);
        progressPct = clamp(Math.round((gained / needed) * 100), 0, 100);
        fulfilled = sup >= obj.targetValue;
        break;
      }
      case 'opp_weaken_incumbent': {
        currentValue = round1(nation.approvalPct);
        progressPct = clamp(Math.round(((56 - nation.approvalPct) / 14) * 100), 0, 100);
        fulfilled = nation.approvalPct <= 42 || state.playerRole === 'government';
        break;
      }
      case 'opp_win_election': {
        const won = state.playerRole === 'government';
        currentValue = won ? 1 : 0;
        const supProg = clamp(
          ((playerParty?.supportPct ?? 0) - baseline!.playerPartySupportPct + 3) / 12,
          0,
          0.85
        );
        progressPct = won ? 100 : Math.round(supProg * 100);
        fulfilled = won;
        break;
      }
    }

    progressPct = fulfilled ? 100 : clamp(progressPct, 0, 99);

    let nextStatus: MandateObjectiveStatus = obj.status;
    let completedDay = obj.completedDay;
    if (fulfilled) {
      nextStatus = 'completed';
      completedDay = state.day;
      news = prependNews(news, {
        day: state.day,
        category: 'politics',
        severity: 'info',
        title: `Obiettivo di mandato raggiunto: ${obj.title}`,
        body: `Traguardo completato (${obj.targetLabel}). Continua a consolidare il tuo mandato!`,
        nationIso: nation.isoNum,
      });
    } else if (obj.status === 'active' && state.day > obj.deadlineDay) {
      nextStatus = 'failed';
      news = prependNews(news, {
        day: state.day,
        category: 'politics',
        severity: 'warning',
        title: `Obiettivo di mandato mancato: ${obj.title}`,
        body: `Scadenza superata senza raggiungere il target (${obj.targetLabel}).`,
        nationIso: nation.isoNum,
      });
    }

    if (
      currentValue !== obj.currentValue ||
      progressPct !== obj.progressPct ||
      nextStatus !== obj.status
    ) {
      changed = true;
    }

    return {
      ...obj,
      currentValue,
      progressPct,
      status: nextStatus,
      completedDay,
    };
  });

  // Institutional crisis streak & Victory / Defeat evaluation
  let nextStreak = state.institutionalCrisisStreak ?? 0;
  let nextOutcome = state.gameOutcome ?? null;
  let nextPaused = state.paused;

  if (!nextOutcome) {
    // 1. Check Mandate Victory (all 3 objectives completed)
    if (
      updatedObjectives.length === 3 &&
      updatedObjectives.every((o) => o.status === 'completed')
    ) {
      nextOutcome = {
        type: 'mandate_victory',
        severity: 'victory',
        day: state.day,
        dateStr: formatSimDate(state.day),
        title:
          baseline.role === 'opposition'
            ? 'Vittoria Politica: Conquista del Governo!'
            : 'Mandato Compiuto: Legislatura Storica!',
        subtitle: `${nation.name} · Tutti e 3 gli obiettivi strategici completati`,
        summary:
          baseline.role === 'opposition'
            ? `Hai portato la tua forza politica dall’opposizione fino alla guida di ${nation.name}, completando tutti gli obiettivi della campagna.`
            : `Il tuo Governo ha centrato tutti e 3 gli obiettivi di mandato, rafforzando sicurezza energetica, riforme e stabilità nazionale di ${nation.name}.`,
        metricsSnapshot: buildMetricsSnapshot(nation, updatedObjectives),
        acknowledged: false,
      };
      nextPaused = true;
      news = prependNews(news, {
        day: state.day,
        category: 'politics',
        severity: 'info',
        title: `MANDATO COMPIUTO: ${nation.name} raggiunge tutti gli obiettivi strategici!`,
        body: `Completati 3/3 obiettivi di legislatura con consenso al ${nation.approvalPct.toFixed(1)}% e copertura energetica al ${Math.round(nation.energyReserveRatio * 100)}%.`,
        nationIso: nation.isoNum,
      });
    } else if (state.playerRole === 'government' && isMonthEnd) {
      // 2. Check Institutional Crisis / Defeat conditions in Government mode
      const sovereignDefault =
        (nation.treasuryB <= -80 && nation.spreadBps >= 360) ||
        (nation.debtToGdpPct >= 180 && nation.treasuryB <= -45) ||
        nation.treasuryB <= -120;

      const regimeCollapse = nation.unrestPct >= 88 && nation.stabilityPct <= 20;

      const inConfidenceRedZone = nation.approvalPct <= 26 || nation.stabilityPct <= 24;
      const acuteConfidenceCollapse = nation.stabilityPct <= 14 || nation.approvalPct <= 16;

      if (inConfidenceRedZone) {
        nextStreak += 1;
      } else if (nation.approvalPct > 28 && nation.stabilityPct > 26) {
        nextStreak = 0;
      }

      if (sovereignDefault) {
        nextOutcome = {
          type: 'sovereign_default',
          severity: 'defeat',
          day: state.day,
          dateStr: formatSimDate(state.day),
          title: 'CRISI DI DEFAULT SOVRANO',
          subtitle: `${nation.name} non riesce più a rifinanziare il debito pubblico`,
          summary: `Con la cassa scesa a ${nation.treasuryB.toFixed(1)}B, debito al ${nation.debtToGdpPct.toFixed(1)}% del PIL e spread a ${Math.round(nation.spreadBps)} bps, i mercati hanno chiuso l’accesso al credito. È necessario un commissariamento straordinario o una nuova partita.`,
          metricsSnapshot: buildMetricsSnapshot(nation, updatedObjectives),
          acknowledged: false,
        };
        nextPaused = true;
        news = prependNews(news, {
          day: state.day,
          category: 'crisis',
          severity: 'critical',
          title: `DEFAULT SOVRANO IN ${nation.name.toUpperCase()}: aste dei titoli deserte!`,
          body: `Spread a ${Math.round(nation.spreadBps)} bps e cassa a ${nation.treasuryB.toFixed(1)}B costringono il Paese al commissariamento finanziario.`,
          nationIso: nation.isoNum,
        });
      } else if (regimeCollapse) {
        nextOutcome = {
          type: 'regime_collapse',
          severity: 'defeat',
          day: state.day,
          dateStr: formatSimDate(state.day),
          title: 'COLLASSO DELL’ORDINE ISTITUZIONALE',
          subtitle: `Proteste al ${Math.round(nation.unrestPct)}% e stabilità crollata al ${Math.round(nation.stabilityPct)}%`,
          summary: `Le piazze paralizzano il Paese e le istituzioni non riescono più a governare la crisi sociale. Il Capo dello Stato convoca un tavolo di emergenza nazionale.`,
          metricsSnapshot: buildMetricsSnapshot(nation, updatedObjectives),
          acknowledged: false,
        };
        nextPaused = true;
        news = prependNews(news, {
          day: state.day,
          category: 'crisis',
          severity: 'critical',
          title: `COLLASSO ISTITUZIONALE: paralisi nazionale in ${nation.name}!`,
          body: `Le tensioni sociali hanno superato il punto di rottura (${Math.round(nation.unrestPct)}%).`,
          nationIso: nation.isoNum,
        });
      } else if (nextStreak >= 2 || acuteConfidenceCollapse) {
        nextOutcome = {
          type: 'no_confidence_fall',
          severity: 'defeat',
          day: state.day,
          dateStr: formatSimDate(state.day),
          title: 'CADUTA DEL GOVERNO PER SFIDUCIA',
          subtitle: `Il Parlamento revoca la fiducia all’Esecutivo di ${nation.name}`,
          summary: `Con il consenso sceso al ${nation.approvalPct.toFixed(1)}% e la stabilità al ${nation.stabilityPct.toFixed(1)}%, la maggioranza si è sfaldata in Aula. Puoi passare all’Opposizione per tentare la rimonta oppure riavviare la partita.`,
          metricsSnapshot: buildMetricsSnapshot(nation, updatedObjectives),
          acknowledged: false,
        };
        nextPaused = true;
        news = prependNews(news, {
          day: state.day,
          category: 'politics',
          severity: 'critical',
          title: `CRISI DI GOVERNO: l’Esecutivo di ${nation.name} cade sulla sfiducia!`,
          body: `Il crollo di consenso (${nation.approvalPct.toFixed(1)}%) e stabilità (${nation.stabilityPct.toFixed(1)}%) pone fine alla legislatura.`,
          nationIso: nation.isoNum,
        });
      } else if (nextStreak === 1) {
        news = prependNews(news, {
          day: state.day,
          category: 'politics',
          severity: 'critical',
          title: `ALLERTA SFIDUCIA: la maggioranza vacilla in ${nation.name}`,
          body: `Consenso (${nation.approvalPct.toFixed(1)}%) o stabilità (${nation.stabilityPct.toFixed(1)}%) in zona rossa: un altro mese senza ripresa farà cadere il Governo.`,
          nationIso: nation.isoNum,
        });
      } else if (nation.treasuryB <= -20 && nation.spreadBps >= 260) {
        news = prependNews(news, {
          day: state.day,
          category: 'economy',
          severity: 'critical',
          title: `ALLERTA DEFAULT: cassa a ${nation.treasuryB.toFixed(1)}B e spread a ${Math.round(nation.spreadBps)} bps`,
          body: `I mercati temono l’insolvenza di ${nation.name}: riduci subito il deficit o approva il Patto Freno al Debito prima della soglia di default.`,
          nationIso: nation.isoNum,
        });
      }
    }
  }

  if (
    !changed &&
    nextStreak === (state.institutionalCrisisStreak ?? 0) &&
    nextOutcome === (state.gameOutcome ?? null) &&
    state.mandateObjectives === objectives &&
    state.mandateBaseline === baseline
  ) {
    return state;
  }

  return {
    ...state,
    paused: nextPaused,
    mandateObjectives: updatedObjectives,
    mandateBaseline: baseline,
    institutionalCrisisStreak: nextStreak,
    gameOutcome: nextOutcome,
    news,
  };
}

export function ensureWorldMandate(state: WorldState): WorldState {
  if (state.mandateObjectives && state.mandateObjectives.length > 0 && state.mandateBaseline) {
    return {
      ...state,
      institutionalCrisisStreak: state.institutionalCrisisStreak ?? 0,
      gameOutcome: state.gameOutcome ?? null,
      recentEventIds: state.recentEventIds ?? [],
    };
  }
  const { mandateObjectives, mandateBaseline } = createInitialMandate(state);
  return evaluateMandateProgress(
    {
      ...state,
      mandateObjectives,
      mandateBaseline,
      institutionalCrisisStreak: state.institutionalCrisisStreak ?? 0,
      gameOutcome: state.gameOutcome ?? null,
      recentEventIds: state.recentEventIds ?? [],
    },
    false
  );
}

export function acknowledgeInstitutionalOutcome(
  state: WorldState,
  action: 'continue' | 'transition' = 'continue'
): WorldState {
  const outcome = state.gameOutcome;
  if (!outcome) return state;

  const acknowledgedOutcome: InstitutionalOutcome = {
    ...outcome,
    acknowledged: true,
  };

  if (outcome.type === 'mandate_victory') {
    return {
      ...state,
      gameOutcome: acknowledgedOutcome,
      paused: false,
    };
  }

  const nation = state.nations[state.playerNationIso];
  if (!nation) {
    return { ...state, gameOutcome: acknowledgedOutcome, paused: false };
  }

  if (outcome.type === 'no_confidence_fall' && action === 'transition') {
    // Force snap election / handover to opposition so the player can mount a comeback
    const afterVote = runElection(
      {
        ...state,
        gameOutcome: acknowledgedOutcome,
        institutionalCrisisStreak: 0,
      },
      nation.isoNum,
      true
    );
    const transitioned =
      afterVote.playerRole === 'government'
        ? {
            ...afterVote,
            playerRole: 'opposition' as const,
            nations: {
              ...afterVote.nations,
              [nation.isoNum]: {
                ...afterVote.nations[nation.isoNum],
                parties: afterVote.nations[nation.isoNum].parties.map((p) => ({
                  ...p,
                  inCoalition: !p.inCoalition,
                })),
              },
            },
          }
        : afterVote;
    const freshMandate = createInitialMandate({
      ...transitioned,
      paused: false,
    });
    return {
      ...transitioned,
      ...freshMandate,
      gameOutcome: null,
      pendingElectionResult: transitioned.pendingElectionResult ?? null,
      paused: Boolean(transitioned.pendingElectionResult),
    };
  }

  if (outcome.type === 'sovereign_default') {
    // Emergency IMF / EU restructuring package so the player can keep playing
    const updatedGroups = nation.socialGroups.map((g) => ({
      ...g,
      approval: round2(clamp(g.approval - 9, 8, 95)),
    }));
    const restructured: Nation = {
      ...nation,
      treasuryB: 6,
      debtToGdpPct: round2(Math.max(45, nation.debtToGdpPct - 12)),
      spreadBps: round2(Math.min(nation.spreadBps, 210)),
      stabilityPct: round2(clamp(nation.stabilityPct - 10, 22, 95)),
      unrestPct: round2(clamp(nation.unrestPct + 12, 0, 95)),
      politicalCapital: 15,
      budget: {
        ...nation.budget,
        welfare: round2(Math.max(6, nation.budget.welfare - 2.0)),
        infrastructure: round2(Math.max(1.2, nation.budget.infrastructure - 0.8)),
      },
      socialGroups: updatedGroups,
      approvalPct: computeWeightedApproval(updatedGroups),
    };
    return {
      ...state,
      nations: { ...state.nations, [nation.isoNum]: restructured },
      gameOutcome: acknowledgedOutcome,
      institutionalCrisisStreak: 0,
      paused: false,
      news: prependNews(state.news, {
        day: state.day,
        category: 'economy',
        severity: 'warning',
        title: `Piano di salvataggio straordinario attivato per ${nation.name}`,
        body: 'Ristrutturazione del debito (-12% PIL), nuova linea di liquidità (+$6B) e tagli obbligatori alla spesa pubblica.',
        nationIso: nation.isoNum,
      }),
    };
  }

  // regime_collapse or fallback continue
  const stabilized: Nation = {
    ...nation,
    stabilityPct: Math.max(36, nation.stabilityPct),
    unrestPct: Math.min(58, nation.unrestPct),
    politicalCapital: Math.min(nation.politicalCapital, 20),
  };
  return {
    ...state,
    nations: { ...state.nations, [nation.isoNum]: stabilized },
    gameOutcome: acknowledgedOutcome,
    institutionalCrisisStreak: 0,
    paused: false,
  };
}
