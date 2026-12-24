import React, { useMemo, useState } from 'react';
import {
  Activity,
  AlertTriangle,
  ArrowRight,
  BarChart3,
  Building2,
  CheckCircle2,
  ChevronRight,
  Compass,
  GraduationCap,
  HeartPulse,
  HelpCircle,
  Scale,
  Shield,
  Sparkles,
  Target,
  X,
  XCircle,
  Zap,
} from 'lucide-react';
import { Nation, WorldState } from '../engine/types';
import { formatBillions, formatSignedBillions } from '../engine/constants';
import { getHeadOfGovernment } from '../data/politicians';
import { computeCabinetModifiers } from '../engine/cabinet';
import { getInstitutionalRiskStatus } from '../engine/mandate';
import { SparklineChart } from './SparklineChart';
import { FlagBadge } from './FlagBadge';
import { PoliticianPortrait } from './PoliticianPortrait';

const ONBOARDING_DISMISSED_KEY = 'geonexus_onboarding_dismissed_v1';

function readOnboardingDismissed(): boolean {
  try {
    return typeof window !== 'undefined' && window.localStorage.getItem(ONBOARDING_DISMISSED_KEY) === '1';
  } catch {
    return false;
  }
}

interface OverviewPanelProps {
  world: WorldState;
  nation: Nation;
  onNavigateTab: (
    tab: 'overview' | 'government' | 'economy' | 'energy' | 'politics' | 'diplomacy' | 'news'
  ) => void;
}

const OverviewPanelInner: React.FC<OverviewPanelProps> = ({ world, nation, onNavigateTab }) => {
  const [onboardingDismissed, setOnboardingDismissed] = useState<boolean>(() =>
    readOnboardingDismissed()
  );

  const toggleOnboarding = (dismiss: boolean) => {
    setOnboardingDismissed(dismiss);
    try {
      window.localStorage.setItem(ONBOARDING_DISMISSED_KEY, dismiss ? '1' : '0');
    } catch {
      // Ignore storage errors
    }
  };

  const gdpPerCapita = (nation.gdpB * 1000) / Math.max(0.1, nation.populationM);
  const headOfGov = useMemo(() => getHeadOfGovernment(nation), [nation]);
  const cabMods = useMemo(() => computeCabinetModifiers(nation), [nation]);
  const objectives = world.mandateObjectives ?? [];
  const completedObjCount = useMemo(
    () => objectives.filter((o) => o.status === 'completed').length,
    [objectives]
  );
  const riskStatus = useMemo(() => getInstitutionalRiskStatus(world, nation), [world, nation]);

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

  const levelColor = (lvl: 'ok' | 'warn' | 'critical') =>
    lvl === 'critical' ? '#c25d5d' : lvl === 'warn' ? '#c99d50' : '#6ea87d';

  const levelBg = (lvl: 'ok' | 'warn' | 'critical') =>
    lvl === 'critical'
      ? 'rgba(194, 93, 93, 0.14)'
      : lvl === 'warn'
        ? 'rgba(201, 157, 80, 0.13)'
        : 'rgba(110, 168, 125, 0.11)';

  const causalChainNodes = useMemo(() => {
    const energyPct = Math.round(nation.energyReserveRatio * 100);
    const oilShort = nation.resources?.oilGas?.shortagePct ?? 0;
    const gridLevel: 'ok' | 'warn' | 'critical' =
      nation.energyReserveRatio < 0.96 || oilShort > 12
        ? 'critical'
        : nation.energyReserveRatio < 1.02 || oilShort > 3
          ? 'warn'
          : 'ok';

    const billIdx = Math.round(nation.electricityPriceIdx);
    const billLevel: 'ok' | 'warn' | 'critical' =
      billIdx >= 128 ? 'critical' : billIdx >= 110 ? 'warn' : 'ok';

    const inflLevel: 'ok' | 'warn' | 'critical' =
      nation.inflationPct >= 5.0 ? 'critical' : nation.inflationPct >= 3.2 ? 'warn' : 'ok';

    const familyLevel: 'ok' | 'warn' | 'critical' =
      nation.approvalPct < 42 ? 'critical' : nation.approvalPct < 50 ? 'warn' : 'ok';

    const strikeLevel: 'ok' | 'warn' | 'critical' =
      nation.activeStrikes.length > 0 || nation.unrestPct >= 50
        ? 'critical'
        : nation.unrestPct >= 34
          ? 'warn'
          : 'ok';

    return [
      {
        id: 'grid',
        label: 'Gas & Rete',
        value: `${energyPct}%`,
        level: gridLevel,
        tab: 'energy' as const,
        hint: `Fornitura ${nation.energySupplyGW.toFixed(1)} / ${nation.energyDemandGW.toFixed(1)} GW${oilShort > 0 ? ` · Carenza gas ${Math.round(oilShort)}%` : ''}`,
      },
      {
        id: 'bills',
        label: 'Bollette',
        value: `idx ${billIdx}`,
        level: billLevel,
        tab: 'energy' as const,
        hint: `Indice prezzo elettricità ${billIdx} (base 100)`,
      },
      {
        id: 'inflation',
        label: 'Inflazione',
        value: `${nation.inflationPct.toFixed(1)}%`,
        level: inflLevel,
        tab: 'economy' as const,
        hint: `Carovita annuo ${nation.inflationPct.toFixed(1)}% · IVA ${nation.taxes.vatTax}%`,
      },
      {
        id: 'families',
        label: 'Famiglie',
        value: `${Math.round(nation.approvalPct)}%`,
        level: familyLevel,
        tab: 'politics' as const,
        hint: `Consenso medio ${nation.approvalPct.toFixed(1)}%`,
      },
      {
        id: 'strikes',
        label: 'Scioperi',
        value:
          nation.activeStrikes.length > 0
            ? `${nation.activeStrikes.length} attiv${nation.activeStrikes.length === 1 ? 'o' : 'i'}`
            : `${Math.round(nation.unrestPct)}%`,
        level: strikeLevel,
        tab: 'politics' as const,
        hint: `Tensioni sociali ${Math.round(nation.unrestPct)}% · ${nation.activeStrikes.length} scioperi attivi`,
      },
    ];
  }, [
    nation.energyReserveRatio,
    nation.resources?.oilGas?.shortagePct,
    nation.energySupplyGW,
    nation.energyDemandGW,
    nation.electricityPriceIdx,
    nation.inflationPct,
    nation.taxes.vatTax,
    nation.approvalPct,
    nation.activeStrikes.length,
    nation.unrestPct,
  ]);

  const activeBottlenecks = useMemo(
    () => causalChainNodes.filter((n) => n.level !== 'ok'),
    [causalChainNodes]
  );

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

      {/* National Macro KPI Strip (Issue #29 — prioritized above global climate) */}
      <div
        className="overview-national-kpis"
        style={{
          display: 'grid',
          gridTemplateColumns: 'repeat(4, minmax(0, 1fr))',
          gap: 7,
        }}
      >
        {[
          {
            label: 'Inflazione',
            value: `${nation.inflationPct.toFixed(1)}%`,
            color:
              nation.inflationPct >= 5
                ? '#e07b7b'
                : nation.inflationPct >= 3.2
                  ? '#dec084'
                  : '#98c4a3',
            tab: 'economy' as const,
            title: 'Apri Economia — tasse, IVA e prezzi',
          },
          {
            label: 'Disoccup.',
            value: `${nation.unemploymentPct.toFixed(1)}%`,
            color:
              nation.unemploymentPct >= 10
                ? '#e07b7b'
                : nation.unemploymentPct >= 7.5
                  ? '#dec084'
                  : '#98c4a3',
            tab: 'economy' as const,
            title: 'Apri Economia — crescita e occupazione',
          },
          {
            label: 'Stabilità',
            value: `${Math.round(nation.stabilityPct)}%`,
            color:
              nation.stabilityPct < 45
                ? '#e07b7b'
                : nation.stabilityPct < 65
                  ? '#dec084'
                  : '#98c4a3',
            tab: 'politics' as const,
            title: 'Apri Politica — Aula, consenso e tensioni',
          },
          {
            label: 'Saldo / mese',
            value: formatSignedBillions(nation.monthlyBalanceB),
            color:
              nation.monthlyBalanceB >= 0
                ? '#98c4a3'
                : nation.monthlyBalanceB < -5
                  ? '#e07b7b'
                  : '#dec084',
            tab: 'economy' as const,
            title: `Entrate +${formatBillions(nation.monthlyRevenueB)} · Spese+Int -${formatBillions(nation.monthlyExpenseB + nation.monthlyInterestB)}`,
          },
        ].map((kpi) => (
          <button
            key={kpi.label}
            type="button"
            onClick={() => onNavigateTab(kpi.tab)}
            title={kpi.title}
            style={{
              textAlign: 'left',
              background: 'var(--bg-card)',
              border: '1px solid rgba(200, 174, 116, 0.28)',
              borderRadius: 7,
              padding: '8px 9px',
              cursor: 'pointer',
              display: 'flex',
              flexDirection: 'column',
              gap: 2,
            }}
          >
            <span style={{ fontSize: 9.5, fontWeight: 700, color: '#9ea8b3', textTransform: 'uppercase', letterSpacing: '0.04em' }}>
              {kpi.label}
            </span>
            <span className="num" style={{ fontSize: 14, fontWeight: 800, color: kpi.color }}>
              {kpi.value}
            </span>
          </button>
        ))}
      </div>

      {/* Optional Mini-Onboarding Guide */}
      {!onboardingDismissed && (
        <div
          style={{
            background: 'rgba(28, 34, 42, 0.92)',
            border: '1px solid rgba(200, 174, 116, 0.36)',
            borderRadius: 8,
            padding: '10px 12px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 6 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <Compass size={14} color="#c8ae74" />
              <span style={{ fontSize: 11.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#e5cf99' }}>
                Guida Rapida — Primi 3 Passi
              </span>
            </div>
            <button
              className="btn btn-ghost"
              style={{ padding: 2 }}
              onClick={() => toggleOnboarding(true)}
              title="Nascondi guida rapida"
              aria-label="Nascondi guida rapida"
            >
              <X size={13} />
            </button>
          </div>
          {world.playerRole === 'government' ? (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 5, fontSize: 11.5, color: '#cbd5e1', lineHeight: 1.4 }}>
              <div>
                <strong style={{ color: '#e0dcd0' }}>1. Conti & Spread:</strong> apri{' '}
                <button
                  onClick={() => onNavigateTab('economy')}
                  style={{ background: 'none', border: 'none', padding: 0, color: '#c8ae74', textDecoration: 'underline', cursor: 'pointer', fontSize: 'inherit', fontWeight: 600 }}
                >
                  Economia
                </button>{' '}
                per bilanciare fisco e spesa prima che il deficit consumi la cassa.
              </div>
              <div>
                <strong style={{ color: '#e0dcd0' }}>2. Rete Elettrica:</strong> i picchi invernali ed estivi mettono sotto stress la rete: avvia impianti in{' '}
                <button
                  onClick={() => onNavigateTab('energy')}
                  style={{ background: 'none', border: 'none', padding: 0, color: '#c8ae74', textDecoration: 'underline', cursor: 'pointer', fontSize: 'inherit', fontWeight: 600 }}
                >
                  Energia
                </button>.
              </div>
              <div>
                <strong style={{ color: '#e0dcd0' }}>3. Riforme & Crisi:</strong> approva leggi in{' '}
                <button
                  onClick={() => onNavigateTab('politics')}
                  style={{ background: 'none', border: 'none', padding: 0, color: '#c8ae74', textDecoration: 'underline', cursor: 'pointer', fontSize: 'inherit', fontWeight: 600 }}
                >
                  Politica
                </button>{' '}
                e rispondi ai dilemmi per centrare i 3 obiettivi evitando default e sfiducia.
              </div>
            </div>
          ) : (
            <div style={{ display: 'flex', flexDirection: 'column', gap: 5, fontSize: 11.5, color: '#cbd5e1', lineHeight: 1.4 }}>
              <div>
                <strong style={{ color: '#e0dcd0' }}>1. Programma & Sondaggi:</strong> apri{' '}
                <button
                  onClick={() => onNavigateTab('politics')}
                  style={{ background: 'none', border: 'none', padding: 0, color: '#c8ae74', textDecoration: 'underline', cursor: 'pointer', fontSize: 'inherit', fontWeight: 600 }}
                >
                  Politica
                </button>{' '}
                per scegliere 3 idee manifesto e lanciare comizi, dibattiti TV e blitz social.
              </div>
              <div>
                <strong style={{ color: '#e0dcd0' }}>2. Logora il Governo:</strong> sfrutta i dilemmi di opposizione e le azioni parlamentari per far scendere il consenso dell’Esecutivo sotto il 42%.
              </div>
              <div>
                <strong style={{ color: '#e0dcd0' }}>3. Vinci o Sfiduci:</strong> presenta la mozione di sfiducia oppure batti la maggioranza alle urne per prendere il comando!
              </div>
            </div>
          )}
        </div>
      )}

      {/* Mandate Objectives Card (3 live-tracked goals + Institutional risk watch) */}
      {objectives.length > 0 && (
        <div
          style={{
            background: 'var(--bg-card)',
            border: '1px solid rgba(200, 174, 116, 0.34)',
            borderRadius: 8,
            padding: '11px 13px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 8 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <Target size={14} color="#c8ae74" />
              <span style={{ fontSize: 12, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.06em', color: '#ece7da' }}>
                Obiettivi di Mandato
              </span>
            </div>
            <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
              <span
                className="num"
                style={{
                  fontSize: 11,
                  fontWeight: 700,
                  padding: '2px 7px',
                  borderRadius: 4,
                  background:
                    completedObjCount === objectives.length
                      ? 'rgba(110, 168, 125, 0.2)'
                      : 'rgba(200, 174, 116, 0.14)',
                  color: completedObjCount === objectives.length ? '#98c4a3' : '#dec084',
                  border:
                    completedObjCount === objectives.length
                      ? '1px solid rgba(110, 168, 125, 0.45)'
                      : '1px solid rgba(200, 174, 116, 0.32)',
                }}
              >
                {completedObjCount}/{objectives.length}
              </span>
              {onboardingDismissed && (
                <button
                  className="btn btn-ghost"
                  style={{ padding: 2 }}
                  onClick={() => toggleOnboarding(false)}
                  title="Mostra guida rapida"
                  aria-label="Mostra guida rapida"
                >
                  <HelpCircle size={13} color="#9ea8b3" />
                </button>
              )}
            </div>
          </div>

          <div style={{ display: 'flex', flexDirection: 'column', gap: 8 }}>
            {objectives.map((obj) => {
              const isDone = obj.status === 'completed';
              const isFailed = obj.status === 'failed';
              const barColor = isDone ? '#6ea87d' : isFailed ? '#c25d5d' : '#c8ae74';
              const daysLeft = Math.max(0, obj.deadlineDay - world.day);
              return (
                <div
                  key={obj.id}
                  onClick={() => onNavigateTab(obj.recommendedTab)}
                  style={{
                    cursor: 'pointer',
                    background: 'rgba(14, 18, 23, 0.72)',
                    border: `1px solid ${
                      isDone
                        ? 'rgba(110, 168, 125, 0.38)'
                        : isFailed
                          ? 'rgba(194, 93, 93, 0.42)'
                          : 'rgba(154, 165, 177, 0.2)'
                    }`,
                    borderRadius: 6,
                    padding: '8px 10px',
                  }}
                  title={obj.description}
                >
                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: 6 }}>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 6, minWidth: 0 }}>
                      {isDone ? (
                        <CheckCircle2 size={14} color="#6ea87d" style={{ flexShrink: 0 }} />
                      ) : isFailed ? (
                        <XCircle size={14} color="#c25d5d" style={{ flexShrink: 0 }} />
                      ) : (
                        <Target size={13} color="#c8ae74" style={{ flexShrink: 0 }} />
                      )}
                      <span
                        style={{
                          fontSize: 12,
                          fontWeight: 700,
                          color: isDone ? '#a8d5b3' : isFailed ? '#e09696' : '#ece7da',
                          whiteSpace: 'nowrap',
                          overflow: 'hidden',
                          textOverflow: 'ellipsis',
                        }}
                      >
                        {obj.title}
                      </span>
                    </div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: 4, flexShrink: 0 }}>
                      <span className="num" style={{ fontSize: 11, fontWeight: 700, color: barColor }}>
                        {isDone ? 'COMPLETATO' : isFailed ? 'MANCATO' : `${obj.progressPct}%`}
                      </span>
                      <ChevronRight size={12} color="#7d8a96" />
                    </div>
                  </div>
                  <div style={{ fontSize: 11, color: '#9ea8b3', marginTop: 2, display: 'flex', justifyContent: 'space-between', gap: 8 }}>
                    <span>{obj.targetLabel}</span>
                    {!isDone && !isFailed && (
                      <span className="num" style={{ color: daysLeft <= 90 ? '#c99d50' : '#7d8a96', flexShrink: 0 }}>
                        {daysLeft} gg
                      </span>
                    )}
                  </div>
                  <div style={{ height: 4, borderRadius: 2, background: 'rgba(154, 165, 177, 0.16)', overflow: 'hidden', marginTop: 5 }}>
                    <div
                      style={{
                        width: `${obj.progressPct}%`,
                        height: '100%',
                        background: barColor,
                        transition: 'width 0.25s ease',
                      }}
                    />
                  </div>
                </div>
              );
            })}
          </div>

          {/* Institutional Risk Watch (Default / No-Confidence Thresholds) */}
          <div
            style={{
              display: 'grid',
              gridTemplateColumns: '1fr 1fr',
              gap: 6,
              marginTop: 9,
              paddingTop: 8,
              borderTop: '1px solid rgba(154, 165, 177, 0.15)',
            }}
          >
            <div
              onClick={() => onNavigateTab('economy')}
              title={riskStatus.fiscalDetail}
              style={{
                cursor: 'pointer',
                background: levelBg(riskStatus.fiscalLevel),
                border: `1px solid ${levelColor(riskStatus.fiscalLevel)}55`,
                borderRadius: 5,
                padding: '6px 8px',
              }}
            >
              <div style={{ fontSize: 9.5, textTransform: 'uppercase', letterSpacing: '0.05em', color: '#9ea8b3' }}>
                {world.playerRole === 'government' ? 'Rischio Default' : 'Stato Conti'}
              </div>
              <div style={{ fontSize: 11, fontWeight: 700, color: levelColor(riskStatus.fiscalLevel), marginTop: 1 }}>
                {riskStatus.fiscalLabel}
              </div>
            </div>
            <div
              onClick={() => onNavigateTab('politics')}
              title={riskStatus.politicalDetail}
              style={{
                cursor: 'pointer',
                background: levelBg(riskStatus.politicalLevel),
                border: `1px solid ${levelColor(riskStatus.politicalLevel)}55`,
                borderRadius: 5,
                padding: '6px 8px',
              }}
            >
              <div style={{ fontSize: 9.5, textTransform: 'uppercase', letterSpacing: '0.05em', color: '#9ea8b3' }}>
                {world.playerRole === 'government' ? 'Tenuta Esecutivo' : 'Soglia Sfiducia'}
              </div>
              <div style={{ fontSize: 11, fontWeight: 700, color: levelColor(riskStatus.politicalLevel), marginTop: 1 }}>
                {riskStatus.politicalLabel}
              </div>
            </div>
          </div>
        </div>
      )}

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
              <div style={{ fontSize: 11, color: 'var(--text-secondary)', lineHeight: 1.35 }}>
                {headOfGov.ideologyLabel}
              </div>
              <div style={{ fontSize: 11, color: 'var(--text-muted)', lineHeight: 1.3 }}>
                Comp. squadra{' '}
                <span className="num" style={{ color: '#ece7da', fontWeight: 700 }}>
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

      <div style={{ display: 'grid', gridTemplateColumns: 'repeat(3, 1fr)', gap: 7 }}>
        <button
          type="button"
          className="btn btn-secondary overview-quick-btn"
          style={{
            justifyContent: 'space-between',
            padding: '8px 10px',
            borderColor: 'rgba(200, 174, 116, 0.34)',
            background: 'rgba(28, 35, 44, 0.94)',
          }}
          onClick={() => onNavigateTab('economy')}
        >
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
            <BarChart3 size={13} color="#c8ae74" /> Economia
          </span>
          <ChevronRight size={13} color="#9ea8b3" />
        </button>
        <button
          type="button"
          className="btn btn-secondary overview-quick-btn"
          style={{
            justifyContent: 'space-between',
            padding: '8px 10px',
            borderColor:
              nation.energyReserveRatio < 0.98
                ? 'rgba(194, 93, 93, 0.5)'
                : 'rgba(200, 174, 116, 0.34)',
            background: 'rgba(28, 35, 44, 0.94)',
          }}
          onClick={() => onNavigateTab('energy')}
        >
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
            <Zap size={13} color={nation.energyReserveRatio < 0.98 ? '#e07b7b' : '#dec084'} /> Energia
          </span>
          <ChevronRight size={13} color="#9ea8b3" />
        </button>
        <button
          type="button"
          className="btn btn-secondary overview-quick-btn"
          style={{
            justifyContent: 'space-between',
            padding: '8px 10px',
            borderColor: 'rgba(200, 174, 116, 0.34)',
            background: 'rgba(28, 35, 44, 0.94)',
          }}
          onClick={() => onNavigateTab('politics')}
        >
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: 6 }}>
            <Scale size={13} color="#9bc0db" /> Politica
          </span>
          <ChevronRight size={13} color="#9ea8b3" />
        </button>
      </div>

      {/* Interactive Cause-Effect Chain Mini-Diagram (Issue #34) */}
      <div
        style={{
          background: 'var(--bg-card)',
          border:
            activeBottlenecks.some((b) => b.level === 'critical')
              ? '1px solid rgba(194, 93, 93, 0.42)'
              : '1px solid var(--border-subtle)',
          borderRadius: 8,
          padding: '10px 12px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: 8 }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: 6 }}>
            <Activity size={13} color="#c8ae74" />
            <span style={{ fontSize: 11.5, fontWeight: 700, textTransform: 'uppercase', letterSpacing: '0.05em', color: '#e0dcd0' }}>
              Catena Causa-Effetto
            </span>
          </div>
          <span style={{ fontSize: 10, color: '#9ea8b3' }}>Clicca un nodo per intervenire</span>
        </div>

        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            gap: 4,
            flexWrap: 'nowrap',
            overflowX: 'auto',
            paddingBottom: 2,
          }}
        >
          {causalChainNodes.map((node, idx) => {
            const col = levelColor(node.level);
            const bg = levelBg(node.level);
            return (
              <React.Fragment key={node.id}>
                <button
                  type="button"
                  onClick={() => onNavigateTab(node.tab)}
                  title={`${node.hint} — Clicca per aprire la scheda`}
                  style={{
                    flex: '1 1 0',
                    minWidth: 72,
                    padding: '6px 5px',
                    borderRadius: 6,
                    background: bg,
                    border: `1px solid ${col}70`,
                    cursor: 'pointer',
                    display: 'flex',
                    flexDirection: 'column',
                    alignItems: 'center',
                    gap: 2,
                    textAlign: 'center',
                  }}
                >
                  <span style={{ fontSize: 9.5, fontWeight: 700, color: '#cfd7df', whiteSpace: 'nowrap' }}>
                    {node.label}
                  </span>
                  <span className="num" style={{ fontSize: 11.5, fontWeight: 800, color: col }}>
                    {node.value}
                  </span>
                </button>
                {idx < causalChainNodes.length - 1 && (
                  <ArrowRight
                    size={12}
                    color={node.level === 'critical' ? '#c25d5d' : node.level === 'warn' ? '#c99d50' : '#64707c'}
                    style={{ flexShrink: 0 }}
                  />
                )}
              </React.Fragment>
            );
          })}
        </div>

        <div style={{ fontSize: 10.5, color: activeBottlenecks.length > 0 ? '#dec084' : '#8fd1a0', marginTop: 7 }}>
          {activeBottlenecks.length > 0
            ? `Pressione attiva su: ${activeBottlenecks.map((b) => `${b.label} (${b.value})`).join(' · ')}`
            : 'Filiera nazionale in equilibrio: nessun collo di bottiglia critico rilevato.'}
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
