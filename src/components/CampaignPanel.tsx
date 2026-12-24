import React, { useMemo } from 'react';
import {
  Award,
  CalendarClock,
  CheckCircle2,
  Coins,
  Flame,
  Megaphone,
  ShieldCheck,
  Sparkles,
  Target,
  TrendingUp,
  Vote,
  XCircle,
} from 'lucide-react';
import {
  CAMPAIGN_ACTIONS,
  CAMPAIGN_PLANKS,
  MAX_CAMPAIGN_PLANKS,
  evaluateManifestoSynergy,
  getCareerRankMeta,
  getNextCareerRankMeta,
  projectElectionSeats,
} from '../engine/campaign';
import { formatSimDate, SOCIAL_GROUP_META } from '../engine/constants';
import {
  CampaignActionId,
  CampaignPlankId,
  Nation,
  WorldState,
} from '../engine/types';
import { PoliticianPortrait } from './PoliticianPortrait';

export interface CampaignPanelProps {
  world: WorldState;
  nation: Nation;
  onTogglePlank: (plankId: CampaignPlankId) => void;
  onExecuteAction: (actionId: CampaignActionId) => void;
  onCallSnapElection: () => void;
  onNoConfidence: () => void;
  onOpenAula?: () => void;
}

const PLANK_TOP_TARGETS: Record<string, string> = Object.fromEntries(
  CAMPAIGN_PLANKS.map((plank) => [
    plank.id,
    Object.entries(plank.groupAppeal)
      .filter(([, v]) => (v ?? 0) >= 2.2)
      .slice(0, 2)
      .map(([gid]) => SOCIAL_GROUP_META[gid as keyof typeof SOCIAL_GROUP_META]?.name ?? gid)
      .join(', '),
  ])
);

const CampaignPanelInner: React.FC<CampaignPanelProps> = ({
  world,
  nation,
  onTogglePlank,
  onExecuteAction,
  onCallSnapElection,
  onNoConfidence,
  onOpenAula,
}) => {
  const career = world.career;
  const campaign = world.campaign;
  const isGov = world.playerRole === 'government';
  const daysToElection = Math.max(0, nation.nextElectionDay - world.day);

  const playerParty = useMemo(
    () =>
      nation.parties.find((p) => p.id === career?.partyId) ??
      nation.parties.find((p) => p.isPlayerParty) ??
      nation.parties[0],
    [nation.parties, career?.partyId]
  );

  const playerPolitician = useMemo(
    () =>
      (nation.politicians ?? []).find((p) => p.id === career?.politicianId) ??
      (nation.politicians ?? [])[0] ??
      null,
    [nation.politicians, career?.politicianId]
  );

  const selectedPlanks = campaign?.selectedPlanks ?? [];
  const selectedPlankSet = useMemo(() => new Set(selectedPlanks), [selectedPlanks]);
  const synergy = useMemo(
    () => evaluateManifestoSynergy(nation, playerParty, selectedPlanks),
    [nation, playerParty, selectedPlanks]
  );
  const projection = useMemo(() => projectElectionSeats(nation), [nation]);
  const topProjectedParties = useMemo(() => projection.parties.slice(0, 6), [projection.parties]);
  const recentCampaignLog = useMemo(() => (campaign?.log ?? []).slice(0, 6), [campaign?.log]);

  const rankMeta = career ? getCareerRankMeta(career.rank) : null;
  const nextRank = career ? getNextCareerRankMeta(career.rank) : null;
  const xpProgressPct = useMemo(() => {
    if (!career || !rankMeta) return 100;
    if (!nextRank) return 100;
    const span = Math.max(1, nextRank.minXp - rankMeta.minXp);
    return Math.max(4, Math.min(100, ((career.careerXp - rankMeta.minXp) / span) * 100));
  }, [career, rankMeta, nextRank]);

  const pollHistory = campaign?.pollHistory ?? [];
  const sparkPoints = useMemo(() => {
    if (pollHistory.length < 2) return null;
    const vals = pollHistory.map((p) => p.playerSupportPct);
    const minV = Math.max(0, Math.min(...vals) - 2);
    const maxV = Math.min(70, Math.max(...vals) + 2);
    const range = Math.max(2, maxV - minV);
    const w = 180;
    const h = 34;
    return pollHistory
      .map((pt, i) => {
        const x = (i / (pollHistory.length - 1)) * w;
        const y = h - ((pt.playerSupportPct - minV) / range) * h;
        return `${x.toFixed(1)},${y.toFixed(1)}`;
      })
      .join(' ');
  }, [pollHistory]);

  const canToppleGov = nation.approvalPct < 42 || nation.stabilityPct < 45;
  const canSnapElection = isGov && daysToElection > 95 && nation.politicalCapital >= 15;

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 11 }}>
      {/* Politician Career Card */}
      <div
        style={{
          background: 'rgba(20, 25, 32, 0.94)',
          border: '1px solid rgba(200, 174, 116, 0.42)',
          borderRadius: 10,
          padding: '11px 13px',
          display: 'flex',
          flexDirection: 'column',
          gap: 9,
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 11 }}>
          {playerPolitician && (
            <PoliticianPortrait politician={playerPolitician} iso2={nation.iso2} size={54} />
          )}
          <div style={{ flex: 1, minWidth: 0 }}>
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 6 }}>
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 800,
                  letterSpacing: '0.08em',
                  textTransform: 'uppercase',
                  color: '#c8ae74',
                }}
              >
                <Award size={11} style={{ verticalAlign: '-1px', marginRight: 4 }} />
                {rankMeta?.title ?? 'Carriera Politica'}
              </span>
              <span
                className="num"
                style={{
                  fontSize: 10.5,
                  fontWeight: 700,
                  padding: '2px 7px',
                  borderRadius: 4,
                  background:
                    daysToElection <= 180
                      ? 'rgba(201, 163, 89, 0.2)'
                      : 'rgba(154, 165, 177, 0.14)',
                  border:
                    daysToElection <= 180
                      ? '1px solid rgba(201, 163, 89, 0.5)'
                      : '1px solid rgba(154, 165, 177, 0.22)',
                  color: daysToElection <= 180 ? '#e5d4a6' : '#cbd5e1',
                }}
              >
                <CalendarClock size={10} style={{ verticalAlign: '-1px', marginRight: 4 }} />
                Voto tra {daysToElection}g
              </span>
            </div>

            <div style={{ fontSize: 14.5, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
              {playerPolitician
                ? `${playerPolitician.firstName} ${playerPolitician.lastName}`
                : 'Leader del Partito'}
            </div>

            <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginTop: 2, flexWrap: 'wrap' }}>
              {playerParty && (
                <span
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: 5,
                    fontSize: 11,
                    fontWeight: 600,
                    color: '#d8d2c3',
                  }}
                >
                  <span
                    style={{
                      width: 8,
                      height: 8,
                      borderRadius: '50%',
                      background: playerParty.color,
                    }}
                  />
                  {playerParty.name} ({playerParty.shortName})
                </span>
              )}
              <span style={{ fontSize: 10.5, color: '#8e98a3' }}>
                · {isGov ? 'Al Governo' : 'All’Opposizione'}
              </span>
            </div>
          </div>
        </div>

        {/* Career XP Progress Bar */}
        {career && (
          <div>
            <div
              style={{
                display: 'flex',
                justifyContent: 'space-between',
                fontSize: 10,
                color: '#9aa4ae',
                marginBottom: 4,
              }}
            >
              <span>{rankMeta?.cpBonusLabel}</span>
              <span className="num" style={{ color: '#dfd0a6', fontWeight: 700 }}>
                {career.careerXp} XP{nextRank ? ` / ${nextRank.minXp} (${nextRank.title})` : ' · MAX'}
              </span>
            </div>
            <div
              style={{
                height: 5,
                borderRadius: 99,
                background: 'rgba(154, 165, 177, 0.16)',
                overflow: 'hidden',
              }}
            >
              <div
                style={{
                  width: `${xpProgressPct}%`,
                  height: '100%',
                  background: 'linear-gradient(90deg, #a78e56, #dfc78e)',
                  transition: 'width 260ms ease',
                }}
              />
            </div>
          </div>
        )}

        {/* Key Campaign Metrics */}
        <div
          className="num"
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
            gap: 6,
          }}
        >
          <div
            style={{
              background: 'rgba(13, 17, 22, 0.78)',
              border: '1px solid rgba(154, 165, 177, 0.14)',
              borderRadius: 6,
              padding: '6px 8px',
            }}
          >
            <div style={{ fontSize: 9.5, color: '#8e98a3' }}>SONDAGGIO</div>
            <div style={{ fontSize: 14, fontWeight: 800, color: '#e5d4a6' }}>
              {(playerParty?.supportPct ?? 0).toFixed(1)}%
            </div>
          </div>
          <div
            style={{
              background: 'rgba(13, 17, 22, 0.78)',
              border: '1px solid rgba(154, 165, 177, 0.14)',
              borderRadius: 6,
              padding: '6px 8px',
            }}
          >
            <div style={{ fontSize: 9.5, color: '#8e98a3' }}>FONDI</div>
            <div style={{ fontSize: 14, fontWeight: 800, color: '#74a882' }}>
              ${(career?.campaignFundsM ?? 0).toFixed(1)}M
            </div>
          </div>
          <div
            style={{
              background: 'rgba(13, 17, 22, 0.78)',
              border: '1px solid rgba(154, 165, 177, 0.14)',
              borderRadius: 6,
              padding: '6px 8px',
            }}
          >
            <div style={{ fontSize: 9.5, color: '#8e98a3' }}>SLANCIO</div>
            <div
              style={{
                fontSize: 14,
                fontWeight: 800,
                color:
                  (campaign?.momentum ?? 0) >= 3
                    ? '#74a882'
                    : (campaign?.momentum ?? 0) < 0
                      ? '#c76868'
                      : '#d8d2c3',
              }}
            >
              {(campaign?.momentum ?? 0) >= 0 ? '+' : ''}
              {(campaign?.momentum ?? 0).toFixed(0)}
            </div>
          </div>
          <div
            style={{
              background: 'rgba(13, 17, 22, 0.78)',
              border: '1px solid rgba(154, 165, 177, 0.14)',
              borderRadius: 6,
              padding: '6px 8px',
            }}
          >
            <div style={{ fontSize: 9.5, color: '#8e98a3' }}>CREDIBILITÀ</div>
            <div style={{ fontSize: 14, fontWeight: 800, color: '#9ab4c8' }}>
              {career?.credibility ?? 75}%
            </div>
          </div>
        </div>
      </div>

      {/* Live Poll & Projected Seats */}
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: 10,
          padding: '10px 12px',
          display: 'flex',
          flexDirection: 'column',
          gap: 8,
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
          <div>
            <div style={{ fontSize: 11.5, fontWeight: 800, textTransform: 'uppercase', color: '#ece7da' }}>
              <TrendingUp size={12} style={{ verticalAlign: '-1px', marginRight: 5, color: '#c8ae74' }} />
              Proiezione Seggi & Sondaggi Live
            </div>
            <div style={{ fontSize: 10.5, color: '#9aa4ae', marginTop: 1 }}>
              Soglia maggioranza: <strong style={{ color: '#ece7da' }}>{projection.majorityNeeded}</strong>/{nation.totalSeats} seggi · Data voto: {formatSimDate(nation.nextElectionDay)}
            </div>
          </div>
          {sparkPoints && (
            <svg width="96" height="28" viewBox="0 0 180 34" aria-label="Andamento sondaggi">
              <polyline
                fill="none"
                stroke="#c8ae74"
                strokeWidth="3"
                strokeLinecap="round"
                strokeLinejoin="round"
                points={sparkPoints}
              />
            </svg>
          )}
        </div>

        {/* Coalitions majority meter */}
        <div style={{ display: 'flex', flexDirection: 'column', gap: 5 }}>
          {topProjectedParties.map((p) => (
            <div key={p.partyId} style={{ display: 'flex', flexDirection: 'column', gap: 2 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11 }}>
                <span style={{ color: p.isPlayerParty ? '#e5d4a6' : '#d5dce3', fontWeight: p.isPlayerParty ? 700 : 500 }}>
                  <span
                    style={{
                      display: 'inline-block',
                      width: 8,
                      height: 8,
                      borderRadius: '50%',
                      background: p.color,
                      marginRight: 6,
                    }}
                  />
                  {p.shortName}
                  {p.isPlayerParty ? ' (TU)' : ''}{' '}
                  <span style={{ fontSize: 10, color: '#7c8691' }}>
                    · {p.inCoalition ? 'Gov' : 'Opp'}
                  </span>
                </span>
                <span className="num" style={{ color: '#ece7da', fontWeight: 700 }}>
                  {p.supportPct.toFixed(1)}%{' '}
                  <span style={{ color: '#9aa4ae', fontWeight: 500 }}>
                    ({p.projectedSeats} seggi)
                  </span>
                </span>
              </div>
              <div style={{ height: 4, borderRadius: 99, background: 'rgba(154,165,177,0.14)', overflow: 'hidden' }}>
                <div
                  style={{
                    width: `${Math.min(100, p.supportPct * 1.9)}%`,
                    height: '100%',
                    background: p.color,
                  }}
                />
              </div>
            </div>
          ))}
        </div>
      </div>

      {/* Manifesto — Choose up to 3 Propaganda Ideas */}
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: 10,
          padding: '10px 12px',
          display: 'flex',
          flexDirection: 'column',
          gap: 8,
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 8 }}>
          <div>
            <div style={{ fontSize: 11.5, fontWeight: 800, textTransform: 'uppercase', color: '#ece7da' }}>
              <Target size={12} style={{ verticalAlign: '-1px', marginRight: 5, color: '#c8ae74' }} />
              Idee di Propaganda ({selectedPlanks.length}/{MAX_CAMPAIGN_PLANKS})
            </div>
            <div style={{ fontSize: 10.5, color: '#9aa4ae', marginTop: 1 }}>
              Scegli fino a 3 pilastri del tuo programma: amplificano comizi, dibattiti e sondaggi.
            </div>
          </div>
          <span
            className="num"
            style={{
              fontSize: 10.5,
              fontWeight: 700,
              padding: '3px 7px',
              borderRadius: 5,
              background:
                synergy.coherencePct >= 75
                  ? 'rgba(110, 168, 125, 0.18)'
                  : 'rgba(201, 163, 89, 0.16)',
              color: synergy.coherencePct >= 75 ? '#85be93' : '#e5d4a6',
              whiteSpace: 'nowrap',
            }}
          >
            Coerenza {synergy.coherencePct}%
          </span>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 6 }}>
          {CAMPAIGN_PLANKS.map((plank) => {
            const active = selectedPlankSet.has(plank.id);
            const topTargetsText = PLANK_TOP_TARGETS[plank.id] ?? '';

            return (
              <button
                key={plank.id}
                onClick={() => onTogglePlank(plank.id)}
                style={{
                  textAlign: 'left',
                  padding: '8px 9px',
                  borderRadius: 7,
                  background: active
                    ? 'rgba(200, 174, 116, 0.16)'
                    : 'rgba(13, 17, 22, 0.72)',
                  border: active
                    ? '1px solid rgba(200, 174, 116, 0.68)'
                    : '1px solid rgba(154, 165, 177, 0.16)',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: 3,
                  cursor: 'pointer',
                }}
              >
                <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 4 }}>
                  <span style={{ fontSize: 11.5, fontWeight: 700, color: active ? '#f2e8cc' : '#dce2e8' }}>
                    {plank.shortTitle}
                  </span>
                  {active && <CheckCircle2 size={13} color="#c8ae74" style={{ flexShrink: 0 }} />}
                </div>
                <span style={{ fontSize: 10, color: '#94a0ac', lineHeight: 1.3 }}>
                  {plank.tagline}
                </span>
                {topTargetsText && (
                  <span style={{ fontSize: 9.5, color: active ? '#c8ae74' : '#74a882', fontWeight: 600 }}>
                    Target: {topTargetsText}
                  </span>
                )}
              </button>
            );
          })}
        </div>
      </div>

      {/* Propaganda & Campaign Operations */}
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: 10,
          padding: '10px 12px',
          display: 'flex',
          flexDirection: 'column',
          gap: 7,
        }}
      >
        <div style={{ fontSize: 11.5, fontWeight: 800, textTransform: 'uppercase', color: '#ece7da' }}>
          <Megaphone size={12} style={{ verticalAlign: '-1px', marginRight: 5, color: '#c8ae74' }} />
          Operazioni di Propaganda & Campagna
        </div>

        {CAMPAIGN_ACTIONS.map((act) => {
          const readyDay = campaign?.actionCooldowns[act.id] ?? 0;
          const cdLeft = Math.max(0, readyDay - world.day);
          const lackCp = nation.politicalCapital < act.politicalCost;
          const lackFunds = (career?.campaignFundsM ?? 0) < act.fundsCostM;
          const disabled = cdLeft > 0 || lackCp || lackFunds;

          return (
            <div
              key={act.id}
              style={{
                background: 'rgba(13, 17, 22, 0.72)',
                border: '1px solid rgba(154, 165, 177, 0.16)',
                borderRadius: 8,
                padding: '9px 11px',
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                gap: 10,
              }}
            >
              <div style={{ minWidth: 0, flex: 1 }}>
                <div style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>{act.title}</div>
                <div style={{ fontSize: 10.5, color: '#9aa4ae', marginTop: 2, lineHeight: 1.35 }}>
                  {act.description}
                </div>
                <div style={{ display: 'flex', gap: 8, marginTop: 4, flexWrap: 'wrap', fontSize: 10 }}>
                  <span style={{ color: '#c8ae74', fontWeight: 600 }}>{act.targetSummary}</span>
                  {(act.politicalCost > 0 || act.fundsCostM > 0) && (
                    <span className="num" style={{ color: '#8e98a3' }}>
                      Costo: {act.politicalCost} CP
                      {act.fundsCostM > 0 ? ` · $${act.fundsCostM.toFixed(1)}M` : ''}
                    </span>
                  )}
                </div>
              </div>
              <button
                className={`btn btn-sm ${act.id === 'fundraiser_convention' ? 'btn-emerald' : 'btn-primary'}`}
                style={{ minWidth: 88, justifyContent: 'center', flexShrink: 0 }}
                disabled={disabled}
                onClick={() => onExecuteAction(act.id)}
              >
                {cdLeft > 0 ? (
                  `${cdLeft}g`
                ) : act.id === 'fundraiser_convention' ? (
                  <>
                    <Coins size={12} /> Avvia
                  </>
                ) : (
                  <>
                    <Flame size={12} /> Lancia
                  </>
                )}
              </button>
            </div>
          );
        })}

        {/* Institutional Trigger: Snap Election (Government) or Link to Aula (Opposition, Issue #35) */}
        <div
          style={{
            marginTop: 2,
            padding: '9px 11px',
            borderRadius: 8,
            background: isGov ? 'rgba(200, 174, 116, 0.08)' : 'rgba(194, 93, 93, 0.1)',
            border: isGov
              ? '1px solid rgba(200, 174, 116, 0.36)'
              : '1px solid rgba(200, 174, 116, 0.36)',
            display: 'flex',
            justifyContent: 'space-between',
            alignItems: 'center',
            gap: 10,
          }}
        >
          <div style={{ flex: 1 }}>
            <div style={{ fontSize: 12, fontWeight: 700, color: '#ece7da' }}>
              {isGov
                ? 'Sciogli le Camere (Elezioni Anticipate)'
                : 'Azione Parlamentare: Ostruzionismo, Contro-Manovra & Sfiducia'}
            </div>
            <div style={{ fontSize: 10.5, color: '#9aa4ae', marginTop: 2 }}>
              {isGov
                ? 'Sfrutta i sondaggi favorevoli e convoca il voto tra 90 giorni per consolidare la maggioranza (Costo: 15 CP).'
                : `Tutte le mosse d’Aula sono riunite nella scheda Aula. Stato sfiducia: Consenso Gov ${nation.approvalPct.toFixed(0)}% (<42%), Stabilità ${nation.stabilityPct.toFixed(0)}% (<45%).`}
            </div>
          </div>
          {isGov ? (
            <button
              className="btn btn-sm btn-secondary"
              disabled={!canSnapElection}
              onClick={onCallSnapElection}
              style={{ flexShrink: 0 }}
            >
              <Vote size={12} /> Convoca
            </button>
          ) : onOpenAula ? (
            <button
              type="button"
              className="btn btn-sm btn-secondary"
              onClick={onOpenAula}
              style={{ flexShrink: 0 }}
            >
              <Vote size={12} /> Apri Aula →
            </button>
          ) : (
            <button
              className="btn btn-sm btn-danger"
              disabled={!canToppleGov || nation.politicalCapital < 20}
              onClick={onNoConfidence}
              style={{ flexShrink: 0 }}
            >
              <Vote size={12} /> Sfiducia
            </button>
          )}
        </div>
      </div>

      {/* Tracked Election Promises (once elected to Government) */}
      {career && career.promises.length > 0 && (
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: 10,
            padding: '10px 12px',
            display: 'flex',
            flexDirection: 'column',
            gap: 7,
          }}
        >
          <div style={{ fontSize: 11.5, fontWeight: 800, textTransform: 'uppercase', color: '#ece7da' }}>
            <ShieldCheck size={12} style={{ verticalAlign: '-1px', marginRight: 5, color: '#74a882' }} />
            Promesse Elettorali del Mandato
          </div>
          {career.promises.map((pr) => (
            <div
              key={`${pr.plankId}_${pr.madeOnDay}`}
              style={{
                padding: '7px 9px',
                borderRadius: 7,
                background: 'rgba(13, 17, 22, 0.72)',
                border:
                  pr.status === 'fulfilled'
                    ? '1px solid rgba(110, 168, 125, 0.45)'
                    : pr.status === 'broken'
                      ? '1px solid rgba(194, 93, 93, 0.45)'
                      : '1px solid rgba(200, 174, 116, 0.3)',
                display: 'flex',
                justifyContent: 'space-between',
                alignItems: 'center',
                gap: 8,
              }}
            >
              <div>
                <div style={{ fontSize: 11.5, fontWeight: 700, color: '#ece7da' }}>{pr.title}</div>
                <div style={{ fontSize: 10, color: '#9aa4ae', marginTop: 1 }}>{pr.targetSummary}</div>
              </div>
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  whiteSpace: 'nowrap',
                  color:
                    pr.status === 'fulfilled'
                      ? '#74a882'
                      : pr.status === 'broken'
                        ? '#c76868'
                        : '#e5d4a6',
                }}
              >
                {pr.status === 'fulfilled' ? (
                  <>
                    <CheckCircle2 size={12} style={{ verticalAlign: '-2px', marginRight: 3 }} />
                    Mantenuta
                  </>
                ) : pr.status === 'broken' ? (
                  <>
                    <XCircle size={12} style={{ verticalAlign: '-2px', marginRight: 3 }} />
                    Mancata
                  </>
                ) : (
                  `Entro ${formatSimDate(pr.deadlineDay)}`
                )}
              </span>
            </div>
          ))}
        </div>
      )}

      {/* Recent Campaign Log */}
      {campaign && campaign.log.length > 0 && (
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: 10,
            padding: '10px 12px',
            display: 'flex',
            flexDirection: 'column',
            gap: 6,
          }}
        >
          <div style={{ fontSize: 11.5, fontWeight: 800, textTransform: 'uppercase', color: '#ece7da' }}>
            <Sparkles size={12} style={{ verticalAlign: '-1px', marginRight: 5, color: '#c8ae74' }} />
            Diario della Campagna
          </div>
          {recentCampaignLog.map((entry) => (
            <div
              key={entry.id}
              className="perf-list-card"
              style={{
                padding: '6px 9px',
                borderRadius: 6,
                background: 'rgba(13, 17, 22, 0.65)',
                borderLeft: `3px solid ${
                  entry.tone === 'positive'
                    ? '#6ea87d'
                    : entry.tone === 'negative'
                      ? '#c25d5d'
                      : '#c8ae74'
                }`,
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, fontWeight: 700, color: '#ece7da' }}>
                <span>{entry.headline}</span>
                <span className="num" style={{ fontSize: 10, color: '#8e98a3', marginLeft: 8 }}>
                  {entry.dateStr}
                </span>
              </div>
              <div style={{ fontSize: 10.5, color: '#9aa4ae', marginTop: 1 }}>{entry.detail}</div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
};

export const CampaignPanel = React.memo(CampaignPanelInner);
