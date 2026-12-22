import React from 'react';
import {
  Activity,
  AlertTriangle,
  ArrowDownRight,
  ArrowUpRight,
  HeartPulse,
  GraduationCap,
  Building2,
  Shield,
  Sparkles,
  Zap,
} from 'lucide-react';
import { Nation, WorldState } from '../engine/types';
import { formatBillions, formatSignedBillions } from '../engine/constants';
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

export const OverviewPanel: React.FC<OverviewPanelProps> = ({ world, nation, onNavigateTab }) => {
  const gdpPerCapita = (nation.gdpB * 1000) / Math.max(0.1, nation.populationM);
  const hist = nation.history;
  const labels = hist.map((h) => h.label);
  const headOfGov = getHeadOfGovernment(nation);
  const cabMods = computeCabinetModifiers(nation);

  const energyPct = Math.round(nation.energyReserveRatio * 100);
  const energyStatus =
    energyPct < 95 ? 'CRITICO' : energyPct < 103 ? 'TESO' : 'STABILE';
  const energyColor =
    energyPct < 95 ? '#c25d5d' : energyPct < 103 ? '#c99d50' : '#6ea87d';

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

      {/* Key KPI Grid */}
      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, 1fr)', gap: 8 }}>
        <div
          onClick={() => onNavigateTab('economy')}
          style={{
            cursor: 'pointer',
            background: 'var(--bg-card, rgba(15, 24, 44, 0.82))',
            border: '1px solid var(--border-subtle, rgba(148,163,184,0.16))',
            borderRadius: 10,
            padding: '10px 12px',
          }}
        >
          <div style={{ fontSize: 11, color: '#94a3b8' }}>PIL Nazionale</div>
          <div style={{ display: 'flex', alignItems: 'baseline', justifyContent: 'space-between', marginTop: 3 }}>
            <span className="num" style={{ fontSize: 17, fontWeight: 700, color: '#f8fafc' }}>
              {formatBillions(nation.gdpB)}
            </span>
            <span
              className="num"
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                fontSize: 12,
                fontWeight: 600,
                color: nation.gdpGrowthPct >= 0 ? '#6ea87d' : '#c25d5d',
              }}
            >
              {nation.gdpGrowthPct >= 0 ? <ArrowUpRight size={14} /> : <ArrowDownRight size={14} />}
              {nation.gdpGrowthPct >= 0 ? '+' : ''}
              {nation.gdpGrowthPct.toFixed(2)}%
            </span>
          </div>
          <div style={{ fontSize: 11, color: '#707b87', marginTop: 4 }}>
            Saldo/mese:{' '}
            <span className="num" style={{ color: nation.monthlyBalanceB >= 0 ? '#74a882' : '#c76868' }}>
              {formatSignedBillions(nation.monthlyBalanceB)}
            </span>
          </div>
        </div>

        <div
          onClick={() => onNavigateTab('energy')}
          style={{
            cursor: 'pointer',
            background: 'var(--bg-card)',
            border: `1px solid ${energyPct < 95 ? 'rgba(194, 93, 93, 0.5)' : 'var(--border-subtle)'}`,
            borderRadius: 7,
            padding: '10px 12px',
          }}
        >
          <div style={{ display: 'flex', justifyContent: 'space-between', fontSize: 11, color: '#9ea8b3' }}>
            <span style={{ display: 'inline-flex', alignItems: 'center', gap: 4 }}>
              <Zap size={12} color="#c99d50" /> Rete Elettrica
            </span>
            <span style={{ fontWeight: 700, color: energyColor }}>{energyStatus}</span>
          </div>
          <div className="num" style={{ fontSize: 17, fontWeight: 700, color: '#ece7da', marginTop: 3 }}>
            {nation.energySupplyGW.toFixed(1)} <span style={{ fontSize: 12, color: '#9ea8b3' }}>/ {nation.energyDemandGW.toFixed(1)} GW</span>
          </div>
          <div style={{ fontSize: 11, color: '#707b87', marginTop: 4 }}>
            Prezzo luce: <span className="num" style={{ color: nation.electricityPriceIdx > 125 ? '#c25d5d' : '#e0dcd0' }}>{Math.round(nation.electricityPriceIdx)}</span> (base 100)
          </div>
        </div>

        <div
          onClick={() => onNavigateTab('economy')}
          style={{
            cursor: 'pointer',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: 7,
            padding: '10px 12px',
          }}
        >
          <div style={{ fontSize: 11, color: '#9ea8b3' }}>Debito / PIL & Spread</div>
          <div style={{ display: 'flex', alignItems: 'baseline', justifyContent: 'space-between', marginTop: 3 }}>
            <span className="num" style={{ fontSize: 17, fontWeight: 700, color: nation.debtToGdpPct > 130 ? '#c99d50' : '#ece7da' }}>
              {nation.debtToGdpPct.toFixed(1)}%
            </span>
            <span className="num" style={{ fontSize: 12, fontWeight: 600, color: nation.spreadBps > 200 ? '#c25d5d' : '#9ab4c8' }}>
              {Math.round(nation.spreadBps)} bps
            </span>
          </div>
          <div style={{ fontSize: 11, color: '#707b87', marginTop: 4 }}>
            Inflazione: <span className="num" style={{ color: nation.inflationPct > 5 ? '#c25d5d' : '#e0dcd0' }}>{nation.inflationPct.toFixed(1)}%</span> · Disocc.: <span className="num">{nation.unemploymentPct.toFixed(1)}%</span>
          </div>
        </div>

        <div
          onClick={() => onNavigateTab('politics')}
          style={{
            cursor: 'pointer',
            background: 'var(--bg-card)',
            border: '1px solid var(--border-subtle)',
            borderRadius: 7,
            padding: '10px 12px',
          }}
        >
          <div style={{ fontSize: 11, color: '#9ea8b3' }}>Consenso & Stabilità</div>
          <div style={{ display: 'flex', alignItems: 'baseline', justifyContent: 'space-between', marginTop: 3 }}>
            <span className="num" style={{ fontSize: 17, fontWeight: 700, color: nation.approvalPct < 40 ? '#c25d5d' : '#6ea87d' }}>
              {nation.approvalPct.toFixed(0)}%
            </span>
            <span className="num" style={{ fontSize: 12, color: '#9ea8b3' }}>
              Stab. {nation.stabilityPct.toFixed(0)}%
            </span>
          </div>
          <div style={{ fontSize: 11, color: '#707b87', marginTop: 4 }}>
            Proteste: <span className="num" style={{ color: nation.unrestPct > 40 ? '#c99d50' : '#9ea8b3' }}>{nation.unrestPct.toFixed(0)}%</span> · Scioperi: <span className="num">{nation.activeStrikes.length}</span>
          </div>
        </div>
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
          values={hist.map((h) => h.gdpB)}
          labels={labels}
          color="#c8ae74"
          formatValue={(v) => formatBillions(v)}
        />
        <SparklineChart
          title="Consenso (%)"
          values={hist.map((h) => h.approvalPct)}
          labels={labels}
          color="#6ea87d"
          unit="%"
        />
        <SparklineChart
          title="Copertura Energia (%)"
          values={hist.map((h) => h.energyRatioPct)}
          labels={labels}
          color="#c99d50"
          unit="%"
        />
        <SparklineChart
          title="Inflazione (%)"
          values={hist.map((h) => h.inflationPct)}
          labels={labels}
          color="#c25d5d"
          unit="%"
        />
      </div>
    </div>
  );
};
