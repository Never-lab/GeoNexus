import React, { useMemo } from 'react';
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

export const ParliamentHemicycle: React.FC<ParliamentHemicycleProps> = ({
  parties,
  totalSeats,
  forecast,
}) => {
  const dots = useMemo<SeatDot[]>(() => {
    // Order parties left-to-right by economic axis
    const sorted = [...parties].sort((a, b) => a.econAxis - b.econAxis);
    const stanceByParty = new Map<string, 'yes' | 'no' | 'abstain'>();
    if (forecast) {
      for (const pv of forecast.partyVotes) {
        stanceByParty.set(pv.partyId, pv.stance);
      }
    }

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
          ? '#10b981'
          : stance === 'no'
            ? '#f43f5e'
            : '#64748b'
        : p.color;
      for (let i = 0; i < count; i++) {
        seatAssignments.push({ color: displayColor, partyName: p.name, stance });
      }
    });

    // Arrange dots in 6 concentric semicircular arcs
    const rows = 6;
    const cx = 180;
    const cy = 152;
    const rMin = 56;
    const rMax = 136;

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
  }, [parties, totalSeats, forecast]);

  const coalitionSeats = parties.filter((p) => p.inCoalition).reduce((sum, p) => sum + p.seats, 0);
  const majorityThreshold = Math.floor(totalSeats / 2) + 1;

  return (
    <div
      style={{
        background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
        border: '1px solid var(--border-subtle, rgba(148, 163, 184, 0.16))',
        borderRadius: 12,
        padding: '12px 14px',
      }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 4 }}>
        <span style={{ fontSize: 12, fontWeight: 600, color: 'var(--text-primary, #f1f5f9)' }}>
          {forecast ? 'Proiezione Voto Parlamentare' : 'Emiciclo Parlamentare'}
        </span>
        <span className="num" style={{ fontSize: 11, color: 'var(--text-secondary, #94a3b8)' }}>
          {forecast ? (
            <>
              <strong style={{ color: '#10b981' }}>{forecast.yesSeats} Sì</strong> ·{' '}
              <strong style={{ color: '#f43f5e' }}>{forecast.noSeats} No</strong> · {forecast.abstainSeats} Ast.
            </>
          ) : (
            <>
              Maggioranza: <strong style={{ color: coalitionSeats >= majorityThreshold ? '#10b981' : '#f59e0b' }}>{coalitionSeats}</strong> / {totalSeats} (soglia {majorityThreshold})
            </>
          )}
        </span>
      </div>

      <svg viewBox="0 0 360 164" style={{ width: '100%', height: 155, display: 'block' }}>
        <path
          d="M 38 152 A 142 142 0 0 1 322 152"
          fill="none"
          stroke="rgba(148,163,184,0.12)"
          strokeWidth="1"
          strokeDasharray="4 4"
        />
        {dots.map((d, idx) => (
          <circle key={idx} cx={d.x} cy={d.y} r="4.1" fill={d.color} opacity="0.92">
            <title>
              {d.partyName}
              {d.stance ? ` (${d.stance === 'yes' ? 'Favorevole' : d.stance === 'no' ? 'Contrario' : 'Astenuto'})` : ''}
            </title>
          </circle>
        ))}
        <text
          x="180"
          y="138"
          textAnchor="middle"
          fill="#f1f5f9"
          fontSize="18"
          fontWeight="700"
          fontFamily="inherit"
        >
          {forecast ? (forecast.willPass ? 'APPROVATA' : 'RESPINTA') : totalSeats}
        </text>
        <text
          x="180"
          y="153"
          textAnchor="middle"
          fill={forecast ? (forecast.willPass ? '#10b981' : '#f43f5e') : '#94a3b8'}
          fontSize="10"
          fontWeight="600"
          letterSpacing="0.08em"
        >
          {forecast ? 'STIMA ESITO AULA' : 'SEGGI TOTALI'}
        </text>
      </svg>

      <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, marginTop: 6 }}>
        {[...parties]
          .sort((a, b) => b.seats - a.seats)
          .map((p) => (
            <div
              key={p.id}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: 5,
                fontSize: 11,
                padding: '3px 7px',
                borderRadius: 6,
                background: p.isPlayerParty ? 'rgba(56, 189, 248, 0.14)' : 'rgba(148, 163, 184, 0.08)',
                border: p.isPlayerParty
                  ? '1px solid rgba(56, 189, 248, 0.5)'
                  : '1px solid rgba(148, 163, 184, 0.14)',
              }}
            >
              <span style={{ width: 8, height: 8, borderRadius: '50%', background: p.color, flexShrink: 0 }} />
              <span style={{ color: '#e2e8f0', fontWeight: p.isPlayerParty ? 700 : 500 }}>
                {p.shortName}
              </span>
              <span className="num" style={{ color: '#94a3b8' }}>
                {p.seats}
              </span>
              {p.inCoalition && (
                <span style={{ fontSize: 9, color: '#38bdf8', fontWeight: 700 }}>GOV</span>
              )}
            </div>
          ))}
      </div>
    </div>
  );
};
