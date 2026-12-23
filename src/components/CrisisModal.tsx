import React from 'react';
import { AlertTriangle, Megaphone } from 'lucide-react';
import { CrisisEvent } from '../engine/types';

interface CrisisModalProps {
  event: CrisisEvent;
  onChoose: (choiceId: string) => void;
}

const CATEGORY_LABELS: Record<CrisisEvent['category'], string> = {
  energy: 'ENERGIA & CLIMA',
  economy: 'FISCO & MERCATI',
  social: 'SINDACATI & SOCIALE',
  diplomacy: 'GEOPOLITICA',
  politics: 'PARLAMENTO & PARTITI',
  crisis: 'EMERGENZA NAZIONALE',
};

export const CrisisModal: React.FC<CrisisModalProps> = ({ event, onChoose }) => {
  const isOpposition = event.role === 'opposition';
  const accentColor = isOpposition ? '#c8ae74' : '#d29e4f';
  const borderColor = isOpposition
    ? 'rgba(200, 174, 116, 0.5)'
    : 'rgba(201, 157, 80, 0.55)';

  return (
    <div className="modal-backdrop">
      <div
        className="modal-panel"
        style={{
          maxWidth: 600,
          width: '92%',
          background: '#171c22',
          border: `1px solid ${borderColor}`,
          boxShadow: '0 24px 60px rgba(0, 0, 0, 0.78)',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 11, marginBottom: 10 }}>
          <div
            style={{
              width: 38,
              height: 38,
              borderRadius: 8,
              background: isOpposition ? 'rgba(200, 174, 116, 0.16)' : 'rgba(201, 157, 80, 0.18)',
              border: `1px solid ${borderColor}`,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              flexShrink: 0,
            }}
          >
            {isOpposition ? (
              <Megaphone size={19} color={accentColor} />
            ) : (
              <AlertTriangle size={20} color={accentColor} />
            )}
          </div>
          <div style={{ minWidth: 0 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 8, flexWrap: 'wrap' }}>
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  textTransform: 'uppercase',
                  letterSpacing: '0.08em',
                  color: accentColor,
                }}
              >
                {isOpposition ? 'Dilemma di Opposizione' : 'Crisi & Decisione Strategica'}
              </span>
              <span
                style={{
                  fontSize: 9.5,
                  fontWeight: 700,
                  padding: '1px 6px',
                  borderRadius: 3,
                  background: 'rgba(154, 165, 177, 0.14)',
                  color: '#c5cdd6',
                  border: '1px solid rgba(154, 165, 177, 0.25)',
                }}
              >
                {CATEGORY_LABELS[event.category] ?? 'EVENTO'}
              </span>
            </div>
            <h3 style={{ margin: '2px 0 0', fontSize: 17, fontWeight: 700, color: '#ece7da' }}>
              {event.title}
            </h3>
          </div>
        </div>

        <p style={{ fontSize: 13, color: '#c4cdd6', lineHeight: 1.55, margin: '8px 0 16px' }}>
          {event.description}
        </p>

        <div style={{ display: 'flex', flexDirection: 'column', gap: 9 }}>
          {event.choices.map((c) => (
            <button
              key={c.id}
              onClick={() => onChoose(c.id)}
              style={{
                textAlign: 'left',
                cursor: 'pointer',
                background: 'rgba(24, 30, 38, 0.92)',
                border: '1px solid rgba(200, 174, 116, 0.28)',
                borderRadius: 8,
                padding: '11px 14px',
                color: '#ece7da',
                transition: 'border-color 0.15s, background 0.15s',
              }}
            >
              <div style={{ fontSize: 13.5, fontWeight: 700, color: '#f3eee2' }}>{c.label}</div>
              <div style={{ fontSize: 12, color: '#9ea8b3', marginTop: 3, lineHeight: 1.4 }}>
                {c.description}
              </div>
              <div className="num" style={{ fontSize: 11, fontWeight: 600, color: '#d4bd85', marginTop: 6 }}>
                {c.effectsPreview}
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};
