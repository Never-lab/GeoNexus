import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { createServer } from 'vite';

const root = join(dirname(fileURLToPath(import.meta.url)), '..');
const outDir = join(root, 'native', 'assets');
const outFile = join(outDir, 'world_2026.json');
const plantKinds = new Set(['gas', 'coal', 'solar', 'wind', 'hydro', 'nuclear']);

function round2(value) {
  return Math.round(value * 100) / 100;
}

const server = await createServer({
  root,
  server: { middlewareMode: true },
  appType: 'custom',
  logLevel: 'error',
});

try {
  const mod = await server.ssrLoadModule('/src/data/world2026.ts');
  const world = mod.createInitialWorldState('380', 'government');
  const cabinet = await server.ssrLoadModule('/src/engine/cabinet.ts');
  const systems = await server.ssrLoadModule('/src/engine/systems.ts');
  const politicians = await server.ssrLoadModule('/src/data/politicians.ts');
  const nations = Object.values(world.nations)
    .map((nation) => {
      if (!nation.baseEnergyDemandGW || nation.baseEnergyDemandGW <= 0) {
        throw new Error(`${nation.isoNum} is missing base energy demand`);
      }
      const plants = nation.powerPlants.map((plant) => {
        if (!plantKinds.has(plant.type)) {
          throw new Error(`${nation.isoNum} has unknown plant ${plant.type}`);
        }
        return {
          kind: plant.type,
          capacity_gw: plant.capacityGW,
          build_days_left: plant.buildDaysLeft,
          maintenance_b: plant.maintenanceMonthlyB,
        };
      });
      if (plants.length === 0) {
        throw new Error(`${nation.isoNum} has no power plants`);
      }
      const budget = nation.budget;
      const mods = cabinet.computeCabinetModifiers(nation);
      const sanctionedBy = nation.sanctionedBy.length;
      return {
        iso_num: nation.isoNum,
        name: nation.name,
        capital: nation.capital,
        continent: nation.continent,
        leader_title: nation.leaderTitle,
        is_major: nation.isMajor,
        nuclear_law: nation.activeLawIds.includes('nuclear_revival'),
        law_ids: nation.activeLawIds,
        population_m: nation.populationM,
        gdp_b: nation.gdpB,
        gdp_growth_pct: nation.gdpGrowthPct,
        debt_to_gdp_pct: nation.debtToGdpPct,
        spread_bps: nation.spreadBps,
        inflation_pct: nation.inflationPct,
        unemployment_pct: nation.unemploymentPct,
        treasury_b: nation.treasuryB,
        monthly_balance_b: nation.monthlyBalanceB,
        education_quality: nation.educationQuality,
        healthcare_quality: nation.healthcareQuality,
        stability_pct: nation.stabilityPct,
        unrest_pct: nation.unrestPct,
        approval_pct: nation.approvalPct,
        political_capital: nation.politicalCapital,
        military_strength: nation.militaryStrength,
        in_eu: nation.alliances.includes('UE'),
        in_g7: nation.alliances.includes('G7'),
        alliances: nation.alliances,
        income_tax: nation.taxes.incomeTax,
        corporate_tax: nation.taxes.corporateTax,
        vat_tax: nation.taxes.vatTax,
        energy_excise: nation.taxes.energyExcise,
        tariffs: nation.taxes.tariffs,
        wealth_tax: nation.taxes.wealthTax,
        budget_healthcare: budget.healthcare,
        budget_education: budget.education,
        budget_infrastructure: budget.infrastructure,
        budget_defense: budget.defense,
        budget_welfare: budget.welfare,
        budget_research: budget.researchGreen,
        budget_security: budget.security,
        budget_pct: round2(
          budget.healthcare +
            budget.education +
            budget.infrastructure +
            budget.defense +
            budget.welfare +
            budget.researchGreen +
            budget.security
        ),
        lat: nation.lat,
        lon: nation.lon,
        infrastructure_quality: nation.infrastructureQuality,
        base_energy_demand_gw: nation.baseEnergyDemandGW,
        energy_demand_gw: nation.energyDemandGW,
        energy_supply_gw: nation.energySupplyGW,
        energy_reserve_ratio: nation.energyReserveRatio,
        electricity_price_idx: nation.electricityPriceIdx,
        co2_emissions_mt: nation.co2EmissionsMt,
        endowment_energy: nation.resourceEndowment.energy,
        endowment_oil: nation.resourceEndowment.oilGas,
        endowment_minerals: nation.resourceEndowment.minerals,
        endowment_agriculture: nation.resourceEndowment.agriculture,
        endowment_manufacturing: nation.resourceEndowment.manufacturing,
        endowment_tech: nation.resourceEndowment.tech,
        endowment_services: nation.resourceEndowment.services,
        endowment_defense: nation.resourceEndowment.defense,
        trade_partners: nation.tradePartners.length,
        trade_partner_isos: nation.tradePartners,
        energy_partners: nation.energyPartners.length,
        energy_partner_isos: nation.energyPartners,
        // Opening instruments are the full trade/finance/energy set.
        sanctioned_by: sanctionedBy,
        sanctions_against: nation.sanctionsAgainst,
        relations: Object.fromEntries(
          Object.entries(nation.relations).filter(([, value]) => value !== 0)
        ),
        war_count: nation.atWarWith.length,
        war_exhaustion: nation.warExhaustion,
        oil_shortage_pct: nation.resources?.oilGas?.shortagePct ?? 0,
        ally_defense_bonus: systems.allyDefenseBonus(nation, world.nations),
        forces: {
          land: nation.forces.land,
          air: nation.forces.air,
          sea: nation.forces.sea,
        },
        cab_energy_build_speed: mods.energyBuildSpeedBonus,
        cab_energy_efficiency: mods.energyEfficiencyBonus,
        cab_revenue_mult: mods.revenueMult,
        cab_spread_bps: mods.spreadDeltaBps,
        cab_growth: mods.gdpGrowthDelta,
        cab_healthcare: mods.healthcareDelta,
        cab_stability: mods.stabilityDelta,
        cab_unrest: mods.unrestDelta,
        cab_approval: mods.approvalDelta,
        cab_military: mods.militaryDelta,
        cab_political_capital: mods.politicalCapitalDelta,
        social_groups: nation.socialGroups.map((group) => ({
          id: group.id,
          share_pct: group.sharePct,
          approval: group.approval,
          disposable_income_idx: group.disposableIncomeIdx,
          strike_risk: group.strikeRisk,
        })),
        plants,
        total_seats: nation.totalSeats,
        election_cycle_days: nation.electionCycleDays,
        next_election_day: nation.nextElectionDay,
        parties: nation.parties.map((party) => ({
          id: party.id,
          name: party.name,
          short_name: party.shortName,
          seats: party.seats,
          econ_axis: party.econAxis,
          social_axis: party.socialAxis,
          green_axis: party.greenAxis,
          in_coalition: party.inCoalition,
          is_player_party: party.isPlayerParty,
          support_pct: party.supportPct,
        })),
        politicians: (nation.politicians ?? []).map((person) => ({
          id: person.id,
          first_name: person.firstName,
          last_name: person.lastName,
          age: person.age,
          gender: person.gender,
          birthplace: person.birthplace,
          party_id: person.partyId,
          role_title: person.roleTitle,
          ministry: person.ministryId,
          ideology_label: person.ideologyLabel,
          competence: person.competence,
          loyalty: person.loyalty,
          charisma: person.charisma,
          integrity: person.integrity,
          ambition: person.ambition,
          traits: person.traits,
          in_scandal: Boolean(person.inScandal),
          econ_axis: person.econAxis,
          social_axis: person.socialAxis,
          green_axis: person.greenAxis,
          bio: person.bio,
          background: person.background,
          portrait: {
            skin_tone: person.portrait.skinTone,
            hair_color: person.portrait.hairColor,
            hair_style: person.portrait.hairStyle,
            suit_color: person.portrait.suitColor,
            tie_color: person.portrait.tieColor,
            bg_tone: person.portrait.bgTone,
            glasses: person.portrait.glasses,
            beard: person.portrait.beard,
            age_lines: person.portrait.ageLines,
            uniform: Boolean(person.portrait.uniform),
          },
          portrait_key: person.portraitKey ?? null,
          tenure_days: person.tenureDays,
        })),
      };
    })
    .sort((left, right) => left.iso_num.localeCompare(right.iso_num));

  if (nations.length !== 173) {
    throw new Error(`expected 173 nations, got ${nations.length}`);
  }

  mkdirSync(outDir, { recursive: true });
  const wars = world.activeWars.map((war) => ({
    attacker: war.attackerIso,
    defender: war.defenderIso,
    intensity: war.intensity,
    attacker_progress: war.attackerProgress,
    attacker_commit: war.attackerCommit,
    defender_commit: war.defenderCommit,
  }));
  const treaties = (world.diplomacy?.treaties ?? [])
    .filter((treaty) => treaty.active)
    .map((treaty) => ({
      kind: treaty.type,
      a: treaty.signatoryA,
      b: treaty.signatoryB,
      level: treaty.level,
      expires_day: treaty.expiresDay,
      active: treaty.active,
    }));
  const nationOrder = Object.keys(world.nations);
  const majorOrder = nationOrder.filter(
    (iso) => world.nations[iso].isMajor && iso !== world.playerNationIso
  );
  const agencies = nationOrder
    .filter((iso) => world.nations[iso].isMajor)
    .map((iso) => {
      const agency = world.intelligence.agencies[iso];
      if (!agency) {
        throw new Error(`${iso} is missing an intelligence agency`);
      }
      const director = politicians.getCabinetMap(world.nations[iso]).intelligence;
      return {
        iso,
        specialty: agency.specialty,
        director_competence: director ? director.competence : null,
        spymaster: Boolean(director?.traits.includes('spymaster')),
        agents: agency.agents.map((agent) => ({
          id: agent.id,
          skill: agent.skill,
          stealth: agent.stealth,
        })),
        networks: Object.values(agency.networks).map((network) => ({
          target: network.targetIso,
          strength: network.strength,
          cover: network.cover,
          infiltration: network.infiltration,
        })),
        dossiers: Object.values(agency.dossiers).map((dossier) => ({
          target: dossier.targetIso,
          intel_level: dossier.intelLevel,
        })),
      };
    });
  if (agencies.length !== 51) {
    throw new Error(`expected 51 agencies, got ${agencies.length}`);
  }
  writeFileSync(
    outFile,
    `${JSON.stringify({
      player: world.playerNationIso,
      nation_order: nationOrder,
      major_order: majorOrder,
      wars,
      treaties,
      agencies,
      nations,
    })}\n`
  );
  console.log(`Wrote ${nations.length} nations to ${outFile}`);
} finally {
  await server.close();
}
