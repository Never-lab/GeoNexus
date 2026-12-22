import { CrisisEvent, Nation, WorldState } from '../engine/types';

export function checkDynamicCrisisEvent(state: WorldState, player: Nation): CrisisEvent | null {
  if (state.pendingEvent) return null;
  if (state.day - state.lastEventDay < 42) return null;
  if (state.playerRole === 'opposition') return null;

  // 1. Energy deficit blackout crisis
  if (player.energyReserveRatio < 0.94 && Math.random() < 0.45) {
    return {
      id: `evt_blackout_${state.day}`,
      title: 'Emergenza Rete Elettrica: Rischio Blackout Programmati',
      category: 'energy',
      triggeredDay: state.day,
      description: `La domanda elettrica (${player.energyDemandGW.toFixed(1)} GW) supera la produzione (${player.energySupplyGW.toFixed(1)} GW). Le industrie energivore minacciano fermi produttivi e le bollette stanno salendo rapidamente.`,
      choices: [
        {
          id: 'import_emergency',
          label: 'Acquisto d’emergenza energia e gas all’estero',
          description: 'Scongiura subito i distacchi pagando un forte sovrapprezzo sui mercati spot.',
          effectsPreview: 'Cassa -$7B | Stabilità +5 | Consenso +4 | +3.5 GW temporanei',
          treasuryDeltaB: -7,
          stabilityDelta: 5,
          approvalDelta: 4,
          energyBoostGW: 3.5,
        },
        {
          id: 'ration_industry',
          label: 'Razionamento notturno e riduzione consumi pubblici',
          description: 'Risparmia cassa pubblica ma rallenta le fabbriche e irrita imprese e famiglie.',
          effectsPreview: 'Cassa $0 | Imprenditori -9 | Operai -6 | Stabilità -4',
          stabilityDelta: -4,
          approvalDelta: -5,
          groupDeltas: { business: -9, workers: -6, middleClass: -4 },
        },
        {
          id: 'emergency_fasttrack',
          label: 'Decreto d’urgenza: turbine mobili + crediti bolletta',
          description: 'Intervento misto rapido per proteggere le famiglie mentre si potenzia la rete.',
          effectsPreview: 'Cassa -$11B | Capitale Politico -8 | Consenso +7 | +4.5 GW',
          treasuryDeltaB: -11,
          politicalCapitalDelta: -8,
          approvalDelta: 7,
          stabilityDelta: 6,
          energyBoostGW: 4.5,
        },
      ],
    };
  }

  // 2. Sovereign spread / bond market storm
  if (player.spreadBps > 230 && Math.random() < 0.42) {
    return {
      id: `evt_spread_${state.day}`,
      title: 'Tempesta sui Mercati: Lo Spread vola a ' + Math.round(player.spreadBps) + ' punti',
      category: 'economy',
      triggeredDay: state.day,
      description: `Gli investitori chiedono rendimenti più alti sul debito pubblico (${player.debtToGdpPct.toFixed(1)}% del PIL). Le aste dei titoli di Stato diventano sempre più costose.`,
      choices: [
        {
          id: 'fiscal_reassurance',
          label: 'Manovra correttiva e rassicurazione ai mercati',
          description: 'Annuncia tagli immediati alla spesa non essenziale per calmare le agenzie di rating.',
          effectsPreview: 'Cassa +$9B | Imprenditori +8 | Operai -7 | Stabilità -3',
          treasuryDeltaB: 9,
          stabilityDelta: -3,
          groupDeltas: { business: 8, workers: -7, retirees: -6 },
        },
        {
          id: 'patriot_bonds',
          label: 'Emissione di Titoli Retail garantiti per i cittadini',
          description: 'Colloca debito direttamente presso risparmiatori nazionali con incentivi fiscali.',
          effectsPreview: 'Cassa +$6B | Ceto Medio +5 | Capitale Politico -10 | Stabilità +3',
          treasuryDeltaB: 6,
          politicalCapitalDelta: -10,
          stabilityDelta: 3,
          groupDeltas: { middleClass: 5, retirees: 4 },
        },
        {
          id: 'hold_firm',
          label: 'Difendi gli investimenti pubblici senza cedere',
          description: 'Rifiuta l’austerità puntando sulla crescita, accettando turbolenze finanziarie.',
          effectsPreview: 'Operai +5 | Imprenditori -10 | Inflazione +0.4%',
          inflationDelta: 0.4,
          groupDeltas: { workers: 5, business: -10 },
        },
      ],
    };
  }

  // 3. Social unrest / general strike
  if ((player.unrestPct > 45 || player.approvalPct < 38) && Math.random() < 0.45) {
    return {
      id: `evt_strike_${state.day}`,
      title: 'Sciopero Generale: Piazze piene contro il Governo',
      category: 'social',
      triggeredDay: state.day,
      description: `I sindacati e diverse categorie sociali hanno bloccato trasporti, porti e scuole chiedendo misure immediate sul potere d’acquisto e i servizi pubblici.`,
      choices: [
        {
          id: 'negotiate_table',
          label: 'Apri tavolo di trattativa con bonus famiglie e salari',
          description: 'Concede un pacchetto sociale immediato per disinnescare la protesta.',
          effectsPreview: 'Cassa -$8.5B | Proteste -18% | Consenso +8 | Stabilità +6',
          treasuryDeltaB: -8.5,
          unrestDelta: -18,
          approvalDelta: 8,
          stabilityDelta: 6,
          groupDeltas: { workers: 11, middleClass: 7, youth: 6 },
        },
        {
          id: 'precettazione',
          label: 'Precettazione e ordine pubblico nei servizi essenziali',
          description: 'Riduce i disagi immediati ma polarizza il Paese e infiamma l’opposizione.',
          effectsPreview: 'Cassa $0 | Proteste -5% | Operai -12 | Imprenditori +6 | Stabilità -5',
          unrestDelta: -5,
          stabilityDelta: -5,
          groupDeltas: { workers: -12, youth: -8, business: 6 },
        },
        {
          id: 'parliament_dialogue',
          label: 'Patto nazionale in Parlamento con le parti sociali',
          description: 'Usa capitale politico per mediare un compromesso sostenibile a costo contenuto.',
          effectsPreview: 'Capitale Politico -16 | Cassa -$3B | Proteste -12% | Stabilità +5',
          treasuryDeltaB: -3,
          politicalCapitalDelta: -16,
          unrestDelta: -12,
          stabilityDelta: 5,
          approvalDelta: 4,
        },
      ],
    };
  }

  // 4. Global / opportunistic periodic events
  if (Math.random() < 0.16) {
    const roll = Math.floor(Math.random() * 4);
    if (roll === 0) {
      return {
        id: `evt_techboom_${state.day}`,
        title: 'Consorzio Industriale propone un Polo AI & Robotica',
        category: 'economy',
        triggeredDay: state.day,
        description: `Un consorzio internazionale vuole aprire un mega-centro di calcolo e ricerca industriale sul tuo territorio, ma chiede incentivi fiscali ed energia dedicata.`,
        choices: [
          {
            id: 'co_invest',
            label: 'Co-finanzia il Polo Tecnologico',
            description: 'Spinge innovazione, occupazione qualificata e PIL futuro.',
            effectsPreview: 'Cassa -$6B | Giovani +9 | Imprenditori +9 | Stabilità +3',
            treasuryDeltaB: -6,
            stabilityDelta: 3,
            approvalDelta: 5,
            groupDeltas: { youth: 9, business: 9, middleClass: 4 },
          },
          {
            id: 'strict_green',
            label: 'Approva solo con vincolo 100% rinnovabili',
            description: 'Investimento più contenuto ma altissimo consenso ambientale.',
            effectsPreview: 'Cassa -$3B | Ambientalisti +10 | Imprenditori +2',
            treasuryDeltaB: -3,
            groupDeltas: { greens: 10, youth: 5, business: 2 },
          },
          {
            id: 'decline',
            label: 'Declina per proteggere la rete elettrica attuale',
            description: 'Evita sovraccarichi sulla rete e mantiene i conti intatti.',
            effectsPreview: 'Nessun costo | Imprenditori -4',
            groupDeltas: { business: -4 },
          },
        ],
      };
    }

    if (roll === 1) {
      return {
        id: `evt_oilshock_${state.day}`,
        title: 'Tensione sulle Rotte Marittime: Gas e Petrolio in Rialzo',
        category: 'diplomacy',
        triggeredDay: state.day,
        description: `Nuove tensioni geopolitiche lungo gli stretti marittimi fanno impennare i costi di noli navali e idrocarburi sui mercati internazionali.`,
        choices: [
          {
            id: 'release_reserves',
            label: 'Rilascia scorte strategiche e taglia accise temporanee',
            description: 'Attutisce l’impatto su trasporti e inflazione a carico del bilancio.',
            effectsPreview: 'Cassa -$5.5B | Inflazione -0.5% | Consenso +5',
            treasuryDeltaB: -5.5,
            inflationDelta: -0.5,
            approvalDelta: 5,
            groupDeltas: { farmers: 7, workers: 6, middleClass: 5 },
          },
          {
            id: 'let_market_adjust',
            label: 'Lascia agire il mercato e accelera l’elettrificazione',
            description: 'Mantiene il bilancio in equilibrio ma aumenta temporaneamente i prezzi.',
            effectsPreview: 'Inflazione +0.6% | Ambientalisti +5 | Operai -6',
            inflationDelta: 0.6,
            groupDeltas: { greens: 5, workers: -6, farmers: -7 },
          },
        ],
      };
    }

    if (roll === 2) {
      return {
        id: `evt_healthcare_flu_${state.day}`,
        title: 'Sovraccarico Stagionale nei Pronto Soccorso',
        category: 'crisis',
        triggeredDay: state.day,
        description: `Un’ondata influenzale severa mette sotto pressione gli ospedali nazionali, allungando i tempi di attesa e scatenando il dibattito sui media.`,
        choices: [
          {
            id: 'fund_hospitals',
            label: 'Stanzia fondi straordinari per turni e posti letto',
            description: 'Risolve rapidamente la crisi sanitaria rafforzando la fiducia pubblica.',
            effectsPreview: 'Cassa -$4.5B | Pensionati +10 | Famiglie +7 | Stabilità +4',
            treasuryDeltaB: -4.5,
            stabilityDelta: 4,
            approvalDelta: 5,
            groupDeltas: { retirees: 10, middleClass: 7, workers: 5 },
          },
          {
            id: 'private_vouchers',
            label: 'Convenzioni temporanee con cliniche private',
            description: 'Spesa più contenuta, gradita alle imprese ma criticata dai sindacati.',
            effectsPreview: 'Cassa -$2.2B | Imprenditori +5 | Operai -5 | Pensionati +3',
            treasuryDeltaB: -2.2,
            groupDeltas: { business: 5, retirees: 3, workers: -5 },
          },
        ],
      };
    }

    return {
      id: `evt_export_summit_${state.day}`,
      title: 'Vertice Commerciale Internazionale',
      category: 'diplomacy',
      triggeredDay: state.day,
      description: `Diverse delegazioni estere sono pronte a siglare contratti di fornitura per manifattura, agroalimentare e tecnologie nazionali.`,
      choices: [
        {
          id: 'export_credit',
          label: 'Garanzie pubbliche all’export per le PMI',
          description: 'Sblocca nuovi ordini esteri e rafforza la bilancia commerciale.',
          effectsPreview: 'Cassa -$3B | Imprenditori +8 | Operai +5 | Capitale Politico +6',
          treasuryDeltaB: -3,
          politicalCapitalDelta: 6,
          approvalDelta: 4,
          groupDeltas: { business: 8, workers: 5, farmers: 5 },
        },
        {
          id: 'diplomatic_prestige',
          label: 'Punta su accordi culturali e cooperazione verde',
          description: 'Aumenta il capitale politico e la reputazione internazionale.',
          effectsPreview: 'Capitale Politico +12 | Ambientalisti +6 | Giovani +5',
          politicalCapitalDelta: 12,
          approvalDelta: 3,
          groupDeltas: { greens: 6, youth: 5 },
        },
      ],
    };
  }

  return null;
}

export function checkSolarStorm(state: WorldState): CrisisEvent | null {
  if (state.pendingEvent) return null;
  if ((state.solarStormDays ?? 0) > 0) return null;
  if (state.day < 50) return null;
  if (state.playerRole === 'opposition') return null;
  if (state.day - state.lastEventDay < 36) return null;
  if (Math.random() >= 0.07) return null;
  return {
    id: `evt_solar_${state.day}`,
    title: 'Tempesta solare sulla rete',
    category: 'energy',
    triggeredDay: state.day,
    description:
      'Una tempesta solare disturba satelliti e inverter. Solare ed eolico perdono resa finché la magnetosfera non si calma.',
    choices: [
      {
        id: 'storm_shield',
        label: 'Proteggi inverter e richiama riserve fossili',
        description: 'Spendi cassa per accorciare il blackout delle rinnovabili.',
        effectsPreview: 'Cassa -$6B | Tempesta 4 giorni | Stabilità +2',
        treasuryDeltaB: -6,
        stabilityDelta: 2,
        solarStormDays: 4,
      },
      {
        id: 'storm_ride',
        label: 'Lascia che la rete assorba il disturbo',
        description: 'Nessuna spesa immediata, ma solare ed eolico restano deboli più a lungo.',
        effectsPreview: 'Tempesta 10 giorni | Consenso -3 | Imprese -4',
        approvalDelta: -3,
        solarStormDays: 10,
        groupDeltas: { business: -4, middleClass: -2 },
      },
    ],
  };
}
