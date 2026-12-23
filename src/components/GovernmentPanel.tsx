import React, { useCallback, useEffect, useMemo, useState } from 'react';
import { createPortal } from 'react-dom';
import {
  AlertTriangle,
  Award,
  Briefcase,
  Clock,
  Crown,
  Eye,
  FileText,
  Globe2,
  HeartPulse,
  Landmark,
  MapPin,
  RefreshCw,
  Scale,
  ScrollText,
  Search,
  Shield,
  ShieldAlert,
  Sparkles,
  UserCheck,
  UserMinus,
  UserPlus,
  Users,
  X,
  Zap,
} from 'lucide-react';
import {
  CabinetDirectiveId,
  CabinetModifiers,
  MinistryId,
  Nation,
  Politician,
  PoliticianTraitId,
  WorldState,
} from '../engine/types';
import {
  MINISTRY_META,
  MINISTRY_ORDER,
  TRAIT_META,
  ensureNationPoliticians,
  getCabinetMap,
} from '../data/politicians';
import { CABINET_DIRECTIVES, computeCabinetModifiers } from '../engine/cabinet';
import { PoliticianPortrait } from './PoliticianPortrait';
import { FlagBadge } from './FlagBadge';

export interface GovernmentPanelProps {
  world: WorldState;
  nation: Nation;
  onAppointMinister: (ministryId: MinistryId, politicianId: string) => void;
  onDismissMinister: (ministryId: MinistryId) => void;
  onRecruitTechnocrat: (preferredMinistry?: MinistryId) => void;
  onExecuteDirective: (directiveId: CabinetDirectiveId) => void;
  onResolveScandal: (
    politicianId: string,
    choice: 'dismiss' | 'defend' | 'inquiry'
  ) => void;
}

type GovTab = 'cabinet' | 'directives' | 'archive';
type ArchiveFilter = 'all' | 'government' | 'opposition' | 'technocrat';

/* ============================================================================
   Visual & Formatting Helpers (HOI4 War-Room Palette)
   ============================================================================ */

function renderMinistryIcon(ministryId: MinistryId, size = 14): React.ReactNode {
  switch (ministryId) {
    case 'head_of_government':
      return <Crown size={size} color="#c8ae74" />;
    case 'economy':
      return <Landmark size={size} color="#c8ae74" />;
    case 'foreign':
      return <Globe2 size={size} color="#7d9cb5" />;
    case 'defense':
      return <Shield size={size} color="#9588a8" />;
    case 'interior':
      return <ShieldAlert size={size} color="#c99d50" />;
    case 'energy':
      return <Zap size={size} color="#c99d50" />;
    case 'health':
      return <HeartPulse size={size} color="#c25d5d" />;
    case 'justice':
      return <Scale size={size} color="#7d9cb5" />;
    case 'intelligence':
      return <Eye size={size} color="#9588a8" />;
  }
}

function statColor(value: number, neutral = false): string {
  if (neutral) return '#7d9cb5';
  if (value >= 75) return '#6ea87d';
  if (value >= 52) return '#c8ae74';
  if (value >= 35) return '#c99d50';
  return '#c25d5d';
}

function deltaTone(val: number, invert = false): string {
  if (Math.abs(val) < 0.005) return '#b4bfcb';
  const positiveIsGood = invert ? val < 0 : val > 0;
  return positiveIsGood ? '#84c294' : '#e07b7b';
}

function getTraitStyle(tone: 'positive' | 'mixed' | 'negative'): {
  bg: string;
  border: string;
  color: string;
  label: string;
} {
  if (tone === 'positive') {
    return {
      bg: 'rgba(110, 168, 125, 0.14)',
      border: 'rgba(110, 168, 125, 0.36)',
      color: '#a6cfb0',
      label: 'Positivo',
    };
  }
  if (tone === 'negative') {
    return {
      bg: 'rgba(194, 93, 93, 0.16)',
      border: 'rgba(194, 93, 93, 0.42)',
      color: '#dfa0a0',
      label: 'Critico',
    };
  }
  return {
    bg: 'rgba(201, 157, 80, 0.14)',
    border: 'rgba(201, 157, 80, 0.38)',
    color: '#dec084',
    label: 'Misto',
  };
}

function formatSigned(val: number, decimals = 1, suffix = ''): string {
  const rounded = Number(val.toFixed(decimals));
  const sign = rounded > 0 ? '+' : '';
  return `${sign}${rounded.toFixed(decimals)}${suffix}`;
}

interface PartyResolution {
  name: string;
  shortName: string;
  color: string;
  kind: 'coalition' | 'opposition' | 'technocrat';
  fitLabel: string;
}

/* ============================================================================
   Reusable Sub-Components
   ============================================================================ */

const TraitPill: React.FC<{ traitId: PoliticianTraitId; compact?: boolean }> = React.memo(({
  traitId,
  compact = false,
}) => {
  const meta = TRAIT_META[traitId];
  if (!meta) return null;
  const st = getTraitStyle(meta.tone);
  return (
    <span
      title={`${meta.label}: ${meta.description} (${meta.effectsSummary})`}
      style={{
        display: 'inline-flex',
        alignItems: 'center',
        padding: compact ? '1px 6px' : '2px 7px',
        borderRadius: 4,
        fontSize: compact ? 10 : 10.5,
        fontWeight: 600,
        background: st.bg,
        border: `1px solid ${st.border}`,
        color: st.color,
        whiteSpace: 'nowrap',
        lineHeight: 1.35,
      }}
    >
      {meta.label}
    </span>
  );
});

const MiniStatBar: React.FC<{
  label: string;
  value: number;
  neutral?: boolean;
}> = React.memo(({ label, value, neutral = false }) => {
  const v = Math.max(0, Math.min(100, Math.round(value)));
  const color = statColor(v, neutral);
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
      <div
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'baseline',
          fontSize: 10,
          lineHeight: 1.15,
        }}
      >
        <span style={{ color: '#9ea8b3', letterSpacing: '0.02em' }}>{label}</span>
        <span className="num" style={{ color, fontWeight: 700 }}>
          {v}
        </span>
      </div>
      <div
        style={{
          height: 4,
          borderRadius: 2,
          background: 'rgba(14, 18, 23, 0.92)',
          border: '1px solid rgba(154, 165, 177, 0.14)',
          overflow: 'hidden',
        }}
      >
        <div
          style={{
            width: `${v}%`,
            height: '100%',
            background: color,
            transition: 'width 240ms ease',
          }}
        />
      </div>
    </div>
  );
});

const DossierStatRow: React.FC<{
  label: string;
  value: number;
  hint: string;
  neutral?: boolean;
}> = React.memo(({ label, value, hint, neutral = false }) => {
  const v = Math.max(0, Math.min(100, Math.round(value)));
  const color = statColor(v, neutral);
  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 4 }}>
      <div
        style={{
          display: 'flex',
          justifyContent: 'space-between',
          alignItems: 'baseline',
          gap: 8,
        }}
      >
        <div style={{ display: 'flex', alignItems: 'baseline', gap: 6 }}>
          <span style={{ fontSize: 12, fontWeight: 600, color: '#ece7da' }}>
            {label}
          </span>
          <span style={{ fontSize: 11, color: 'var(--text-muted)' }}>{hint}</span>
        </div>
        <span className="num" style={{ fontSize: 12.5, fontWeight: 700, color }}>
          {v}
          <span style={{ fontSize: 10, color: 'var(--text-muted)' }}>/100</span>
        </span>
      </div>
      <div
        style={{
          height: 7,
          borderRadius: 3,
          background: 'rgba(13, 17, 22, 0.96)',
          border: '1px solid rgba(154, 165, 177, 0.16)',
          overflow: 'hidden',
        }}
      >
        <div
          style={{
            width: `${v}%`,
            height: '100%',
            borderRadius: 2,
            background: `linear-gradient(90deg, ${color}aa, ${color})`,
            transition: 'width 260ms ease',
          }}
        />
      </div>
    </div>
  );
});

/* ============================================================================
   Main GovernmentPanel Component
   ============================================================================ */

const GovernmentPanelInner: React.FC<GovernmentPanelProps> = ({
  world,
  nation,
  onAppointMinister,
  onDismissMinister,
  onRecruitTechnocrat,
  onExecuteDirective,
  onResolveScandal,
}) => {
  const [activeTab, setActiveTab] = useState<GovTab>('cabinet');
  const [archiveFilter, setArchiveFilter] = useState<ArchiveFilter>('all');
  const [archiveSearch, setArchiveSearch] = useState<string>('');
  const [recruitMinistry, setRecruitMinistry] = useState<MinistryId | ''>('');

  // Modal states
  const [dossierPoliticianId, setDossierPoliticianId] = useState<string | null>(null);
  const [appointMinistryId, setAppointMinistryId] = useState<MinistryId | null>(null);
  const [candidateSearch, setCandidateSearch] = useState<string>('');
  const [dossierQuickMinistry, setDossierQuickMinistry] = useState<MinistryId>('economy');

  const isGov = world.playerRole === 'government';

  // Ensure roster & compute live cabinet data
  const roster = useMemo(() => ensureNationPoliticians(nation), [nation]);
  const cabinetMap = useMemo(() => getCabinetMap(nation), [nation]);
  const modifiers: CabinetModifiers = useMemo(
    () => computeCabinetModifiers(nation),
    [nation]
  );

  const partyById = useMemo(
    () => new Map(nation.parties.map((p) => [p.id, p])),
    [nation.parties]
  );

  const resolveParty = useCallback(
    (p: Politician): PartyResolution => {
      if (p.partyId === 'independent') {
        return {
          name: 'Tecnico Indipendente',
          shortName: 'Tecnico',
          color: '#7d9cb5',
          kind: 'technocrat',
          fitLabel: 'Tecnico',
        };
      }
      const found = partyById.get(p.partyId);
      if (!found) {
        return {
          name: 'Indipendente',
          shortName: 'Indip.',
          color: '#7d9cb5',
          kind: 'technocrat',
          fitLabel: 'Tecnico',
        };
      }
      return {
        name: found.name,
        shortName: found.shortName,
        color: found.color,
        kind: found.inCoalition ? 'coalition' : 'opposition',
        fitLabel: found.inCoalition ? 'Coalizione' : 'Opposizione',
      };
    },
    [partyById]
  );

  // Close modals cleanly on Escape
  useEffect(() => {
    if (!dossierPoliticianId && !appointMinistryId) return;
    const handleKey = (e: KeyboardEvent) => {
      if (e.key === 'Escape') {
        if (dossierPoliticianId) {
          setDossierPoliticianId(null);
        } else if (appointMinistryId) {
          setAppointMinistryId(null);
        }
      }
    };
    window.addEventListener('keydown', handleKey);
    return () => window.removeEventListener('keydown', handleKey);
  }, [dossierPoliticianId, appointMinistryId]);

  const headOfGov = cabinetMap.head_of_government;
  const cabinetMinistries = useMemo(
    () => MINISTRY_ORDER.filter((id) => id !== 'head_of_government'),
    []
  );

  const activeScandalMinisters = useMemo(
    () =>
      roster.filter(
        (p) => p.ministryId !== null && Boolean(p.inScandal)
      ),
    [roster]
  );

  const vacantCount = useMemo(
    () => cabinetMinistries.filter((id) => !cabinetMap[id]).length,
    [cabinetMinistries, cabinetMap]
  );

  const dossierPolitician = useMemo(
    () =>
      dossierPoliticianId
        ? roster.find((p) => p.id === dossierPoliticianId) ?? null
        : null,
    [dossierPoliticianId, roster]
  );

  // Archive counts & filtered list
  const archiveCounts = useMemo(() => {
    let gov = 0;
    let opp = 0;
    let tech = 0;
    for (const p of roster) {
      const party = partyById.get(p.partyId);
      if (p.partyId === 'independent') {
        tech += 1;
      } else if (party?.inCoalition || p.ministryId !== null) {
        gov += 1;
      } else {
        opp += 1;
      }
    }
    return { all: roster.length, government: gov, opposition: opp, technocrat: tech };
  }, [roster, partyById]);

  const filteredArchive = useMemo(() => {
    const q = archiveSearch.trim().toLowerCase();
    return [...roster]
      .filter((p) => {
        const party = partyById.get(p.partyId);
        if (archiveFilter === 'technocrat' && p.partyId !== 'independent') {
          return false;
        }
        if (
          archiveFilter === 'government' &&
          !(p.ministryId !== null || party?.inCoalition)
        ) {
          return false;
        }
        if (
          archiveFilter === 'opposition' &&
          !(p.partyId !== 'independent' && party && !party.inCoalition)
        ) {
          return false;
        }
        if (!q) return true;
        const fullName = `${p.firstName} ${p.lastName}`.toLowerCase();
        const partyText = party
          ? `${party.name} ${party.shortName}`.toLowerCase()
          : 'tecnico indipendente';
        return (
          fullName.includes(q) ||
          p.ideologyLabel.toLowerCase().includes(q) ||
          p.roleTitle.toLowerCase().includes(q) ||
          p.birthplace.toLowerCase().includes(q) ||
          partyText.includes(q)
        );
      })
      .sort((a, b) => {
        if (a.ministryId === 'head_of_government') return -1;
        if (b.ministryId === 'head_of_government') return 1;
        if (a.ministryId && !b.ministryId) return -1;
        if (!a.ministryId && b.ministryId) return 1;
        return b.competence - a.competence;
      });
  }, [roster, partyById, archiveFilter, archiveSearch]);

  // Eligible candidates for Replacement Modal
  const replacementCandidates = useMemo(() => {
    if (!appointMinistryId) return [];
    const currentIncumbent = cabinetMap[appointMinistryId];
    const q = candidateSearch.trim().toLowerCase();

    return roster
      .filter((p) => {
        if (currentIncumbent && p.id === currentIncumbent.id) return false;
        if (
          appointMinistryId !== 'head_of_government' &&
          p.ministryId === 'head_of_government'
        ) {
          return false;
        }
        if (!q) return true;
        const party = partyById.get(p.partyId);
        const partyText = party
          ? `${party.name} ${party.shortName}`.toLowerCase()
          : 'tecnico indipendente';
        return (
          `${p.firstName} ${p.lastName}`.toLowerCase().includes(q) ||
          p.ideologyLabel.toLowerCase().includes(q) ||
          partyText.includes(q)
        );
      })
      .map((p) => {
        const pr = resolveParty(p);
        const fitBonus =
          pr.kind === 'coalition' ? 18 : pr.kind === 'technocrat' ? 12 : 0;
        const scandalPenalty = p.inScandal ? -25 : 0;
        const alreadyMinisterPenalty = p.ministryId ? -5 : 0;
        const score =
          p.competence + fitBonus + scandalPenalty + alreadyMinisterPenalty;
        return { politician: p, partyInfo: pr, score };
      })
      .sort((a, b) => b.score - a.score);
  }, [appointMinistryId, cabinetMap, roster, partyById, candidateSearch, resolveParty]);

  const openReplacementModal = useCallback((ministryId: MinistryId) => {
    setCandidateSearch('');
    setAppointMinistryId(ministryId);
  }, []);

  // Scale fractional bonuses to intuitive percentage values
  const diplomacyPct = Math.round(modifiers.diplomacyBonus * 100);
  const lawVotePct =
    Math.abs(modifiers.lawVoteBonus) <= 1.5
      ? Math.round(modifiers.lawVoteBonus * 100)
      : Math.round(modifiers.lawVoteBonus);

  // Compute exact CP cost for replacing/appointing in the active modal ministry
  const appointCostInfo = useMemo(() => {
    if (!appointMinistryId) return { cost: 6, dismissingLoyalAlly: false };
    const inc = cabinetMap[appointMinistryId];
    const incParty = inc ? partyById.get(inc.partyId) ?? null : null;
    const dismissingLoyalAlly =
      inc !== null &&
      incParty !== null &&
      incParty.inCoalition &&
      inc.loyalty >= 65 &&
      !inc.inScandal;
    return {
      cost: dismissingLoyalAlly ? 10 : 6,
      dismissingLoyalAlly,
    };
  }, [appointMinistryId, cabinetMap, partyById]);

  const govActionTooltip = isGov
    ? undefined
    : 'Azione riservata al Governo in carica (sei all’Opposizione)';

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* Sub-tab Navigation using theme .segmented-control */}
      <div className="segmented-control">
        <button
          type="button"
          className={`segment-btn ${activeTab === 'cabinet' ? 'active' : ''}`}
          onClick={() => setActiveTab('cabinet')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <Briefcase size={13} />
          <span>Consiglio</span>
          {(activeScandalMinisters.length > 0 || vacantCount > 0) && (
            <span
              className="num"
              style={{
                fontSize: 9.5,
                fontWeight: 800,
                padding: '1px 5px',
                borderRadius: 4,
                background:
                  activeScandalMinisters.length > 0
                    ? 'rgba(194, 93, 93, 0.35)'
                    : 'rgba(201, 157, 80, 0.28)',
                color:
                  activeScandalMinisters.length > 0 ? '#f0b8b8' : '#e6c88a',
              }}
            >
              {activeScandalMinisters.length > 0
                ? `${activeScandalMinisters.length}!`
                : `${vacantCount}`}
            </span>
          )}
        </button>

        <button
          type="button"
          className={`segment-btn ${activeTab === 'directives' ? 'active' : ''}`}
          onClick={() => setActiveTab('directives')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <ScrollText size={13} />
          <span>Decreti</span>
        </button>

        <button
          type="button"
          className={`segment-btn ${activeTab === 'archive' ? 'active' : ''}`}
          onClick={() => setActiveTab('archive')}
          style={{
            display: 'inline-flex',
            alignItems: 'center',
            justifyContent: 'center',
            gap: 5,
          }}
        >
          <Users size={13} />
          <span>Archivio Politici</span>
        </button>
      </div>

      {/* Opposition Read-Only Advisory */}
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
            lineHeight: 1.35,
          }}
        >
          <AlertTriangle size={14} color="#c99d50" style={{ flexShrink: 0 }} />
          <span>
            <strong>Ruolo Opposizione:</strong> puoi ispezionare la composizione
            del Governo e i dossier, ma nomine, revoche e decreti spettano
            all’Esecutivo in carica.
          </span>
        </div>
      )}

      {/* ====================================================================
          SUB-TAB 1: CONSIGLIO (Head of Government + Scandals + 8 Ministries)
         ==================================================================== */}
      {activeTab === 'cabinet' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
          {/* Head of Government Hero Dossier */}
          <div
            style={{
              background:
                'linear-gradient(135deg, rgba(200, 174, 116, 0.12), rgba(20, 25, 31, 0.94) 68%)',
              border: '1px solid rgba(200, 174, 116, 0.42)',
              borderRadius: 8,
              padding: '13px 14px',
              display: 'flex',
              flexDirection: 'column',
              gap: 11,
            }}
          >
            {headOfGov ? (
              (() => {
                const hogParty = resolveParty(headOfGov);
                return (
                  <>
                    <div
                      style={{
                        display: 'flex',
                        gap: 12,
                        alignItems: 'flex-start',
                      }}
                    >
                      <button
                        type="button"
                        onClick={() => setDossierPoliticianId(headOfGov.id)}
                        style={{
                          padding: 0,
                          borderRadius: 6,
                          flexShrink: 0,
                        }}
                        title="Apri dossier completo"
                      >
                        <PoliticianPortrait
                          politician={headOfGov}
                          iso2={nation.iso2}
                          size={74}
                          showFlagBadge
                          rounded={6}
                        />
                      </button>

                      <div style={{ flex: 1, minWidth: 0 }}>
                        <div
                          style={{
                            display: 'flex',
                            justifyContent: 'space-between',
                            alignItems: 'flex-start',
                            gap: 8,
                          }}
                        >
                          <div style={{ minWidth: 0 }}>
                            <div
                              style={{
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: 5,
                                fontSize: 10,
                                fontWeight: 700,
                                textTransform: 'uppercase',
                                letterSpacing: '0.07em',
                                color: '#c8ae74',
                              }}
                            >
                              <Crown size={11} />
                              <span>{nation.leaderTitle}</span>
                            </div>
                            <h3
                              style={{
                                margin: '2px 0 0',
                                fontSize: 16,
                                fontWeight: 800,
                                color: '#ece7da',
                                lineHeight: 1.2,
                                overflow: 'hidden',
                                textOverflow: 'ellipsis',
                                whiteSpace: 'nowrap',
                              }}
                            >
                              {headOfGov.firstName} {headOfGov.lastName}
                            </h3>
                          </div>

                          <button
                            type="button"
                            className="btn btn-secondary btn-sm"
                            onClick={() => setDossierPoliticianId(headOfGov.id)}
                            style={{ flexShrink: 0 }}
                          >
                            <FileText size={12} /> Dossier
                          </button>
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            flexWrap: 'wrap',
                            alignItems: 'center',
                            gap: 6,
                            marginTop: 6,
                          }}
                        >
                          <span className="party-badge">
                            <span
                              className="party-swatch"
                              style={{ background: hogParty.color }}
                            />
                            <span>{hogParty.shortName}</span>
                          </span>
                          <span
                            style={{
                              fontSize: 10.5,
                              fontWeight: 600,
                              padding: '2px 7px',
                              borderRadius: 4,
                              background: 'rgba(125, 156, 181, 0.14)',
                              border: '1px solid rgba(125, 156, 181, 0.34)',
                              color: '#b0c6d8',
                            }}
                          >
                            {headOfGov.ideologyLabel}
                          </span>
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: 8,
                            marginTop: 5,
                            fontSize: 11,
                            color: '#9ea8b3',
                          }}
                        >
                          <span className="num">{headOfGov.age} anni</span>
                          <span>·</span>
                          <span
                            style={{
                              display: 'inline-flex',
                              alignItems: 'center',
                              gap: 3,
                              overflow: 'hidden',
                              textOverflow: 'ellipsis',
                              whiteSpace: 'nowrap',
                            }}
                          >
                            <MapPin size={10.5} color="#707b87" />
                            {headOfGov.birthplace}
                          </span>
                        </div>
                      </div>
                    </div>

                    {/* Quick 4-Stat Badges */}
                    <div
                      style={{
                        display: 'grid',
                        gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
                        gap: 6,
                      }}
                    >
                      {[
                        { label: 'Comp.', value: headOfGov.competence },
                        { label: 'Lealtà', value: headOfGov.loyalty },
                        { label: 'Carisma', value: headOfGov.charisma },
                        { label: 'Integrità', value: headOfGov.integrity },
                      ].map((s) => (
                        <div
                          key={s.label}
                          style={{
                            background: 'rgba(14, 18, 23, 0.72)',
                            border: '1px solid rgba(154, 165, 177, 0.16)',
                            borderRadius: 5,
                            padding: '5px 7px',
                          }}
                        >
                          <MiniStatBar label={s.label} value={s.value} />
                        </div>
                      ))}
                    </div>

                    {/* Head of Government Traits */}
                    {headOfGov.traits.length > 0 && (
                      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                        {headOfGov.traits.map((tId) => (
                          <TraitPill key={tId} traitId={tId} />
                        ))}
                      </div>
                    )}
                  </>
                );
              })()
            ) : (
              <div>
                <div
                  style={{
                    fontSize: 10.5,
                    fontWeight: 700,
                    textTransform: 'uppercase',
                    color: '#c99d50',
                  }}
                >
                  {nation.leaderTitle} — In fase di formazione
                </div>
                <div style={{ fontSize: 12, color: '#9ea8b3', marginTop: 2 }}>
                  Il Capo del Governo viene designato attraverso le elezioni
                  parlamentari e gli equilibri di coalizione.
                </div>
              </div>
            )}

            {/* Impatto Netto dell'Esecutivo Telemetry Bar */}
            <div
              style={{
                borderTop: '1px solid rgba(200, 174, 116, 0.22)',
                paddingTop: 9,
                display: 'flex',
                flexDirection: 'column',
                gap: 7,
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
                <span
                  style={{
                    fontSize: 10,
                    fontWeight: 700,
                    letterSpacing: '0.07em',
                    textTransform: 'uppercase',
                    color: '#c8ae74',
                  }}
                >
                  Impatto Netto dell’Esecutivo
                </span>
                <span className="num" style={{ fontSize: 10.5, color: '#9ea8b3' }}>
                  Dicasteri{' '}
                  <strong
                    style={{
                      color:
                        modifiers.filledMinistries < modifiers.totalMinistries
                          ? '#c99d50'
                          : '#ece7da',
                    }}
                  >
                    {modifiers.filledMinistries}/{modifiers.totalMinistries}
                  </strong>{' '}
                  · Comp.{' '}
                  <strong style={{ color: statColor(modifiers.avgCompetence) }}>
                    {Math.round(modifiers.avgCompetence)}
                  </strong>
                </span>
              </div>

              <div
                style={{
                  display: 'grid',
                  gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
                  gap: 6,
                }}
              >
                {[
                  {
                    label: 'PIL / anno',
                    text: formatSigned(modifiers.gdpGrowthDelta, 2, '%'),
                    color: deltaTone(modifiers.gdpGrowthDelta),
                  },
                  {
                    label: 'Spread',
                    text: `${modifiers.spreadDeltaBps > 0 ? '+' : ''}${Math.round(
                      modifiers.spreadDeltaBps
                    )} bps`,
                    color: deltaTone(modifiers.spreadDeltaBps, true),
                  },
                  {
                    label: 'Stabilità',
                    text: formatSigned(modifiers.stabilityDelta, 1),
                    color: deltaTone(modifiers.stabilityDelta),
                  },
                  {
                    label: 'CP / mese',
                    text: formatSigned(modifiers.politicalCapitalDelta, 1),
                    color: deltaTone(modifiers.politicalCapitalDelta),
                  },
                  {
                    label: 'Diplomazia',
                    text: `${diplomacyPct > 0 ? '+' : ''}${diplomacyPct}%`,
                    color: deltaTone(diplomacyPct),
                  },
                  {
                    label: 'Voti Aula',
                    text: `${lawVotePct > 0 ? '+' : ''}${lawVotePct}%`,
                    color: deltaTone(lawVotePct),
                  },
                ].map((chip) => (
                  <div
                    key={chip.label}
                    style={{
                      background: 'rgba(14, 18, 23, 0.82)',
                      border: '1px solid rgba(154, 165, 177, 0.16)',
                      borderLeft: `2px solid ${chip.color}`,
                      borderRadius: 5,
                      padding: '5px 8px',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: 1,
                    }}
                  >
                    <span
                      style={{
                        fontSize: 9.5,
                        fontWeight: 700,
                        textTransform: 'uppercase',
                        letterSpacing: '0.04em',
                        color: 'var(--text-muted)',
                      }}
                    >
                      {chip.label}
                    </span>
                    <span
                      className="num"
                      style={{
                        fontSize: 12.5,
                        fontWeight: 700,
                        color: chip.color,
                      }}
                    >
                      {chip.text}
                    </span>
                  </div>
                ))}
              </div>
            </div>
          </div>

          {/* Scandal Alert Banner(s) */}
          {activeScandalMinisters.map((scandalMinister) => {
            const minLabel = scandalMinister.ministryId
              ? MINISTRY_META[scandalMinister.ministryId]?.shortLabel
              : 'Esecutivo';
            return (
              <div
                key={scandalMinister.id}
                style={{
                  background: 'rgba(194, 93, 93, 0.12)',
                  border: '1px solid rgba(194, 93, 93, 0.48)',
                  borderLeft: '3px solid #c25d5d',
                  borderRadius: 7,
                  padding: '11px 12px',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 9,
                }}
              >
                <div style={{ display: 'flex', gap: 10, alignItems: 'flex-start' }}>
                  <PoliticianPortrait
                    politician={scandalMinister}
                    iso2={nation.iso2}
                    size={46}
                    rounded={5}
                  />
                  <div style={{ flex: 1, minWidth: 0 }}>
                    <div
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 5,
                        fontSize: 10,
                        fontWeight: 800,
                        textTransform: 'uppercase',
                        letterSpacing: '0.07em',
                        color: '#dfa0a0',
                      }}
                    >
                      <AlertTriangle size={12} color="#c25d5d" />
                      <span>Scandalo Ministeriale · {minLabel}</span>
                    </div>
                    <div
                      style={{
                        fontSize: 13,
                        fontWeight: 700,
                        color: '#ece7da',
                        marginTop: 2,
                      }}
                    >
                      {scandalMinister.firstName} {scandalMinister.lastName}
                    </div>
                    <div
                      style={{
                        fontSize: 11.5,
                        color: '#d8bebe',
                        marginTop: 2,
                        lineHeight: 1.4,
                      }}
                    >
                      {scandalMinister.scandalHeadline ||
                        'Inchiesta giornalistica e pressioni parlamentari su conflitti di interesse nel dicastero.'}
                    </div>
                  </div>
                </div>

                <div
                  style={{
                    display: 'grid',
                    gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
                    gap: 6,
                  }}
                >
                  <button
                    type="button"
                    className="btn btn-crimson btn-sm"
                    disabled={!isGov}
                    title={govActionTooltip}
                    onClick={() =>
                      onResolveScandal(scandalMinister.id, 'dismiss')
                    }
                    style={{ whiteSpace: 'normal', lineHeight: 1.2, padding: '6px 6px' }}
                  >
                    Chiedi Dimissioni
                  </button>
                  <button
                    type="button"
                    className="btn btn-amber btn-sm"
                    disabled={!isGov}
                    title={govActionTooltip}
                    onClick={() =>
                      onResolveScandal(scandalMinister.id, 'defend')
                    }
                    style={{ whiteSpace: 'normal', lineHeight: 1.2, padding: '6px 6px' }}
                  >
                    Difendi in TV
                  </button>
                  <button
                    type="button"
                    className="btn btn-secondary btn-sm"
                    disabled={!isGov}
                    title={govActionTooltip}
                    onClick={() =>
                      onResolveScandal(scandalMinister.id, 'inquiry')
                    }
                    style={{ whiteSpace: 'normal', lineHeight: 1.2, padding: '6px 6px' }}
                  >
                    Commissione d’Inchiesta
                  </button>
                </div>
              </div>
            );
          })}

          {/* 8 Ministry Cards */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div className="section-header" style={{ marginBottom: 2 }}>
              <div className="section-title">
                <Briefcase size={12} color="#c8ae74" />
                <span>Consiglio dei Ministri ({cabinetMinistries.length} Dicasteri)</span>
              </div>
              {vacantCount > 0 && (
                <span className="badge badge-crimson">
                  {vacantCount} {vacantCount === 1 ? 'vacante' : 'vacanti'}
                </span>
              )}
            </div>

            {cabinetMinistries.map((ministryId) => {
              const meta = MINISTRY_META[ministryId];
              const minister = cabinetMap[ministryId];
              const isVacant = !minister;
              const isScandal = Boolean(minister?.inScandal);

              return (
                <div
                  key={ministryId}
                  style={{
                    background: isVacant
                      ? 'rgba(29, 24, 24, 0.84)'
                      : 'var(--bg-card)',
                    border: isScandal
                      ? '1px solid rgba(194, 93, 93, 0.55)'
                      : isVacant
                        ? '1px solid rgba(201, 157, 80, 0.42)'
                        : '1px solid var(--border-subtle)',
                    borderRadius: 7,
                    padding: '10px 12px',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 8,
                  }}
                >
                  {/* Ministry Title & Primary Impact */}
                  <div
                    style={{
                      display: 'flex',
                      flexDirection: 'column',
                      gap: 3,
                      paddingBottom: 7,
                      borderBottom: '1px solid rgba(154, 165, 177, 0.12)',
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
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 6,
                          minWidth: 0,
                        }}
                      >
                        {renderMinistryIcon(ministryId, 14)}
                        <span
                          style={{
                            fontSize: 12.5,
                            fontWeight: 700,
                            color: '#ece7da',
                          }}
                        >
                          {meta.label}
                        </span>
                      </div>
                      {isScandal && (
                        <span
                          className="badge badge-crimson"
                          style={{ fontSize: 9.5, padding: '1px 6px' }}
                        >
                          Scandalo
                        </span>
                      )}
                    </div>
                    <div
                      style={{
                        fontSize: 10.5,
                        color: '#7d9cb5',
                        lineHeight: 1.3,
                      }}
                    >
                      {meta.primaryImpact}
                    </div>
                  </div>

                  {minister ? (
                    (() => {
                      const pInfo = resolveParty(minister);
                      return (
                        <>
                          <div
                            style={{
                              display: 'flex',
                              gap: 10,
                              alignItems: 'flex-start',
                            }}
                          >
                            <button
                              type="button"
                              onClick={() => setDossierPoliticianId(minister.id)}
                              style={{ padding: 0, flexShrink: 0 }}
                              title="Apri dossier ministro"
                            >
                              <PoliticianPortrait
                                politician={minister}
                                iso2={nation.iso2}
                                size={48}
                                rounded={5}
                              />
                            </button>

                            <div
                              style={{
                                flex: 1,
                                minWidth: 0,
                                display: 'flex',
                                flexDirection: 'column',
                                gap: 6,
                              }}
                            >
                              {/* Name + Party Tag */}
                              <div
                                style={{
                                  display: 'flex',
                                  justifyContent: 'space-between',
                                  alignItems: 'center',
                                  gap: 6,
                                }}
                              >
                                <span
                                  style={{
                                    fontSize: 13,
                                    fontWeight: 700,
                                    color: '#ece7da',
                                    overflow: 'hidden',
                                    textOverflow: 'ellipsis',
                                    whiteSpace: 'nowrap',
                                  }}
                                >
                                  {minister.firstName} {minister.lastName}
                                </span>
                                <span
                                  className="party-badge"
                                  style={{
                                    padding: '2px 6px',
                                    fontSize: 10.5,
                                    flexShrink: 0,
                                  }}
                                >
                                  <span
                                    className="party-swatch"
                                    style={{
                                      width: 7,
                                      height: 7,
                                      background: pInfo.color,
                                    }}
                                  />
                                  <span>{pInfo.shortName}</span>
                                </span>
                              </div>

                              {/* Compact Competence / Loyalty / Integrity Bars */}
                              <div
                                style={{
                                  display: 'grid',
                                  gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
                                  gap: 8,
                                }}
                              >
                                <MiniStatBar
                                  label="Comp."
                                  value={minister.competence}
                                />
                                <MiniStatBar
                                  label="Lealtà"
                                  value={minister.loyalty}
                                />
                                <MiniStatBar
                                  label="Integrità"
                                  value={minister.integrity}
                                />
                              </div>
                            </div>
                          </div>

                          {/* Traits + Action Buttons */}
                          <div
                            style={{
                              display: 'flex',
                              justifyContent: 'space-between',
                              alignItems: 'center',
                              gap: 8,
                              flexWrap: 'wrap',
                            }}
                          >
                            <div
                              style={{
                                display: 'flex',
                                flexWrap: 'wrap',
                                gap: 4,
                                flex: 1,
                                minWidth: 140,
                              }}
                            >
                              {minister.traits.map((tId) => (
                                <TraitPill key={tId} traitId={tId} compact />
                              ))}
                            </div>

                            <div
                              style={{
                                display: 'flex',
                                alignItems: 'center',
                                gap: 6,
                                flexShrink: 0,
                              }}
                            >
                              <button
                                type="button"
                                className="btn btn-secondary btn-sm"
                                onClick={() => setDossierPoliticianId(minister.id)}
                              >
                                <FileText size={11.5} /> Dossier
                              </button>
                              <button
                                type="button"
                                className="btn btn-sm"
                                disabled={!isGov}
                                title={govActionTooltip}
                                onClick={() => openReplacementModal(ministryId)}
                                style={{
                                  borderColor: 'rgba(200, 174, 116, 0.36)',
                                  color: '#e6d7b0',
                                }}
                              >
                                <RefreshCw size={11.5} /> Sostituisci
                              </button>
                            </div>
                          </div>
                        </>
                      );
                    })()
                  ) : (
                    /* Vacant Ministry Warning State */
                    <div
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        alignItems: 'center',
                        gap: 10,
                        padding: '6px 8px',
                        borderRadius: 5,
                        background: 'rgba(194, 93, 93, 0.10)',
                        border: '1px dashed rgba(194, 93, 93, 0.44)',
                      }}
                    >
                      <div style={{ minWidth: 0 }}>
                        <div
                          style={{
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: 5,
                            fontSize: 11,
                            fontWeight: 800,
                            letterSpacing: '0.05em',
                            color: '#dfa0a0',
                          }}
                        >
                          <AlertTriangle size={12} color="#c25d5d" />
                          <span>VACANTE — Malus operativo</span>
                        </div>
                        <div
                          style={{
                            fontSize: 11,
                            color: '#9ea8b3',
                            marginTop: 2,
                            lineHeight: 1.35,
                          }}
                        >
                          {meta.description}
                        </div>
                      </div>
                      <button
                        type="button"
                        className="btn btn-primary btn-sm"
                        disabled={!isGov}
                        title={govActionTooltip}
                        onClick={() => openReplacementModal(ministryId)}
                        style={{ flexShrink: 0 }}
                      >
                        <UserPlus size={12} /> Nomina Ministro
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
          SUB-TAB 2: DECRETI (Executive Directives + Recruit Technocrat)
         ==================================================================== */}
      {activeTab === 'directives' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 11 }}>
          {/* Quick Political Resources Header */}
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: 'repeat(2, minmax(0, 1fr))',
              gap: 8,
            }}
          >
            <div className="kpi-card">
              <span className="kpi-label">Capitale Politico</span>
              <div
                className="kpi-value"
                style={{ color: '#c8ae74', fontSize: 16 }}
              >
                {Math.round(nation.politicalCapital)}{' '}
                <span style={{ fontSize: 11, color: '#707b87' }}>/ 100 CP</span>
              </div>
            </div>
            <div className="kpi-card">
              <span className="kpi-label">Tesoro di Stato</span>
              <div
                className="kpi-value"
                style={{
                  color: nation.treasuryB >= 0 ? '#ece7da' : '#c25d5d',
                  fontSize: 16,
                }}
              >
                ${nation.treasuryB.toFixed(1)}B
              </div>
            </div>
          </div>

          {/* 4 Cabinet Directives */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            <div className="section-header" style={{ marginBottom: 2 }}>
              <div className="section-title">
                <ScrollText size={12} color="#c8ae74" />
                <span>Direttive & Decreti dell’Esecutivo</span>
              </div>
            </div>

            {CABINET_DIRECTIVES.map((dir) => {
              const lastDay = nation.lastCabinetActionDay?.[dir.id];
              const elapsed =
                typeof lastDay === 'number' ? world.day - lastDay : Infinity;
              const cooldownRemaining =
                elapsed < dir.cooldownDays
                  ? Math.max(1, Math.ceil(dir.cooldownDays - elapsed))
                  : 0;
              const onCooldown = cooldownRemaining > 0;
              const enoughCP = nation.politicalCapital >= dir.politicalCost;
              const enoughTreasury =
                dir.treasuryCostB <= 0 || nation.treasuryB >= dir.treasuryCostB;
              const canExecute =
                isGov && !onCooldown && enoughCP && enoughTreasury;

              const disableReason = !isGov
                ? govActionTooltip
                : onCooldown
                  ? `Direttiva in ricarica: disponibile tra ${cooldownRemaining} giorni`
                  : !enoughCP
                    ? `Capitale Politico insufficiente (servono ${dir.politicalCost} CP)`
                    : !enoughTreasury
                      ? `Fondi di Tesoreria insufficienti (servono $${dir.treasuryCostB.toFixed(
                          1
                        )}B)`
                      : undefined;

              return (
                <div
                  key={dir.id}
                  style={{
                    background: 'var(--bg-card)',
                    border: onCooldown
                      ? '1px solid rgba(154, 165, 177, 0.16)'
                      : '1px solid rgba(200, 174, 116, 0.28)',
                    borderRadius: 7,
                    padding: '11px 13px',
                    display: 'flex',
                    flexDirection: 'column',
                    gap: 8,
                    opacity: onCooldown ? 0.82 : 1,
                  }}
                >
                  <div
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'flex-start',
                      gap: 8,
                    }}
                  >
                    <div style={{ minWidth: 0 }}>
                      <div
                        style={{
                          fontSize: 13,
                          fontWeight: 700,
                          color: '#ece7da',
                        }}
                      >
                        {dir.title}
                      </div>
                      <div
                        style={{
                          fontSize: 11,
                          fontWeight: 600,
                          color: '#c8ae74',
                          marginTop: 1,
                        }}
                      >
                        {dir.subtitle}
                      </div>
                    </div>

                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 5,
                        flexShrink: 0,
                      }}
                    >
                      <span
                        className="num badge badge-cyan"
                        style={{
                          color: enoughCP ? '#dfd0a6' : '#dfa0a0',
                          borderColor: enoughCP
                            ? 'rgba(200, 174, 116, 0.42)'
                            : 'rgba(194, 93, 93, 0.45)',
                        }}
                      >
                        {dir.politicalCost} CP
                      </span>
                      {dir.treasuryCostB > 0 && (
                        <span
                          className="num badge"
                          style={{
                            color: enoughTreasury ? '#dec084' : '#dfa0a0',
                            borderColor: enoughTreasury
                              ? 'rgba(201, 157, 80, 0.42)'
                              : 'rgba(194, 93, 93, 0.45)',
                          }}
                        >
                          ${dir.treasuryCostB.toFixed(1)}B
                        </span>
                      )}
                    </div>
                  </div>

                  <p
                    style={{
                      fontSize: 11.5,
                      color: '#9ea8b3',
                      lineHeight: 1.42,
                      margin: 0,
                    }}
                  >
                    {dir.description}
                  </p>

                  <div
                    style={{
                      fontSize: 11,
                      fontWeight: 600,
                      color: '#a6cfb0',
                      background: 'rgba(110, 168, 125, 0.11)',
                      border: '1px solid rgba(110, 168, 125, 0.28)',
                      borderRadius: 5,
                      padding: '5px 8px',
                      lineHeight: 1.35,
                    }}
                  >
                    {dir.effectsSummary}
                  </div>

                  <div
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      gap: 8,
                    }}
                  >
                    <span
                      className="num"
                      style={{
                        display: 'inline-flex',
                        alignItems: 'center',
                        gap: 4,
                        fontSize: 10.5,
                        color: onCooldown ? '#c99d50' : '#707b87',
                      }}
                    >
                      <Clock size={11} />
                      {onCooldown
                        ? `Ricarica: ${cooldownRemaining}g rimanenti`
                        : `Intervallo: ${dir.cooldownDays} giorni`}
                    </span>

                    <button
                      type="button"
                      className="btn btn-primary btn-sm"
                      disabled={!canExecute}
                      title={disableReason}
                      onClick={() => onExecuteDirective(dir.id)}
                    >
                      {onCooldown ? `Attendi ${cooldownRemaining}g` : 'Emana Decreto'}
                    </button>
                  </div>
                </div>
              );
            })}
          </div>

          {/* Dedicated Recruit Technocrat Card */}
          <div
            style={{
              background:
                'linear-gradient(135deg, rgba(125, 156, 181, 0.12), rgba(20, 25, 31, 0.94))',
              border: '1px solid rgba(125, 156, 181, 0.38)',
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
                gap: 8,
              }}
            >
              <div>
                <div
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: 6,
                    fontSize: 13,
                    fontWeight: 700,
                    color: '#ece7da',
                  }}
                >
                  <Sparkles size={14} color="#c8ae74" />
                  <span>Recluta Tecnico Indipendente</span>
                </div>
                <div
                  style={{
                    fontSize: 11.5,
                    color: '#9ea8b3',
                    marginTop: 3,
                    lineHeight: 1.4,
                  }}
                >
                  Inserisce nell’Archivio Politici un profilo tecnico ad alta
                  competenza (accademia, banche centrali, alta amministrazione)
                  pronto per la nomina ministeriale.
                </div>
              </div>
              <span className="num badge badge-cyan" style={{ flexShrink: 0 }}>
                12 CP
              </span>
            </div>

            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: 8,
              }}
            >
              <select
                className="select"
                value={recruitMinistry}
                onChange={(e) =>
                  setRecruitMinistry(e.target.value as MinistryId | '')
                }
                disabled={!isGov}
                style={{ flex: 1, fontSize: 12, padding: '7px 10px' }}
              >
                <option value="">Profilo trasversale (qualsiasi dicastero)</option>
                {cabinetMinistries.map((mId) => (
                  <option key={mId} value={mId}>
                    Specialista: {MINISTRY_META[mId].label}
                  </option>
                ))}
              </select>

              <button
                type="button"
                className="btn btn-primary btn-sm"
                disabled={!isGov || nation.politicalCapital < 12}
                title={
                  !isGov
                    ? govActionTooltip
                    : nation.politicalCapital < 12
                      ? 'Servono almeno 12 CP per reclutare un tecnico'
                      : undefined
                }
                onClick={() =>
                  onRecruitTechnocrat(recruitMinistry || undefined)
                }
                style={{ padding: '8px 12px', flexShrink: 0 }}
              >
                <UserPlus size={13} /> Recluta
              </button>
            </div>
          </div>
        </div>
      )}

      {/* ====================================================================
          SUB-TAB 3: ARCHIVIO POLITICI (Full National Roster)
         ==================================================================== */}
      {activeTab === 'archive' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          {/* Search Input */}
          <div style={{ position: 'relative' }}>
            <Search
              size={14}
              color="#707b87"
              style={{
                position: 'absolute',
                left: 10,
                top: '50%',
                transform: 'translateY(-50%)',
                pointerEvents: 'none',
              }}
            />
            <input
              type="text"
              className="search-input"
              value={archiveSearch}
              onChange={(e) => setArchiveSearch(e.target.value)}
              placeholder="Cerca per nome, partito, ideologia o città..."
              style={{ paddingLeft: 32 }}
            />
          </div>

          {/* Filter Pills */}
          <div style={{ display: 'flex', gap: 5, flexWrap: 'wrap' }}>
            {(
              [
                { id: 'all', label: 'Tutti', count: archiveCounts.all },
                {
                  id: 'government',
                  label: 'Governo',
                  count: archiveCounts.government,
                },
                {
                  id: 'opposition',
                  label: 'Opposizione',
                  count: archiveCounts.opposition,
                },
                {
                  id: 'technocrat',
                  label: 'Tecnici',
                  count: archiveCounts.technocrat,
                },
              ] as Array<{ id: ArchiveFilter; label: string; count: number }>
            ).map((f) => {
              const selected = archiveFilter === f.id;
              return (
                <button
                  key={f.id}
                  type="button"
                  onClick={() => setArchiveFilter(f.id)}
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: 5,
                    padding: '4px 9px',
                    borderRadius: 5,
                    fontSize: 11.5,
                    fontWeight: 600,
                    background: selected
                      ? 'rgba(200, 174, 116, 0.18)'
                      : 'rgba(20, 25, 31, 0.85)',
                    border: selected
                      ? '1px solid rgba(200, 174, 116, 0.48)'
                      : '1px solid var(--border-subtle)',
                    color: selected ? '#f0e6cc' : '#9ea8b3',
                  }}
                >
                  <span>{f.label}</span>
                  <span
                    className="num"
                    style={{
                      fontSize: 10,
                      color: selected ? '#c8ae74' : '#707b87',
                    }}
                  >
                    {f.count}
                  </span>
                </button>
              );
            })}
          </div>

          {/* Roster Cards */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
            {filteredArchive.length === 0 ? (
              <div
                style={{
                  padding: '20px 14px',
                  textAlign: 'center',
                  background: 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: 7,
                  color: '#707b87',
                  fontSize: 12,
                }}
              >
                Nessun profilo politico corrisponde ai filtri selezionati.
              </div>
            ) : (
              filteredArchive.map((p) => {
                const pInfo = resolveParty(p);
                const inCabinet = p.ministryId !== null;
                const roleBadgeText = p.ministryId
                  ? MINISTRY_META[p.ministryId].shortLabel
                  : p.roleTitle;

                return (
                  <div
                    key={p.id}
                    className="perf-list-card"
                    style={{
                      background: 'var(--bg-card)',
                      border: p.inScandal
                        ? '1px solid rgba(194, 93, 93, 0.48)'
                        : inCabinet
                          ? '1px solid rgba(200, 174, 116, 0.30)'
                          : '1px solid var(--border-subtle)',
                      borderRadius: 7,
                      padding: '9px 11px',
                      display: 'flex',
                      alignItems: 'center',
                      gap: 10,
                    }}
                  >
                    <button
                      type="button"
                      onClick={() => setDossierPoliticianId(p.id)}
                      style={{ padding: 0, flexShrink: 0 }}
                    >
                      <PoliticianPortrait
                        politician={p}
                        iso2={nation.iso2}
                        size={46}
                        rounded={5}
                      />
                    </button>

                    <div style={{ flex: 1, minWidth: 0 }}>
                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 6,
                          flexWrap: 'wrap',
                        }}
                      >
                        <span
                          style={{
                            fontSize: 12.5,
                            fontWeight: 700,
                            color: '#ece7da',
                          }}
                        >
                          {p.firstName} {p.lastName}
                        </span>
                        <span
                          className="party-badge"
                          style={{ padding: '1px 6px', fontSize: 10 }}
                        >
                          <span
                            className="party-swatch"
                            style={{
                              width: 7,
                              height: 7,
                              background: pInfo.color,
                            }}
                          />
                          <span>{pInfo.shortName}</span>
                        </span>
                      </div>

                      <div
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 6,
                          marginTop: 3,
                          flexWrap: 'wrap',
                        }}
                      >
                        <span
                          style={{
                            fontSize: 10.5,
                            fontWeight: 600,
                            color: inCabinet ? '#dfd0a6' : '#9ea8b3',
                          }}
                        >
                          {roleBadgeText}
                        </span>
                        <span style={{ color: '#505a65' }}>·</span>
                        <span style={{ fontSize: 10.5, color: '#707b87' }}>
                          {p.ideologyLabel}
                        </span>
                      </div>

                      <div
                        className="num"
                        style={{
                          display: 'flex',
                          alignItems: 'center',
                          gap: 9,
                          marginTop: 4,
                          fontSize: 10.5,
                          color: '#9ea8b3',
                        }}
                      >
                        <span>
                          Comp{' '}
                          <strong style={{ color: statColor(p.competence) }}>
                            {p.competence}
                          </strong>
                        </span>
                        <span>
                          Car{' '}
                          <strong style={{ color: statColor(p.charisma) }}>
                            {p.charisma}
                          </strong>
                        </span>
                        <span>
                          Int{' '}
                          <strong style={{ color: statColor(p.integrity) }}>
                            {p.integrity}
                          </strong>
                        </span>
                      </div>
                    </div>

                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={() => setDossierPoliticianId(p.id)}
                      style={{ flexShrink: 0 }}
                    >
                      Apri Dossier
                    </button>
                  </div>
                );
              })
            )}
          </div>
        </div>
      )}

      {/* ====================================================================
          MODAL 1: CANDIDATE REPLACEMENT MODAL (Portal to document.body)
         ==================================================================== */}
      {appointMinistryId &&
        typeof document !== 'undefined' &&
        createPortal(
          <div
            className="modal-backdrop"
            onClick={(e) => {
              if (e.target === e.currentTarget) setAppointMinistryId(null);
            }}
          >
            <div
              className="modal-dialog modal-dialog--wide"
              style={{ maxWidth: 600 }}
            >
              {/* Modal Header */}
              <div
                className="modal-header"
                style={{
                  background:
                    'linear-gradient(180deg, rgba(200, 174, 116, 0.12), rgba(20, 25, 31, 0))',
                  padding: '15px 18px 12px',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                  <div
                    style={{
                      width: 34,
                      height: 34,
                      borderRadius: 6,
                      background: 'rgba(200, 174, 116, 0.14)',
                      border: '1px solid rgba(200, 174, 116, 0.36)',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      flexShrink: 0,
                    }}
                  >
                    {renderMinistryIcon(appointMinistryId, 17)}
                  </div>
                  <div>
                    <div
                      style={{
                        fontSize: 10,
                        fontWeight: 700,
                        textTransform: 'uppercase',
                        letterSpacing: '0.07em',
                        color: '#c8ae74',
                      }}
                    >
                      Nomina Ministeriale · {MINISTRY_META[appointMinistryId].primaryImpact}
                    </div>
                    <h3
                      style={{
                        margin: '2px 0 0',
                        fontSize: 16,
                        fontWeight: 800,
                        color: '#ece7da',
                      }}
                    >
                      {MINISTRY_META[appointMinistryId].label}
                    </h3>
                  </div>
                </div>

                <button
                  type="button"
                  className="btn btn-ghost btn-icon"
                  onClick={() => setAppointMinistryId(null)}
                  aria-label="Chiudi"
                >
                  <X size={16} />
                </button>
              </div>

              <div className="modal-body" style={{ padding: '14px 18px', gap: 11 }}>
                {/* Current Incumbent Row (with Dismiss option) */}
                {cabinetMap[appointMinistryId] && (
                  <div
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      gap: 10,
                      padding: '9px 11px',
                      borderRadius: 6,
                      background: 'rgba(14, 18, 23, 0.82)',
                      border: '1px solid rgba(200, 174, 116, 0.28)',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 9,
                        minWidth: 0,
                      }}
                    >
                      <PoliticianPortrait
                        politician={cabinetMap[appointMinistryId]!}
                        iso2={nation.iso2}
                        size={40}
                        rounded={5}
                      />
                      <div style={{ minWidth: 0 }}>
                        <div
                          style={{
                            fontSize: 10,
                            fontWeight: 700,
                            textTransform: 'uppercase',
                            color: '#9ea8b3',
                          }}
                        >
                          Titolare Attuale
                        </div>
                        <div
                          style={{
                            fontSize: 12.5,
                            fontWeight: 700,
                            color: '#ece7da',
                          }}
                        >
                          {cabinetMap[appointMinistryId]!.firstName}{' '}
                          {cabinetMap[appointMinistryId]!.lastName}
                        </div>
                      </div>
                    </div>

                    {appointMinistryId !== 'head_of_government' && (
                      <button
                        type="button"
                        className="btn btn-crimson btn-sm"
                        disabled={!isGov}
                        onClick={() => {
                          onDismissMinister(appointMinistryId);
                          setAppointMinistryId(null);
                        }}
                      >
                        <UserMinus size={12} /> Rimuovi Attuale
                      </button>
                    )}
                  </div>
                )}

                {/* Search Candidates */}
                <div style={{ position: 'relative' }}>
                  <Search
                    size={13}
                    color="#707b87"
                    style={{
                      position: 'absolute',
                      left: 10,
                      top: '50%',
                      transform: 'translateY(-50%)',
                      pointerEvents: 'none',
                    }}
                  />
                  <input
                    type="text"
                    className="search-input"
                    value={candidateSearch}
                    onChange={(e) => setCandidateSearch(e.target.value)}
                    placeholder="Filtra candidati per nome, partito o ideologia..."
                    style={{ paddingLeft: 30 }}
                  />
                </div>

                {/* Candidate List */}
                <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
                  {replacementCandidates.length === 0 ? (
                    <div
                      style={{
                        padding: '18px 12px',
                        textAlign: 'center',
                        fontSize: 12,
                        color: '#707b87',
                      }}
                    >
                      Nessun candidato disponibile con questi criteri.
                    </div>
                  ) : (
                    replacementCandidates.map(
                      ({ politician: cand, partyInfo }) => {
                        const fitBadge =
                          partyInfo.kind === 'coalition'
                            ? {
                                bg: 'rgba(110, 168, 125, 0.14)',
                                border: 'rgba(110, 168, 125, 0.36)',
                                color: '#a6cfb0',
                              }
                            : partyInfo.kind === 'technocrat'
                              ? {
                                  bg: 'rgba(125, 156, 181, 0.15)',
                                  border: 'rgba(125, 156, 181, 0.36)',
                                  color: '#b0c6d8',
                                }
                              : {
                                  bg: 'rgba(201, 157, 80, 0.14)',
                                  border: 'rgba(201, 157, 80, 0.38)',
                                  color: '#dec084',
                                };

                        return (
                          <div
                            key={cand.id}
                            className="perf-list-card"
                            style={{
                              background: 'rgba(27, 33, 41, 0.88)',
                              border: cand.inScandal
                                ? '1px solid rgba(194, 93, 93, 0.45)'
                                : '1px solid rgba(154, 165, 177, 0.18)',
                              borderRadius: 6,
                              padding: '9px 11px',
                              display: 'flex',
                              gap: 10,
                              alignItems: 'flex-start',
                            }}
                          >
                            <button
                              type="button"
                              onClick={() => setDossierPoliticianId(cand.id)}
                              style={{ padding: 0, flexShrink: 0 }}
                              title="Ispeziona dossier"
                            >
                              <PoliticianPortrait
                                politician={cand}
                                iso2={nation.iso2}
                                size={48}
                                rounded={5}
                              />
                            </button>

                            <div
                              style={{
                                flex: 1,
                                minWidth: 0,
                                display: 'flex',
                                flexDirection: 'column',
                                gap: 5,
                              }}
                            >
                              <div
                                style={{
                                  display: 'flex',
                                  alignItems: 'center',
                                  gap: 6,
                                  flexWrap: 'wrap',
                                }}
                              >
                                <span
                                  style={{
                                    fontSize: 13,
                                    fontWeight: 700,
                                    color: '#ece7da',
                                  }}
                                >
                                  {cand.firstName} {cand.lastName}
                                </span>
                                <span
                                  className="party-badge"
                                  style={{ padding: '1px 6px', fontSize: 10 }}
                                >
                                  <span
                                    className="party-swatch"
                                    style={{
                                      width: 7,
                                      height: 7,
                                      background: partyInfo.color,
                                    }}
                                  />
                                  <span>{partyInfo.shortName}</span>
                                </span>
                                <span
                                  style={{
                                    fontSize: 10,
                                    fontWeight: 700,
                                    padding: '1px 6px',
                                    borderRadius: 4,
                                    background: fitBadge.bg,
                                    border: `1px solid ${fitBadge.border}`,
                                    color: fitBadge.color,
                                  }}
                                >
                                  {partyInfo.fitLabel}
                                </span>
                                {cand.ministryId && (
                                  <span
                                    style={{
                                      fontSize: 9.5,
                                      fontWeight: 600,
                                      padding: '1px 5px',
                                      borderRadius: 4,
                                      background: 'rgba(200, 174, 116, 0.14)',
                                      border:
                                        '1px solid rgba(200, 174, 116, 0.34)',
                                      color: '#dfd0a6',
                                    }}
                                  >
                                    Ora: {MINISTRY_META[cand.ministryId].shortLabel}
                                  </span>
                                )}
                              </div>

                              <div
                                className="num"
                                style={{
                                  display: 'flex',
                                  alignItems: 'center',
                                  gap: 10,
                                  fontSize: 11,
                                  color: '#9ea8b3',
                                }}
                              >
                                <span>
                                  Comp.{' '}
                                  <strong
                                    style={{
                                      color: statColor(cand.competence),
                                    }}
                                  >
                                    {cand.competence}
                                  </strong>
                                </span>
                                <span>
                                  Lealtà{' '}
                                  <strong
                                    style={{ color: statColor(cand.loyalty) }}
                                  >
                                    {cand.loyalty}
                                  </strong>
                                </span>
                                <span>
                                  Integrità{' '}
                                  <strong
                                    style={{ color: statColor(cand.integrity) }}
                                  >
                                    {cand.integrity}
                                  </strong>
                                </span>
                              </div>

                              {cand.traits.length > 0 && (
                                <div
                                  style={{
                                    display: 'flex',
                                    flexWrap: 'wrap',
                                    gap: 4,
                                  }}
                                >
                                  {cand.traits.map((tId) => (
                                    <TraitPill key={tId} traitId={tId} compact />
                                  ))}
                                </div>
                              )}
                            </div>

                            <div
                              style={{
                                display: 'flex',
                                flexDirection: 'column',
                                gap: 5,
                                flexShrink: 0,
                              }}
                            >
                      <button
                        type="button"
                        className="btn btn-primary btn-sm"
                        disabled={
                          !isGov ||
                          nation.politicalCapital < appointCostInfo.cost
                        }
                        title={
                          !isGov
                            ? govActionTooltip
                            : nation.politicalCapital < appointCostInfo.cost
                              ? `Servono ${appointCostInfo.cost} CP (disponibili: ${Math.floor(
                                  nation.politicalCapital
                                )} CP)`
                              : `Costo nomina: ${appointCostInfo.cost} CP`
                        }
                        onClick={() => {
                          onAppointMinister(appointMinistryId, cand.id);
                          setAppointMinistryId(null);
                        }}
                      >
                        <UserCheck size={12} /> Nomina ({appointCostInfo.cost} CP)
                      </button>
                              <button
                                type="button"
                                className="btn btn-secondary btn-sm"
                                onClick={() => setDossierPoliticianId(cand.id)}
                              >
                                Dossier
                              </button>
                            </div>
                          </div>
                        );
                      }
                    )
                  )}
                </div>
              </div>

              <div
                className="modal-footer"
                style={{
                  justifyContent: 'space-between',
                  background: 'rgba(14, 18, 23, 0.92)',
                }}
              >
                <span className="num" style={{ fontSize: 11, color: '#9ea8b3' }}>
                  Costo rimpasto:{' '}
                  <strong
                    style={{
                      color:
                        nation.politicalCapital >= appointCostInfo.cost
                          ? '#c8ae74'
                          : '#c25d5d',
                    }}
                  >
                    {appointCostInfo.cost} CP
                  </strong>
                  {appointCostInfo.dismissingLoyalAlly
                    ? ' (sostituzione alleato fedele)'
                    : ''}{' '}
                  · Disponibili: {Math.floor(nation.politicalCapital)} CP
                </span>
                <button
                  type="button"
                  className="btn btn-secondary btn-sm"
                  onClick={() => setAppointMinistryId(null)}
                >
                  Chiudi
                </button>
              </div>
            </div>
          </div>,
          document.body
        )}

      {/* ====================================================================
          MODAL 2: FULL CHARACTER DOSSIER MODAL (Portal to document.body)
         ==================================================================== */}
      {dossierPolitician &&
        typeof document !== 'undefined' &&
        createPortal(
          (() => {
            const p = dossierPolitician;
            const pInfo = resolveParty(p);
            const roleHeading =
              p.ministryId === 'head_of_government'
                ? nation.leaderTitle
                : p.ministryId
                  ? MINISTRY_META[p.ministryId].label
                  : p.roleTitle;

            return (
              <div
                className="modal-backdrop"
                onClick={(e) => {
                  if (e.target === e.currentTarget) setDossierPoliticianId(null);
                }}
              >
                <div className="modal-dialog" style={{ maxWidth: 590 }}>
                  {/* Header */}
                  <div
                    className="modal-header"
                    style={{
                      background:
                        'linear-gradient(180deg, rgba(200, 174, 116, 0.13), rgba(20, 25, 31, 0))',
                      padding: '15px 18px 13px',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 8,
                      }}
                    >
                      <FlagBadge iso2={nation.iso2} size={18} />
                      <span
                        style={{
                          fontSize: 10.5,
                          fontWeight: 800,
                          letterSpacing: '0.09em',
                          textTransform: 'uppercase',
                          color: '#c8ae74',
                        }}
                      >
                        Dossier Istituzionale · {nation.name}
                      </span>
                    </div>
                    <button
                      type="button"
                      className="btn btn-ghost btn-icon"
                      onClick={() => setDossierPoliticianId(null)}
                      aria-label="Chiudi dossier"
                    >
                      <X size={16} />
                    </button>
                  </div>

                  {/* Body */}
                  <div
                    className="modal-body"
                    style={{ padding: '16px 18px', gap: 14 }}
                  >
                    {/* Identity Hero */}
                    <div
                      style={{
                        display: 'flex',
                        gap: 14,
                        alignItems: 'flex-start',
                      }}
                    >
                      <PoliticianPortrait
                        politician={p}
                        iso2={nation.iso2}
                        size={92}
                        showFlagBadge
                        rounded={6}
                      />

                      <div style={{ flex: 1, minWidth: 0 }}>
                        <h3
                          style={{
                            margin: 0,
                            fontSize: 19,
                            fontWeight: 800,
                            color: '#ece7da',
                            lineHeight: 1.2,
                          }}
                        >
                          {p.firstName} {p.lastName}
                        </h3>
                        <div
                          style={{
                            fontSize: 12.5,
                            fontWeight: 600,
                            color: p.ministryId ? '#c8ae74' : '#9ea8b3',
                            marginTop: 3,
                          }}
                        >
                          {roleHeading}
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            flexWrap: 'wrap',
                            gap: 6,
                            marginTop: 8,
                          }}
                        >
                          <span className="party-badge">
                            <span
                              className="party-swatch"
                              style={{ background: pInfo.color }}
                            />
                            <span>{pInfo.name}</span>
                          </span>
                          <span
                            style={{
                              fontSize: 11,
                              fontWeight: 600,
                              padding: '3px 8px',
                              borderRadius: 5,
                              background: 'rgba(125, 156, 181, 0.14)',
                              border: '1px solid rgba(125, 156, 181, 0.34)',
                              color: '#b0c6d8',
                            }}
                          >
                            {p.ideologyLabel}
                          </span>
                        </div>

                        <div
                          style={{
                            display: 'flex',
                            flexWrap: 'wrap',
                            alignItems: 'center',
                            gap: 10,
                            marginTop: 8,
                            fontSize: 11.5,
                            color: '#9ea8b3',
                          }}
                        >
                          <span className="num">Età: {p.age} anni</span>
                          <span
                            style={{
                              display: 'inline-flex',
                              alignItems: 'center',
                              gap: 4,
                            }}
                          >
                            <MapPin size={12} color="#707b87" />
                            {p.birthplace}
                          </span>
                          {(p.ministryId !== null || p.tenureDays > 0) && (
                            <span
                              className="num"
                              style={{
                                display: 'inline-flex',
                                alignItems: 'center',
                                gap: 4,
                                color: '#c8ae74',
                              }}
                            >
                              <Clock size={12} />
                              In carica: {p.tenureDays}g
                            </span>
                          )}
                        </div>
                      </div>
                    </div>

                    {/* Scandal Warning inside Dossier */}
                    {p.inScandal && (
                      <div
                        style={{
                          background: 'rgba(194, 93, 93, 0.13)',
                          border: '1px solid rgba(194, 93, 93, 0.48)',
                          borderLeft: '3px solid #c25d5d',
                          borderRadius: 6,
                          padding: '9px 11px',
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 7,
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: 6,
                            fontSize: 11,
                            fontWeight: 800,
                            color: '#dfa0a0',
                            textTransform: 'uppercase',
                          }}
                        >
                          <AlertTriangle size={13} color="#c25d5d" />
                          <span>Scandalo in Corso</span>
                        </div>
                        <div
                          style={{
                            fontSize: 12,
                            color: '#e5cccc',
                            lineHeight: 1.4,
                          }}
                        >
                          {p.scandalHeadline ||
                            'Procedimento pubblico in corso sulla gestione dell’incarico.'}
                        </div>
                        {isGov && p.ministryId && (
                          <div style={{ display: 'flex', gap: 6, flexWrap: 'wrap' }}>
                            <button
                              type="button"
                              className="btn btn-crimson btn-sm"
                              onClick={() => onResolveScandal(p.id, 'dismiss')}
                            >
                              Chiedi Dimissioni
                            </button>
                            <button
                              type="button"
                              className="btn btn-amber btn-sm"
                              onClick={() => onResolveScandal(p.id, 'defend')}
                            >
                              Difendi in TV
                            </button>
                            <button
                              type="button"
                              className="btn btn-secondary btn-sm"
                              onClick={() => onResolveScandal(p.id, 'inquiry')}
                            >
                              Commissione d’Inchiesta
                            </button>
                          </div>
                        )}
                      </div>
                    )}

                    {/* Biography & Institutional Background */}
                    <div
                      style={{
                        background: 'rgba(14, 18, 23, 0.78)',
                        border: '1px solid rgba(154, 165, 177, 0.16)',
                        borderRadius: 6,
                        padding: '10px 12px',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 6,
                      }}
                    >
                      <div
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          textTransform: 'uppercase',
                          letterSpacing: '0.07em',
                          color: '#c8ae74',
                        }}
                      >
                        Profilo Biografico
                      </div>
                      <p
                        style={{
                          margin: 0,
                          fontSize: 12.5,
                          color: '#ece7da',
                          lineHeight: 1.5,
                        }}
                      >
                        {p.bio}
                      </p>
                      <div
                        style={{
                          fontSize: 11.5,
                          color: '#9ea8b3',
                          paddingTop: 5,
                          borderTop: '1px solid rgba(154, 165, 177, 0.12)',
                          lineHeight: 1.4,
                        }}
                      >
                        <strong style={{ color: '#c8ae74', fontWeight: 600 }}>
                          Percorso & Formazione:
                        </strong>{' '}
                        {p.background}
                      </div>
                    </div>

                    {/* 5 Labeled Horizontal Stat Bars */}
                    <div
                      style={{
                        background: 'rgba(27, 33, 41, 0.72)',
                        border: '1px solid rgba(154, 165, 177, 0.16)',
                        borderRadius: 6,
                        padding: '11px 13px',
                        display: 'flex',
                        flexDirection: 'column',
                        gap: 9,
                      }}
                    >
                      <div
                        style={{
                          fontSize: 10,
                          fontWeight: 700,
                          textTransform: 'uppercase',
                          letterSpacing: '0.07em',
                          color: '#9ea8b3',
                        }}
                      >
                        Valutazione Profilo Istituzionale
                      </div>
                      <DossierStatRow
                        label="Competenza"
                        value={p.competence}
                        hint="Efficacia tecnica e gestione del dicastero"
                      />
                      <DossierStatRow
                        label="Lealtà"
                        value={p.loyalty}
                        hint="Coesione con la linea dell’Esecutivo"
                      />
                      <DossierStatRow
                        label="Carisma"
                        value={p.charisma}
                        hint="Impatto mediatico e consenso pubblico"
                      />
                      <DossierStatRow
                        label="Integrità"
                        value={p.integrity}
                        hint="Resistenza a scandali e pressioni"
                      />
                      <DossierStatRow
                        label="Ambizione"
                        value={p.ambition}
                        hint="Spinta personale e peso politico"
                        neutral
                      />
                    </div>

                    {/* Trait Breakdown Cards */}
                    {p.traits.length > 0 && (
                      <div
                        style={{
                          display: 'flex',
                          flexDirection: 'column',
                          gap: 7,
                        }}
                      >
                        <div
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: 5,
                            fontSize: 10,
                            fontWeight: 700,
                            textTransform: 'uppercase',
                            letterSpacing: '0.07em',
                            color: '#9ea8b3',
                          }}
                        >
                          <Award size={12} color="#c8ae74" />
                          <span>Tratti & Qualità Politiche</span>
                        </div>
                        {p.traits.map((tId) => {
                          const tm = TRAIT_META[tId];
                          if (!tm) return null;
                          const st = getTraitStyle(tm.tone);
                          return (
                            <div
                              key={tId}
                              style={{
                                background: 'rgba(14, 18, 23, 0.78)',
                                border: `1px solid ${st.border}`,
                                borderLeft: `3px solid ${st.color}`,
                                borderRadius: 6,
                                padding: '8px 11px',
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
                                <span
                                  style={{
                                    fontSize: 12.5,
                                    fontWeight: 700,
                                    color: '#ece7da',
                                  }}
                                >
                                  {tm.label}
                                </span>
                                <span
                                  style={{
                                    fontSize: 9.5,
                                    fontWeight: 700,
                                    textTransform: 'uppercase',
                                    padding: '1px 6px',
                                    borderRadius: 4,
                                    background: st.bg,
                                    color: st.color,
                                  }}
                                >
                                  {st.label}
                                </span>
                              </div>
                              <div
                                style={{
                                  fontSize: 11.5,
                                  color: '#9ea8b3',
                                  marginTop: 3,
                                  lineHeight: 1.4,
                                }}
                              >
                                {tm.description}
                              </div>
                              <div
                                style={{
                                  fontSize: 11,
                                  fontWeight: 600,
                                  color: st.color,
                                  marginTop: 4,
                                }}
                              >
                                {tm.effectsSummary}
                              </div>
                            </div>
                          );
                        })}
                      </div>
                    )}
                  </div>

                  {/* Dossier Modal Footer with Quick Government Actions */}
                  <div
                    className="modal-footer"
                    style={{
                      justifyContent: 'space-between',
                      background: 'rgba(14, 18, 23, 0.94)',
                      flexWrap: 'wrap',
                    }}
                  >
                    <div
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: 7,
                        flexWrap: 'wrap',
                      }}
                    >
                      {isGov &&
                        p.ministryId &&
                        p.ministryId !== 'head_of_government' && (
                          <>
                            <button
                              type="button"
                              className="btn btn-crimson btn-sm"
                              onClick={() => {
                                onDismissMinister(p.ministryId!);
                              }}
                            >
                              <UserMinus size={12} /> Revoca Incarico
                            </button>
                            <button
                              type="button"
                              className="btn btn-secondary btn-sm"
                              onClick={() => {
                                const mId = p.ministryId!;
                                setDossierPoliticianId(null);
                                openReplacementModal(mId);
                              }}
                            >
                              <RefreshCw size={12} /> Sostituisci
                            </button>
                          </>
                        )}

                      {isGov && !p.ministryId && (
                        <>
                          <select
                            className="select"
                            value={dossierQuickMinistry}
                            onChange={(e) =>
                              setDossierQuickMinistry(
                                e.target.value as MinistryId
                              )
                            }
                            style={{
                              width: 'auto',
                              minWidth: 165,
                              padding: '5px 8px',
                              fontSize: 11.5,
                            }}
                          >
                            {cabinetMinistries.map((mId) => (
                              <option key={mId} value={mId}>
                                {MINISTRY_META[mId].shortLabel}
                              </option>
                            ))}
                          </select>
                          <button
                            type="button"
                            className="btn btn-primary btn-sm"
                            onClick={() => {
                              onAppointMinister(dossierQuickMinistry, p.id);
                            }}
                          >
                            <UserCheck size={12} /> Nomina
                          </button>
                        </>
                      )}
                    </div>

                    <button
                      type="button"
                      className="btn btn-secondary btn-sm"
                      onClick={() => setDossierPoliticianId(null)}
                    >
                      Chiudi Dossier
                    </button>
                  </div>
                </div>
              </div>
            );
          })(),
          document.body
        )}
    </div>
  );
};

export const GovernmentPanel = React.memo(GovernmentPanelInner);
