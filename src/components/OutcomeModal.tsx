import React from 'react';
import { Award, ShieldAlert } from 'lucide-react';
import { InstitutionalOutcome } from '../engine/types';
import { formatBillions } from '../engine/constants';

interface OutcomeModalProps {
  outcome: InstitutionalOutcome;
  onContinue: (action: 'continue' | 'transition') => void;
  onReturnToMenu: () => void;
}

export const OutcomeModal: React.FC<OutcomeModalProps> = ({
  outcome,
  onContinue,
  onReturnToMenu,
}) => {
  const isVictory = outcome.severity === 'victory';
  const accent = isVictory ? '#c8ae74' : '#c25d5d';
  const border = isVictory
    ? 'rgba(200, 174, 116, 0.58)'
    : 'rgba(194, 93, 93, 0.58)';
  const snap = outcome.metricsSnapshot;

  const continueLabel =
    outcome.type === 'mandate_victory'
      ? 'Continua la Partita (Modalità Libera)'
      : outcome.type === 'no_confidence_fall'
        ? 'Accetta la Sfiducia e Passa all’Opposizione'
        : outcome.type === 'sovereign_default'
          ? 'Accetta Piano di Salvataggio e Continua'
          : 'Governo di Emergenza Nazionale e Continua';

  return (
    <div className="modal-backdrop">
      <div
        className="modal-panel"
        style={{
          maxWidth: 580,
          width: '92%',
          background: '#161b21',
          border: `1px solid ${border}`,
          boxShadow: '0 26px 64px rgba(0, 0, 0, 0.82)',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 12, marginBottom: 12 }}>
          <div
            style={{
              width: 44,
              height: 44,
              borderRadius: 9,
              background: isVictory ? 'rgba(200, 174, 116, 0.16)' : 'rgba(194, 93, 93, 0.18)',
              border: `1px solid ${border}`,
              display: 'flex',
              alignItems: 'center',
              justifyContent: 'center',
              flexShrink: 0,
            }}
          >
            {isVictory ? (
              <Award size={24} color={accent} />
            ) : (
              <ShieldAlert size={24} color={accent} />
            )}
          </div>
          <div>
            <div style={{ fontSize: 10.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.08em', color: accent }}>
              {outcome.dateStr} · {isVictory ? 'Esito del Mandato' : 'Crisi Istituzionale Grave'}
            </div>
            <h2 style={{ margin: '2px 0 0', fontSize: 19, fontWeight: 700, color: '#ece7da' }}>
              {outcome.title}
            </h2>
            <div style={{ fontSize: 12, color: '#9ea8b3', marginTop: 2 }}>{outcome.subtitle}</div>
          </div>
        </div>

        <p style={{ fontSize: 13, color: '#cbd5e1', lineHeight: 1.55, margin: '6px 0 16px' }}>
          {outcome.summary}
        </p>

        <div
          style={{
            display: 'grid',
            gridTemplateColumns: 'repeat(3, minmax(0, 1fr))',
            gap: 8,
            background: 'rgba(14, 18, 23, 0.78)',
            border: '1px solid rgba(154, 165, 177, 0.2)',
            borderRadius: 8,
            padding: '10px 12px',
            marginBottom: 16,
          }}
        >
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>PIL</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#ece7da' }}>
              {formatBillions(snap.gdpB)}
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Debito / PIL</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: snap.debtToGdpPct > 140 ? '#c25d5d' : '#ece7da' }}>
              {snap.debtToGdpPct.toFixed(1)}%
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Spread</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: snap.spreadBps > 220 ? '#c25d5d' : '#d4bd85' }}>
              {snap.spreadBps} bps
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Consenso</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: snap.approvalPct >= 50 ? '#6ea87d' : '#c99d50' }}>
              {snap.approvalPct.toFixed(1)}%
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Energia</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: snap.energyRatioPct >= 100 ? '#6ea87d' : '#c25d5d' }}>
              {snap.energyRatioPct}%
            </div>
          </div>
          <div>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Obiettivi</div>
            <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#c8ae74' }}>
              {snap.objectivesCompleted}/3
            </div>
          </div>
        </div>

        <div style={{ display: 'flex', gap: 10, flexWrap: 'wrap' }}>
          <button
            className="btn btn-primary"
            style={{ flex: 1, justifyContent: 'center', minWidth: 200 }}
            onClick={() =>
              onContinue(outcome.type === 'no_confidence_fall' ? 'transition' : 'continue')
            }
          >
            {continueLabel}
          </button>
          <button
            className="btn btn-secondary"
            style={{ justifyContent: 'center' }}
            onClick={onReturnToMenu}
          >
            Menu Principale
          </button>
        </div>
      </div>
    </div>
  );
};
