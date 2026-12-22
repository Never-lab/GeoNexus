import React from 'react';
import { AlertTriangle } from 'lucide-react';
import { CrisisEvent } from '../engine/types';

interface CrisisModalProps {
  event: CrisisEvent;
  onChoose: (choiceId: string) => void;
}

export const CrisisModal: React.FC<CrisisModalProps> = ({ event, onChoose }) => {
  return (
    <div className="modal-backdrop">
      <div
        className="modal-panel"
        style={{
          maxWidth: 580,
          width: '92%',
          border: '1px solid rgba(245, 158, 11, 0.5)',
          boxShadow: '0 24px 60px rgba(0, 0, 0, 0.7)',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 10, marginBottom: 8 }}>
          <div
            style={{
              width: 36,
              height: 36,
              borderRadius: 10,
              background: 'rgba(245, 158, 11, 0.18)',
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              flexShrink: 0,
            }}
          >
            <AlertTriangle size={20} color="#fbbf24" />
          </div>
          <div>
            <div style={{ fontSize: 10, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.08em', color: '#fbbf24' }}>
              Crisi & Decisione Strategica
            </div>
            <h3 style={{ margin: 0, fontSize: 17, fontWeight: 700, color: '#f8fafc' }}>{event.title}</h3>
          </div>
        </div>

        <p style={{ fontSize: 13, color: '#cbd5e1', lineHeight: 1.5, margin: '8px 0 16px' }}>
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
                background: 'rgba(15, 24, 44, 0.85)',
                border: '1px solid rgba(56, 189, 248, 0.28)',
                borderRadius: 11,
                padding: '11px 14px',
                color: '#f1f5f9',
                transition: 'border-color 0.15s, background 0.15s',
              }}
            >
              <div style={{ fontSize: 13.5, fontWeight: 700, color: '#f8fafc' }}>{c.label}</div>
              <div style={{ fontSize: 12, color: '#94a3b8', marginTop: 3 }}>{c.description}</div>
              <div className="num" style={{ fontSize: 11, fontWeight: 600, color: '#7dd3fc', marginTop: 6 }}>
                {c.effectsPreview}
              </div>
            </button>
          ))}
        </div>
      </div>
    </div>
  );
};
