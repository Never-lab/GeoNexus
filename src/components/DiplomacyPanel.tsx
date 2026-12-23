import React, { useEffect, useMemo, useState } from 'react';
import {
  AlertTriangle,
  Award,
  Briefcase,
  Check,
  Clock,
  Cpu,
  Crown,
  Eye,
  FileCheck2,
  Flame,
  Globe2,
  Handshake,
  History,
  Inbox,
  Landmark,
  RefreshCw,
  Scale,
  Search,
  Shield,
  ShieldAlert,
  Sparkles,
  Trash2,
  Users,
  X,
  Zap,
} from 'lucide-react';
import {
  DiplomaticProposal,
  DiplomaticTreaty,
  ExchangeOutcome,
  Nation,
  OfficialExchangeRecord,
  Politician,
  SummitTrack,
  TreatyType,
  WorldState,
} from '../engine/types';
import { formatBillions, formatSimDate } from '../engine/constants';
import { BLOC_LABEL, RESEARCH_NODES } from '../engine/systems';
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
  getTrackMinistryId,
} from '../engine/diplomacyAdvanced';
import { MINISTRY_META } from '../data/politicians';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

export type DiplomacySubTab = 'world' | 'treaties' | 'summits';

export interface DiplomacyPanelProps {
  world: WorldState;
  player: Nation;
  initialSubTab?: DiplomacySubTab;
  initialTargetIso?: string | null;
  navNonce?: number;
  onInspectNation: (isoNum: string) => void;
  onDiplomaticAction: (
    targetIso: string,
    action: 'improve' | 'trade_deal' | 'energy_deal'
  ) => void;
  onProposeTreaty: (targetIso: string, treatyType: TreatyType) => void;
  onRevokeTreaty: (treatyId: string) => void;
  onRenewTreaty: (treatyId: string) => void;
  onHoldSummit: (targetIso: string, track: SummitTrack) => void;
  onRespondProposal: (proposalId: string, accept: boolean) => void;
}

const OUTCOME_STYLE: Record<
  ExchangeOutcome,
  { label: string; bg: string; border: string; color: string }
> = {
  breakthrough: {
    label: 'Svolta Strategica',
    bg: 'rgba(110, 168, 125, 0.16)',
    border: 'rgba(110, 168, 125, 0.45)',
    color: '#a6cfb0',
  },
  positive: {
    label: 'Intesa Positiva',
    bg: 'rgba(200, 174, 116, 0.16)',
    border: 'rgba(200, 174, 116, 0.45)',
    color: '#dfd0a6',
  },
  stalled: {
    label: 'Colloqui Cauti',
    bg: 'rgba(201, 157, 80, 0.14)',
    border: 'rgba(201, 157, 80, 0.4)',
    color: '#dec084',
  },
};

const PROPOSAL_KIND_LABEL: Record<DiplomaticProposal['kind'], string> = {
  treaty: 'Proposta Trattato',
  summit: 'Invito Vertice',
  aid_exchange: 'Cooperazione & Aiuti',
};

function renderTreatyIcon(type: TreatyType, size = 13): React.ReactNode {
  switch (type) {
    case 'preferential_trade':
      return <Handshake size={size} color="#7d9cb5" />;
    case 'energy_corridor':
      return <Zap size={size} color="#c99d50" />;
    case 'defense_pact':
      return <Shield size={size} color="#9588a8" />;
    case 'tech_exchange':
      return <Cpu size={size} color="#c8ae74" />;
    case 'intel_sharing':
      return <Eye size={size} color="#74a882" />;
    case 'non_aggression':
      return <Scale size={size} color="#b0c6d8" />;
  }
}

function renderTrackIcon(track: SummitTrack, size = 13): React.ReactNode {
  switch (track) {
    case 'heads_of_government':
      return <Crown size={size} color="#c8ae74" />;
    case 'foreign':
      return <Globe2 size={size} color="#7d9cb5" />;
    case 'economy':
      return <Landmark size={size} color="#c8ae74" />;
    case 'energy':
      return <Zap size={size} color="#c99d50" />;
    case 'defense':
      return <Shield size={size} color="#9588a8" />;
    case 'intelligence':
      return <Eye size={size} color="#74a882" />;
  }
}

function acceptanceColor(pct: number): string {
  if (pct >= 65) return '#6ea87d';
  if (pct >= 40) return '#c99d50';
  return '#c25d5d';
}

function acceptanceBarClass(pct: number): string {
  if (pct >= 65) return 'emerald';
  if (pct >= 40) return 'amber';
  return 'crimson';
}

interface OfficialSlotCardProps {
  sideLabel: string;
  nation: Nation;
  official: Politician | null;
  track: SummitTrack;
  isPlayerSide: boolean;
}

const OfficialSlotCard: React.FC<OfficialSlotCardProps> = ({
  sideLabel,
  nation,
  official,
  track,
  isPlayerSide,
}) => {
  const ministryLabel = MINISTRY_META[getTrackMinistryId(track)].label;

  return (
    <div className="summit-official-side">
      <div
        style={{
          fontSize: 9.5,
          fontWeight: 700,
          textTransform: 'uppercase',
          letterSpacing: '0.06em',
          color: isPlayerSide ? '#c8ae74' : '#7d9cb5',
        }}
      >
        {sideLabel}
      </div>

      {official ? (
        <>
          <PoliticianPortrait
            politician={official}
            iso2={nation.iso2}
            size={60}
            showFlagBadge
            rounded={6}
          />
          <div style={{ width: '100%', minWidth: 0 }}>
            <div
              style={{
                fontSize: 12,
                fontWeight: 700,
                color: '#ece7da',
                whiteSpace: 'nowrap',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
              }}
              title={`${official.firstName} ${official.lastName}`}
            >
              {official.firstName} {official.lastName}
            </div>
            <div
              style={{
                fontSize: 10,
                color: '#9ea8b3',
                whiteSpace: 'nowrap',
                overflow: 'hidden',
                textOverflow: 'ellipsis',
              }}
              title={official.roleTitle}
            >
              {official.roleTitle}
            </div>
          </div>
          <div
            className="num"
            style={{
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              gap: 5,
              flexWrap: 'wrap',
              marginTop: 2,
            }}
          >
            <span
              style={{
                fontSize: 10,
                fontWeight: 700,
                padding: '2px 6px',
                borderRadius: 4,
                background: 'rgba(200, 174, 116, 0.14)',
                border: '1px solid rgba(200, 174, 116, 0.32)',
                color: '#dfd0a6',
              }}
              title="Competenza tecnica del funzionario"
            >
              Comp {official.competence}
            </span>
            <span
              style={{
                fontSize: 10,
                fontWeight: 700,
                padding: '2px 6px',
                borderRadius: 4,
                background: 'rgba(125, 156, 181, 0.14)',
                border: '1px solid rgba(125, 156, 181, 0.32)',
                color: '#b0c6d8',
              }}
              title="Carisma e capacità negoziale"
            >
              Car {official.charisma}
            </span>
          </div>
        </>
      ) : (
        <div
          style={{
            padding: '16px 8px',
            display: 'flex',
            flexDirection: 'column',
            alignItems: 'center',
            gap: 6,
          }}
        >
          <FlagBadge iso2={nation.iso2} size={24} />
          <div style={{ fontSize: 11, fontWeight: 700, color: '#dfa0a0' }}>
            Dicastero Vacante
          </div>
          <div style={{ fontSize: 10, color: '#9ea8b3', lineHeight: 1.35 }}>
            {isPlayerSide
              ? `Nomina un titolare per ${ministryLabel} nella scheda Governo.`
              : `Nessuna controparte attiva per ${ministryLabel}.`}
          </div>
        </div>
      )}
    </div>
  );
};

const DiplomacyPanelInner: React.FC<DiplomacyPanelProps> = ({
  world,
  player,
  initialSubTab,
  initialTargetIso,
  navNonce,
  onInspectNation,
  onDiplomaticAction,
  onProposeTreaty,
  onRevokeTreaty,
  onRenewTreaty,
  onHoldSummit,
  onRespondProposal,
}) => {
  const effectiveWorld = useMemo(
    () => (world.diplomacy ? world : ensureWorldDiplomacy(world)),
    [world]
  );

  const canGovAct = effectiveWorld.playerRole === 'government';
  const isEU = player.alliances.includes('UE');

  const [subTab, setSubTab] = useState<DiplomacySubTab>(initialSubTab ?? 'world');
  const [query, setQuery] = useState('');
  const [filter, setFilter] = useState<'major' | 'all' | 'allies' | 'rivals'>('major');

  // Eligible foreign nations for treaties & summits (non-player, non-annexed), sorted by major & GDP
  const selectablePartners = useMemo(() => {
    return Object.values(effectiveWorld.nations)
      .filter((n) => n.isoNum !== player.isoNum && n.occupation !== 'annexed')
      .sort((a, b) => {
        if (a.isMajor !== b.isMajor) return a.isMajor ? -1 : 1;
        const relA = player.relations[a.isoNum] ?? 0;
        const relB = player.relations[b.isoNum] ?? 0;
        if (Math.abs(relB - relA) >= 20) return relB - relA;
        return b.gdpB - a.gdpB;
      });
  }, [effectiveWorld.nations, player.isoNum, player.relations]);

  const defaultPartnerIso = useMemo(() => {
    if (
      initialTargetIso &&
      initialTargetIso !== player.isoNum &&
      effectiveWorld.nations[initialTargetIso]?.occupation !== 'annexed'
    ) {
      return initialTargetIso;
    }
    const preferred = ['276', '250', '840', '826', '724', '392'].find(
      (iso) =>
        iso !== player.isoNum &&
        effectiveWorld.nations[iso] &&
        effectiveWorld.nations[iso].occupation !== 'annexed'
    );
    return preferred ?? selectablePartners[0]?.isoNum ?? '';
  }, [initialTargetIso, player.isoNum, effectiveWorld.nations, selectablePartners]);

  const [treatyTargetIso, setTreatyTargetIso] = useState<string>(defaultPartnerIso);
  const [selectedTreatyType, setSelectedTreatyType] = useState<TreatyType>('preferential_trade');
  const [summitTargetIso, setSummitTargetIso] = useState<string>(defaultPartnerIso);
  const [selectedTrack, setSelectedTrack] = useState<SummitTrack>('heads_of_government');

  // Sync deep-link navigation from ForeignNationCard or App
  useEffect(() => {
    if (initialSubTab) {
      setSubTab(initialSubTab);
    }
    if (
      initialTargetIso &&
      initialTargetIso !== player.isoNum &&
      effectiveWorld.nations[initialTargetIso]?.occupation !== 'annexed'
    ) {
      setTreatyTargetIso(initialTargetIso);
      setSummitTargetIso(initialTargetIso);
    }
  }, [initialSubTab, initialTargetIso, navNonce, player.isoNum, effectiveWorld.nations]);

  // Keep selections valid if player nation changed or target got annexed
  useEffect(() => {
    if (
      !treatyTargetIso ||
      treatyTargetIso === player.isoNum ||
      !effectiveWorld.nations[treatyTargetIso] ||
      effectiveWorld.nations[treatyTargetIso].occupation === 'annexed'
    ) {
      setTreatyTargetIso(defaultPartnerIso);
    }
    if (
      !summitTargetIso ||
      summitTargetIso === player.isoNum ||
      !effectiveWorld.nations[summitTargetIso] ||
      effectiveWorld.nations[summitTargetIso].occupation === 'annexed'
    ) {
      setSummitTargetIso(defaultPartnerIso);
    }
  }, [treatyTargetIso, summitTargetIso, player.isoNum, effectiveWorld.nations, defaultPartnerIso]);

  const activeTreaties = useMemo(
    () => getNationActiveTreaties(effectiveWorld, player.isoNum),
    [effectiveWorld, player.isoNum]
  );

  const treatyModifiers = useMemo(
    () => computeTreatyModifiers(effectiveWorld, player.isoNum),
    [effectiveWorld, player.isoNum]
  );

  const incomingProposals = useMemo(
    () => getIncomingProposals(effectiveWorld, player.isoNum),
    [effectiveWorld, player.isoNum]
  );

  const treatyCountByPartner = useMemo(() => {
    const counts: Record<string, number> = {};
    for (let i = 0; i < activeTreaties.length; i++) {
      const t = activeTreaties[i];
      const partner = t.signatoryA === player.isoNum ? t.signatoryB : t.signatoryA;
      counts[partner] = (counts[partner] ?? 0) + 1;
    }
    return counts;
  }, [activeTreaties, player.isoNum]);

  const activeTreatyTypesWithSelectedTarget = useMemo(() => {
    const set = new Set<TreatyType>();
    for (let i = 0; i < activeTreaties.length; i++) {
      const t = activeTreaties[i];
      if (t.signatoryA === treatyTargetIso || t.signatoryB === treatyTargetIso) {
        set.add(t.type);
      }
    }
    return set;
  }, [activeTreaties, treatyTargetIso]);

  const treatyEvaluation = useMemo(() => {
    if (!treatyTargetIso) return null;
    return evaluateTreatyAcceptance(effectiveWorld, treatyTargetIso, selectedTreatyType);
  }, [effectiveWorld, treatyTargetIso, selectedTreatyType]);

  const summitTargetNation = summitTargetIso ? effectiveWorld.nations[summitTargetIso] : null;
  const hostSummitOfficial = useMemo(
    () => getSummitOfficial(player, selectedTrack, false),
    [player, selectedTrack]
  );
  const guestSummitOfficial = useMemo(
    () => (summitTargetNation ? getSummitOfficial(summitTargetNation, selectedTrack, true) : null),
    [summitTargetNation, selectedTrack]
  );
  const selectedTrackCooldown = useMemo(
    () =>
      summitTargetIso
        ? getSummitCooldownRemaining(effectiveWorld, summitTargetIso, selectedTrack)
        : 0,
    [effectiveWorld, summitTargetIso, selectedTrack]
  );

  const exchangesFeed = useMemo<OfficialExchangeRecord[]>(() => {
    const all = effectiveWorld.diplomacy?.exchanges ?? [];
    return all.slice(0, 20);
  }, [effectiveWorld.diplomacy?.exchanges]);

  const otherNations = useMemo(() => {
    const q = query.trim().toLowerCase();
    return Object.values(effectiveWorld.nations)
      .filter((n) => n.isoNum !== player.isoNum)
      .filter((n) => {
        if (q && !n.name.toLowerCase().includes(q) && !n.continent.toLowerCase().includes(q)) {
          return false;
        }
        const rel = player.relations[n.isoNum] ?? 0;
        if (filter === 'major') return n.isMajor;
        if (filter === 'allies')
          return (
            rel >= 40 ||
            player.tradePartners.includes(n.isoNum) ||
            (treatyCountByPartner[n.isoNum] ?? 0) > 0 ||
            n.alliances.some((a) => player.alliances.includes(a))
          );
        if (filter === 'rivals')
          return (
            rel < -15 ||
            player.atWarWith.includes(n.isoNum) ||
            player.sanctionsAgainst.includes(n.isoNum)
          );
        return true;
      })
      .sort((a, b) => b.gdpB - a.gdpB);
  }, [effectiveWorld.nations, player, query, filter, treatyCountByPartner]);

  const selectedTreatyMeta = TREATY_CATALOG[selectedTreatyType];
  const selectedTrackMeta = SUMMIT_TRACKS[selectedTrack];
  const summitAtWar = Boolean(
    summitTargetNation &&
      (player.atWarWith.includes(summitTargetNation.isoNum) ||
        summitTargetNation.atWarWith.includes(player.isoNum))
  );
  const summitRel = summitTargetNation
    ? Math.round(player.relations[summitTargetNation.isoNum] ?? 0)
    : 0;
  const canLaunchSummit =
    canGovAct &&
    Boolean(summitTargetNation) &&
    !summitAtWar &&
    Boolean(hostSummitOfficial) &&
    Boolean(guestSummitOfficial) &&
    selectedTrackCooldown === 0 &&
    player.politicalCapital >= selectedTrackMeta.politicalCost &&
    (selectedTrackMeta.treasuryCostB <= 0 ||
      player.treasuryB - selectedTrackMeta.treasuryCostB >= -30);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 11 }}>
      {/* 3-Subtab Diplomatic Command Center Navigation */}
      <div className="diplomacy-subtabs" role="tablist" aria-label="Sezioni Diplomazia">
        <button
          type="button"
          role="tab"
          aria-selected={subTab === 'world'}
          className={`diplomacy-subtab-btn ${subTab === 'world' ? 'active' : ''}`}
          onClick={() => setSubTab('world')}
        >
          <Globe2 size={13} />
          <span>Mondo & Relazioni</span>
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={subTab === 'treaties'}
          className={`diplomacy-subtab-btn ${subTab === 'treaties' ? 'active' : ''}`}
          onClick={() => setSubTab('treaties')}
        >
          <FileCheck2 size={13} />
          <span>Trattati</span>
          {activeTreaties.length > 0 && (
            <span
              className="num"
              style={{
                fontSize: 9.5,
                fontWeight: 800,
                padding: '1px 5px',
                borderRadius: 4,
                background: 'rgba(200, 174, 116, 0.24)',
                color: '#f0e6cc',
              }}
            >
              {activeTreaties.length}
            </span>
          )}
        </button>

        <button
          type="button"
          role="tab"
          aria-selected={subTab === 'summits'}
          className={`diplomacy-subtab-btn ${subTab === 'summits' ? 'active' : ''}`}
          onClick={() => setSubTab('summits')}
        >
          <Users size={13} />
          <span>Vertici & Scambi</span>
          {incomingProposals.length > 0 && (
            <span
              className="num"
              style={{
                fontSize: 9.5,
                fontWeight: 800,
                padding: '1px 5px',
                borderRadius: 4,
                background: 'rgba(201, 157, 80, 0.34)',
                border: '1px solid rgba(201, 157, 80, 0.6)',
                color: '#f7e5b4',
              }}
            >
              {incomingProposals.length}
            </span>
          )}
        </button>
      </div>

      {/* ====================================================================
          SUBTAB 1: MONDO & RELAZIONI (100% existing features preserved)
         ==================================================================== */}
      {subTab === 'world' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 11 }}>
          {/* Incoming AI Proposals quick alert banner if any pending */}
          {incomingProposals.length > 0 && (
            <button
              type="button"
              onClick={() => setSubTab('summits')}
              style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                gap: 8,
                padding: '8px 11px',
                borderRadius: 7,
                background: 'rgba(201, 157, 80, 0.14)',
                border: '1px solid rgba(201, 157, 80, 0.45)',
                color: '#efe0b8',
                textAlign: 'left',
              }}
            >
              <span style={{ display: 'inline-flex', alignItems: 'center', gap: 7, fontSize: 11.5, fontWeight: 700 }}>
                <Inbox size={14} color="#c99d50" />
                {incomingProposals.length === 1
                  ? '1 proposta diplomatica estera in attesa di risposta'
                  : `${incomingProposals.length} proposte diplomatiche estere in attesa`}
              </span>
              <span style={{ fontSize: 10.5, fontWeight: 700, color: '#c8ae74' }}>
                Apri Vertici →
              </span>
            </button>
          )}

          {/* EU Federation Milestone Card (if player is in UE) */}
          {isEU && (
            <div
              style={{
                background: 'linear-gradient(135deg, rgba(44, 68, 98, 0.42), rgba(18, 23, 29, 0.96))',
                border: '1px solid rgba(125, 156, 181, 0.48)',
                borderRadius: 9,
                padding: '10px 12px',
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                <div
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: 7,
                    fontSize: 12.5,
                    fontWeight: 700,
                    color: '#d4e2ee',
                  }}
                >
                  <Sparkles size={14} color="#c8ae74" />
                  {effectiveWorld.euFederated
                    ? 'Federazione Europea Proclamata!'
                    : 'Progetto Federazione Europea'}
                </div>
                <span className="num" style={{ fontSize: 13, fontWeight: 800, color: '#dfd0a6' }}>
                  {Math.round(effectiveWorld.euFederationProgress)}%
                </span>
              </div>
              <div className="progress-track" style={{ marginTop: 7 }}>
                <div
                  className="progress-fill"
                  style={{
                    width: `${Math.min(100, effectiveWorld.euFederationProgress)}%`,
                    background: 'linear-gradient(90deg, #5d7e9b, #c8ae74)',
                  }}
                />
              </div>
              <div style={{ fontSize: 11, color: '#c4cdd6', marginTop: 6 }}>
                {effectiveWorld.euFederated
                  ? 'Mercato unico integrato, difesa comune e debito federale attivo: spread ridotto e crescita PIL potenziata!'
                  : 'Approva i trattati UE in Parlamento, convoca Vertici Capi di Governo o fai pressione sui partner UE per raggiungere il 100%.'}
              </div>
            </div>
          )}

          {/* Active Wars Global Monitor */}
          {effectiveWorld.activeWars.length > 0 && (
            <div
              style={{
                background: 'rgba(194, 93, 93, 0.14)',
                border: '1px solid rgba(194, 93, 93, 0.42)',
                borderRadius: 8,
                padding: '9px 12px',
              }}
            >
              <div
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 6,
                  fontSize: 11.5,
                  fontWeight: 700,
                  color: '#f0b8b8',
                  marginBottom: 5,
                }}
              >
                <Flame size={13} /> Conflitti Attivi nel Mondo ({effectiveWorld.activeWars.length})
              </div>
              {effectiveWorld.activeWars.map((w) => {
                const att = effectiveWorld.nations[w.attackerIso];
                const def = effectiveWorld.nations[w.defenderIso];
                if (!att || !def) return null;
                return (
                  <div
                    key={w.id}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      fontSize: 11.5,
                      color: '#ecd4d4',
                      padding: '3px 0',
                    }}
                  >
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 5, minWidth: 0 }}>
                      <FlagBadge iso2={att.iso2} size={14} />
                      <span>{att.name}</span>
                      <span style={{ color: 'var(--text-muted)', fontSize: 10.5 }}>vs</span>
                      <FlagBadge iso2={def.iso2} size={14} />
                      <span>{def.name}</span>
                    </span>
                    <span className="num" style={{ fontSize: 10.5, color: '#dfa0a0' }}>
                      Fronte {w.attackerProgress > 0 ? '+' : ''}
                      {Math.round(w.attackerProgress)} · {Math.round(w.intensity)}%
                    </span>
                  </div>
                );
              })}
            </div>
          )}

          {/* Bloc & Research Summary */}
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 7 }}>
            <div
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 7,
                padding: '8px 10px',
              }}
            >
              <div style={{ fontSize: 10, color: '#9ea8b3', letterSpacing: '0.04em' }}>BLOCCO</div>
              <div style={{ fontSize: 13, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
                {player.bloc ? BLOC_LABEL[player.bloc] : 'In revisione'}
              </div>
              <div style={{ fontSize: 10.5, color: '#9ea8b3', marginTop: 3 }}>
                {activeTreaties.length} trattati bilaterali attivi
              </div>
            </div>
            <div
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 7,
                padding: '8px 10px',
              }}
            >
              <div style={{ fontSize: 10, color: '#9ea8b3', letterSpacing: '0.04em' }}>RICERCA</div>
              <div style={{ fontSize: 11, color: '#d0d7df', marginTop: 3, lineHeight: 1.45 }}>
                {RESEARCH_NODES.map((node) => {
                  const done = player.researchCompleted?.includes(node.id);
                  const progress = player.researchProgress?.[node.id] ?? 0;
                  return (
                    <div key={node.id}>
                      {node.label}: {done ? 'completata' : `${Math.round(progress)}/${node.threshold}`}
                    </div>
                  );
                })}
              </div>
            </div>
          </div>

          {/* Active Partnerships Summary KPIs */}
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 7 }}>
            <div
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 7,
                padding: '8px 10px',
              }}
            >
              <div style={{ fontSize: 10, color: '#9ea8b3' }}>ACCORDI COMM.</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#7d9cb5' }}>
                {player.tradePartners.length}
              </div>
            </div>
            <div
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 7,
                padding: '8px 10px',
              }}
            >
              <div style={{ fontSize: 10, color: '#9ea8b3' }}>PARTNER ENERGIA</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#c99d50' }}>
                {player.energyPartners.length}
              </div>
            </div>
            <div
              style={{
                background: 'var(--bg-card)',
                border: '1px solid var(--border-subtle)',
                borderRadius: 7,
                padding: '8px 10px',
              }}
            >
              <div style={{ fontSize: 10, color: '#9ea8b3' }}>SANZIONI ATTIVE</div>
              <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#c25d5d' }}>
                {player.sanctionsAgainst.length}
              </div>
            </div>
          </div>

          {/* Search & Filter */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            <div style={{ position: 'relative' }}>
              <Search
                size={14}
                color="#707b87"
                style={{ position: 'absolute', left: 10, top: '50%', transform: 'translateY(-50%)' }}
              />
              <input
                type="text"
                className="search-input"
                placeholder="Cerca una nazione (es. Germania, USA, Cina, Ucraina)..."
                value={query}
                onChange={(e) => setQuery(e.target.value)}
                style={{ paddingLeft: 32 }}
              />
            </div>
            <div style={{ display: 'flex', gap: 5 }}>
              {[
                { id: 'major', label: 'Potenze (45+)' },
                { id: 'allies', label: 'Partner & Alleati' },
                { id: 'rivals', label: 'Tensioni' },
                { id: 'all', label: 'Tutte (~175)' },
              ].map((f) => (
                <button
                  key={f.id}
                  type="button"
                  className={`btn ${filter === f.id ? 'btn-primary' : 'btn-secondary'}`}
                  style={{ flex: 1, justifyContent: 'center', fontSize: 11, padding: '5px 6px' }}
                  onClick={() => setFilter(f.id as typeof filter)}
                >
                  {f.label}
                </button>
              ))}
            </div>
          </div>

          {/* Nations List */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {otherNations.slice(0, 60).map((n) => {
              const rel = Math.round(player.relations[n.isoNum] ?? 0);
              const hasTrade = player.tradePartners.includes(n.isoNum);
              const hasEnergy = player.energyPartners.includes(n.isoNum);
              const isSanctioned = player.sanctionsAgainst.includes(n.isoNum);
              const atWar = player.atWarWith.includes(n.isoNum);
              const nTreaties = treatyCountByPartner[n.isoNum] ?? 0;
              const relColor = atWar
                ? '#c25d5d'
                : rel >= 40
                  ? '#6ea87d'
                  : rel >= 0
                    ? '#9ea8b3'
                    : '#c97272';

              return (
                <div
                  key={n.isoNum}
                  style={{
                    background: 'rgba(22, 28, 35, 0.92)',
                    border: atWar
                      ? '1px solid rgba(194, 93, 93, 0.55)'
                      : '1px solid var(--border-subtle)',
                    borderRadius: 7,
                    padding: '9px 11px',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 6,
                    contain: 'layout style',
                  }}
                >
                  <button
                    type="button"
                    onClick={() => onInspectNation(n.isoNum)}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      width: '100%',
                      textAlign: 'left',
                      cursor: 'pointer',
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 8, minWidth: 0 }}>
                      <FlagBadge iso2={n.iso2} size={18} />
                      <div style={{ minWidth: 0 }}>
                        <div
                          style={{
                            fontSize: 13,
                            fontWeight: 600,
                            color: '#ece7da',
                            whiteSpace: 'nowrap',
                            overflow: 'hidden',
                            textOverflow: 'ellipsis',
                          }}
                        >
                          {n.name}
                        </div>
                        <div className="num" style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                          PIL {formatBillions(n.gdpB)} ·{' '}
                          {n.bloc ? BLOC_LABEL[n.bloc] : n.alliances.join(', ') || n.continent}
                        </div>
                      </div>
                    </div>
                    <div style={{ textAlign: 'right', flexShrink: 0 }}>
                      <div className="num" style={{ fontSize: 13, fontWeight: 700, color: relColor }}>
                        {atWar ? 'IN GUERRA' : `${rel >= 0 ? '+' : ''}${rel}`}
                      </div>
                      <div style={{ display: 'flex', gap: 4, justifyContent: 'flex-end', marginTop: 2 }}>
                        {nTreaties > 0 && (
                          <span
                            className="num"
                            title={`${nTreaties} trattat${nTreaties === 1 ? 'o' : 'i'} bilaterali attivi`}
                            style={{
                              fontSize: 9.5,
                              fontWeight: 700,
                              padding: '0 4px',
                              borderRadius: 3,
                              background: 'rgba(200, 174, 116, 0.18)',
                              color: '#dfd0a6',
                            }}
                          >
                            {nTreaties}T
                          </span>
                        )}
                        {hasTrade && <Handshake size={12} color="#7d9cb5" />}
                        {hasEnergy && <Zap size={12} color="#c99d50" />}
                        {isSanctioned && <ShieldAlert size={12} color="#c25d5d" />}
                      </div>
                    </div>
                  </button>
                  {canGovAct && !atWar && (
                    <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                      <button
                        type="button"
                        className="btn btn-secondary btn-sm"
                        style={{ fontSize: 10.5, padding: '3px 7px' }}
                        onClick={() => onDiplomaticAction(n.isoNum, 'improve')}
                      >
                        Dialogo
                      </button>
                      {!hasTrade && (
                        <button
                          type="button"
                          className="btn btn-secondary btn-sm"
                          style={{ fontSize: 10.5, padding: '3px 7px' }}
                          onClick={() => onDiplomaticAction(n.isoNum, 'trade_deal')}
                        >
                          Accordo
                        </button>
                      )}
                      {!hasEnergy && (
                        <button
                          type="button"
                          className="btn btn-secondary btn-sm"
                          style={{ fontSize: 10.5, padding: '3px 7px' }}
                          onClick={() => onDiplomaticAction(n.isoNum, 'energy_deal')}
                        >
                          Energia
                        </button>
                      )}
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        style={{ fontSize: 10.5, padding: '3px 7px', color: '#c8ae74' }}
                        onClick={() => {
                          setTreatyTargetIso(n.isoNum);
                          setSubTab('treaties');
                        }}
                      >
                        Trattati
                      </button>
                      <button
                        type="button"
                        className="btn btn-ghost btn-sm"
                        style={{ fontSize: 10.5, padding: '3px 7px', color: '#b0c6d8' }}
                        onClick={() => {
                          setSummitTargetIso(n.isoNum);
                          setSubTab('summits');
                        }}
                      >
                        Vertice
                      </button>
                    </div>
                  )}
                </div>
              );
            })}
          </div>
        </div>
      )}

      {/* ====================================================================
          SUBTAB 2: TRATTATI BILATERALI & NEGOZIATORE (Modulo 4)
         ==================================================================== */}
      {subTab === 'treaties' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {!canGovAct && (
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
                <strong>Sei all’opposizione:</strong> puoi esaminare i trattati vigenti e simulare le
                probabilità negoziali, ma solo il Governo può proporre, rinnovare o revocare accordi.
              </span>
            </div>
          )}

          {/* Active Treaty Modifiers Summary */}
          <div className="kpi-grid cols-3">
            <div className="kpi-card">
              <div className="kpi-label">Trattati Attivi</div>
              <div className="kpi-value num" style={{ color: '#dfd0a6', fontSize: 15 }}>
                {treatyModifiers.activeTreatyCount}
              </div>
              <div className="kpi-delta num">
                Spread -{Math.round(treatyModifiers.spreadReductionBps)} bps
              </div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Export & Rete</div>
              <div className="kpi-value num" style={{ color: '#6ea87d', fontSize: 15 }}>
                +{(treatyModifiers.tradeBonus * 100).toFixed(1)}%
              </div>
              <div className="kpi-delta num">
                +{treatyModifiers.energyBonusGW.toFixed(1)} GW energia
              </div>
            </div>
            <div className="kpi-card">
              <div className="kpi-label">Ricerca & Sicurezza</div>
              <div className="kpi-value num" style={{ color: '#7d9cb5', fontSize: 15 }}>
                +{treatyModifiers.researchBonus.toFixed(1)}/m
              </div>
              <div className="kpi-delta num">
                Mil +{treatyModifiers.militaryBonus.toFixed(1)} · CI +{Math.round(treatyModifiers.intelDefenseBonus)}
              </div>
            </div>
          </div>

          {/* Active Bilateral Treaties List */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            <div className="section-header" style={{ marginBottom: 2 }}>
              <span className="section-title">
                <FileCheck2 size={13} color="#c8ae74" /> Trattati Bilaterali in Vigore ({activeTreaties.length})
              </span>
              <span className="num" style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                CP disponibili: {Math.round(player.politicalCapital)}
              </span>
            </div>

            {activeTreaties.length === 0 ? (
              <div
                style={{
                  padding: '12px 13px',
                  borderRadius: 7,
                  background: 'rgba(20, 25, 32, 0.85)',
                  border: '1px solid var(--border-subtle)',
                  fontSize: 12,
                  color: '#9ea8b3',
                }}
              >
                Nessun trattato bilaterale dettagliato attivo al momento. Usa il negoziatore qui sotto
                per siglare la tua prima intesa strategica.
              </div>
            ) : (
              activeTreaties.map((t: DiplomaticTreaty) => {
                const partnerIso = t.signatoryA === player.isoNum ? t.signatoryB : t.signatoryA;
                const partner = effectiveWorld.nations[partnerIso];
                if (!partner) return null;
                const meta = TREATY_CATALOG[t.type];
                const daysLeft = Math.max(0, t.expiresDay - effectiveWorld.day);
                const isExpiring = daysLeft <= 120;
                const renewCp = Math.max(5, Math.round(meta.politicalCost * 0.6));
                const renewCash = Math.round(meta.treasuryCostB * 50) / 100;
                const atWarWithPartner = player.atWarWith.includes(partnerIso);
                const canRenew =
                  canGovAct &&
                  !atWarWithPartner &&
                  player.politicalCapital >= renewCp &&
                  (renewCash <= 0 || player.treasuryB - renewCash >= -30);

                return (
                  <div
                    key={t.id}
                    className={`treaty-card ${isExpiring ? 'is-expiring' : 'is-active'}`}
                  >
                    <div className="treaty-card-header">
                      <button
                        type="button"
                        onClick={() => onInspectNation(partnerIso)}
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 8,
                          minWidth: 0,
                          textAlign: 'left',
                        }}
                      >
                        <FlagBadge iso2={partner.iso2} size={20} />
                        <div style={{ minWidth: 0 }}>
                          <div
                            style={{
                              fontSize: 12.5,
                              fontWeight: 700,
                              color: '#ece7da',
                              whiteSpace: 'nowrap',
                              overflow: 'hidden',
                              textOverflow: 'ellipsis',
                            }}
                            title={t.title}
                          >
                            {t.title}
                          </div>
                          <div
                            style={{
                              display: 'flex',
                              alignItems: 'center',
                              gap: 6,
                              marginTop: 2,
                              flexWrap: 'wrap',
                            }}
                          >
                            <span
                              style={{
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: 4,
                                fontSize: 10,
                                fontWeight: 700,
                                color: '#dfd0a6',
                              }}
                            >
                              {renderTreatyIcon(t.type, 11)}
                              {meta.shortLabel}
                            </span>
                            <span
                              className="num"
                              style={{
                                fontSize: 9.5,
                                fontWeight: 700,
                                padding: '1px 5px',
                                borderRadius: 3,
                                background: 'rgba(200, 174, 116, 0.16)',
                                color: '#dfd0a6',
                              }}
                            >
                              Liv. {t.level}
                            </span>
                            <span style={{ fontSize: 10, color: '#9ea8b3' }}>{partner.name}</span>
                          </div>
                        </div>
                      </button>

                      <div style={{ textAlign: 'right', flexShrink: 0 }}>
                        <div
                          className="num"
                          style={{
                            fontSize: 11,
                            fontWeight: 700,
                            color: isExpiring ? '#dec084' : '#a6cfb0',
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: 4,
                          }}
                        >
                          <Clock size={11} />
                          {daysLeft} gg
                        </div>
                        <div className="num" style={{ fontSize: 9.5, color: '#707b87' }}>
                          fino {formatSimDate(t.expiresDay)}
                        </div>
                      </div>
                    </div>

                    <div
                      style={{
                        fontSize: 11,
                        color: '#c6cfd8',
                        lineHeight: 1.4,
                        padding: '5px 8px',
                        borderRadius: 5,
                        background: 'rgba(13, 17, 22, 0.72)',
                        border: '1px solid rgba(154, 165, 177, 0.12)',
                      }}
                    >
                      {t.monthlyBonusSummary}
                    </div>

                    <div className="treaty-card-actions">
                      <button
                        type="button"
                        className="btn btn-secondary btn-sm"
                        disabled={!canRenew}
                        onClick={() => onRenewTreaty(t.id)}
                        title={`Estende la durata di +${meta.durationDays} gg${
                          t.level < 3 ? ' (può salire di livello con alte relazioni)' : ''
                        } · Costo: ${renewCp} CP${renewCash > 0 ? ` + ${formatBillions(renewCash)}` : ''}`}
                      >
                        <RefreshCw size={11} color="#c8ae74" />
                        Rinnova ({renewCp} CP{renewCash > 0 ? ` · ${formatBillions(renewCash)}` : ''})
                      </button>
                      <button
                        type="button"
                        className="btn btn-danger btn-sm"
                        disabled={!canGovAct}
                        onClick={() => onRevokeTreaty(t.id)}
                        title="Revoca unilateralmente il trattato (-10/-15 relazioni con il partner)"
                      >
                        <Trash2 size={11} />
                        Revoca
                      </button>
                    </div>
                  </div>
                );
              })
            )}
          </div>

          {/* Negotiate New Treaty Builder */}
          <div
            style={{
              background: 'rgba(20, 25, 32, 0.94)',
              border: '1px solid var(--border-strong)',
              borderRadius: 8,
              padding: '11px 12px',
              display: 'flex',
              flexDirection: 'column',
              gap: 10,
            }}
          >
            <div className="section-header" style={{ marginBottom: 0 }}>
              <span className="section-title" style={{ color: '#dfd0a6' }}>
                <Handshake size={13} color="#c8ae74" /> Negozia Nuovo Trattato Bilaterale
              </span>
              {treatyTargetIso && effectiveWorld.nations[treatyTargetIso] && (
                <button
                  type="button"
                  className="btn btn-ghost btn-sm"
                  style={{ padding: '2px 6px', fontSize: 10.5, color: '#c8ae74' }}
                  onClick={() => onInspectNation(treatyTargetIso)}
                >
                  Scheda Paese →
                </button>
              )}
            </div>

            {/* Target Nation Selector */}
            <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
              <label
                htmlFor="treaty-partner-select"
                style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', color: '#9ea8b3' }}
              >
                Nazione Partner
              </label>
              <select
                id="treaty-partner-select"
                className="select"
                value={treatyTargetIso}
                onChange={(e) => setTreatyTargetIso(e.target.value)}
              >
                {selectablePartners.map((n) => {
                  const rel = Math.round(player.relations[n.isoNum] ?? 0);
                  const relStr = `${rel >= 0 ? '+' : ''}${rel}`;
                  const warTag = player.atWarWith.includes(n.isoNum) ? ' [GUERRA]' : '';
                  return (
                    <option key={n.isoNum} value={n.isoNum}>
                      {n.name} ({relStr}){n.alliances.length ? ` · ${n.alliances.join('/')}` : ''}
                      {warTag}
                    </option>
                  );
                })}
              </select>
            </div>

            {/* 6 Treaty Type Selector Grid */}
            <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
              <div style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', color: '#9ea8b3' }}>
                Tipologia di Trattato (6 Protocolli)
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: 6 }}>
                {TREATY_ORDER.map((tType) => {
                  const meta = TREATY_CATALOG[tType];
                  const isSelected = selectedTreatyType === tType;
                  const alreadySigned = activeTreatyTypesWithSelectedTarget.has(tType);
                  return (
                    <button
                      key={tType}
                      type="button"
                      onClick={() => setSelectedTreatyType(tType)}
                      style={{
                        textAlign: 'left',
                        padding: '7px 9px',
                        borderRadius: 6,
                        background: isSelected
                          ? 'rgba(200, 174, 116, 0.16)'
                          : 'rgba(14, 18, 23, 0.85)',
                        border: isSelected
                          ? '1px solid rgba(200, 174, 116, 0.62)'
                          : '1px solid var(--border-subtle)',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 3,
                        minWidth: 0,
                      }}
                    >
                      <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 4 }}>
                        <span
                          style={{
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: 5,
                            fontSize: 11,
                            fontWeight: 700,
                            color: isSelected ? '#f3ead3' : '#d5dce3',
                            minWidth: 0,
                          }}
                        >
                          {renderTreatyIcon(tType, 12)}
                          <span style={{ overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap' }}>
                            {meta.shortLabel}
                          </span>
                        </span>
                        {alreadySigned && (
                          <span
                            style={{
                              fontSize: 9,
                              fontWeight: 800,
                              padding: '1px 4px',
                              borderRadius: 3,
                              background: 'rgba(110, 168, 125, 0.22)',
                              color: '#a6cfb0',
                              flexShrink: 0,
                            }}
                          >
                            ATTIVO
                          </span>
                        )}
                      </div>
                      <div className="num" style={{ fontSize: 9.5, color: '#9ea8b3' }}>
                        {meta.politicalCost} CP
                        {meta.treasuryCostB > 0 ? ` · ${formatBillions(meta.treasuryCostB)}` : ''} ·{' '}
                        {Math.round(meta.durationDays / 30)} mesi
                      </div>
                    </button>
                  );
                })}
              </div>
            </div>

            {/* Live Acceptance Evaluation Box */}
            {treatyEvaluation && (
              <div
                style={{
                  background: 'rgba(14, 18, 23, 0.9)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: 7,
                  padding: '10px 11px',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 8,
                }}
              >
                <div>
                  <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                    {selectedTreatyMeta.label}
                  </div>
                  <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 2, lineHeight: 1.4 }}>
                    {selectedTreatyMeta.description}
                  </div>
                  <div
                    style={{
                      fontSize: 10.5,
                      color: '#dfd0a6',
                      marginTop: 5,
                      padding: '4px 7px',
                      borderRadius: 4,
                      background: 'rgba(200, 174, 116, 0.08)',
                      border: '1px solid rgba(200, 174, 116, 0.2)',
                    }}
                  >
                    <strong>Benefici:</strong> {selectedTreatyMeta.monthlyBonusSummary}
                  </div>
                </div>

                {/* Negotiating Counterparts Mini-Row */}
                {(treatyEvaluation.hostOfficial || treatyEvaluation.guestOfficial) && (
                  <div
                    style={{
                      display: 'grid',
                      gridTemplateColumns: '1fr 1fr',
                      gap: 6,
                      fontSize: 10.5,
                      color: '#b8c2cc',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 6,
                        padding: '4px 6px',
                        borderRadius: 5,
                        background: 'rgba(22, 28, 35, 0.85)',
                      }}
                    >
                      {treatyEvaluation.hostOfficial && (
                        <PoliticianPortrait
                          politician={treatyEvaluation.hostOfficial}
                          iso2={player.iso2}
                          size={24}
                          rounded={3}
                        />
                      )}
                      <div style={{ minWidth: 0 }}>
                        <div style={{ fontSize: 9, color: '#c8ae74', textTransform: 'uppercase' }}>
                          Tuo Negoziatore
                        </div>
                        <div style={{ fontWeight: 600, color: '#ece7da', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                          {treatyEvaluation.hostOfficial
                            ? `${treatyEvaluation.hostOfficial.firstName} ${treatyEvaluation.hostOfficial.lastName}`
                            : 'Dicastero Vacante'}
                        </div>
                      </div>
                    </div>
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 6,
                        padding: '4px 6px',
                        borderRadius: 5,
                        background: 'rgba(22, 28, 35, 0.85)',
                      }}
                    >
                      {treatyEvaluation.guestOfficial && effectiveWorld.nations[treatyTargetIso] && (
                        <PoliticianPortrait
                          politician={treatyEvaluation.guestOfficial}
                          iso2={effectiveWorld.nations[treatyTargetIso].iso2}
                          size={24}
                          rounded={3}
                        />
                      )}
                      <div style={{ minWidth: 0 }}>
                        <div style={{ fontSize: 9, color: '#7d9cb5', textTransform: 'uppercase' }}>
                          Controparte
                        </div>
                        <div style={{ fontWeight: 600, color: '#ece7da', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                          {treatyEvaluation.guestOfficial
                            ? `${treatyEvaluation.guestOfficial.firstName} ${treatyEvaluation.guestOfficial.lastName}`
                            : 'Delegazione'}
                        </div>
                      </div>
                    </div>
                  </div>
                )}

                {/* Live Probability Meter */}
                <div>
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline', marginBottom: 4 }}>
                    <span style={{ fontSize: 11, fontWeight: 700, color: '#c4cdd6' }}>
                      Probabilità di Accettazione
                    </span>
                    <span
                      className="num"
                      style={{
                        fontSize: 14,
                        fontWeight: 800,
                        color: acceptanceColor(treatyEvaluation.probabilityPct),
                      }}
                    >
                      {treatyEvaluation.probabilityPct}%
                    </span>
                  </div>
                  <div className="progress-track">
                    <div
                      className={`progress-fill ${acceptanceBarClass(treatyEvaluation.probabilityPct)}`}
                      style={{ width: `${Math.max(3, Math.min(100, treatyEvaluation.probabilityPct))}%` }}
                    />
                  </div>
                </div>

                {/* Diplomatic Reasons Breakdown */}
                {treatyEvaluation.reasons.length > 0 && (
                  <div style={{ display: 'flex', flexDirection: 'column', gap: 3 }}>
                    {treatyEvaluation.reasons.map((r, idx) => (
                      <div
                        key={`${r.label}-${idx}`}
                        style={{
                          display: 'flex',
                          justifyContent: 'space-between',
                          alignItems: 'center',
                          fontSize: 10.5,
                          color: '#b8c2cc',
                        }}
                      >
                        <span>• {r.label}</span>
                        <span
                          className="num"
                          style={{
                            fontWeight: 700,
                            color: r.delta > 0 ? '#74a882' : r.delta < 0 ? '#c25d5d' : '#9ea8b3',
                          }}
                        >
                          {r.delta > 0 ? `+${r.delta}` : r.delta}
                        </span>
                      </div>
                    ))}
                  </div>
                )}

                {/* Blocker Warning */}
                {treatyEvaluation.blocker && (
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      gap: 6,
                      padding: '6px 8px',
                      borderRadius: 5,
                      background: 'rgba(194, 93, 93, 0.16)',
                      border: '1px solid rgba(194, 93, 93, 0.42)',
                      color: '#f0b8b8',
                      fontSize: 11,
                      fontWeight: 600,
                    }}
                  >
                    <AlertTriangle size={13} style={{ flexShrink: 0 }} />
                    <span>{treatyEvaluation.blocker}</span>
                  </div>
                )}

                <button
                  type="button"
                  className="btn btn-primary btn-block"
                  disabled={!canGovAct || !treatyEvaluation.canPropose}
                  onClick={() => onProposeTreaty(treatyTargetIso, selectedTreatyType)}
                >
                  <FileCheck2 size={14} />
                  Proponi Trattato ({treatyEvaluation.politicalCost} CP
                  {treatyEvaluation.treasuryCostB > 0
                    ? ` · ${formatBillions(treatyEvaluation.treasuryCostB)}`
                    : ''}
                  )
                </button>
              </div>
            )}
          </div>
        </div>
      )}

      {/* ====================================================================
          SUBTAB 3: VERTICI & SCAMBI TRA FUNZIONARI + PROPOSTE IA (Modulo 4)
         ==================================================================== */}
      {subTab === 'summits' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {!canGovAct && (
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
                <strong>Sei all’opposizione:</strong> puoi leggere le proposte estere e lo storico dei
                vertici, ma solo il Governo in carica può rispondere o convocare delegazioni ufficiali.
              </span>
            </div>
          )}

          {/* 1. Proposte Diplomatiche in Arrivo */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            <div className="section-header" style={{ marginBottom: 0 }}>
              <span className="section-title" style={{ color: '#dfd0a6' }}>
                <Inbox size={13} color="#c99d50" /> Proposte Diplomatiche in Arrivo ({incomingProposals.length})
              </span>
            </div>

            {incomingProposals.length === 0 ? (
              <div
                style={{
                  padding: '10px 12px',
                  borderRadius: 7,
                  background: 'rgba(20, 25, 32, 0.85)',
                  border: '1px solid var(--border-subtle)',
                  fontSize: 11.5,
                  color: '#9ea8b3',
                }}
              >
                Nessuna proposta diplomatica estera in attesa. Le cancellerie alleate e partner
                invieranno nuove offerte di trattato, vertice o cooperazione durante la simulazione.
              </div>
            ) : (
              incomingProposals.map((p: DiplomaticProposal) => {
                const sender = effectiveWorld.nations[p.fromIso];
                if (!sender) return null;
                const daysLeft = Math.max(0, p.expiresDay - effectiveWorld.day);
                return (
                  <div key={p.id} className="proposal-card">
                    <div className="proposal-card-header">
                      <button
                        type="button"
                        onClick={() => onInspectNation(sender.isoNum)}
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 8,
                          minWidth: 0,
                          textAlign: 'left',
                        }}
                      >
                        <FlagBadge iso2={sender.iso2} size={20} />
                        <div style={{ minWidth: 0 }}>
                          <div style={{ fontSize: 12.5, fontWeight: 700, color: '#ece7da' }}>
                            {p.title}
                          </div>
                          <div style={{ fontSize: 10.5, color: '#c8ae74' }}>
                            {sender.name} · {p.proposerOfficialName}
                            {p.proposerOfficialRole ? ` (${p.proposerOfficialRole})` : ''}
                          </div>
                        </div>
                      </button>

                      <div style={{ textAlign: 'right', flexShrink: 0 }}>
                        <span
                          style={{
                            fontSize: 9.5,
                            fontWeight: 700,
                            padding: '2px 6px',
                            borderRadius: 4,
                            background: 'rgba(201, 157, 80, 0.16)',
                            border: '1px solid rgba(201, 157, 80, 0.42)',
                            color: '#dec084',
                          }}
                        >
                          {PROPOSAL_KIND_LABEL[p.kind]}
                        </span>
                        <div className="num" style={{ fontSize: 9.5, color: '#9ea8b3', marginTop: 3 }}>
                          Scade tra {daysLeft} gg
                        </div>
                      </div>
                    </div>

                    <div style={{ fontSize: 11.5, color: '#d0d7df', lineHeight: 1.45 }}>
                      {p.message}
                    </div>

                    <div
                      style={{
                        fontSize: 10.5,
                        color: '#a6cfb0',
                        padding: '5px 8px',
                        borderRadius: 5,
                        background: 'rgba(13, 17, 22, 0.78)',
                        border: '1px solid rgba(110, 168, 125, 0.25)',
                      }}
                    >
                      <strong>Effetti:</strong> {p.effectsPreview}
                    </div>

                    <div className="proposal-card-actions">
                      <button
                        type="button"
                        className="btn btn-danger btn-sm"
                        disabled={!canGovAct}
                        onClick={() => onRespondProposal(p.id, false)}
                      >
                        <X size={12} /> Rifiuta
                      </button>
                      <button
                        type="button"
                        className="btn btn-emerald btn-sm"
                        disabled={!canGovAct}
                        onClick={() => onRespondProposal(p.id, true)}
                      >
                        <Check size={12} /> Accetta Proposta
                      </button>
                    </div>
                  </div>
                );
              })
            )}
          </div>

          {/* 2. Convoca Vertice / Scambio Diretto tra Funzionari */}
          <div className="summit-versus-card">
            <div className="section-header" style={{ marginBottom: 0 }}>
              <span className="section-title" style={{ color: '#dfd0a6' }}>
                <Briefcase size={13} color="#c8ae74" /> Convoca Vertice tra Funzionari
              </span>
              {summitTargetNation && (
                <span
                  className="num"
                  style={{
                    fontSize: 10.5,
                    fontWeight: 700,
                    color: summitAtWar
                      ? '#c25d5d'
                      : summitRel >= 35
                        ? '#6ea87d'
                        : summitRel < -10
                          ? '#c97272'
                          : '#c4cdd6',
                  }}
                >
                  {summitAtWar
                    ? 'IN GUERRA'
                    : `Relazioni ${summitRel >= 0 ? '+' : ''}${summitRel}`}
                </span>
              )}
            </div>

            {/* Partner Selector */}
            <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
              <label
                htmlFor="summit-partner-select"
                style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', color: '#9ea8b3' }}
              >
                Delegazione Partner
              </label>
              <select
                id="summit-partner-select"
                className="select"
                value={summitTargetIso}
                onChange={(e) => setSummitTargetIso(e.target.value)}
              >
                {selectablePartners.map((n) => {
                  const rel = Math.round(player.relations[n.isoNum] ?? 0);
                  return (
                    <option key={n.isoNum} value={n.isoNum}>
                      {n.name} ({rel >= 0 ? '+' : ''}
                      {rel}){n.alliances.length ? ` · ${n.alliances.join('/')}` : ''}
                    </option>
                  );
                })}
              </select>
            </div>

            {/* 6 Official Tracks Selector */}
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, minmax(0, 1fr))', gap: 5 }}>
              {SUMMIT_TRACK_ORDER.map((track) => {
                const tMeta = SUMMIT_TRACKS[track];
                const isSelected = selectedTrack === track;
                const cd = summitTargetIso
                  ? getSummitCooldownRemaining(effectiveWorld, summitTargetIso, track)
                  : 0;
                return (
                  <button
                    key={track}
                    type="button"
                    onClick={() => setSelectedTrack(track)}
                    style={{
                      display: 'flex',
                      flexDirection: 'column',
                      alignItems: 'center',
                      justifyContent: 'center',
                      gap: 3,
                      padding: '6px 5px',
                      borderRadius: 5,
                      background: isSelected
                        ? 'rgba(200, 174, 116, 0.18)'
                        : 'rgba(14, 18, 23, 0.86)',
                      border: isSelected
                        ? '1px solid rgba(200, 174, 116, 0.62)'
                        : '1px solid var(--border-subtle)',
                      color: isSelected ? '#f3ead3' : '#b8c2cc',
                    }}
                  >
                    <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, fontSize: 10.5, fontWeight: 700 }}>
                      {renderTrackIcon(track, 12)}
                      <span>{tMeta.shortLabel}</span>
                    </span>
                    <span className="num" style={{ fontSize: 9, color: cd > 0 ? '#dec084' : '#8a96a3' }}>
                      {cd > 0 ? `Ricarica ${cd}g` : `${tMeta.politicalCost} CP`}
                    </span>
                  </button>
                );
              })}
            </div>

            {/* Side-by-Side Real HOI4 Oil-Painted Portraits */}
            {summitTargetNation && (
              <div className="summit-versus-grid">
                <OfficialSlotCard
                  sideLabel={player.name}
                  nation={player}
                  official={hostSummitOfficial}
                  track={selectedTrack}
                  isPlayerSide
                />

                <div style={{ display: 'flex', flexDirection: 'column', alignItems: 'center', gap: 4 }}>
                  <div className="summit-vs-badge" title={selectedTrackMeta.label}>
                    {renderTrackIcon(selectedTrack, 13)}
                  </div>
                  <span style={{ fontSize: 9, fontWeight: 700, color: '#9ea8b3', textTransform: 'uppercase' }}>
                    Bilaterale
                  </span>
                </div>

                <OfficialSlotCard
                  sideLabel={summitTargetNation.name}
                  nation={summitTargetNation}
                  official={guestSummitOfficial}
                  track={selectedTrack}
                  isPlayerSide={false}
                />
              </div>
            )}

            {/* Track Details, Expected Gains, Cooldown & CTA */}
            <div
              style={{
                background: 'rgba(13, 17, 22, 0.85)',
                border: '1px solid rgba(154, 165, 177, 0.16)',
                borderRadius: 6,
                padding: '8px 10px',
                display: 'flex',
                flexDirection: 'column',
                gap: 6,
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 6 }}>
                <span style={{ fontSize: 11.5, fontWeight: 700, color: '#ece7da' }}>
                  {selectedTrackMeta.label}
                </span>
                <span
                  className="num"
                  style={{
                    fontSize: 10,
                    fontWeight: 700,
                    color: selectedTrackCooldown > 0 ? '#dec084' : '#a6cfb0',
                  }}
                >
                  {selectedTrackCooldown > 0
                    ? `Disponibile tra ${selectedTrackCooldown} gg`
                    : `Ricarica ${selectedTrackMeta.cooldownDays} gg`}
                </span>
              </div>
              <div style={{ fontSize: 11, color: '#9ea8b3', lineHeight: 1.4 }}>
                {selectedTrackMeta.description}
              </div>
              <div style={{ fontSize: 10.5, color: '#dfd0a6', lineHeight: 1.4 }}>
                <strong>Esiti attesi:</strong> {selectedTrackMeta.effectsPreview}
              </div>
            </div>

            {summitAtWar && summitTargetNation && (
              <div
                style={{
                  fontSize: 11,
                  color: '#f0b8b8',
                  padding: '6px 8px',
                  borderRadius: 5,
                  background: 'rgba(194, 93, 93, 0.16)',
                  border: '1px solid rgba(194, 93, 93, 0.42)',
                }}
              >
                Impossibile convocare un vertice bilaterale con {summitTargetNation.name} mentre è in
                corso uno stato di guerra.
              </div>
            )}

            <button
              type="button"
              className="btn btn-primary btn-block"
              disabled={!canLaunchSummit}
              onClick={() => {
                if (summitTargetIso) {
                  onHoldSummit(summitTargetIso, selectedTrack);
                }
              }}
            >
              <Award size={14} />
              Avvia Vertice Bilaterale ({selectedTrackMeta.politicalCost} CP
              {selectedTrackMeta.treasuryCostB > 0
                ? ` · ${formatBillions(selectedTrackMeta.treasuryCostB)}`
                : ''}
              )
            </button>
          </div>

          {/* 3. Storico Vertici & Delegazioni */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            <div className="section-header" style={{ marginBottom: 0 }}>
              <span className="section-title">
                <History size={13} color="#c8ae74" /> Storico Vertici & Delegazioni ({exchangesFeed.length})
              </span>
            </div>

            {exchangesFeed.length === 0 ? (
              <div
                style={{
                  padding: '10px 12px',
                  borderRadius: 7,
                  background: 'rgba(20, 25, 32, 0.85)',
                  border: '1px solid var(--border-subtle)',
                  fontSize: 11.5,
                  color: '#9ea8b3',
                }}
              >
                Nessun vertice bilaterale registrato finora. Convoca un incontro qui sopra per aprire
                un canale diretto tra i tuoi ministri e le controparti estere.
              </div>
            ) : (
              exchangesFeed.map((ex) => {
                const host = effectiveWorld.nations[ex.hostIso];
                const guest = effectiveWorld.nations[ex.guestIso];
                const outMeta = OUTCOME_STYLE[ex.outcome];
                const trackMeta = SUMMIT_TRACKS[ex.track];

                return (
                  <div
                    key={ex.id}
                    style={{
                      background: 'rgba(20, 25, 32, 0.92)',
                      border: '1px solid var(--border-subtle)',
                      borderLeft: `3px solid ${outMeta.border}`,
                      borderRadius: 7,
                      padding: '9px 11px',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: 5,
                      contain: 'layout style',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center',
                        gap: 6,
                        flexWrap: 'wrap',
                      }}
                    >
                      <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
                        {host && <FlagBadge iso2={host.iso2} size={14} />}
                        <span style={{ fontSize: 10.5, fontWeight: 700, color: '#ece7da' }}>
                          {ex.hostOfficialName}
                        </span>
                        <span style={{ fontSize: 10, color: '#707b87' }}>↔</span>
                        {guest && <FlagBadge iso2={guest.iso2} size={14} />}
                        <span style={{ fontSize: 10.5, fontWeight: 700, color: '#ece7da' }}>
                          {ex.guestOfficialName}
                        </span>
                      </div>

                      <span
                        style={{
                          fontSize: 9.5,
                          fontWeight: 700,
                          padding: '1px 6px',
                          borderRadius: 4,
                          background: outMeta.bg,
                          border: `1px solid ${outMeta.border}`,
                          color: outMeta.color,
                        }}
                      >
                        {outMeta.label}
                      </span>
                    </div>

                    <div style={{ fontSize: 11.5, fontWeight: 600, color: '#e6e1d3' }}>
                      {ex.headline}
                    </div>

                    <div
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center',
                        gap: 8,
                        flexWrap: 'wrap',
                        fontSize: 10.5,
                      }}
                    >
                      <span style={{ color: '#a6cfb0' }}>{ex.effectsSummary}</span>
                      <span className="num" style={{ color: '#707b87', fontSize: 10 }}>
                        {trackMeta.shortLabel} · {ex.dateStr}
                      </span>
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

export const DiplomacyPanel = React.memo(DiplomacyPanelInner);
DiplomacyPanel.displayName = 'DiplomacyPanel';
