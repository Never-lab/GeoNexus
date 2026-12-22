import React, { useCallback, useEffect, useMemo, useState } from 'react';
import {
  CheckCircle2,
  FileText,
  Gavel,
  Scale,
  Users,
  Vote,
  AlertOctagon,
} from 'lucide-react';
import {
  CampaignActionId,
  CampaignPlankId,
  LawDefinition,
  Nation,
  VoteForecast,
  WorldState,
} from '../engine/types';
import { formatSimDate, SOCIAL_GROUP_META } from '../engine/constants';
import { LAWS } from '../data/laws';
import { ParliamentHemicycle } from './ParliamentHemicycle';
import { CampaignPanel } from './CampaignPanel';

interface PoliticsPanelProps {
  world: WorldState;
  nation: Nation;
  initialSubTab?: 'situation' | 'laws' | 'groups' | 'elections';
  getVoteForecast: (nation: Nation, law: LawDefinition, concessionsBoost?: number) => VoteForecast;
  onProposeLaw: (lawId: string, useConcessions: boolean) => void;
  onOppositionAction: (action: 'rally' | 'no_confidence' | 'media_campaign' | 'shadow_budget') => void;
  onToggleCampaignPlank: (plankId: CampaignPlankId) => void;
  onExecuteCampaignAction: (actionId: CampaignActionId) => void;
  onCallSnapElection: () => void;
}

const POLITICS_TABS: Array<{
  id: 'situation' | 'laws' | 'groups' | 'elections';
  label: string;
  Icon: typeof Scale;
}> = [
  { id: 'situation', label: 'Aula', Icon: Scale },
  { id: 'laws', label: 'Leggi', Icon: FileText },
  { id: 'groups', label: 'Società', Icon: Users },
  { id: 'elections', label: 'Campagna', Icon: Vote },
];

const LAW_CATEGORIES = [
  { id: 'all', label: 'Tutte' },
  { id: 'energy', label: 'Energia' },
  { id: 'economy', label: 'Economia' },
  { id: 'social', label: 'Sociale' },
  { id: 'institutions', label: 'Istituzioni' },
  { id: 'diplomacy', label: 'UE / Estero' },
] as const;

const PoliticsPanelInner: React.FC<PoliticsPanelProps> = ({
  world,
  nation,
  initialSubTab,
  getVoteForecast,
  onProposeLaw,
  onOppositionAction,
  onToggleCampaignPlank,
  onExecuteCampaignAction,
  onCallSnapElection,
}) => {
  const [tab, setTab] = useState<'situation' | 'laws' | 'groups' | 'elections'>(
    initialSubTab ?? (world.playerRole === 'opposition' ? 'elections' : 'situation')
  );
  const [selectedLawId, setSelectedLawId] = useState<string>(LAWS[0].id);
  const [useConcessions, setUseConcessions] = useState<boolean>(false);
  const [categoryFilter, setCategoryFilter] = useState<string>('all');

  useEffect(() => {
    if (initialSubTab) {
      setTab(initialSubTab);
    }
  }, [initialSubTab]);

  const selectedLaw = useMemo(
    () => LAWS.find((l) => l.id === selectedLawId) ?? LAWS[0],
    [selectedLawId]
  );
  const forecast = useMemo(
    () =>
      tab === 'laws'
        ? getVoteForecast(nation, selectedLaw, useConcessions ? 0.28 : 0)
        : null,
    [tab, getVoteForecast, nation, selectedLaw, useConcessions]
  );

  const isGov = world.playerRole === 'government';
  const daysToElection = Math.max(0, nation.nextElectionDay - world.day);

  const filteredLaws = useMemo(
    () => LAWS.filter((l) => categoryFilter === 'all' || l.category === categoryFilter),
    [categoryFilter]
  );

  const sortedParties = useMemo(
    () => [...nation.parties].sort((a, b) => b.seats - a.seats),
    [nation.parties]
  );

  const activeLawSet = useMemo(() => new Set(nation.activeLawIds), [nation.activeLawIds]);
  const allianceSet = useMemo(() => new Set(nation.alliances), [nation.alliances]);

  const isLawActive = (id: string) => activeLawSet.has(id);
  const isLawBlockedByExclusive = (law: LawDefinition) =>
    (law.exclusiveWith ?? []).some((ex) => activeLawSet.has(ex));
  const isLawBlockedByAlliance = (law: LawDefinition) =>
    law.requiresAlliance ? !allianceSet.has(law.requiresAlliance) : false;

  const handleNoConfidence = useCallback(
    () => onOppositionAction('no_confidence'),
    [onOppositionAction]
  );

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 12 }}>
      {/* Political Sub-Tabs (Geoplanetical inspired) */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(4, 1fr)', gap: 5 }}>
        {POLITICS_TABS.map(({ id, label, Icon }) => (
          <button
            key={id}
            className={`btn ${tab === id ? 'btn-primary' : 'btn-ghost'}`}
            style={{ justifyContent: 'center', fontSize: 11.5, padding: '6px 6px' }}
            onClick={() => setTab(id)}
          >
            <Icon size={13} /> {label}
          </button>
        ))}
      </div>

      {(tab === 'situation' || tab === 'laws') && (
        <ParliamentHemicycle
          parties={nation.parties}
          totalSeats={nation.totalSeats}
          forecast={tab === 'laws' ? forecast : null}
        />
      )}

      {tab === 'situation' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 8 }}>
            <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 10, padding: '9px 10px' }}>
              <div style={{ fontSize: 10, color: '#94a3b8' }}>CAPITALE POLITICO</div>
              <div className="num" style={{ fontSize: 18, fontWeight: 700, color: '#c8ae74' }}>
                {Math.round(nation.politicalCapital)} <span style={{ fontSize: 11, color: '#707b87' }}>/ 100</span>
              </div>
            </div>
            <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 10, padding: '9px 10px' }}>
              <div style={{ fontSize: 10, color: '#9ea8b3' }}>CONSENSO</div>
              <div className="num" style={{ fontSize: 18, fontWeight: 700, color: nation.approvalPct >= 45 ? '#6ea87d' : '#c25d5d' }}>
                {nation.approvalPct.toFixed(0)}%
              </div>
            </div>
            <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 10, padding: '9px 10px' }}>
              <div style={{ fontSize: 10, color: '#94a3b8' }}>PROSSIME ELEZIONI</div>
              <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#f1f5f9', marginTop: 2 }}>
                {daysToElection}g
              </div>
              <div style={{ fontSize: 10, color: '#64748b' }}>{formatSimDate(nation.nextElectionDay)}</div>
            </div>
          </div>

          <div style={{ background: 'var(--bg-card)', border: '1px solid var(--border-subtle)', borderRadius: 12, padding: '12px 14px' }}>
            <div style={{ fontSize: 12, fontWeight: 700, textTransform: 'uppercase', color: '#e2e8f0', marginBottom: 8 }}>
              Partiti in Parlamento
            </div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
              {sortedParties.map((p) => (
                  <div
                    key={p.id}
                    style={{
                      display: 'flex',
                      justifyContent: 'space-between',
                      alignItems: 'center',
                      padding: '7px 10px',
                      borderRadius: 8,
                      background: 'rgba(14, 18, 23, 0.62)',
                      border: p.isPlayerParty ? '1px solid rgba(200, 174, 116, 0.5)' : '1px solid rgba(154, 165, 177, 0.14)',
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
                      <span style={{ width: 10, height: 10, borderRadius: '50%', background: p.color }} />
                      <div>
                        <div style={{ fontSize: 12.5, fontWeight: 600, color: '#ece7da' }}>
                          {p.name}{' '}
                          {p.isPlayerParty && (
                            <span style={{ fontSize: 10, color: '#c8ae74', marginLeft: 4 }}>(TU)</span>
                          )}
                        </div>
                        <div style={{ fontSize: 10.5, color: '#94a3b8' }}>
                          {p.inCoalition ? 'Coalizione di Governo' : 'Opposizione'} · Sondaggi: {p.supportPct.toFixed(1)}%
                        </div>
                      </div>
                    </div>
                    <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#e2e8f0' }}>
                      {p.seats} <span style={{ fontSize: 10, color: '#64748b' }}>seggi</span>
                    </div>
                  </div>
                ))}
            </div>
          </div>
        </div>
      )}

      {tab === 'laws' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
          {/* Selected Law Forecast Inspector */}
          {forecast && (
            <div
              style={{
                background: 'rgba(15, 24, 44, 0.92)',
                border: `1px solid ${forecast.willPass ? 'rgba(16, 185, 129, 0.42)' : 'rgba(244, 63, 94, 0.42)'}`,
                borderRadius: 12,
                padding: '12px 14px',
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', gap: 8 }}>
                <div>
                  <div style={{ fontSize: 13.5, fontWeight: 700, color: '#f8fafc' }}>{selectedLaw.title}</div>
                  <div style={{ fontSize: 11.5, color: '#94a3b8', marginTop: 3, lineHeight: 1.4 }}>
                    {selectedLaw.description}
                  </div>
                </div>
                <span
                  className="num"
                  style={{
                    fontSize: 11,
                    fontWeight: 700,
                    padding: '3px 8px',
                    borderRadius: 6,
                    whiteSpace: 'nowrap',
                    background: 'rgba(200, 174, 116, 0.16)',
                    color: '#dfd0a6',
                  }}
                >
                  CP: {selectedLaw.politicalCost + (useConcessions ? 10 : 0)}
                </span>
              </div>

              <ul style={{ margin: '8px 0 10px 16px', padding: 0, fontSize: 11, color: '#cbd5e1', lineHeight: 1.5 }}>
                {selectedLaw.effectsSummary.map((ef, idx) => (
                  <li key={idx}>{ef}</li>
                ))}
              </ul>

              <label
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: 8,
                  fontSize: 11.5,
                  color: '#fbbf24',
                  marginBottom: 10,
                  cursor: 'pointer',
                }}
              >
                <input
                  type="checkbox"
                  checked={useConcessions}
                  onChange={(e) => setUseConcessions(e.target.checked)}
                />
                Negozia emendamenti e concessioni in aula (+10 CP, -$3B cassa → spinge i partiti indecisi verso il SÌ)
              </label>

              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10 }}>
                <div style={{ fontSize: 11.5, color: forecast.willPass ? '#34d399' : '#fb7185', fontWeight: 600 }}>
                  {forecast.willPass
                    ? `Prevista approvazione (${forecast.yesSeats} Sì vs ${forecast.noSeats} No)`
                    : `Rischio bocciatura (${forecast.yesSeats} Sì vs ${forecast.noSeats} No)`}
                </div>
                <button
                  className="btn btn-primary"
                  disabled={
                    !isGov ||
                    isLawActive(selectedLaw.id) ||
                    isLawBlockedByExclusive(selectedLaw) ||
                    isLawBlockedByAlliance(selectedLaw) ||
                    nation.politicalCapital < selectedLaw.politicalCost + (useConcessions ? 10 : 0)
                  }
                  onClick={() => onProposeLaw(selectedLaw.id, useConcessions)}
                >
                  <Gavel size={14} />{' '}
                  {isLawActive(selectedLaw.id) ? 'Già in Vigore' : 'Porta al Voto'}
                </button>
              </div>
            </div>
          )}

          {/* Category Filter */}
          <div style={{ display: 'flex', gap: 5, flexWrap: 'wrap' }}>
            {LAW_CATEGORIES.map((c) => (
              <button
                key={c.id}
                className={`btn ${categoryFilter === c.id ? 'btn-primary' : 'btn-ghost'}`}
                style={{ fontSize: 11, padding: '4px 9px' }}
                onClick={() => setCategoryFilter(c.id)}
              >
                {c.label}
              </button>
            ))}
          </div>

          {/* Laws List */}
          <div style={{ display: 'flex', flexDirection: 'column', gap: 6 }}>
            {filteredLaws.map((law) => {
              const active = isLawActive(law.id);
              const selected = law.id === selectedLaw.id;
              const blocked = isLawBlockedByExclusive(law) || isLawBlockedByAlliance(law);
              return (
                <div
                  key={law.id}
                  className="perf-list-card"
                  onClick={() => setSelectedLawId(law.id)}
                  style={{
                    cursor: 'pointer',
                    padding: '9px 11px',
                    borderRadius: 9,
                    background: selected ? 'rgba(200, 174, 116, 0.14)' : 'rgba(14, 18, 23, 0.6)',
                    border: selected
                      ? '1px solid rgba(200, 174, 116, 0.52)'
                      : active
                        ? '1px solid rgba(110, 168, 125, 0.38)'
                        : '1px solid rgba(148, 163, 184, 0.14)',
                    opacity: blocked ? 0.55 : 1,
                  }}
                >
                  <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                    <span style={{ fontSize: 12.5, fontWeight: 600, color: '#f1f5f9' }}>{law.title}</span>
                    {active ? (
                      <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4, fontSize: 10.5, color: '#34d399', fontWeight: 700 }}>
                        <CheckCircle2 size={13} /> ATTIVA
                      </span>
                    ) : (
                      <span className="num" style={{ fontSize: 11, color: '#94a3b8' }}>
                        {law.politicalCost} CP
                      </span>
                    )}
                  </div>
                </div>
              );
            })}
          </div>
        </div>
      )}

      {tab === 'groups' && (
        <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
          {nation.activeStrikes.length > 0 && (
            <div
              style={{
                background: 'rgba(244, 63, 94, 0.14)',
                border: '1px solid rgba(244, 63, 94, 0.4)',
                borderRadius: 10,
                padding: '9px 12px',
              }}
            >
              <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, fontWeight: 700, color: '#fda4af' }}>
                <AlertOctagon size={14} /> Scioperi Attivi ({nation.activeStrikes.length})
              </div>
              {nation.activeStrikes.map((st, idx) => (
                <div key={idx} style={{ fontSize: 11.5, color: '#fecdd3', marginTop: 3 }}>
                  • Settore <strong>{st.sector}</strong> — ancora {st.daysLeft} giorni (riduce produzione e gettito)
                </div>
              ))}
            </div>
          )}

          {nation.socialGroups.map((g) => {
            const meta = SOCIAL_GROUP_META[g.id];
            return (
              <div
                key={g.id}
                className="perf-list-card"
                style={{
                  background: 'var(--bg-card)',
                  border: '1px solid var(--border-subtle)',
                  borderRadius: 10,
                  padding: '10px 12px',
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                  <div>
                    <span style={{ fontSize: 13, fontWeight: 600, color: '#f1f5f9' }}>{g.name}</span>
                    <span className="num" style={{ fontSize: 11, color: '#64748b', marginLeft: 6 }}>
                      ({g.sharePct}% elettorato)
                    </span>
                  </div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: 10 }}>
                    <span className="num" style={{ fontSize: 11, color: g.strikeRisk > 50 ? '#fb7185' : '#94a3b8' }}>
                      Rischio sciopero: {Math.round(g.strikeRisk)}%
                    </span>
                    <span
                      className="num"
                      style={{
                        fontSize: 14,
                        fontWeight: 700,
                        color: g.approval >= 55 ? '#10b981' : g.approval >= 38 ? '#f59e0b' : '#f43f5e',
                      }}
                    >
                      {Math.round(g.approval)}%
                    </span>
                  </div>
                </div>
                <div style={{ height: 5, borderRadius: 99, background: 'rgba(148,163,184,0.16)', marginTop: 6, overflow: 'hidden' }}>
                  <div
                    style={{
                      width: `${Math.max(2, Math.min(100, g.approval))}%`,
                      height: '100%',
                      background: meta.color,
                    }}
                  />
                </div>
                <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 10.5, color: '#64748b', marginTop: 5 }}>
                  <span>Priorità: {g.priorityLabel}</span>
                  <span className="num">Potere d’acquisto: {Math.round(g.disposableIncomeIdx)}</span>
                </div>
              </div>
            );
          })}
        </div>
      )}

      {tab === 'elections' && (
        <CampaignPanel
          world={world}
          nation={nation}
          onTogglePlank={onToggleCampaignPlank}
          onExecuteAction={onExecuteCampaignAction}
          onCallSnapElection={onCallSnapElection}
          onNoConfidence={handleNoConfidence}
        />
      )}
    </div>
  );
};

export const PoliticsPanel = React.memo(PoliticsPanelInner);
