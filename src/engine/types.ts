export type MapMode =
  | 'political'
  | 'gdp'
  | 'energy'
  | 'stability'
  | 'diplomacy'
  | 'inflation';

export type PlayerRole = 'government' | 'opposition';

export type PlayerCareerRank =
  | 'activist'
  | 'deputy'
  | 'party_leader'
  | 'opposition_chief'
  | 'head_of_government'
  | 'statesman';

export type CampaignPlankId =
  | 'flat_tax_imprese'
  | 'salario_welfare'
  | 'sicurezza_confini'
  | 'transizione_verde'
  | 'nucleare_industria'
  | 'scudo_bollette'
  | 'europa_forte'
  | 'sovranita_agricola'
  | 'giovani_digitale'
  | 'mani_pulite';

export type CampaignActionId =
  | 'piazza_rally'
  | 'tv_debate'
  | 'social_blitz'
  | 'regional_tour'
  | 'opponent_dossier'
  | 'fundraiser_convention';

export interface CareerStartConfig {
  enabled: boolean;
  firstName: string;
  lastName: string;
  gender: 'M' | 'F';
  portraitKey: string;
  partyId: string;
  initialPlanks: CampaignPlankId[];
}

export interface ElectionPromise {
  plankId: CampaignPlankId;
  title: string;
  targetSummary: string;
  madeOnDay: number;
  deadlineDay: number;
  status: 'active' | 'fulfilled' | 'broken';
}

export interface CampaignLogEntry {
  id: string;
  day: number;
  dateStr: string;
  actionId: CampaignActionId | 'milestone' | 'election' | 'promise';
  headline: string;
  detail: string;
  pollDelta: number;
  tone: 'positive' | 'neutral' | 'negative';
}

export interface PollSnapshot {
  day: number;
  label: string;
  playerSupportPct: number;
  coalitionProjectedSeats: number;
}

export interface PlayerCareerState {
  enabled: boolean;
  politicianId: string;
  partyId: string;
  rank: PlayerCareerRank;
  careerXp: number;
  campaignFundsM: number; // Campaign war chest in millions USD/EUR
  credibility: number; // 0..100
  electionsWon: number;
  electionsContested: number;
  promises: ElectionPromise[];
}

export interface ElectionCampaignState {
  active: boolean;
  selectedPlanks: CampaignPlankId[]; // up to 3 core manifesto ideas
  momentum: number; // -20..+30
  turnoutBoost: number; // -5..+12
  actionCooldowns: Partial<Record<CampaignActionId, number>>; // day when action is ready again
  pollHistory: PollSnapshot[];
  log: CampaignLogEntry[];
  announcedElectionDay?: number;
}

export interface ElectionPartyOutcome {
  partyId: string;
  partyName: string;
  shortName: string;
  color: string;
  prevSupportPct: number;
  supportPct: number;
  prevSeats: number;
  seats: number;
  inCoalition: boolean;
  isPlayerParty: boolean;
}

export interface ElectionResultReport {
  day: number;
  dateStr: string;
  nationIso: string;
  nationName: string;
  totalSeats: number;
  majorityNeeded: number;
  turnoutPct: number;
  prevRole: PlayerRole;
  nextRole: PlayerRole;
  playerWon: boolean;
  wasSnapElection: boolean;
  coalitionSeats: number;
  winningCoalitionNames: string;
  newLeaderName: string;
  newLeaderId?: string;
  careerXpEarned: number;
  partyOutcomes: ElectionPartyOutcome[];
  activatedPromises: string[];
}

export type ResourceId =
  | 'energy'
  | 'oilGas'
  | 'minerals'
  | 'agriculture'
  | 'manufacturing'
  | 'tech'
  | 'services'
  | 'defense';

export type PlantType = 'nuclear' | 'gas' | 'coal' | 'solar' | 'wind' | 'hydro';

export type SocialGroupId =
  | 'workers'
  | 'middleClass'
  | 'business'
  | 'retirees'
  | 'youth'
  | 'farmers'
  | 'greens';

export type AllianceId = 'UE' | 'NATO' | 'BRICS+' | 'G7' | 'ASEAN' | 'UA_AFRICA' | 'MERCOSUR';

export type SanctionInstrument = 'trade' | 'finance' | 'energy';

export type BlocId = 'western' | 'eastern' | 'nonaligned';

export type ResearchNodeId = 'grid_storage' | 'chip_line' | 'field_medicine';

export type MinistryId =
  | 'head_of_government'
  | 'economy'
  | 'foreign'
  | 'defense'
  | 'interior'
  | 'energy'
  | 'health'
  | 'justice'
  | 'intelligence';

export type PoliticianTraitId =
  | 'iron_chancellor'
  | 'fiscal_hawk'
  | 'charismatic_orator'
  | 'diplomatic_envoy'
  | 'energy_technocrat'
  | 'defense_architect'
  | 'welfare_champion'
  | 'populist_tribune'
  | 'green_visionary'
  | 'spymaster'
  | 'reformist_jurist'
  | 'backroom_broker'
  | 'pragmatic_industrialist'
  | 'controversial_figure';

export interface PortraitSpec {
  skinTone: string;
  hairColor: string;
  hairStyle: 'short_part' | 'slick_back' | 'wavy_bob' | 'updo' | 'receding' | 'cropped' | 'silver_classic';
  suitColor: string;
  tieColor: string;
  bgTone: string;
  glasses: boolean;
  beard: 'none' | 'stubble' | 'trimmed' | 'mustache';
  ageLines: 0 | 1 | 2;
  uniform?: boolean;
}

export interface Politician {
  id: string;
  firstName: string;
  lastName: string;
  age: number;
  gender: 'M' | 'F';
  birthplace: string;
  partyId: string; // Matches PoliticalParty.id or 'independent' for technocrats
  roleTitle: string;
  ministryId: MinistryId | null;
  ideologyLabel: string;
  econAxis: number; // -1..1
  socialAxis: number; // -1..1
  greenAxis: number; // -1..1
  bio: string;
  background: string;
  competence: number; // 1..100
  loyalty: number; // 1..100
  charisma: number; // 1..100
  integrity: number; // 1..100
  ambition: number; // 1..100
  traits: PoliticianTraitId[];
  portrait: PortraitSpec;
  portraitKey?: string; // Optional key into bundled bespoke portrait images
  inScandal?: boolean;
  scandalHeadline?: string;
  tenureDays: number;
}

export type CabinetDirectiveId =
  | 'cabinet_council'
  | 'fast_track_energy'
  | 'anti_corruption_audit'
  | 'public_address';

export interface CabinetModifiers {
  gdpGrowthDelta: number;
  spreadDeltaBps: number;
  revenueMult: number;
  energyBuildSpeedBonus: number;
  energyEfficiencyBonus: number;
  stabilityDelta: number;
  unrestDelta: number;
  approvalDelta: number;
  healthcareDelta: number;
  militaryDelta: number;
  politicalCapitalDelta: number;
  diplomacyBonus: number;
  lawVoteBonus: number;
  scandalRiskReduction: number;
  avgCompetence: number;
  avgLoyalty: number;
  filledMinistries: number;
  totalMinistries: number;
  activeScandals: number;
}

export interface PowerPlant {
  id: string;
  name: string;
  type: PlantType;
  capacityGW: number;
  lat: number;
  lon: number;
  buildDaysLeft: number; // 0 = operational
  totalBuildDays: number;
  costB: number;
  maintenanceMonthlyB: number;
  co2PerGW: number;
}

export interface ResourceBalance {
  production: number;
  demand: number;
  netExport: number; // positive = exporting, negative = importing
  shortagePct: number; // 0..100
  localPriceIdx: number; // 100 = baseline
}

export interface TaxPolicy {
  incomeTax: number; // 10..55 %
  corporateTax: number; // 8..45 %
  vatTax: number; // 5..30 %
  energyExcise: number; // 0..45 %
  tariffs: number; // 0..40 %
  wealthTax: number; // 0..15 %
}

export interface BudgetPolicy {
  healthcare: number; // % GDP 1..14
  education: number; // % GDP 1..10
  infrastructure: number; // % GDP 0.5..10
  defense: number; // % GDP 0.5..12
  welfare: number; // % GDP 2..20
  researchGreen: number; // % GDP 0.5..8
  security: number; // % GDP 0.5..6
}

export interface SocialGroupState {
  id: SocialGroupId;
  name: string;
  sharePct: number; // sum ~ 100
  approval: number; // 0..100
  disposableIncomeIdx: number; // 100 baseline
  strikeRisk: number; // 0..100
  priorityLabel: string;
}

export interface PoliticalParty {
  id: string;
  name: string;
  shortName: string;
  color: string;
  seats: number;
  econAxis: number; // -1 (left/state) to +1 (right/market)
  socialAxis: number; // -1 (progressive) to +1 (conservative)
  greenAxis: number; // -1 (fossil/pragmatic) to +1 (green)
  inCoalition: boolean;
  isPlayerParty: boolean;
  supportPct: number;
}

export interface CausalInsight {
  id: string;
  category: 'energy' | 'economy' | 'politics' | 'diplomacy' | 'social';
  headline: string;
  detail: string;
  impact: 'positive' | 'negative' | 'neutral';
}

export interface HistoryPoint {
  day: number;
  label: string;
  gdpB: number;
  gdpGrowthPct: number;
  approvalPct: number;
  energyRatioPct: number;
  inflationPct: number;
  debtToGdpPct: number;
  monthlyBalanceB: number;
  unemploymentPct: number;
}

export interface ActiveStrike {
  groupId: SocialGroupId;
  sector: string;
  daysLeft: number;
  intensity: number; // 0..1
}

export interface Nation {
  isoNum: string; // 3-digit ISO-3166 numeric matching world-atlas
  iso2: string;
  name: string;
  capital: string;
  continent: string;
  lat: number;
  lon: number;
  color: string;
  flag: string;
  isMajor: boolean;

  // Macro
  populationM: number;
  gdpB: number; // Billions USD
  baseGdpB: number;
  gdpGrowthPct: number; // Annualized %
  debtToGdpPct: number;
  treasuryB: number;
  monthlyRevenueB: number;
  monthlyExpenseB: number;
  monthlyInterestB: number;
  monthlyBalanceB: number;
  spreadBps: number; // Bond spread over benchmark (e.g., 125 bps)
  inflationPct: number;
  unemploymentPct: number;

  // Energy & Environment
  energyDemandGW: number;
  baseEnergyDemandGW?: number;
  energySupplyGW: number;
  energyReserveRatio: number; // supply / demand
  electricityPriceIdx: number; // 100 baseline
  co2EmissionsMt: number;
  cropYield?: number; // 1 = raccolto normale
  droughtSeverity?: number; // 0..1
  powerPlants: PowerPlant[];

  // Real Economy & Supply Chains
  resourceEndowment: Record<ResourceId, number>; // Base capability multiplier
  resources: Record<ResourceId, ResourceBalance>;
  tradeBalanceMonthlyB: number;

  // Fiscal Policy
  taxes: TaxPolicy;
  budget: BudgetPolicy;

  // Domestic Politics
  governmentType: string;
  leaderTitle: string;
  approvalPct: number;
  stabilityPct: number;
  unrestPct: number;
  politicalCapital: number; // 0..100
  healthcareQuality: number; // 0..100
  educationQuality: number; // 0..100
  infrastructureQuality: number; // 0..100
  socialGroups: SocialGroupState[];
  parties: PoliticalParty[];
  politicians?: Politician[]; // Full roster of national politicians (ministers, party leaders, technocrats)
  lastCabinetActionDay?: Record<string, number>; // Cooldown tracker for executive directives
  totalSeats: number;
  activeLawIds: string[];
  activeStrikes: ActiveStrike[];
  nextElectionDay: number;
  electionCycleDays: number;

  // Diplomacy & Military
  alliances: AllianceId[];
  tradePartners: string[]; // isoNum[]
  energyPartners: string[]; // isoNum[]
  sanctionsAgainst: string[]; // isoNum[]
  sanctionedBy: string[]; // isoNum[]
  sanctionInstruments?: Record<string, SanctionInstrument[]>;
  sanctionTrade?: number;
  sanctionFinance?: number;
  sanctionEnergy?: number;
  bloc?: BlocId;
  researchProgress?: Partial<Record<ResearchNodeId, number>>;
  researchCompleted?: ResearchNodeId[];
  gridShock?: boolean;
  intelGridSabotageDays?: number;
  intelCyberSabotageDays?: number;
  atWarWith: string[]; // isoNum[]
  militaryStrength: number; // 0..100
  warExhaustion: number; // 0..100
  forces?: NationForces;
  controllerIso?: string; // absent or self = independent
  occupation?: 'occupied' | 'annexed';
  relations: Record<string, number>; // isoNum -> -100..100

  // Telemetry & Explanations
  history: HistoryPoint[];
  causalLog: CausalInsight[];
}

export interface LawDefinition {
  id: string;
  title: string;
  category: 'economy' | 'energy' | 'social' | 'institutions' | 'diplomacy';
  description: string;
  effectsSummary: string[];
  politicalCost: number;
  econAxis: number; // -1..1
  socialAxis: number; // -1..1
  greenAxis: number; // -1..1
  groupApprovalDelta: Partial<Record<SocialGroupId, number>>;
  immediateTreasuryB?: number;
  gdpGrowthMod?: number;
  inflationMod?: number;
  unemploymentMod?: number;
  stabilityMod?: number;
  energyDemandMod?: number; // multiplier delta e.g. -0.08
  co2Mod?: number;
  healthcareMod?: number;
  researchMod?: number;
  euUnityBoost?: number;
  unlocksNuclear?: boolean;
  requiresAlliance?: AllianceId;
  exclusiveWith?: string[];
}

export interface KpiFactor {
  label: string;
  delta: number;
  formatted: string;
  tone: 'positive' | 'negative' | 'neutral';
}

export interface KpiBreakdown {
  title: string;
  summaryValue: string;
  subtitle?: string;
  factors: KpiFactor[];
}

export interface NationKpiBreakdowns {
  gdp: KpiBreakdown;
  treasury: KpiBreakdown;
  debtSpread: KpiBreakdown;
  energy: KpiBreakdown;
  approval: KpiBreakdown;
}

export interface VoteFactorBreakdown {
  label: string;
  delta: number;
}

export interface VoteForecast {
  lawId: string;
  yesSeats: number;
  noSeats: number;
  abstainSeats: number;
  willPass: boolean;
  partyVotes: Array<{
    partyId: string;
    partyName: string;
    shortName: string;
    color: string;
    seats: number;
    stance: 'yes' | 'no' | 'abstain';
    score: number;
    factors: VoteFactorBreakdown[];
    primaryReason: string;
  }>;
}

export interface CrisisChoice {
  id: string;
  label: string;
  description: string;
  effectsPreview: string;
  treasuryDeltaB?: number;
  politicalCapitalDelta?: number;
  approvalDelta?: number;
  stabilityDelta?: number;
  inflationDelta?: number;
  unrestDelta?: number;
  energyBoostGW?: number;
  solarStormDays?: number;
  groupDeltas?: Partial<Record<SocialGroupId, number>>;
  playerPartySupportDelta?: number;
  campaignMomentumDelta?: number;
  campaignFundsDeltaM?: number;
  credibilityDelta?: number;
  globalRelationsDelta?: number;
  debtToGdpDelta?: number;
  gdpGrowthDelta?: number;
}

export interface CrisisEvent {
  id: string;
  templateId?: string;
  role?: 'government' | 'opposition' | 'both';
  title: string;
  category: 'energy' | 'economy' | 'social' | 'diplomacy' | 'crisis' | 'politics';
  description: string;
  triggeredDay: number;
  choices: CrisisChoice[];
}

export type MandateObjectiveStatus = 'active' | 'completed' | 'failed';

export type MandateObjectiveCategory =
  | 'energy'
  | 'economy'
  | 'politics'
  | 'diplomacy'
  | 'opposition';

export type MandateObjectiveMetricId =
  | 'energy_security'
  | 'key_reform'
  | 'fiscal_sustainability'
  | 'consensus_stability'
  | 'opp_win_election'
  | 'opp_poll_surge'
  | 'opp_weaken_incumbent';

export interface MandateObjective {
  id: string;
  metricId: MandateObjectiveMetricId;
  category: MandateObjectiveCategory;
  title: string;
  description: string;
  targetLabel: string;
  currentValue: number;
  targetValue: number;
  progressPct: number;
  status: MandateObjectiveStatus;
  deadlineDay: number;
  completedDay?: number;
  recommendedTab: 'overview' | 'government' | 'economy' | 'energy' | 'politics' | 'diplomacy';
}

export interface MandateBaseline {
  startDay: number;
  role: PlayerRole;
  debtToGdpPct: number;
  energyReserveRatio: number;
  plantCount: number;
  activeLawsCount: number;
  playerPartySupportPct: number;
}

export type InstitutionalOutcomeType =
  | 'mandate_victory'
  | 'sovereign_default'
  | 'no_confidence_fall'
  | 'regime_collapse';

export interface InstitutionalOutcome {
  type: InstitutionalOutcomeType;
  severity: 'victory' | 'defeat';
  day: number;
  dateStr: string;
  title: string;
  subtitle: string;
  summary: string;
  metricsSnapshot: {
    gdpB: number;
    debtToGdpPct: number;
    spreadBps: number;
    approvalPct: number;
    stabilityPct: number;
    energyRatioPct: number;
    objectivesCompleted: number;
  };
  acknowledged?: boolean;
}

export interface NewsItem {
  id: string;
  day: number;
  dateStr: string;
  category: 'economy' | 'energy' | 'politics' | 'diplomacy' | 'war' | 'crisis' | 'intelligence';
  severity: 'info' | 'warning' | 'critical';
  title: string;
  body: string;
  nationIso?: string;
}

export interface GlobalMarket {
  prices: Record<ResourceId, number>; // 100 = 2026 baseline
  supplyDemandRatio: Record<ResourceId, number>;
  oilShockLevel: number;
}

export interface NationForces {
  land: number; // 0..100
  air: number;
  sea: number;
}

export interface ForceCommit {
  land: number; // 0..100, share of that branch sent to this front
  air: number;
  sea: number;
}

export type WarPhase = 'fighting' | 'capitulated';

export type TreatyTerm = 'status_quo' | 'reparations' | 'occupation' | 'annexation';

export type CampaignDirective = 'hold' | 'limited' | 'offensive';

export type ReinforcementPriority = 'auto' | 'high' | 'medium' | 'low';

export interface WarRecord {
  id: string;
  attackerIso: string;
  defenderIso: string;
  startDay: number;
  intensity: number; // 0..100
  attackerProgress: number; // -100..100
  attackerCommit?: ForceCommit;
  defenderCommit?: ForceCommit;
  attackerDirective?: CampaignDirective;
  defenderDirective?: CampaignDirective;
  attackerPriority?: ReinforcementPriority;
  defenderPriority?: ReinforcementPriority;
  phase?: WarPhase;
  winnerIso?: string;
  loserIso?: string;
}

export interface ClimateState {
  co2Ppm: number;
  warmingC: number; // °C dall'inizio partita
  referenceEmissionMt?: number;
}

export type IntelligenceSpecialty = 'humint' | 'sigint' | 'sabotage' | 'counterintel';
export type IntelBudgetLevel = 'minimal' | 'standard' | 'expanded' | 'wartime';
export type CounterIntelPosture = 'passive' | 'vigilant' | 'lockdown';
export type DossierTier = 'none' | 'basic' | 'detailed' | 'compromat';

export type CovertOpType =
  | 'infiltrate_network'
  | 'extract_dossier'
  | 'grid_sabotage'
  | 'industrial_cyber_sabotage'
  | 'disinformation_unrest'
  | 'military_sabotage'
  | 'leak_compromat';

export interface IntelligenceAgent {
  id: string;
  codename: string;          // Fictional codename (e.g. "VESPRO-01")
  firstName: string;         // Fictional name generated from cultural pool
  lastName: string;
  specialty: IntelligenceSpecialty;
  skill: number;             // 40..98
  stealth: number;           // 40..98
  status: 'ready' | 'deployed' | 'compromised' | 'arrested';
  assignedTargetIso?: string;
  operationsCompleted: number;
  recruitedDay: number;
}

export interface AgentNetwork {
  targetIso: string;
  strength: number;          // 0..100 (operative footprint)
  cover: number;             // 0..100 (100 = deep cover, 0 = blown)
  infiltration: number;      // 0..100 (penetration of target institutions)
  compromised: boolean;
  establishedDay: number;
  lastActiveDay: number;
  assignedAgentId?: string;
}

export interface SecretDossier {
  targetIso: string;
  intelLevel: number;        // 0..100
  tier: DossierTier;         // <25 none, 25..49 basic, 50..79 detailed, >=80 compromat
  lastUpdatedDay: number;
  targetLeaderId?: string;
  findings: string[];        // Capped Italian intel bullets (max 6)
  vulnerabilities: string[]; // Detected structural weaknesses (energy, debt, scandal, unrest)
  lastLeakedDay?: number;
}

export interface CovertOperation {
  id: string;
  type: CovertOpType;
  attackerIso: string;
  targetIso: string;
  startDay: number;
  durationDays: number;
  daysLeft: number;
  status: 'running' | 'completed' | 'detected' | 'aborted';
  assignedAgentId?: string;
  rollOverride?: number;
  detectionRollOverride?: number;
}

export interface IntelligenceAgencyState {
  nationIso: string;
  agencyId: string;
  acronym: string;
  fullName: string;
  headquarters: string;
  specialty: IntelligenceSpecialty;
  budgetLevel: IntelBudgetLevel;
  intelPoints: number;       // 0..100 operational currency
  counterIntelPosture: CounterIntelPosture;
  lastSweepDay: number;
  agents: IntelligenceAgent[];
  networks: Record<string, AgentNetwork>;    // keyed by targetIso
  dossiers: Record<string, SecretDossier>;   // keyed by targetIso
  activeOperations: CovertOperation[];
  opCooldowns: Partial<Record<string, number>>; // `${opType}:${targetIso}` -> readyDay
}

export interface IntelligenceIncident {
  id: string;
  day: number;
  dateStr: string;
  actorIso?: string;         // Hidden/undefined in player-facing log if unattributed
  targetIso: string;
  opType: CovertOpType | 'counterintel_sweep';
  outcome: 'success' | 'detected' | 'neutralized' | 'failed';
  attributed: boolean;
  headline: string;
  detail: string;
}

export interface IntelligenceWorldState {
  agencies: Record<string, IntelligenceAgencyState>; // Strictly ONLY isMajor nations!
  incidents: IntelligenceIncident[];                 // Capped at 60 latest entries
}

export type TreatyType =
  | 'preferential_trade'
  | 'energy_corridor'
  | 'defense_pact'
  | 'tech_exchange'
  | 'intel_sharing'
  | 'non_aggression';

export interface DiplomaticTreaty {
  id: string;
  type: TreatyType;
  title: string;
  signatoryA: string; // isoNum
  signatoryB: string; // isoNum
  signedDay: number;
  expiresDay: number;
  active: boolean;
  level: 1 | 2 | 3; // intensity/level (1 = base, 2 = rafforzato, 3 = strategico)
  monthlyBonusSummary: string;
  terminationReason?: string;
}

export type SummitTrack =
  | 'heads_of_government'
  | 'foreign'
  | 'economy'
  | 'energy'
  | 'defense'
  | 'intelligence';

export type ExchangeOutcome = 'breakthrough' | 'positive' | 'stalled';

export interface OfficialExchangeRecord {
  id: string;
  day: number;
  dateStr: string;
  hostIso: string;
  guestIso: string;
  track: SummitTrack;
  hostOfficialId: string;
  guestOfficialId: string;
  hostOfficialName: string;
  guestOfficialName: string;
  outcome: ExchangeOutcome;
  headline: string;
  effectsSummary: string;
}

export type DiplomaticProposalKind = 'treaty' | 'summit' | 'aid_exchange';

export interface DiplomaticProposal {
  id: string;
  fromIso: string;
  toIso: string;
  createdDay: number;
  expiresDay: number;
  kind: DiplomaticProposalKind;
  treatyType?: TreatyType;
  summitTrack?: SummitTrack;
  title: string;
  message: string;
  effectsPreview: string;
  proposerOfficialName: string;
  proposerOfficialRole?: string;
  aidAmountB?: number;
}

export interface DiplomacyAdvancedState {
  treaties: DiplomaticTreaty[];
  exchanges: OfficialExchangeRecord[];
  proposals: DiplomaticProposal[];
  summitCooldowns: Record<string, number>; // `${track}:${targetIso}` -> readyDay
}

export interface WorldState {
  version: string;
  day: number; // 0 = 1 Gennaio 2026
  paused: boolean;
  speed: 1 | 2 | 4 | 8;
  playerNationIso: string;
  playerRole: PlayerRole;
  euFederationProgress: number; // 0..100
  euFederated: boolean;
  nations: Record<string, Nation>;
  climate: ClimateState;
  solarStormDays?: number;
  market: GlobalMarket;
  news: NewsItem[];
  pendingEvent: CrisisEvent | null;
  pendingElectionResult?: ElectionResultReport | null;
  career?: PlayerCareerState;
  campaign?: ElectionCampaignState;
  activeWars: WarRecord[];
  intelligence?: IntelligenceWorldState;
  diplomacy?: DiplomacyAdvancedState;
  lastEventDay: number;
  recentEventIds?: string[];
  mandateObjectives?: MandateObjective[];
  mandateBaseline?: MandateBaseline;
  institutionalCrisisStreak?: number;
  gameOutcome?: InstitutionalOutcome | null;
}

export interface SaveMeta {
  slot: string;
  savedAt: string;
  meta: {
    nationName?: string;
    nationFlag?: string;
    dateStr?: string;
    gdpB?: number;
    role?: PlayerRole;
  };
}
