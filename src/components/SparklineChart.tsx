import React from 'react';

interface SparklineChartProps {
  title: string;
  values: number[];
  labels?: string[];
  color: string;
  unit?: string;
  formatValue?: (v: number) => string;
  height?: number;
}

export const SparklineChart: React.FC<SparklineChartProps> = ({
  title,
  values,
  labels,
  color,
  unit = '',
  formatValue,
  height = 84,
}) => {
  const safeValues = values.length >= 2 ? values : values.length === 1 ? [values[0], values[0]] : [0, 0];
  const min = Math.min(...safeValues);
  const max = Math.max(...safeValues);
  const span = max - min || 1;
  const w = 260;
  const h = height;
  const padX = 6;
  const padY = 10;

  const pts = safeValues.map((v, i) => {
    const x = padX + (i / (safeValues.length - 1)) * (w - padX * 2);
    const y = h - padY - ((v - min) / span) * (h - padY * 2);
    return { x, y, v };
  });

  const linePath = pts.map((p, i) => `${i === 0 ? 'M' : 'L'} ${p.x.toFixed(1)} ${p.y.toFixed(1)}`).join(' ');
  const areaPath = `${linePath} L ${pts[pts.length - 1].x.toFixed(1)} ${(h - 2).toFixed(1)} L ${pts[0].x.toFixed(1)} ${(h - 2).toFixed(1)} Z`;

  const latest = safeValues[safeValues.length - 1];
  const prev = safeValues[Math.max(0, safeValues.length - 2)];
  const delta = latest - prev;
  const fmt = formatValue ?? ((v: number) => `${v.toFixed(1)}${unit}`);
  const gradId = `grad-${title.replace(/[^a-zA-Z0-9]/g, '')}-${color.replace('#', '')}`;

  return (
    <div
      style={{
        background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
        border: '1px solid var(--border-subtle, rgba(148, 163, 184, 0.16))',
        borderRadius: 10,
        padding: '10px 12px',
      }}
    >
      <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'baseline', marginBottom: 4 }}>
        <span style={{ fontSize: 11, textTransform: 'uppercase', letterSpacing: '0.06em', color: 'var(--text-secondary, #94a3b8)' }}>
          {title}
        </span>
        <div style={{ display: 'flex', alignItems: 'baseline', gap: 6 }}>
          <span className="num" style={{ fontSize: 14, fontWeight: 700, color: 'var(--text-primary, #f1f5f9)' }}>
            {fmt(latest)}
          </span>
          <span
            className="num"
            style={{
              fontSize: 11,
              color: delta >= 0 ? 'var(--accent-emerald, #10b981)' : 'var(--accent-crimson, #f43f5e)',
            }}
          >
            {delta >= 0 ? '+' : ''}
            {delta.toFixed(1)}
            {unit}
          </span>
        </div>
      </div>

      <svg viewBox={`0 0 ${w} ${h}`} style={{ width: '100%', height, display: 'block', overflow: 'visible' }}>
        <defs>
          <linearGradient id={gradId} x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stopColor={color} stopOpacity="0.34" />
            <stop offset="100%" stopColor={color} stopOpacity="0.02" />
          </linearGradient>
        </defs>
        <line
          x1={padX}
          y1={h / 2}
          x2={w - padX}
          y2={h / 2}
          stroke="rgba(148,163,184,0.12)"
          strokeDasharray="3 4"
        />
        <path d={areaPath} fill={`url(#${gradId})`} />
        <path d={linePath} fill="none" stroke={color} strokeWidth="2.1" strokeLinecap="round" strokeLinejoin="round" />
        <circle
          cx={pts[pts.length - 1].x}
          cy={pts[pts.length - 1].y}
          r="3.4"
          fill={color}
          stroke="#050914"
          strokeWidth="1.5"
        />
      </svg>

      {labels && labels.length >= 2 && (
        <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 10, color: 'var(--text-muted, #64748b)', marginTop: 2 }}>
          <span>{labels[0]}</span>
          <span>{labels[Math.floor(labels.length / 2)]}</span>
          <span>{labels[labels.length - 1]}</span>
        </div>
      )}
    </div>
  );
};
