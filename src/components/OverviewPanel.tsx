import React, { useMemo } from 'react';
import {
  Activity,
  AlertTriangle,
  HeartPulse,
  GraduationCap,
  Building2,
  Shield,
  Sparkles,
} from 'lucide-react';
import { Nation, WorldState } from '../engine/types';
import { formatBillions } from '../engine/constants';
import { getHeadOfGovernment } from '../data/politicians';
import { computeCabinetModifiers } from '../engine/cabinet';
import { SparklineChart } from './SparklineChart';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

interface OverviewPanelProps {
  world: WorldState;
  nation: Nation;
  onNavigateTab: (
    tab: 'overview' | 'government' | 'economy' | 'energy' | 'politics' | 'diplomacy' | 'news'
  ) => void;
}

const OverviewPanelInner: React.FC<OverviewPanelProps> = ({ world, nation, onNavigateTab }) => {
  const gdpPerCapita = (nation.gdpB * 1000) / Math.max(0.1, nation.populationM);
  const headOfGov = useMemo(() => getHeadOfGovernment(nation), [nation]);
  const cabMods = useMemo(() => computeCabinetModifiers(nation), [nation]);
  const historySeries = useMemo(() => {
    const hist = nation.history;
    const len = hist.length;
    const labels = new Array<string>(len);
    const gdpB = new Array<number>(len);
    const approvalPct = new Array<number>(len);
    const energyRatioPct = new Array<number>(len);
    const inflationPct = new Array<number>(len);
    for (let i = 0; i < len; i++) {
      const h = hist[i];
      labels[i] = h.label;
      gdpB[i] = h.gdpB;
      approvalPct[i] = h.approvalPct;
      energyRatioPct[i] = h.energyRatioPct;
      inflationPct[i] = h.inflationPct;
    }
    return { labels, gdpB, approvalPct, energyRatioPct, inflationPct };
  }, [nation.history]);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: 14 }}>
      {/* Header banner */}
      <div
        style={{
          background: 'linear-gradient(135deg, rgba(200, 174, 116, 0.11), rgba(24, 29, 36, 0.94))',
          border: '1px solid rgba(200, 174, 116, 0.32)',
          borderRadius: 8,
          padding: '12px 14px',
        }}
      >
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: 10 }}>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 8 }}>
              <FlagBadge iso2={nation.iso2} size={22} />
              <h2 style={{ margin: 0, fontSize: 18, fontWeight: 700, color: '#ece7da' }}>
                {nation.name}
              </h2>
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  padding: '2px 7px',
                  borderRadius: 4,
                  textTransform: 'uppercase',
                  letterSpacing: '0.06em',
                  background:
                    world.playerRole === 'government'
                      ? 'rgba(110, 168, 125, 0.16)'
                      : 'rgba(201, 157, 80, 0.18)',
                  color: world.playerRole === 'government' ? '#98c4a3' : '#dec084',
                  border:
                    world.playerRole === 'government'
                      ? '1px solid rgba(110, 168, 125, 0.4)'
                      : '1px solid rgba(201, 157, 80, 0.45)',
                }}
              >
                {world.playerRole === 'government' ? 'Al Governo' : 'All’Opposizione'}
              </span>
            </div>
            <div style={{ fontSize: 12, color: '#9ea8b3', marginTop: 3 }}>
              {nation.governmentType} · Capitale: {nation.capital} · Popolazione:{' '}
              <span className="num" style={{ color: '#e0dcd0' }}>
                {nation.populationM.toFixed(1)}M
              </span>
            </div>
          </div>
          <div style={{ textAlign: 'right' }}>
            <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>PIL pro capite</div>
            <div className="num" style={{ fontSize: 16, fontWeight: 700, color: '#d4bd85' }}>
              ${Math.round(gdpPerCapita).toLocaleString('it-IT')}
            </div>
          </div>
        </div>

        {nation.alliances.length > 0 && (
          <div style={{ display: 'flex', flexWrap: 'wrap', gap: 6, marginTop: 8 }}>
            {nation.alliances.map((a) => (
              <span
                key={a}
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: 4,
                  background: 'rgba(125, 156, 181, 0.15)',
                  color: '#b0c6d8',
                  border: '1px solid rgba(125, 156, 181, 0.34)',
                }}
              >
                {a}
              </span>
            ))}
            {world.euFederated && nation.alliances.includes('UE') && (
              <span
                style={{
                  fontSize: 10,
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: 4,
                  background: 'rgba(200, 174, 116, 0.2)',
                  color: '#e5cf99',
                  border: '1px solid rgba(200, 174, 116, 0.48)',
                }}
              >
                ★ FEDERAZIONE EUROPEA
              </span>
            )}
          </div>
        )}
      </div>

      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
          gap: 8,
          background: 'var(--bg-card)',
          border: '1px solid rgba(125, 156, 181, 0.28)',
          borderRadius: 8,
          padding: '10px 12px',
        }}
      >
        <div>
          <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>CO₂ globale</div>
          <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#e0dcd0' }}>
            {(world.climate?.co2Ppm ?? 427.2).toFixed(1)} ppm
          </div>
        </div>
        <div>
          <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Riscaldamento</div>
          <div className="num" style={{ fontSize: 14, fontWeight: 700, color: '#e0dcd0' }}>
            +{(world.climate?.warmingC ?? 0).toFixed(2)} °C
          </div>
        </div>
        <div>
          <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Resa agricola</div>
          <div className="num" style={{ fontSize: 14, fontWeight: 700, color: (nation.cropYield ?? 1) < 0.85 ? '#dec084' : '#98c4a3' }}>
            {Math.round((nation.cropYield ?? 1) * 100)}%
          </div>
        </div>
        <div>
          <div style={{ fontSize: 10, color: '#9ea8b3', textTransform: 'uppercase' }}>Siccità</div>
          <div className="num" style={{ fontSize: 14, fontWeight: 700, color: (nation.droughtSeverity ?? 0) > 0.35 ? '#dec084' : '#e0dcd0' }}>
            {Math.round((nation.droughtSeverity ?? 0) * 100)}%
          </div>
        </div>
      </div>

      {(world.solarStormDays ?? 0) > 0 && (
        <div
          style={{
            background: 'rgba(201, 157, 80, 0.12)',
            border: '1px solid rgba(201, 157, 80, 0.4)',
            borderRadius: 8,
            padding: '8px 12px',
            fontSize: 12,
            color: '#dec084',
          }}
        >
          Tempesta solare: solare ed eolico restano deboli per {world.solarStormDays} giorni.
        </div>
      )}

      {/* Head of Government & Cabinet Quick Dossier Strip */}
      {headOfGov && (
        <div
          onClick={() => onNavigateTab('government')}
          style={{
            cursor: 'pointer',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            gap: 10,
            background: 'var(--bg-card)',
            border:
              cabMods.activeScandals > 0
                ? '1px solid rgba(194, 93, 93, 0.55)'
                : '1px solid rgba(200, 174, 116, 0.28)',
            borderRadius: 8,
            padding: '9px 12px',
          }}
          title="Apri il Consiglio dei Ministri e gestisci funzionari e decreti"
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: 10, minWidth: 0 }}>
            <PoliticianPortrait politician={headOfGov} iso2={nation.iso2} size={46} />
            <div style={{ minWidth: 0 }}>
              <div style={{ fontSize: 9.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#c8ae74' }}>
                {headOfGov.roleTitle}
              </div>
              <div style={{ fontSize: 13.5, fontWeight: 700, color: '#ece7da', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {headOfGov.firstName} {headOfGov.lastName}
              </div>
              <div style={{ fontSize: 10.5, color: '#9ea8b3', whiteSpace: 'nowrap', overflow: 'hidden', textOverflow: 'ellipsis' }}>
                {headOfGov.ideologyLabel} · Comp. squadra{' '}
                <span className="num" style={{ color: '#e0dcd0', fontWeight: 700 }}>
                  {Math.round(cabMods.avgCompetence)}/100
                </span>
              </div>
            </div>
          </div>
          <div style={{ textAlign: 'right', flexShrink: 0 }}>
            <div className="num" style={{ fontSize: 11, fontWeight: 700, color: cabMods.activeScandals > 0 ? '#c25d5d' : '#c8ae74' }}>
              {cabMods.activeScandals > 0
                ? `${cabMods.activeScandals} SCANDALO`
                : `${cabMods.filledMinistries}/${cabMods.totalMinistries} Ministri`}
            </div>
            <div style={{ fontSize: 10.5, color: '#9ea8b3' }}>Apri Governo →</div>
          </div>
        </div>
      )}

      <div style={{ display: 'flex', gap: 6 }}>
        <button className="btn btn-secondary" style={{ flex: 1, justifyContent: 'center' }} onClick={() => onNavigateTab('economy')}>
          Economia
        </button>
        <button className="btn btn-secondary" style={{ flex: 1, justifyContent: 'center' }} onClick={() => onNavigateTab('energy')}>
          Energia
        </button>
        <button className="btn btn-secondary" style={{ flex: 1, justifyContent: 'center' }} onClick={() => onNavigateTab('politics')}>
          Politica
        </button>
      </div>

      {/* Butterfly Effect Causal Diagnostics */}
      <div
        style={{
          background: 'var(--bg-card)',
          border: '1px solid var(--border-subtle)',
          borderRadius: 8,
          padding: '12px 14px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', gap: 6, marginBottom: 8 }}>
          <Sparkles size={14} color="#c8ae74" />
          <span style={{ fontSize: 12, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#e0dcd0' }}>
            Effetto Farfalla — Perché sta cambiando?
          </span>
        </div>
        <div style={{ display: 'flex', flexDirection: 'column', gap: 7 }}>
          {nation.causalLog.length === 0 ? (
            <div style={{ fontSize: 12, color: '#707b87' }}>
              Avvia la simulazione per osservare in tempo reale i legami causa-effetto tra energia, industria, fisco e consenso.
            </div>
          ) : (
            nation.causalLog.map((item) => {
              const borderColor =
                item.impact === 'positive'
                  ? 'rgba(110, 168, 125, 0.34)'
                  : item.impact === 'negative'
                    ? 'rgba(194, 93, 93, 0.38)'
                    : 'rgba(154, 165, 177, 0.2)';
              const iconColor =
                item.impact === 'positive'
                  ? '#6ea87d'
                  : item.impact === 'negative'
                    ? '#c25d5d'
                    : '#c8ae74';
              return (
                <div
                  key={item.id}
                  className="perf-list-card"
                  style={{
                    borderLeft: `3px solid ${iconColor}`,
                    borderTop: `1px solid ${borderColor}`,
                    borderRight: `1px solid ${borderColor}`,
                    borderBottom: `1px solid ${borderColor}`,
                    borderRadius: 5,
                    padding: '8px 10px',
                    background: 'rgba(14, 18, 23, 0.68)',
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'center', gap: 6, fontSize: 12, fontWeight: 600, color: '#f1f5f9' }}>
                    {item.impact === 'negative' ? <AlertTriangle size={13} color={iconColor} /> : <Activity size={13} color={iconColor} />}
                    {item.headline}
                  </div>
                  <div style={{ fontSize: 11.5, color: '#94a3b8', marginTop: 2, lineHeight: 1.4 }}>
                    {item.detail}
                  </div>
                </div>
              );
            })
          )}
        </div>
      </div>

      {/* Public Services Quality */}
      <div
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(4, 1fr)',
          gap: 6,
          background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
          border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
          borderRadius: 10,
          padding: '10px',
        }}
      >
        {[
          { label: 'Sanità', val: nation.healthcareQuality, icon: <HeartPulse size={13} color="#c25d5d" /> },
          { label: 'Istruzione', val: nation.educationQuality, icon: <GraduationCap size={13} color="#7d9cb5" /> },
          { label: 'Infrastr.', val: nation.infrastructureQuality, icon: <Building2 size={13} color="#c99d50" /> },
          { label: 'Difesa', val: nation.militaryStrength, icon: <Shield size={13} color="#9588a8" /> },
        ].map((s) => (
          <div key={s.label} style={{ textAlign: 'center' }}>
            <div style={{ display: 'inline-flex', alignItems: 'center', gap: 4, fontSize: 10, color: '#9ea8b3' }}>
              {s.icon} {s.label}
            </div>
            <div className="num" style={{ fontSize: 15, fontWeight: 700, color: '#ece7da', marginTop: 2 }}>
              {Math.round(s.val)}
            </div>
            <div style={{ height: 4, borderRadius: 2, background: 'rgba(154, 165, 177, 0.18)', overflow: 'hidden', marginTop: 4 }}>
              <div
                style={{
                  width: `${Math.max(0, Math.min(100, s.val))}%`,
                  height: '100%',
                  background: s.val > 65 ? '#6ea87d' : s.val > 40 ? '#c99d50' : '#c25d5d',
                }}
              />
            </div>
          </div>
        ))}
      </div>

      {/* Historical Charts */}
      <div style={{ display: 'grid', gridTemplateColumns: '1fr 1fr', gap: 8 }}>
        <SparklineChart
          title="PIL ($ Mld)"
          values={historySeries.gdpB}
          labels={historySeries.labels}
          color="#c8ae74"
          formatValue={formatBillions}
        />
        <SparklineChart
          title="Consenso (%)"
          values={historySeries.approvalPct}
          labels={historySeries.labels}
          color="#6ea87d"
          unit="%"
        />
        <SparklineChart
          title="Copertura Energia (%)"
          values={historySeries.energyRatioPct}
          labels={historySeries.labels}
          color="#c99d50"
          unit="%"
        />
        <SparklineChart
          title="Inflazione (%)"
          values={historySeries.inflationPct}
          labels={historySeries.labels}
          color="#c25d5d"
          unit="%"
        />
      </div>
    </div>
  );
};

export const OverviewPanel = React.memo(OverviewPanelInner);
