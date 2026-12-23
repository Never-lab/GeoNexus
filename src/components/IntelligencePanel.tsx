import React, { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  CheckCircle2,
  Clock,
  Eye,
  FileSearch,
  Lock,
  Network,
  Radio,
  Search,
  Shield,
  ShieldAlert,
  Sparkles,
  UserPlus,
  Users,
} from 'lucide-react';
import {
  BUDGET_ORDER,
  COUNTER_INTEL_POSTURE_CONFIGS,
  COVERT_OPERATIONS,
  COVERT_OP_ORDER,
  DOSSIER_TIER_LABELS_IT,
  INTEL_BUDGET_CONFIGS,
  POSTURE_ORDER,
  SPECIALTY_LABELS_IT,
  computeCounterIntelDefense,
  computeCovertOpPreview,
  ensureWorldIntelligence,
  getAgencyDirector,
  getIntelWarningStatus,
} from '../engine/intelligence';
import { MAJOR_INTELLIGENCE_AGENCIES } from '../data/intelligenceAgencies';
import { TRAIT_META } from '../data/politicians';
import { formatBillions } from '../engine/constants';
import {
  AgentNetwork,
  CounterIntelPosture,
  CovertOpType,
  DossierTier,
  IntelBudgetLevel,
  IntelligenceAgent,
  IntelligenceIncident,
  Nation,
  SecretDossier,
  WorldState,
} from '../engine/types';
import { defaultForces } from '../engine/war';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

export type IntelSubTab = 'agency' | 'networks' | 'dossiers';

export interface IntelligencePanelProps {
  world: WorldState;
  nation: Nation;
  initialSubTab?: IntelSubTab;
  initialTargetIso?: string | null;
  onSetBudgetLevel: (level: IntelBudgetLevel) => void;
  onSetCounterIntelPosture: (posture: CounterIntelPosture) => void;
  onRunCounterIntelSweep: () => void;
  onRecruitAgent: () => void;
  onAssignAgent: (targetIso: string, agentId: string) => void;
  onExfiltrateNetwork: (targetIso: string) => void;
  onExploitDossier: (targetIso: string) => void;
  onLaunchCovertOp: (targetIso: string, opType: CovertOpType) => void;
  onInspectNation?: (isoNum: string) => void;
}

const AGENT_STATUS_META: Record<
  IntelligenceAgent['status'],
  { label: string; bg: string; border: string; color: string }
> = {
  ready: {
    label: 'Pronto',
    bg: 'rgba(110, 168, 125, 0.16)',
    border: 'rgba(110, 168, 125, 0.4)',
    color: '#a6cfb0',
  },
  deployed: {
    label: 'Schierato',
    bg: 'rgba(125, 156, 181, 0.16)',
    border: 'rgba(125, 156, 181, 0.42)',
    color: '#b0c6d8',
  },
  compromised: {
    label: 'Compromesso',
    bg: 'rgba(201, 157, 80, 0.16)',
    border: 'rgba(201, 157, 80, 0.44)',
    color: '#dec084',
  },
  arrested: {
    label: 'Arrestato',
    bg: 'rgba(194, 93, 93, 0.18)',
    border: 'rgba(194, 93, 93, 0.45)',
    color: '#dfa0a0',
  },
};

const DOSSIER_TIER_STYLE: Record<
  DossierTier,
  { bg: string; border: string; color: string }
> = {
  none: {
    bg: 'rgba(112, 123, 135, 0.16)',
    border: 'rgba(112, 123, 135, 0.35)',
    color: '#9ea8b3',
  },
  basic: {
    bg: 'rgba(125, 156, 181, 0.16)',
    border: 'rgba(125, 156, 181, 0.4)',
    color: '#b0c6d8',
  },
  detailed: {
    bg: 'rgba(200, 174, 116, 0.18)',
    border: 'rgba(200, 174, 116, 0.46)',
    color: '#dfd0a6',
  },
  compromat: {
    bg: 'rgba(194, 93, 93, 0.2)',
    border: 'rgba(194, 93, 93, 0.5)',
    color: '#f0b8b8',
  },
};

const OP_CATEGORY_LABEL: Record<'network' | 'dossier' | 'sabotage' | 'influence', string> = {
  network: 'Rete',
  dossier: 'Dossier',
  sabotage: 'Sabotaggio',
  influence: 'Influenza',
};

const INCIDENT_OUTCOME_META: Record<
  IntelligenceIncident['outcome'],
  { label: string; color: string; bg: string; border: string }
> = {
  success: {
    label: 'Riuscita',
    color: '#a6cfb0',
    bg: 'rgba(110, 168, 125, 0.15)',
    border: 'rgba(110, 168, 125, 0.38)',
  },
  detected: {
    label: 'Rilevata',
    color: '#dec084',
    bg: 'rgba(201, 157, 80, 0.16)',
    border: 'rgba(201, 157, 80, 0.42)',
  },
  neutralized: {
    label: 'Neutralizzata',
    color: '#f0b8b8',
    bg: 'rgba(194, 93, 93, 0.18)',
    border: 'rgba(194, 93, 93, 0.45)',
  },
  failed: {
    label: 'Fallita',
    color: '#9ea8b3',
    bg: 'rgba(112, 123, 135, 0.15)',
    border: 'rgba(112, 123, 135, 0.35)',
  },
};

function meterColor(value: number): string {
  if (value >= 70) return '#6ea87d';
  if (value >= 40) return '#c8ae74';
  if (value >= 25) return '#c99d50';
  return '#c25d5d';
}

const IntelligencePanelInner: React.FC<IntelligencePanelProps> = ({
  world,
  nation,
  initialSubTab,
  initialTargetIso,
  onSetBudgetLevel,
  onSetCounterIntelPosture,
  onRunCounterIntelSweep,
  onRecruitAgent,
  onAssignAgent,
  onExfiltrateNetwork,
  onExploitDossier,
  onLaunchCovertOp,
  onInspectNation,
}) => {
  // Hydrate safely in memory for display/preview if world.intelligence isn't present yet
  const effectiveWorld = useMemo(
    () => (world.intelligence ? world : ensureWorldIntelligence(world)),
    [world]
  );

  const agency = nation.isMajor
    ? effectiveWorld.intelligence?.agencies[nation.isoNum]
    : undefined;
  const agencyBlueprint = nation.isMajor
    ? MAJOR_INTELLIGENCE_AGENCIES[nation.isoNum]
    : undefined;
  const director = useMemo(() => getAgencyDirector(nation), [nation]);
  const defenseRating = useMemo(
    () => computeCounterIntelDefense(effectiveWorld, nation.isoNum),
    [effectiveWorld, nation.isoNum]
  );
  const warningStatus = useMemo(
    () => getIntelWarningStatus(effectiveWorld, nation.isoNum),
    [effectiveWorld, nation.isoNum]
  );

  const isGov = world.playerRole === 'government';
  const isAnnexed = nation.occupation === 'annexed';
  const canCommand = isGov && !isAnnexed;

  const [subTab, setSubTab] = useState<IntelSubTab>(initialSubTab ?? 'agency');
  const [targetSearch, setTargetSearch] = useState('');
  const [targetFilter, setTargetFilter] = useState<'all' | 'networks' | 'major' | 'hostile'>('all');

  const atWarSet = useMemo(() => new Set(nation.atWarWith), [nation.atWarWith]);
  const sanctionsSet = useMemo(() => new Set(nation.sanctionsAgainst), [nation.sanctionsAgainst]);

  const foreignTargets = useMemo(() => {
    return Object.values(effectiveWorld.nations)
      .filter(
        (n) =>
          n.isoNum !== nation.isoNum &&
          (n.occupation !== 'annexed' || Boolean(agency?.networks[n.isoNum]))
      )
      .sort((a, b) => {
        const aWar = atWarSet.has(a.isoNum) ? 1 : 0;
        const bWar = atWarSet.has(b.isoNum) ? 1 : 0;
        if (aWar !== bWar) return bWar - aWar;
        const aNet = agency?.networks[a.isoNum] ? 1 : 0;
        const bNet = agency?.networks[b.isoNum] ? 1 : 0;
        if (aNet !== bNet) return bNet - aNet;
        if (a.isMajor !== b.isMajor) return a.isMajor ? -1 : 1;
        return b.gdpB - a.gdpB;
      });
  }, [effectiveWorld.nations, nation.isoNum, atWarSet, agency?.networks]);

  const defaultTargetIso = useMemo(() => {
    if (
      initialTargetIso &&
      initialTargetIso !== nation.isoNum &&
      effectiveWorld.nations[initialTargetIso]?.occupation !== 'annexed'
    ) {
      return initialTargetIso;
    }
    return foreignTargets[0]?.isoNum ?? '';
  }, [initialTargetIso, nation.isoNum, effectiveWorld.nations, foreignTargets]);

  const [selectedTargetIso, setSelectedTargetIso] = useState<string>(defaultTargetIso);

  useEffect(() => {
    if (initialSubTab) setSubTab(initialSubTab);
  }, [initialSubTab]);

  useEffect(() => {
    if (
      initialTargetIso &&
      initialTargetIso !== nation.isoNum &&
      effectiveWorld.nations[initialTargetIso]?.occupation !== 'annexed'
    ) {
      setSelectedTargetIso(initialTargetIso);
      setSubTab('networks');
    }
  }, [initialTargetIso, nation.isoNum, effectiveWorld.nations]);

  useEffect(() => {
    const targetNation = selectedTargetIso
      ? effectiveWorld.nations[selectedTargetIso]
      : undefined;
    const hasActiveNetwork = Boolean(
      selectedTargetIso && agency?.networks[selectedTargetIso]
    );
    if (
      !selectedTargetIso ||
      selectedTargetIso === nation.isoNum ||
      !targetNation ||
      (targetNation.occupation === 'annexed' && !hasActiveNetwork)
    ) {
      setSelectedTargetIso(foreignTargets[0]?.isoNum ?? '');
    }
  }, [
    selectedTargetIso,
    nation.isoNum,
    effectiveWorld.nations,
    agency?.networks,
    foreignTargets,
  ]);

  const filteredTargets = useMemo(() => {
    const q = targetSearch.trim().toLowerCase();
    return foreignTargets.filter((t) => {
      if (q && !t.name.toLowerCase().includes(q) && !t.capital.toLowerCase().includes(q)) {
        return false;
      }
      if (targetFilter === 'networks') return Boolean(agency?.networks[t.isoNum]);
      if (targetFilter === 'major') return t.isMajor;
      if (targetFilter === 'hostile') {
        const rel = nation.relations[t.isoNum] ?? 0;
        return atWarSet.has(t.isoNum) || sanctionsSet.has(t.isoNum) || rel < -15;
      }
      return true;
    });
  }, [foreignTargets, targetSearch, targetFilter, agency?.networks, nation.relations, atWarSet, sanctionsSet]);

  const selectedTarget = selectedTargetIso
    ? effectiveWorld.nations[selectedTargetIso]
    : undefined;
  const selectedNetwork: AgentNetwork | undefined = selectedTargetIso
    ? agency?.networks[selectedTargetIso]
    : undefined;
  const selectedDossier: SecretDossier | undefined = selectedTargetIso
    ? agency?.dossiers[selectedTargetIso]
    : undefined;

  const agentById = useMemo(() => {
    const map = new Map<string, IntelligenceAgent>();
    const list = agency?.agents ?? [];
    for (let i = 0; i < list.length; i++) {
      map.set(list[i].id, list[i]);
    }
    return map;
  }, [agency?.agents]);

  const readyAgents = useMemo(
    () => (agency?.agents ?? []).filter((a) => a.status === 'ready'),
    [agency?.agents]
  );
  const activeAgentsCount = useMemo(
    () => (agency?.agents ?? []).filter((a) => a.status !== 'arrested').length,
    [agency?.agents]
  );
  const runningOperations = useMemo(
    () => (agency?.activeOperations ?? []).filter((op) => op.status === 'running'),
    [agency?.activeOperations]
  );

  const selectedTargetDefense = useMemo(
    () =>
      selectedTarget
        ? Math.round(computeCounterIntelDefense(effectiveWorld, selectedTarget.isoNum))
        : 0,
    [effectiveWorld, selectedTarget]
  );

  const covertOpPreviews = useMemo(() => {
    if (subTab !== 'networks' || !selectedTarget || !nation.isMajor || !agency) {
      return null;
    }
    return COVERT_OP_ORDER.map((opType) => ({
      opType,
      bp: COVERT_OPERATIONS[opType],
      preview: computeCovertOpPreview(
        effectiveWorld,
        nation.isoNum,
        selectedTarget.isoNum,
        opType
      ),
    }));
  }, [subTab, selectedTarget, nation.isMajor, agency, effectiveWorld, nation.isoNum]);

  const sortedDossiers = useMemo(() => {
    if (!agency) return [];
    return Object.values(agency.dossiers)
      .filter((d) => Boolean(effectiveWorld.nations[d.targetIso]))
      .sort((a, b) => b.intelLevel - a.intelLevel);
  }, [agency, effectiveWorld.nations]);

  const dossierRows = useMemo(() => {
    if (subTab !== 'dossiers' || !agency) return [];
    return sortedDossiers
      .map((dossier) => {
        const t = effectiveWorld.nations[dossier.targetIso];
        if (!t) return null;
        let weakestMin: NonNullable<Nation['politicians']>[number] | undefined;
        const pols = t.politicians ?? [];
        for (let i = 0; i < pols.length; i++) {
          const p = pols[i];
          if (p.ministryId !== null && p.ministryId !== 'head_of_government') {
            if (!weakestMin || p.integrity < weakestMin.integrity) {
              weakestMin = p;
            }
          }
        }
        const tForces = t.forces ?? defaultForces(t);
        const leakCooldownLeft =
          dossier.lastLeakedDay !== undefined
            ? Math.max(0, 90 - (world.day - dossier.lastLeakedDay))
            : 0;
        const canExploit =
          canCommand &&
          t.occupation !== 'annexed' &&
          dossier.intelLevel >= 60 &&
          agency.intelPoints >= 10 &&
          leakCooldownLeft === 0;
        return { dossier, t, tForces, weakestMin, leakCooldownLeft, canExploit };
      })
      .filter((row): row is NonNullable<typeof row> => row !== null);
  }, [subTab, agency, sortedDossiers, effectiveWorld.nations, world.day, canCommand]);

  const recentIncidents = useMemo(() => {
    const all = effectiveWorld.intelligence?.incidents ?? [];
    return all.slice(0, 35);
  }, [effectiveWorld.intelligence?.incidents]);

  const sweepCooldownLeft = agency
    ? Math.max(0, 30 - (world.day - agency.lastSweepDay))
    : 0;
  const activeBudgetCfg = agency ? INTEL_BUDGET_CONFIGS[agency.budgetLevel] : null;
  const gridSabotageDays = nation.intelGridSabotageDays ?? 0;
  const cyberSabotageDays = nation.intelCyberSabotageDays ?? 0;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* Sub-tab Segmented Control */}
      <div className="segmented-control">
        <button
          type="button"
          className={`segment-btn ${subTab === 'agency' ? 'active' : ''}`}
          onClick={() => setSubTab('agency')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <Shield size={13} />
          <span>Agenzia & Difesa</span>
        </button>

        <button
          type="button"
          className={`segment-btn ${subTab === 'networks' ? 'active' : ''}`}
          onClick={() => setSubTab('networks')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <Network size={13} />
          <span>Reti & Operazioni</span>
          {runningOperations.length > 0 && (
            <span
              className="num"
              style={{
                fontSize: 9.5,
                fontWeight: 800,
                padding: '1px 5px',
                borderRadius: 4,
                background: 'rgba(200, 174, 116, 0.25)',
                color: '#f0e6cc',
              }}
            >
              {runningOperations.length}
            </span>
          )}
        </button>

        <button
          type="button"
          className={`segment-btn ${subTab === 'dossiers' ? 'active' : ''}`}
          onClick={() => setSubTab('dossiers')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <FileSearch size={13} />
          <span>Dossier & Registro</span>
          {warningStatus.readyCompromatCount > 0 && (
            <span
              className="num"
              style={{
                fontSize: 9.5,
                fontWeight: 800,
                padding: '1px 5px',
                borderRadius: 4,
                background: 'rgba(194, 93, 93, 0.35)',
                color: '#f0b8b8',
              }}
            >
              {warningStatus.readyCompromatCount}!
            </span>
          )}
        </button>
      </div>

      {/* Opposition Mode Advisory */}
      {!isGov && (
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 8,
            padding: '8px 11px',
            borderRadius: 6,
            background: 'rgba(201, 157, 80, 0.12)',
            border: '1px solid rgba(201, 157, 80, 0.38)',
            color: '#dec084',
            fontSize: 11.5,
            lineHeight: 1.4,
          }}
        >
          <AlertTriangle size={14} color="#c99d50" style={{ flexShrink: 0 }} />
          <span>
            <strong>Sei all’opposizione:</strong> puoi consultare i rapporti e il registro
            degli incidenti, ma solo il Governo in carica dirige l’apparato di intelligence e
            le operazioni coperte.
          </span>
        </div>
      )}

      {/* Active Sabotage Alert Banner */}
      {(gridSabotageDays > 0 || cyberSabotageDays > 0) && (
        <div
          style={{
            background: 'rgba(194, 93, 93, 0.15)',
            border: '1px solid rgba(194, 93, 93, 0.45)',
            borderRadius: 8,
            padding: '9px 12px',
            display: 'flex',
            flexDirection: 'column',
            gap: 4,
          }}
        >
          <div
            style={{
              display: 'flex',
              alignItems: 'center',
              gap: 6,
              fontSize: 12,
              fontWeight: 700,
              color: '#f0b8b8',
            }}
          >
            <ShieldAlert size={14} /> Sabotaggi Ostili Attivi sul Territorio Nazionale
          </div>
          {gridSabotageDays > 0 && (
            <div style={{ fontSize: 11.5, color: '#e6c8c8' }}>
              • Rete elettrica compromessa: fornitura ridotta (-16% GW) e costi energetici
              elevati per altri <strong className="num">{gridSabotageDays}</strong> giorni.
            </div>
          )}
          {cyberSabotageDays > 0 && (
            <div style={{ fontSize: 11.5, color: '#e6c8c8' }}>
              • Intrusione cyber industriale: rallentamento manifatturiero/tech e ricerca
              dimezzata per altri <strong className="num">{cyberSabotageDays}</strong> giorni.
            </div>
          )}
        </div>
      )}

      {/* ====================================================================
          SUB-TAB 1: AGENZIA & DIFESA
         ==================================================================== */}
      {subTab === 'agency' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {!nation.isMajor || !agency ? (
            <>
              <div className="intel-card">
                <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 6 }}>
                  <Lock size={15} color="#c8ae74" />
                  <div style={{ fontSize: 14, fontWeight: 700, color: '#ece7da' }}>
                    Servizi di Intelligence Esclusivi delle Grandi Potenze
                  </div>
                </div>
                <div style={{ fontSize: 12, color: '#9ea8b3', lineHeight: 1.5 }}>
                  {nation.name} non rientra tra le 51 <strong>Grandi Potenze</strong> dotate di
                  un’agenzia autonoma per operazioni clandestine all’estero. La sicurezza
                  nazionale è affidata esclusivamente alla{' '}
                  <strong>Difesa Passiva Interna</strong> e alle forze di polizia e sicurezza.
                </div>
              </div>

              <div className="intel-card">
                <div
                  style={{
                    fontSize: 11,
                    fontWeight: 700,
                    textTransform: 'uppercase',
                    letterSpacing: '0.06em',
                    color: '#c8ae74',
                    marginBottom: 8,
                  }}
                >
                  Difesa Passiva Interna
                </div>
                <div className="kpi-grid cols-3">
                  <div className="kpi-card">
                    <span className="kpi-label">Indice Difesa</span>
                    <span
                      className="kpi-value num"
                      style={{ color: meterColor(defenseRating) }}
                    >
                      {Math.round(defenseRating)}/100
                    </span>
                  </div>
                  <div className="kpi-card">
                    <span className="kpi-label">Budget Sicurezza</span>
                    <span className="kpi-value num">
                      {nation.budget.security.toFixed(1)}%
                    </span>
                  </div>
                  <div className="kpi-card">
                    <span className="kpi-label">Stabilità</span>
                    <span className="kpi-value num">
                      {Math.round(nation.stabilityPct)}%
                    </span>
                  </div>
                </div>
                <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 9, lineHeight: 1.45 }}>
                  Puoi rafforzare la resistenza alle infiltrazioni straniere aumentando il
                  capitolo <strong>Sicurezza</strong> nella scheda Economia e mantenendo alta
                  la stabilità istituzionale.
                </div>
              </div>
            </>
          ) : (
            <>
              {/* Agency Hero Card */}
              <div
                style={{
                  background:
                    'linear-gradient(135deg, rgba(200, 174, 116, 0.12), rgba(20, 25, 31, 0.96) 70%)',
                  border: '1px solid rgba(200, 174, 116, 0.4)',
                  borderRadius: 8,
                  padding: '12px 14px',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 9,
                }}
              >
                <div
                  style={{
                    display: 'flex',
                    justifyContent: 'space-between',
                    alignItems: 'flex-start',
                    gap: 10,
                  }}
                >
                  <div>
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 7,
                        flexWrap: 'wrap',
                      }}
                    >
                      <FlagBadge iso2={nation.iso2} size={20} />
                      <span
                        style={{
                          fontSize: 17,
                          fontWeight: 800,
                          color: '#ece7da',
                          letterSpacing: '0.02em',
                        }}
                      >
                        {agency.acronym}
                      </span>
                      <span className="badge badge-cyan">
                        {SPECIALTY_LABELS_IT[agency.specialty]}
                      </span>
                    </div>
                    <div style={{ fontSize: 12.5, fontWeight: 600, color: '#d8d2c3', marginTop: 3 }}>
                      {agency.fullName}
                    </div>
                    <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 2 }}>
                      Quartier Generale: <strong>{agency.headquarters}</strong>
                    </div>
                  </div>
                </div>

                {agencyBlueprint?.description && (
                  <div style={{ fontSize: 11.5, color: '#b8c1cb', lineHeight: 1.45 }}>
                    {agencyBlueprint.description}
                  </div>
                )}

                {/* Core Agency Reserves */}
                <div className="kpi-grid cols-3">
                  <div className="kpi-card" style={{ padding: '8px 9px' }}>
                    <span className="kpi-label" style={{ fontSize: 9.5, letterSpacing: '0.02em' }}>
                      Punti Intelligence
                    </span>
                    <span className="kpi-value num" style={{ color: '#c8ae74' }}>
                      {Math.floor(agency.intelPoints)}
                      <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>/100</span>
                    </span>
                    <div className="progress-track" style={{ marginTop: 3 }}>
                      <div
                        className="progress-fill"
                        style={{ width: `${Math.min(100, agency.intelPoints)}%` }}
                      />
                    </div>
                  </div>

                  <div className="kpi-card" style={{ padding: '8px 9px' }}>
                    <span className="kpi-label" style={{ fontSize: 9.5, letterSpacing: '0.02em' }}>
                      Controspionaggio
                    </span>
                    <span
                      className="kpi-value num"
                      style={{ color: meterColor(defenseRating) }}
                    >
                      {Math.round(defenseRating)}
                      <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>/100</span>
                    </span>
                    <div className="kpi-delta">
                      {COUNTER_INTEL_POSTURE_CONFIGS[agency.counterIntelPosture].label}
                    </div>
                  </div>

                  <div className="kpi-card" style={{ padding: '8px 9px' }}>
                    <span className="kpi-label" style={{ fontSize: 9.5, letterSpacing: '0.02em' }}>
                      Missioni Attive
                    </span>
                    <span className="kpi-value num" style={{ color: '#9bc0db' }}>
                      {runningOperations.length}
                      <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>
                        /{activeBudgetCfg?.maxConcurrentOps ?? 3}
                      </span>
                    </span>
                    <div className="kpi-delta">
                      {warningStatus.compromisedNetworks > 0
                        ? `${warningStatus.compromisedNetworks} reti esposte`
                        : 'Copertura regolare'}
                    </div>
                  </div>
                </div>
              </div>

              {/* Intelligence Minister Card */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 8 }}>
                  <span className="section-title">
                    <Eye size={13} color="#c8ae74" /> Direttore dei Servizi & Ministro
                    Competente
                  </span>
                </div>
                {director ? (
                  <div style={{ display: 'flex', gap: 11, alignItems: 'center' }}>
                    <PoliticianPortrait
                      politician={director}
                      iso2={nation.iso2}
                      size={60}
                      showFlagBadge
                      rounded={6}
                    />
                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div style={{ fontSize: 14, fontWeight: 700, color: '#ece7da' }}>
                        {director.firstName} {director.lastName}
                      </div>
                      <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 1 }}>
                        {director.roleTitle} · Competenza{' '}
                        <strong className="num" style={{ color: '#c8ae74' }}>
                          {director.competence}/100
                        </strong>{' '}
                        · Integrità{' '}
                        <strong className="num" style={{ color: '#e0dcd0' }}>
                          {director.integrity}/100
                        </strong>
                      </div>
                      {director.traits.length > 0 && (
                        <div
                          style={{
                            display: 'flex',
                            flexWrap: 'wrap',
                            gap: 5,
                            marginTop: 6,
                          }}
                        >
                          {director.traits.map((tid) => {
                            const meta = TRAIT_META[tid];
                            if (!meta) return null;
                            return (
                              <span
                                key={tid}
                                className={`badge ${
                                  meta.tone === 'positive'
                                    ? 'badge-emerald'
                                    : meta.tone === 'negative'
                                      ? 'badge-crimson'
                                      : 'badge-amber'
                                }`}
                                title={`${meta.description} (${meta.effectsSummary})`}
                              >
                                {meta.label}
                              </span>
                            );
                          })}
                        </div>
                      )}
                    </div>
                  </div>
                ) : (
                  <div style={{ fontSize: 12, color: '#dec084' }}>
                    Dicastero Intelligence attualmente vacante: nomina un responsabile nella
                    sezione <strong>Governo</strong> per massimizzare controspionaggio ed
                    efficacia operativa.
                  </div>
                )}
              </div>

              {/* Budget Level Selector */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 8 }}>
                  <span className="section-title">Bilancio Operativo dell’Agenzia</span>
                  {activeBudgetCfg && (
                    <span className="num" style={{ fontSize: 11, color: '#c8ae74', fontWeight: 700 }}>
                      -${activeBudgetCfg.monthlyCostB.toFixed(1)}B/mese · +
                      {activeBudgetCfg.monthlyIntelPoints} IP/mese
                    </span>
                  )}
                </div>
                <div
                  style={{
                    display: 'grid',
                    gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
                    gap: 6,
                  }}
                >
                  {BUDGET_ORDER.map((lvl) => {
                    const cfg = INTEL_BUDGET_CONFIGS[lvl];
                    const active = agency.budgetLevel === lvl;
                    return (
                      <button
                        key={lvl}
                        type="button"
                        disabled={!canCommand}
                        onClick={() => onSetBudgetLevel(lvl)}
                        title={cfg.description}
                        style={{
                          textAlign: 'left',
                          padding: '8px 10px',
                          borderRadius: 6,
                          background: active
                            ? 'rgba(200, 174, 116, 0.16)'
                            : 'rgba(14, 18, 23, 0.72)',
                          border: active
                            ? '1px solid rgba(200, 174, 116, 0.55)'
                            : '1px solid var(--border-subtle)',
                          cursor: canCommand ? 'pointer' : 'not-allowed',
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            justifyContent: 'space-between',
                            alignItems: 'center',
                            gap: 4,
                          }}
                        >
                          <span
                            style={{
                              fontSize: 12,
                              fontWeight: 700,
                              color: active ? '#f0e6cc' : '#e0dcd0',
                            }}
                          >
                            {cfg.label}
                          </span>
                          <span className="num" style={{ fontSize: 10.5, color: '#c8ae74' }}>
                            ${cfg.monthlyCostB.toFixed(1)}B
                          </span>
                        </div>
                        <div className="num" style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 3 }}>
                          +{cfg.monthlyIntelPoints} IP/m ·{' '}
                          {cfg.opBonusPct >= 0 ? `+${cfg.opBonusPct}%` : `${cfg.opBonusPct}%`} eff. ·
                          max {cfg.maxConcurrentOps} ops
                        </div>
                      </button>
                    );
                  })}
                </div>
              </div>

              {/* Counterintelligence Posture & Active Sweep */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 8 }}>
                  <span className="section-title">
                    <Radio size={13} color="#7d9cb5" /> Postura di Controspionaggio
                  </span>
                </div>
                <div
                  style={{
                    display: 'grid',
                    gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
                    gap: 6,
                  }}
                >
                  {POSTURE_ORDER.map((pos) => {
                    const cfg = COUNTER_INTEL_POSTURE_CONFIGS[pos];
                    const active = agency.counterIntelPosture === pos;
                    return (
                      <button
                        key={pos}
                        type="button"
                        disabled={!canCommand}
                        onClick={() => onSetCounterIntelPosture(pos)}
                        title={cfg.description}
                        style={{
                          textAlign: 'left',
                          padding: '8px 9px',
                          borderRadius: 6,
                          background: active
                            ? 'rgba(125, 156, 181, 0.18)'
                            : 'rgba(14, 18, 23, 0.72)',
                          border: active
                            ? '1px solid rgba(125, 156, 181, 0.55)'
                            : '1px solid var(--border-subtle)',
                          cursor: canCommand ? 'pointer' : 'not-allowed',
                        }}
                      >
                        <div style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
                          {cfg.label}
                        </div>
                        <div className="num" style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 2 }}>
                          {cfg.monthlyIntelCost > 0
                            ? `-${cfg.monthlyIntelCost} IP/m`
                            : '0 IP/m'}{' '}
                          · +{cfg.detectionBonusPct}% rileva
                        </div>
                      </button>
                    );
                  })}
                </div>
                <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 8, lineHeight: 1.4 }}>
                  {COUNTER_INTEL_POSTURE_CONFIGS[agency.counterIntelPosture].description}
                </div>

                <div
                  style={{
                    marginTop: 10,
                    paddingTop: 9,
                    borderTop: '1px solid var(--border-subtle)',
                    display: 'flex',
                    alignItems: 'center',
                    justifyContent: 'space-between',
                    gap: 10,
                  }}
                >
                  <div style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.35 }}>
                    Scansiona le reti clandestine straniere sul territorio nazionale.
                    {sweepCooldownLeft > 0 && (
                      <span style={{ display: 'block', color: '#dec084', marginTop: 2 }}>
                        Prossimo ciclo disponibile tra {sweepCooldownLeft} giorni.
                      </span>
                    )}
                  </div>
                  <button
                    type="button"
                    className="btn btn-primary btn-sm"
                    disabled={!canCommand || sweepCooldownLeft > 0 || agency.intelPoints < 12}
                    onClick={onRunCounterIntelSweep}
                    style={{ flexShrink: 0 }}
                  >
                    <ShieldAlert size={13} />
                    Avvia Rastrellamento Controspionaggio · 12 IP
                  </button>
                </div>
              </div>

              {/* Operatives Roster */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 8 }}>
                  <span className="section-title">
                    <Users size={13} color="#c8ae74" /> Organico Agenti Operativi (
                    {activeAgentsCount}/6)
                  </span>
                  <button
                    type="button"
                    className="btn btn-secondary btn-sm"
                    disabled={
                      !canCommand || activeAgentsCount >= 6 || agency.intelPoints < 15
                    }
                    onClick={onRecruitAgent}
                    title="Recluta un nuovo agente operativo fittizio (15 IP · $0.4B)"
                  >
                    <UserPlus size={12} /> Recluta Agente · 15 IP / $0.4B
                  </button>
                </div>

                <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
                  {agency.agents.map((agent) => {
                    const st = AGENT_STATUS_META[agent.status];
                    const deployedNation = agent.assignedTargetIso
                      ? effectiveWorld.nations[agent.assignedTargetIso]
                      : undefined;
                    return (
                      <div
                        key={agent.id}
                        style={{
                          padding: '8px 10px',
                          borderRadius: 6,
                          background: 'rgba(14, 18, 23, 0.72)',
                          border: '1px solid var(--border-subtle)',
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          gap: 10,
                        }}
                      >
                        <div style={{ minWidth: 0 }}>
                          <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                            <span
                              className="mono"
                              style={{
                                fontSize: 11.5,
                                fontWeight: 800,
                                color: '#c8ae74',
                              }}
                            >
                              {agent.codename}
                            </span>
                            <span style={{ fontSize: 12.5, fontWeight: 600, color: '#ece7da' }}>
                              {agent.firstName} {agent.lastName}
                            </span>
                          </div>
                          <div style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 2 }}>
                            {SPECIALTY_LABELS_IT[agent.specialty]} · Abilità{' '}
                            <strong className="num" style={{ color: '#e0dcd0' }}>
                              {agent.skill}
                            </strong>{' '}
                            · Furtività{' '}
                            <strong className="num" style={{ color: '#e0dcd0' }}>
                              {agent.stealth}
                            </strong>{' '}
                            · Missioni{' '}
                            <strong className="num" style={{ color: '#c8ae74' }}>
                              {agent.operationsCompleted}
                            </strong>
                          </div>
                        </div>

                        <span
                          style={{
                            fontSize: 10.5,
                            fontWeight: 700,
                            padding: '3px 8px',
                            borderRadius: 4,
                            background: st.bg,
                            border: `1px solid ${st.border}`,
                            color: st.color,
                            whiteSpace: 'nowrap',
                            flexShrink: 0,
                          }}
                        >
                          {st.label}
                          {agent.status === 'deployed' && deployedNation
                            ? ` · ${deployedNation.iso2}`
                            : ''}
                        </span>
                      </div>
                    );
                  })}
                </div>
              </div>
            </>
          )}
        </div>
      )}

      {/* ====================================================================
          SUB-TAB 2: RETI & OPERAZIONI
         ==================================================================== */}
      {subTab === 'networks' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {!nation.isMajor || !agency ? (
            <div className="intel-card">
              <div style={{ display: 'flex', alignItems: 'center', gap: 8, marginBottom: 6 }}>
                <Lock size={15} color="#c8ae74" />
                <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                  Operazioni Clandestine non Disponibili
                </div>
              </div>
              <div style={{ fontSize: 12, color: '#9ea8b3', lineHeight: 1.5 }}>
                Solo le <strong>Grandi Potenze</strong> possono schierare cellule clandestine e
                avviare operazioni coperte all’estero.
              </div>
            </div>
          ) : (
            <>
              {/* Active Covert Operations Countdown */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 7 }}>
                  <span className="section-title">
                    <Clock size={13} color="#c8ae74" /> Operazioni in Corso (
                    {runningOperations.length}/{activeBudgetCfg?.maxConcurrentOps ?? 3})
                  </span>
                  <span className="num" style={{ fontSize: 11, color: '#c8ae74', fontWeight: 700 }}>
                    {Math.floor(agency.intelPoints)} IP disponibili
                  </span>
                </div>
                {runningOperations.length === 0 ? (
                  <div style={{ fontSize: 11.5, color: '#707b87' }}>
                    Nessuna operazione coperta attiva. Seleziona un Paese bersaglio qui sotto
                    per avviare un’infiltrazione o un’operazione speciale.
                  </div>
                ) : (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
                    {runningOperations.map((op) => {
                      const t = effectiveWorld.nations[op.targetIso];
                      const bp = COVERT_OPERATIONS[op.type];
                      const pct = Math.round(
                        ((op.durationDays - op.daysLeft) / Math.max(1, op.durationDays)) * 100
                      );
                      const assigned = op.assignedAgentId
                        ? agentById.get(op.assignedAgentId)
                        : undefined;
                      return (
                        <div
                          key={op.id}
                          style={{
                            padding: '8px 10px',
                            borderRadius: 6,
                            background: 'rgba(14, 18, 23, 0.78)',
                            border: '1px solid rgba(200, 174, 116, 0.28)',
                          }}
                        >
                          <div
                            style={{
                              display: 'flex',
                              justifyContent: 'space-between',
                              alignItems: 'center',
                              gap: 8,
                            }}
                          >
                            <div style={{ display: 'flex', alignItems: 'center', gap: 7 }}>
                              {t && <FlagBadge iso2={t.iso2} size={16} />}
                              <div>
                                <div style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
                                  {bp?.title ?? op.type} → {t?.name ?? op.targetIso}
                                </div>
                                {assigned && (
                                  <div style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                                    Agente: <span className="mono">{assigned.codename}</span>
                                  </div>
                                )}
                              </div>
                            </div>
                            <span className="num badge badge-cyan">
                              -{op.daysLeft} gg
                            </span>
                          </div>
                          <div className="progress-track" style={{ marginTop: 6 }}>
                            <div className="progress-fill" style={{ width: `${pct}%` }} />
                          </div>
                        </div>
                      );
                    })}
                  </div>
                )}
              </div>

              {/* Target Nation Selector */}
              <div className="intel-card">
                <div className="section-header" style={{ marginBottom: 8 }}>
                  <span className="section-title">Selezione Nazione Bersaglio</span>
                </div>
                <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
                  <div style={{ position: 'relative' }}>
                    <Search
                      size={13}
                      color="#707b87"
                      style={{
                        position: 'absolute',
                        left: 10,
                        top: '50%',
                        transform: 'translateY(-50%)',
                      }}
                    />
                    <input
                      type="text"
                      className="search-input"
                      style={{ paddingLeft: 30 }}
                      placeholder="Filtra nazione o capitale..."
                      value={targetSearch}
                      onChange={(e) => setTargetSearch(e.target.value)}
                    />
                  </div>
                  <div style={{ display: 'flex', gap: 5 }}>
                    {[
                      { id: 'all', label: 'Tutte' },
                      { id: 'networks', label: `Reti (${Object.keys(agency.networks).length})` },
                      { id: 'major', label: 'Grandi Potenze' },
                      { id: 'hostile', label: 'Ostili' },
                    ].map((f) => (
                      <button
                        key={f.id}
                        type="button"
                        className={`btn btn-sm ${
                          targetFilter === f.id ? 'btn-primary' : 'btn-ghost'
                        }`}
                        style={{ flex: 1, justifyContent: 'center' }}
                        onClick={() => setTargetFilter(f.id as typeof targetFilter)}
                      >
                        {f.label}
                      </button>
                    ))}
                  </div>
                  <select
                    className="select"
                    value={selectedTargetIso}
                    onChange={(e) => setSelectedTargetIso(e.target.value)}
                    aria-label="Nazione bersaglio"
                  >
                    {filteredTargets.length === 0 ? (
                      <option value="">Nessuna nazione trovata</option>
                    ) : (
                      filteredTargets.map((t) => {
                        const hasNet = Boolean(agency.networks[t.isoNum]);
                        const dosLvl = agency.dossiers[t.isoNum]?.intelLevel ?? 0;
                        const atWar = atWarSet.has(t.isoNum);
                        return (
                          <option key={t.isoNum} value={t.isoNum}>
                            {t.name}
                            {t.occupation === 'annexed' ? ' [ANNESSA]' : ''}
                            {atWar ? ' [IN GUERRA]' : ''}
                            {hasNet ? ` · Rete ${Math.round(agency.networks[t.isoNum].infiltration)}%` : ''}
                            {dosLvl > 0 ? ` · Dossier ${Math.round(dosLvl)}` : ''}
                          </option>
                        );
                      })
                    )}
                  </select>
                </div>
              </div>

              {/* Selected Target Network Status */}
              {selectedTarget && (
                <div className="intel-card">
                  <div
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      gap: 10,
                      marginBottom: 8,
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                      <FlagBadge iso2={selectedTarget.iso2} size={22} />
                      <div>
                        <div style={{ fontSize: 14, fontWeight: 700, color: '#ece7da' }}>
                          {selectedTarget.name}
                        </div>
                        <div style={{ fontSize: 11, color: '#9ea8b3' }}>
                          Difesa Controspionaggio:{' '}
                          <strong className="num" style={{ color: '#e0dcd0' }}>
                            {selectedTargetDefense}
                            /100
                          </strong>{' '}
                          · Dossier:{' '}
                          <strong className="num" style={{ color: '#c8ae74' }}>
                            {Math.round(selectedDossier?.intelLevel ?? 0)}/100 (
                            {DOSSIER_TIER_LABELS_IT[selectedDossier?.tier ?? 'none']})
                          </strong>
                        </div>
                      </div>
                    </div>
                    {onInspectNation && (
                      <button
                        type="button"
                        className="btn btn-secondary btn-sm"
                        onClick={() => onInspectNation(selectedTarget.isoNum)}
                      >
                        Scheda Paese
                      </button>
                    )}
                  </div>

                  {selectedNetwork ? (
                    <div
                      style={{
                        padding: '10px 11px',
                        borderRadius: 6,
                        background: 'rgba(14, 18, 23, 0.78)',
                        border: selectedNetwork.compromised
                          ? '1px solid rgba(194, 93, 93, 0.5)'
                          : '1px solid rgba(110, 168, 125, 0.35)',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 9,
                      }}
                    >
                      <div
                        style={{
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                        }}
                      >
                        <span style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
                          Cellula Clandestina Attiva
                        </span>
                        {selectedNetwork.compromised ? (
                          <span className="badge badge-crimson">Rete Compromessa</span>
                        ) : (
                          <span className="badge badge-emerald">Copertura Stabile</span>
                        )}
                      </div>

                      <div className="kpi-grid cols-3">
                        <div>
                          <div style={{ fontSize: 10, color: '#9ea8b3' }}>FORZA</div>
                          <div
                            className="num"
                            style={{
                              fontSize: 14,
                              fontWeight: 700,
                              color: meterColor(selectedNetwork.strength),
                            }}
                          >
                            {Math.round(selectedNetwork.strength)}%
                          </div>
                          <div className="progress-track" style={{ marginTop: 3 }}>
                            <div
                              className="progress-fill"
                              style={{ width: `${selectedNetwork.strength}%` }}
                            />
                          </div>
                        </div>
                        <div>
                          <div style={{ fontSize: 10, color: '#9ea8b3' }}>COPERTURA</div>
                          <div
                            className="num"
                            style={{
                              fontSize: 14,
                              fontWeight: 700,
                              color: meterColor(selectedNetwork.cover),
                            }}
                          >
                            {Math.round(selectedNetwork.cover)}%
                          </div>
                          <div className="progress-track" style={{ marginTop: 3 }}>
                            <div
                              className={`progress-fill ${
                                selectedNetwork.cover < 25 ? 'crimson' : 'emerald'
                              }`}
                              style={{ width: `${selectedNetwork.cover}%` }}
                            />
                          </div>
                        </div>
                        <div>
                          <div style={{ fontSize: 10, color: '#9ea8b3' }}>INFILTRAZIONE</div>
                          <div
                            className="num"
                            style={{
                              fontSize: 14,
                              fontWeight: 700,
                              color: '#c8ae74',
                            }}
                          >
                            {Math.round(selectedNetwork.infiltration)}%
                          </div>
                          <div className="progress-track" style={{ marginTop: 3 }}>
                            <div
                              className="progress-fill"
                              style={{ width: `${selectedNetwork.infiltration}%` }}
                            />
                          </div>
                        </div>
                      </div>

                      <div
                        style={{
                          display: 'flex',
                          flexWrap: 'wrap',
                          gap: 7,
                          alignItems: 'center',
                          justifyContent: 'space-between',
                          paddingTop: 6,
                          borderTop: '1px solid var(--border-subtle)',
                        }}
                      >
                        <div style={{ flex: 1, minWidth: 190 }}>
                          <div style={{ fontSize: 10, color: '#9ea8b3', marginBottom: 3 }}>
                            Agente assegnato alla cellula
                          </div>
                          <select
                            className="select"
                            disabled={!canCommand || selectedTarget.occupation === 'annexed'}
                            value={selectedNetwork.assignedAgentId ?? ''}
                            onChange={(e) => {
                              if (e.target.value) {
                                onAssignAgent(selectedTarget.isoNum, e.target.value);
                              }
                            }}
                          >
                            <option value="" disabled>
                              {readyAgents.length > 0
                                ? 'Seleziona un agente pronto...'
                                : 'Nessun agente pronto disponibile'}
                            </option>
                            {selectedNetwork.assignedAgentId && (() => {
                              const current = agentById.get(selectedNetwork.assignedAgentId);
                              if (!current) return null;
                              return (
                                <option value={current.id}>
                                  {current.codename} ({current.firstName} {current.lastName} ·
                                  Attuale)
                                </option>
                              );
                            })()}
                            {readyAgents.map((a) => (
                              <option key={a.id} value={a.id}>
                                {a.codename} · {a.firstName} {a.lastName} (Ab. {a.skill} /
                                Furt. {a.stealth})
                              </option>
                            ))}
                          </select>
                        </div>

                        <button
                          type="button"
                          className="btn btn-danger btn-sm"
                          disabled={!canCommand}
                          onClick={() => onExfiltrateNetwork(selectedTarget.isoNum)}
                          title="Ritira e smobilita la cellula in sicurezza liberando l'agente assegnato"
                          style={{ alignSelf: 'flex-end' }}
                        >
                          Ripiega Cellula
                        </button>
                      </div>
                      {selectedTarget.occupation === 'annexed' && (
                        <div style={{ fontSize: 10.5, color: '#dec084' }}>
                          Territorio annesso: nuove assegnazioni e operazioni sono sospese, ma puoi
                          ripiegare in sicurezza la cellula per recuperare l’agente.
                        </div>
                      )}
                    </div>
                  ) : (
                    <div
                      style={{
                        padding: '9px 11px',
                        borderRadius: 6,
                        background: 'rgba(14, 18, 23, 0.72)',
                        border: '1px solid var(--border-subtle)',
                        fontSize: 11.5,
                        color: '#9ea8b3',
                      }}
                    >
                      Nessuna rete clandestina impiantata in <strong>{selectedTarget.name}</strong>.
                      Avvia <strong>Infiltrazione Rete</strong> per stabilire una cellula operativa.
                    </div>
                  )}
                </div>
              )}

              {/* Covert Operations Catalog */}
              {selectedTarget && covertOpPreviews && (
                <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
                  <div className="section-title" style={{ paddingLeft: 2 }}>
                    Operazioni Coperte contro {selectedTarget.name}
                  </div>
                  {covertOpPreviews.map(({ opType, bp, preview }) => {
                    const disabled =
                      !canCommand ||
                      selectedTarget.occupation === 'annexed' ||
                      !preview.canLaunch;
                    return (
                      <div key={opType} className="intel-card perf-list-card" style={{ gap: 7, display: 'flex', flexDirection: 'column' }}>
                        <div
                          style={{
                            display: 'flex',
                            justifyContent: 'space-between',
                            alignItems: 'flex-start',
                            gap: 8,
                          }}
                        >
                          <div>
                            <div style={{ display: 'flex', alignItems: 'center', gap: 6, flexWrap: 'wrap' }}>
                              <span style={{ fontSize: 13, fontWeight: 700, color: '#ece7da' }}>
                                {bp.title}
                              </span>
                              <span
                                className={`badge ${
                                  bp.category === 'sabotage'
                                    ? 'badge-crimson'
                                    : bp.category === 'influence'
                                      ? 'badge-amber'
                                      : 'badge-cyan'
                                }`}
                              >
                                {OP_CATEGORY_LABEL[bp.category]}
                              </span>
                            </div>
                            <div style={{ fontSize: 11.5, color: '#9ea8b3', marginTop: 3, lineHeight: 1.4 }}>
                              {bp.description}
                            </div>
                          </div>
                          <span className="num badge" style={{ flexShrink: 0 }}>
                            {bp.durationDays} gg
                          </span>
                        </div>

                        <div
                          style={{
                            fontSize: 11,
                            color: '#d8d2c3',
                            background: 'rgba(14, 18, 23, 0.7)',
                            border: '1px solid rgba(154, 165, 177, 0.14)',
                            borderRadius: 5,
                            padding: '5px 8px',
                          }}
                        >
                          <strong>Effetti:</strong> {bp.effectsSummary}
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            flexWrap: 'wrap',
                            gap: 10,
                            fontSize: 11,
                            color: '#9ea8b3',
                          }}
                        >
                          <span>
                            Costi:{' '}
                            <strong className="num" style={{ color: '#c8ae74' }}>
                              {bp.intelPointsCost} IP
                            </strong>{' '}
                            ·{' '}
                            <strong className="num" style={{ color: '#e0dcd0' }}>
                              ${bp.treasuryCostB.toFixed(1)}B
                            </strong>{' '}
                            ·{' '}
                            <strong className="num" style={{ color: '#e0dcd0' }}>
                              {bp.politicalCost} CP
                            </strong>
                          </span>
                          {(bp.minInfiltration > 0 || bp.minDossierLevel > 0) && (
                            <span>
                              Requisiti:{' '}
                              {bp.minInfiltration > 0 && (
                                <strong className="num">Infiltr. {bp.minInfiltration}%</strong>
                              )}
                              {bp.minInfiltration > 0 && bp.minDossierLevel > 0 && ' · '}
                              {bp.minDossierLevel > 0 && (
                                <strong className="num">Dossier {bp.minDossierLevel}</strong>
                              )}
                            </span>
                          )}
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            justifyContent: 'space-between',
                            alignItems: 'center',
                            gap: 8,
                            paddingTop: 5,
                            borderTop: '1px solid var(--border-subtle)',
                          }}
                        >
                          <div style={{ fontSize: 11 }}>
                            <span style={{ color: '#6ea87d', fontWeight: 700 }} className="num">
                              Successo {Math.round(preview.successPct)}%
                            </span>
                            <span style={{ color: '#707b87', margin: '0 6px' }}>·</span>
                            <span style={{ color: '#c99d50', fontWeight: 700 }} className="num">
                              Rischio {Math.round(preview.detectionPct)}%
                            </span>
                            {!preview.canLaunch && preview.reason && (
                              <div style={{ fontSize: 10.5, color: '#dfa0a0', marginTop: 2 }}>
                                {preview.reason}
                              </div>
                            )}
                          </div>

                          <button
                            type="button"
                            className="btn btn-primary btn-sm"
                            disabled={disabled}
                            onClick={() => onLaunchCovertOp(selectedTarget.isoNum, opType)}
                            style={{ flexShrink: 0 }}
                          >
                            Avvia
                          </button>
                        </div>
                      </div>
                    );
                  })}
                </div>
              )}
            </>
          )}
        </div>
      )}

      {/* ====================================================================
          SUB-TAB 3: DOSSIER & REGISTRO
         ==================================================================== */}
      {subTab === 'dossiers' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {nation.isMajor && agency && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
              <div className="section-title" style={{ paddingLeft: 2 }}>
                Archivio Dossier Segreti ({sortedDossiers.length})
              </div>

              {dossierRows.length === 0 ? (
                <div className="intel-card" style={{ fontSize: 12, color: '#9ea8b3' }}>
                  Nessun dossier raccolto finora. Infiltra una rete e avvia{' '}
                  <strong>Raccolta Dossier</strong> nella scheda Reti & Operazioni.
                </div>
              ) : (
                dossierRows.map(({ dossier, t, tForces, weakestMin, leakCooldownLeft, canExploit }) => {
                  const tierStyle = DOSSIER_TIER_STYLE[dossier.tier];

                  return (
                    <div
                      key={dossier.targetIso}
                      className="intel-card perf-list-card"
                      style={{ display: 'flex', flexDirection: 'column', gap: 8 }}
                    >
                      <div
                        style={{
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          gap: 8,
                        }}
                      >
                        <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                          <FlagBadge iso2={t.iso2} size={20} />
                          <div>
                            <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da' }}>
                              {t.name}
                            </div>
                            <div className="num" style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                              Livello Dossier: {Math.round(dossier.intelLevel)}/100
                            </div>
                          </div>
                        </div>

                        <span
                          style={{
                            fontSize: 10.5,
                            fontWeight: 700,
                            padding: '3px 8px',
                            borderRadius: 4,
                            background: tierStyle.bg,
                            border: `1px solid ${tierStyle.border}`,
                            color: tierStyle.color,
                          }}
                        >
                          {DOSSIER_TIER_LABELS_IT[dossier.tier]}
                        </span>
                      </div>

                      <div className="progress-track">
                        <div
                          className={`progress-fill ${
                            dossier.tier === 'compromat'
                              ? 'crimson'
                              : dossier.tier === 'detailed'
                                ? ''
                                : 'emerald'
                          }`}
                          style={{ width: `${Math.min(100, dossier.intelLevel)}%` }}
                        />
                      </div>

                      {/* Tier-unlocked Target Telemetry */}
                      {dossier.intelLevel >= 25 ? (
                        <div
                          style={{
                            display: 'grid',
                            gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
                            gap: 6,
                          }}
                        >
                          <div className="kpi-card" style={{ padding: '6px 8px' }}>
                            <span className="kpi-label">Tesoreria</span>
                            <span className="num" style={{ fontSize: 12.5, fontWeight: 700 }}>
                              {formatBillions(t.treasuryB)}
                            </span>
                          </div>
                          <div className="kpi-card" style={{ padding: '6px 8px' }}>
                            <span className="kpi-label">Disordini</span>
                            <span className="num" style={{ fontSize: 12.5, fontWeight: 700 }}>
                              {Math.round(t.unrestPct)}%
                            </span>
                          </div>
                          <div className="kpi-card" style={{ padding: '6px 8px' }}>
                            <span className="kpi-label">Ricerca</span>
                            <span className="num" style={{ fontSize: 12.5, fontWeight: 700 }}>
                              {t.researchCompleted?.length ?? 0}/3
                            </span>
                          </div>

                          {dossier.intelLevel >= 50 && (
                            <>
                              <div className="kpi-card" style={{ padding: '6px 8px' }}>
                                <span className="kpi-label">Forze T/A/M</span>
                                <span className="num" style={{ fontSize: 12, fontWeight: 700 }}>
                                  {Math.round(tForces.land)}/{Math.round(tForces.air)}/
                                  {Math.round(tForces.sea)}
                                </span>
                              </div>
                              <div className="kpi-card" style={{ padding: '6px 8px' }}>
                                <span className="kpi-label">Logoramento</span>
                                <span className="num" style={{ fontSize: 12.5, fontWeight: 700 }}>
                                  {Math.round(t.warExhaustion)}%
                                </span>
                              </div>
                              <div className="kpi-card" style={{ padding: '6px 8px' }}>
                                <span className="kpi-label">Scioperi</span>
                                <span className="num" style={{ fontSize: 12.5, fontWeight: 700 }}>
                                  {t.activeStrikes.length}
                                </span>
                              </div>
                            </>
                          )}
                        </div>
                      ) : (
                        <div style={{ fontSize: 11, color: '#707b87' }}>
                          Raggiungi il livello <strong>25</strong> (Base) per sbloccare la
                          telemetria riservata finanziaria ed energetica.
                        </div>
                      )}

                      {dossier.intelLevel >= 50 && weakestMin && (
                        <div style={{ fontSize: 11, color: '#dec084' }}>
                          Bersaglio politico sensibile: {weakestMin.firstName}{' '}
                          {weakestMin.lastName} ({weakestMin.roleTitle} · Integrità{' '}
                          <span className="num">{weakestMin.integrity}/100</span>
                          {weakestMin.inScandal ? ' · Già in scandalo' : ''})
                        </div>
                      )}

                      {/* Findings */}
                      {dossier.findings.length > 0 && (
                        <ul
                          style={{
                            margin: 0,
                            paddingLeft: 16,
                            fontSize: 11,
                            color: '#cbd5e1',
                            lineHeight: 1.45,
                          }}
                        >
                          {dossier.findings.map((f, idx) => (
                            <li key={idx}>{f}</li>
                          ))}
                        </ul>
                      )}

                      {/* Vulnerabilities */}
                      {dossier.vulnerabilities.length > 0 && (
                        <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                          {dossier.vulnerabilities.map((v, idx) => (
                            <span key={idx} className="badge badge-amber">
                              {v}
                            </span>
                          ))}
                        </div>
                      )}

                      {/* Exploit Dossier Action */}
                      <div
                        style={{
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          gap: 8,
                          paddingTop: 6,
                          borderTop: '1px solid var(--border-subtle)',
                        }}
                      >
                        <div style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                          {dossier.intelLevel < 60
                            ? `Richiede Dossier ≥ 60 (${Math.round(dossier.intelLevel)}/60)`
                            : leakCooldownLeft > 0
                              ? `Disponibile tra ${leakCooldownLeft} gg`
                              : 'Costo: 10 IP · -15 Livello Dossier · Scandalo & -5 Stabilità'}
                        </div>
                        <button
                          type="button"
                          className="btn btn-amber btn-sm"
                          disabled={!canExploit}
                          onClick={() => onExploitDossier(dossier.targetIso)}
                        >
                          <Sparkles size={12} /> Sfrutta / Diffondi Dossier
                        </button>
                      </div>
                    </div>
                  );
                })
              )}
            </div>
          )}

          {/* Incidents Registry */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div className="section-title" style={{ paddingLeft: 2 }}>
              Registro Incidenti di Intelligence ({recentIncidents.length})
            </div>
            {recentIncidents.length === 0 ? (
              <div className="intel-card" style={{ fontSize: 12, color: '#9ea8b3' }}>
                Nessun incidente di spionaggio o controspionaggio registrato finora.
              </div>
            ) : (
              recentIncidents.map((inc) => {
                const outcome = INCIDENT_OUTCOME_META[inc.outcome];
                const actorNation =
                  inc.attributed && inc.actorIso
                    ? effectiveWorld.nations[inc.actorIso]
                    : undefined;
                const targetNation = effectiveWorld.nations[inc.targetIso];

                return (
                  <div
                    key={inc.id}
                    className="perf-list-card"
                    style={{
                      padding: '9px 11px',
                      borderRadius: 7,
                      background: 'rgba(18, 23, 29, 0.94)',
                      border: '1px solid var(--border-subtle)',
                      borderLeft: `3px solid ${outcome.color}`,
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center',
                        gap: 6,
                        marginBottom: 4,
                      }}
                    >
                      <span
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          padding: '1px 6px',
                          borderRadius: 4,
                          background: outcome.bg,
                          border: `1px solid ${outcome.border}`,
                          color: outcome.color,
                          textTransform: 'uppercase',
                        }}
                      >
                        {outcome.label}
                      </span>
                      <span className="num" style={{ fontSize: 10.5, color: '#707b87' }}>
                        {inc.dateStr}
                      </span>
                    </div>

                    <div style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
                      {inc.headline}
                    </div>
                    <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 2, lineHeight: 1.4 }}>
                      {inc.detail}
                    </div>

                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'space-between',
                        gap: 8,
                        marginTop: 5,
                        fontSize: 10.5,
                        color: '#707b87',
                      }}
                    >
                      <span>
                        Origine:{' '}
                        <strong style={{ color: actorNation ? '#e0dcd0' : '#9ea8b3' }}>
                          {actorNation ? actorNation.name : 'Non attribuita'}
                        </strong>
                      </span>
                      {targetNation && (
                        <span>
                          Bersaglio: <strong style={{ color: '#e0dcd0' }}>{targetNation.name}</strong>
                        </span>
                      )}
                    </div>
                  </div>
                );
              })
            )}
          </div>
        </div>
      )}
    </div>
  );
};

export const IntelligencePanel = React.memo(IntelligencePanelInner);
