import { describe, expect, it } from 'vitest';
import { getCabinetMap, getHeadOfGovernment } from '../data/politicians';
import { createInitialWorldState } from '../data/world2026';
import { performDiplomaticAction } from './diplomacy';
import {
  SUMMIT_TRACKS,
  SUMMIT_TRACK_ORDER,
  TREATY_CATALOG,
  TREATY_ORDER,
  computeTreatyModifiers,
  ensureWorldDiplomacy,
  evaluateTreatyAcceptance,
  getIncomingProposals,
  getNationActiveTreaties,
  getSummitCooldownRemaining,
  getSummitOfficial,
  getTreatiesBetween,
  holdOfficialSummit,
  proposeDetailedTreaty,
  renewTreaty,
  respondToDiplomaticProposal,
  revokeTreaty,
  settleDiplomacyMonthly,
} from './diplomacyAdvanced';
import {
  advanceSimulationDay,
  ensureWorldSystems,
  recalculateNationEconomy,
} from './simulation';
import { DiplomaticProposal, SummitTrack, TreatyType, WorldState } from './types';

function makeWorld(playerIso = '380'): WorldState {
  const world = createInitialWorldState(playerIso, 'government');
  return {
    ...world,
    nations: {
      ...world.nations,
      [playerIso]: {
        ...world.nations[playerIso],
        politicalCapital: 95,
        treasuryB: 60,
      },
    },
  };
}

describe('GeoNexus 2026 — Modulo 4: Diplomazia Avanzata tra Funzionari e Governi', () => {
  it('hydrates 2026 baseline treaties & opening proposal idempotently, including legacy saves via ensureWorldSystems', () => {
    const world = createInitialWorldState('380', 'government');
    expect(world.diplomacy).toBeDefined();
    const dip = world.diplomacy!;

    // Baseline 2026 treaties exist (Quirinale IT-FR, Piano Industriale IT-DE, USA-UK, CN-RU, etc.)
    const itTreaties = getNationActiveTreaties(world, '380');
    expect(itTreaties.length).toBeGreaterThanOrEqual(3);
    expect(itTreaties.some((t) => t.title.includes('Quirinale'))).toBe(true);
    expect(dip.treaties.some((t) => t.signatoryA === '840' && t.signatoryB === '826' && t.type === 'intel_sharing')).toBe(true);
    expect(dip.treaties.some((t) => t.signatoryA === '156' && t.signatoryB === '643' && t.type === 'energy_corridor')).toBe(true);

    // Opening incoming AI proposal is ready for player
    const incoming = getIncomingProposals(world, '380');
    expect(incoming.length).toBeGreaterThanOrEqual(1);
    expect(incoming[0].proposerOfficialName.length).toBeGreaterThan(2);

    // Idempotency check
    const countBefore = dip.treaties.length;
    const propBefore = dip.proposals.length;
    const rehydrated = ensureWorldDiplomacy(world);
    expect(rehydrated.diplomacy!.treaties.length).toBe(countBefore);
    expect(rehydrated.diplomacy!.proposals.length).toBe(propBefore);

    // Legacy save without world.diplomacy is cleanly hydrated by ensureWorldSystems
    const legacySave: WorldState = { ...world, diplomacy: undefined };
    const hydratedLegacy = ensureWorldSystems(legacySave);
    expect(hydratedLegacy.diplomacy).toBeDefined();
    expect(hydratedLegacy.diplomacy!.treaties.length).toBeGreaterThanOrEqual(8);
    expect(getIncomingProposals(hydratedLegacy, '380').length).toBeGreaterThanOrEqual(1);
  });

  it('evaluates treaty acceptance factoring relations, bloc/alliances, ideology distance, war/sanctions, and BOTH nations ministers', () => {
    const base = makeWorld('380');

    // Spain (724): friendly UE+NATO partner
    const esEval = evaluateTreatyAcceptance(base, '724', 'preferential_trade');
    expect(esEval.canPropose).toBe(true);
    expect(esEval.probabilityPct).toBeGreaterThanOrEqual(70);
    expect(esEval.hostOfficial).not.toBeNull();
    expect(esEval.guestOfficial).not.toBeNull();
    expect(esEval.reasons.length).toBeGreaterThanOrEqual(3);

    // Lower relations strictly lowers acceptance probability
    const colderWorld: WorldState = {
      ...base,
      nations: {
        ...base.nations,
        '380': {
          ...base.nations['380'],
          relations: { ...base.nations['380'].relations, '724': 20 },
        },
        '724': {
          ...base.nations['724'],
          relations: { ...base.nations['724'].relations, '380': 20 },
        },
      },
    };
    const colderEval = evaluateTreatyAcceptance(colderWorld, '724', 'preferential_trade');
    expect(colderEval.probabilityPct).toBeLessThan(esEval.probabilityPct);

    // Improving BOTH host & guest ministers' competence and charisma strictly boosts acceptance
    const tunedBase: WorldState = {
      ...colderWorld,
      nations: {
        ...colderWorld.nations,
        '380': {
          ...colderWorld.nations['380'],
          politicians: (colderWorld.nations['380'].politicians ?? []).map((p) =>
            p.ministryId === 'economy' || p.ministryId === 'foreign'
              ? { ...p, competence: 40, charisma: 40, traits: [] }
              : p
          ),
        },
        '724': {
          ...colderWorld.nations['724'],
          politicians: (colderWorld.nations['724'].politicians ?? []).map((p) =>
            p.ministryId === 'economy' ? { ...p, competence: 40, charisma: 40, traits: [] } : p
          ),
        },
      },
    };
    const weakMinEval = evaluateTreatyAcceptance(tunedBase, '724', 'preferential_trade');

    const strongHostWorld: WorldState = {
      ...tunedBase,
      nations: {
        ...tunedBase.nations,
        '380': {
          ...tunedBase.nations['380'],
          politicians: (tunedBase.nations['380'].politicians ?? []).map((p) =>
            p.ministryId === 'economy' || p.ministryId === 'foreign'
              ? { ...p, competence: 95, charisma: 95, traits: ['diplomatic_envoy'] }
              : p
          ),
        },
      },
    };
    const strongHostEval = evaluateTreatyAcceptance(strongHostWorld, '724', 'preferential_trade');
    expect(strongHostEval.probabilityPct).toBeGreaterThan(weakMinEval.probabilityPct);

    const strongBothWorld: WorldState = {
      ...strongHostWorld,
      nations: {
        ...strongHostWorld.nations,
        '724': {
          ...strongHostWorld.nations['724'],
          politicians: (strongHostWorld.nations['724'].politicians ?? []).map((p) =>
            p.ministryId === 'economy'
              ? { ...p, competence: 96, charisma: 94, traits: ['diplomatic_envoy'] }
              : p
          ),
        },
      },
    };
    const strongBothEval = evaluateTreatyAcceptance(strongBothWorld, '724', 'preferential_trade');
    expect(strongBothEval.probabilityPct).toBeGreaterThan(strongHostEval.probabilityPct);

    // Opposite bloc & sanctions block regular treaties, but non_aggression is allowed when rel >= -25
    const ruBlocked = evaluateTreatyAcceptance(base, '643', 'defense_pact');
    expect(ruBlocked.canPropose).toBe(false);
    expect(ruBlocked.probabilityPct).toBe(0);

    const thawRu: WorldState = {
      ...base,
      nations: {
        ...base.nations,
        '380': {
          ...base.nations['380'],
          relations: { ...base.nations['380'].relations, '643': -10 },
        },
      },
    };
    const ruNonAgg = evaluateTreatyAcceptance(thawRu, '643', 'non_aggression');
    expect(ruNonAgg.canPropose).toBe(true);
    expect(ruNonAgg.probabilityPct).toBeGreaterThan(0);
    expect(ruNonAgg.reasons.some((r) => r.label.includes('sanzioni'))).toBe(true);

    // Ideology distance affects probability
    const distantIdeo: WorldState = {
      ...colderWorld,
      nations: {
        ...colderWorld.nations,
        '724': {
          ...colderWorld.nations['724'],
          parties: colderWorld.nations['724'].parties.map((p) =>
            p.inCoalition ? { ...p, econAxis: -0.95, socialAxis: -0.95, greenAxis: 0.95 } : p
          ),
        },
      },
    };
    const alignedIdeo: WorldState = {
      ...colderWorld,
      nations: {
        ...colderWorld.nations,
        '724': {
          ...colderWorld.nations['724'],
          parties: colderWorld.nations['724'].parties.map((p) =>
            p.inCoalition ? { ...p, econAxis: 0.5, socialAxis: 0.65, greenAxis: -0.35 } : p
          ),
        },
      },
    };
    expect(evaluateTreatyAcceptance(alignedIdeo, '724', 'defense_pact').probabilityPct).toBeGreaterThan(
      evaluateTreatyAcceptance(distantIdeo, '724', 'defense_pact').probabilityPct
    );

    // Opposition mode blocks treaty proposals
    const oppEval = evaluateTreatyAcceptance({ ...base, playerRole: 'opposition' }, '724', 'preferential_trade');
    expect(oppEval.canPropose).toBe(false);
    expect(oppEval.blocker).toContain('opposizione');
  });

  it('supports proposing, signing, rejecting, renewing, revoking all 6 treaty types and applies their real modifiers', () => {
    expect(TREATY_ORDER).toHaveLength(6);
    for (const tp of TREATY_ORDER) {
      expect(TREATY_CATALOG[tp].label.length).toBeGreaterThan(4);
    }

    let world = makeWorld('380');
    // Ensure high relations with Spain ('724') so all 6 treaties are eligible
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': {
          ...world.nations['380'],
          politicalCapital: 100,
          treasuryB: 80,
          relations: { ...world.nations['380'].relations, '724': 75 },
          tradePartners: world.nations['380'].tradePartners.filter((x) => x !== '724'),
          energyPartners: world.nations['380'].energyPartners.filter((x) => x !== '724'),
        },
        '724': {
          ...world.nations['724'],
          relations: { ...world.nations['724'].relations, '380': 75 },
          tradePartners: world.nations['724'].tradePartners.filter((x) => x !== '380'),
          energyPartners: world.nations['724'].energyPartners.filter((x) => x !== '380'),
        },
      },
    };

    // Test deterministic rejection first (rollOverride = 99.9)
    const rejected = proposeDetailedTreaty(world, '724', 'preferential_trade', { rollOverride: 99.9 });
    expect(rejected.ok).toBe(false);
    expect(rejected.accepted).toBe(false);
    expect(rejected.state.nations['380'].politicalCapital).toBeLessThan(world.nations['380'].politicalCapital);
    expect(getTreatiesBetween(rejected.state, '380', '724')).toHaveLength(0);

    // Now sign all 6 treaty types with Spain deterministically
    const modsBefore = computeTreatyModifiers(world, '380');
    const econBefore = recalculateNationEconomy(world.nations['380'], world.market, 1, modsBefore);

    for (const treatyType of TREATY_ORDER as TreatyType[]) {
      world = {
        ...world,
        nations: {
          ...world.nations,
          '380': { ...world.nations['380'], politicalCapital: 95 },
        },
      };
      const signed = proposeDetailedTreaty(world, '724', treatyType, { rollOverride: 0 });
      expect(signed.ok).toBe(true);
      expect(signed.accepted).toBe(true);
      expect(signed.treaty).toBeDefined();
      world = signed.state;
    }

    const treatiesWithEs = getTreatiesBetween(world, '380', '724');
    expect(treatiesWithEs).toHaveLength(6);
    expect(world.nations['380'].tradePartners).toContain('724');
    expect(world.nations['380'].energyPartners).toContain('724');

    // Modifiers reflect all 6 signed treaties
    const modsAfter = computeTreatyModifiers(world, '380');
    expect(modsAfter.tradeBonus).toBeGreaterThan(modsBefore.tradeBonus);
    expect(modsAfter.energyBonusGW).toBeGreaterThan(modsBefore.energyBonusGW);
    expect(modsAfter.researchBonus).toBeGreaterThan(modsBefore.researchBonus);
    expect(modsAfter.militaryBonus).toBeGreaterThan(modsBefore.militaryBonus);
    expect(modsAfter.intelDefenseBonus).toBeGreaterThan(modsBefore.intelDefenseBonus);
    expect(modsAfter.spreadReductionBps).toBeGreaterThan(modsBefore.spreadReductionBps);

    // Economy recalculation visibly increases energy supply and lowers spread
    const econAfter = recalculateNationEconomy(world.nations['380'], world.market, 1, modsAfter);
    expect(econAfter.energySupplyGW).toBeGreaterThan(econBefore.energySupplyGW);
    expect(econAfter.spreadBps).toBeLessThan(econBefore.spreadBps);

    // Renewing an active treaty extends expiry and upgrades level
    const energyTreaty = treatiesWithEs.find((t) => t.type === 'energy_corridor')!;
    const prevExpiry = energyTreaty.expiresDay;
    const prevLevel = energyTreaty.level;
    const renewed = renewTreaty(world, energyTreaty.id);
    expect(renewed.ok).toBe(true);
    expect(renewed.treaty!.expiresDay).toBeGreaterThan(prevExpiry);
    expect(renewed.treaty!.level).toBeGreaterThanOrEqual(prevLevel);
    world = renewed.state;

    // Revoking terminates the treaty, lowers relations, and drops energyBonusGW back to 0
    const relBeforeRevoke = world.nations['380'].relations['724'] ?? 0;
    const revoked = revokeTreaty(world, energyTreaty.id);
    expect(revoked.ok).toBe(true);
    expect(revoked.state.nations['380'].relations['724']).toBeLessThan(relBeforeRevoke);
    expect(computeTreatyModifiers(revoked.state, '380').energyBonusGW).toBe(0);
  });

  it('executes all 6 official bilateral summit tracks using real counterpart politicians, applies track effects, and enforces cooldowns', () => {
    expect(SUMMIT_TRACK_ORDER).toHaveLength(6);
    let world = makeWorld('380');
    const targetIso = '250'; // Francia (UE + major + real cabinet)

    // Ensure cyber sabotage active to verify intelligence summit trims it too
    world = {
      ...world,
      nations: {
        ...world.nations,
        '380': {
          ...world.nations['380'],
          intelCyberSabotageDays: 20,
          energyPartners: world.nations['380'].energyPartners.filter((x) => x !== targetIso),
        },
      },
    };

    const itHead = getHeadOfGovernment(world.nations['380']);
    const frHead = getHeadOfGovernment(world.nations[targetIso]);
    expect(itHead).not.toBeNull();
    expect(frHead).not.toBeNull();

    for (const track of SUMMIT_TRACK_ORDER as SummitTrack[]) {
      expect(SUMMIT_TRACKS[track].label.length).toBeGreaterThan(4);
      world = {
        ...world,
        nations: {
          ...world.nations,
          '380': { ...world.nations['380'], politicalCapital: 95, treasuryB: 60 },
        },
      };

      const expectedHost = getSummitOfficial(world.nations['380'], track, false);
      const expectedGuest = getSummitOfficial(world.nations[targetIso], track, true);
      expect(expectedHost).not.toBeNull();
      expect(expectedGuest).not.toBeNull();

      const beforePlayer = world.nations['380'];
      const beforeEu = world.euFederationProgress;
      const beforeIp = world.intelligence!.agencies['380'].intelPoints;
      const beforeGridRes = beforePlayer.researchProgress?.grid_storage ?? 0;
      const beforeChipRes = beforePlayer.researchProgress?.chip_line ?? 0;
      const beforeMedRes = beforePlayer.researchProgress?.field_medicine ?? 0;

      // Roll = 1 -> deterministic breakthrough
      const res = holdOfficialSummit(world, targetIso, track, { rollOverride: 1 });
      expect(res.ok).toBe(true);
      expect(res.exchange).toBeDefined();
      expect(res.exchange!.outcome).toBe('breakthrough');
      expect(res.exchange!.hostOfficialId).toBe(expectedHost!.id);
      expect(res.exchange!.guestOfficialId).toBe(expectedGuest!.id);
      expect(res.exchange!.hostOfficialName).toContain(expectedHost!.lastName);
      expect(res.exchange!.guestOfficialName).toContain(expectedGuest!.lastName);

      const afterPlayer = res.state.nations['380'];
      if (track === 'heads_of_government') {
        expect(res.state.euFederationProgress).toBeGreaterThan(beforeEu);
      } else if (track === 'economy') {
        expect(afterPlayer.treasuryB).toBeGreaterThan(beforePlayer.treasuryB);
        expect(afterPlayer.researchProgress?.chip_line ?? 0).toBeGreaterThan(beforeChipRes);
      } else if (track === 'energy') {
        expect(afterPlayer.infrastructureQuality).toBeGreaterThan(beforePlayer.infrastructureQuality);
        expect(afterPlayer.researchProgress?.grid_storage ?? 0).toBeGreaterThan(beforeGridRes);
        expect(afterPlayer.energyPartners).toContain(targetIso);
      } else if (track === 'defense') {
        expect(afterPlayer.militaryStrength).toBeGreaterThan(beforePlayer.militaryStrength);
        expect(afterPlayer.researchProgress?.field_medicine ?? 0).toBeGreaterThan(beforeMedRes);
      } else if (track === 'intelligence') {
        expect(res.state.intelligence!.agencies['380'].intelPoints).toBeGreaterThan(beforeIp);
        expect(res.state.intelligence!.agencies['380'].dossiers[targetIso]?.intelLevel ?? 0).toBeGreaterThan(10);
        expect(afterPlayer.intelCyberSabotageDays ?? 0).toBeLessThan(20);
      }

      // Cooldown immediately active and blocks repeat call
      expect(getSummitCooldownRemaining(res.state, targetIso, track)).toBe(
        SUMMIT_TRACKS[track].cooldownDays
      );
      const blocked = holdOfficialSummit(res.state, targetIso, track);
      expect(blocked.ok).toBe(false);
      expect(blocked.message).toContain('ricarica');

      world = res.state;
    }

    expect(world.diplomacy!.exchanges).toHaveLength(6);

    // Vacant ministry blocks summit for that track
    const frCab = getCabinetMap(world.nations['380']);
    const withoutEnergyMin: WorldState = {
      ...world,
      diplomacy: { ...world.diplomacy!, summitCooldowns: {} },
      nations: {
        ...world.nations,
        '380': {
          ...world.nations['380'],
          politicians: (world.nations['380'].politicians ?? []).map((p) =>
            p.id === frCab.energy?.id ? { ...p, ministryId: null } : p
          ),
        },
      },
    };
    const vacantRes = holdOfficialSummit(withoutEnergyMin, targetIso, 'energy');
    expect(vacantRes.ok).toBe(false);
    expect(vacantRes.message).toContain('vacante');
  });

  it('handles accepting and declining incoming AI diplomatic proposals (treaty, summit, aid_exchange)', () => {
    let world = makeWorld('380');
    const customProposals: DiplomaticProposal[] = [
      {
        id: 'prop_test_treaty',
        fromIso: '724',
        toIso: '380',
        createdDay: 0,
        expiresDay: 90,
        kind: 'treaty',
        treatyType: 'preferential_trade',
        title: 'Accordo Commerciale Preferenziale con Spagna',
        message: 'Madrid propone un trattato bilaterale preferenziale.',
        effectsPreview: '+4% Export',
        proposerOfficialName: 'Delegato Madrid',
      },
      {
        id: 'prop_test_summit',
        fromIso: '276',
        toIso: '380',
        createdDay: 0,
        expiresDay: 90,
        kind: 'summit',
        summitTrack: 'economy',
        title: 'Vertice Economico Roma–Berlino',
        message: 'Berlino invita Roma a un tavolo economico.',
        effectsPreview: 'Dividendo export gratuito',
        proposerOfficialName: 'Ministro Berlino',
      },
      {
        id: 'prop_test_aid',
        fromIso: '250',
        toIso: '380',
        createdDay: 0,
        expiresDay: 90,
        kind: 'aid_exchange',
        aidAmountB: 3.0,
        title: 'Fondo Co-Investimento Parigi–Roma',
        message: 'Parigi propone un fondo congiunto da $3B.',
        effectsPreview: '+$3B cassa',
        proposerOfficialName: 'Ministro Parigi',
      },
      {
        id: 'prop_test_decline',
        fromIso: '826',
        toIso: '380',
        createdDay: 0,
        expiresDay: 90,
        kind: 'treaty',
        treatyType: 'tech_exchange',
        title: 'Scambio Tech Londra–Roma',
        message: 'Londra propone un consorzio tecnologico.',
        effectsPreview: '+Ricerca',
        proposerOfficialName: 'Ministro Londra',
      },
    ];

    world = {
      ...world,
      diplomacy: {
        ...world.diplomacy!,
        proposals: customProposals,
      },
    };

    // 1. Accept treaty proposal
    const accTreaty = respondToDiplomaticProposal(world, 'prop_test_treaty', true);
    expect(accTreaty.ok).toBe(true);
    expect(getTreatiesBetween(accTreaty.state, '380', '724').some((t) => t.type === 'preferential_trade')).toBe(true);
    world = accTreaty.state;

    // 2. Accept summit proposal (free & records OfficialExchangeRecord)
    const exchBefore = world.diplomacy!.exchanges.length;
    const accSummit = respondToDiplomaticProposal(world, 'prop_test_summit', true);
    expect(accSummit.ok).toBe(true);
    expect(accSummit.state.diplomacy!.exchanges.length).toBe(exchBefore + 1);
    world = accSummit.state;

    // 3. Accept aid exchange proposal
    const treasuryBefore = world.nations['380'].treasuryB;
    const accAid = respondToDiplomaticProposal(world, 'prop_test_aid', true);
    expect(accAid.ok).toBe(true);
    expect(accAid.state.nations['380'].treasuryB).toBeCloseTo(treasuryBefore + 3.0, 2);
    world = accAid.state;

    // 4. Decline proposal -> removes proposal, lowers relations, does not sign treaty
    const ukRelBefore = world.nations['380'].relations['826'] ?? 0;
    const declined = respondToDiplomaticProposal(world, 'prop_test_decline', false);
    expect(declined.ok).toBe(true);
    expect(declined.state.nations['380'].relations['826']).toBe(ukRelBefore - 3);
    expect(getTreatiesBetween(declined.state, '380', '826')).toHaveLength(0);
    expect(declined.state.diplomacy!.proposals).toHaveLength(0);
  });

  it('auto-terminates active treaties on war declaration and during monthly settlement, expires old treaties, and generates AI proposals', () => {
    let world = makeWorld('380');
    // Italy starts with Trattato del Quirinale with France ('250')
    expect(getTreatiesBetween(world, '380', '250').length).toBeGreaterThanOrEqual(1);

    // 1. Declaring war via classic performDiplomaticAction immediately breaks treaties with France
    const warRes = performDiplomaticAction(world, '250', 'declare_war');
    expect(warRes.ok).toBe(true);
    expect(getTreatiesBetween(warRes.state, '380', '250')).toHaveLength(0);
    expect(
      warRes.state.diplomacy!.treaties.some(
        (t) => !t.active && t.terminationReason?.includes('guerra')
      )
    ).toBe(true);

    // 2. settleDiplomacyMonthly also catches war started externally & expires aged treaties + grants intel_sharing IP
    let settleWorld = makeWorld('380');
    // Add an intel_sharing treaty with Germany ('276') and an expiring treaty
    const intelSign = proposeDetailedTreaty(
      {
        ...settleWorld,
        nations: {
          ...settleWorld.nations,
          '380': {
            ...settleWorld.nations['380'],
            politicalCapital: 100,
            relations: { ...settleWorld.nations['380'].relations, '276': 80 },
          },
          '276': {
            ...settleWorld.nations['276'],
            relations: { ...settleWorld.nations['276'].relations, '380': 80 },
          },
        },
      },
      '276',
      'intel_sharing',
      { rollOverride: 0 }
    );
    expect(intelSign.ok).toBe(true);
    settleWorld = intelSign.state;

    // Force USA-UK defense treaty to expire on day 30, and simulate external war between CN (156) and RU (643)
    settleWorld = {
      ...settleWorld,
      intelligence: {
        ...settleWorld.intelligence!,
        agencies: {
          ...settleWorld.intelligence!.agencies,
          '380': { ...settleWorld.intelligence!.agencies['380'], intelPoints: 50 },
        },
      },
      nations: {
        ...settleWorld.nations,
        '156': { ...settleWorld.nations['156'], atWarWith: ['643'] },
        '643': { ...settleWorld.nations['643'], atWarWith: [...settleWorld.nations['643'].atWarWith, '156'] },
      },
      diplomacy: {
        ...settleWorld.diplomacy!,
        proposals: [],
        treaties: settleWorld.diplomacy!.treaties.map((t) =>
          t.id === 'treaty_base_it_us_difesa' ? { ...t, expiresDay: 30 } : t
        ),
      },
    };

    const afterMonth = settleDiplomacyMonthly(settleWorld, 30);
    // CN-RU energy corridor broken by war
    expect(getTreatiesBetween(afterMonth, '156', '643')).toHaveLength(0);
    // IT-US treaty expired cleanly on day 30
    const itUs = afterMonth.diplomacy!.treaties.find((t) => t.id === 'treaty_base_it_us_difesa');
    expect(itUs?.active).toBe(false);
    expect(itUs?.terminationReason).toContain('Scaduto');
    // Monthly intel_sharing granted IP to Italy
    expect(afterMonth.intelligence!.agencies['380'].intelPoints).toBeGreaterThan(50);

    // Over 6 months, deterministic AI diplomacy generates at least 1 incoming proposal for player
    let propWorld: WorldState = {
      ...makeWorld('380'),
      diplomacy: { ...makeWorld('380').diplomacy!, proposals: [] },
    };
    for (let m = 1; m <= 6; m++) {
      propWorld = settleDiplomacyMonthly(propWorld, m * 30);
    }
    expect(propWorld.diplomacy!.proposals.length).toBeGreaterThanOrEqual(1);
  });

  it('accelerates monthly research from tech_exchange and runs 90-day full-world soak cleanly with zero NaN', () => {
    const worldWithTech = makeWorld('380');
    // Italy starts with Piano Industriale & Tecnologico (tech_exchange) with Germany!
    expect(computeTreatyModifiers(worldWithTech, '380').researchBonus).toBeGreaterThan(0);

    const worldWithoutTech: WorldState = {
      ...worldWithTech,
      diplomacy: {
        ...worldWithTech.diplomacy!,
        treaties: worldWithTech.diplomacy!.treaties.filter((t) => t.type !== 'tech_exchange'),
      },
    };
    expect(computeTreatyModifiers(worldWithoutTech, '380').researchBonus).toBe(0);

    let sWith = worldWithTech;
    let sWithout = worldWithoutTech;
    for (let d = 0; d < 30; d++) {
      sWith = advanceSimulationDay({ ...sWith, pendingEvent: null });
      sWithout = advanceSimulationDay({ ...sWithout, pendingEvent: null });
    }
    expect(sWith.nations['380'].researchProgress?.grid_storage ?? 0).toBeGreaterThan(
      sWithout.nations['380'].researchProgress?.grid_storage ?? 0
    );

    // Continue to 90 days and check finite values & fast daily tick
    const t0 = performance.now();
    for (let d = 0; d < 60; d++) {
      sWith = advanceSimulationDay({ ...sWith, pendingEvent: null });
    }
    const avgMs = (performance.now() - t0) / 60;
    const it = sWith.nations['380'];
    expect(sWith.day).toBe(90);
    expect(Number.isFinite(it.gdpB)).toBe(true);
    expect(Number.isFinite(it.spreadBps)).toBe(true);
    expect(Number.isFinite(it.energySupplyGW)).toBe(true);
    expect(Number.isFinite(it.militaryStrength)).toBe(true);
    expect(avgMs).toBeLessThan(20);
  });
});
