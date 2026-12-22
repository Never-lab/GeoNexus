import React, { useMemo, useState } from 'react';
import { AlertCircle, Eye, Flame, Newspaper, Zap } from 'lucide-react';
import { NewsItem } from '../engine/types';

const CATEGORY_LABEL_IT: Record<NewsItem['category'], string> = {
  economy: 'Economia',
  energy: 'Energia',
  politics: 'Politica',
  diplomacy: 'Diplomazia',
  war: 'Conflitti',
  crisis: 'Crisi',
  intelligence: 'Intelligence',
};

const NEWS_FILTERS = [
  { id: 'all', label: 'Tutte' },
  { id: 'economy', label: 'Economia' },
  { id: 'energy', label: 'Energia' },
  { id: 'politics', label: 'Politica' },
  { id: 'diplomacy', label: 'Diplomazia' },
  { id: 'war', label: 'Conflitti' },
  { id: 'intelligence', label: 'Intelligence' },
] as const;

interface NewsPanelProps {
  news: NewsItem[];
  onFocusNation: (isoNum: string) => void;
}

const NewsPanelInner: React.FC<NewsPanelProps> = ({ news, onFocusNation }) => {
  const [filter, setFilter] = useState<string>('all');

  const filtered = useMemo(
    () => (filter === 'all' ? news : news.filter((n) => n.category === filter)),
    [news, filter]
  );

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 10 }}>
      <div style={{ display: 'flex', gap: 5, flexWrap: 'wrap' }}>
        {NEWS_FILTERS.map((f) => (
          <button
            key={f.id}
            className={`btn ${filter === f.id ? 'btn-primary' : 'btn-ghost'}`}
            style={{ fontSize: 11, padding: '4px 8px' }}
            onClick={() => setFilter(f.id)}
          >
            {f.label}
          </button>
        ))}
      </div>

      <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
        {filtered.map((item) => {
          const border =
            item.severity === 'critical'
              ? 'rgba(244, 63, 94, 0.45)'
              : item.severity === 'warning'
                ? 'rgba(245, 158, 11, 0.38)'
                : 'rgba(148, 163, 184, 0.16)';
          const accent =
            item.severity === 'critical'
              ? '#fb7185'
              : item.severity === 'warning'
                ? '#fbbf24'
                : '#38bdf8';

          return (
            <div
              key={item.id}
              className="perf-list-card"
              onClick={() => item.nationIso && onFocusNation(item.nationIso)}
              style={{
                cursor: item.nationIso ? 'pointer' : 'default',
                background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
                border: `1px solid ${border}`,
                borderLeft: `3px solid ${accent}`,
                borderRadius: 10,
                padding: '9px 11px',
              }}
            >
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: 3 }}>
                <span style={{ display: 'inline-flex', alignItems: 'center', gap: 5, fontSize: 10, fontWeight: 700, textTransform: 'uppercase', color: accent }}>
                  {item.category === 'war' ? (
                    <Flame size={12} />
                  ) : item.category === 'energy' ? (
                    <Zap size={12} />
                  ) : item.category === 'intelligence' ? (
                    <Eye size={12} />
                  ) : item.severity === 'critical' ? (
                    <AlertCircle size={12} />
                  ) : (
                    <Newspaper size={12} />
                  )}
                  {CATEGORY_LABEL_IT[item.category] ?? item.category}
                </span>
                <span className="num" style={{ fontSize: 10.5, color: '#64748b' }}>
                  {item.dateStr}
                </span>
              </div>
              <div style={{ fontSize: 12.5, fontWeight: 700, color: '#f1f5f9', lineHeight: 1.35 }}>
                {item.title}
              </div>
              <div style={{ fontSize: 11.5, color: '#94a3b8', marginTop: 3, lineHeight: 1.4 }}>
                {item.body}
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
};

export const NewsPanel = React.memo(NewsPanelInner);
