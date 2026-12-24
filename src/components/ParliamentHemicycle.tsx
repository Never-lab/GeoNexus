import React, { useMemo, useState } from 'react';
import { PoliticalParty, VoteForecast } from '../engine/types';

interface ParliamentHemicycleProps {
  parties: PoliticalParty[];
  totalSeats: number;
  forecast?: VoteForecast | null;
}

interface SeatDot {
  x: number;
  y: number;
  color: string;
  partyName: string;
  stance?: 'yes' | 'no' | 'abstain';
}

const PARTY_COLOR_OVERRIDES: Record<string, string> = {
  // Distinct greens so AVS (far-left) and Lega (right) never clash in the hemicycle
  it_avs: '#84cc16',
  it_lega: '#14b8a6',
};

export function getDistinctPartyColor(party: Pick<PoliticalParty, 'id' | 'color'>): string {
  return PARTY_COLOR_OVERRIDES[party.id] ?? party.color;
}

const STANCE_META: Record<
  'yes' | 'no' | 'abstain',
  { label: string; color: string; bg: string; border: string }
> = {
  yes: {
    label: 'SÌ',
    color: '#8fd1a0',
    bg: 'rgba(110, 168, 125, 0.16)',
    border: 'rgba(110, 168, 125, 0.48)',
  },
  no: {
    label: 'NO',
    color: '#e69494',
    bg: 'rgba(194, 93, 93, 0.16)',
    border: 'rgba(194, 93, 93, 0.48)',
  },
  abstain: {
    label: 'AST',
    color: '#b4bfcb',
    bg: 'rgba(148, 163, 184, 0.14)',
    border: 'rgba(148, 163, 184, 0.34)',
  },
};

export const ParliamentHemicycle: React.FC<ParliamentHemicycleProps> = ({
  parties,
  totalSeats,
  forecast,
}) => {
  const [inspectedPartyId, setInspectedPartyId] = useState<string | null>(null);

  const voteByParty = useMemo(() => {
    const map = new Map<string, VoteForecast['partyVotes'][number]>();
    if (forecast) {
      for (const pv of forecast.partyVotes) {
        map.set(pv.partyId, pv);
      }
    }
    return map;
  }, [forecast]);

  const stanceByParty = useMemo(() => {
    const map = new Map<string, 'yes' | 'no' | 'abstain'>();
    if (forecast) {
      for (const pv of forecast.partyVotes) {
        map.set(pv.partyId, pv.stance);
      }
    }
    return map;
  }, [forecast]);

  const dots = useMemo<SeatDot[]>(() => {
    // Order parties left-to-right combining economic & social axis for natural parliamentary layout
    const sorted = [...parties].sort(
      (a, b) => a.econAxis * 0.72 + a.socialAxis * 0.28 - (b.econAxis * 0.72 + b.socialAxis * 0.28)
    );

    // Represent seats visually with ~140 crisp dots proportional to totalSeats
    const visualTotal = Math.min(150, Math.max(60, totalSeats));
    const seatAssignments: Array<{ color: string; partyName: string; stance?: 'yes' | 'no' | 'abstain' }> = [];

    let assigned = 0;
    sorted.forEach((p, idx) => {
      const count =
        idx === sorted.length - 1
          ? Math.max(0, visualTotal - assigned)
          : Math.round((p.seats / Math.max(1, totalSeats)) * visualTotal);
      assigned += count;
      const stance = stanceByParty.get(p.id);
      const displayColor = forecast
        ? stance === 'yes'
          ? '#6ea87d'
          : stance === 'no'
            ? '#cf6464'
            : '#7c8896'
        : getDistinctPartyColor(p);
      for (let i = 0; i < count; i++) {
        seatAssignments.push({ color: displayColor, partyName: p.name, stance });
      }
    });

    // Arrange dots in 6 concentric semicircular arcs with ample clear center cavity for verdict label
    const rows = 6;
    const cx = 180;
    const cy = 160;
    const rMin = 70;
    const rMax = 144;

    // Distribute slots proportional to arc radius
    const radii = Array.from({ length: rows }, (_, i) => rMin + (i / (rows - 1)) * (rMax - rMin));
    const totalRadius = radii.reduce((a, b) => a + b, 0);
    const rowCounts = radii.map((r) => Math.max(6, Math.round((r / totalRadius) * seatAssignments.length)));
    const diff = seatAssignments.length - rowCounts.reduce((a, b) => a + b, 0);
    rowCounts[rows - 1] += diff;

    // Generate all (angle, radius) positions sorted by angle left-to-right (PI -> 0)
    const positions: Array<{ angle: number; r: number; x: number; y: number }> = [];
    for (let row = 0; row < rows; row++) {
      const count = Math.max(1, rowCounts[row]);
      const r = radii[row];
      for (let i = 0; i < count; i++) {
        const t = count === 1 ? 0.5 : i / (count - 1);
        const angle = Math.PI * (1 - t); // PI (left) to 0 (right)
        positions.push({
          angle,
          r,
          x: cx + r * Math.cos(angle),
          y: cy - r * Math.sin(angle),
        });
      }
    }

    positions.sort((a, b) => b.angle - a.angle || a.r - b.r);

    return positions.slice(0, seatAssignments.length).map((pos, idx) => ({
      x: pos.x,
      y: pos.y,
      color: seatAssignments[idx].color,
      partyName: seatAssignments[idx].partyName,
      stance: seatAssignments[idx].stance,
    }));
  }, [parties, totalSeats, forecast, stanceByParty]);

  const coalitionSeats = parties.filter((p) => p.inCoalition).reduce((sum, p) => sum + p.seats, 0);
  const majorityThreshold = Math.floor(totalSeats / 2) + 1;

  return (
    <div
      style={{
        background: 'var(--bg-card)',
        border: '1px solid var(--border-subtle)',
        borderRadius: 10,
        padding: '12px 14px',
      }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4, gap: 8 }}>
        <span style={{ fontSize: 12, fontWeight: 700, color: 'var(--text-primary)' }}>
          {forecast ? 'Proiezione Voto Parlamentare' : 'Emiciclo Parlamentare'}
        </span>
        <span className="num" style={{ fontSize: 11.5, color: 'var(--text-secondary)' }}>
          {forecast ? (
            <>
              <strong style={{ color: '#8fd1a0' }}>{forecast.yesSeats} Sì</strong> ·{' '}
              <strong style={{ color: '#e69494' }}>{forecast.noSeats} No</strong> · {forecast.abstainSeats} Ast.
            </>
          ) : (
            <>
              Maggioranza:{' '}
              <strong style={{ color: coalitionSeats >= majorityThreshold ? '#8fd1a0' : '#dec084' }}>
                {coalitionSeats}
              </strong>{' '}
              / {totalSeats} (soglia {majorityThreshold})
            </>
          )}
        </span>
      </div>

      <svg viewBox="0 0 360 174" style={{ width: '100%', height: 162, display: 'block' }}>
        <path
          d="M 30 160 A 150 150 0 0 1 330 160"
          fill="none"
          stroke="rgba(154, 165, 177, 0.14)"
          strokeWidth="1"
          strokeDasharray="4 4"
        />
        {dots.map((d, idx) => (
          <circle key={idx} cx={d.x} cy={d.y} r="3.9" fill={d.color} opacity="0.93">
            <title>
              {d.partyName}
              {d.stance ? ` (${d.stance === 'yes' ? 'Favorevole' : d.stance === 'no' ? 'Contrario' : 'Astenuto'})` : ''}
            </title>
          </circle>
        ))}
        <text
          x="180"
          y="141"
          textAnchor="middle"
          fill={forecast ? (forecast.willPass ? '#a6dbb3' : '#eb9b9b') : '#ece7da'}
          fontSize={forecast ? '15.5' : '20'}
          fontWeight="800"
          letterSpacing={forecast ? '0.04em' : '0'}
          fontFamily="inherit"
        >
          {forecast ? (forecast.willPass ? 'APPROVATA' : 'RESPINTA') : totalSeats}
        </text>
        <text
          x="180"
          y="157"
          textAnchor="middle"
          fill={forecast ? (forecast.willPass ? '#8fd1a0' : '#e69494') : '#94a1af'}
          fontSize="9.2"
          fontWeight="700"
          letterSpacing="0.06em"
        >
          {forecast ? 'STIMA ESITO AULA' : 'SEGGI TOTALI'}
        </text>
      </svg>

      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, marginTop: 6 }}>
        {[...parties]
          .sort((a, b) => b.seats - a.seats)
          .map((p) => {
            const partyColor = getDistinctPartyColor(p);
            const vote = forecast ? voteByParty.get(p.id) : undefined;
            const stanceInfo = vote ? STANCE_META[vote.stance] : null;
            const isInspected = Boolean(forecast && inspectedPartyId === p.id);
            const tooltipText = vote
              ? `${p.name} (${vote.stance === 'yes' ? 'SÌ' : vote.stance === 'no' ? 'NO' : 'AST'}, score ${vote.score >= 0 ? '+' : ''}${vote.score.toFixed(2)}): ${vote.factors
                  .map((f) => `${f.label} ${f.delta >= 0 ? '+' : ''}${f.delta.toFixed(2)}`)
                  .join(' · ')}`
              : `${p.name} (${p.seats} seggi)`;

            return (
              <div
                key={p.id}
                title={tooltipText}
                onMouseEnter={() => forecast && setInspectedPartyId(p.id)}
                onMouseLeave={() => forecast && setInspectedPartyId((prev) => (prev === p.id ? null : prev))}
                onClick={() => forecast && setInspectedPartyId((prev) => (prev === p.id ? null : p.id))}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: 5,
                  fontSize: 11,
                  padding: '3px 7px',
                  borderRadius: 5,
                  cursor: forecast ? 'pointer' : 'default',
                  background: isInspected
                    ? 'rgba(200, 174, 116, 0.22)'
                    : stanceInfo
                      ? stanceInfo.bg
                      : p.isPlayerParty
                        ? 'rgba(200, 174, 116, 0.16)'
                        : 'rgba(154, 165, 177, 0.08)',
                  border: isInspected
                    ? '1px solid rgba(200, 174, 116, 0.78)'
                    : stanceInfo
                      ? `1px solid ${stanceInfo.border}`
                      : p.isPlayerParty
                        ? '1px solid rgba(200, 174, 116, 0.5)'
                        : '1px solid rgba(154, 165, 177, 0.16)',
                }}
              >
                <span style={{ width: 8, height: 8, borderRadius: '50%', background: partyColor, flexShrink: 0 }} />
                <span style={{ color: '#ece7da', fontWeight: p.isPlayerParty ? 700 : 600 }}>
                  {p.shortName}
                </span>
                <span className="num" style={{ color: '#b4bfcb' }}>
                  {p.seats}
                </span>
                {stanceInfo ? (
                  <span
                    style={{
                      fontSize: 9.5,
                      fontWeight: 800,
                      color: stanceInfo.color,
                      letterSpacing: '0.03em',
                    }}
                  >
                    {stanceInfo.label}
                  </span>
                ) : (
                  p.inCoalition && (
                    <span style={{ fontSize: 9.5, color: '#dfd0a6', fontWeight: 700 }}>GOV</span>
                  )
                )}
              </div>
            );
          })}
      </div>

      {/* Per-Party Vote Reason & Factor Breakdown (Issue #34) */}
      {forecast && forecast.partyVotes.length > 0 && (() => {
        const activeVote = inspectedPartyId ? voteByParty.get(inspectedPartyId) : null;
        if (activeVote) {
          const st = STANCE_META[activeVote.stance];
          return (
            <div
              style={{
                marginTop: 8,
                padding: '7px 9px',
                borderRadius: 6,
                background: 'rgba(13, 17, 22, 0.84)',
                border: '1px solid rgba(200, 174, 116, 0.38)',
                display: 'flex',
                flexDirection: 'column',
                gap: 5,
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', fontSize: 11.5 }}>
                <strong style={{ color: '#ece7da' }}>
                  {activeVote.partyName} ({activeVote.seats} seggi)
                </strong>
                <span className="num" style={{ fontWeight: 800, color: st.color }}>
                  {st.label} · {activeVote.score >= 0 ? '+' : ''}
                  {activeVote.score.toFixed(2)}
                </span>
              </div>
              <div style={{ display: 'flex', flexWrap: 'wrap', gap: 5 }}>
                {activeVote.factors.map((f) => (
                  <span
                    key={f.label}
                    className="num"
                    style={{
                      fontSize: 10.5,
                      padding: '2px 6px',
                      borderRadius: 4,
                      background:
                        f.delta > 0
                          ? 'rgba(110, 168, 125, 0.16)'
                          : f.delta < 0
                            ? 'rgba(194, 93, 93, 0.16)'
                            : 'rgba(154, 165, 177, 0.12)',
                      color: f.delta > 0 ? '#8fd1a0' : f.delta < 0 ? '#e69494' : '#b4bfcb',
                    }}
                  >
                    {f.label}: {f.delta >= 0 ? '+' : ''}
                    {f.delta.toFixed(2)}
                  </span>
                ))}
              </div>
            </div>
          );
        }

        return (
          <div
            style={{
              marginTop: 8,
              padding: '6px 8px',
              borderRadius: 6,
              background: 'rgba(13, 17, 22, 0.65)',
              border: '1px solid rgba(154, 165, 177, 0.14)',
              display: 'flex',
              flexDirection: 'column',
              gap: 3,
            }}
          >
            <div style={{ fontSize: 9.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.05em', color: '#9ea8b3' }}>
              Motivo principale di voto (passa su un partito per i fattori)
            </div>
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: '3px 10px' }}>
              {[...forecast.partyVotes]
                .sort((a, b) => b.seats - a.seats)
                .map((pv) => {
                  const st = STANCE_META[pv.stance];
                  return (
                    <div
                      key={pv.partyId}
                      style={{
                        display: 'flex',
                        justifyContent: 'space-between',
                        gap: 6,
                        fontSize: 10.5,
                        color: '#cbd5e1',
                        whiteSpace: 'nowrap',
                        overflow: 'hidden',
                      }}
                    >
                      <span style={{ fontWeight: 700, color: st.color }}>{pv.shortName}</span>
                      <span
                        className="num"
                        style={{ color: '#9ea8b3', overflow: 'hidden', textOverflow: 'ellipsis' }}
                      >
                        {pv.primaryReason}
                      </span>
                    </div>
                  );
                })}
            </div>
          </div>
        );
      })()}
    </div>
  );
};
